// State feed and agent input for Overcooked! 2 on 127.0.0.1:48920 (newline separated).
// Out: one JSON object per frame tick. In: "<Player> <stick x> <stick y> <pickup> <use> <dash>", e.g. "Two 0.7 -0.7 0 0 0" (stick y +1 moves towards lower z).
// Menu keys: "key <InControl key> <ms>", e.g. "key Space 100". They work while the game is in the background.
// "level <scene>" starts that kitchen for two split-keyboard players, from the title page, the menu or the couch Arcade lobby. The kitchens on offer are written to levels.txt.
// "partner on" and "partner off" switch him on and off, like the button.
// "window <0-3>" opens a page of the partner window, "window -1" closes it.
// Input expires after 0.25 s without a new line, and the chef returns to its human controls.
using System; using System.Collections.Generic; using System.Globalization; using System.Net; using System.Net.Sockets;
using System.Reflection; using System.Text; using System.Threading; using BepInEx; using UnityEngine;
using Team17.Online.Multiplayer.Messaging; using System.IO; using HarmonyLib; using System.Reflection.Emit;

[BepInPlugin("local.overcooked.statelink", "StateLink", "0.6.1")]
public class StateLink : BaseUnityPlugin
{
    const int Port = 48920; const float Hz = 30f; const int StationEvery = 3;
    const BindingFlags Any = BindingFlags.Instance | BindingFlags.NonPublic | BindingFlags.Public;
    static readonly FieldInfo Workable = typeof(ClientWorkableItem).GetField("m_workable", Any);
    static readonly FieldInfo Orders = typeof(ClientOrderControllerBase).GetField("m_activeOrders", Any);
    TcpListener listener; readonly List<TcpClient> clients = new List<TcpClient>(); // every program that connects gets the feed
    float next, nextFind; int tick; string lastError;
    ClientKitchenFlowControllerBase flow; FieldInfo entry;

    void Awake()
    {
        Application.runInBackground = true;
        SaveDir = Path.Combine(Paths.GameRootPath, "saves"); Directory.CreateDirectory(SaveDir);
        var h = new Harmony("local.overcooked.statelink"); var post = new HarmonyMethod(typeof(StateLink).GetMethod("RedirectSaves"));
        h.Patch(typeof(PCSaveManager).GetMethod("GetSaveDirectory", Any), null, post);
        h.Patch(typeof(SteamSaveManager).GetMethod("GetSaveDirectory", Any), null, post);
        // menu keys from the network: count as pressed, and as if the game had focus
        h.Patch(typeof(InControl.KeyBindingSource).GetMethod("GetState"), null, new HarmonyMethod(typeof(StateLink).GetMethod("KeyState")));
        h.Patch(typeof(InControl.KeyBindingSource).GetMethod("GetValue"), null, new HarmonyMethod(typeof(StateLink).GetMethod("KeyValue"))); Log = Logger;
        var focus = new HarmonyMethod(typeof(StateLink).GetMethod("FocusCheck")); var seen = new List<MethodBase>();
        foreach (var ty in typeof(LogicalButtonBase).Assembly.GetTypes()) for (var b = ty; b != null && b != typeof(object); b = b.BaseType) {
            if (b.ContainsGenericParameters || !(b == typeof(LogicalButtonBase) || b == typeof(LogicalPCEngagementButton) || (b.IsGenericType && b.GetGenericTypeDefinition() == typeof(LogicalPadValue<>)))) continue;
            var m = b.GetMethod(b == typeof(LogicalPCEngagementButton) ? "IsDown" : "CanProcessInput", Any | BindingFlags.DeclaredOnly); if (m == null || seen.Contains(m)) continue;
            seen.Add(m); h.Patch(m, null, null, focus);
        }
        foreach (var ty in typeof(ServerLobbyFlowController).GetNestedTypes(BindingFlags.NonPublic)) foreach (var m in ty.GetMethods(Any | BindingFlags.DeclaredOnly)) {
            var ps = m.GetParameters(); if (ty.Name.Contains("PickLevel") && ps.Length == 1 && ps[0].ParameterType == typeof(SceneDirectoryData.SceneDirectoryEntry)) h.Patch(m, null, new HarmonyMethod(typeof(StateLink).GetMethod("OnlyWanted")));
        }
        Logger.LogInfo("menu keys ready, " + seen.Count + " focus checks patched");
        Logger.LogInfo("saves redirected to " + SaveDir);
        listener = new TcpListener(IPAddress.Loopback, Port); listener.Start();
        var t = new Thread(AcceptLoop); t.IsBackground = true; t.Start();
        Logger.LogInfo("listening on 127.0.0.1:" + Port);
    }
    void AcceptLoop()
    {
        while (true) try {
            var c = listener.AcceptTcpClient(); c.NoDelay = true; c.SendTimeout = 5;
            lock (clients) clients.Add(c);
            var rd = new Thread(ReadLoop); rd.IsBackground = true; rd.Start(c);
        } catch (Exception) { return; }
    }
    static readonly Dictionary<InControl.Key, long> Keys = new Dictionary<InControl.Key, long>(); // held until (ticks)
    static volatile bool anyKey; static long keysUntil;
    static bool KeyDown(InControl.Key k) { long t; lock (Keys) return Keys.TryGetValue(k, out t) && DateTime.UtcNow.Ticks < t; }
    static BepInEx.Logging.ManualLogSource Log; static bool told;
    static bool Pressed(InControl.KeyBindingSource b)
    {
        if (!anyKey) return false; if (DateTime.UtcNow.Ticks > keysUntil) { anyKey = false; return false; }
        var c = b.Control; if (c.Count != 1 || !KeyDown(c.Get(0))) return false;
        if (!told) { told = true; Log.LogInfo("first menu key accepted: " + c.Get(0)); } return true;
    }
    public static void KeyState(InControl.KeyBindingSource __instance, ref bool __result) { if (PartnerUI.Open) { __result = false; } if (!__result && Pressed(__instance)) __result = true; }
    public static void KeyValue(InControl.KeyBindingSource __instance, ref float __result) { if (PartnerUI.Open) { __result = 0; } if (__result == 0 && Pressed(__instance)) __result = 1; }
    public static bool Focused() { return Application.isFocused || anyKey; }
    public static IEnumerable<CodeInstruction> FocusCheck(IEnumerable<CodeInstruction> code)
    {
        var from = typeof(Application).GetProperty("isFocused").GetGetMethod(); var to = typeof(StateLink).GetMethod("Focused");
        foreach (var c in code) { if (c.opcode == OpCodes.Call && Equals(c.operand, from)) c.operand = to; yield return c; }
    }
    // Narrow the lobby's own choice down to one kitchen. Only kitchens the lobby offers anyway.
    internal static volatile string asked, wanted, notice;   // asked for over the network; wanted only once checked against what this player owns
    static string SceneFor2(SceneDirectoryData.SceneDirectoryEntry e) { var v = e == null || !e.AvailableInLobby || e.Theme == (SceneDirectoryData.LevelTheme)6 ? null : e.GetSceneVarient(2); return v == null ? null : v.SceneName; }
    public static void OnlyWanted(SceneDirectoryData.SceneDirectoryEntry __0, ref bool __result) { if (wanted != null) __result = SceneFor2(__0) == wanted; }
    bool listed;
    static List<SceneDirectoryData.SceneDirectoryEntry> Owned(LobbyFlowController lobby) // the base game, plus add-on packs the game says are installed and owned
    {
        var list = new List<SceneDirectoryData.SceneDirectoryEntry>(); var dirs = lobby.GetSceneDirectories(); var dlc = GameUtils.RequireManager<DLCManager>();
        for (int i = 0; i < dirs.Length; i++) {
            if (dirs[i] == null) continue; int id = lobby.GetDLCIDFromSceneDirIndex(GameSession.GameType.Cooperative, i); bool ok = id < 0;
            foreach (var d in dlc.AllDlc) if (d.m_DLCID == id) ok = dlc.IsDLCAvailable(d);
            if (ok) foreach (var e in dirs[i].Scenes) if (SceneFor2(e) != null) list.Add(e);
        }
        return list;
    }
    /// The star limits for two players and the plain settings of each kitchen, read from the game's own level list into stars.txt.
    static void Stars(List<SceneDirectoryData.SceneDirectoryEntry> all)
    {
        var b = new StringBuilder();
        foreach (var e in all) {
            var v = e.GetSceneVarient(2); b.Append(v.SceneName); Plain(b, e); Plain(b, v); for (int i = 1; i <= 4; i++) b.Append(" star").Append(i).Append("=").Append(v.GetPointsForStar(i));
            var lc = v.GetType().GetField("LevelConfig", Any); var o = lc == null ? null : lc.GetValue(v); if (o != null) Plain(b, o); b.Append("\n");
        }
        File.WriteAllText(Path.Combine(Paths.GameRootPath, "stars.txt"), b.ToString());
    }
    static void Plain(StringBuilder b, object o) { for (var t = o.GetType(); t != null && t != typeof(UnityEngine.Object) && t != typeof(object); t = t.BaseType) foreach (var f in t.GetFields(Any | BindingFlags.DeclaredOnly)) if (f.FieldType.IsPrimitive || f.FieldType == typeof(string) || f.FieldType.IsEnum) b.Append(" ").Append(f.Name).Append("=").Append(f.GetValue(o)); }
    float menuNext, clickAgain; bool clicked;
    static readonly FieldInfo Checking = typeof(StartScreenFlow).GetField("m_bCheckingForEngagement", Any | BindingFlags.Static), Manager = typeof(StartScreenFlow).GetField("m_PlayerManager", Any);
    /// From the title page to the lobby through the game's own functions, so no key presses and no focus are needed.
    void Menus()
    {
        if (asked == null || Time.unscaledTime < menuNext) return; menuNext = Time.unscaledTime + 0.7f;
        if (UnityEngine.SceneManagement.SceneManager.GetActiveScene().name != "StartScreen") { clicked = false; return; }
        var title = FindObjectOfType<StartScreenFlow>();
        if (title != null && (bool)Checking.GetValue(null)) { // "press space": sign in player 1 with the keyboard
            var done = (VoidGeneric<GamepadUser>)Delegate.CreateDelegate(typeof(VoidGeneric<GamepadUser>), title, typeof(StartScreenFlow).GetMethod("OnEngagementFinished", Any));
            ((PlayerManager)Manager.GetValue(title)).StartGameownerEngagement(ControlPadInput.PadNum.One, null, done); Checking.SetValue(null, false); Logger.LogInfo("menu: player 1 signed in"); return;
        }
        if (clicked && Time.unscaledTime > clickAgain) clicked = false; // a first start asks about the screen edges and the like before the menu works
        var users = Team17.Online.ServerUserSystem.m_Users; if (users.Count == 0 || clicked) return;
        FrontendCoopTabOptions tab = null; foreach (var t in Resources.FindObjectsOfTypeAll<FrontendCoopTabOptions>()) if (t.gameObject.scene.IsValid()) tab = t; if (tab == null) return;
        if (users.Count == 1) { Logger.LogInfo("menu: split keyboard " + Team17.Online.ServerUserSystem.SplitUser(users._items[0].Engagement)); return; }
        clicked = true; clickAgain = Time.unscaledTime + 12; menuNext = Time.unscaledTime + 3; Logger.LogInfo("menu: couch arcade"); tab.OnCouchPlayClicked();
    }
    void Lobby()
    {
        Menus();
        var lobby = LobbyFlowController.Instance; var server = ServerLobbyFlowController.Instance; if (lobby == null || server == null) { listed = false; return; }
        if (!listed) { listed = true; var b = new StringBuilder(); foreach (var e in Owned(lobby)) b.Append(SceneFor2(e)).Append(" ").Append(e.Theme).Append("\n"); File.WriteAllText(Path.Combine(Paths.GameRootPath, "levels.txt"), b.ToString()); try { Stars(Owned(lobby)); } catch (Exception x) { Logger.LogWarning("stars.txt: " + x.Message); } }
        if (asked == null) return; string name = asked; asked = null; wanted = null;
        foreach (var e in Owned(lobby)) if (SceneFor2(e) == name) {
            wanted = name; notice = "ok"; Logger.LogInfo("starting " + name); for (int i = 0; i < Team17.Online.ClientUserSystem.m_Users.Count; i++) server.SelectTheme(e.Theme, i); return;
        }
        notice = "missing"; Logger.LogWarning("not on offer here: " + name);
    }
    static string SaveDir;
    public static void RedirectSaves(ref string __result) { __result = SaveDir + "/"; }

    void ReadLoop(object o)
    {
        try {
            var r = new StreamReader(((TcpClient)o).GetStream()); string line;
            while ((line = r.ReadLine()) != null) {
                var p = line.Split(' ');
                if (p.Length == 3 && p[0] == "key") {
                    long now = DateTime.UtcNow.Ticks, until = now + Mathf.Clamp(int.Parse(p[2]), 20, 2000) * TimeSpan.TicksPerMillisecond;
                    lock (Keys) Keys[(InControl.Key)Enum.Parse(typeof(InControl.Key), p[1])] = until;
                    keysUntil = Math.Max(keysUntil, until + 300 * TimeSpan.TicksPerMillisecond); anyKey = true; continue; // keep "focus" a little longer so the release counts
                }
                if (p.Length == 2 && p[0] == "level") { asked = p[1]; continue; }
                if (p.Length == 2 && p[0] == "window") { int n; if (int.TryParse(p[1], out n)) PartnerUI.Ask = n; continue; }
                if (p.Length == 2 && p[0] == "partner") { PartnerUI.Switch = p[1] == "on" ? 1 : 0; continue; } // 0-3 opens that page of the partner window, -1 closes it
                if (p.Length != 6) continue;
                AgentPad pad; lock (Pads) { if (!Pads.TryGetValue(p[0], out pad)) continue; }
                lock (pad) {
                    pad.X = Mathf.Clamp(float.Parse(p[1], CultureInfo.InvariantCulture), -1, 1); pad.Z = Mathf.Clamp(float.Parse(p[2], CultureInfo.InvariantCulture), -1, 1);
                    pad.Pickup.Set(p[3] == "1"); pad.Use.Set(p[4] == "1"); pad.Dash.Set(p[5] == "1"); pad.Fresh = true;
                }
            }
        } catch (Exception) { }
    }
    static readonly Dictionary<string, AgentPad> Pads = new Dictionary<string, AgentPad>();

    void Update()
    {
        Lobby();
        for (int i = 0; i < PlayerIDProvider.s_AllProviders.Count; i++) {
            var id = PlayerIDProvider.s_AllProviders._items[i]; if (id == null) continue;
            var pc = id.GetComponent<PlayerControls>(); if (pc == null || pc.ControlScheme == null) continue;
            var cs = pc.ControlScheme; AgentPad pad; string key = id.GetID().ToString();
            lock (Pads) { if (!Pads.TryGetValue(key, out pad)) Pads[key] = pad = new AgentPad(); }
            if (cs.m_moveX is AgentAxis) continue;
            cs.m_moveX = new AgentAxis(pad, cs.m_moveX, false); cs.m_moveY = new AgentAxis(pad, cs.m_moveY, true);
            cs.m_pickupButton = new AgentButton(pad, pad.Pickup, cs.m_pickupButton); cs.m_worksurfaceUseButton = new AgentButton(pad, pad.Use, cs.m_worksurfaceUseButton);
            cs.m_dashButton = new AgentButton(pad, pad.Dash, cs.m_dashButton);
        }
        lock (Pads) foreach (var pad in Pads.Values) pad.Tick();
    }
    void OnDestroy() { try { listener.Stop(); } catch (Exception) { } }

    void LateUpdate()
    {
        if (Time.unscaledTime < next) return; TcpClient[] all; lock (clients) all = clients.ToArray(); if (all.Length == 0) return;
        next = Time.unscaledTime + 1f / Hz;
        byte[] data;
        try { data = Encoding.UTF8.GetBytes(Snapshot()); }
        catch (Exception e) { if (e.Message != lastError) { lastError = e.Message; Logger.LogError(e); } return; }
        foreach (var c in all)
            try { c.GetStream().Write(data, 0, data.Length); }
            catch (Exception) { lock (clients) clients.Remove(c); c.Close(); }
    }

    static string N(float f) { return f.ToString("0.###", CultureInfo.InvariantCulture); }
    static string V(Vector3 v) { return "[" + N(v.x) + "," + N(v.y) + "," + N(v.z) + "]"; }
    static string S(string s) { return s == null ? "null" : "\"" + s.Replace("\\", "\\\\").Replace("\"", "\\\"").Replace("\n", " ") + "\""; }
    static string Name(UnityEngine.Object o) { return o == null ? "null" : S(o.name.Replace("(Clone)", "")); }
    static string Comp(object o) { return Name(o as Component); }
    static string Id(GameObject g) { if (g == null) return "null"; var e = EntitySerialisationRegistry.GetEntry(g); return e == null ? "null" : e.m_Header.m_uEntityID.ToString(); }
    static string Id(object o) { var c = o as Component; return c == null ? "null" : Id(c.gameObject); }

    // Food as a tree: "Cucumber" is an ingredient; {"cook":"Boiled","state":"Cooked","of":[...]} and {"mix":"Mixed","of":[...]} are prepared; {"of":[...]} is put together.
    static string Food(AssembledDefinitionNode n)
    {
        if (n == null || n == AssembledDefinitionNode.NullNode) return "null";
        var ing = n as IngredientAssembledNode; if (ing != null) return Name(ing.m_ingriedientOrderNode);
        var item = n as ItemAssembledNode; if (item != null) return Name(item.m_itemOrderNode);
        var comp = n as CompositeAssembledNode; if (comp == null) return "null";
        var b = new StringBuilder("{");
        var ck = n as CookedCompositeAssembledNode; if (ck != null) b.Append("\"cook\":").Append(Name(ck.m_cookingStep)).Append(",\"state\":").Append(S(ck.m_progress.ToString())).Append(",");
        var mx = n as MixedCompositeAssembledNode; if (mx != null) b.Append("\"mix\":").Append(S(mx.m_progress.ToString())).Append(",");
        b.Append("\"of\":["); bool first = true;
        if (comp.m_composition != null) foreach (var c in comp.m_composition) { var f = Food(c); if (f == "null") continue; b.Append(first ? "" : ",").Append(f); first = false; }
        return b.Append("]}").ToString();
    }
    static string FoodIn(GameObject g) { if (g == null) return "null"; var d = g.GetComponent(typeof(IClientOrderDefinition)) as IClientOrderDefinition; try { return d == null ? "null" : Food(d.GetOrderComposition()); } catch (NullReferenceException) { return "null"; } }
    readonly Dictionary<int, string> recipes = new Dictionary<int, string>();
    string Recipe(OrderDefinitionNode o)
    {
        string t; int k = o.GetInstanceID(); if (recipes.TryGetValue(k, out t)) return t;
        return recipes[k] = "{\"name\":" + Name(o) + ",\"plate\":" + Name(o.m_platingStep) + ",\"food\":" + Food(o.Convert()) + "}";
    }
    static readonly FieldInfo IngNode = typeof(IngredientPropertiesComponent).GetField("m_ingredientOrderNode", Any), SinkCount = typeof(ClientWashingStation).GetField("m_plateCount", Any), Cooker = typeof(ClientCookingHandler).GetField("m_cookingHandler", Any);
    static string Ingredient(GameObject prefab) { var p = prefab == null ? null : prefab.GetComponent<IngredientPropertiesComponent>(); if (p != null) return Name(IngNode.GetValue(p) as UnityEngine.Object);
        var c = prefab == null ? null : prefab.GetComponent<PreparationContainer>(); return c == null ? "null" : Name(c.m_ingredientOrderNode); /* buns, tortillas and the like hold other food */ }
    static string Chopped(GameObject prefab) // what it is called after all chopping stages, or null if it is not chopped
    {
        var w = prefab == null ? null : prefab.GetComponent<WorkableItem>(); if (w == null) return "null"; GameObject g = prefab;
        for (int i = 0; i < 6 && w != null && w.m_nextPrefab != null; i++) { g = w.m_nextPrefab; w = g.GetComponent<WorkableItem>(); }
        return Ingredient(g);
    }

    const float Step = 0.6f; string nav = null; bool movingFloor; string navScene; float navNext;
    // '.' floor a chef can stand on, '#' blocked or no floor. Row 0 is the lowest z.
    void BuildNav()
    {
        PlayerControls pc = null; float x0 = 1e9f, x1 = -1e9f, z0 = 1e9f, z1 = -1e9f;
        for (int i = 0; i < PlayerIDProvider.s_AllProviders.Count; i++) { var id = PlayerIDProvider.s_AllProviders._items[i]; if (id == null || pc != null) continue; var q = id.GetComponent<PlayerControls>(); if (q != null && !q.m_bRespawning) pc = q; } // a removed chef is not at floor height
        if (pc == null) return; { var col = pc.GetComponentInChildren<Collider>(); foreach (var cc in pc.GetComponentsInChildren<Collider>()) if (!cc.isTrigger) { col = cc; break; } chefLayer = col == null ? pc.gameObject.layer : col.gameObject.layer; }
        foreach (var kv in EntitySerialisationRegistry.m_Entities) {
            var g = kv.Value.m_GameObject; if (g == null || g.GetComponent<ClientAttachStation>() == null) continue; var p = g.transform.position;
            x0 = Mathf.Min(x0, p.x); x1 = Mathf.Max(x1, p.x); z0 = Mathf.Min(z0, p.z); z1 = Mathf.Max(z1, p.z);
        }
        movingFloor = FindObjectOfType<PilotMovement>() != null; if (x1 < x0) return;
        const float margin = 5 * Step; /* big pots stand on the floor outside the counters: 3 steps ended just before the floor in front of them */ x0 -= margin; x1 += margin; z0 -= margin; z1 += margin; // walkways can run outside the counters
        int w = Mathf.Min(120, Mathf.RoundToInt((x1 - x0) / Step) + 1), h = Mathf.Min(120, Mathf.RoundToInt((z1 - z0) / Step) + 1); float y = pc.transform.position.y;
        var b = new StringBuilder("{\"x0\":").Append(N(x0)).Append(",\"z0\":").Append(N(z0)).Append(",\"step\":").Append(N(Step)).Append(",\"rows\":[");
        var belts = new StringBuilder();
        // floor at another height counts when it can be walked to: spread out from both chefs, a small step up or down at a time (stairs, ramps)
        var level = new float[w * h]; for (int i = 0; i < level.Length; i++) level[i] = float.NaN; var todo = new Queue<int>();
        for (int i = 0; i < PlayerIDProvider.s_AllProviders.Count; i++) { var id = PlayerIDProvider.s_AllProviders._items[i]; var q = id == null ? null : id.GetComponent<PlayerControls>(); if (q == null) continue;
            int c0 = Mathf.RoundToInt((q.transform.position.x - x0) / Step), r0 = Mathf.RoundToInt((q.transform.position.z - z0) / Step);
            for (int dr = -1; dr <= 1; dr++) for (int dc = -1; dc <= 1; dc++) Spread(c0 + dc, r0 + dr, q.transform.position.y, w, h, x0, z0, pc.GroundLayer, level, todo); }
        while (todo.Count > 0) { int i = todo.Dequeue(), c = i % w, r = i / w; for (int d = 0; d < 4; d++) Spread(c + (d == 0 ? 1 : d == 1 ? -1 : 0), r + (d == 2 ? 1 : d == 3 ? -1 : 0), level[i], w, h, x0, z0, pc.GroundLayer, level, todo); }
        for (int r = 0; r < h; r++) { b.Append(r > 0 ? ",\"" : "\""); for (int c = 0; c < w; c++) {
            bool reached = !float.IsNaN(level[r * w + c]); var p = new Vector3(x0 + c * Step, reached ? level[r * w + c] : y, z0 + r * Step); bool free = reached || Free(p, pc.GroundLayer); b.Append(free ? '.' : '#'); if (!free) continue;
            var v = FloorVelocity(p, pc.GroundLayer); if (v.sqrMagnitude > 0.01f) belts.Append(belts.Length > 0 ? "," : "").Append("[").Append(c).Append(",").Append(r).Append(",").Append(N(v.x)).Append(",").Append(N(v.z)).Append("]");
        } b.Append('"'); }
        // a floor that differs from the last look is moving (parade floats, ferries, rooms that shift): look more often from now on
        string floor = b.ToString(), sc = UnityEngine.SceneManagement.SceneManager.GetActiveScene().name; if (sc != floorScene) { floorScene = sc; floorSeen = null; floorChanges = 0; } else if (floorSeen != null && floor != floorSeen) floorChanges++; floorSeen = floor;
        nav = b.Append("],\"belts\":[").Append(belts).Append(floorChanges >= 2 ? "],\"moving\":true}" : "]}").ToString();
        // things that knock a chef out: cars and the like. Water and pits are simply not floor.
        hazards.Clear(); foreach (var rc in FindObjectsOfType<RespawnCollider>()) if (rc.m_respawnType == RespawnCollider.RespawnType.Car || rc.m_respawnType == RespawnCollider.RespawnType.Hit) foreach (var col in rc.GetComponentsInChildren<Collider>()) hazards.Add(col);
    }
    string floorScene, floorSeen; int floorChanges;
    readonly List<Collider> hazards = new List<Collider>(); readonly Dictionary<int, Vector3> seenAt = new Dictionary<int, Vector3>(); float seenTime;
    static Vector3 FloorVelocity(Vector3 p, LayerMask ground)
    {
        RaycastHit hit; if (!Physics.Raycast(p + Vector3.up * 0.4f, Vector3.down, out hit, 0.8f, ground, QueryTriggerInteraction.Ignore)) return Vector3.zero;
        var s = hit.collider.GetComponent(typeof(IMovingSurface)) as IMovingSurface; return s == null ? Vector3.zero : s.CalculateVelocityAtPoint(hit.point, null);
    }
    static void Spread(int c, int r, float from, int w, int h, float x0, float z0, LayerMask ground, float[] level, Queue<int> todo)
    {
        if (c < 0 || r < 0 || c >= w || r >= h || !float.IsNaN(level[r * w + c])) return; RaycastHit hit;
        if (!Physics.Raycast(new Vector3(x0 + c * Step, from + 0.65f, z0 + r * Step), Vector3.down, out hit, 1.3f, ground, QueryTriggerInteraction.Ignore)) return;
        if (!Free(hit.point, ground, true)) return; level[r * w + c] = hit.point.y; todo.Enqueue(r * w + c);
    }
    static int chefLayer = -1; // what a chef collides with, by the game's own table: some barriers are only for pots or other things
    static bool Free(Vector3 p, LayerMask ground) { return Free(p, ground, false); }
    static bool Free(Vector3 p, LayerMask ground, bool steps)
    {
        if (!Physics.Raycast(p + Vector3.up * 0.4f, Vector3.down, 0.8f, ground, QueryTriggerInteraction.Ignore)) return false;
        var hits = Physics.OverlapSphere(p + Vector3.up * 0.75f, 0.35f, ~0, QueryTriggerInteraction.Ignore);
        for (int i = 0; i < hits.Length; i++) {
            if (hits[i].GetComponentInParent<PlayerControls>() != null) continue;
            int l = hits[i].gameObject.layer; if (chefLayer >= 0 && Physics.GetIgnoreLayerCollision(chefLayer, l)) continue;
            if (steps && (ground.value & (1 << l)) != 0 && hits[i].bounds.max.y <= p.y + 0.65f) continue; // the next step of a staircase
            var rb = hits[i].attachedRigidbody; if (rb != null && !rb.isKinematic) continue; // loose items
            return false;
        }
        return true;
    }
    static string Scr(Camera cam, Vector3 p) // 0..1 from the top-left of the game image
    {
        if (cam == null) return "null"; var s = cam.WorldToViewportPoint(p); return "[" + N(s.x) + "," + N(1 - s.y) + "]";
    }

    string Snapshot()
    {
        var cam = Camera.main; var b = new StringBuilder(4096);
        b.Append("{\"tick\":").Append(tick).Append(",\"frame\":").Append(Time.frameCount).Append(",\"time\":").Append(N(Time.time))
         .Append(",\"paused\":").Append(Time.timeScale == 0 ? "true" : "false")
         .Append(",\"scene\":").Append(S(UnityEngine.SceneManagement.SceneManager.GetActiveScene().name));
        if (flow == null && Time.unscaledTime > nextFind) { nextFind = Time.unscaledTime + 1; flow = FindObjectOfType<ClientKitchenFlowControllerBase>(); }
        if (flow != null) {
            if (flow.RoundTimer != null) b.Append(",\"elapsed\":").Append(N(flow.RoundTimer.TimeElapsed));
            var mon = flow.GetMonitorForTeam(TeamID.One);
            if (mon != null && mon.Score != null && mon.OrdersController != null) { // null while a level loads
                b.Append(",\"score\":").Append(mon.Score.GetTotalScore()).Append(",\"orders\":[");
                var list = (System.Collections.IList)Orders.GetValue(mon.OrdersController);
                for (int i = 0; i < list.Count; i++) {
                    if (entry == null) entry = list[i].GetType().GetField("RecipeListEntry", Any); // nested class is not public
                    b.Append(i > 0 ? "," : "").Append(Recipe(((RecipeList.Entry)entry.GetValue(list[i])).m_order));
                }
                b.Append("]");
            }
        }
        b.Append(",\"chefs\":["); bool first = true;
        for (int i = 0; i < PlayerIDProvider.s_AllProviders.Count; i++) {
            var id = PlayerIDProvider.s_AllProviders._items[i]; if (id == null) continue;
            var pc = id.GetComponent<PlayerControls>(); if (pc == null) continue;
            var carrier = id.GetComponent<ClientPlayerAttachmentCarrier>(); var tr = id.transform; var io = pc.CurrentInteractionObjects;
            b.Append(first ? "" : ",").Append("{\"player\":").Append(S(id.GetID().ToString())).Append(",\"name\":").Append(Name(id))
             .Append(",\"pos\":").Append(V(tr.position)).Append(",\"facing\":").Append(V(tr.forward)).Append(",\"screen\":").Append(Scr(cam, tr.position))
             .Append(",\"active\":").Append(pc.GetDirectlyUnderPlayerControl() ? "true" : "false")
             .Append(",\"respawning\":").Append(pc.m_bRespawning ? "true" : "false")
             .Append(",\"carrying\":").Append(carrier == null ? "null" : Name(carrier.InspectCarriedItem()))
             .Append(",\"carry_id\":").Append(carrier == null ? "null" : Id(carrier.InspectCarriedItem())).Append(",\"carry_food\":").Append(carrier == null ? "null" : FoodIn(carrier.InspectCarriedItem()));
            if (io != null) b.Append(",\"can_pickup\":").Append(Comp(io.m_iHandlePickup)).Append(",\"can_place\":").Append(Comp(io.m_iHandlePlacement)).Append(",\"can_use\":").Append(Comp(io.m_interactable))
                .Append(",\"pickup_id\":").Append(Id(io.m_TheOriginalHandlePickup)).Append(",\"place_id\":").Append(Id(io.m_iHandlePlacement)).Append(",\"use_id\":").Append(Id(io.m_interactable));
            b.Append("}"); first = false;
        }
        b.Append("]");
        if (tick % StationEvery == 0) {
            b.Append(",\"entities\":["); first = true;
            foreach (var kv in EntitySerialisationRegistry.m_Entities) {
                var go = kv.Value.m_GameObject; if (go == null || !go.activeInHierarchy) continue;
                var sp = go.GetComponent<PickupItemSpawner>(); var st = go.GetComponent<ClientAttachStation>(); var ck = go.GetComponent<ClientCookingHandler>(); var wk = go.GetComponent<ClientWorkableItem>();
                b.Append(first ? "" : ",").Append("{\"id\":").Append(kv.Key).Append(",\"name\":").Append(Name(go))
                 .Append(",\"pos\":").Append(V(go.transform.position)).Append(",\"screen\":").Append(Scr(cam, go.transform.position));
                if (sp != null) b.Append(",\"gives\":").Append(Name(sp.m_itemPrefab)).Append(",\"gives_raw\":").Append(Ingredient(sp.m_itemPrefab)).Append(",\"gives_chopped\":").Append(Chopped(sp.m_itemPrefab));
                if (st != null) b.Append(",\"holds\":").Append(Name(st.InspectItem())).Append(",\"holds_id\":").Append(Id(st.InspectItem()));
                if (go.GetComponent<ClientWorkstation>() != null) b.Append(",\"chop_board\":true");
                if (go.GetComponent<ClientPlateStation>() != null) b.Append(",\"serve\":true");
                if (ck != null) b.Append(",\"cook\":").Append(N(ck.GetCookingProgress())).Append(",\"burning\":").Append(ck.IsBurning() ? "true" : "false");
                if (wk != null && Workable.GetValue(wk) != null) b.Append(",\"chop\":").Append(N(wk.GetProgress()));
                var food = FoodIn(go); if (food != "null") b.Append(",\"food\":").Append(food);
                if (ck != null) { var h = Cooker.GetValue(ck) as CookingHandler; if (h != null) b.Append(",\"cook_step\":").Append(Name(h.m_cookingType)).Append(",\"cook_time\":").Append(N(h.m_cookingtime)).Append(",\"needs\":").Append(S(h.m_stationType.ToString()));
                    var ic = go.GetComponent<IngredientContainer>(); if (ic != null) b.Append(",\"room\":").Append(ic.GetCapacity()); }
                var hob = go.GetComponent<CookingStation>(); if (hob != null) b.Append(",\"heat\":").Append(S(hob.m_stationType.ToString()));
                if (go.GetComponent<WorkableItem>() != null) b.Append(",\"becomes\":").Append(Chopped(go));
                var pl = go.GetComponent<Plate>(); if (pl != null) b.Append(",\"plate\":").Append(Name(pl.m_platingStep));
                var ps = go.GetComponent<ClientPlateStackBase>(); if (ps != null) b.Append(ps is ClientDirtyPlateStack ? ",\"dirty\":" : ",\"clean\":").Append(ps.GetCount());
                var sink = go.GetComponent<ClientWashingStation>(); if (sink != null) b.Append(",\"sink\":").Append(SinkCount.GetValue(sink));
                if (go.GetComponent<ClientRubbishBin>() != null) b.Append(",\"bin\":true");
                var fl = go.GetComponent<ClientFlammable>(); if (fl != null && fl.OnFire()) b.Append(",\"fire\":true");
                b.Append("}"); first = false;
            }
            b.Append("]");
        }
        string sceneName = UnityEngine.SceneManagement.SceneManager.GetActiveScene().name;
        if (sceneName != navScene) { nav = null; navScene = sceneName; navNext = 0; }
        if (flow != null && Time.unscaledTime > navNext) { navNext = Time.unscaledTime + (movingFloor || floorChanges >= 2 ? 0.35f : floorSeen == null ? 0.7f : 2f); /* floors that move need a fresh map */ BuildNav(); if (nav != null) b.Append(",\"nav\":").Append(nav); }
        float dt = Time.time - seenTime; seenTime = Time.time; bool any = false;
        foreach (var col in hazards) {
            if (col == null || !col.enabled || !col.gameObject.activeInHierarchy) continue; var o = col.bounds; int k = col.GetInstanceID(); Vector3 was; var v = seenAt.TryGetValue(k, out was) && dt > 0.001f ? (o.center - was) / dt : Vector3.zero; seenAt[k] = o.center;
            b.Append(any ? "," : ",\"cars\":[").Append("{\"pos\":").Append(V(o.center)).Append(",\"half\":").Append(V(o.extents)).Append(",\"vel\":").Append(V(v)).Append("}"); any = true;
        }
        if (any) b.Append("]");
        tick++; return b.Append("}\n").ToString();
    }
}

class AgentPad
{
    public float X, Z; public bool Fresh, Live; float seen = -9; public readonly Latch Pickup = new Latch(), Use = new Latch(), Dash = new Latch();
    public void Tick()
    {
        lock (this) {
            if (Fresh) { Fresh = false; seen = Time.unscaledTime; }
            Live = Time.unscaledTime - seen < 0.25f; if (!Live) { X = Z = 0; Pickup.Set(false); Use.Set(false); Dash.Set(false); }
            Pickup.Tick(); Use.Tick(); Dash.Tick();
        }
    }
}
class Latch // turns the latest network value into per-frame press and release events
{
    bool want, tapped; public bool Down, Press, Release; float since;
    public void Set(bool v) { want = v; if (v) tapped = true; }
    public void Tick() { bool n = want || tapped; tapped = false; Press = n && !Down; Release = !n && Down; if (Press) since = Time.time; Down = n; }
    public float Held { get { return Down ? Time.time - since : 0; } }
}
class AgentButton : ILogicalButton
{
    readonly AgentPad pad; readonly Latch b; readonly ILogicalButton human;
    public AgentButton(AgentPad p, Latch l, ILogicalButton h) { pad = p; b = l; human = h; }
    public bool JustPressed() { if (!pad.Live) return human.JustPressed(); bool r = b.Press; b.Press = false; return r; }
    public bool JustReleased() { if (!pad.Live) return human.JustReleased(); bool r = b.Release; b.Release = false; return r; }
    public bool HasUnclaimedPressEvent() { return pad.Live ? b.Press : human.HasUnclaimedPressEvent(); }
    public void ClaimPressEvent() { b.Press = false; human.ClaimPressEvent(); }
    public bool HasUnclaimedReleaseEvent() { return pad.Live ? b.Release : human.HasUnclaimedReleaseEvent(); }
    public void ClaimReleaseEvent() { b.Release = false; human.ClaimReleaseEvent(); }
    public float GetHeldTimeLength() { return pad.Live ? b.Held : human.GetHeldTimeLength(); }
    public bool IsDown() { return pad.Live ? b.Down : human.IsDown(); }
    public void GetLogicTreeData(out AcyclicGraph<ILogicalElement, LogicalLinkInfo> g, out AcyclicGraph<ILogicalElement, LogicalLinkInfo>.Node n) { human.GetLogicTreeData(out g, out n); }
}
class AgentAxis : ILogicalValue
{
    readonly AgentPad pad; readonly ILogicalValue human; readonly bool z;
    public AgentAxis(AgentPad p, ILogicalValue h, bool isZ) { pad = p; human = h; z = isZ; }
    public float GetValue() { return pad.Live ? (z ? pad.Z : pad.X) : human.GetValue(); }
    public void GetLogicTreeData(out AcyclicGraph<ILogicalElement, LogicalLinkInfo> g, out AcyclicGraph<ILogicalElement, LogicalLinkInfo>.Node n) { human.GetLogicTreeData(out g, out n); }
}
