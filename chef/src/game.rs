//! Connection to the StateLink mod: reads state lines, sends chef input.
use serde::{Deserialize, Deserializer, Serialize};
use std::{collections::HashMap, io::{BufRead, BufReader, Write}, net::TcpStream, sync::{atomic::{AtomicBool, Ordering::SeqCst}, Arc, Mutex}, time::{Duration, Instant}};

pub type Res<T> = Result<T, String>;

/// Food as the game describes it. `parts` turns it into plain labels that can be compared:
/// "Cucumber", or "Pot[SushiRice]" for something cooked. Unfinished or burnt food gets its state in the label.
#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(untagged)]
pub enum Food { Item(String), Mix { #[serde(default)] cook: Option<String>, #[serde(default)] state: Option<String>, #[serde(default)] mix: Option<String>, #[serde(default)] of: Vec<Food> } }
impl Food {
    pub fn parts(&self) -> Vec<String> {
        match self {
            Food::Item(n) => vec![n.clone()],
            Food::Mix { cook: None, mix: None, of, .. } => of.iter().flat_map(|f| f.parts()).collect(),
            Food::Mix { of, .. } if of.is_empty() => vec![],
            _ => vec![self.label()],
        }
    }
    pub fn contents(&self) -> Vec<Food> { match self { Food::Mix { of, .. } => of.clone(), f => vec![f.clone()] } }
    pub fn state(&self) -> &str { match self { Food::Mix { cook: Some(_), state: Some(s), .. } => s, _ => "" } }
    fn label(&self) -> String {
        match self {
            Food::Item(n) => n.clone(),
            Food::Mix { cook, state, mix, of } => {
                let mut v: Vec<String> = of.iter().flat_map(|f| f.parts()).collect(); v.sort();
                let st = state.as_deref().or(mix.as_deref()).filter(|s| *s != "Cooked" && *s != "Mixed").map(|s| format!("!{s}")).unwrap_or_default();
                format!("{}{st}[{}]", cook.as_deref().unwrap_or(if mix.is_some() { "Mixer" } else { "" }), v.join("+"))
            }
        }
    }
}
#[derive(Deserialize, Clone, Debug)]
pub struct Order { pub name: String, pub plate: Option<String>, pub food: Option<Food> }
/// Every single ingredient in a bowl or a pot, mixed or not.
pub fn inside(f: &Food) -> Vec<String> { match f { Food::Item(n) => vec![n.clone()], Food::Mix { of, .. } => of.iter().flat_map(inside).collect() } }
/// What belongs together in one pot, for every dish ordered so far this round.
pub fn learn(recipes: &mut Vec<Vec<String>>, orders: &[Order]) {
    fn walk(f: &Food, r: &mut Vec<Vec<String>>) { if let Food::Mix { cook, mix, of, .. } = f { if cook.is_some() || mix.is_some() { let v = inside(f); if v.len() > 1 && !r.contains(&v) { r.push(v); } } else { for x in of { walk(x, r); } } } }
    for f in orders.iter().filter_map(|o| o.food.as_ref()) { walk(f, recipes); }
}
/// Can this still become one of the dishes?
pub fn fits(recipes: &[Vec<String>], have: &[String]) -> bool { recipes.iter().any(|r| { let mut left = r.clone(); have.iter().all(|h| left.iter().position(|l| l == h).map(|i| left.remove(i)).is_some()) }) }
fn present<'d, D: Deserializer<'d>, T: Deserialize<'d>>(d: D) -> Result<Option<T>, D::Error> { T::deserialize(d).map(Some) }

#[derive(Deserialize, Clone, Debug)]
pub struct Chef {
    pub player: String, pub pos: [f32; 3], pub active: bool, #[serde(default)] pub respawning: bool, pub carrying: Option<String>,
    #[serde(default)] pub pickup_id: Option<u32>, #[serde(default)] pub place_id: Option<u32>, #[serde(default)] pub use_id: Option<u32>,
    #[serde(default)] pub carry_id: Option<u32>, #[serde(default)] pub carry_food: Option<Food>,
}
#[derive(Deserialize, Clone, Debug, Default)]
pub struct Entity {
    pub id: u32, pub name: String, pub pos: [f32; 3],
    #[serde(default)] pub gives: Option<String>, #[serde(default)] pub holds: Option<String>,
    /// None: cannot hold things. Some(None): empty.
    #[serde(default, deserialize_with = "present")] pub holds_id: Option<Option<u32>>,
    #[serde(default)] pub gives_raw: Option<String>, #[serde(default)] pub gives_chopped: Option<String>,
    #[serde(default)] pub food: Option<Food>, #[serde(default)] pub becomes: Option<String>, #[serde(default)] pub chop: Option<f32>,
    #[serde(default)] pub cook: f32, #[serde(default)] pub cook_step: Option<String>, #[serde(default)] pub cook_time: f32, #[serde(default)] pub needs: Option<String>, #[serde(default)] pub room: usize, #[serde(default)] pub heat: Option<String>,
    #[serde(default)] pub plate: Option<String>, #[serde(default)] pub dirty: Option<i32>, #[serde(default)] pub clean: Option<i32>, #[serde(default)] pub sink: Option<i32>, #[serde(default)] pub bin: bool, #[serde(default)] pub fire: bool,
    /// A sauce machine: a plate held up to it gets this, and stays in the hands.
    #[serde(default)] pub adds: Option<String>,
    /// A counter that travels between two chefs who cannot reach each other. Set here, not by the game.
    #[serde(default)] pub ferry: bool, /// It has moved since the round began.
    #[serde(default)] pub slides: bool,
    #[serde(default)] pub chop_board: bool, #[serde(default)] pub serve: bool,
}
#[derive(Deserialize, Clone, Debug)]
pub struct Nav { pub x0: f32, pub z0: f32, pub step: f32, pub rows: Vec<String>, /// Moving floor: column, row, speed in x and z.
    #[serde(default)] pub belts: Vec<(i32, i32, f32, f32)>, /// The floor changes as we play.
    #[serde(default)] pub moving: bool }
/// Something that knocks a chef out on touch, with its size and speed.
#[derive(Deserialize, Clone, Debug)]
pub struct Car { pub pos: [f32; 3], pub half: [f32; 3], pub vel: [f32; 3] }
#[derive(Deserialize, Clone, Debug)]
pub struct Msg {
    scene: String, paused: bool, #[serde(default)] elapsed: f32, #[serde(default)] score: Option<f64>, #[serde(default)] pub orders: Option<Vec<Order>>,
    pub chefs: Vec<Chef>, #[serde(default)] pub entities: Option<Vec<Entity>>, #[serde(default)] pub nav: Option<Nav>, #[serde(default)] cars: Vec<Car>,
}
/// What a conversation partner needs to know about the round, kept fresh for `remote`.
#[derive(Serialize, Clone, Default)]
pub struct Live { pub in_round: bool, #[serde(skip)] pub scene: String, pub seconds_played: u32, pub score: i64, pub open_orders: Vec<String>, pub crates: Vec<String>, #[serde(skip)] pub items: Vec<String>, pub chef_holds: Option<String>, pub player_holds: Option<String>, /// Orders, pots, plates and chopped food in words.
    /// When he last warned of a pot about to burn.
    #[serde(skip)] pub warned: Option<Instant>,
    pub kitchen: String, pub chef_is: String, pub last_request: String, pub fire: bool,
    /// His last few finished actions, newest last.
    pub just_did: Vec<String>, /// What would help if the player did it.
    pub ask_player: Option<String>, /// Something worth talking about, counted.
    pub event: Option<String>, pub event_id: u64, #[serde(skip)] pub event_at: Option<Instant>, /// Requests of the player that really failed; not those he stopped or corrected.
    pub requests_failed: u32, /// Dirty plates, clean plates, dishes ready to serve, empty pots, chopped food.
    pub counts: [i32; 5], /// The plan for both players, and how far the player's half is.
    #[serde(skip)] pub shared: Option<crate::plan::Shared>, #[serde(skip)] pub progress: i64 }
impl Live {
    pub fn did(&mut self, s: &str) { if self.just_did.last().map(String::as_str) != Some(s) { self.just_did.push(s.into()); } if self.just_did.len() > 4 { self.just_did.remove(0); } }
    pub fn happened(&mut self, s: String) { crate::trace::send("game", "link", "event", &s, serde_json::json!({})); self.event = Some(s); self.event_id += 1; self.event_at = Some(Instant::now()); }
    /// The latest event, while it is still news.
    pub fn news(&self) -> Option<&String> { self.event.as_ref().filter(|_| self.event_at.map_or(false, |t| t.elapsed().as_secs() < 20)) }
    /// Compare with a moment ago, before the new score and fire state are filled in.
    pub fn notice(&mut self, running: bool, score: i64, fire: bool) {
        if running && !self.in_round { self.just_did.clear(); self.ask_player = None; self.happened("a new round has just started".into()); return; }
        if !running { if self.in_round { self.happened(format!("the round is over, final score {}", self.score)); } return; }
        const GATE: i64 = 100;
        if score > self.score && score / GATE > self.score.max(0) / GATE { self.happened(format!("milestone! we passed {} points, now {score}", score / GATE * GATE)); }
        else if score > self.score { self.happened(format!("a dish was served, +{} points, now {score}", score - self.score)); }
        else if score < self.score { self.happened(format!("an order ran out, {} points, now {score}", score - self.score)); }
        if fire && !self.fire { self.happened("something is on fire!".into()); } else if !fire && self.fire { self.happened("the fire is out".into()); }
    }
}
/// Time is up when the round clock stands still although nobody paused. The results screen comes long after that.
pub fn time_is_up(clock: &mut (f32, Instant), elapsed: f32, paused: bool, now: Instant) -> bool {
    if paused || elapsed != clock.0 { *clock = (elapsed, now); } elapsed > 20. && now.duration_since(clock.1) > Duration::from_millis(1200)
}
pub struct Game {
    clock: (f32, Instant), pub finished: bool,
    pub live: Option<Arc<Mutex<Live>>>, pub score: f64,
    rx: BufReader<TcpStream>, tx: TcpStream, pub me: String,
    pub scene: String, pub paused: bool, pub elapsed: f32, pub orders: Vec<Order>,
    pub chefs: Vec<Chef>, pub entities: HashMap<u32, Entity>, pub nav: Option<Nav>, pub cars: Vec<Car>, /// Floor cells that carried the chef away while he stood still (conveyor belts).
    pub belts: std::collections::HashSet<(i32, i32)>,
    /// Floor that looks free on the map but cannot be walked: learned by getting stuck there. Kept while we stay in this kitchen.
    pub walls: std::collections::HashSet<(i32, i32)>, down: bool, last_pos: Option<[f32; 3]>, /// The same where the floor moves: only for a few seconds.
    soft: HashMap<(i32, i32), Instant>,
    /// Where the raft was, and when it last moved.
    pub raft: Option<(f32, f32)>, pub raft_moved: Option<Instant>, /// Stations that travel with it.
    pub aboard: std::collections::HashSet<u32>,
    pub entity_updates: u64, pub nav_updates: u64, /// See `learn`.
    pub recipes: Vec<Vec<String>>, ferries: Ferries, pub gate: Gate,
    /// Set by another thread to abandon the current task.
    pub cancel: Arc<AtomicBool>,
    /// When the current request was understood; reports the delay to the first movement, once.
    pub moved_after: Option<Instant>,
}
/// Food lying on the floor: also its own station, so that it can be picked up like anything else.
pub fn floor_food(all: &mut HashMap<u32, Entity>, chefs: &[Chef]) {
    let taken: std::collections::HashSet<u32> = all.values().filter_map(|e| e.holds_id.flatten()).chain(chefs.iter().filter_map(|c| c.carry_id)).collect();
    for e in all.values_mut().filter(|e| e.name.contains("condiment_dispenser")) { if let Some([p]) = e.food.take().map(|f| f.parts()).as_deref() { e.adds = Some(p.clone()); } }
    for e in all.values_mut().filter(|e| e.adds.is_none() && e.holds_id.is_none() && e.gives.is_none() && e.cook_step.is_none() && e.plate.is_none() && (e.food.is_some() || e.becomes.is_some()) && e.pos[1] < 0.45 && !taken.contains(&e.id)) { e.holds_id = Some(Some(e.id)); e.holds = Some(e.name.clone()); }
}
/// Pots on a burner in the floor stand on no counter: each one is its own station.
pub fn floor_pots(all: &mut HashMap<u32, Entity>) { for e in all.values_mut().filter(|e| e.cook_step.is_some() && e.needs.as_deref() == Some("FloorBurner")) { e.holds_id = Some(Some(e.id)); e.holds = Some(e.name.clone()); e.heat = e.needs.clone(); } }
/// Is there a way from any stove to any hatch right now?
fn cooks_can_serve(all: &HashMap<u32, Entity>, n: &Nav) -> bool {
    let cells = |f: &dyn Fn(&Entity) -> bool| -> Vec<(i32, i32)> { all.values().filter(|e| f(e)).flat_map(|e| n.fronts(e.pos[0], e.pos[2])).collect() };
    let hot = cells(&|e| e.heat.is_some()); let mut tried: Vec<Vec<u32>> = vec![];
    for c in cells(&|e| e.serve) { if tried.iter().any(|f| n.at(f, c).is_some()) { continue; } let f = n.field(c); if hot.iter().any(|h| n.at(&f, *h).is_some()) { return true; } tried.push(f); }
    false
}
/// Where the floor moves, the way from the stoves to the hatch opens and closes in a rhythm.
#[derive(Default)]
pub struct Gate { pub moving: bool, seen: Vec<(f32, bool)> }
impl Gate {
    pub fn look(&mut self, t: f32, open: bool) { if self.seen.last().map_or(true, |s| t > s.0) { self.seen.push((t, open)); } }
    fn at(&self, t: f32) -> Option<bool> { let i = self.seen.partition_point(|s| s.0 <= t); if i == 0 || t > self.seen[self.seen.len() - 1].0 + 0.5 { None } else { Some(self.seen[i - 1].1) } }
    /// None: open, or never been open. Otherwise the seconds until it opens again, 99 if the rhythm is not known yet.
    pub fn shut(&self) -> Option<f32> {
        let (now, open) = *self.seen.last()?; if open || !self.seen.iter().any(|s| s.1) { return None; }
        let mut best: Option<(f32, f32)> = None; // how well the last stretch repeats what was a period earlier
        for p in (16..=90).map(|p| p as f32 * 0.5) { let span = p.max(10.); let n = (span / 0.5) as i32; let (mut same, mut all, mut turns, mut was) = (0, 0, 0, None);
            for i in 0..n { let t = now - i as f32 * 0.5; let (Some(a), Some(b)) = (self.at(t), self.at(t - p)) else { all = 0; break }; all += 1; if a == b { same += 1; } if was.map_or(false, |w| w != a) { turns += 1; } was = Some(a); }
            if all == 0 || turns < 2 { continue; } let q = same as f32 / all as f32; if q >= 0.8 && best.map_or(true, |b| q > b.0 + 0.02) { best = Some((q, p)); } }
        let Some((_, p)) = best else { return Some(99.) };
        let then = |d: f32| self.at(now + d - p) == Some(true); let from = (0..5).map(|i| i as f32 * 0.25).find(|d| !then(*d)).unwrap_or(0.); // it has just closed: the last moments of the opening do not count
        (0..100).map(|i| from + i as f32 * 0.25).find(|d| then(*d)).or(Some(99.))
    }
}
/// Counters that move, and which of the two chefs could reach them so far.
#[derive(Default)]
pub struct Ferries { home: HashMap<u32, [f32; 3]>, seen: HashMap<u32, (bool, bool)> }
impl Ferries {
    pub fn look(&mut self, all: &mut HashMap<u32, Entity>, n: &Nav, me: (i32, i32), mate: (i32, i32)) {
        for e in all.values().filter(|e| crate::skills::is_counter(e)) { self.home.entry(e.id).or_insert(e.pos); }
        let moved: Vec<u32> = all.values().filter(|e| self.home.get(&e.id).map_or(false, |h| (h[0] - e.pos[0]).hypot(h[2] - e.pos[2]) > 0.6) || self.seen.contains_key(&e.id)).map(|e| e.id).collect(); if moved.is_empty() { return; } for i in &moved { if let Some(e) = all.get_mut(i) { e.slides = true; } }
        let mine = n.field(me); if n.nearest_free(mate).map_or(true, |c| n.at(&mine, c).is_some()) { return; } let his = n.field(mate); // together: nothing to ferry
        for i in moved { let Some(e) = all.get_mut(&i) else { continue }; let mut f = n.reach(e); if let (false, Some(h)) = (self.seen.contains_key(&i), self.home.get(&i)) { f.extend(n.reach(&Entity { pos: *h, slides: true, ..Default::default() })); } let s = self.seen.entry(i).or_default(); // where it started counts too
            s.0 |= f.iter().any(|c| n.at(&mine, *c).is_some()); s.1 |= f.iter().any(|c| n.at(&his, *c).is_some()); e.ferry = s.0 && s.1; }
    }
}
/// How long a spot that did not let him through stays closed in a kitchen that moves.
const SOFT: Duration = Duration::from_secs(4);
#[derive(Default, Clone, Copy)]
pub struct Pad { pub x: f32, pub z: f32, pub pickup: bool, pub act: bool, pub dash: bool }

impl Game {
    pub fn connect(me: &str) -> Res<Game> {
        let tx = TcpStream::connect("127.0.0.1:48920").map_err(|e| format!("game not reachable: {e}"))?;
        tx.set_nodelay(true).ok(); tx.set_read_timeout(Some(Duration::from_secs(3))).ok();
        let rx = BufReader::new(tx.try_clone().map_err(|e| e.to_string())?);
        Ok(Game { recipes: vec![], clock: (0., Instant::now()), finished: false, live: None, score: 0., rx, tx, me: me.into(), scene: String::new(), paused: false, elapsed: 0., orders: vec![], chefs: vec![], entities: HashMap::new(), nav: None, cars: vec![], raft: None, raft_moved: None, aboard: Default::default(), belts: Default::default(), walls: Default::default(), down: false, last_pos: None, soft: HashMap::new(), entity_updates: 0, nav_updates: 0, ferries: Default::default(), gate: Default::default(), cancel: Arc::default(), moved_after: None })
    }
    /// Wait for the next state message.
    pub fn next(&mut self) -> Res<()> {
        let mut line = String::new();
        if self.rx.read_line(&mut line).map_err(|e| format!("feed stopped: {e}"))? == 0 { return Err("lost the connection to the game (it was closed, or crashed)".into()); }
        let m: Msg = serde_json::from_str(&line).map_err(|e| format!("bad message: {e}"))?;
        if m.scene != self.scene { self.nav = None; self.belts.clear(); self.walls.clear(); self.soft.clear(); self.aboard.clear(); self.raft = None; self.entities.clear(); self.ferries = Default::default(); self.gate = Default::default(); self.recipes.clear(); self.scene = m.scene; }
        let fresh = m.entities.is_some(); self.score = m.score.unwrap_or(0.); self.paused = m.paused; self.elapsed = m.elapsed; self.finished = time_is_up(&mut self.clock, self.elapsed, self.paused, Instant::now()); self.orders = m.orders.unwrap_or_default(); learn(&mut self.recipes, &self.orders); self.chefs = m.chefs;
        if let Some(e) = m.entities { let before = std::mem::take(&mut self.entities); self.entities = e.into_iter().map(|e| (e.id, e)).collect(); floor_pots(&mut self.entities); floor_food(&mut self.entities, &self.chefs); self.entity_updates += 1;
            let now = self.entities.values().find(|e| e.name.contains("ControlTerminal")).map(|e| (e.pos[0], e.pos[2]));
            if let (Some(a), Some(b)) = (self.raft, now) { if (a.0 - b.0).hypot(a.1 - b.1) > 0.02 { self.raft_moved = Some(Instant::now());
                for e in self.entities.values().filter(|e| e.holds_id.is_some()) { if before.get(&e.id).map_or(false, |o| (e.pos[0] - o.pos[0] - (b.0 - a.0)).hypot(e.pos[2] - o.pos[2] - (b.1 - a.1)) < 0.02) { self.aboard.insert(e.id); } } } } self.raft = now; }
        self.cars = m.cars;
        if let (true, true, Some(n)) = (fresh && self.elapsed > 0., self.raft.is_none() && crate::skills::new("gate"), &self.nav) { if n.moving { self.gate.moving = true; }
            if self.gate.moving { let open = cooks_can_serve(&self.entities, n); self.gate.look(self.elapsed, open); } }
        if let (true, true, Some(n)) = (fresh, self.raft.is_none() && crate::skills::new("ferry"), &self.nav) {
            let at = |mine: bool| self.chefs.iter().find(|c| (c.player == self.me) == mine).map(|c| n.cell(c.pos[0], c.pos[2]));
            if let (Some(a), Some(b)) = (at(true), at(false)) { self.ferries.look(&mut self.entities, n, a, b); } }
        // where he went under is no floor, whatever the map says: keep away from it for the rest of the round
        if let Some(c) = self.chefs.iter().find(|c| c.player == self.me).cloned() {
            if c.respawning && !self.down { if let (Some(p), true) = (self.last_pos, self.aboard.is_empty() && !self.cars.iter().any(|k| k.vel[0].hypot(k.vel[2]) > 0.5)) {
                let cells: Vec<(i32, i32)> = self.nav.as_ref().map(|n| { let h = n.cell(p[0], p[2]); (-1..=1).flat_map(|a| (-1..=1).map(move |b| (h.0 + a, h.1 + b))).filter(|k| { let q = n.point(*k); (q.0 - p[0]).hypot(q.1 - p[2]) < 0.75 }).collect() }).unwrap_or_default();
                println!("        fell at {:.1}, {:.1}: keeping away from there", p[0], p[2]); for k in cells { self.wall(k); } } }
            self.down = c.respawning; if !c.respawning { self.last_pos = Some(c.pos); }
        }
        if m.nav.as_ref().map_or(false, |n| n.moving) { self.walls.clear(); }
        if m.nav.is_some() { self.nav = m.nav; self.nav_updates += 1; self.soft.retain(|_, t| t.elapsed() < SOFT); if let Some(n) = &mut self.nav { for c in self.walls.iter().chain(self.soft.keys()) { n.block(*c); }
            // nobody walks through a pot that stands on the floor
            for e in self.entities.values().filter(|e| e.cook_step.is_some() && e.heat.as_deref() == Some("FloorBurner")) { let h = n.cell(e.pos[0], e.pos[2]); for a in -1..=1 { for b in -1..=1 { let k = (h.0 + a, h.1 + b); let q = n.point(k); if (q.0 - e.pos[0]).hypot(q.1 - e.pos[2]) < 0.62 { n.block(k); } } } } } for b in self.nav.iter().flat_map(|n| &n.belts) { self.belts.insert((b.0, b.1)); } }
        if fresh || self.entities.is_empty() || self.elapsed == 0. { self.share(); }
        Ok(())
    }
    fn share(&self) {
        let Some(live) = &self.live else { return }; let short = |s: &str| crate::brain::short(s).to_string();
        let mut crates: Vec<String> = self.entities.values().filter_map(|e| e.gives.as_deref().map(short)).collect(); crates.sort(); crates.dedup();
        let hot = self.entities.values().filter(|s| s.heat.is_some()).filter_map(|s| s.holds_id.flatten().and_then(|i| self.entities.get(&i))).filter(|p| p.cook_time > 0. && p.cook >= p.cook_time * 1.6 && p.cook < p.cook_time * 1.95 && p.food.as_ref().map_or(false, |f| f.state() == "Cooked")).map(|p| p.id).min();
        let mut l = live.lock().unwrap(); if hot.is_some() && !self.finished && l.warned.map_or(true, |w| w.elapsed().as_secs() > 15) { l.warned = Some(Instant::now()); l.happened("food is about to burn on the stove".into()); } let running = self.nav.is_some() && !self.entities.is_empty() && self.elapsed > 0. && !self.finished; if self.finished { l.chef_is = "the round is over".into(); } l.notice(running, self.score as i64, self.entities.values().any(|e| e.fire)); l.in_round = running; l.scene = self.scene.clone(); l.seconds_played = self.elapsed as u32; l.score = self.score as i64;
        l.open_orders = self.orders.iter().map(|o| short(&o.name)).collect(); l.items = self.entities.values().filter_map(|e| e.gives.clone()).chain(self.entities.values().filter_map(|e| e.holds.clone())).collect(); l.crates = crates;
        l.chef_holds = self.chef().ok().and_then(|c| c.carrying.as_deref().map(short)); l.player_holds = self.partner().and_then(|c| c.carrying.as_deref().map(short)); l.fire = self.entities.values().any(|e| e.fire);
    }
    pub fn tell(&self, f: impl FnOnce(&mut Live)) { if let Some(l) = &self.live { f(&mut l.lock().unwrap()); } }
    /// Ask the mod to start a kitchen; it only listens in the menus.
    pub fn start_level(&mut self, name: &str) { writeln!(self.tx, "level {name}").ok(); }
    pub fn send(&mut self, p: Pad) -> Res<()> {
        if p.x != 0. || p.z != 0. { if let Some(t) = self.moved_after.take() { println!("  moving, {} ms after understanding", t.elapsed().as_millis()); } }
        let b = |v| if v { 1 } else { 0 };
        // the game's stick y axis points towards lower z
        writeln!(self.tx, "{} {:.3} {:.3} {} {} {}", self.me, p.x, -p.z, b(p.pickup), b(p.act), b(p.dash)).map_err(|e| e.to_string())
    }
    pub fn wall(&mut self, c: (i32, i32)) { if self.nav.as_ref().map_or(false, |n| n.moving) { if crate::skills::new("soft") { self.soft.insert(c, Instant::now()); if let Some(n) = &mut self.nav { n.block(c); } } return; } if self.walls.insert(c) { if let Some(n) = &mut self.nav { n.block(c); } } }
    pub fn afloat(&self) -> bool { self.raft_moved.map_or(false, |t| t.elapsed() < Duration::from_millis(700)) }
    pub fn stopped(&self) -> bool { self.finished || self.cancel.load(SeqCst) }
    pub fn chef(&self) -> Res<&Chef> { self.chefs.iter().find(|c| c.player == self.me).ok_or_else(|| format!("chef {} not in this kitchen", self.me)) }
    pub fn partner(&self) -> Option<&Chef> { self.chefs.iter().find(|c| c.player != self.me) }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn learns_when_the_way_opens() { // the rhythm of the seafood pasta kitchen: open for 35 s, then every 22 s twice for 3 s
        let open = |t: f32| t < 35.6 || t >= 47. && { let u = (t - 47.).rem_euclid(22.); u < 3. || (6. ..9.).contains(&u) }; let mut g = Gate { moving: true, ..Default::default() }; let mut t = 0.; let mut told = vec![];
        while t < 150. { g.look(t, open(t)); if let Some(s) = g.shut() { let real = (0..200).map(|i| i as f32 * 0.1).find(|d| open(t + d)).unwrap(); told.push((t, s, real)); } t += 0.2; }
        assert!(told.iter().filter(|x| x.0 < 45.).all(|x| x.1 == 99.)); let late: Vec<_> = told.iter().filter(|x| x.0 > 100.).collect(); assert!(late.len() > 50); assert!(late.iter().all(|x| (x.1 - x.2).abs() < 0.9), "{:?}", late.iter().find(|x| (x.1 - x.2).abs() >= 0.9));
    }
    #[test] fn reaches_a_sliding_counter_one_step_further() {
        let n = Nav { x0: 0., z0: 0., step: 0.6, rows: vec!["#####".into(), "#####".into(), "#####".into(), ".....".into()], belts: vec![], moving: true }; let e = |slides: bool| Entity { pos: [1.2, 0., 0.], slides, ..Default::default() };
        assert!(n.reach(&e(false)).is_empty()); assert_eq!(n.reach(&e(true)), vec![(2, 3)]); // 1.8 away, straight in front
        let hatch = Entity { pos: [1.2, 0., 0.3], ..Default::default() }; assert_eq!(n.reach(&hatch), vec![(2, 3)]); // a hatch that sticks out half a step: 1.5 is as near as he gets
    }
    #[test] fn finds_the_counter_that_rides_between_the_chefs() {
        let n = Nav { x0: 0., z0: 0., step: 0.6, rows: vec!["....###....".into(); 5], belts: vec![], moving: true }; let mut f = Ferries::default();
        let at = |x: f32| -> HashMap<u32, Entity> { [serde_json::json!({"id": 1, "name": "countertop", "pos": [x, 0, 3.6], "holds_id": null}), serde_json::json!({"id": 2, "name": "countertop", "pos": [0.6, 0, 3.6], "holds_id": null})].into_iter().map(|v| { let e: Entity = serde_json::from_value(v).unwrap(); (e.id, e) }).collect() };
        let mut look = |x: f32| { let mut a = at(x); f.look(&mut a, &n, (1, 2), (9, 2)); (a[&1].ferry, a[&2].ferry) };
        assert_eq!(look(1.2), (false, false)); assert_eq!(look(3.), (false, false)); assert_eq!(look(5.4), (true, false)); assert_eq!(look(1.2), (true, false));
        let mut a = at(1.2); f.look(&mut a, &n, (1, 2), (2, 2)); assert!(!a[&1].ferry); // both on the same side: nothing to carry over
    }
}
