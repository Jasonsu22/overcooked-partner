//! Decides the next single action from what the kitchen looks like right now. It keeps no plan:
//! after every action it looks again, so new orders, the partner's moves and moving floors are simply part of the next look.
use crate::{game::*, skills::{is_counter, Act}};
use std::collections::{HashMap, HashSet};

pub struct Kitchen<'a> { pub things: &'a HashMap<u32, Entity>, pub orders: &'a [Order], pub me: &'a Chef, pub partner: Option<&'a Chef>, pub nav: &'a Nav, /// Stations that travel with the raft, as far as known.
    pub aboard: &'a HashSet<u32> }
#[derive(Debug, Clone, PartialEq)]
pub struct Step { pub at: u32, pub act: Act, pub why: String, /// The item is left for the partner to finish.
    pub handover: bool }
/// The job he should prefer. A preference, not a cage: with nothing of it to do, he helps with the rest.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Duty { Cook, Chop, Wash, Serve }
impl Duty {
    pub fn named(s: &str) -> Option<Duty> { match s.trim().to_lowercase().as_str() { "cook" => Some(Duty::Cook), "chop" => Some(Duty::Chop), "wash" => Some(Duty::Wash), "serve" => Some(Duty::Serve), _ => None } }
    pub fn covers(self, why: &str) -> bool { let any = |w: &[&str]| w.iter().any(|x| why.contains(x)); match self {
        Duty::Cook => any(&["to cook", "to mix", "bake ", "the bowl", "on the heat", "for you to cook"]), Duty::Chop => any(&["to chop", "chop "]), Duty::Wash => any(&["wash plates", "dirty plates"]), Duty::Serve => any(&["serve ", "plate up", "get a plate", "onto the plate"]) } }
}
/// Standing instructions from the player, usually by way of XiaoZhi. They hold until changed.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Strategy { pub duty: Option<Duty>, /// The job the player keeps for himself: hands off.
    pub leave: Option<Duty>, /// Orders with this in their name (or else among their ingredients) come first: "fish".
    pub first: Option<String> }

/// What not to use now: actions that just failed, and items put down for the partner.
#[derive(Default)]
pub struct Avoid { /// The way to the hatch is shut now but opens again: in how many seconds, 99 if nobody knows.
    pub gate: Option<f32>, /// What belongs together in one pot, for every dish ordered so far.
    pub recipes: Vec<Vec<String>>, pub failed: HashSet<(u32, Act)>, pub items: HashSet<u32>, /// Waited long enough for the partner to move.
    pub impatient: bool, /// It has been burning for a while and the partner is not dealing with it.
    pub fire_waits: bool, pub plan: Strategy, /// 0-3, learned per kitchen: how early to go back to the stove.
    pub care: u32, /// The model chooses from everything that is possible, not only between moves of similar worth.
    pub lead: bool, /// Work the player has been asked to do: not ours.
    pub theirs: Option<crate::plan::Job>, /// The player has done his half with this: finish it first.
    pub focus: Option<String> }

/// Does this food contain the ingredient, raw or cooked?
fn holds(f: &Food, p: &str) -> bool { match f { Food::Item(n) => n == p, Food::Mix { of, .. } => of.iter().any(|x| holds(x, p)) } }
fn mixer(s: &Entity) -> bool { let n = s.name.to_lowercase(); n.contains("mixer") && !n.contains("utensil") && s.holds_id.is_some() }
fn conveyor(s: &Entity) -> bool { s.name.to_lowercase().contains("conveyor") }
/// Named differently from kitchen to kitchen: "utensil_fire_extinguisher_01", "FireExtinguisher 1".
fn extinguisher(name: &str) -> bool { name.to_lowercase().contains("extinguisher") }
const ORDERS_AHEAD: usize = 5;
fn apart(a: &[f32; 3], b: &[f32; 3]) -> f32 { (a[0] - b[0]).hypot(a[2] - b[2]) }
fn missing(needs: &[String], have: &[String]) -> Option<Vec<String>> { // None if `have` contains something that does not belong
    let mut left = needs.to_vec();
    for h in have { let i = left.iter().position(|n| n == h)?; left.remove(i); }
    Some(left)
}
struct Brain<'a> { k: &'a Kitchen<'a>, avoid: &'a Avoid, field: Vec<u32>, on: HashMap<u32, u32>, claimed: HashSet<u32>, best: Option<(f32, Step)>, /// The right place exists, but the partner is standing in front of it.
    in_the_way: bool, /// Every move on offer.
    all: Vec<(f32, Step)> }

pub fn decide(k: &Kitchen, avoid: &Avoid) -> Option<Step> {
    let field = k.nav.field(k.nav.cell(k.me.pos[0], k.me.pos[2]));
    let on = k.things.values().filter_map(|s| s.holds_id.flatten().map(|i| (i, s.id))).collect(); // item -> the station it is on
    let mut b = Brain { k, avoid, field, on, claimed: HashSet::new(), best: None, in_the_way: false, all: vec![] };
    if b.firefighting() { return b.best.map(|x| x.1); }
    if k.me.carry_id.is_some() || k.me.carrying.is_some() { b.hands_full() } else { b.hands_free(); if b.best.is_none() && (k.aboard.is_empty() || b.raft_away()) { b.stock_up(); } }
    b.best.map(|x| x.1)
}
/// Which kinds of station we can walk to (+) or not (-). For study.
pub fn reach(k: &Kitchen) -> String { let nothing = Avoid::default(); let b = Brain::new(k, &nothing); let mut n = std::collections::BTreeMap::new();
    for s in b.stations() { let what = s.gives.clone().unwrap_or(if s.chop_board { "board" } else if s.serve { "hatch" } else if s.heat.is_some() { "stove" } else if s.sink.is_some() { "sink" } else { "counter" }.into()); *n.entry(format!("{}{what}", if b.way(s, false).is_some() { "+" } else { "-" })).or_insert(0) += 1; } format!("{n:?}") }
/// How things will stand once this step is done: good enough to think about the one after it.
pub fn after(things: &HashMap<u32, Entity>, me: &Chef, step: &Step) -> Option<(HashMap<u32, Entity>, Chef)> {
    let mut t = things.clone(); let mut c = me.clone(); let s = t.get(&step.at)?.clone(); let on = s.holds_id.flatten(); c.pos = [s.pos[0], me.pos[1], s.pos[2]]; // near enough
    let add = |f: &mut Option<Food>, x: Food| { let mut of = f.as_ref().map(|f| f.contents()).unwrap_or_default(); of.push(x); *f = Some(match f.take() { Some(Food::Mix { cook, state, mix, .. }) => Food::Mix { cook, state, mix, of }, _ => Food::Mix { cook: None, state: None, mix: None, of } }); };
    match step.act {
        Act::Place => { let item = me.carry_id?; let food = me.carry_food.clone(); let plate = t.get(&item).map_or(false, |i| i.plate.is_some()); c.carrying = None; c.carry_id = None; c.carry_food = None;
            if s.serve || s.bin { if plate || !s.bin { t.remove(&item); } }
            else if let Some(o) = on { if let (Some(x), Some(f)) = (t.get_mut(&o), food) { if plate { return None; } add(&mut x.food, f); } t.remove(&item); } // onto a plate, into a pot
            else { let x = t.get_mut(&step.at)?; x.holds_id = Some(Some(item)); x.holds = me.carrying.clone(); if let Some(i) = t.get_mut(&item) { i.food = food; } } }
        Act::Use if s.chop_board => { let i = t.get_mut(&on?)?; let b = i.becomes.take()?; i.food = Some(Food::Item(b)); }
        Act::Use if s.sink.is_some() => { t.get_mut(&step.at)?.sink = Some(0); }
        _ => return None, // hands will be full: the next move follows by itself
    }
    Some((t, c))
}
/// With free hands: the moves the rules allow, best first, one per kind of job. Emergencies leave no choice.
pub fn choices(k: &Kitchen, avoid: &Avoid) -> Vec<Step> {
    let mut b = Brain::new(k, avoid); if k.me.carry_id.is_some() || k.me.carrying.is_some() || b.firefighting() { return vec![]; } b.hands_free(); if avoid.lead && k.aboard.is_empty() { b.stock_up(); }
    let mut v = std::mem::take(&mut b.all); v.sort_by(|a, b| b.0.total_cmp(&a.0)); if v.first().map_or(true, |x| x.0 > 101. || x.1.why.starts_with("serve ")) || v.iter().any(|x| x.1.why.starts_with("save food") || x.1.why.starts_with("fire")) { return vec![]; } // points in hand and burning food are not up for debate
    let top = v.first().map_or(0., |x| x.0); if !avoid.lead { v.retain(|x| x.0 > top - 25.); } // clearly worse moves are no choice
    if let (Some(d), Some(f)) = (avoid.plan.duty, v.first()) { if d.covers(&f.1.why) { return vec![]; } } // the player asked for this kind of work: not up for debate
    let mut seen = HashSet::new(); v.into_iter().map(|x| x.1).filter(|s| seen.insert((s.at, s.act)) ).take(if avoid.lead { 6 } else { 5 }).collect()
}
/// The most useful thing the partner could do now, unless it is what we are doing ourselves.
pub fn advice(k: &Kitchen, mine: Option<&Step>) -> Option<String> {
    let p = k.partner?; if p.carrying.is_some() || p.respawning { return None; }
    let theirs = Kitchen { me: p, partner: Some(k.me), things: k.things, orders: k.orders, nav: k.nav, aboard: k.aboard }; let nothing = Avoid::default();
    let mut b = Brain::new(&theirs, &nothing); if b.firefighting() { return Some("put out the fire with the extinguisher".into()); } b.hands_free();
    let mut v = std::mem::take(&mut b.all); v.sort_by(|a, b| b.0.total_cmp(&a.0));
    v.into_iter().map(|x| x.1).find(|s| mine.map_or(true, |m| m.at != s.at && m.why != s.why)).map(|s| s.why)
}
/// Dirty plates, clean plates, dishes ready to serve, empty pots on the stove, chopped food waiting.
pub fn counts(k: &Kitchen) -> [i32; 5] {
    let all = || k.things.values(); let parts = |e: &Entity| e.food.as_ref().map(|f| f.parts()).unwrap_or_default(); let served: HashSet<u32> = all().filter(|s| s.serve).filter_map(|s| s.holds_id.flatten()).collect();
    [all().filter_map(|e| e.sink).sum::<i32>() + all().filter_map(|e| e.dirty).sum::<i32>(), all().filter(|p| p.plate.is_some() && parts(p).is_empty()).count() as i32 + all().filter_map(|e| e.clean).sum::<i32>().max(0),
     all().filter(|p| p.plate.is_some() && !served.contains(&p.id) && !parts(p).is_empty() && k.orders.iter().filter_map(|o| o.food.as_ref()).any(|f| missing(&f.parts(), &parts(p)).map_or(false, |m| m.is_empty()))).count() as i32,
     all().filter(|e| e.cook_step.is_some() && e.food.as_ref().map_or(true, |f| f.contents().is_empty())).count() as i32, all().filter(|e| e.holds.as_deref().map_or(false, |h| h.starts_with("Chopped"))).count() as i32]
}
/// The kitchen in a few lines, for the language model.
pub fn describe(k: &Kitchen, avoid: &Avoid) -> String {
    let clean = k.things.values().filter(|p| p.plate.is_some() && p.food.as_ref().map_or(true, |f| f.parts().is_empty())).count() as i32 + k.things.values().filter_map(|e| e.clean).sum::<i32>().max(0);
    let dirty = k.things.values().filter_map(|e| e.sink).sum::<i32>() + k.things.values().filter_map(|e| e.dirty).sum::<i32>();
    let stove: Vec<String> = k.things.values().filter(|e| e.cook_step.is_some()).map(|e| { let c = e.food.as_ref().map(|f| f.contents().iter().flat_map(|x| x.parts()).collect::<Vec<_>>().join("+")).unwrap_or_default(); if c.is_empty() { "empty".into() } else if e.food.as_ref().map_or(false, |f| f.state() == "Burnt") { "burnt".into() } else if e.cook >= e.cook_time { format!("{c} cooked, burns in {:.0}s", e.cook_time * 2. - e.cook) } else { format!("{c} cooking, {:.0}s left", e.cook_time - e.cook) } }).collect();
    let chopped: Vec<String> = k.things.values().filter(|e| e.holds.as_deref().map_or(false, |h| h.starts_with("Chopped"))).filter_map(|e| e.holds.clone()).map(|h| h.trim_start_matches("Chopped").to_string()).collect();
    let chopped = if chopped.is_empty() { "none".into() } else { chopped.join(", ") };
    let mate = k.partner.map(|p| format!("Partner holds {}. ", short(p.carrying.as_deref().unwrap_or("nothing")))).unwrap_or_default();
    format!("Orders, oldest first: {}\nPots: {}\nClean plates {clean}, dirty {dirty}. Chopped and waiting: {chopped}. {mate}", explain(&Kitchen { orders: &k.orders[..k.orders.len().min(3)], things: k.things, me: k.me, partner: k.partner, nav: k.nav, aboard: k.aboard }, avoid), stove.join("; "))
}
/// In plain words, what each order is still waiting for. Printed when there is nothing to do.
pub fn explain(k: &Kitchen, avoid: &Avoid) -> String {
    let field = k.nav.field(k.nav.cell(k.me.pos[0], k.me.pos[2])); let on = k.things.values().filter_map(|s| s.holds_id.flatten().map(|i| (i, s.id))).collect();
    let mut b = Brain { k, avoid, field, on, claimed: HashSet::new(), best: None, in_the_way: false, all: vec![] };
    if k.orders.is_empty() { return "no orders".into(); }
    b.wanted().into_iter().map(|(_, o, p, miss)| {
        let why: Vec<String> = miss.iter().map(|m| {
            if Brain::cooked_need(o, m).is_some() { let c = k.things.values().filter(|e| e.cook_step.is_some()).filter_map(|e| e.food.as_ref().map(|f| (f, e))).find(|(f, _)| f.contents().len() > 0 && f.state() != "Burnt"); return c.map_or(format!("{m} not started"), |(f, e)| if f.state() == "Cooked" { format!("{m} ready") } else { format!("{m} cooking {:.0}/{:.0}s", e.cook, e.cook_time) }); }
            let made = b.stations().any(|s| b.held(s).map_or(false, |i| i.food.as_ref().map_or(false, |f| f.parts() == [m.clone()]))); let raw = b.stations().any(|s| s.gives_chopped.as_ref() == Some(m) || s.gives_raw.as_ref() == Some(m) || b.held(s).map_or(false, |i| i.becomes.as_ref() == Some(m)));
            format!("{m} {}", if made || raw { "out of reach or taken" } else { "nowhere to be found" }) }).collect();
        format!("{}: {}{}", short(&o.name), if p.is_none() { "no plate; " } else { "" }, if why.is_empty() { "ready to serve".into() } else { why.join(", ") })
    }).collect::<Vec<_>>().join(" | ")
}
/// Seconds for crossing, letting the partner work on the cargo, and coming back.
const AWAY: f32 = 16.;
/// Seconds until food on the other shore burns, if nobody is there. 99: nothing to worry about.
pub fn burning_over_there(k: &Kitchen) -> f32 {
    let nothing = Avoid::default(); let b = Brain::new(k, &nothing);
    b.stations().filter(|s| s.heat.is_some() && !k.aboard.contains(&s.id) && b.way(s, false).is_none() && k.partner.map_or(true, |q| apart(&q.pos, &s.pos) > 9.)).filter_map(|s| b.held(s))
        .filter(|p| p.cook_time > 0. && p.food.as_ref().map_or(false, |f| !f.contents().is_empty() && f.state() != "Burnt")).map(|p| p.cook_time * 2. - p.cook).fold(99., f32::min)
}
/// May we take the raft and leave this side?
#[derive(Debug, PartialEq)]
pub enum Leave { Go, First(Step), Wait }
/// Food left on the heat with nobody around burns, and then the kitchen does.
pub fn leaving(k: &Kitchen, avoid: &Avoid) -> Leave {
    let b = Brain::new(k, avoid); let mut wait = false;
    for s in b.stations().filter(|s| s.heat.is_some() && b.can_reach(s)) {
        let Some(p) = b.held(s) else { continue }; let Some(f) = &p.food else { continue };
        if f.contents().is_empty() || f.state() == "Burnt" || k.partner.map_or(false, |q| apart(&q.pos, &s.pos) < 6.) { continue; }
        if p.cook_time > 0. && p.cook_time * 2. - p.cook >= AWAY { continue; } // cooks by itself, and we are back in time
        if f.state() == "Cooked" { return Leave::First(Step { at: s.id, act: Act::Pick, why: "take the food off the heat before leaving".into(), handover: false }); }
        wait = true;
    }
    if wait { Leave::Wait } else { Leave::Go }
}
/// Is the partner on the raft's shore, and about to use the raft: carrying something, or with his next move on it?
pub fn mate_needs_raft(k: &Kitchen) -> (bool, bool) {
    let (Some(p), Some(raft)) = (k.partner, k.things.values().find(|e| e.name.contains("ControlTerminal"))) else { return (false, false) }; let nothing = Avoid::default();
    let theirs = Kitchen { me: p, partner: Some(k.me), things: k.things, orders: k.orders, nav: k.nav, aboard: k.aboard }; let b = Brain::new(&theirs, &nothing); let here = b.way(raft, false).is_some() || b.stations().any(|s| k.aboard.contains(&s.id) && b.way(s, false).is_some());
    (here, here && (p.carrying.is_some() || decide(&theirs, &nothing).map_or(false, |s| k.aboard.contains(&s.at) || s.why.starts_with("plate up") || s.why.starts_with("load ") || s.why.starts_with("put Pot"))))
}
/// Is the partner on the other shore with empty hands and nothing he can do there? Then what is on the raft is worth more to him than to us.
pub fn mate_stuck(k: &Kitchen) -> bool {
    let Some(p) = k.partner else { return false }; if k.aboard.is_empty() || p.carrying.is_some() { return false; } let nothing = Avoid::default();
    if !Brain::new(k, &nothing).over_there() { return false; }
    decide(&Kitchen { me: p, partner: Some(k.me), things: k.things, orders: k.orders, nav: k.nav, aboard: k.aboard }, &nothing).is_none()
}
/// Is there food or a plate on the raft?
pub fn cargo(k: &Kitchen) -> bool { k.things.values().any(|s| k.aboard.contains(&s.id) && s.holds_id.flatten().and_then(|i| k.things.get(&i)).map_or(false, |i| i.plate.is_some() || i.food.is_some())) }
/// Is there anything on land we can walk to from here? False when we are on the raft and cannot step off on this side.
pub fn ashore(k: &Kitchen, avoid: &Avoid) -> bool { let b = Brain::new(k, avoid); b.stations().any(|s| !k.aboard.contains(&s.id) && b.way(s, false).is_some()) }
/// Does fighting this fire need the raft: to bring the extinguisher over, or to fetch it?
pub fn sail_to_fire(k: &Kitchen, avoid: &Avoid) -> bool {
    let b = Brain::new(k, avoid); let fires = b.fires(); if fires.is_empty() || k.me.carrying.is_some() { return false; }
    let home = b.stations().find(|s| b.held(s).map_or(false, |i| extinguisher(&i.name)));
    let Some(raft) = k.things.values().find(|e| e.name.contains("ControlTerminal")) else { return false }; let Some(home) = home else { return false }; // someone is carrying it: wait
    if fires.iter().any(|f| b.can_reach(f)) && b.can_reach(home) { return false; }
    let mid = { let x: Vec<f32> = b.stations().map(|s| s.pos[0]).collect(); (x.iter().cloned().fold(f32::MAX, f32::min) + x.iter().cloned().fold(f32::MIN, f32::max)) / 2. };
    let side = |x: f32| x > mid; let docked = side(raft.pos[0]);
    if k.aboard.contains(&home.id) { !fires.iter().any(|f| side(f.pos[0]) == docked) } // aboard: over to the fire, and stay there
    else { side(home.pos[0]) != docked }                                              // ashore: go to its side, and wait for it there
}
impl<'a> Brain<'a> {
    fn new(k: &'a Kitchen<'a>, avoid: &'a Avoid) -> Self {
        let field = k.nav.field(k.nav.cell(k.me.pos[0], k.me.pos[2])); let on = k.things.values().filter_map(|s| s.holds_id.flatten().map(|i| (i, s.id))).collect();
        Brain { k, avoid, field, on, claimed: HashSet::new(), best: None, in_the_way: false, all: vec![] }
    }
    /// Can the partner walk to this? Without a partner, or with a raft between us (handled elsewhere), assume so.
    fn mate_reaches(&self, s: &Entity) -> bool {
        let Some(p) = self.k.partner else { return true }; if !self.k.aboard.is_empty() { return true; } let n = self.k.nav; let f = n.field(n.cell(p.pos[0], p.pos[2]));
        n.reach(s).into_iter().any(|c| n.at(&f, c).is_some())
    }
    /// Does he get what we put there, now or after a ride?
    fn mate_gets(&self, s: &Entity) -> bool { s.ferry || self.mate_reaches(s) }
    /// A free counter that rides over to the partner is on our side now.
    fn ferry_here(&self) -> bool { self.free_counters().iter().any(|c| c.ferry) }
    /// Clean, empty plates on the partner's side of the kitchen.
    fn plates_over_there(&self) -> usize { self.stations().filter(|s| self.way(s, false).is_none()).filter_map(|s| self.held(s)).filter(|i| i.plate.is_some() && i.food.as_ref().map_or(true, |f| f.parts().is_empty())).count() }
    /// The partner has all the stoves and we have none.
    fn mate_cooks(&self) -> bool { let hot: Vec<_> = self.stations().filter(|s| s.heat.is_some()).collect(); !hot.is_empty() && !hot.iter().any(|s| self.way(s, false).is_some()) && hot.iter().any(|s| self.mate_reaches(s)) }
    /// Something we can get to is about to burn: no time to stand and wait.
    fn burns_here(&self) -> bool { self.stations().filter(|s| s.heat.is_some() && !s.fire && self.can_reach(s)).filter_map(|s| self.held(s)).filter_map(crate::skills::left).any(|t| t < 5.) }
    fn fires(&self) -> Vec<&'a Entity> { self.stations().filter(|s| s.fire || self.held(s).map_or(false, |i| i.fire)).collect() }
    /// Fire goes before everything. True when there is something for us to do about it (or to hold still for).
    fn firefighting(&mut self) -> bool {
        let fires = self.fires(); if fires.is_empty() { return false; }
        let me = self.k.me; let is_ext = |n: &Option<String>| n.as_deref().map_or(false, |n| extinguisher(n)); let near = |p: &[f32; 3]| fires.iter().map(|f| apart(p, &f.pos)).fold(f32::MAX, f32::min);
        let reach: Vec<u32> = fires.iter().filter(|f| self.can_reach(f)).map(|f| f.id).collect();
        // the free counter closest to the fire: where the extinguisher is handed on when the fire itself is out of reach
        let relay = self.free_counters().into_iter().map(|c| (near(&c.pos) - if self.k.aboard.contains(&c.id) { 20. } else { 0. }, c.id)).min_by(|a, b| a.0.total_cmp(&b.0));
        if is_ext(&me.carrying) {
            for id in &reach { self.offer(200., *id, Act::Spray, "put out the fire".into()); }
            if reach.is_empty() { if let Some((_, c)) = relay { self.offer(190., c, Act::Place, "pass the extinguisher towards the fire".into()); } }
            return self.best.is_some();
        }
        if self.k.partner.map_or(false, |p| is_ext(&p.carrying)) { return false; }
        let Some(home) = self.stations().find(|s| self.held(s).map_or(false, |i| extinguisher(&i.name))) else { return false }; if !self.can_reach(home) { return false; }
        if reach.is_empty() && (self.k.aboard.contains(&home.id) || !relay.map_or(false, |r| r.0 + 1.5 < near(&home.pos))) { return false; } // it is already as close as we can bring it
        // the nearer chef goes; if nobody has after a moment, so do we
        if !self.avoid.fire_waits && self.k.partner.map_or(false, |p| apart(&p.pos, &home.pos) + 0.3 < apart(&me.pos, &home.pos)) { return false; }
        if me.carrying.is_none() { self.offer(200., home.id, Act::Pick, "fire! get the extinguisher".into()); } else { for c in self.free_counters() { self.offer(200., c.id, Act::Place, "fire! drop everything".into()); } }
        self.best.is_some()
    }
    /// A plate whose food fits no current order, usually because its order ran out.
    fn orphan(&self, p: &Entity, food: Option<&Food>) -> bool { let have = food.map(|f| f.parts()).unwrap_or_default(); p.plate.is_some() && !have.is_empty() && !self.k.orders.iter().any(|o| o.food.as_ref().map_or(false, |f| missing(&f.parts(), &have).is_some())) }
    fn thing(&self, id: u32) -> Option<&'a Entity> { self.k.things.get(&id) }
    fn held(&self, s: &Entity) -> Option<&'a Entity> { s.holds_id.flatten().and_then(|i| self.k.things.get(&i)) }
    fn walk(&self, s: &Entity) -> Option<u32> { self.way(s, true) }
    fn way(&self, s: &Entity, partner_blocks: bool) -> Option<u32> {
        let n = self.k.nav;
        n.reach(s).into_iter().filter(|c| { let p = n.point(*c); !(partner_blocks && self.k.partner.map_or(false, |q| (q.pos[0] - p.0).hypot(q.pos[2] - p.1) < 0.95)) }).filter_map(|c| n.at(&self.field, c)).min()
    }
    fn offer(&mut self, value: f32, at: u32, act: Act, why: String) {
        if self.avoid.failed.contains(&(at, act)) { return; }
        if self.avoid.plan.leave.map_or(false, |j| if j == Duty::Serve { why.starts_with("serve ") } else { j.covers(&why) && !why.contains("for you to") && !why.contains("onto the raft") }) { return; } // leaving a job to the player still means bringing him what he needs for it
        if self.avoid.theirs.is_some() && value < 100. && crate::plan::job(&why) == self.avoid.theirs { return; }
        let value = if value < 95. && self.avoid.focus.as_ref().map_or(false, |f| why.contains(f.as_str()) && !why.contains("to chop") && !why.contains("to cook")) { (value + 40.).min(100.) } else { value };
        let Some(s) = self.thing(at) else { return }; let far = self.k.me.carry_id.is_some() && self.k.aboard.is_empty() && apart(&self.k.me.pos, &s.pos) > 3. && crate::skills::new("far");
        // the partner stands there now: with full hands and a long way to go, set out anyway, he will be gone by then
        let d = match (self.walk(s), self.way(s, false)) { (Some(d), _) => d, (None, Some(d)) if far => d + 60, (None, way) => { if way.is_some() { self.in_the_way = true; } return } };
        let theirs = self.k.partner.map_or(false, |p| act != Act::Place && apart(&p.pos, &s.pos) + 1.5 < apart(&self.k.me.pos, &s.pos)); // leave what is nearer to the partner to them, if there is other work
        let value = if value < 95. && self.k.me.carry_id.is_none() && self.avoid.plan.duty.map_or(false, |j| j.covers(&why)) { (value + 50.).min(100.) } else { value }; // still below saving food and fires
        let score = value - d as f32 * 0.05 - if theirs { 8. } else { 0. }; // ten cells of walking cost as much as five points
        self.all.push((score, Step { at, act, why: why.clone(), handover: false }));
        if self.best.as_ref().map_or(true, |b| score > b.0) { self.best = Some((score, Step { at, act, why, handover: false })); }
    }
    /// The one ingredient in the partner's hands, if that is what he carries.
    fn mate_brings(&self) -> Option<String> { if !crate::skills::new("double") { return None; } let p = self.k.partner?; let f = p.carry_food.as_ref()?.parts(); if f.len() == 1 && !p.carrying.as_ref().map_or(false, |c| c.contains("plate") || c.contains("utensil")) { f.into_iter().next() } else { None } }
    /// What is still to be fetched once the partner has put his in: the same ingredient twice spoils the batch.
    fn still(&self, mut miss: Vec<String>) -> Vec<String> { if let Some(i) = self.mate_brings().and_then(|b| miss.iter().position(|m| *m == b)) { miss.remove(i); } miss }
    /// What this bowl or pot will hold when we get there.
    /// Only if the partner's food belongs there: an egg does not go into a bowl that already has its egg.
    fn soon(&self, s: &Entity, mut c: Vec<String>, need: &[String]) -> Vec<String> { if let (Some(b), Some(p)) = (self.mate_brings(), self.k.partner) { if apart(&p.pos, &s.pos) < apart(&self.k.me.pos, &s.pos) { c.push(b); if crate::skills::new("bowls") && missing(need, &c).is_none() { c.pop(); } } } c }
    /// Is the partner on the way to this pot with the same food? It will be full before we get there; another empty one is better.
    fn mate_fills(&self, s: &Entity, part: &str) -> bool {
        if !crate::skills::new("pots") { return false; } let Some(p) = self.k.partner else { return false };
        p.carry_food.as_ref().map_or(false, |f| f.parts() == [part.to_string()]) && apart(&p.pos, &s.pos) < apart(&self.k.me.pos, &s.pos)
            && !self.stations().any(|o| o.id != s.id && apart(&p.pos, &o.pos) < apart(&p.pos, &s.pos) && self.held(o).zip(self.held(s)).map_or(false, |(a, b)| a.cook_step.is_some() && a.cook_step == b.cook_step && a.food.as_ref().map_or(true, |f| f.contents().is_empty()))) // he takes the one nearest to him
    }
    /// Half the job: when the partner is much closer to where this has to go (or we cannot get there at all), leave it on the way.
    fn hand_over(&mut self, value: f32, dest: &Entity, why: String) {
        let Some(p) = self.k.partner else { return }; let me = self.k.me; let mine = self.walk(dest).map(|d| d as f32 * 0.06); let theirs = apart(&p.pos, &dest.pos); // both in floor units
        if mine.map_or(false, |m| m < theirs * 1.3 + 6.) { return; }
        let near = |s: &Entity| apart(&s.pos, &p.pos) + apart(&s.pos, &dest.pos);
        let cut_off = self.way(dest, false).is_none(); // not just the partner standing in front of it
        // a conveyor that passes both of us carries it over
        if cut_off && self.k.aboard.is_empty() && !self.free_counters().iter().any(|c| self.mate_reaches(c)) && self.stations().any(|s| conveyor(s) && self.mate_reaches(s)) {
            let mut v: Vec<(u32, u32)> = self.stations().filter(|s| conveyor(s) && s.holds_id == Some(None)).filter_map(|s| self.walk(s).map(|d| (d, s.id))).collect(); v.sort();
            if let Some((_, c)) = v.into_iter().find(|c| !self.avoid.failed.contains(&(c.1, Act::Place))) { let before = self.best.as_ref().map(|b| b.0); self.offer(value, c, Act::Place, why.replace("leave", "send over")); if self.best.as_ref().map(|b| b.0) != before { if let Some(b) = &mut self.best { b.1.handover = true; } } return; }
        }
        // no counter that both of us can get to: throw it over
        if cut_off && me.carry_id.and_then(|i| self.thing(i)).map_or(false, Self::is_food_item) && self.k.aboard.is_empty() && !self.free_counters().iter().any(|c| self.mate_reaches(c)) {
            if self.mate_reaches(dest) && !self.avoid.failed.iter().any(|f| f.1 == Act::Throw) && self.best.as_ref().map_or(true, |b| value > b.0) { let to = if theirs < 9. { 0 } else { dest.id }; self.best = Some((value, Step { at: to, act: Act::Throw, why: why.replace("leave", "throw over"), handover: true })); }
            return;
        }
        let Some(c) = self.free_counters().into_iter().filter(|c| mine.is_some() || self.mate_gets(c)).filter(|c| mine.is_none() || apart(&c.pos, &dest.pos) + 1.5 < apart(&me.pos, &dest.pos)).min_by(|a, b| near(a).total_cmp(&near(b))) else { return };
        let before = self.best.as_ref().map(|b| b.0); self.offer(value, c.id, Act::Place, why);
        if self.best.as_ref().map(|b| b.0) != before { if let Some(b) = &mut self.best { b.1.handover = true; } }
    }
    /// Is this ingredient already waiting on a counter, or in the partner's hands?
    fn waiting_for_partner(&self, part: &str) -> bool {
        let is = |f: &Option<Food>| f.as_ref().map_or(false, |f| f.parts() == [part]);
        self.k.partner.map_or(false, |p| is(&p.carry_food)) || self.stations().any(|s| (is_counter(s) || conveyor(s) || s.holds_id == Some(Some(s.id))) && self.held(s).map_or(false, |i| Self::is_food_item(i) && is(&i.food)) && (conveyor(s) || self.mate_reaches(s)) && !(self.over_there() && !self.k.aboard.contains(&s.id) && self.can_reach(s)))
    }
    /// The raft is between us and the partner: what lies on our shore does not reach him by itself.
    fn over_there(&self) -> bool { !self.k.aboard.is_empty() && self.k.partner.map_or(false, |p| { let n = self.k.nav; n.at(&self.field, n.nearest_free(n.cell(p.pos[0], p.pos[2])).unwrap_or((0, 0))).is_none() }) }
    /// Has to be cooked, and there is no such stove on this shore.
    fn cooks_over_there(&self, part: &str) -> bool {
        !self.k.aboard.is_empty() && self.k.orders.iter().take(ORDERS_AHEAD).filter_map(|o| o.food.as_ref().map(|f| (o, f))).any(|(o, f)| f.parts().iter().filter_map(|l| Self::cooked_need(o, l)).any(|(step, of)| of.iter().flat_map(|x| x.parts()).any(|p| p == part)
            && !self.stations().any(|s| !self.k.aboard.contains(&s.id) && self.way(s, false).is_some() && self.held(s).map_or(false, |i| i.cook_step.as_deref() == Some(&step)))))
    }
    fn stations(&self) -> impl Iterator<Item = &'a Entity> + 'a { let t = self.k.things; t.values().filter(|e| e.holds_id.is_some() || e.gives.is_some()) }
    fn can_reach(&self, s: &Entity) -> bool { self.walk(s).is_some() }
    /// Things on reachable stations that nobody has claimed yet, nearest first.
    fn lying(&self, f: impl Fn(&Entity, &Entity) -> bool) -> Vec<(&'a Entity, &'a Entity)> {
        let mut v: Vec<_> = self.stations().filter_map(|s| self.held(s).map(|i| (s, i)))
            .filter(|(s, i)| !s.bin && !s.fire && !self.claimed.contains(&i.id) && !self.avoid.items.contains(&i.id) && !self.avoid.failed.contains(&(s.id, Act::Pick)) && f(s, i))
            .filter_map(|(s, i)| self.walk(s).map(|d| (d, s, i))).collect();
        v.sort_by_key(|x| (x.0, x.1.id)); v.into_iter().map(|x| (x.1, x.2)).collect()
    }
    /// Seconds left for this pot once we have walked there (his pace is about 4 units a second).
    fn burns_in(&self, s: &Entity, pot: &Entity) -> f32 { pot.cook_time * 2. - pot.cook - self.walk(s).unwrap_or(0) as f32 * 0.06 / 4. }
    /// Is this ingredient, on its own, already on the raft?
    fn has_aboard(&self, part: &str) -> bool { self.stations().any(|a| self.k.aboard.contains(&a.id) && self.held(a).map_or(false, |x| Self::is_food_item(x) && x.food.as_ref().map_or(false, |f| f.parts() == [part.to_string()]))) }
    /// Food on this shore, ready for a stove on the other one, and none of its kind on the raft yet.
    fn stove_food_waits(&self) -> bool { self.stations().any(|s| !self.k.aboard.contains(&s.id) && self.can_reach(s) && self.held(s).filter(|i| Self::is_food_item(i)).and_then(|i| i.food.as_ref()).map_or(false, |f| { let p = f.parts(); p.len() == 1 && self.cooks_over_there(&p[0]) && !self.has_aboard(&p[0]) })) }
    /// The last free place on the raft is kept for it.
    fn crowded(&self) -> bool { !self.k.aboard.is_empty() && self.stove_food_waits() && self.deck().len() < 2 }
    /// Free counters on the raft, within reach.
    fn deck(&self) -> Vec<&'a Entity> { self.free_counters().into_iter().filter(|c| self.k.aboard.contains(&c.id)).collect() }
    fn free_counters(&self) -> Vec<&'a Entity> {
        let mut v: Vec<_> = self.stations().filter(|s| is_counter(s) && !s.fire && s.holds_id == Some(None)).filter_map(|s| self.walk(s).map(|d| (d, s))).collect();
        v.sort_by_key(|x| (x.0, x.1.id)); v.into_iter().map(|x| x.1).collect()
    }
    fn is_food_item(i: &Entity) -> bool { i.plate.is_none() && i.cook_step.is_none() && i.dirty.is_none() && i.clean.is_none() }
    fn sauce(&self, part: &str) -> bool { let p = part.to_lowercase(); (p.contains("ketchup") || p.contains("mustard")) && self.k.things.values().any(|e| e.adds.is_some()) }
    /// Sauces come from a machine: hold the plate up to it, and press the button when it is set to the other one.
    fn sauces(&mut self, base: f32, o: &Order, name: &str, part: &str, plate: Option<(&'a Entity, Option<&'a Entity>)>) {
        let Some(m) = self.k.things.values().find(|e| e.adds.is_some()) else { return }; let now = m.adds.clone().unwrap_or_default();
        if now == part { if let Some((p, Some(st))) = plate { if self.can_reach(m) && p.food.as_ref().map_or(false, |f| !f.parts().is_empty()) { self.offer(base + 72., st.id, Act::Pick, format!("take {name} to the sauce")); } } return; }
        // some plate for this order has food on it, lacks this sauce, and has no use for the one that is set
        let needs = o.food.as_ref().map(|f| f.parts()).unwrap_or_default();
        let due = self.k.things.values().filter(|p| p.plate.is_some()).any(|p| { let have = p.food.as_ref().map(|f| f.parts()).unwrap_or_default(); !have.is_empty() && missing(&needs, &have).map_or(false, |l| l.iter().any(|x| x == part) && !l.contains(&now)) });
        if due { if let Some(b) = self.k.things.values().find(|e| crate::skills::sauce_button(e) && self.can_reach(e)) { self.offer(base + 71., b.id, Act::Use, format!("switch the sauce for {name}")); } }
    }
    /// Is there any way to get all of this in this kitchen?
    fn obtainable(&self, f: &Food) -> bool {
        match f {
            Food::Item(p) => self.sauce(p) || self.k.things.values().any(|e| e.gives_raw.as_ref() == Some(p) || e.gives_chopped.as_ref() == Some(p) || e.becomes.as_ref() == Some(p) || e.food.as_ref().map_or(false, |x| holds(x, p))) || [Some(self.k.me), self.k.partner].into_iter().flatten().any(|c| c.carry_food.as_ref().map_or(false, |x| holds(x, p))),
            Food::Mix { cook, of, .. } => of.iter().all(|x| self.obtainable(x)) && cook.as_ref().map_or(true, |c| self.k.things.values().any(|e| e.cook_step.as_ref() == Some(c))),
        }
    }
    fn plates(&self) -> usize { self.k.things.values().filter(|e| e.plate.is_some()).count() + self.k.things.values().filter_map(|e| e.clean).sum::<i32>().max(0) as usize }

    /// The plate for this order stands on the partner's side. What is on it, lies over there or is on its way there need not be made again.
    fn still_to_send(&mut self, o: &Order, needs: Vec<String>) -> Vec<String> {
        if !crate::skills::new("sent") || self.k.partner.is_none() || !self.k.aboard.is_empty() || !self.stations().any(|s| s.serve) { return needs; }
        let far: Vec<(&Entity, &Entity)> = self.stations().filter_map(|s| self.held(s).map(|i| (s, i))).filter(|(s, i)| !s.serve && !self.claimed.contains(&i.id) && self.way(s, false).is_none() && (conveyor(s) || self.mate_reaches(s))).collect();
        let mut left = needs.clone();
        let in_mates_hand = self.k.partner.filter(|p| p.carrying.is_some()).and_then(|p| p.carry_id).and_then(|i| self.thing(i)).filter(|i| i.plate.is_some());
        let plate = far.iter().map(|x| x.1).chain(in_mates_hand).filter(|i| i.plate.is_some() && i.dirty.is_none() && (o.plate.is_none() || i.plate == o.plate)).filter_map(|i| { let have = i.food.as_ref().map(|f| f.parts()).unwrap_or_default(); if have.is_empty() { None } else { missing(&needs, &have).map(|m| (m.len(), i.id, m)) } }).min_by_key(|x| (x.0, x.1));
        if let Some((_, id, m)) = plate { self.claimed.insert(id); left = m; }
        for (_, i) in far { if !Self::is_food_item(i) { continue; } if let Some([p]) = i.food.as_ref().map(|f| f.parts()).as_deref() { if i.becomes.is_none() { if let Some(k) = left.iter().position(|l| l == p) { left.remove(k); self.claimed.insert(i.id); } } } }
        left
    }
    /// Every order with its needs and the plate it is being built on.
    fn wanted(&mut self) -> Vec<(usize, &'a Order, Option<(&'a Entity, Option<&'a Entity>)>, Vec<String>)> { // (rank, order, (plate, its station), missing)
        let mut out = vec![]; let me = self.k.me;
        let mut list: Vec<&Order> = self.k.orders.iter().collect();
        if let Some(f) = self.avoid.plan.first.as_ref().map(|f| f.to_lowercase()) {
            let named = |o: &Order| o.name.to_lowercase().contains(&f); let by_name = list.iter().any(|o| named(o));
            list.sort_by_key(|o| !if by_name { named(o) } else { o.food.as_ref().map_or(false, |x| x.parts().iter().any(|p| p.to_lowercase().contains(&f))) });
        }
        // an order with something we cannot get (cream from a bottle, a sauce) must not hold up those we can finish
        let can: Vec<bool> = list.iter().map(|o| o.food.as_ref().map_or(false, |f| self.obtainable(f))).collect(); if can.contains(&true) { let mut i = can.into_iter(); list.retain(|_| i.next().unwrap()); }
        for (n, o) in list.into_iter().enumerate().take(ORDERS_AHEAD) {
            let Some(food) = &o.food else { continue }; let needs = food.parts(); let mut pick: Option<(usize, u32, &Entity, Option<&Entity>, Vec<String>)> = None;
            for p in self.k.things.values().filter(|e| e.plate.is_some() && (o.plate.is_none() || e.plate == o.plate) && !self.claimed.contains(&e.id)) {
                let theirs = self.k.partner.map_or(false, |c| c.carry_id == Some(p.id)); // the partner is building this one
                let in_hand = me.carry_id == Some(p.id); let st = if theirs { None } else { self.on.get(&p.id).and_then(|s| self.thing(*s)) }; // the station list may lag behind his hands
                if !in_hand && !theirs && !st.map_or(false, |s| !s.serve && s.sink.is_none() && self.can_reach(s)) { continue; }
                let have = if in_hand { me.carry_food.as_ref() } else if theirs { self.k.partner.and_then(|c| c.carry_food.as_ref()) } else { p.food.as_ref() }.map(|f| f.parts()).unwrap_or_default();
                let Some(m) = missing(&needs, &have) else { continue };
                if !m.is_empty() && !have.is_empty() && self.k.orders.iter().filter_map(|x| x.food.as_ref()).any(|f| missing(&f.parts(), &have).map_or(false, |l| l.is_empty())) { continue; } // it is already somebody's finished dish
                if !m.is_empty() && !in_hand && st.map_or(false, conveyor) { continue; } // riding past: nothing to build on
                let d = if in_hand || theirs { 0 } else { st.and_then(|s| self.walk(s)).unwrap_or(9999) };
                if pick.as_ref().map_or(true, |b| (have.len(), std::cmp::Reverse((d, p.id))) > (b.0, std::cmp::Reverse((b.1, b.2.id)))) { pick = Some((have.len(), d, p, st, m)); }
            }
            match pick { Some((_, _, p, st, m)) => { self.claimed.insert(p.id); out.push((n, o, Some((p, st)), m)); } None => { let left = self.still_to_send(o, needs); if !left.is_empty() { out.push((n, o, None, left)); } } }
        }
        out
    }
    fn cooked_need(o: &Order, label: &str) -> Option<(String, Vec<Food>)> { // the recipe part behind a label such as Pot[SushiRice]
        fn find(f: &Food, l: &str) -> Option<(String, Vec<Food>)> {
            match f { Food::Mix { cook: Some(c), of, .. } if f.parts() == [l] => Some((c.clone(), of.clone())), Food::Mix { of, .. } => of.iter().find_map(|x| find(x, l)), _ => None }
        }
        o.food.as_ref().and_then(|f| find(f, label))
    }

    fn hands_free(&mut self) {
        for s in self.stations() { // work already lying in front of us
            if s.sink.unwrap_or(0) > 0 { let v = if self.plates() < 2 { 82. } else { 42. }; self.offer(v, s.id, Act::Use, "wash plates".into()); }
            if let Some(i) = self.held(s) {
                if i.dirty.unwrap_or(0) > 0 && s.sink.is_none() && (!crate::skills::new("nowhere") || self.leads(s, |d| d.sink.is_some())) { let v = if self.plates() < 2 { 80. } else { 41. }; self.offer(v, s.id, Act::Pick, "take dirty plates".into()); }
                let spare = self.k.things.values().filter(|p| p.plate.is_some() && p.food.as_ref().map_or(true, |f| f.parts().is_empty())).count();
                if self.orphan(i, i.food.as_ref()) && self.stations().any(|b| b.bin && self.can_reach(b)) { self.offer(if spare == 0 { 76. } else { 38. }, s.id, Act::Pick, "clear a plate nobody ordered".into()); }
                if i.cook_step.is_some() && Self::spoiled(i.food.as_ref()) && (!crate::skills::new("nowhere") || self.leads(s, |d| d.bin)) { self.offer(66., s.id, Act::Pick, "clear a spoiled bowl".into()); }
                if self.wrong_mix(i, i.food.as_ref()) && self.stations().any(|b| b.bin && self.can_reach(b)) {
                    if s.id != i.id { self.offer(64., s.id, Act::Pick, "clear a wrong mix".into()); }
                    else if i.food.as_ref().map_or(false, |f| f.state() == "Cooked") { if let Some((c, _)) = self.lying(|c, p| p.plate.is_some() && !c.serve && p.dirty.unwrap_or(0) == 0 && p.food.as_ref().map_or(true, |f| f.parts().is_empty())).first() { self.offer(64., c.id, Act::Pick, "a plate for the wrong mix".into()); } }
                }
                if i.cook_step.is_some() && s.id != i.id && i.food.as_ref().map_or(false, |f| f.state() == "Burnt") { if !crate::skills::new("nowhere") || self.leads(s, |d| d.bin) { self.offer(60., s.id, Act::Pick, "clear a burnt pot".into()); } }
                // nearly burning and nobody has plated it: lifting it off the heat stops it
                else if i.cook_step.is_some() && s.heat.is_some() && s.id != i.id && i.cook_time > 0. && i.cook >= i.cook_time && self.burns_in(s, i) < 5. + 1.2 * self.avoid.care as f32 { self.offer(108., s.id, Act::Pick, "save food from burning".into()); }
            }
        }
        // while the raft is here: chopped food whose stove is on the other shore goes aboard, one of each kind
        // no room for it: take something loose off that nobody has to cook over there
        if self.stove_food_waits() && self.deck().is_empty() && self.free_counters().iter().any(|c| !self.k.aboard.contains(&c.id)) {
            for (s, i) in self.lying(|s, i| self.k.aboard.contains(&s.id) && Self::is_food_item(i) && !extinguisher(&i.name)) { if i.food.as_ref().map_or(true, |f| f.parts().iter().all(|p| !self.cooks_over_there(p))) { self.offer(87., s.id, Act::Pick, "make room on the raft".into()); break; } }
        }
        if !self.deck().is_empty() { for (s, i) in self.lying(|s, i| !self.k.aboard.contains(&s.id) && Self::is_food_item(i) && i.food.is_some()) {
            let Some(p) = i.food.as_ref().map(|f| f.parts()).filter(|p| p.len() == 1).map(|p| p[0].clone()) else { continue };
            if self.cooks_over_there(&p) && !self.stations().any(|a| self.k.aboard.contains(&a.id) && self.held(a).map_or(false, |x| Self::is_food_item(x) && x.food.as_ref().map_or(false, |f| f.parts() == [p.clone()]))) { self.offer(86., s.id, Act::Pick, format!("load {p} onto the raft to cook")); }
        } }
        if self.ferry_here() && self.mate_cooks() && self.plates_over_there() < 2 {
            if let Some((s, _)) = self.lying(|s, i| !s.ferry && (i.clean.unwrap_or(0) > 0 || i.plate.is_some() && i.dirty.is_none() && i.food.as_ref().map_or(true, |f| f.parts().is_empty()))).first() { self.offer(96., s.id, Act::Pick, "a clean plate for the other side".into()); } }
        for (n, o, plate, miss) in self.wanted() {
            let base = -(n as f32) * 9.; let name = short(&o.name);
            if miss.is_empty() {
                if let Some((p, Some(st))) = plate {
                    if self.stations().any(|s| s.serve && self.way(s, false).is_some()) { if self.stations().any(|s| s.serve && self.can_reach(s) && !self.avoid.failed.contains(&(s.id, Act::Place))) { self.offer(base + 100., st.id, Act::Pick, format!("serve {name}")); } }
                    // the way there opens and closes: cook on, and set out just before it opens
                    else if let Some(t) = self.avoid.gate { if t <= 5. && !self.burns_here() { self.offer(base + 100., st.id, Act::Pick, format!("serve {name}")); } else if t >= 99. { self.offer(base + 58., st.id, Act::Pick, format!("serve {name}")); } }
                    // the hatch is on the partner's side: bring it to them, once
                    else if !self.k.aboard.contains(&st.id) && !self.deck().is_empty() { self.offer(base + 70., st.id, Act::Pick, format!("load {name} onto the raft")); }
                    else if self.k.aboard.is_empty() && !self.avoid.items.contains(&p.id) && self.k.partner.map_or(false, |q| apart(&q.pos, &st.pos) > 3.) && !st.ferry && self.stations().any(|s| s.serve && self.mate_reaches(s)) && self.free_counters().iter().any(|c| self.mate_gets(c)) { self.offer(if self.ferry_here() { 104. - n as f32 } else { base + 70. }, st.id, Act::Pick, format!("bring you {name} to serve")); }
                }
                continue;
            }
            if plate.is_none() { // bring out a clean plate
                if let Some((s, _)) = self.lying(|_, i| i.clean.unwrap_or(0) > 0).first() { if !self.free_counters().is_empty() { self.offer(base + 55., s.id, Act::Pick, format!("get a plate for {name}")); } }
            }
            let before = self.best.as_ref().map(|b| b.0); let left: Vec<String> = miss.clone(); let on_deck = !self.deck().is_empty();
            for part in miss {
                if self.k.partner.map_or(false, |p| p.carry_food.as_ref().map_or(false, |f| p.carry_id.and_then(|i| self.thing(i)).map_or(true, |i| i.plate.is_none()) && f.parts() == [part.clone()])) { continue; } // already in the partner's hands
                if self.sauce(&part) { self.sauces(base, o, name, &part, plate); }
                else if let Some((step, of)) = Self::cooked_need(o, &part) { self.cook(base, name, &part, &step, &of, plate); }
                else if let Some(ready) = self.source(&part) { if plate.map_or(false, |p| p.1.is_some()) { self.offer(base + 74., ready, Act::Pick, format!("{part} for {name}")); } }
                else { self.prepare(base + 62., &part, name); }
            }
            // the plate is on the partner's side and what it lacks lies here
            if plate.is_none() && self.k.aboard.is_empty() && self.k.partner.is_some() && self.stations().any(|s| self.held(s).map_or(false, |i| i.plate.is_some() && i.plate == o.plate) && !conveyor(s) && self.way(s, false).is_none() && self.mate_reaches(s)) {
                for part in &left { if Self::cooked_need(o, part).is_some() || self.waiting_for_partner(part) { continue; }
                    let here = self.lying(|s, i| !conveyor(s) && Self::is_food_item(i) && i.food.as_ref().map_or(false, |f| f.parts() == [part.clone()])).first().map(|x| x.0.id).or_else(|| self.stations().filter(|s| s.gives_raw.as_ref() == Some(part)).filter_map(|s| self.walk(s).map(|d| (d, s.id))).min().map(|x| x.1));
                    if let Some(at) = here { self.offer(base + 46., at, Act::Pick, format!("{part} for you to plate")); } }
            }
            // The rest is on the other shore: load what we have onto the raft.
            if on_deck && self.best.as_ref().map(|b| b.0) == before {
                match plate {
                    Some((_, Some(st))) if !self.k.aboard.contains(&st.id) => self.offer(base + 58., st.id, Act::Pick, format!("load {name} onto the raft")),
                    None => for part in left {
                        let here = self.lying(|_, i| Self::is_food_item(i) && i.food.as_ref().map_or(false, |f| f.parts() == [part.clone()]));
                        if self.has_aboard(&part) || self.crowded() { continue; }
                        if let Some((s, i)) = here.first() { self.claimed.insert(i.id); self.offer(base + 45., s.id, Act::Pick, format!("load {part} onto the raft")); }
                    },
                    _ => {}
                }
            }
        }
    }
    /// There is a raft, and it lies at the other shore: nothing to load or board, so time to prepare.
    fn raft_away(&self) -> bool { !self.k.aboard.is_empty() && self.k.things.values().find(|e| e.name.contains("ControlTerminal")).map_or(false, |t| self.way(t, false).is_none()) && self.deck().is_empty() }
    /// Nothing to do for the current plates: chop ahead for the orders on the list, and clear full boards so that there is room to.
    fn stock_up(&mut self) {
        const AHEAD: usize = 2;
        let mut parts: Vec<String> = self.k.orders.iter().filter_map(|o| o.food.as_ref()).flat_map(|f| { fn raw(f: &Food) -> Vec<String> { match f { Food::Item(n) => vec![n.clone()], Food::Mix { of, .. } => of.iter().flat_map(raw).collect() } } raw(f) }).collect();
        parts.sort(); parts.dedup();
        let boards: Vec<_> = self.stations().filter(|s| s.chop_board && self.can_reach(s)).collect(); if boards.is_empty() { return; }
        let land = self.free_counters().iter().filter(|c| !self.k.aboard.contains(&c.id)).count();
        let mate = self.k.partner.map(|p| p.pos);
        for s in &boards { if let Some(i) = self.held(s) {
            if mate.map_or(false, |p| apart(&p, &s.pos) < 1.6) || self.avoid.items.contains(&i.id) { continue; }
            if i.becomes.is_some() { self.offer(16., s.id, Act::Use, "chop ahead".into()); }
            else if Self::is_food_item(i) && i.food.is_some() && land > 1 && boards.iter().all(|b| b.holds_id != Some(None)) { self.offer(14., s.id, Act::Pick, "clear a board".into()); }
        } }
        if !boards.iter().any(|b| b.holds_id == Some(None)) || land == 0 { return; }
        for part in parts {
            let have = self.k.things.values().filter(|i| Self::is_food_item(i) && (i.becomes.as_ref() == Some(&part) || i.food.as_ref().map_or(false, |f| f.parts() == [part.clone()]))).count();
            if have >= AHEAD { continue; }
            if let Some((_, id)) = self.stations().filter(|s| s.gives_raw.is_none() && s.gives_chopped.as_ref() == Some(&part)).filter_map(|s| self.walk(s).map(|d| (d, s.id))).min() { self.offer(12. - have as f32 * 3., id, Act::Pick, format!("{part} to chop ahead")); }
        }
    }
    /// A ready ingredient: lying around, or straight from a crate. Claims it.
    fn source(&mut self, part: &str) -> Option<u32> {
        if let Some((s, i)) = self.lying(|_, i| Self::is_food_item(i) && i.food.as_ref().map_or(false, |f| f.parts() == [part])).first() { self.claimed.insert(i.id); return Some(s.id); }
        self.stations().filter(|s| s.gives_raw.as_deref() == Some(part) && s.holds_id != Some(Some(0))).filter_map(|s| self.walk(s).map(|d| (d, s.id))).min().map(|x| x.1)
    }
    /// Not ready yet: chop it, or bring it to a board.
    fn prepare(&mut self, value: f32, part: &str, name: &str) {
        if self.k.partner.and_then(|p| p.carry_id).and_then(|i| self.thing(i)).map_or(false, |i| i.becomes.as_deref() == Some(part)) { return; } // the partner is bringing it to a board
        let raw = |i: &Entity| Self::is_food_item(i) && i.becomes.as_deref() == Some(part);
        let mate = self.k.partner.map(|p| p.pos);
        if let Some((s, i)) = self.lying(|s, i| s.chop_board && raw(i)).first() {
            if mate.map_or(false, |p| apart(&p, &s.pos) < 1.6) { self.claimed.insert(i.id); return; } // the partner is working there
            self.claimed.insert(i.id); self.offer(value + 6., s.id, Act::Use, format!("chop {part} for {name}")); return; }
        if !self.stations().any(|s| s.chop_board && self.way(s, false).is_some()) { // all the boards are on the partner's side: get it to them
            if !self.k.aboard.is_empty() || !self.stations().any(|s| s.chop_board && self.mate_reaches(s)) { return; }
            if self.stations().any(|s| self.held(s).map_or(false, |i| raw(i)) && (conveyor(s) || self.mate_reaches(s) && !self.can_reach(s))) { return; } // they have one already, or it is on its way
            let at = self.lying(|_, i| raw(i)).first().map(|(s, _)| s.id).or_else(|| self.stations().filter(|s| s.gives_raw.is_none() && s.gives_chopped.as_deref() == Some(part)).filter_map(|s| self.walk(s).map(|d| (d, s.id))).min().map(|x| x.1));
            if let Some(at) = at { self.offer(value, at, Act::Pick, format!("{part} for you to chop")); } return;
        }
        if !self.stations().any(|s| s.chop_board && s.holds_id == Some(None) && self.can_reach(s)) { return; }
        if let Some((s, i)) = self.lying(|s, i| !s.chop_board && raw(i)).first() { self.claimed.insert(i.id); self.offer(value, s.id, Act::Pick, format!("{part} to chop for {name}")); return; }
        if let Some((_, id)) = self.stations().filter(|s| s.gives_raw.is_none() && s.gives_chopped.as_deref() == Some(part)).filter_map(|s| self.walk(s).map(|d| (d, s.id))).min() { self.offer(value, id, Act::Pick, format!("{part} to chop for {name}")); }
    }
    fn cook(&mut self, base: f32, name: &str, label: &str, step: &str, of: &[Food], plate: Option<(&'a Entity, Option<&'a Entity>)>) {
        let base = if plate.is_none() { base - 25. } else { base }; // without a plate it would only burn
        if let [Food::Mix { mix: Some(_), of: inner, .. }] = of { // batter: bowl, mixer, then oven or pan
            let ready = self.lying(|_, i| i.cook_step.as_deref() == Some(step) && i.food.as_ref().map_or(false, |f| f.parts() == [label])).first().map(|x| x.1.id);
            if let Some(id) = ready { self.claimed.insert(id); if let Some((_, Some(st))) = plate { self.offer(base + 88., st.id, Act::Pick, format!("plate up {label} for {name}")); } return; }
            let batter = of[0].parts(); if self.lying(|s, i| s.heat.is_some() && i.cook_step.as_deref() == Some(step) && i.food.as_ref().map_or(false, |f| f.contents().iter().flat_map(|x| x.parts()).collect::<Vec<_>>() == batter)).first().map(|x| self.claimed.insert(x.1.id)).is_some() { return; } // baking
            self.mix(base, name, &batter, inner, step); return;
        }
        let need: Vec<String> = of.iter().flat_map(|f| f.parts()).collect();
        let pots = self.lying(|_, i| i.cook_step.as_deref() == Some(step));
        if let Some((_, pot)) = pots.iter().find(|(_, p)| p.food.as_ref().map_or(false, |f| f.parts() == [label])) { // done: bring the plate to it
            let fixed = pots.iter().any(|(s, p)| s.id == p.id && p.id == pot.id); // it cannot be lifted off the heat: only a plate saves it
            // the plate is waiting and there is time to fetch it: straight onto it, not to a counter and back
            let stove = pots.iter().find(|x| x.1.id == pot.id).map(|x| x.0).filter(|s| s.heat.is_some()); let rush = match (stove, plate) { (Some(s), Some((_, Some(st)))) if pot.cook_time > 0. => { let left = pot.cook_time * 2. - pot.cook; let way = self.walk(st).unwrap_or(0) as f32 * 0.06 / 4. + apart(&st.pos, &s.pos) / 4. + 1.5; left > way && self.burns_in(s, pot) < 5. + 1.2 * self.avoid.care as f32 } _ => false };
            self.claimed.insert(pot.id); if let Some((_, Some(st))) = plate { self.offer(if rush { 109. } else if fixed { base + 97. } else { base + 88. }, st.id, Act::Pick, format!("plate up {label} for {name}")); } return;
        }
        let inside = |p: &Entity| p.food.as_ref().filter(|f| f.state() != "Burnt").map(|f| f.contents().iter().flat_map(|x| x.parts()).collect::<Vec<_>>());
        let mut open: Vec<_> = pots.iter().filter_map(|(s, p)| inside(p).and_then(|c| missing(&need, &c).map(|m| (*s, *p, m, c.len())))).collect();
        open.sort_by_key(|x| (std::cmp::Reverse(x.3), x.0.heat.is_none())); // fullest first, then those already on the heat
        if open.is_empty() && pots.is_empty() { // the stove is on the partner's side: get the ingredients ready for them
            let far = self.stations().filter(|s| s.heat.is_some() && self.way(s, false).is_none()).filter_map(|s| self.held(s)).filter(|p| p.cook_step.as_deref() == Some(step) && !self.claimed.contains(&p.id)).filter_map(|p| inside(p).and_then(|c| missing(&need, &c)).map(|m| (m.len(), p.id, m))).min_by_key(|x| (x.0, x.1));
            let Some((_, id, miss)) = far else { return }; self.claimed.insert(id);
            for m in miss {
                if self.waiting_for_partner(&m) { continue; }
                if let Some((s, i)) = self.lying(|s, i| s.chop_board && Self::is_food_item(i) && i.food.as_ref().map_or(false, |f| f.parts() == [m.clone()])).first() { self.claimed.insert(i.id); self.offer(base + 60., s.id, Act::Pick, format!("{m} for you to cook")); }
                else if let Some((_, c)) = self.stations().filter(|s| s.gives_raw.as_deref() == Some(&m)).filter_map(|s| self.walk(s).map(|d| (d, s.id))).min() { self.offer(base + 48., c, Act::Pick, format!("{m} for you to cook")); }
                else { self.prepare(base + 52., &m, name); }
            }
            return;
        }
        let Some((s, pot, miss, filled)) = open.into_iter().next() else { return }; self.claimed.insert(pot.id);
        // recipes with several ingredients: finish the pot that is begun before starting another, or the first ones cook alone and burn
        if filled == 0 && need.len() > 1 && self.k.things.values().any(|p| p.id != pot.id && p.cook_step.as_deref() == Some(step) && inside(p).map_or(false, |c| !c.is_empty() && missing(&need, &c).map_or(false, |m| !m.is_empty()))) { return; }
        if miss.is_empty() || s.heat.is_none() && !Self::half(pot) { if s.heat.is_none() && self.stations().any(|h| !h.fire && h.heat.is_some() && h.heat == pot.needs && h.holds_id == Some(None) && self.can_reach(h)) { self.offer(base + 77., s.id, Act::Pick, format!("put {label} on the heat")); } return; }
        for m in if need.len() > 1 { self.still(miss) } else { miss } { if let Some(id) = self.source(&m) { self.offer(base + 78., id, Act::Pick, format!("{m} to cook for {name}")); } else { self.prepare(base + 70., &m, name); } }
    }

    /// What a mixing bowl holds, and whether it is mixed.
    fn bowl(i: &Entity) -> Option<(Vec<String>, bool)> { if i.plate.is_some() { return None; } let look = |f: &Food| match f { Food::Mix { mix: Some(m), of, cook: None, .. } => Some((of.iter().flat_map(|x| x.parts()).collect::<Vec<_>>(), m == "Mixed" && !of.is_empty())), _ => None };
        match &i.food { Some(Food::Mix { cook: Some(_), state: Some(st), of, .. }) if st == "Raw" && i.cook <= 0. && of.len() == 1 => look(&of[0]), Some(f) => look(f), None => None } }
    /// Is it worth picking this up at all? Only if we can get to where it has to go, or bring it closer to a partner who can; otherwise it is just put down again.
    fn leads(&self, s: &Entity, to: impl Fn(&Entity) -> bool) -> bool { !self.k.aboard.is_empty() || self.stations().any(|d| to(d) && !self.avoid.failed.contains(&(d.id, Act::Place)) && self.way(d, false).is_some()) || !self.mate_reaches(s) && self.stations().any(|d| to(d) && self.mate_reaches(d)) }
    /// Cooked, but something is still missing: it would burn on the heat, so the rest goes in where it stands.
    fn half(i: &Entity) -> bool { crate::skills::new("half") && i.food.as_ref().map_or(false, |f| f.state() == "Cooked" && !f.contents().is_empty()) }
    /// Two dishes in one pot: nobody orders that, and the pot stays useless until it is emptied.
    fn wrong_mix(&self, i: &Entity, food: Option<&Food>) -> bool { if !crate::skills::new("clash") || i.cook_step.is_none() || self.avoid.recipes.is_empty() { return false; } let Some(f) = food else { return false }; if f.state() == "Burnt" { return false; } let v = crate::game::inside(f); v.len() > 1 && !crate::game::fits(&self.avoid.recipes, &v) }
    /// Mixed for too long: only good for the bin.
    fn spoiled(f: Option<&Food>) -> bool { fn over(f: &Food) -> bool { match f { Food::Mix { mix: Some(m), of, .. } if m.starts_with("Over") && !of.is_empty() => true, Food::Mix { of, .. } => of.iter().any(over), _ => false } } f.map_or(false, over) }
    /// Batter: fill a bowl on the mixer, let it run, then on to the oven or the pan.
    fn mix(&mut self, base: f32, name: &str, batter: &[String], inner: &[Food], step: &str) {
        let need: Vec<String> = inner.iter().flat_map(|f| f.parts()).collect();
        let mut v: Vec<(&Entity, &Entity, Vec<String>, usize, bool)> = self.lying(|_, i| Self::bowl(i).is_some()).into_iter().filter(|(_, i)| !Self::spoiled(i.food.as_ref())).filter_map(|(s, i)| { let (c, mixed) = Self::bowl(i)?; missing(&need, &c).map(|m| (s, i, m, c.len(), mixed)) }).collect();
        v.sort_by_key(|x| (std::cmp::Reverse(x.3), !mixer(x.0))); let Some((s, i, miss, filled, mixed)) = v.into_iter().next() else { return }; self.claimed.insert(i.id);
        // one bowl at a time: the mixer runs from the first ingredient on
        if filled == 0 && self.k.things.values().any(|o| o.id != i.id && Self::bowl(o).map_or(false, |b| !b.0.is_empty() && !b.1) && !Self::spoiled(o.food.as_ref())) { return; }
        if mixed && miss.is_empty() {
            let there = if i.cook_step.as_deref() == Some(step) { self.stations().any(|h| h.heat.is_some() && h.heat == i.needs && !h.fire && h.holds_id == Some(None) && self.can_reach(h)) } else { self.empty_cooker(step).is_some() };
            if there && s.heat.is_none() { self.offer(base + 85., s.id, Act::Pick, format!("bake {} for {name}", short(&batter[0]))); } return;
        }
        if !mixer(s) && miss.len() == need.len() { if self.stations().any(|m| mixer(m) && m.holds_id == Some(None) && self.can_reach(m)) { self.offer(base + 79., s.id, Act::Pick, format!("take the bowl to the mixer for {name}")); return; } }
        for m in self.still(miss) { if let Some(id) = self.source(&m) { self.offer(base + 78., id, Act::Pick, format!("{m} to mix for {name}")); } else { self.prepare(base + 70., &m, name); } }
    }
    /// An empty pan or pot of this kind on the stove.
    fn empty_cooker(&self, step: &str) -> Option<&'a Entity> { self.lying(|s, i| s.heat.is_some() && i.cook_step.as_deref() == Some(step) && Self::bowl(i).is_none() && i.food.as_ref().map_or(true, |f| f.contents().is_empty())).first().map(|x| x.0) }

    fn hands_full(&mut self) {
        let me = self.k.me; let item = me.carry_id.and_then(|i| self.thing(i)).cloned().unwrap_or_default(); let food = me.carry_food.as_ref(); let what = short(me.carrying.as_deref().unwrap_or("")).to_string();
        let parts = food.map(|f| f.parts()).unwrap_or_default(); let wanted = self.wanted();
        let for_stove = Self::is_food_item(&item) && parts.len() == 1 && self.cooks_over_there(&parts[0]); let keep_off = !for_stove && (self.crowded() || Self::is_food_item(&item) && parts.len() == 1 && self.has_aboard(&parts[0]));
        if for_stove { for c in self.deck() { self.offer(120., c.id, Act::Place, format!("load {what} onto the raft")); } }
        if item.dirty.is_some() { for s in self.stations().filter(|s| s.sink.is_some()) { self.offer(90., s.id, Act::Place, "dirty plates to the sink".into()); }
            if self.best.is_none() && crate::skills::new("nowhere") && !self.stations().any(|s| s.sink.is_some() && self.way(s, false).is_some()) { if let Some(s) = self.stations().find(|s| s.sink.is_some() && self.mate_reaches(s)) { self.hand_over(80., s, "leave dirty plates for you to wash".into()); } } }
        else if item.plate.is_some() {
            // this plate serves any order it fits, not only the one it was counted for: otherwise he picks it up for one and drops it for another
            for (n, o, plate, _) in &wanted {
                let Some(needs) = o.food.as_ref().map(|f| f.parts()) else { continue }; let Some(miss) = missing(&needs, &parts) else { continue }; if o.plate.is_some() && o.plate != item.plate { continue; }
                if plate.map_or(false, |p| Some(p.0.id) != me.carry_id && p.0.food.as_ref().map_or(0, |f| f.parts().len()) > parts.len()) { continue; } // that order has a fuller plate already
                if !miss.is_empty() && !parts.is_empty() && self.k.orders.iter().filter_map(|x| x.food.as_ref()).any(|f| missing(&f.parts(), &parts).map_or(false, |l| l.is_empty())) { continue; } // finished for another order
                let base = -(*n as f32) * 9.; let name = short(&o.name);
                if miss.is_empty() { for s in self.stations().filter(|s| s.serve) { self.offer(base + 100., s.id, Act::Place, format!("serve {name}")); }
                    if !self.stations().any(|s| s.serve && self.way(s, false).is_some()) { if let (Some(h), Some(t)) = (self.stations().find(|s| s.serve), self.avoid.gate) { if (t <= 7. || t >= 99.) && !self.burns_here() && !self.avoid.failed.contains(&(h.id, Act::Place)) { let v = base + 100.; if self.best.as_ref().map_or(true, |b| v > b.0) { self.best = Some((v, Step { at: h.id, act: Act::Place, why: format!("serve {name}"), handover: false })); } } }
                        else if let Some(h) = self.stations().find(|s| s.serve) { self.hand_over(base + 90., h, format!("leave {name} for you to serve")); } } }
                for m in &miss { if !parts.is_empty() { for d in self.k.things.values().filter(|d| d.adds.as_ref() == Some(m)) { self.offer(base + 88., d.id, Act::Place, format!("{m} onto the plate")); } }
                    if Self::cooked_need(o, m).is_some() { for (s, p) in self.lying(|_, i| i.cook_step.is_some()) { if p.food.as_ref().map_or(false, |f| f.parts() == [m.clone()]) { self.offer(base + 90., s.id, Act::Place, format!("{m} onto the plate")); } } } }
            }
            if parts.is_empty() && self.mate_cooks() && self.plates_over_there() < 2 { for c in self.free_counters().into_iter().filter(|c| c.ferry) { self.offer(88., c.id, Act::Place, "send a clean plate over".into()); } }
            if parts.is_empty() { for (s, i) in self.lying(|s, i| s.id == i.id && i.food.as_ref().map_or(false, |f| f.state() == "Cooked")) { if self.wrong_mix(i, i.food.as_ref()) { self.offer(62., s.id, Act::Place, "take out the wrong mix".into()); } } }
            if self.orphan(&item, food) { for s in self.stations().filter(|s| s.bin) { self.offer(85., s.id, Act::Place, "empty the plate".into()); } }
        } else if self.wrong_mix(&item, food) { for s in self.stations().filter(|s| s.bin) { self.offer(90., s.id, Act::Place, "throw out the wrong mix".into()); }
        } else if item.cook_step.is_some() && Self::spoiled(food) { for s in self.stations().filter(|s| s.bin) { self.offer(90., s.id, Act::Place, "throw out the spoiled batter".into()); }
        } else if let Some((c, mixed)) = Self::bowl(&Entity { food: me.carry_food.clone(), ..item.clone() }) { // a mixing bowl
            if !mixed { for s in self.stations().filter(|s| mixer(s) && s.holds_id == Some(None)) { self.offer(86., s.id, Act::Place, "bowl to the mixer".into()); } }
            else { let mine = format!("Mixer[{}]", { let mut v = c.clone(); v.sort(); v.join("+") });
                for (n, o, _, miss) in &wanted { for m in miss { if let Some((step, of)) = Self::cooked_need(o, m) { if of.len() != 1 || of[0].parts() != [mine.clone()] { continue; } let v = 90. - *n as f32 * 9.;
                    if item.cook_step.as_deref() == Some(&step) { for s in self.stations().filter(|s| !s.fire && s.heat.is_some() && s.heat == item.needs && s.holds_id == Some(None)) { self.offer(v, s.id, Act::Place, format!("into the oven for {}", short(&o.name))); } }
                    else if let Some(s) = self.empty_cooker(&step) { self.offer(v, s.id, Act::Place, format!("pour the batter for {}", short(&o.name))); } } } } }
        } else if item.cook_step.is_some() {
            if food.map_or(false, |f| f.state() == "Burnt") { for s in self.stations().filter(|s| s.bin) { self.offer(90., s.id, Act::Place, "throw out burnt food".into()); } }
            if !parts.is_empty() && food.map_or(false, |f| f.state() == "Cooked") { // pour it onto a plate that needs it
                for (n, o, plate, miss) in &wanted { if let (Some((_, Some(st))), true) = (plate, miss.contains(&parts[0])) { self.offer(92. - *n as f32 * 9., st.id, Act::Place, format!("pour {what} for {}", short(&o.name))); } }
            } else if food.map_or(true, |f| f.state() != "Burnt") { for s in self.stations().filter(|s| !s.fire && s.heat.is_some() && s.heat == item.needs && s.holds_id == Some(None)) { self.offer(80., s.id, Act::Place, format!("{what} back on the heat")); } }
        } else {
            for (n, o, plate, miss) in &wanted {
                let base = -(*n as f32) * 9.; let name = short(&o.name);
                if parts.len() == 1 && plate.is_none() && self.k.aboard.is_empty() && o.food.as_ref().map_or(false, |f| f.parts().contains(&parts[0])) {
                    if let Some(st) = self.stations().find(|s| self.held(s).map_or(false, |i| i.plate.is_some() && i.plate == o.plate) && !conveyor(s) && self.way(s, false).is_none() && self.mate_reaches(s)) { self.hand_over(base + 60., st, format!("leave {what} for you to plate")); }
                }
                if parts.len() == 1 {
                    if let (Some((_, Some(st))), true) = (plate, miss.contains(&parts[0])) { self.offer(base + 80., st.id, Act::Place, format!("{what} onto the plate for {name}")); self.hand_over(base + 76., st, format!("leave {what} for you to plate")); }
                    for m in miss { if let Some((step, of)) = Self::cooked_need(o, m) {
                        if let [Food::Mix { mix: Some(_), of: inner, .. }] = &of[..] { let need: Vec<String> = inner.iter().flat_map(|f| f.parts()).collect();
                            for (s, p) in self.lying(|_, i| Self::bowl(i).map_or(false, |b| if crate::skills::new("bowls") { !Self::spoiled(i.food.as_ref()) } else { !b.1 })) { let c = self.soon(s, Self::bowl(p).unwrap().0, &need); if missing(&need, &c).map_or(false, |l| l.contains(&parts[0])) { self.offer(base + 84. + c.len() as f32 + if mixer(s) { 3. } else { 0. }, s.id, Act::Place, format!("mix {what} for {name}")); } } continue; }
                        let need: Vec<String> = of.iter().flat_map(|f| f.parts()).collect();
                        // pots on the partner's side
                        for (s, p) in self.stations().filter(|s| s.heat.is_some()).filter_map(|s| self.held(s).map(|p| (s, p))).filter(|(_, p)| p.cook_step.as_deref() == Some(&step)).collect::<Vec<_>>() {
                            let c: Vec<String> = p.food.as_ref().map(|f| f.contents().iter().flat_map(|x| x.parts()).collect()).unwrap_or_default();
                            if missing(&need, &c).map_or(false, |l| l.contains(&parts[0])) { self.hand_over(base + 78., s, format!("leave {what} for you to cook")); }
                        }
                        for (s, p) in self.lying(|s, i| (s.heat.is_some() || Self::half(i)) && i.cook_step.as_deref() == Some(&step)) {
                            let c = p.food.as_ref().map(|f| if f.state() == "Burnt" { vec!["!".into()] } else { f.contents().iter().flat_map(|x| x.parts()).collect() }).unwrap_or_default();
                            let c = if need.len() > 1 { self.soon(s, c, &need) } else { c };
                            if missing(&need, &c).map_or(false, |l| l.contains(&parts[0])) { self.offer(base + 84. + c.len() as f32 - if self.mate_fills(s, &parts[0]) { 12. } else { 0. }, s.id, Act::Place, format!("cook {what} for {name}")); }
                        }
                    } }
                }
            }
            if self.best.is_none() && item.becomes.is_some() { for s in self.stations().filter(|s| s.chop_board && s.holds_id == Some(None)) { self.offer(75., s.id, Act::Place, format!("{what} to the board")); }
                if self.best.is_none() && !self.stations().any(|s| s.chop_board && self.way(s, false).is_some()) { if let Some(b) = self.stations().find(|s| s.chop_board && self.mate_reaches(s)) { self.hand_over(75., b, format!("leave {what} for you to chop")); } } }
        }
        if self.best.is_none() && !keep_off && !self.in_the_way && (item.plate.is_some() || (parts.len() == 1 && wanted.iter().any(|(_, o, _, _)| o.food.as_ref().map_or(false, |f| f.parts().contains(&parts[0]))))) {
            for c in self.deck() { self.offer(50., c.id, Act::Place, format!("load {what} onto the raft")); }
        }
        if self.best.is_none() && self.in_the_way && !self.avoid.impatient { return; } // wait for the partner to step aside
        // nothing useful to do with it: put it down somewhere, or throw it away if there is no room
        if self.best.is_none() { for s in self.free_counters() { if s.ferry || keep_off && self.k.aboard.contains(&s.id) { continue; } if self.k.partner.map_or(true, |p| apart(&p.pos, &s.pos) > 1.3) { self.offer(20., s.id, Act::Place, format!("put {what} down")); } } }
        if self.best.is_none() && Self::is_food_item(&item) { for s in self.stations().filter(|s| s.bin) { self.offer(5., s.id, Act::Place, format!("throw away {what}")); } }
    }
}
/// "Sushi_Cucumber" -> "Cucumber", "utensil_pot_01 (1)" -> "pot"
pub fn short(n: &str) -> &str { let n = n.split(" (").next().unwrap_or(n); let n = n.strip_prefix("utensil_").or(n.strip_prefix("equipment_")).unwrap_or(n); n.strip_suffix("_01").unwrap_or(n) }

#[cfg(test)]
mod tests {
    use super::*; use serde_json::{json, Value};
    // a 9 x 5 room, one cell of floor inside a ring of stations; 1.2 units apart
    struct T { things: HashMap<u32, Entity>, orders: Vec<Order>, me: Chef, nav: Nav }
    fn room(extra: Vec<Value>, me: Value) -> T {
        let sushi = json!({"name": "Sushi_Cucumber", "plate": "Plate", "food": {"of": ["Seaweed", {"cook": "Pot", "state": "Cooked", "of": ["Rice"]}, "Cucumber"]}});
        let mut base = vec![
            json!({"id": 1, "name": "crate", "pos": [0,0,0], "gives": "Cucumber", "gives_chopped": "Cucumber", "holds_id": null}), json!({"id": 2, "name": "crate", "pos": [1.2,0,0], "gives": "Rice", "gives_raw": "Rice", "holds_id": null}),
            json!({"id": 3, "name": "crate", "pos": [2.4,0,0], "gives": "Seaweed", "gives_raw": "Seaweed", "holds_id": null}), json!({"id": 4, "name": "board", "pos": [3.6,0,0], "chop_board": true, "holds_id": null}),
            json!({"id": 5, "name": "hob", "pos": [4.8,0,0], "heat": "Hob", "holds_id": 50}), json!({"id": 6, "name": "hatch", "pos": [0,0,3.6], "serve": true, "holds_id": null}), json!({"id": 7, "name": "countertop", "pos": [1.2,0,3.6], "holds_id": 70}),
            json!({"id": 8, "name": "countertop", "pos": [2.4,0,3.6], "holds_id": null}), json!({"id": 9, "name": "sink", "pos": [3.6,0,3.6], "sink": 0, "holds_id": null}), json!({"id": 10, "name": "return", "pos": [4.8,0,3.6], "holds_id": null}),
            json!({"id": 50, "name": "utensil_pot_01", "pos": [4.8,0.5,0], "cook": 0, "cook_step": "Pot", "cook_time": 12, "needs": "Hob", "room": 1, "food": {"cook": "Pot", "state": "Raw", "of": []}}), json!({"id": 70, "name": "plate", "pos": [1.2,0.5,3.6], "plate": "Plate", "food": {"of": []}})];
        for e in extra { let id = e["id"].clone(); base.retain(|b| b["id"] != id); base.push(e); }
        let mut chef = json!({"player": "Two", "pos": [2.4, 0, 1.8], "active": true, "carrying": null}); for (k, v) in me.as_object().unwrap() { chef[k] = v.clone(); }
        T { things: base.into_iter().map(|v| { let e: Entity = serde_json::from_value(v).unwrap(); (e.id, e) }).collect(), orders: vec![serde_json::from_value(sushi).unwrap()], me: serde_json::from_value(chef).unwrap(),
            nav: Nav { x0: -0.6, z0: 0., step: 0.6, rows: ["###########", "###########", "...........", "...........", "...........", "###########", "###########"].iter().map(|s| s.to_string()).collect(), belts: vec![], moving: false } }
    }
    fn step(t: &T, a: &Avoid) -> (u32, Act) { let k = Kitchen { things: &t.things, orders: &t.orders, me: &t.me, partner: None, nav: &t.nav, aboard: &HashSet::new() }; let s = decide(&k, a).expect("a step"); (s.at, s.act) }
    const COOKED: &str = r#"{"cook": "Pot", "state": "Cooked", "of": ["Rice"]}"#;
    fn cooked() -> Value { serde_json::from_str(COOKED).unwrap() }
    fn pot(food: Value, cook: f32) -> Value { json!({"id": 50, "name": "utensil_pot_01", "pos": [4.8,0.5,0], "cook": cook, "cook_step": "Pot", "cook_time": 12, "needs": "Hob", "room": 1, "food": food}) }

    #[test] fn starts_the_slow_part_first() { assert_eq!(step(&room(vec![], json!({})), &Avoid::default()), (2, Act::Pick)); }
    #[test] fn rice_goes_into_the_pot() { assert_eq!(step(&room(vec![json!({"id": 80, "name": "Rice", "pos": [0,0,0], "food": "Rice"})], json!({"carrying": "Rice", "carry_id": 80, "carry_food": "Rice"})), &Avoid::default()), (5, Act::Place)); }
    #[test] fn leaves_the_near_pot_to_the_partner() {
        let mut v = vec![json!({"id": 12, "name": "hob 2", "pos": [6.0,0,0], "heat": "Hob", "holds_id": 51}), json!({"id": 51, "name": "utensil_pot_02", "pos": [6.0,0.5,0], "cook": 0, "cook_step": "Pot", "cook_time": 12, "needs": "Hob", "room": 1, "food": {"cook": "Pot", "state": "Raw", "of": []}})];
        v.push(json!({"id": 80, "name": "Rice", "pos": [0,0,0], "food": "Rice"})); let t = room(v, json!({"carrying": "Rice", "carry_id": 80, "carry_food": "Rice"})); assert_eq!(step(&t, &Avoid::default()), (5, Act::Place));
        let mate: Chef = serde_json::from_value(json!({"player": "One", "pos": [3.6,0,1.2], "facing": [0,0,1], "active": true, "respawning": false, "carrying": "Rice", "carry_id": 81, "carry_food": "Rice"})).unwrap();
        let k = Kitchen { things: &t.things, orders: &t.orders, me: &t.me, partner: Some(&mate), nav: &t.nav, aboard: &HashSet::new() }; assert_eq!(decide(&k, &Avoid::default()).unwrap().at, 12);
        let idle: Chef = serde_json::from_value(json!({"player": "One", "pos": [3.6,0,1.2], "facing": [0,0,1], "active": true, "respawning": false, "carrying": null})).unwrap(); let k = Kitchen { things: &t.things, orders: &t.orders, me: &t.me, partner: Some(&idle), nav: &t.nav, aboard: &HashSet::new() }; assert_eq!(decide(&k, &Avoid::default()).unwrap().at, 5);
    }
    #[test] fn while_it_cooks_do_the_rest() { let t = room(vec![pot(json!({"cook": "Pot", "state": "Raw", "of": ["Rice"]}), 3.)], json!({})); assert_eq!(step(&t, &Avoid::default()), (3, Act::Pick)); }
    #[test] fn raw_cucumber_goes_to_the_board() { assert_eq!(step(&room(vec![json!({"id": 80, "name": "Cucumber", "pos": [0,0,0], "becomes": "Cucumber"})], json!({"carrying": "Cucumber", "carry_id": 80})), &Avoid::default()), (4, Act::Place)); }
    #[test] fn chops_what_is_on_the_board() { let t = room(vec![pot(json!({"cook": "Pot", "state": "Raw", "of": ["Rice"]}), 3.), json!({"id": 4, "name": "board", "pos": [3.6,0,0], "chop_board": true, "holds_id": 80}), json!({"id": 80, "name": "Cucumber", "pos": [3.6,0.5,0], "becomes": "Cucumber", "chop": 0}), json!({"id": 70, "name": "plate", "pos": [1.2,0.5,3.6], "plate": "Plate", "food": {"of": ["Seaweed"]}})], json!({})); assert_eq!(step(&t, &Avoid::default()), (4, Act::Use)); }
    #[test] fn plates_cooked_rice() { let t = room(vec![pot(cooked(), 13.)], json!({})); assert_eq!(step(&t, &Avoid::default()), (7, Act::Pick));
        let t = room(vec![pot(cooked(), 13.), json!({"id": 7, "name": "countertop", "pos": [1.2,0,3.6], "holds_id": null})], json!({"carrying": "plate", "carry_id": 70, "carry_food": {"of": []}})); assert_eq!(step(&t, &Avoid::default()), (5, Act::Place)); }
    #[test] fn serves_a_finished_plate() { let done = json!({"of": ["Cucumber", cooked(), "Seaweed"]});
        assert_eq!(step(&room(vec![json!({"id": 70, "name": "plate", "pos": [1.2,0.5,3.6], "plate": "Plate", "food": done})], json!({})), &Avoid::default()), (7, Act::Pick));
        assert_eq!(step(&room(vec![json!({"id": 7, "name": "countertop", "pos": [1.2,0,3.6], "holds_id": null})], json!({"carrying": "plate", "carry_id": 70, "carry_food": done})), &Avoid::default()), (6, Act::Place)); }
    #[test] fn washes_when_out_of_plates() { let t = room(vec![json!({"id": 7, "name": "countertop", "pos": [1.2,0,3.6], "holds_id": null}), json!({"id": 70, "name": "x", "pos": [9,0,9]}), json!({"id": 10, "name": "return", "pos": [4.8,0,3.6], "holds_id": 90}), json!({"id": 90, "name": "DirtyPlateStack", "pos": [4.8,0.5,3.6], "dirty": 2})], json!({})); assert_eq!(step(&t, &Avoid::default()), (10, Act::Pick)); }
    #[test] fn empties_a_wrong_mix() { let wrong = json!({"cook": "Pot", "state": "Cooked", "of": ["Noodles", "Meat", "Prawn"]}); let bin = || json!({"id": 11, "name": "Bin 1", "pos": [0,0,3.6], "bin": true, "holds_id": null}); let rec: Vec<Vec<String>> = vec![vec!["Noodles".into(), "Meat".into()], vec!["Noodles".into(), "Prawn".into()]];
        let a = Avoid { recipes: rec.clone(), ..Default::default() }; let pot = |f: &Value, name: &str| json!({"id": 50, "name": name, "pos": [4.8,0.5,0], "cook": 13, "cook_step": "Pot", "cook_time": 12, "needs": "Hob", "room": 4, "food": f});
        let has = |t: &T, a: &Avoid, w: &str| choices(&Kitchen { things: &t.things, orders: &t.orders, me: &t.me, partner: None, nav: &t.nav, aboard: &HashSet::new() }, &Avoid { lead: true, recipes: a.recipes.clone(), ..Default::default() }).iter().any(|s| s.why == w);
        let t = room(vec![pot(&wrong, "pot"), bin()], json!({})); assert!(has(&t, &a, "clear a wrong mix")); assert!(!has(&t, &Avoid::default(), "clear a wrong mix"));
        let ok = room(vec![pot(&json!({"cook": "Pot", "state": "Raw", "of": ["Noodles", "Meat"]}), "pot"), bin()], json!({})); assert!(!has(&ok, &a, "clear a wrong mix"));
        let t = room(vec![bin()], json!({"carrying": "pot", "carry_id": 50, "carry_food": wrong})); assert_eq!(step(&t, &a), (11, Act::Place)); }
    #[test] fn burnt_food_is_thrown_out() { let t = room(vec![json!({"id": 11, "name": "Bin 1", "pos": [0,0,3.6], "bin": true, "holds_id": null})], json!({"carrying": "utensil_pot_01", "carry_id": 50, "carry_food": {"cook": "Pot", "state": "Burnt", "of": ["Rice"]}})); assert_eq!(step(&t, &Avoid::default()), (11, Act::Place)); }
    fn chef(pos: Value, more: Value) -> Chef { let mut c = json!({"player": "One", "pos": pos, "active": true, "carrying": null}); for (k, v) in more.as_object().unwrap() { c[k] = v.clone(); } serde_json::from_value(c).unwrap() }
    fn with(t: &T, p: &Chef) -> Step { decide(&Kitchen { things: &t.things, orders: &t.orders, me: &t.me, partner: Some(p), nav: &t.nav, aboard: &HashSet::new() }, &Avoid::default()).expect("a step") }
    // a wall at x = 3 cuts the room in two; the stove is on the far side
    fn split(mut t: T) -> T { t.nav.rows = ["###########", "###########", "......#....", "......#....", "......#....", "###########", "###########"].iter().map(|s| s.to_string()).collect(); t.me.pos = [1.2, 0., 1.8]; t }
    #[test] fn hands_over_what_he_cannot_finish() { let t = split(room(vec![json!({"id": 8, "name": "countertop", "pos": [3.0,0,3.6], "holds_id": null}), json!({"id": 80, "name": "Rice", "pos": [0,0,0], "food": "Rice"})], json!({"carrying": "Rice", "carry_id": 80, "carry_food": "Rice"})));
        let s = with(&t, &chef(json!([4.8, 0, 1.8]), json!({}))); assert_eq!((s.at, s.act, s.handover), (8, Act::Place, true)); }
    #[test] fn leaves_dirty_plates_while_the_sink_is_shut() { // it just failed to get to the sink: picking the plates up again only means putting them down again
        let t = room(vec![json!({"id": 10, "name": "return", "pos": [4.8,0,3.6], "holds_id": 90}), json!({"id": 90, "name": "DirtyPlateStack", "pos": [4.8,0.5,3.6], "dirty": 2})], json!({})); let takes = |a: Avoid| choices(&Kitchen { things: &t.things, orders: &t.orders, me: &t.me, partner: None, nav: &t.nav, aboard: &HashSet::new() }, &Avoid { lead: true, ..a }).iter().any(|s| s.at == 10);
        assert!(takes(Avoid::default())); assert!(!takes(Avoid { failed: [(9, Act::Place)].into_iter().collect(), ..Default::default() }));
    }
    #[test] fn sends_only_what_is_still_missing() { // the plate is over there and has its peach: orange next, not a second peach
        let order = json!({"name": "Fruit", "plate": "Plate", "food": {"of": ["Peach", "Orange"]}}); let away = |id: u32| json!({"id": id, "name": "x", "pos": [9,0,9]});
        let go = |on_plate: Value, riding: bool| { let mut t = split(room(vec![json!({"id": 1, "name": "crate", "pos": [0,0,0], "gives": "Peach", "gives_raw": "Peach", "holds_id": null}), json!({"id": 2, "name": "crate", "pos": [1.2,0,0], "gives": "Orange", "gives_raw": "Orange", "holds_id": null}), away(3), away(9), away(6),
                json!({"id": 6, "name": "hatch", "pos": [3.6,0,3.6], "serve": true, "holds_id": null}), json!({"id": 7, "name": "countertop", "pos": [4.8,0,3.6], "holds_id": 70}), json!({"id": 70, "name": "plate", "pos": [4.8,0.5,3.6], "plate": "Plate", "food": {"of": on_plate}}), json!({"id": 8, "name": "countertop", "pos": [3.0,0,3.6], "holds_id": null}),
                json!({"id": 10, "name": "ConveyorStation", "pos": [6.0,0,1.8], "holds_id": if riding { json!(81) } else { Value::Null }}), json!({"id": 81, "name": "Peach", "pos": [6.0,0.5,1.8], "food": "Peach"})], json!({})));
            t.orders = vec![serde_json::from_value(order.clone()).unwrap()]; let p = chef(json!([4.8, 0, 1.8]), json!({})); decide(&Kitchen { things: &t.things, orders: &t.orders, me: &t.me, partner: Some(&p), nav: &t.nav, aboard: &HashSet::new() }, &Avoid::default()).map(|s| (s.at, s.act)) };
        assert_eq!(go(json!(["Orange"]), false), Some((1, Act::Pick))); assert_eq!(go(json!(["Peach"]), false), Some((2, Act::Pick))); assert_eq!(go(json!([]), true), Some((2, Act::Pick))); // on the plate, or on its way there
    }
    #[test] fn waits_for_the_way_to_open() {
        let done = json!({"of": ["Cucumber", cooked(), "Seaweed"]}); let hatch = json!({"id": 6, "name": "hatch", "pos": [4.8,0,3.6], "serve": true, "holds_id": null}); let away = |id: u32| json!({"id": id, "name": "x", "pos": [9,0,9]});
        let shelf = json!({"id": 7, "name": "countertop", "pos": [0,0,3.6], "holds_id": null}); let t = split(room(vec![hatch.clone(), away(10), away(9), away(8), shelf], json!({"carrying": "plate", "carry_id": 70, "carry_food": done})));
        let at = |t: &T, g: f32| { let k = Kitchen { things: &t.things, orders: &t.orders, me: &t.me, partner: None, nav: &t.nav, aboard: &HashSet::new() }; decide(&k, &Avoid { gate: Some(g), ..Default::default() }).map(|s| (s.at, s.act)) };
        assert_eq!(at(&t, 3.), Some((6, Act::Place))); assert_eq!(at(&t, 99.), Some((6, Act::Place))); assert_eq!(at(&t, 12.), Some((7, Act::Place))); // 12 seconds are too long to stand there with a plate
        let plate = json!({"id": 70, "name": "plate", "pos": [0,0.5,3.6], "plate": "Plate", "food": done}); let shelf = json!({"id": 7, "name": "countertop", "pos": [0,0,3.6], "holds_id": 70}); let t = split(room(vec![hatch, away(10), away(9), away(8), shelf, plate], json!({})));
        assert_eq!(at(&t, 4.), Some((7, Act::Pick))); assert_ne!(at(&t, 12.), Some((7, Act::Pick)));
    }
    #[test] fn sends_full_plates_over_on_the_ferry() {
        let done = json!({"of": ["Cucumber", cooked(), "Seaweed"]}); let hatch = json!({"id": 6, "name": "hatch", "pos": [4.8,0,3.6], "serve": true, "holds_id": null}); let away = |id: u32| json!({"id": id, "name": "x", "pos": [9,0,9]});
        let ferry = |f: bool| json!({"id": 8, "name": "countertop", "pos": [1.2,0,3.6], "holds_id": null, "ferry": f}); let mate = chef(json!([4.8, 0, 1.8]), json!({}));
        let hands = json!({"carrying": "plate", "carry_id": 70, "carry_food": done}); let shelf = json!({"id": 7, "name": "countertop", "pos": [0,0,3.6], "holds_id": null});
        let t = split(room(vec![hatch.clone(), away(10), away(9), shelf, ferry(true)], hands)); let s = with(&t, &mate); assert_eq!((s.at, s.act, s.handover), (8, Act::Place, true)); // onto the ferry, not the shelf
        let plate = json!({"id": 70, "name": "plate", "pos": [0,0.5,3.6], "plate": "Plate", "food": done}); let shelf = json!({"id": 7, "name": "countertop", "pos": [0,0,3.6], "holds_id": 70});
        let t = split(room(vec![hatch, away(10), away(9), shelf, plate, ferry(true)], json!({}))); assert_eq!((with(&t, &mate).at, with(&t, &mate).act), (7, Act::Pick)); // and he goes for the plate as soon as it is here
        let t = split(room(vec![away(10), away(9), away(11), json!({"id": 7, "name": "countertop", "pos": [0,0,3.6], "holds_id": null}), ferry(true), json!({"id": 80, "name": "Cucumber", "pos": [0,0,0], "food": "Tomato"})], json!({"carrying": "Tomato", "carry_id": 80, "carry_food": "Tomato"}))); assert_ne!(with(&t, &mate).at, 8); // nothing else is left on it
    }
    #[test] fn does_the_whole_job_when_he_is_closer() { let t = room(vec![json!({"id": 80, "name": "Rice", "pos": [0,0,0], "food": "Rice"})], json!({"carrying": "Rice", "carry_id": 80, "carry_food": "Rice"}));
        let s = with(&t, &chef(json!([0, 0, 1.8]), json!({}))); assert_eq!((s.at, s.handover), (5, false)); }
    #[test] fn does_not_repeat_a_handover() { let t = split(room(vec![json!({"id": 8, "name": "countertop", "pos": [2.4,0,3.6], "holds_id": 80}), json!({"id": 80, "name": "Rice", "pos": [2.4,0.5,3.6], "food": "Rice"})], json!({})));
        assert_ne!(with(&t, &chef(json!([4.8, 0, 1.8]), json!({}))).at, 2); }
    #[test] fn counts_what_you_carry() { let done = json!({"of": ["Cucumber", cooked(), "Seaweed"]}); let t = room(vec![json!({"id": 7, "name": "countertop", "pos": [1.2,0,3.6], "holds_id": null})], json!({}));
        let p = chef(json!([1.2, 0, 1.8]), json!({"carrying": "plate", "carry_id": 70, "carry_food": done})); assert!(decide(&Kitchen { things: &t.things, orders: &t.orders, me: &t.me, partner: Some(&p), nav: &t.nav, aboard: &HashSet::new() }, &Avoid::default()).map_or(true, |s| s.why.contains("ahead"))); }
    #[test] fn sets_out_for_a_busy_sink_far_away() { let things = || vec![json!({"id": 80, "name": "DirtyPlateStack", "pos": [0,0,0], "dirty": 1})]; let t = |x: f32| room(things(), json!({"pos": [x, 0, 1.8], "carrying": "DirtyPlateStack", "carry_id": 80}));
        let p = chef(json!([3.6, 0, 2.4]), json!({})); let go = |t: &T| decide(&Kitchen { things: &t.things, orders: &t.orders, me: &t.me, partner: Some(&p), nav: &t.nav, aboard: &HashSet::new() }, &Avoid::default()).map(|s| s.at);
        assert_eq!(go(&t(-0.6)), Some(9)); assert_eq!(go(&t(1.8)), None); } // close by he waits for his turn
    #[test] fn waits_at_a_busy_hatch() { let done = json!({"of": ["Cucumber", cooked(), "Seaweed"]}); let t = room(vec![json!({"id": 7, "name": "countertop", "pos": [1.2,0,3.6], "holds_id": null}), json!({"id": 6, "name": "hatch", "pos": [2.4,0,3.6], "serve": true, "holds_id": null}), json!({"id": 8, "name": "countertop", "pos": [0,0,3.6], "holds_id": null})], json!({"pos": [0, 0, 1.8], "carrying": "plate", "carry_id": 70, "carry_food": done}));
        let p = chef(json!([2.4, 0, 2.4]), json!({})); let k = Kitchen { things: &t.things, orders: &t.orders, me: &t.me, partner: Some(&p), nav: &t.nav, aboard: &HashSet::new() };
        assert!(decide(&k, &Avoid::default()).is_none()); assert_eq!(decide(&k, &Avoid { impatient: true, ..Default::default() }).unwrap().act, Act::Place); }
    #[test] fn clears_plates_nobody_ordered() { let t = room(vec![pot(json!({"cook": "Pot", "state": "Raw", "of": ["Rice"]}), 3.), json!({"id": 11, "name": "Bin 1", "pos": [0,0,3.6], "bin": true, "holds_id": null}), json!({"id": 70, "name": "plate", "pos": [1.2,0.5,3.6], "plate": "Plate", "food": {"of": ["Fish"]}})], json!({})); assert_eq!(step(&t, &Avoid::default()), (7, Act::Pick));
        let t = room(vec![json!({"id": 11, "name": "Bin 1", "pos": [0,0,3.6], "bin": true, "holds_id": null})], json!({"carrying": "plate", "carry_id": 70, "carry_food": {"of": ["Fish"]}})); assert_eq!(step(&t, &Avoid::default()), (11, Act::Place)); }
    #[test] fn fire_comes_first() { let hob = json!({"id": 5, "name": "hob", "pos": [4.8,0,0], "heat": "Hob", "holds_id": 50, "fire": true}); let ext = json!({"id": 90, "name": "utensil_fire_extinguisher_01", "pos": [2.4,0.5,3.6]});
        let t = room(vec![hob.clone(), json!({"id": 8, "name": "countertop", "pos": [2.4,0,3.6], "holds_id": 90}), ext.clone()], json!({})); assert_eq!(step(&t, &Avoid::default()), (8, Act::Pick));
        let t = room(vec![hob, ext], json!({"carrying": "utensil_fire_extinguisher_01", "carry_id": 90})); assert_eq!(step(&t, &Avoid::default()), (5, Act::Spray)); }
    #[test] fn never_reheats_burnt_food() { let t = room(vec![json!({"id": 5, "name": "hob", "pos": [2.4,0,0], "heat": "Hob", "holds_id": null}), json!({"id": 3, "name": "x", "pos": [9,0,9]}), json!({"id": 11, "name": "Bin 1", "pos": [4.8,0,0], "bin": true, "holds_id": null})], json!({"carrying": "utensil_pot_01", "carry_id": 50, "carry_food": {"cook": "Pot", "state": "Burnt", "of": ["Rice"]}}));
        assert_eq!(step(&t, &Avoid::default()), (11, Act::Place)); let mut a = Avoid::default(); a.failed.insert((11, Act::Place)); assert_ne!(step(&t, &a).0, 5); }
    #[test] fn passes_the_extinguisher_across() { let hob = json!({"id": 5, "name": "hob", "pos": [4.8,0,0], "heat": "Hob", "holds_id": 50, "fire": true}); let ext = json!({"id": 90, "name": "FireExtinguisher 1", "pos": [0,0.5,3.6]}); let at = |c: u32, x: f32| json!({"id": c, "name": "countertop", "pos": [x,0,3.6], "holds_id": 90});
        let p = chef(json!([4.8, 0, 1.8]), json!({})); let far = Avoid { fire_waits: true, ..Default::default() };
        // fire on the far side, extinguisher here: fetch it, put it on the counter nearest the fire, and leave it there
        let t = split(room(vec![hob.clone(), at(6, 0.), ext.clone()], json!({}))); let k = Kitchen { things: &t.things, orders: &t.orders, me: &t.me, partner: Some(&p), nav: &t.nav, aboard: &HashSet::new() }; assert_eq!(decide(&k, &far).map(|s| (s.at, s.act)), Some((6, Act::Pick)));
        let t = split(room(vec![hob.clone(), ext.clone()], json!({"carrying": "utensil_fire_extinguisher_01", "carry_id": 90}))); assert_eq!((with(&t, &p).at, with(&t, &p).act), (8, Act::Place));
        let t = split(room(vec![hob, at(8, 2.4), ext], json!({}))); let k = Kitchen { things: &t.things, orders: &t.orders, me: &t.me, partner: Some(&p), nav: &t.nav, aboard: &HashSet::new() }; assert_ne!(decide(&k, &far).map(|s| s.at), Some(8)); }
    #[test] fn sails_for_the_extinguisher() { // fire on the left, extinguisher on the right shore (10) or on the raft (8)
        let go = |raft: f32, ext_on: u32| { let ext = json!({"id": 90, "name": "FireExtinguisher 1", "pos": [4.8,0.5,3.6]}); let mut v = vec![json!({"id": 3, "name": "crate", "pos": [0,0,3.6], "holds_id": null, "fire": true}), json!({"id": 60, "name": "MultiControlTerminal_02", "pos": [raft,0,1.8]}), ext];
            v.push(if ext_on == 10 { json!({"id": 10, "name": "countertop", "pos": [4.8,0,3.6], "holds_id": 90}) } else { json!({"id": 8, "name": "countertop", "pos": [2.4,0,3.6], "holds_id": 90}) }); let mut t = split(room(v, json!({}))); t.things.get_mut(&3).unwrap().pos = [-3.6, 0., 3.6];
            let aboard: HashSet<u32> = [8].into(); sail_to_fire(&Kitchen { things: &t.things, orders: &t.orders, me: &t.me, partner: None, nav: &t.nav, aboard: &aboard }, &Avoid::default()) };
        assert!(go(-1., 10)); assert!(!go(3.5, 10)); assert!(go(3.5, 8)); assert!(!go(-1., 8)); }
    #[test] fn loads_the_raft() { // rice and seaweed are done here; the cucumber is on the other shore. Counter 8 is on the raft
        let aboard: HashSet<u32> = [8].into(); let half = json!({"of": ["Seaweed", cooked()]}); let gone = json!({"id": 1, "name": "x", "pos": [9,0,9]});
        let go = |t: &T| decide(&Kitchen { things: &t.things, orders: &t.orders, me: &t.me, partner: None, nav: &t.nav, aboard: &aboard }, &Avoid::default()).map(|s| (s.at, s.act));
        let on_land = room(vec![gone.clone(), json!({"id": 70, "name": "plate", "pos": [1.2,0.5,3.6], "plate": "Plate", "food": half})], json!({})); assert_eq!(go(&on_land), Some((7, Act::Pick)));
        let held = room(vec![gone.clone(), json!({"id": 7, "name": "countertop", "pos": [1.2,0,3.6], "holds_id": null})], json!({"carrying": "plate", "carry_id": 70, "carry_food": half})); assert_eq!(go(&held), Some((8, Act::Place)));
        let loaded = room(vec![gone, json!({"id": 7, "name": "countertop", "pos": [1.2,0,3.6], "holds_id": null}), json!({"id": 8, "name": "countertop", "pos": [2.4,0,3.6], "holds_id": 70}), json!({"id": 70, "name": "plate", "pos": [2.4,0.5,3.6], "plate": "Plate", "food": half})], json!({})); assert_ne!(go(&loaded), Some((8, Act::Pick))); }
    #[test] fn does_not_leave_food_cooking() { let none = Avoid::default(); let k = |t: &T| leaving(&Kitchen { things: &t.things, orders: &t.orders, me: &t.me, partner: None, nav: &t.nav, aboard: &HashSet::new() }, &none);
        assert_eq!(k(&room(vec![], json!({}))), Leave::Go); assert_eq!(k(&room(vec![pot(json!({"cook": "Pot", "state": "Raw", "of": ["Rice"]}), 11.)], json!({}))), Leave::Wait);
        assert!(matches!(k(&room(vec![pot(cooked(), 13.)], json!({}))), Leave::First(s) if s.at == 5)); }
    #[test] fn leaves_the_partners_things_alone() { let t = room(vec![json!({"id": 8, "name": "countertop", "pos": [2.4,0,3.6], "holds_id": 81}), json!({"id": 81, "name": "Rice", "pos": [2.4,0.5,3.6], "food": "Rice"})], json!({}));
        assert_eq!(step(&t, &Avoid::default()), (8, Act::Pick)); let mut a = Avoid::default(); a.items.insert(81); assert_eq!(step(&t, &a), (2, Act::Pick)); }
    #[test] fn chops_ahead_and_clears_boards() { let cooking = || pot(json!({"cook": "Pot", "state": "Raw", "of": ["Rice"]}), 3.); let away = json!({"id": 70, "name": "x", "pos": [9,0,9]});
        // no plate here and one cucumber already done: chop another
        let done = json!({"id": 80, "name": "ChoppedCucumber", "pos": [0,0.5,3.6], "food": "Cucumber"});
        let t = room(vec![cooking(), away.clone(), done.clone(), json!({"id": 7, "name": "countertop", "pos": [1.2,0,3.6], "holds_id": 80})], json!({})); assert_eq!(step(&t, &Avoid::default()), (1, Act::Pick));
        // the only board is full of finished food: make room
        let t = room(vec![cooking(), away, done, json!({"id": 4, "name": "board", "pos": [3.6,0,0], "chop_board": true, "holds_id": 80}), json!({"id": 7, "name": "countertop", "pos": [1.2,0,3.6], "holds_id": null})], json!({})); assert_eq!(step(&t, &Avoid::default()), (4, Act::Pick)); }
    #[test] fn leaves_a_done_plate_while_the_hatch_is_busy() { let done = json!({"of": ["Cucumber", cooked(), "Seaweed"]});
        let t = room(vec![json!({"id": 6, "name": "hatch", "pos": [4.8,0,3.6], "serve": true, "holds_id": null}), json!({"id": 10, "name": "x", "pos": [9,0,9]}), json!({"id": 70, "name": "plate", "pos": [1.2,0.5,3.6], "plate": "Plate", "food": done})], json!({"pos": [1.2, 0, 1.8]}));
        let p = chef(json!([4.8, 0, 2.4]), json!({})); let k = Kitchen { things: &t.things, orders: &t.orders, me: &t.me, partner: Some(&p), nav: &t.nav, aboard: &HashSet::new() };
        assert_ne!(decide(&k, &Avoid::default()).map(|s| (s.at, s.act)), Some((7, Act::Pick)));
        let q = chef(json!([1.2, 0, 1.2]), json!({})); assert_eq!(decide(&Kitchen { partner: Some(&q), ..k }, &Avoid::default()).map(|s| (s.at, s.act)), Some((7, Act::Pick))); }
    #[test] fn follows_the_players_strategy() { let cooking = || pot(json!({"cook": "Pot", "state": "Raw", "of": ["Rice"]}), 3.);
        let mut t = room(vec![cooking(), json!({"id": 8, "name": "countertop", "pos": [2.4,0,3.6], "holds_id": 71}), json!({"id": 71, "name": "plate", "pos": [2.4,0.5,3.6], "plate": "Plate", "food": {"of": ["Fish"]}}), json!({"id": 9, "name": "sink", "pos": [3.6,0,3.6], "sink": 2, "holds_id": null})], json!({}));
        let plan = |duty, first: Option<&str>| Avoid { plan: Strategy { leave: None, duty, first: first.map(String::from) }, ..Default::default() };
        assert_eq!(step(&t, &plan(None, None)), (3, Act::Pick)); assert_eq!(step(&t, &plan(Some(Duty::Wash), None)), (9, Act::Use)); assert_eq!(step(&t, &plan(Some(Duty::Chop), None)), (1, Act::Pick));
        // food about to burn still goes first
        let burning = |c: f32| room(vec![pot(cooked(), c), json!({"id": 9, "name": "sink", "pos": [3.6,0,3.6], "sink": 2, "holds_id": null})], json!({}));
        assert_eq!(step(&burning(20.), &plan(Some(Duty::Wash), None)), (7, Act::Pick)); // the plate is near: straight onto it
        assert_eq!(step(&burning(22.5), &plan(Some(Duty::Wash), None)), (5, Act::Pick)); // no time for that: off the heat
        // two orders, one plate: it goes to the one asked for
        t.orders = vec![serde_json::from_value(json!({"name": "Sushi_Cucumber", "plate": "Plate", "food": {"of": ["Cucumber"]}})).unwrap(), serde_json::from_value(json!({"name": "Plain_Seaweed", "plate": "Plate", "food": {"of": ["Seaweed"]}})).unwrap()];
        assert_eq!(step(&t, &plan(None, None)), (1, Act::Pick)); assert_eq!(step(&t, &plan(None, Some("seaweed"))), (3, Act::Pick)); }
    #[test] fn leaves_the_players_own_job_alone() { let mine = |j| Avoid { plan: Strategy { leave: Some(j), ..Default::default() }, ..Default::default() }; let done = json!({"of": ["Cucumber", cooked(), "Seaweed"]});
        let t = room(vec![json!({"id": 70, "name": "plate", "pos": [1.2,0.5,3.6], "plate": "Plate", "food": done})], json!({})); assert_eq!(step(&t, &Avoid::default()), (7, Act::Pick));
        let k = Kitchen { things: &t.things, orders: &t.orders, me: &t.me, partner: None, nav: &t.nav, aboard: &HashSet::new() }; assert_ne!(decide(&k, &mine(Duty::Serve)).map(|s| s.at), Some(7));
        let held = room(vec![json!({"id": 7, "name": "countertop", "pos": [1.2,0,3.6], "holds_id": null})], json!({"carrying": "plate", "carry_id": 70, "carry_food": done})); assert_ne!(step(&held, &mine(Duty::Serve)).0, 6); // put it on a counter for him
        let sink = room(vec![json!({"id": 9, "name": "sink", "pos": [3.6,0,3.6], "sink": 2, "holds_id": null})], json!({})); assert_eq!(step(&sink, &Avoid::default()), (9, Act::Use)); assert_ne!(step(&sink, &mine(Duty::Wash)), (9, Act::Use)); }
    #[test] fn cooks_in_pots_on_the_floor() { let mut t = room(vec![json!({"id": 5, "name": "x", "pos": [9,0,9]}), json!({"id": 50, "name": "large_pot", "pos": [4.8,0,0], "cook": 0, "cook_step": "Pot", "cook_time": 12, "needs": "FloorBurner", "room": 4, "food": {"cook": "Pot", "state": "Raw", "of": []}}),
            json!({"id": 80, "name": "Rice", "pos": [0,0,0], "food": "Rice"})], json!({"carrying": "Rice", "carry_id": 80, "carry_food": "Rice"}));
        floor_pots(&mut t.things); assert_eq!(step(&t, &Avoid::default()), (50, Act::Place)); }
    #[test] fn throws_when_there_is_no_shared_counter() { let mut t = split(room(vec![json!({"id": 80, "name": "Rice", "pos": [0,0,0], "food": "Rice"}), json!({"id": 8, "name": "x", "pos": [30,0,9]})], json!({"carrying": "Rice", "carry_id": 80, "carry_food": "Rice"}))); t.things.get_mut(&7).unwrap().holds_id = Some(None);
        let s = with(&t, &chef(json!([4.8, 0, 1.8]), json!({}))); assert_eq!((s.act, s.handover), (Act::Throw, true)); }
    #[test] fn picks_food_up_from_the_floor() { let mut t = room(vec![json!({"id": 2, "name": "x", "pos": [30,0,9]}), json!({"id": 80, "name": "Rice", "pos": [2.4,0.1,2.4], "food": "Rice"})], json!({"pos": [1.2, 0, 1.2]})); floor_food(&mut t.things, &[]); assert_eq!(step(&t, &Avoid::default()), (80, Act::Pick)); }
    #[test] fn sends_it_to_the_partners_board() { // the only board is on the far side
        let gone = |i: u32| json!({"id": i, "name": "x", "pos": [30,0,9]}); let cooking = pot(json!({"cook": "Pot", "state": "Raw", "of": ["Rice"]}), 3.);
        let t = split(room(vec![gone(3), gone(8), cooking.clone()], json!({}))); let p = chef(json!([4.8, 0, 1.8]), json!({})); let s = with(&t, &p); assert_eq!((s.at, s.act), (1, Act::Pick));
        let mut t = split(room(vec![gone(3), gone(8), cooking, json!({"id": 80, "name": "Cucumber", "pos": [0,0,0], "becomes": "Cucumber"})], json!({"carrying": "Cucumber", "carry_id": 80}))); t.things.get_mut(&7).unwrap().holds_id = Some(None); assert_eq!(with(&t, &p).act, Act::Throw); }
    #[test] fn a_conveyor_beats_throwing() { let mut t = split(room(vec![json!({"id": 80, "name": "Rice", "pos": [0,0,0], "food": "Rice"}), json!({"id": 8, "name": "ConveyorStation (1)", "pos": [2.4,0,3.6], "holds_id": null}), json!({"id": 9, "name": "ConveyorStation (2)", "pos": [4.8,0,3.6], "holds_id": null}), json!({"id": 10, "name": "x", "pos": [30,0,9]})], json!({"carrying": "Rice", "carry_id": 80, "carry_food": "Rice"})));
        t.things.get_mut(&7).unwrap().holds_id = Some(None); let s = with(&t, &chef(json!([4.8, 0, 1.8]), json!({}))); assert_eq!((s.at, s.act, s.handover), (8, Act::Place, true)); }
    #[test] fn does_not_throw_because_you_stand_at_the_board() { let mut t = room(vec![json!({"id": 80, "name": "Cucumber", "pos": [0,0,0], "becomes": "Cucumber"})], json!({"pos": [0, 0, 1.8], "carrying": "Cucumber", "carry_id": 80})); t.things.get_mut(&7).unwrap().holds_id = Some(None);
        let p = chef(json!([3.6, 0, 1.2]), json!({})); let k = Kitchen { things: &t.things, orders: &t.orders, me: &t.me, partner: Some(&p), nav: &t.nav, aboard: &HashSet::new() }; assert_ne!(decide(&k, &Avoid { impatient: true, ..Default::default() }).map(|s| s.act), Some(Act::Throw)); }
    #[test] fn thinks_one_move_ahead() { // rice in hand, on its way to the pot: afterwards the hands are free and the pot is full
        let t = room(vec![json!({"id": 80, "name": "Rice", "pos": [0,0,0], "food": "Rice"})], json!({"carrying": "Rice", "carry_id": 80, "carry_food": "Rice"})); let k = Kitchen { things: &t.things, orders: &t.orders, me: &t.me, partner: None, nav: &t.nav, aboard: &HashSet::new() };
        let s = decide(&k, &Avoid::default()).unwrap(); assert_eq!((s.at, s.act), (5, Act::Place)); let (things, me) = after(&t.things, &t.me, &s).unwrap(); assert!(me.carry_id.is_none()); assert_eq!(things[&50].food.as_ref().unwrap().contents(), vec![Food::Item("Rice".into())]);
        let v = choices(&Kitchen { things: &things, orders: &t.orders, me: &me, partner: None, nav: &t.nav, aboard: &HashSet::new() }, &Avoid::default()); assert!(v.len() > 1 && v.iter().all(|s| !s.why.contains("Rice to cook")), "{v:?}"); }
    #[test] fn does_the_order_it_can_finish() { // the first order wants cream, which is not to be had; the second is plain
        let mut t = room(vec![json!({"id": 70, "name": "plate", "pos": [1.2,0.5,3.6], "plate": "Plate", "food": {"of": ["Seaweed"]}})], json!({}));
        t.orders = vec![serde_json::from_value(json!({"name": "Cream", "plate": "Plate", "food": {"of": ["Seaweed", "Cream"]}})).unwrap(), serde_json::from_value(json!({"name": "Plain", "plate": "Plate", "food": {"of": ["Seaweed"]}})).unwrap()];
        let k = Kitchen { things: &t.things, orders: &t.orders, me: &t.me, partner: None, nav: &t.nav, aboard: &HashSet::new() }; let s = decide(&k, &Avoid::default()).unwrap(); assert_eq!((s.at, s.act, s.why.as_str()), (7, Act::Pick, "serve Plain")); }
    #[test] fn finishes_one_pot_before_the_next() { // milk is in the first pot, its chocolate is missing: no milk into the second
        let choc = json!({"name": "Choc", "plate": "Plate", "food": {"cook": "Pot", "state": "Cooked", "of": ["Milk", "Rice"]}}); let mut t = room(vec![json!({"id": 1, "name": "crate", "pos": [0,0,0], "gives": "Milk", "gives_raw": "Milk", "holds_id": null}), pot(json!({"cook": "Pot", "state": "Raw", "of": ["Milk"]}), 2.),
            json!({"id": 9, "name": "hob", "pos": [3.6,0,3.6], "heat": "Hob", "holds_id": 51}), json!({"id": 51, "name": "utensil_pot_02", "pos": [3.6,0.5,3.6], "cook": 0, "cook_step": "Pot", "cook_time": 12, "needs": "Hob", "room": 2, "food": {"cook": "Pot", "state": "Raw", "of": []}})], json!({}));
        t.orders = vec![serde_json::from_value(choc.clone()).unwrap(), serde_json::from_value(choc).unwrap()]; let k = Kitchen { things: &t.things, orders: &t.orders, me: &t.me, partner: None, nav: &t.nav, aboard: &HashSet::new() };
        assert_eq!(step(&t, &Avoid::default()), (2, Act::Pick)); assert!(choices(&k, &Avoid { lead: true, ..Default::default() }).iter().all(|s| s.at != 1)); }
    #[test] fn partners_egg_goes_elsewhere() { // this bowl has its egg; the partner's egg is for another one, so the flour in hand still belongs here
        let mut t = room(vec![json!({"id": 9, "name": "workstation_mixer_01", "pos": [3.6,0,3.6], "holds_id": 90}), json!({"id": 90, "name": "utensil_mixer_01", "pos": [3.6,0.6,3.6], "cook_step": "Tin", "cook_time": 10, "needs": "Oven", "room": 4, "food": {"mix": "Unmixed", "of": ["Egg"]}}), json!({"id": 80, "name": "Flour", "pos": [0,0,0], "food": "Flour"})], json!({"carrying": "Flour", "carry_id": 80, "carry_food": "Flour"}));
        t.orders = vec![serde_json::from_value(json!({"name": "Cake", "plate": "Plate", "food": {"cook": "Tin", "state": "Cooked", "of": [{"mix": "Mixed", "of": ["Flour", "Egg"]}]}})).unwrap()];
        let p = chef(json!([4.8, 0, 2.4]), json!({"carrying": "Egg", "carry_id": 81, "carry_food": "Egg"})); let s = decide(&Kitchen { things: &t.things, orders: &t.orders, me: &t.me, partner: Some(&p), nav: &t.nav, aboard: &HashSet::new() }, &Avoid { impatient: true, ..Default::default() }).unwrap(); assert_eq!((s.at, s.act), (9, Act::Place), "{}", s.why); }
    #[test] fn bakes_a_cake() { let gone = |i: u32| json!({"id": i, "name": "x", "pos": [30,0,9]}); let batter = |state: &str, of: Value| json!({"mix": state, "of": of});
        let go = |bowl_at: u32, bowl: Value, me: Value, tin: bool| { let at = |id: u32, name: &str, x: f32, z: f32, heat: Option<&str>| { let mut v = json!({"id": id, "name": name, "pos": [x,0,z], "holds_id": if id == bowl_at { json!(50) } else { Value::Null }}); if let Some(h) = heat { v["heat"] = json!(h); } v };
            let mut t = room(vec![json!({"id": 1, "name": "crate", "pos": [0,0,0], "gives": "Egg", "gives_raw": "Egg", "holds_id": null}), json!({"id": 2, "name": "crate", "pos": [1.2,0,0], "gives": "Flour", "gives_raw": "Flour", "holds_id": null}), gone(3), at(5, "Oven", 4.8, 0., Some("Oven")), at(9, "workstation_mixer_01", 3.6, 3.6, None), gone(10),
                json!({"id": 50, "name": "utensil_mixer_01", "pos": [4.8,0.6,0], "cook_step": "Tin", "cook_time": 10, "needs": "Oven", "room": 4, "food": bowl}), json!({"id": 80, "name": "Egg", "pos": [0,0,0], "food": "Egg"})], me);
            let cook = if tin { "Tin" } else { "Pan" }; if !tin { for e in [json!({"id": 8, "name": "hob", "pos": [2.4,0,3.6], "heat": "Hob", "holds_id": 51}), json!({"id": 51, "name": "pan", "pos": [2.4,0.5,3.6], "cook_step": "Pan", "cook_time": 12, "needs": "Hob", "food": {"cook": "Pan", "state": "Raw", "of": []}})] { let e: Entity = serde_json::from_value(e).unwrap(); t.things.insert(e.id, e); } }
            t.orders = vec![serde_json::from_value(json!({"name": "Cake", "plate": "Plate", "food": {"cook": cook, "state": "Cooked", "of": [{"mix": "Mixed", "of": ["Flour", "Egg"]}]}})).unwrap()]; step(&t, &Avoid::default()) };
        assert_eq!(go(5, batter("Unmixed", json!([])), json!({}), true), (5, Act::Pick)); // the empty bowl waits in the oven: to the mixer
        assert_eq!(go(0, batter("Unmixed", json!([])), json!({"carrying": "utensil_mixer_01", "carry_id": 50, "carry_food": batter("Unmixed", json!([]))}), true), (9, Act::Place));
        assert!([1, 2].contains(&go(9, batter("Unmixed", json!([])), json!({}), true).0)); assert_eq!(go(9, batter("Unmixed", json!(["Egg"])), json!({}), true), (2, Act::Pick)); // the rest of the ingredients
        assert_eq!(go(9, batter("Unmixed", json!(["Flour"])), json!({"carrying": "Egg", "carry_id": 80, "carry_food": "Egg"}), true), (9, Act::Place));
        // one that already went round with part of the batter takes the rest; a spoiled one does not
        let hand = json!({"carrying": "Egg", "carry_id": 80, "carry_food": "Egg"}); assert_eq!(go(9, batter("Mixed", json!(["Flour"])), hand.clone(), true), (9, Act::Place));
        assert_eq!(go(9, json!({"cook": "Tin", "state": "Raw", "of": [batter("Mixed", json!(["Flour"]))]}), hand.clone(), true), (9, Act::Place)); assert_ne!(go(9, batter("OverMixed", json!(["Flour"])), hand, true).0, 9);
        let mixed = batter("Mixed", json!(["Flour", "Egg"])); assert_eq!(go(9, mixed.clone(), json!({}), true), (9, Act::Pick)); let held = json!({"carrying": "utensil_mixer_01", "carry_id": 50, "carry_food": mixed});
        assert_eq!(go(0, mixed.clone(), held.clone(), true), (5, Act::Place)); assert_eq!(go(0, mixed, held, false), (8, Act::Place)); } // oven for a cake, pan for a pancake
    #[test] fn chops_ahead_while_the_raft_is_away() { // we stand on the right with crate and board; the raft (terminal 60, counter 8) lies on the left
        let gone = |i: u32| json!({"id": i, "name": "x", "pos": [30,0,9]}); let mut t = split(room(vec![gone(1), gone(2), gone(3), gone(5), gone(7), json!({"id": 8, "name": "countertop", "pos": [0,0,3.6], "holds_id": null}), json!({"id": 60, "name": "MultiControlTerminal_02", "pos": [1.2,0,3.6]}),
            json!({"id": 4, "name": "board", "pos": [4.8,0,0], "chop_board": true, "holds_id": null}), json!({"id": 10, "name": "countertop", "pos": [4.8,0,3.6], "holds_id": null}), json!({"id": 11, "name": "countertop", "pos": [4.2,0,3.6], "holds_id": null}), json!({"id": 12, "name": "crate", "pos": [4.2,0,0], "gives": "Cucumber", "gives_chopped": "Cucumber", "holds_id": null}), gone(70)], json!({})));
        t.me.pos = [4.8, 0., 1.8]; let aboard: HashSet<u32> = [8].into(); let s = decide(&Kitchen { things: &t.things, orders: &t.orders, me: &t.me, partner: None, nav: &t.nav, aboard: &aboard }, &Avoid::default()); assert_eq!(s.map(|s| (s.at, s.act)), Some((12, Act::Pick))); }
    #[test] fn burning_food_is_no_choice() { // far from the stove, with the partner closer to it: still nothing to discuss
        let t = room(vec![pot(cooked(), 20.)], json!({"pos": [0, 0, 1.8]})); let p = chef(json!([4.8, 0, 2.4]), json!({})); let k = Kitchen { things: &t.things, orders: &t.orders, me: &t.me, partner: Some(&p), nav: &t.nav, aboard: &HashSet::new() };
        assert!(choices(&k, &Avoid { lead: true, ..Default::default() }).is_empty()); }
    #[test] fn a_finished_dish_goes_to_its_own_order() { // rice is all the second order wants; the first would like more on it
        let mut t = room(vec![json!({"id": 7, "name": "countertop", "pos": [1.2,0,3.6], "holds_id": null})], json!({"carrying": "plate", "carry_id": 70, "carry_food": {"of": ["Seaweed"]}}));
        t.orders = vec![serde_json::from_value(json!({"name": "More", "plate": "Plate", "food": {"of": ["Seaweed", "Cucumber"]}})).unwrap(), serde_json::from_value(json!({"name": "Plain", "plate": "Plate", "food": {"of": ["Seaweed"]}})).unwrap()];
        let k = Kitchen { things: &t.things, orders: &t.orders, me: &t.me, partner: None, nav: &t.nav, aboard: &HashSet::new() }; let s = decide(&k, &Avoid::default()).unwrap(); assert_eq!((s.at, s.act), (6, Act::Place)); }
    #[test] fn throws_out_spoiled_batter() { let bad = json!({"cook": "Tin", "state": "Raw", "of": [{"mix": "OverMixed", "of": ["Egg"]}]}); let bin = json!({"id": 11, "name": "Bin 1", "pos": [0,0,3.6], "bin": true, "holds_id": null});
        let t = room(vec![bin, json!({"id": 6, "name": "x", "pos": [30,0,9]})], json!({"carrying": "utensil_mixer_01", "carry_id": 50, "carry_food": bad})); assert_eq!(step(&t, &Avoid::default()), (11, Act::Place)); }
    #[test] fn chopped_meat_goes_aboard() { // the pan is on the left shore, we stand on the right with chopped meat; counter 8 is on the raft, in reach
        let aboard: HashSet<u32> = [8].into(); let gone = |i: u32| json!({"id": i, "name": "x", "pos": [30,0,9]});
        let make = |on9: Value, me: Value| { let mut t = split(room(vec![gone(1), gone(2), gone(3), gone(4), gone(6), gone(7), gone(10), json!({"id": 5, "name": "hob", "pos": [0,0,0], "heat": "Hob", "holds_id": 50}), json!({"id": 50, "name": "pan", "pos": [0,0.5,0], "cook": 0, "cook_step": "FryingPan", "cook_time": 12, "needs": "Hob", "food": {"cook": "FryingPan", "state": "Raw", "of": []}}),
                json!({"id": 8, "name": "countertop", "pos": [3.6,0,3.6], "holds_id": null}), json!({"id": 9, "name": "countertop", "pos": [4.8,0,3.6], "holds_id": on9}), json!({"id": 81, "name": "ChoppedMeat", "pos": [4.8,0.5,3.6], "food": "Meat"})], me)); t.me.pos = [4.8, 0., 1.8];
            t.orders = vec![serde_json::from_value(json!({"name": "Burger", "plate": "Plate", "food": {"of": [{"cook": "FryingPan", "state": "Cooked", "of": ["Meat"]}, "Bun"]}})).unwrap()]; t };
        let p = chef(json!([1.2, 0, 1.8]), json!({})); let go = |t: &T| decide(&Kitchen { things: &t.things, orders: &t.orders, me: &t.me, partner: Some(&p), nav: &t.nav, aboard: &aboard }, &Avoid::default()).map(|s| (s.at, s.act));
        assert_eq!(go(&make(json!(81), json!({}))), Some((9, Act::Pick))); assert_eq!(go(&make(Value::Null, json!({"carrying": "ChoppedMeat", "carry_id": 81, "carry_food": "Meat"}))), Some((8, Act::Place))); }
    #[test] fn leaves_while_the_rice_cooks() { let none = Avoid::default(); let raw = || json!({"cook": "Pot", "state": "Raw", "of": ["Rice"]}); let k = |t: &T| leaving(&Kitchen { things: &t.things, orders: &t.orders, me: &t.me, partner: None, nav: &t.nav, aboard: &HashSet::new() }, &none);
        assert_eq!(k(&room(vec![pot(raw(), 3.)], json!({}))), Leave::Go); assert_eq!(k(&room(vec![pot(raw(), 10.)], json!({}))), Leave::Wait);
        let far = |c: f32| { let t = split(room(vec![pot(raw(), c)], json!({}))); burning_over_there(&Kitchen { things: &t.things, orders: &t.orders, me: &t.me, partner: None, nav: &t.nav, aboard: &HashSet::new() }) }; assert_eq!(far(16.), 8.); assert_eq!(burning_over_there(&{ let t = Box::leak(Box::new(room(vec![pot(raw(), 16.)], json!({})))); Kitchen { things: &t.things, orders: &t.orders, me: &t.me, partner: None, nav: &t.nav, aboard: Box::leak(Box::new(HashSet::new())) } }), 99.); }
    #[test] fn sees_when_the_partner_needs_the_raft() { // counter 8 (raft) can be reached from the right, where the partner stands
        let aboard: HashSet<u32> = [8].into(); let gone = |i: u32| json!({"id": i, "name": "x", "pos": [30,0,9]}); let t = split(room(vec![gone(3), json!({"id": 8, "name": "countertop", "pos": [3.6,0,3.6], "holds_id": null}), json!({"id": 60, "name": "MultiControlTerminal_02", "pos": [3.6,0,0]})], json!({})));
        let go = |p: Chef| mate_needs_raft(&Kitchen { things: &t.things, orders: &t.orders, me: &t.me, partner: Some(&p), nav: &t.nav, aboard: &aboard }); assert_eq!(go(chef(json!([4.8, 0, 1.8]), json!({"carrying": "plate", "carry_id": 71}))), (true, true)); assert_eq!(go(chef(json!([1.2, 0, 1.8]), json!({}))).1, false); }
    #[test] fn a_plate_in_hand_keeps_its_purpose() { // two orders, two empty plates; only the second order can go on now (rice is ready). Picked up for it, the plate must still go there
        let orders = vec![json!({"name": "Burger", "plate": "Plate", "food": {"of": [{"cook": "FryingPan", "state": "Cooked", "of": ["Meat"]}]}}), json!({"name": "Fish", "plate": "Plate", "food": {"of": [{"cook": "Pot", "state": "Cooked", "of": ["Rice"]}, "Seaweed"]}})];
        let pan = [json!({"id": 9, "name": "hob", "pos": [3.6,0,3.6], "heat": "Hob", "holds_id": 51}), json!({"id": 51, "name": "pan", "pos": [3.6,0.5,3.6], "cook": 2, "cook_step": "FryingPan", "cook_time": 12, "needs": "Hob", "food": {"cook": "FryingPan", "state": "Raw", "of": ["Meat"]}})];
        let mut v = vec![pot(cooked(), 13.), json!({"id": 8, "name": "countertop", "pos": [2.4,0,3.6], "holds_id": 71}), json!({"id": 71, "name": "plate", "pos": [2.4,0.5,3.6], "plate": "Plate", "food": {"of": []}})]; v.extend(pan);
        let mut t = room(v, json!({})); t.orders = orders.into_iter().map(|o| serde_json::from_value(o).unwrap()).collect(); let first = step(&t, &Avoid::default()); assert!([7, 8].contains(&first.0) && first.1 == Act::Pick, "{first:?}");
        let id = if first.0 == 7 { 70 } else { 71 }; t.things.get_mut(&first.0).unwrap().holds_id = Some(None); t.me.carrying = Some("plate".into()); t.me.carry_id = Some(id); t.me.carry_food = Some(serde_json::from_value(json!({"of": []})).unwrap()); assert_eq!(step(&t, &Avoid::default()), (5, Act::Place)); }
    #[test] fn knows_when_the_partner_is_stuck() { // he stands on the right, where nothing can be done; counter 8 is on the raft at our shore
        let aboard: HashSet<u32> = [8].into(); let gone = |i: u32| json!({"id": i, "name": "x", "pos": [30,0,9]});
        let make = |crate10: Value| { let mut t = split(room(vec![gone(5), gone(50), gone(9), crate10, json!({"id": 60, "name": "MultiControlTerminal_02", "pos": [0,0,1.8]})], json!({}))); t.me.pos = [1.2, 0., 1.8]; t };
        let go = |t: &T, p: Chef| mate_stuck(&Kitchen { things: &t.things, orders: &t.orders, me: &t.me, partner: Some(&p), nav: &t.nav, aboard: &aboard }); let there = || chef(json!([4.8, 0, 1.8]), json!({}));
        let bare = make(gone(10)); assert!(go(&bare, there())); assert!(!go(&bare, chef(json!([4.8, 0, 1.8]), json!({"carrying": "plate", "carry_id": 71})))); assert!(!go(&bare, chef(json!([0.6, 0, 1.8]), json!({})))); }
    #[test] fn no_rice_for_a_pot_that_is_not_on_a_stove() { // the only pot stands on a counter we cannot reach: nobody could take the rice over
        let away = json!({"id": 5, "name": "countertop", "pos": [30,0,9], "holds_id": 50}); let t = room(vec![away, json!({"id": 50, "name": "utensil_pot_01", "pos": [30,0.5,9], "cook": 0, "cook_step": "Pot", "cook_time": 12, "needs": "Hob", "food": {"cook": "Pot", "state": "Raw", "of": []}})], json!({}));
        let none = Avoid::default(); let k = Kitchen { things: &t.things, orders: &t.orders, me: &t.me, partner: None, nav: &t.nav, aboard: &HashSet::new() }; assert!(!choices(&k, &none).iter().any(|s| s.why.contains("for you to cook")), "{:?}", choices(&k, &none)); }
    #[test] fn no_dish_for_a_partner_who_cannot_serve_it() { // the hatch is out of reach for both
        let full = json!({"of": ["Seaweed", cooked(), "Cucumber"]}); let t = room(vec![json!({"id": 6, "name": "hatch", "pos": [30,0,9], "serve": true, "holds_id": null}), json!({"id": 70, "name": "plate", "pos": [1.2,0.5,3.6], "plate": "Plate", "food": full})], json!({"pos": [0.6, 0, 1.8]}));
        let p = chef(json!([4.8, 0, 1.8]), json!({})); let k = Kitchen { things: &t.things, orders: &t.orders, me: &t.me, partner: Some(&p), nav: &t.nav, aboard: &HashSet::new() }; assert!(!decide(&k, &Avoid::default()).map_or(false, |s| s.why.contains("to serve"))); }
    #[test] fn sauces_from_the_machine() { // a hot dog lacks only mustard; the machine (30) can be reached, and so can its button (31)
        let machine = |f: &str| { let mut e: HashMap<u32, Entity> = [serde_json::from_value::<Entity>(json!({"id": 30, "name": "DLC11_condiment_dispenser", "pos": [2.4,0,3.6], "food": f})).unwrap()].into_iter().map(|e| (e.id, e)).collect(); floor_food(&mut e, &[]); assert!(e[&30].holds_id.is_none()); e.remove(&30).unwrap() };
        let make = |f: &str, me: Value| { let mut t = room(vec![json!({"id": 8, "name": "x", "pos": [30,0,9]}), json!({"id": 31, "name": "p_dlc08_button_Condiments", "pos": [3.6,0,3.6]}), json!({"id": 9, "name": "x", "pos": [30,0,9]}), json!({"id": 70, "name": "plate", "pos": [1.2,0.5,3.6], "plate": "Plate", "food": {"of": ["DLC11_HotDogBun"]}})], me); t.things.insert(30, machine(f));
            t.orders = vec![serde_json::from_value(json!({"name": "Hotdog", "plate": "Plate", "food": {"of": ["DLC11_HotDogBun", "DLC11_Mustard"]}})).unwrap()]; t };
        assert_eq!(step(&make("DLC11_Mustard", json!({})), &Avoid::default()), (7, Act::Pick)); assert_eq!(step(&make("DLC11_Ketchup", json!({})), &Avoid::default()), (31, Act::Use));
        assert_eq!(step(&make("DLC11_Mustard", json!({"carrying": "plate", "carry_id": 70, "carry_food": {"of": ["DLC11_HotDogBun"]}})), &Avoid::default()), (30, Act::Place)); }
    #[test] fn does_not_lift_pots_on_the_floor() { let mut t = room(vec![json!({"id": 5, "name": "x", "pos": [30,0,9]}), json!({"id": 50, "name": "large_pot", "pos": [4.8,0,0], "cook": 25, "cook_step": "Pot", "cook_time": 12, "needs": "FloorBurner", "room": 4, "food": {"cook": "Pot", "state": "Burnt", "of": ["Rice"]}})], json!({}));
        floor_pots(&mut t.things); let none = Avoid::default(); let k = Kitchen { things: &t.things, orders: &t.orders, me: &t.me, partner: None, nav: &t.nav, aboard: &HashSet::new() }; assert!(!choices(&k, &none).iter().any(|s| s.at == 50 && s.act == Act::Pick)); }
    #[test] fn brings_the_steak_when_the_player_cooks() { // pan on the left shore; chopped meat on 9 here. The only place on the raft (8) is taken by a loose cucumber
        let aboard: HashSet<u32> = [8].into(); let gone = |i: u32| json!({"id": i, "name": "x", "pos": [30,0,9]});
        let make = |on8: Value, on9: Value, me: Value| { let mut t = split(room(vec![gone(1), gone(2), gone(3), gone(4), gone(6), gone(7), json!({"id": 10, "name": "countertop", "pos": [4.8,0,0], "holds_id": null}), json!({"id": 5, "name": "hob", "pos": [0,0,0], "heat": "Hob", "holds_id": 50}), json!({"id": 50, "name": "pan", "pos": [0,0.5,0], "cook": 0, "cook_step": "FryingPan", "cook_time": 12, "needs": "Hob", "food": {"cook": "FryingPan", "state": "Raw", "of": []}}),
                json!({"id": 8, "name": "countertop", "pos": [3.6,0,3.6], "holds_id": on8}), json!({"id": 9, "name": "countertop", "pos": [4.8,0,3.6], "holds_id": on9}), json!({"id": 81, "name": "ChoppedMeat", "pos": [4.8,0.5,3.6], "food": "Meat"}), json!({"id": 82, "name": "ChoppedCucumber", "pos": [3.6,0.5,3.6], "food": "Cucumber"})], me)); t.me.pos = [4.8, 0., 1.8];
            t.orders = vec![serde_json::from_value(json!({"name": "Burger", "plate": "Plate", "food": {"of": [{"cook": "FryingPan", "state": "Cooked", "of": ["Meat"]}, "Bun", "Cucumber"]}})).unwrap()]; t };
        let p = chef(json!([1.2, 0, 1.8]), json!({})); let leave = Avoid { plan: Strategy { leave: Some(Duty::Cook), ..Default::default() }, ..Default::default() }; let go = |t: &T| decide(&Kitchen { things: &t.things, orders: &t.orders, me: &t.me, partner: Some(&p), nav: &t.nav, aboard: &aboard }, &leave).map(|s| (s.at, s.act));
        assert_eq!(go(&make(Value::Null, json!(81), json!({}))), Some((9, Act::Pick)));                                              // room aboard: bring it, although the player cooks
        assert_eq!(go(&make(json!(82), json!(81), json!({}))), Some((8, Act::Pick)));                                                // full: the cucumber comes off
        assert_eq!(go(&make(Value::Null, json!(81), json!({"carrying": "ChoppedCucumber", "carry_id": 82, "carry_food": "Cucumber"}))), Some((10, Act::Place))); } // and goes on land, not back aboard
}
