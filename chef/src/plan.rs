//! One plan for both: what the player does, what the chef does meanwhile, and how the chef finishes the player's half.
//! The rules list sensible pairs, the model picks one; the kitchen itself shows whether the player's half is done.
use crate::{brain::{choices, Avoid, Kitchen, Step}, game::*, words::chinese};
use std::time::Instant;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Kind { Chop, Cook, Plate, Serve, Wash }
/// A piece of work anyone could do: "chop the fish".
#[derive(Debug, Clone, PartialEq)]
pub struct Job { pub kind: Kind, pub what: String }
/// The job behind a move of the planner such as "SushiFish to chop for Sushi_Fish".
pub fn job(why: &str) -> Option<Job> {
    let j = |kind, w: &str| Some(Job { kind, what: w.trim().trim_start_matches("Chopped").to_string() }); if why.contains("ahead") || why.contains("raft") { return None; }
    if why == "wash plates" || why == "take dirty plates" { return j(Kind::Wash, ""); } if let Some(o) = why.strip_prefix("serve ") { return j(Kind::Serve, o); }
    if let Some((w, _)) = why.split_once(" to chop for ") { return j(Kind::Chop, w); } if let Some(r) = why.strip_prefix("chop ") { return r.split_once(" for ").and_then(|x| j(Kind::Chop, x.0)); }
    if let Some((w, _)) = why.split_once(" to cook for ") { return j(Kind::Cook, w); } if let Some(r) = why.strip_prefix("cook ") { return r.split_once(" for ").and_then(|x| j(Kind::Cook, x.0)); }
    if why.starts_with("plate up ") || why.starts_with("get a plate") || why.starts_with("put ") || why.starts_with("pour ") || why.starts_with("leave ") { return None; }
    if let Some((w, _)) = why.split_once(" onto the plate") { return j(Kind::Plate, w); } why.split_once(" for ").and_then(|x| j(Kind::Plate, x.0))
}
fn same(a: &str, b: &str) -> bool { let n = |s: &str| s.to_lowercase().replace("sushi", "").replace("chopped", ""); n(a) == n(b) }
/// How much of this job the kitchen shows as done. It rises when somebody does it.
pub fn progress(j: &Job, things: &std::collections::HashMap<u32, Entity>, score: i64) -> i64 {
    let has = |f: &Food| f.contents().iter().flat_map(|x| x.parts()).any(|p| same(&p, &j.what)) || f.parts().iter().any(|p| same(p, &j.what));
    let plates = || things.values().filter(|e| e.plate.is_some() && e.food.as_ref().map_or(false, has)).count() as i64;
    match j.kind {
        Kind::Wash => -(things.values().filter_map(|e| e.sink).sum::<i32>() + things.values().filter_map(|e| e.dirty).sum::<i32>()) as i64, Kind::Serve => score,
        Kind::Chop => things.values().filter(|e| e.plate.is_none() && e.cook_step.is_none() && e.becomes.is_none() && e.food.as_ref().map_or(false, has)).count() as i64 + plates(),
        Kind::Cook => things.values().filter(|e| e.cook_step.is_some() && e.food.as_ref().map_or(false, has)).count() as i64, Kind::Plate => plates() }
}
impl Job {
    /// For 小智: "切一下鱼".
    pub fn chinese(&self) -> String { let w = chinese(&self.what); match self.kind { Kind::Chop => format!("切一下{w}"), Kind::Cook => format!("把{w}下锅煮上"), Kind::Plate => format!("把{w}放到盘子里"), Kind::Serve => format!("把做好的{w}端上去"), Kind::Wash => "洗一下盘子".into() } }
    fn english(&self) -> String { match self.kind { Kind::Chop => format!("chop {}", self.what), Kind::Cook => format!("cook {}", self.what), Kind::Plate => format!("put {} on the plate", self.what), Kind::Serve => format!("serve {}", self.what), Kind::Wash => "wash the plates".into() } }
    /// What the chef does with it once the player's half is done.
    pub fn then(&self) -> Option<(String, String)> { let w = chinese(&self.what); match self.kind { Kind::Chop => Some((self.what.clone(), format!("我把{w}装盘"))), Kind::Cook => Some((self.what.clone(), format!("等煮好了我来把{w}装盘"))), Kind::Plate => Some((self.what.clone(), "剩下的我来装完".into())), Kind::Wash => Some(("get a plate".into(), "我拿干净盘子接着装".into())), Kind::Serve => None } }
}
#[derive(Debug, Clone)]
pub struct Shared { pub yours: Job, /// The chef's own first move in this plan.
    pub mine: String, pub text: String, pub base: i64, pub made: Instant, /// Since when 小智 has asked for it.
    pub asked: Option<Instant> }
/// Pairs worth considering, best first: up to three jobs for the player, each with something else for the chef.
pub fn pairs(k: &Kitchen, avoid: &Avoid) -> Vec<(Job, Step, String)> {
    let Some(p) = k.partner else { return vec![] }; if p.carrying.is_some() || p.respawning { return vec![]; }
    let nothing = Avoid::default(); let theirs = choices(&Kitchen { me: p, partner: Some(k.me), things: k.things, orders: k.orders, nav: k.nav, aboard: k.aboard }, &nothing);
    let free = Chef { carrying: None, carry_id: None, carry_food: None, ..k.me.clone() }; let own = choices(&Kitchen { me: &free, partner: k.partner, things: k.things, orders: k.orders, nav: k.nav, aboard: k.aboard }, avoid);
    let mut out: Vec<(Job, Step, String)> = vec![]; let mut seen: Vec<Job> = vec![];
    for t in theirs { let Some(j) = job(&t.why) else { continue }; if seen.contains(&j) || seen.len() >= 3 { continue; } seen.push(j.clone());
        for m in own.iter().filter(|m| m.at != t.at && job(&m.why).map_or(true, |x| x != j)).take(2) { let then = match j.kind { Kind::Serve => String::new(), Kind::Wash => ", then you use the clean plates".into(), _ => format!(", then you plate the {}", j.what) }; out.push((j.clone(), m.clone(), format!("Partner: {}. You: {}{then}", j.english(), m.why))); } }
    out.truncate(6); out
}
/// Not the same request over and over, as long as there is something else worth asking for.
pub fn fresh(v: Vec<(Job, Step, String)>, lately: &[Job]) -> Vec<(Job, Step, String)> { if v.iter().any(|x| !lately.contains(&x.0)) { v.into_iter().filter(|x| !lately.contains(&x.0)).collect() } else { v } }
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn reads_jobs_from_moves() { for (w, k, x) in [("SushiFish to chop for Sushi_Fish", Kind::Chop, "SushiFish"), ("chop Cucumber for Sushi_Cucumber", Kind::Chop, "Cucumber"), ("SushiRice to cook for Sushi_Fish", Kind::Cook, "SushiRice"), ("Seaweed for Sushi_Fish", Kind::Plate, "Seaweed"), ("serve Sushi_Fish", Kind::Serve, "Sushi_Fish"), ("take dirty plates", Kind::Wash, "")] { assert_eq!(job(w), Some(Job { kind: k, what: x.into() }), "{w}"); }
        for w in ["Cucumber to chop ahead", "get a plate for Sushi_Fish", "plate up Pot[SushiRice] for Sushi_Fish"] { assert_eq!(job(w), None, "{w}"); } }
    #[test] fn asks_for_something_else_next_time() { let j = |w: &str| Job { kind: Kind::Chop, what: w.into() }; let s = || Step { at: 1, act: crate::skills::Act::Pick, why: String::new(), handover: false }; let v = || vec![(j("Fish"), s(), String::new()), (j("Cucumber"), s(), String::new())];
        assert_eq!(fresh(v(), &[j("Fish")]).len(), 1); assert_eq!(fresh(v(), &[j("Fish"), j("Cucumber")]).len(), 2); }
    #[test] fn sees_the_job_done() { let e = |v: serde_json::Value| { let e: Entity = serde_json::from_value(v).unwrap(); (e.id, e) }; let fish = Job { kind: Kind::Chop, what: "SushiFish".into() };
        let raw: std::collections::HashMap<u32, Entity> = [e(serde_json::json!({"id": 1, "name": "SushiFish", "pos": [0,0,0], "becomes": "SushiFish"}))].into(); let cut = [e(serde_json::json!({"id": 1, "name": "ChoppedSushiFish", "pos": [0,0,0], "food": "SushiFish"}))].into();
        assert_eq!(progress(&fish, &raw, 0), 0); assert_eq!(progress(&fish, &cut, 0), 1); assert_eq!(fish.chinese(), "切一下鱼");
        let rice = Job { kind: Kind::Cook, what: "SushiRice".into() }; let pot = [e(serde_json::json!({"id": 2, "name": "pot", "pos": [0,0,0], "cook_step": "Pot", "food": {"cook": "Pot", "state": "Raw", "of": ["SushiRice"]}}))].into(); assert_eq!(progress(&rice, &raw, 0), 0); assert_eq!(progress(&rice, &pot, 0), 1); }
}
