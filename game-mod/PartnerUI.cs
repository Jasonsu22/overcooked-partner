// The partner's window inside the game: choose a kitchen, switch him on, talk to him, set how he behaves, connect 小智 the first time.
// Opens with ` or F8, or with the button at the top right while no round is running.
// It only draws and sends short messages: 127.0.0.1:48922 is the voice, 127.0.0.1:48921 the chef, partner.json holds the settings.
using System; using System.Collections.Generic; using System.IO; using System.Net.Sockets; using System.Text; using System.Threading; using BepInEx; using UnityEngine; using System.Net; using System.Text.RegularExpressions;

[Serializable] public class VoiceView { public string state = "", code = "", message = "", mood = ""; public bool mic; public string[] lines = new string[0]; }
[Serializable] public class ChefView { public bool ok, in_round, paused; public string chef_is = "", model = "", model_state = ""; public float score; public int model_ms, model_asked, model_late; }
[Serializable] public class PartnerPrefs {
    public bool active, voice = true, listen = true, subtitles = true; public int talk = 1, mood = 1, speech, language = -1; public string call_me = "", duty = "", leave = "", brain = "";
}

/// Ollama on this computer: which models it has, and downloading one. Everything in the background.
class Models
{
    public class One { public string Name; public float GB; }
    public volatile List<One> Here = new List<One>(); public volatile bool Up; public volatile string Loading, Trouble; public volatile int Percent; bool busy; float next;
    const string At = "http://127.0.0.1:11434";
    static HttpWebRequest Req(string path) { var r = (HttpWebRequest)WebRequest.Create(At + path); r.Proxy = null; r.Timeout = 2500; return r; }
    public void Look(float now) { if (busy || now < next) return; busy = true; next = now + 3; var t = new Thread(delegate() { try { using (var a = Req("/api/tags").GetResponse()) using (var s = new StreamReader(a.GetResponseStream(), Encoding.UTF8)) Read(s.ReadToEnd()); Up = true; } catch (Exception) { Up = false; } busy = false; }); t.IsBackground = true; t.Start(); }
    void Read(string json)
    {
        var l = new List<One>(); foreach (Match m in Regex.Matches(json, "\"name\"\\s*:\\s*\"([^\"]+)\".*?\"size\"\\s*:\\s*(\\d+)", RegexOptions.Singleline)) { var n = m.Groups[1].Value; if (n.Contains("embed") || n.Contains("cloud")) continue; l.Add(new One { Name = n, GB = float.Parse(m.Groups[2].Value, System.Globalization.CultureInfo.InvariantCulture) / 1e9f }); } Here = l;
    }
    public bool Has(string n) { foreach (var o in Here) if (o.Name == n) return true; return false; }
    public void Load(string name)
    {
        if (Loading != null) return; Loading = name; Percent = 0; Trouble = null;
        var t = new Thread(delegate() { try {
            var r = Req("/api/pull"); r.Method = "POST"; r.ContentType = "application/json"; r.Timeout = 60000; r.ReadWriteTimeout = 120000; var b = Encoding.UTF8.GetBytes("{\"model\":\"" + name + "\"}"); r.ContentLength = b.Length; using (var o = r.GetRequestStream()) o.Write(b, 0, b.Length);
            using (var a = r.GetResponse()) using (var s = new StreamReader(a.GetResponseStream(), Encoding.UTF8)) { string l; while ((l = s.ReadLine()) != null) {
                var e = Regex.Match(l, "\"error\"\\s*:\\s*\"([^\"]*)\""); if (e.Success) Trouble = e.Groups[1].Value; var all = Regex.Match(l, "\"total\"\\s*:\\s*(\\d+)"); var done = Regex.Match(l, "\"completed\"\\s*:\\s*(\\d+)");
                if (all.Success && done.Success && all.Groups[1].Value.Length > 7) Percent = (int)(100 * double.Parse(done.Groups[1].Value) / Math.Max(1, double.Parse(all.Groups[1].Value))); } }
        } catch (Exception x) { Trouble = x.Message; } Loading = null; next = 0; }); t.IsBackground = true; t.Start();
    }
}

/// One line-by-line connection to a helper on this Mac, in the background. Reconnects by itself.
class Wire
{
    readonly int port; readonly string ask; readonly Queue<string> out_ = new Queue<string>(); volatile string last; volatile bool up; public volatile bool Wanted;
    public Wire(int p, string poll) { port = p; ask = poll; var t = new Thread(Run); t.IsBackground = true; t.Start(); }
    public bool Up { get { return up; } }
    public string Take() { var s = last; last = null; return s; }
    public void Send(string json) { lock (out_) if (out_.Count < 20) out_.Enqueue(json); }
    void Run()
    {
        while (true) {
            if (!Wanted) { up = false; Thread.Sleep(300); continue; }
            try {
                using (var c = new TcpClient()) {
                    c.Connect("127.0.0.1", port); c.NoDelay = true; c.ReceiveTimeout = 4000; var s = c.GetStream(); var r = new StreamReader(s, Encoding.UTF8); up = true; lock (out_) out_.Clear();
                    if (ask == null) { // the voice speaks whenever something changes
                        var w = new Thread(delegate() { try { while (up && Wanted) { string m = null; lock (out_) if (out_.Count > 0) m = out_.Dequeue(); if (m == null) { Thread.Sleep(40); continue; } Put(s, m); } c.Close(); } catch (Exception) { } }); w.IsBackground = true; w.Start();
                        c.ReceiveTimeout = 0; string l; while ((l = r.ReadLine()) != null) last = l;
                    } else while (Wanted) { // the chef answers questions
                        string m = null; lock (out_) if (out_.Count > 0) m = out_.Dequeue(); if (m != null) { Put(s, m); if (r.ReadLine() == null) break; continue; }
                        Put(s, ask); var a = r.ReadLine(); if (a == null) break; last = a; for (int i = 0; i < 10; i++) { lock (out_) if (out_.Count > 0) break; Thread.Sleep(80); }
                    }
                }
            } catch (Exception) { }
            up = false; Thread.Sleep(700);
        }
    }
    static void Put(Stream s, string m) { var b = Encoding.UTF8.GetBytes(m + "\n"); s.Write(b, 0, b.Length); }
}

[BepInPlugin("local.overcooked.partner", "Overcooked Partner", "1.0.0")]
public class PartnerUI : BaseUnityPlugin
{
    public static volatile int Ask = -9, Switch = -1; public static bool Open; // while the window is open the game's own keys rest, so typing does not walk the chef about
    class Kitchen { public string Scene, En, Zh, Grade; }
    readonly List<Kitchen> kitchens = new List<Kitchen>(); HashSet<string> owned; float ownedNext; PartnerPrefs p = new PartnerPrefs(); VoiceView v = new VoiceView(); ChefView chef = new ChefView();
    Wire voice, cook; int tab; Vector2 scroll, chatScroll; string typed = "", waitingFor; float waitingAt, saveAt = -1, startedAt = -99, kitchenNext; bool inKitchen, cursorWas; bool easyOnly = true; int seenLines; float lineAt; string copied = ""; float copiedAt = -9; float lostAt = -1;
    static string Root { get { return Paths.GameRootPath; } }
    bool Zh { get { return p.language == 1; } }
    string T(string en, string zh) { return Zh ? zh : en; }

    void Awake()
    {
        try { p = JsonUtility.FromJson<PartnerPrefs>(File.ReadAllText(Path.Combine(Root, "partner.json"))) ?? p; } catch (Exception) { }
        if (p.language < 0) p.language = Application.systemLanguage == SystemLanguage.Chinese || Application.systemLanguage == SystemLanguage.ChineseSimplified || Application.systemLanguage == SystemLanguage.ChineseTraditional ? 1 : 0;
        if (string.IsNullOrEmpty(p.brain)) p.brain = File.Exists(Builtin) ? "builtin" : "rules";
        p.active = false; Save(); // he is switched on by hand, each time the game opens
        try { foreach (var l in File.ReadAllLines(Path.Combine(Root, "kitchens.txt"))) { var a = l.Split('|'); if (a.Length == 4) kitchens.Add(new Kitchen { Scene = a[0], En = a[1], Zh = a[2], Grade = a[3] }); } } catch (Exception x) { Logger.LogWarning("kitchens.txt: " + x.Message); }
        voice = new Wire(48922, null); cook = new Wire(48921, "{\"cmd\":\"health\"}"); Logger.LogInfo("partner window ready (` or F8), " + kitchens.Count + " kitchens");
    }
    static string Builtin { get { return Path.Combine(Root, "voice/.venv/bin/python"); } } readonly Models models = new Models();
    void Save() { try { File.WriteAllText(Path.Combine(Root, "partner.json"), JsonUtility.ToJson(p, true)); } catch (Exception x) { Logger.LogWarning("partner.json: " + x.Message); } }
    static string Q(string s) { var b = new StringBuilder("\""); foreach (char c in s ?? "") { if (c == '"' || c == '\\') b.Append('\\').Append(c); else if (c < ' ') b.Append(' '); else b.Append(c); } return b.Append('"').ToString(); }

    // ---- switching him on and off
    bool Running { get { return cook.Up || voice.Up; } }
    bool Starting { get { return p.active && !Running && Time.unscaledTime - startedAt < 25; } }
    string Helper { get { return Path.Combine(Root, "Overcooked Partner.app"); } }
    void SwitchOn()
    {
        p.active = true; Save(); startedAt = Time.unscaledTime; voice.Wanted = cook.Wanted = true; v = new VoiceView(); seenLines = 0;
        try { System.Diagnostics.Process.Start("/usr/bin/open", "-g \"" + Helper + "\""); Logger.LogInfo("partner on"); } catch (Exception x) { Logger.LogWarning("helper: " + x.Message); }
    }
    void SwitchOff() { p.active = false; Save(); voice.Send("{\"cmd\":\"quit\"}"); startedAt = -99; StartCoroutine(Quiet()); Logger.LogInfo("partner off"); }
    System.Collections.IEnumerator Quiet() { yield return new WaitForSecondsRealtime(1f); if (!p.active) voice.Wanted = cook.Wanted = false; }
    void Jobs() { cook.Send("{\"cmd\":\"strategy\",\"duty\":" + Q(p.duty == "" ? "none" : p.duty) + ",\"leave\":" + Q(p.leave == "" ? "none" : p.leave) + "}"); }

    void Update()
    {
        if (Switch >= 0) { bool on = Switch == 1; Switch = -1; if (on && !p.active) SwitchOn(); else if (!on && p.active) SwitchOff(); }
        if (Ask != -9) { int n = Ask; Ask = -9; if (n < 0) Show(false); else { Show(true); tab = Math.Min(n, 4); } }
        if (Input.GetKeyDown(KeyCode.F8) || Input.GetKeyDown(KeyCode.BackQuote) && GUIUtility.keyboardControl == 0) Show(!Open);
        else if (Open && Input.GetKeyDown(KeyCode.Escape)) Show(false);
        if (Time.unscaledTime > kitchenNext) { kitchenNext = Time.unscaledTime + 1; inKitchen = FindObjectOfType<ClientKitchenFlowControllerBase>() != null; if (inKitchen && waitingFor != null) waitingFor = null; }
        var a = voice.Take(); if (a != null) try { v = JsonUtility.FromJson<VoiceView>(a) ?? v; if (v.lines == null) v.lines = new string[0]; if (v.lines.Length != seenLines || seenLines == 60) { seenLines = v.lines.Length; lineAt = Time.unscaledTime; chatScroll.y = 99999; } } catch (Exception) { }
        bool had = chef.ok; a = cook.Take(); if (a != null) try { chef = JsonUtility.FromJson<ChefView>(a) ?? chef; if (!had && chef.ok && (p.duty != "" || p.leave != "")) Jobs(); } catch (Exception) { }
        if (!cook.Up) chef.ok = false; if (!voice.Up && v.state != "") v.state = "";
        // both helpers gone for a while: show it as off, so that the button starts them again
        if (p.active && !Running && !Starting) { if (lostAt < 0) lostAt = Time.unscaledTime; else if (Time.unscaledTime - lostAt > 4) { lostAt = -1; p.active = false; Save(); voice.Wanted = cook.Wanted = false; } } else lostAt = -1;
        if (saveAt > 0 && Time.unscaledTime > saveAt) { saveAt = -1; Save(); }
        if (StateLink.notice == "missing") { StateLink.notice = null; Say(T("Your game does not offer this kitchen (an add-on you don't own?).", "你的游戏里没有这个厨房（可能是没有购买的扩展包）。")); waitingFor = null; }
    }
    void LateUpdate() { if (Open) { Cursor.visible = true; Cursor.lockState = CursorLockMode.None; } }
    void Show(bool on)
    {
        if (on == Open) return; if (on) { cursorWas = Cursor.visible; Owned(); if (NeedsCode) tab = 3; } else { Cursor.visible = cursorWas; GUIUtility.keyboardControl = 0; if (saveAt > 0) { saveAt = -1; Save(); } }
        Open = on;
    }
    void Owned() { try { owned = new HashSet<string>(); foreach (var l in File.ReadAllLines(Path.Combine(Root, "levels.txt"))) owned.Add(l.Split(' ')[0]); if (owned.Count == 0) owned = null; } catch (Exception) { owned = null; } }
    bool NeedsCode { get { return v.state == "code" || v.state == "failed"; } }
    string message = ""; float messageAt = -99; void Say(string s) { message = s; messageAt = Time.unscaledTime; }
    void Changed() { saveAt = Time.unscaledTime + 0.4f; }

    // ---- drawing
    static readonly Color Ink = new Color32(38, 34, 47, 255), Paper = new Color32(255, 246, 230, 255), Card = new Color32(255, 255, 255, 255), Line = new Color32(233, 216, 188, 255), Orange = new Color32(241, 110, 34, 255), Soft = new Color32(120, 108, 100, 255), Green = new Color32(46, 158, 91, 255), Red = new Color32(207, 62, 51, 255), Blue = new Color32(38, 116, 176, 255);
    GUIStyle rowName, rowSmall, win, h1, text, small, btn, btnOn, big, field, card, pill, chat, code; Font font;
    static Texture2D Fill(Color c) { return Round(c, c, 0); }
    static Texture2D Round(Color c, Color edge, int r)
    {
        int n = Math.Max(4, r * 2 + 4); var t = new Texture2D(n, n, TextureFormat.ARGB32, false); t.hideFlags = HideFlags.HideAndDontSave; t.filterMode = FilterMode.Bilinear;
        for (int y = 0; y < n; y++) for (int x = 0; x < n; x++) {
            float dx = Mathf.Max(0, Mathf.Max(r - x - 0.5f, x + 0.5f - (n - r))), dy = Mathf.Max(0, Mathf.Max(r - y - 0.5f, y + 0.5f - (n - r))), d = r == 0 ? 0 : Mathf.Sqrt(dx * dx + dy * dy);
            var k = r > 0 && d > r - 1.6f || r > 0 && (x == 0 || y == 0 || x == n - 1 || y == n - 1) ? edge : c; k.a *= r == 0 ? 1 : Mathf.Clamp01(r - d + 0.5f); t.SetPixel(x, y, k);
        }
        t.Apply(); return t;
    }
    static GUIStyle Box(Color c, Color edge, int r, int pad) { var s = new GUIStyle(); s.normal.background = Round(c, edge, r); s.border = new RectOffset(r + 1, r + 1, r + 1, r + 1); s.padding = new RectOffset(pad, pad, pad, pad); return s; }
    void Styles()
    {
        if (win != null && win.normal.background != null) return;
        font = Font.CreateDynamicFontFromOSFont(new[] { "PingFang SC", "Hiragino Sans GB", "STHeiti", "Arial Unicode MS", "Arial" }, 18);
        win = Box(Paper, Line, 18, 22); card = Box(Card, Line, 10, 12); text = new GUIStyle { font = font, fontSize = 17, wordWrap = true }; text.normal.textColor = Ink;
        small = new GUIStyle(text) { fontSize = 14 }; small.normal.textColor = Soft; h1 = new GUIStyle(text) { fontSize = 24, fontStyle = FontStyle.Bold, padding = new RectOffset(0, 0, 2, 12) }; text.padding = new RectOffset(0, 0, 2, 6); small.padding = new RectOffset(0, 0, 2, 5); code = new GUIStyle(h1) { fontSize = 52, alignment = TextAnchor.MiddleCenter }; code.normal.textColor = Orange; chat = new GUIStyle(text) { richText = true, fontSize = 16, margin = new RectOffset(0, 0, 3, 3) };
        btn = Box(Card, Line, 9, 10); btn.font = font; btn.fontSize = 16; btn.alignment = TextAnchor.MiddleCenter; btn.normal.textColor = Ink; btn.wordWrap = false; btn.margin = new RectOffset(0, 8, 0, 8); btn.hover.background = Round(new Color32(255, 239, 214, 255), Orange, 9); btn.hover.textColor = Ink; btn.active = btn.hover;
        btnOn = new GUIStyle(btn); btnOn.normal.background = Round(Orange, Orange, 9); btnOn.normal.textColor = Color.white; btnOn.hover.background = Round(new Color32(224, 94, 20, 255), Orange, 9); btnOn.hover.textColor = Color.white; btnOn.active = btnOn.hover;
        big = new GUIStyle(btnOn) { fontSize = 19, fontStyle = FontStyle.Bold }; field = new GUIStyle(btn); field.alignment = TextAnchor.MiddleLeft; field.hover = field.normal; field.focused.background = Round(Card, Orange, 9); field.focused.textColor = Ink; field.clipping = TextClipping.Clip;
        rowName = new GUIStyle(text) { alignment = TextAnchor.MiddleLeft, padding = new RectOffset(0, 0, 0, 2) };
        rowSmall = new GUIStyle(small) { alignment = TextAnchor.MiddleLeft, padding = new RectOffset(0, 0, 0, 2) };
        pill = Box(new Color32(38, 34, 47, 225), new Color32(38, 34, 47, 225), 12, 10); pill.font = font; pill.fontSize = 17; pill.normal.textColor = Color.white; pill.wordWrap = true; pill.alignment = TextAnchor.MiddleCenter; pill.richText = true;
    }
    bool Pick(string label, bool on, params GUILayoutOption[] o) { return GUILayout.Button(label, on ? btnOn : btn, o); }
    void Say(string s, GUIStyle st, Color c, params GUILayoutOption[] o) { var was = st.normal.textColor; st.normal.textColor = c; GUILayout.Label(s, st, o); st.normal.textColor = was; }
    static string Plain(string s) { return s.Replace("<", "‹").Replace(">", "›"); }

    void OnGUI()
    {
        Styles(); float k = Mathf.Min(Screen.width / 1440f, Screen.height / 900f); var was = GUI.matrix; GUI.matrix = Matrix4x4.TRS(new Vector3((Screen.width - 1440 * k) / 2, (Screen.height - 900 * k) / 2, 0), Quaternion.identity, new Vector3(k, k, 1)); GUI.depth = -1000;
        if (!Open) {
            if (!inKitchen && waitingFor != null && Time.unscaledTime - waitingAt > 14) GUI.Label(new Rect(370, 800, 700, 52), T("If the game shows a question, answer it first (Space). The kitchen opens after that.", "如果游戏正在问你问题，请先回答（空格键确认），之后会自动打开厨房。"), pill);
            if (!inKitchen && GUI.Button(new Rect(1210, 18, 212, 44), T("AI partner  ( ` )", "AI 搭档  ( ` )"), big)) Show(true);
        } else {
            GUI.Box(new Rect(250, 90, 940, 700), GUIContent.none, win); GUILayout.BeginArea(new Rect(276, 112, 888, 656));
            Head(); GUILayout.Space(10);
            GUILayout.BeginHorizontal(); var tabs = new[] { T("Play", "开玩"), T("Talk", "聊天"), T("Settings", "设置"), T("Connect 小智", "连接小智"), T("Model", "模型") };
            for (int i = 0; i < tabs.Length; i++) if (Pick(tabs[i], tab == i, GUILayout.Height(42), GUILayout.Width(150))) { tab = i; GUIUtility.keyboardControl = 0; } GUILayout.EndHorizontal(); GUILayout.Space(8);
            if (tab == 0) Play(); else if (tab == 1) Talk(); else if (tab == 2) Settings(); else if (tab == 4) Brain(); else Connect();
            GUILayout.EndArea();
            if (message != "" && Time.unscaledTime - messageAt < 6) GUI.Label(new Rect(370, 800, 700, 52), message, pill);
        }
        if (p.subtitles && voice.Up && v.lines.Length > 0 && Time.unscaledTime - lineAt < 8 && !(Open && tab == 1) && (message == "" || Time.unscaledTime - messageAt > 6)) Subtitles(); // everywhere: title page, lobby, rounds, results
        GUI.matrix = was;
    }
    string Me { get { return string.IsNullOrEmpty(p.call_me) ? T("Me", "我") : Plain(p.call_me); } }
    string Him { get { return T("XiaoZhi", "小智"); } }
    /// What was said last, with the name of the speaker in his colour; under it nothing, above it the line it answers.
    void Subtitles()
    {
        float y = 846; int shown = 0;
        for (int n = v.lines.Length - 1; n >= 0 && shown < (Open ? 1 : 2); n--) {
            var l = v.lines[n]; int i = l.IndexOf('|'); if (i < 0 || l.StartsWith("note")) continue; bool him = l.StartsWith("ai");
            var c = new GUIContent((him ? "<color=#ffab70><b>" + Him : "<color=#8fe0ae><b>" + Me) + (Zh ? "：" : ":  ") + "</b></color>" + Plain(l.Substring(i + 1)));
            float w = Mathf.Min(800, pill.CalcSize(c).x + 34), h = pill.CalcHeight(c, w) + 6; y -= h; GUI.Label(new Rect(720 - w / 2, y, w, h), c, pill); y -= 6; shown++;
        }
    }
    void Head()
    {
        GUILayout.BeginHorizontal(); GUILayout.BeginVertical(); GUILayout.Label(T("Your cooking partner", "你的厨房搭档"), h1);
        string s; Color c = Soft; if (Starting) s = T("Waking up...", "正在起床……"); else if (!Running) s = T("He is off. Switch him on, then choose a kitchen.", "他还没上班。先打开他，再选厨房。");
        else if (v.state == "code") { s = T("He needs a one-time code before he can talk. See \"Connect 小智\".", "第一次使用要先输入验证码，请看“连接小智”。"); c = Red; } else { c = Green; s = T("He is on", "他在") + (v.state == "on" ? v.mic ? T(" and listening", "，正在听你说话") : T(", microphone off", "，麦克风已关") : cook.Up ? T(", without a voice", "，没有声音") : "") + (chef.ok && chef.in_round && !string.IsNullOrEmpty(chef.chef_is) ? "  ·  " + T("score ", "得分 ") + chef.score : ""); }
        Say(s, text, c); GUILayout.EndVertical(); GUILayout.FlexibleSpace();
        bool there = Directory.Exists(Helper); GUI.enabled = there && !Starting; if (GUILayout.Button(Running ? T("Switch off", "关闭") : Starting ? "..." : T("Switch him on", "打开他"), Running ? btn : big, GUILayout.Width(170), GUILayout.Height(48))) { if (Running) SwitchOff(); else SwitchOn(); } GUI.enabled = true;
        if (GUILayout.Button(Zh ? "English" : "中文", btn, GUILayout.Width(92), GUILayout.Height(48))) { p.language = Zh ? 0 : 1; Changed(); }
        if (GUILayout.Button("×", btn, GUILayout.Width(48), GUILayout.Height(48))) Show(false); GUILayout.EndHorizontal();
        if (!there) Say(T("\"Overcooked Partner.app\" is missing in the game folder.", "游戏文件夹里没有 Overcooked Partner.app。"), small, Red);
    }
    void Play()
    {
        GUILayout.BeginHorizontal(); if (Pick(T("Good for the two of you", "适合你们俩"), easyOnly, GUILayout.Width(230))) { easyOnly = true; scroll = Vector2.zero; } if (Pick(T("All kitchens", "全部厨房"), !easyOnly, GUILayout.Width(160))) { easyOnly = false; scroll = Vector2.zero; } GUILayout.EndHorizontal();
        Say(inKitchen ? T("A round is running. What you choose now starts when you are back in the lobby.", "现在正在比赛。你选的厨房会在回到大厅后开始。") : waitingFor != null ? T("Opening ", "正在打开 ") + waitingFor + "..." + (Time.unscaledTime - waitingAt > 14 ? T(" If the game shows a question, answer it first (Space).", " 如果游戏正在问你问题，请先回答（空格键确认）。") : "") : T("Click a kitchen. The game opens it for two players: you are chef 1.", "点一个厨房，游戏会直接开始双人局：你是 1 号厨师。"), small, waitingFor != null ? Orange : Soft); GUILayout.Space(6);
        scroll = GUILayout.BeginScrollView(scroll, false, false, GUIStyle.none, GUIStyle.none); int n = 0; GUILayout.BeginHorizontal();
        foreach (var kt in kitchens) {
            if (easyOnly && kt.Grade != "easy" || owned != null && !owned.Contains(kt.Scene)) continue; if (n > 0 && n % 4 == 0) { GUILayout.EndHorizontal(); GUILayout.BeginHorizontal(); } n++;
            string how = kt.Grade == "easy" ? T("plays it well", "他很拿手") : kt.Grade == "good" ? T("good, but tricky", "不错，但有难度") : kt.Grade == "fair" ? T("he struggles", "他有点吃力") : T("too hard for him", "对他太难");
            if (GUILayout.Button(T(kt.En, kt.Zh) + "\n<size=13><color=" + (kt.Grade == "easy" ? "#2e9e5b" : kt.Grade == "good" ? "#2674b0" : kt.Grade == "fair" ? "#a8620b" : "#cf3e33") + ">" + how + "</color></size>", Rich, GUILayout.Width(212), GUILayout.Height(66))) { StateLink.notice = null; StateLink.asked = kt.Scene; waitingFor = T(kt.En, kt.Zh); waitingAt = Time.unscaledTime; if (!Running) Say(T("He is off, so you would play alone. Switch him on above.", "他还没打开，现在只有你一个人。请先在上面打开他。")); else if (!inKitchen) Show(false); }
        }
        GUILayout.EndHorizontal(); GUILayout.EndScrollView();
    }
    GUIStyle rich; GUIStyle Rich { get { if (rich == null || rich.normal.background == null) rich = new GUIStyle(btn) { richText = true }; return rich; } }
    void Talk()
    {
        if (v.state != "on") { GUILayout.Space(20); GUILayout.Label(!Running ? T("Switch him on first.", "请先打开他。") : NeedsCode ? T("Connect 小智 first (last tab).", "请先连接小智（最后一页）。") : T("Connecting...", "正在连接……"), text); return; }
        chatScroll = GUILayout.BeginScrollView(chatScroll, card, GUILayout.Height(400)); if (v.lines.Length == 0) GUILayout.Label(T("Just start talking, or type below.", "直接说话，或者在下面打字。"), small);
        foreach (var l in v.lines) { int i = l.IndexOf('|'); if (i < 0) continue; string who = l.Substring(0, i), s = Plain(l.Substring(i + 1)); GUILayout.Label(who == "you" ? "<color=#2e9e5b><b>" + Me + "</b></color>  " + s : who == "ai" ? "<color=#f16e22><b>" + Him + "</b></color>  " + s : "<color=#786c64>" + s + "</color>", chat); }
        GUILayout.EndScrollView(); GUILayout.Space(8);
        bool enter = Event.current.type == EventType.KeyDown && (Event.current.keyCode == KeyCode.Return || Event.current.keyCode == KeyCode.KeypadEnter) && GUI.GetNameOfFocusedControl() == "say";
        GUILayout.BeginHorizontal(); GUI.SetNextControlName("say"); typed = GUILayout.TextField(typed, 200, field, GUILayout.Height(44), GUILayout.Width(700)); if ((GUILayout.Button(T("Send", "发送"), btnOn, GUILayout.Height(44)) || enter) && typed.Trim() != "") { voice.Send("{\"cmd\":\"say\",\"text\":" + Q(typed.Trim()) + "}"); typed = ""; } GUILayout.EndHorizontal();
        GUILayout.BeginHorizontal(); if (Pick(v.mic ? T("Microphone on", "麦克风已开") : T("Microphone off", "麦克风已关"), v.mic, GUILayout.Width(190))) voice.Send("{\"cmd\":\"mic\"}"); if (GUILayout.Button(T("Interrupt him", "打断他"), btn, GUILayout.Width(150))) voice.Send("{\"cmd\":\"hush\"}"); GUILayout.EndHorizontal();
    }
    void Row(string name) { GUILayout.BeginHorizontal(GUILayout.Height(46)); GUILayout.Label(name, rowName, GUILayout.Width(250), GUILayout.Height(38)); }
    int Choice(string name, int now, params string[] o) { Row(name); for (int i = 0; i < o.Length; i++) if (Pick(o[i], now == i, GUILayout.MinWidth(96))) { now = i; Changed(); } GUILayout.FlexibleSpace(); GUILayout.EndHorizontal(); return now; }
    bool YesNo(string name, bool now) { return Choice(name, now ? 0 : 1, T("On", "开"), T("Off", "关")) == 0; }
    static readonly string[] Duties = { "", "cook", "chop", "wash", "serve" };
    void Settings()
    {
        scroll = GUILayout.BeginScrollView(scroll, false, false, GUIStyle.none, GUIStyle.none);
        string[] jobs = { T("No fixed job", "不固定"), T("Cook", "煮"), T("Chop", "切"), T("Wash", "洗"), T("Serve", "上菜") }; int d = Math.Max(0, Array.IndexOf(Duties, p.duty)), l = Math.Max(0, Array.IndexOf(Duties, p.leave));
        GUILayout.Label(T("In the kitchen", "在厨房里"), h1); int d2 = Choice(T("His main job", "他主要负责"), d, jobs); jobs[0] = T("Nothing", "没有"); int l2 = Choice(T("I do this myself", "我自己来做"), l, jobs); if (d2 != d || l2 != l) { p.duty = Duties[d2]; p.leave = Duties[l2] == Duties[d2] ? "" : Duties[l2]; Jobs(); }
        GUILayout.Space(8); GUILayout.Label(T("How he talks", "他怎么说话"), h1); p.mood = Choice(T("Character", "性格"), p.mood, T("Friendly", "温和"), T("Cheeky", "嘴贫"), T("Flirty", "爱撩")); p.talk = Choice(T("Talks by himself", "主动说话"), p.talk, T("Rarely", "很少"), T("Normal", "正常"), T("Often", "经常")); p.speech = Choice(T("Speaks", "说什么语言"), p.speech, "中文", "English");
        Row(T("He calls me", "他叫我")); var c = GUILayout.TextField(p.call_me ?? "", 16, field, GUILayout.Width(240), GUILayout.Height(40)); if (c != p.call_me) { p.call_me = c; Changed(); } GUILayout.EndHorizontal(); p.subtitles = YesNo(T("Subtitles", "字幕"), p.subtitles);
        GUILayout.Space(8); GUILayout.Label(T("From the next start", "下次打开时生效"), h1); p.voice = YesNo(T("Voice (小智)", "语音（小智）"), p.voice); p.listen = YesNo(T("Microphone on at once", "一打开就开麦克风"), p.listen);
        GUILayout.Space(20); GUILayout.EndScrollView();
    }
    void Copy(string what, string s) { GUIUtility.systemCopyBuffer = s; copied = what; copiedAt = Time.unscaledTime; }
    string CopyLabel(string what, string label) { return copied == what && Time.unscaledTime - copiedAt < 2.5f ? T("Copied", "已复制") : label; }
    // small ones: he has less than half a second for each decision
    static readonly string[] Ready = { "qwen3.5:4b", "qwen3.5:2b", "qwen3.5:0.8b" }; Vector2 modelScroll;
    void Use(string b) { if (p.brain == b) return; p.brain = b; Changed(); if (Running) Say(T("From the next time you switch him on.", "下次打开他时生效。")); }
    bool ModelRow(string name, string about, bool on) { GUILayout.BeginHorizontal(GUILayout.Height(48)); bool hit = Pick(on ? T("In use", "使用中") : T("Use", "使用"), on, GUILayout.Width(110)); GUILayout.Label(name, rowName, GUILayout.Width(250), GUILayout.Height(38)); GUILayout.Label(about, rowSmall, GUILayout.Height(38)); GUILayout.EndHorizontal(); return hit; }
    void Brain()
    {
        models.Look(Time.unscaledTime); modelScroll = GUILayout.BeginScrollView(modelScroll, false, false, GUIStyle.none, GUIStyle.none);
        GUILayout.Label(T("The model that helps him decide", "帮他做决定的模型"), h1); GUILayout.Label(T("The rules list the sensible moves, a small model on this computer picks among them. It never sends anything out. If it is too slow, the rules decide.", "规则先列出合理的动作，再由本机的小模型从中挑选。数据不会传出去。模型太慢时由规则决定。"), small);
        if (chef.ok && !string.IsNullOrEmpty(chef.model)) { bool slow = chef.model_asked > 10 && chef.model_late * 4 > chef.model_asked; string now = chef.model.Replace("ollama:", ""); Say(chef.model_state == "ready" ? now + (chef.model_asked == 0 ? T(" is ready", " 已就绪") : T(" answers in ", " 平均用时 ") + chef.model_ms + " ms" + T(", too late ", "，超时 ") + chef.model_late + "/" + chef.model_asked) + (slow ? T(". Too slow here, take a smaller one.", "。对这台电脑来说太慢，建议换小一点的。") : "") : chef.model_state == "starting" ? now + T(" is loading...", " 正在加载……") : now + T(" did not start; he cooks by the rules.", " 没有启动，现在按规则做菜。"), text, chef.model_state == "ready" && !slow ? Green : chef.model_state == "starting" ? Orange : Red); }
        if (ModelRow(T("Rules only", "只用规则"), T("needs no model and no memory", "不需要模型，不占内存"), p.brain == "rules")) Use("rules");
        if (File.Exists(Builtin) && ModelRow("Qwen 3.5 4B", T("built in, about 3 GB of memory", "内置，约占 3 GB 内存"), p.brain == "builtin")) Use("builtin");
        GUILayout.Space(8); GUILayout.Label("Ollama", h1);
        if (!models.Up) {
            bool there = Directory.Exists("/Applications/Ollama.app"); GUILayout.Label(there ? T("Ollama is installed but not running.", "Ollama 已安装，但没有运行。") : T("Ollama is a free app that runs models on your computer. Install it, open it once, and your models show up here by themselves.", "Ollama 是免费的本机模型软件。安装并打开一次，模型就会自动出现在这里。"), text);
            if (GUILayout.Button(there ? T("Start Ollama", "启动 Ollama") : T("Get Ollama", "下载 Ollama"), big, GUILayout.Width(220), GUILayout.Height(46))) { if (there) System.Diagnostics.Process.Start("/usr/bin/open", "-g -a Ollama"); else Application.OpenURL("https://ollama.com/download"); }
        } else {
            foreach (var m in models.Here) if (ModelRow(m.Name, m.GB.ToString("0.0") + " GB" + (m.GB > 6 ? T(", probably too slow", "，可能太慢") : ""), p.brain == "ollama:" + m.Name)) Use("ollama:" + m.Name);
            if (models.Here.Count == 0) GUILayout.Label(T("No models yet. Take one of these:", "还没有模型，可以下载一个："), text);
            foreach (var n in Ready) if (!models.Has(n)) { GUILayout.BeginHorizontal(GUILayout.Height(48)); GUI.enabled = models.Loading == null; if (GUILayout.Button(models.Loading == n ? models.Percent + "%" : T("Download", "下载"), btn, GUILayout.Width(110))) models.Load(n); GUI.enabled = true; GUILayout.Label(n, rowName, GUILayout.Width(250), GUILayout.Height(38)); GUILayout.Label(n == Ready[0] ? T("recommended", "推荐") : n == Ready[1] ? T("for less memory", "内存较小时用") : T("smallest, simplest choices", "最小，判断较简单"), rowSmall, GUILayout.Height(38)); GUILayout.EndHorizontal(); }
            if (models.Trouble != null) Say(T("Download failed: ", "下载失败：") + Plain(models.Trouble), small, Red); GUILayout.Label(T("Anything you add in Ollama yourself is listed here too. Smaller models answer faster.", "你自己在 Ollama 里添加的模型也会列在这里。模型越小，回答越快。"), small);
        }
        GUILayout.EndScrollView();
    }
    const string Site = "https://xiaozhi.me/console/agents"; Vector2 guide;
    void Connect() { guide = GUILayout.BeginScrollView(guide, false, false, GUIStyle.none, GUIStyle.none); ConnectSteps(); GUILayout.EndScrollView(); }
    void ConnectSteps()
    {
        if (!p.voice) { GUILayout.Label(T("The voice is off in Settings.", "语音在设置里是关闭的。"), text); return; }
        if (!Running) { GUILayout.Label(T("小智 gives your partner his voice. Switch him on: if this computer is not connected yet, a code appears here.", "小智给你的搭档声音。先打开他：如果这台电脑还没有连接，这里会出现一个验证码。"), text); GUILayout.Space(12); if (!Starting && GUILayout.Button(T("Switch him on", "打开他"), big, GUILayout.Width(220), GUILayout.Height(50))) SwitchOn(); return; }
        if (v.state == "code") {
            GUILayout.Label(T("Once per computer, about a minute. It goes on by itself when you are done.", "每台电脑只需一次，大约一分钟。完成后会自动继续。"), text); GUILayout.Space(8);
            GUILayout.BeginVertical(card); GUILayout.Label(v.code, code, GUILayout.Height(74)); GUILayout.EndVertical(); GUILayout.Space(8);
            GUILayout.BeginHorizontal(); if (GUILayout.Button(T("1. Copy code and open xiaozhi.me", "1. 复制验证码并打开 xiaozhi.me"), big, GUILayout.Width(400), GUILayout.Height(50))) { Copy("code", v.code); Application.OpenURL(Site); } if (GUILayout.Button(CopyLabel("code", T("Copy code", "复制验证码")), btn, GUILayout.Width(160), GUILayout.Height(50))) Copy("code", v.code); GUILayout.EndHorizontal();
            GUILayout.Label(T("2. Sign in on the website (a free account).\n3. Press Add Device (添加设备) at the top right, enter the 6 digits, press Add.\n    If you have no agent yet: the small arrow beside it → Create Agent (新建智能体). Any name will do.\n    If you are asked which agent gets the device, choose the one that shall be your cooking partner.\n4. Come back here. He connects by himself within a few seconds.", "2. 在网页上登录（免费账号）。\n3. 点右上角的“添加设备”（Add Device），输入这 6 位数字，点“添加”。\n    还没有智能体？点旁边的小箭头 →“新建智能体”（Create Agent），名字随意。\n    如果问你把设备加到哪个智能体，选你想用来做厨房搭档的那个。\n4. 回到这里，几秒内会自动连接。"), text); GUILayout.Space(10); Role();
        } else if (v.state == "failed") { Say(T("The code ran out. ", "验证码已过期。") + Plain(v.message), text, Red); if (GUILayout.Button(T("Get a new code", "获取新验证码"), big, GUILayout.Width(220), GUILayout.Height(50))) { SwitchOff(); StartCoroutine(Again()); } }
        else if (v.state == "on") { Say(T("This computer is connected. You only need the part below to change his character.", "这台电脑已经连接。下面这部分只在想换性格时才需要。"), text, Green); GUILayout.Space(10); Role(); }
        else if (!voice.Up && Time.unscaledTime - startedAt > 20) Say(T("The voice did not start. Is py-xiaozhi installed, and is the microphone allowed for \"Overcooked Partner\"? Details are in partner.log in the game folder.", "语音没有启动。请检查 py-xiaozhi 是否已安装，以及是否允许 Overcooked Partner 使用麦克风。详情见游戏文件夹里的 partner.log。"), text, Red);
        else GUILayout.Label(T("Connecting...", "正在连接……"), text);
    }
    System.Collections.IEnumerator Again() { yield return new WaitForSecondsRealtime(5f); SwitchOn(); }
    static readonly string[] Characters = { "friendly", "cheeky", "flirty", "mine" }; int who = 1; string sheet = null, sheetOf = ""; Vector2 sheetScroll;
    string SheetPath(int w) { return Path.Combine(Path.Combine(Root, "characters"), w == 3 ? "mine.md" : Characters[w] + (p.speech == 1 ? ".en.md" : ".zh.md")); }
    /// The text as it is on disk right now, so that changes made in the editor count at once.
    string Sheet(bool fresh) { var f = SheetPath(who); if (fresh || sheetOf != f) { sheetOf = f; try { sheet = File.ReadAllText(f); } catch (Exception) { sheet = ""; } } return sheet; }
    void EditMine()
    {
        try { var f = SheetPath(3); if (!File.Exists(f)) File.WriteAllText(f, Sheet(true)); who = 3; System.Diagnostics.Process.Start("/usr/bin/open", "-t \"" + f + "\""); Say(T("Change the text, save it, come back and press Copy.", "改好文字并保存，回到这里再点“复制”。")); } catch (Exception x) { Logger.LogWarning("editor: " + x.Message); }
    }
    void Role()
    {
        GUILayout.BeginVertical(card); GUILayout.Label(T("His character (system prompt)", "他的性格（系统提示词）"), h1);
        GUILayout.Label(T("This text tells 小智 who he is and how he talks. It is kept on xiaozhi.me, so you paste it there once, and again whenever you want another one.", "这段文字告诉小智他是谁、怎么说话。它保存在 xiaozhi.me 上：粘贴一次就好，想换性格时再粘贴一次。"), small); GUILayout.Space(6);
        string[] names = { T("Friendly", "温和"), T("Cheeky", "嘴贫"), T("Flirty", "爱撩"), T("My own", "我自己写的") };
        GUILayout.BeginHorizontal(); GUILayout.Label("A.  " + T("Choose", "选一个"), text, GUILayout.Width(110)); for (int i = 0; i < 4; i++) if ((i < 3 || File.Exists(SheetPath(3))) && Pick(names[i], who == i, GUILayout.Width(130))) { who = i; sheetScroll = Vector2.zero; } GUILayout.EndHorizontal();
        sheetScroll = GUILayout.BeginScrollView(sheetScroll, field, GUILayout.Height(150)); GUILayout.Label(Plain(Sheet(false)), small); GUILayout.EndScrollView();
        GUILayout.BeginHorizontal(); GUILayout.Label("B.  " + T("Change it", "修改"), text, GUILayout.Width(110)); if (GUILayout.Button(T("Edit in TextEdit", "用文本编辑打开"), btn, GUILayout.Width(190))) EditMine(); GUILayout.Label(T("optional; your version is kept as \"My own\"", "可以跳过；改过的会保存为“我自己写的”"), small); GUILayout.EndHorizontal();
        GUILayout.BeginHorizontal(); GUILayout.Label("C.  " + T("Paste it", "粘贴"), text, GUILayout.Width(110)); if (GUILayout.Button(CopyLabel("role", T("Copy and open xiaozhi.me", "复制并打开 xiaozhi.me")), btnOn, GUILayout.Width(290))) { Copy("role", Sheet(true)); Application.OpenURL(Site); } if (GUILayout.Button(T("Copy only", "只复制"), btn, GUILayout.Width(120))) Copy("role", Sheet(true)); GUILayout.EndHorizontal();
        GUILayout.Label(T("On the website: your agent → Configure (配置) → Role (角色). Switch on Customize (自定义) beside Role Introduction (角色介绍), select the old text there, paste the new one over it, press Save (保存).\nIn the same place, Voice Role (角色音色) sets his language and his voice. Then switch him off and on here, so that he starts with it.", "在网页上：你的智能体 → 配置（Configure）→ 角色（Role）。打开“角色介绍”旁边的“自定义”，全选原来的文字，粘贴新的，点“保存”。\n同一页的“角色音色”可以换他的语言和声音。改完后在这里把他关闭再打开，让新性格生效。"), small);
        GUILayout.EndVertical();
    }
}
