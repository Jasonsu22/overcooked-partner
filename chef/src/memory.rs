//! What the chef remembers between rounds: the player's wishes, and how each kitchen went. A small file, memory.json, on this Mac only.
use crate::{brain::{Duty, Strategy}, game::*};
use serde::{Deserialize, Serialize};
use std::{collections::{BTreeMap, HashSet}, path::PathBuf, time::{Duration, Instant}};

const NOTES: usize = 30;
#[derive(Serialize, Deserialize, Default, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct Kitchen { pub rounds: u32, pub best: i64, pub last: i64, pub burnt_last: u32, pub fires_last: u32, /// 0-3: how early he goes back to food on the stove. Rises after a round with burnt food, falls after a clean one.
    pub care: u32 }
#[derive(Serialize, Deserialize, Default, Clone, Debug, PartialEq)]
pub struct Fix { pub instead_of: String, pub wanted: String }
#[derive(Serialize, Deserialize, Default, Debug)]
#[serde(default)]
pub struct Memory { pub duty: Option<String>, pub leave: Option<String>, pub first: Option<String>, /// The kitchen those three were said in.
    pub plan_kitchen: Option<String>, /// In the player's words: "I like to serve myself".
    pub notes: Vec<String>, pub corrections: Vec<Fix>, pub kitchens: BTreeMap<String, Kitchen>, #[serde(skip)] file: Option<PathBuf>, #[serde(skip)] round: Round, #[serde(skip)] still: Option<Instant>, #[serde(skip, default = "three_seconds")] patience: Duration }
fn three_seconds() -> Duration { Duration::from_secs(3) }
#[derive(Default, Debug)]
struct Round { scene: String, elapsed: f32, score: i64, burnt: u32, fires: u32, bad: HashSet<u32>, on_fire: bool, done: bool }
impl Memory {
    pub fn open(file: PathBuf) -> Memory {
        let mut m = match std::fs::read_to_string(&file) { Err(_) => Memory::default(),
            Ok(s) => serde_json::from_str(&s).unwrap_or_else(|e| { let aside = file.with_extension("broken.json"); println!("memory.json is unreadable ({e}); kept as {}", aside.display()); std::fs::rename(&file, aside).ok(); Memory::default() }) };
        m.file = Some(file); m.patience = three_seconds(); m
    }
    pub fn home() -> PathBuf { std::env::current_exe().ok().and_then(|p| p.ancestors().nth(4).map(|d| d.join("memory.json"))).unwrap_or("memory.json".into()) }
    pub fn save(&self) { let Some(f) = &self.file else { return }; let tmp = f.with_extension("tmp"); let r = std::fs::write(&tmp, serde_json::to_string_pretty(self).unwrap_or_default()).and_then(|_| std::fs::rename(&tmp, f)); if let Err(e) = r { println!("could not save memory: {e}"); } }
    pub fn plan(&self) -> Strategy { Strategy { duty: self.duty.as_deref().and_then(Duty::named), leave: self.leave.as_deref().and_then(Duty::named), first: self.first.clone() } }
    pub fn set_plan(&mut self, p: &Strategy) { let name = |d: Option<Duty>| d.map(|d| format!("{d:?}").to_lowercase()); self.duty = name(p.duty); self.leave = name(p.leave); self.first = p.first.clone(); self.save(); }
    pub fn plan_is_for(&mut self, scene: &str) { self.plan_kitchen = Some(scene.into()); self.save(); }
    /// True when the standing jobs were given in another kitchen. Said between rounds, they are for the next one.
    pub fn leaves_behind(&mut self, scene: &str, plan: &Strategy) -> bool {
        if *plan == Strategy::default() || self.plan_kitchen.as_deref() == Some(scene) { return false; }
        if self.plan_kitchen.as_deref().map_or(false, |k| ["StartScreen", "Lobbies", ""].contains(&k)) { self.plan_is_for(scene); return false; } true
    }
    pub fn note(&mut self, s: &str) { let s: String = s.trim().chars().take(200).collect(); if s.is_empty() || self.notes.contains(&s) { return; } self.notes.push(s); if self.notes.len() > NOTES { self.notes.remove(0); } self.save(); }
    pub fn corrected(&mut self, instead_of: &str, wanted: &str) { if instead_of == wanted { return; } self.corrections.push(Fix { instead_of: instead_of.into(), wanted: wanted.into() }); if self.corrections.len() > NOTES { self.corrections.remove(0); } self.save(); }
    pub fn care(&self, scene: &str) -> u32 { self.kitchens.get(scene).map_or(0, |k| k.care) }
    /// Follow the round; when it is over, learn from it.
    pub fn watch(&mut self, g: &Game) {
        if !self.tick(&g.scene, g.elapsed, g.paused, g.score as i64) { return; }
        for e in g.entities.values() { let bad = e.food.as_ref().map_or(false, |f| f.state() == "Burnt"); if bad { if self.round.bad.insert(e.id) { self.round.burnt += 1; } } else { self.round.bad.remove(&e.id); } }
        let fire = g.entities.values().any(|e| e.fire); if fire && !self.round.on_fire { self.round.fires += 1; } self.round.on_fire = fire;
    }
    /// True while the round is running. The clock stops (without being cleared) when time is up, so a clock that stands still is the end, unless the game is paused.
    fn tick(&mut self, scene: &str, elapsed: f32, paused: bool, score: i64) -> bool {
        if self.round.scene != scene || elapsed + 5. < self.round.elapsed && elapsed > 0. { self.finish(); self.round = Round { scene: scene.into(), elapsed, ..Default::default() }; self.still = None; }
        if elapsed > self.round.elapsed + 0.001 { self.round.elapsed = elapsed; self.round.score = score; self.still = None; return !self.round.done; }
        if elapsed < 60. || paused || self.round.done { self.still = None; return false; }
        self.round.score = score; // the last order may still be counted
        if self.still.get_or_insert_with(Instant::now).elapsed() > self.patience { self.finish(); self.round = Round { scene: scene.into(), elapsed, done: true, ..Default::default() }; self.still = None; }
        false
    }
    fn finish(&mut self) {
        let r = std::mem::take(&mut self.round); if r.elapsed < 60. || r.done { return; } // joined late or stopped early: nothing to learn
        let k = self.kitchens.entry(r.scene.clone()).or_default();
        k.best = if k.rounds == 0 { r.score } else { k.best.max(r.score) }; k.rounds += 1; k.last = r.score; k.burnt_last = r.burnt; k.fires_last = r.fires;
        k.care = if r.burnt > 0 { (k.care + 1).min(3) } else { k.care.saturating_sub(1) };
        println!("remembered {}: score {}, best {}, {} burnt, {} fires; care for the stove now {}", r.scene, k.last, k.best, r.burnt, r.fires, k.care); self.save();
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn m(score: i64, burnt: u32) -> Round { Round { scene: "k".into(), elapsed: 150., score, burnt, ..Default::default() } }
    #[test] fn learns_from_burnt_food() { let mut a = Memory::default(); a.round = m(100, 2); a.finish(); assert_eq!((a.care("k"), a.kitchens["k"].best), (1, 100)); a.round = m(300, 0); a.finish(); assert_eq!((a.care("k"), a.kitchens["k"].best, a.kitchens["k"].rounds), (0, 300, 2));
        a.round = Round { elapsed: 20., ..m(9, 5) }; a.finish(); assert_eq!(a.kitchens["k"].rounds, 2); }
    #[test] fn survives_a_restart() { let f = std::env::temp_dir().join(format!("chef-memory-{}.json", std::process::id())); std::fs::remove_file(&f).ok();
        { let mut a = Memory::open(f.clone()); a.set_plan(&Strategy { duty: Some(Duty::Wash), leave: Some(Duty::Serve), first: Some("fish".into()) }); a.note("我喜欢自己上菜"); a.note("我喜欢自己上菜"); a.corrected("cucumber", "rice"); a.round = m(50, 1); a.finish(); }
        let b = Memory::open(f.clone()); assert_eq!(b.plan(), Strategy { duty: Some(Duty::Wash), leave: Some(Duty::Serve), first: Some("fish".into()) }); assert_eq!((b.notes.len(), b.corrections.len(), b.care("k")), (1, 1, 1));
        std::fs::write(&f, "{oops").unwrap(); let c = Memory::open(f.clone()); assert!(c.notes.is_empty()); let aside = f.with_extension("broken.json"); assert!(aside.exists()); std::fs::remove_file(aside).ok(); std::fs::remove_file(f).ok(); }
    #[test] fn the_round_ends_when_the_clock_stops() { let mut a = Memory { patience: Duration::ZERO, ..Default::default() }; let nap = || std::thread::sleep(Duration::from_millis(2));
        a.tick("k", 0.5, false, 0); a.tick("k", 100., false, 50); for _ in 0..3 { a.tick("k", 100., true, 50); nap(); } assert!(a.kitchens.is_empty()); // only paused
        a.tick("k", 180., false, 300); for _ in 0..4 { a.tick("k", 180., false, 320); nap(); } assert_eq!((a.kitchens["k"].rounds, a.kitchens["k"].last), (1, 320)); // time is up, counted once
        a.tick("Lobbies", 0., false, 0); a.tick("k", 0.5, false, 0); a.tick("k", 150., false, 400); a.tick("Lobbies", 0., false, 0); assert_eq!((a.kitchens["k"].rounds, a.kitchens["k"].best), (2, 400)); } // left early, straight to the menu
    #[test] fn standing_jobs_stay_in_their_kitchen() { let mut m = Memory::default(); let p = Strategy { leave: Some(Duty::Cook), ..Default::default() }; assert!(m.leaves_behind("sushi", &p)); m.plan_is_for("raft");
        assert!(!m.leaves_behind("raft", &p)); assert!(m.leaves_behind("sushi", &p)); assert!(!m.leaves_behind("sushi", &Strategy::default())); m.plan_is_for("Lobbies"); assert!(!m.leaves_behind("sushi", &p)); assert!(!m.leaves_behind("sushi", &p)); assert!(m.leaves_behind("raft", &p)); }
}
