//! Commands from XiaoZhi (or any local program): one JSON object per line on 127.0.0.1:48921, one JSON answer per line.
use crate::{memory::Memory, brain::Duty, game::*, play::{work, Job, Queue}, words::*};
use serde::Deserialize;
use serde_json::{json, Value};
use std::{io::{BufRead, BufReader, Write}, net::{TcpListener, TcpStream}, sync::{atomic::{AtomicBool, Ordering::SeqCst}, Arc, Mutex}, time::{Duration, Instant}};

pub const PORT: u16 = 48921;
/// Kitchens he plays well, without moving floors, cars or stairs (Jason: no hard maps).
const LEVELS: &[&str] = &["s_sushi_1_1", "s_sushi_1_2", "s_sushi_1_3", "s_sushi_1_4", "s_balloon_1_5", "s_chinatown_1_1", "s_mine_2_4", "s_mine_2_5", "s_chinatown_1_7", "s_chinatown_1_4", "s_lunar_1_4"];
static LAST: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(usize::MAX);
/// Any of them but the last one.
fn choose(n: usize, last: usize) -> usize { let i = n % LEVELS.len(); if i == last { (i + 1) % LEVELS.len() } else { i } }
#[derive(Deserialize, Default)]
#[serde(default)]
struct Ask { cmd: String, text: String, item: String, count: usize, duty: String, first: String, leave: String }
#[derive(Default)]
pub struct Desk { pub q: Arc<Mutex<Queue>>, pub live: Arc<Mutex<Live>>, pub cancel: Arc<AtomicBool>, pub level: Arc<Mutex<Option<String>>>, recent: Mutex<Vec<(Task, Instant)>>, utt: Mutex<u64>, pub memory: Mutex<Memory>, pub crew: Mutex<crate::crew::Crew> }

/// Small talk also reaches us, so only short sentences that are not questions about food count as orders.
fn chatty(t: &str) -> bool {
    t.chars().filter(|c| !c.is_ascii()).count() > 14 || t.split_whitespace().count() > 10
        || ["喜欢", "什么", "怎么", "多少", "好吃", "昨天", "今天", "what", "why", "how", "like"].iter().any(|w| t.to_lowercase().contains(w))
}
impl Desk {
    fn add(&self, tasks: Vec<Task>) {
        let mut u = self.utt.lock().unwrap(); *u += 1; let mut q = self.q.lock().unwrap();
        if q.running.is_none() { self.cancel.store(true, SeqCst); } // drop his own work at once: you go first
        for task in tasks { q.jobs.push_back(Job { utt: *u, task, heard: Instant::now() }); }
    }
    /// No word stops the chef (Jason, 29 Dec): "stop" and "wait" only drop the order he is on, and he goes on cooking.
    fn stop(&self) -> Value { let mut q = self.q.lock().unwrap(); let had = q.running.is_some() || !q.jobs.is_empty(); q.jobs.clear(); if q.running.is_some() { self.cancel.store(true, SeqCst); } json!({"ok": true, "did": if had { "dropped that order, still cooking" } else { "still cooking" }}) }
    fn resume(&self) -> Value { self.q.lock().unwrap().paused = false; json!({"ok": true, "did": "back to cooking on his own"}) }
    /// Follow up on what 小智 asked of the player.
    fn team(&self) {
        use crate::crew::Then; let t = { let mut l = self.live.lock().unwrap(); self.crew.lock().unwrap().check(&mut l) };
        match t { Then::Nothing => {} Then::Done(_) => self.q.lock().unwrap().hands_off = None, Then::Mine(d) => { self.q.lock().unwrap().hands_off = None; self.add(vec![Task::Now(d)]); } }
    }
    /// Asked for work of which there is none: say so instead of promising it.
    fn nothing_to(&self, d: Duty) -> Option<Value> { let l = self.live.lock().unwrap(); (d == Duty::Wash && l.kitchen.contains("dirty 0.")).then(|| { self.q.lock().unwrap().wash_later = Some(Instant::now()); json!({"ok": true, "did": "no dirty plates yet: I will wash them as soon as they come back"}) }) }
    fn fetch(&self, key: &str, n: usize) -> Value {
        let l = self.live.lock().unwrap();
        if !l.in_round { return json!({"ok": false, "why": "no round is running"}); }
        if !l.items.iter().any(|i| i.to_lowercase().contains(key)) { return json!({"ok": false, "why": format!("no {key} in this kitchen"), "can_fetch": l.crates}); }
        drop(l); self.add(vec![Task::Fetch(key.into()); n.clamp(1, 4)]); json!({"ok": true, "did": format!("fetching {} {key}", n.clamp(1, 4))})
    }
    /// Standing instructions: an empty field stays as it is, "none" clears it.
    fn strategy(&self, duty: &str, first: &str, leave: &str) -> Value {
        let none = |s: &str| s.trim().eq_ignore_ascii_case("none"); let (duty, first, leave) = (duty.trim(), first.trim(), leave.trim());
        if duty.is_empty() && first.is_empty() && leave.is_empty() { return json!({"ok": false, "why": "nothing to change"}); }
        let d = if duty.is_empty() || none(duty) { None } else { match Duty::named(duty) { Some(d) => Some(d), None => return json!({"ok": false, "why": "duty must be cook, chop, wash, serve or none"}) } };
        let v = if leave.is_empty() || none(leave) { None } else { match Duty::named(leave) { Some(d) => Some(d), None => return json!({"ok": false, "why": "leave must be cook, chop, wash, serve or none"}) } };
        let f = if first.is_empty() || none(first) { None } else { match item_key(first) { Some(k) => Some(k.to_string()), None => return json!({"ok": false, "why": format!("unknown food {first}")}) } };
        let mut q = self.q.lock().unwrap(); if !duty.is_empty() { q.plan.duty = d; } if !first.is_empty() { q.plan.first = f; } if !leave.is_empty() { q.plan.leave = v; } if q.plan.duty.is_some() && q.plan.duty == q.plan.leave { if duty.is_empty() { q.plan.duty = None } else { q.plan.leave = None } }
        self.memory.lock().unwrap().set_plan(&q.plan); let scene = self.live.lock().unwrap().scene.clone(); self.memory.lock().unwrap().plan_is_for(&scene);
        if q.running.is_none() { self.cancel.store(true, SeqCst); } // react at once, but finish what the player asked for
        json!({"ok": true, "duty": q.plan.duty.as_ref().map(|d| format!("{d:?}").to_lowercase()), "first": q.plan.first, "left_to_the_player": q.plan.leave.as_ref().map(|d| format!("{d:?}").to_lowercase()), "did": "plan changed; he helps elsewhere when there is none of that work"})
    }
    /// "No, the fish": whatever he was fetching is dropped at once.
    fn correct(&self, task: Option<Task>) -> Value {
        let name = |t: &Task| match t { Task::Fetch(k) | Task::Chop(k) => Some(k.clone()), _ => None }; let item = task.as_ref().and_then(name); let item = item.as_deref();
        { let l = self.live.lock().unwrap(); if !l.in_round { return json!({"ok": false, "why": "no round is running"}); } }
        let mut r = self.recent.lock().unwrap(); r.retain(|x| x.1.elapsed() < Duration::from_secs(10));
        // the player's words and XiaoZhi's tool call both arrive: act on the first
        if let Some(k) = item { if r.last().map_or(false, |x| name(&x.0).as_deref() == Some(k)) { return json!({"ok": true, "did": format!("already fetching {k} instead")}); } }
        if let (Some(k), Some(old)) = (item, r.last().and_then(|x| name(&x.0))) { self.memory.lock().unwrap().corrected(&old, k); }
        if item.is_none() { let mut q = self.q.lock().unwrap(); if q.running.is_none() && q.jobs.is_empty() && q.plan.duty.is_some() { q.plan.duty = None; self.memory.lock().unwrap().set_plan(&q.plan); self.cancel.store(true, SeqCst); return json!({"ok": true, "did": "dropped the standing job, back to doing whatever is needed", "ask_the_player": "what should I do instead?"}); } }
        r.clear(); { let mut q = self.q.lock().unwrap(); q.jobs.clear(); if q.running.is_some() { self.cancel.store(true, SeqCst); } }
        let Some(k) = item else { return json!({"ok": true, "did": "dropped it", "ask_the_player": "what do you want instead?"}) };
        let known = { let l = self.live.lock().unwrap(); l.items.iter().any(|i| i.to_lowercase().contains(k)) }; if !known { return json!({"ok": false, "did": "dropped the old request", "why": format!("no {k} in this kitchen"), "can_fetch": self.live.lock().unwrap().crates}); }
        let t = task.clone().unwrap(); let what = if matches!(t, Task::Chop(_)) { "chopping" } else { "fetching" }; r.push((t.clone(), Instant::now())); drop(r); self.add(vec![t]); json!({"ok": true, "did": format!("dropped that, {what} {k} instead")})
    }
    fn answer(&self, a: Ask) -> Value {
        match a.cmd.as_str() {
            "heard" => { // the player's own words, straight from speech recognition
                let mut a = a; let clauses: Vec<String> = a.text.split(|c| "，。！？,.!?".contains(c)).map(|c| c.trim().to_string()).filter(|c| !c.is_empty()).collect();
                // "你去接，我去洗": one half is his, the other may be ours. Never take his half for an order
                if let Some(d) = taking(&a.text).or_else(|| clauses.iter().find_map(|c| taking(c))) {
                    self.q.lock().unwrap().hands_off = Some((d, Instant::now())); let ours = clauses.iter().filter(|c| taking(c).is_none() && ["你", "帮我", "请"].iter().any(|w| c.contains(w))).find(|c| matches!(parse(c), Heard::Do(v) if !v.contains(&Task::Now(d))));
                    match ours { Some(c) => a.text = c.clone(), None => return json!({"ok": false, "noted": format!("the player does this himself: {d:?}")}) }
                } else if matches!(parse(&a.text), Heard::Nothing) { // "你洗你洗，我才不要洗"
                    if let Some(c) = clauses.iter().find(|c| ["你洗", "你去洗", "你切", "你上菜", "你去上菜"].iter().any(|w| c.contains(w)) && !chatty(c) && matches!(parse(c), Heard::Do(_))) { a.text = c.clone(); }
                }
                let took = self.q.lock().unwrap().hands_off.filter(|h| h.1.elapsed() < Duration::from_millis(200));
                // a long sentence is mostly talk, but one part of it may be an order: "米饭要熟了，你洗个碗"
                let whole = a.text.clone(); if chatty(&whole) && !["喜欢", "什么", "怎么", "多少", "好吃", "昨天", "what", "why", "how", "like"].iter().any(|w| whole.to_lowercase().contains(w)) { let part = whole.split(|c| "，。！？,.!?".contains(c)).map(str::trim).filter(|p| !p.is_empty() && !chatty(p)).filter(|p| matches!(parse(p), Heard::Do(_) | Heard::Fix(Some(_)))).last(); if let Some(p) = part { a.text = p.to_string(); } }
                if chatty(&a.text) || !self.live.lock().unwrap().in_round { return json!({"ok": false}); }
                match parse(&a.text) {
                    Heard::Stop => self.stop(), Heard::Resume => self.resume(), Heard::NotYet | Heard::Nothing => json!({"ok": false}), Heard::Fix(item) => self.correct(item),
                    // "cook the fish ones first" is about orders, not a request to bring fish: leave it to the model
                    Heard::Do(_) if ["先做", "你来做", "做鱼", "负责", "优先", "订单", "first", "make", "order"].iter().any(|w| a.text.to_lowercase().contains(w)) => json!({"ok": false}),
                    Heard::Do(tasks) => {
                        self.crew.lock().unwrap().settled(); { let mut q = self.q.lock().unwrap(); q.hands_off = took;
                            // asking him for it ends "leave that to me"
                            if let Some(Task::Now(d)) = tasks.first() { if q.plan.leave == Some(*d) { q.plan.leave = None; self.memory.lock().unwrap().set_plan(&q.plan); } } }
                        if let Some(Task::Now(d)) = tasks.first() { if let Some(v) = self.nothing_to(*d) { return v; } }
                        { let l = self.live.lock().unwrap(); for t in &tasks { if let Task::Fetch(k) | Task::Chop(k) = t { if !l.items.iter().any(|i| i.to_lowercase().contains(k.as_str())) { return json!({"ok": false, "why": format!("no {k} in this kitchen")}); } } } }
                        let mut r = self.recent.lock().unwrap(); for t in &tasks { r.push((t.clone(), Instant::now())); } drop(r);
                        let names: Vec<String> = tasks.iter().map(|t| match t { Task::Fetch(k) => k.clone(), Task::Chop(k) => format!("chopping {k}"), Task::Now(d) => format!("{d:?} now").to_lowercase(), Task::Again => "another one".into(), Task::PutDown => "put it down".into(), Task::Raft => "bringing the raft over".into() }).collect();
                        self.add(tasks); json!({"ok": true, "did": format!("on it: {}", names.join(", "))})
                    }
                }
            }
            "fetch" => {
                let Some(key) = item_key(&a.item) else { return json!({"ok": false, "why": "unknown item", "can_fetch": self.live.lock().unwrap().crates}) };
                let mut r = self.recent.lock().unwrap(); r.retain(|x| x.1.elapsed() < Duration::from_secs(10));
                // the same words already reached him directly a moment ago
                if r.iter().any(|x| x.0 == Task::Chop(key.into())) { return json!({"ok": true, "did": format!("already chopping {key} for the player")}); }
                if r.iter().any(|x| x.0 == Task::Fetch(key.into()) || x.0 == Task::Again) { return json!({"ok": true, "did": format!("already fetching {key}")}); }
                drop(r); self.fetch(key, a.count)
            }
            "strategy" => self.strategy(&a.duty, &a.first, &a.leave),
            "correct" => { let key = item_key(&a.item); if !a.item.trim().is_empty() && key.is_none() { return json!({"ok": false, "why": "unknown item", "can_fetch": self.live.lock().unwrap().crates}); } self.correct(key.map(|k| Task::Fetch(k.into()))) }
            "remember" => { if a.text.trim().is_empty() { return json!({"ok": false, "why": "nothing to remember"}); } self.memory.lock().unwrap().note(&a.text); json!({"ok": true, "did": "remembered for the next rounds"}) }
            "memory" => { let scene = self.live.lock().unwrap().scene.clone(); let m = self.memory.lock().unwrap(); let last: Vec<_> = m.corrections.iter().rev().take(5).collect();
                json!({"ok": true, "player_told_me": m.notes, "standing_job": m.duty, "left_to_the_player": m.leave, "orders_first": m.first, "recent_corrections": last, "this_kitchen": m.kitchens.get(&scene), "best_scores": m.kitchens.iter().map(|(n, k)| (n.clone(), k.best)).collect::<std::collections::BTreeMap<_, _>>()}) }
            "chop" => { let Some(key) = item_key(&a.item) else { return json!({"ok": false, "why": "unknown item"}) }; let mut r = self.recent.lock().unwrap(); r.retain(|x| x.1.elapsed() < Duration::from_secs(10));
                if r.iter().any(|x| x.0 == Task::Chop(key.into())) { return json!({"ok": true, "did": format!("already chopping {key}")}); }
                if !self.live.lock().unwrap().items.iter().any(|i| i.to_lowercase().contains(key)) { return json!({"ok": false, "why": format!("no {key} in this kitchen")}); }
                r.push((Task::Chop(key.into()), Instant::now())); drop(r); self.add(vec![Task::Chop(key.into())]); json!({"ok": true, "did": format!("chopping {key}, it will be on the board")}) }
            "turn" => { self.team(); let (best, l) = { let l = self.live.lock().unwrap(); let n = l.scene.clone(); drop(l); let b = self.memory.lock().unwrap().kitchens.get(&n).map(|k| k.best); (b, self.live.lock().unwrap()) };
                let mut l = l; let mut c = self.crew.lock().unwrap(); let v = c.turn(&l, best); if c.asked_plan() { if let Some(s) = &mut l.shared { s.asked = Some(Instant::now()); } } if let Some(d) = c.waiting_for() { drop(l); let mut q = self.q.lock().unwrap(); if v["plan"] == "ask" { q.hands_off = Some((d, Instant::now())); } } v }
            "chat" => { self.team(); let l = self.live.lock().unwrap(); json!({"ok": true, "in_round": l.in_round, "doing_not_done_yet": l.chef_is, "just_did": l.just_did, "event": l.news(), "event_id": l.event_id, "ask_player": l.ask_player, "score": l.score, "kitchen": l.kitchen}) }
            "now" => { let Some(d) = Duty::named(&a.duty) else { return json!({"ok": false, "why": "duty must be cook, chop, wash or serve"}) }; if let Some(v) = self.nothing_to(d) { return v; } let mut r = self.recent.lock().unwrap(); r.retain(|x| x.1.elapsed() < Duration::from_secs(10));
                if r.iter().any(|x| x.0 == Task::Now(d)) { return json!({"ok": true, "did": "already on it"}); } r.push((Task::Now(d), Instant::now())); drop(r); self.add(vec![Task::Now(d)]); json!({"ok": true, "did": format!("{d:?} now").to_lowercase()}) }
            "note" => { // from the voice app: something 小智 should bring up himself
                let mut l = self.live.lock().unwrap(); if !l.in_round || !(a.text == "no answer yet" || a.text.starts_with("request failed: ")) { return json!({"ok": false}); } l.happened(a.text.chars().take(160).collect()); json!({"ok": true}) }
            "health" => { let l = self.live.lock().unwrap(); let mut v = json!({"ok": true, "in_round": l.in_round, "chef_is": l.chef_is, "score": l.score}); if let Some(h) = crate::llm::HEALTH.lock().unwrap().clone() { for (k, x) in serde_json::to_value(h).unwrap().as_object().unwrap() { v[k] = x.clone(); } } v }
            "stop" => self.stop(), "continue" => self.resume(),
            "put_down" => { self.add(vec![Task::PutDown]); json!({"ok": true, "did": "putting it down"}) }
            "start" => {
                let l = self.live.lock().unwrap(); if l.in_round { return json!({"ok": false, "why": "a round is already running"}); }
                if l.scene.is_empty() { return json!({"ok": false, "why": "the game is not open"}); }
                let n = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.subsec_nanos() as usize / 1000); let i = choose(n, LAST.load(SeqCst)); LAST.store(i, SeqCst); let pick = LEVELS[i];
                *self.level.lock().unwrap() = Some(pick.into()); self.q.lock().unwrap().paused = false; json!({"ok": true, "did": "starting a new round, ready in about 20 seconds"})
            }
            "status" => { let l = self.live.lock().unwrap(); let mut v = serde_json::to_value(&*l).unwrap_or_default(); v["ok"] = json!(true); let (p, plan) = { let q = self.q.lock().unwrap(); (q.paused, q.plan.clone()) }; v["duty"] = json!(plan.duty.map(|d| format!("{d:?}").to_lowercase())); v["first"] = json!(plan.first); v["left_to_the_player"] = json!(plan.leave.map(|d| format!("{d:?}").to_lowercase())); v["paused"] = json!(p); if p { v["chef_is"] = json!("standing still, waiting for the player to say continue"); } if l.in_round && !p { v["chef_is"] = json!(format!("still doing this, NOT done yet: {}", l.chef_is)); } v["waiting_requests"] = json!(self.q.lock().unwrap().jobs.len()); v }
            _ => json!({"ok": false, "why": "unknown command"}),
        }
    }
    fn serve(&self, s: TcpStream) {
        s.set_read_timeout(Some(Duration::from_secs(5))).ok(); let Ok(mut out) = s.try_clone() else { return };
        for line in BufReader::new(s).lines().map_while(Result::ok) {
            let Ok(a) = serde_json::from_str::<Ask>(&line) else { return }; // not ours (a web page, say): hang up
            let (cmd, about) = (a.cmd.clone(), [&a.text, &a.item, &a.duty, &a.first].iter().filter(|s| !s.is_empty()).map(|s| s.as_str()).collect::<Vec<_>>().join(" ")); let r = self.answer(a);
            if cmd != "status" && cmd != "health" && cmd != "chat" && cmd != "turn" { crate::trace::send(if cmd == "heard" { "player" } else { "xiaozhi" }, "link", &cmd, &about, json!({"ok": r["ok"], "did": r["did"], "why": r["why"]})); }
            if cmd != "status" && cmd != "health" && cmd != "chat" && cmd != "turn" { println!("{cmd} \"{about}\" -> {r}"); }
            if writeln!(out, "{r}").is_err() { return; }
        }
    }
}
pub fn remote(me: &str) -> Res<()> {
    let door = TcpListener::bind(("127.0.0.1", PORT)).map_err(|e| format!("another chef is already listening: {e}"))?; let desk = Arc::new(Desk { memory: Mutex::new(Memory::open(Memory::home())), ..Default::default() }); { let p = desk.memory.lock().unwrap().plan(); if p != Default::default() { println!("remembered from last time: {p:?}"); } desk.q.lock().unwrap().plan = p; }
    { let d = desk.clone(); std::thread::spawn(move || for s in door.incoming().flatten() { let d = d.clone(); std::thread::spawn(move || d.serve(s)); }); }
    crate::trace::start();
    println!("Waiting for XiaoZhi's commands. He cooks on his own meanwhile."); let mut told = String::new();
    loop { // stay up between rounds, loading screens and game restarts
        let e = match Game::connect(me) { Ok(mut g) => { g.cancel = desk.cancel.clone(); g.live = Some(desk.live.clone()); work(&mut g, &desk.q, &AtomicBool::new(false), false, Some(&desk.level), Some(&desk.memory)).err().unwrap_or_default() } Err(e) => e };
        *desk.live.lock().unwrap() = Live::default(); if e != told { println!("{e}"); told = e; } std::thread::sleep(Duration::from_secs(1));
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn desk() -> Desk { let d = Desk::default(); *d.live.lock().unwrap() = Live { in_round: true, items: vec!["Cucumber".into(), "SushiRice".into()], crates: vec!["Cucumber".into(), "SushiRice".into()], ..Default::default() }; d }
    fn ask(d: &Desk, cmd: &str, s: &str) -> Value { d.answer(Ask { cmd: cmd.into(), text: s.into(), item: s.into(), count: 1, ..Default::default() }) }
    fn jobs(d: &Desk) -> usize { d.q.lock().unwrap().jobs.len() }
    #[test] fn same_request_twice_is_done_once() { let d = desk(); assert_eq!(ask(&d, "heard", "帮我拿个黄瓜")["ok"], true); assert_eq!(ask(&d, "fetch", "黄瓜")["ok"], true); assert_eq!(jobs(&d), 1); ask(&d, "fetch", "rice"); assert_eq!(jobs(&d), 2); }
    #[test] fn small_talk_is_ignored() { let d = desk(); for s in ["我喜欢吃黄瓜", "今天想吃米饭", "你好呀", "What do you want to eat, rice?"] { assert_eq!(ask(&d, "heard", s)["ok"], false, "{s}"); } assert_eq!(jobs(&d), 0); }
    #[test] fn missing_items_are_refused() { let d = desk(); for c in ["fetch", "heard"] { assert_eq!(ask(&d, c, "拿个番茄")["ok"], false); } assert_eq!(jobs(&d), 0); }
    #[test] fn a_correction_replaces_the_request() { let d = desk(); ask(&d, "heard", "帮我拿个黄瓜"); assert_eq!(ask(&d, "heard", "不对，要米饭")["ok"], true); assert_eq!(jobs(&d), 1); assert_eq!(d.q.lock().unwrap().jobs[0].task, Task::Fetch("rice".into()));
        assert_eq!(ask(&d, "correct", "米饭")["ok"], true); assert_eq!(jobs(&d), 1); // the same correction by way of XiaoZhi
        assert_eq!(ask(&d, "correct", "")["ok"], true); assert_eq!(jobs(&d), 0); assert_eq!(ask(&d, "correct", "番茄")["ok"], false); }
    #[test] fn stop_and_continue() { let d = desk(); ask(&d, "heard", "拿个黄瓜"); for s in ["停一下", "等一下", "等等", "算了", "别动", "stop"] { ask(&d, "heard", "拿个黄瓜"); ask(&d, "heard", s); assert_eq!(jobs(&d), 0, "{s}"); assert_eq!(ask(&d, "status", "")["paused"], false, "{s}"); } let d = desk(); ask(&d, "stop", ""); assert_eq!(ask(&d, "status", "")["paused"], false); assert!(!d.cancel.load(SeqCst)); }
    #[test] fn strategy_holds_until_changed() {
        let d = desk(); let plan = |duty: &str, first: &str| d.answer(Ask { cmd: "strategy".into(), duty: duty.into(), first: first.into(), ..Default::default() });
        assert_eq!(plan("wash", "")["ok"], true); assert!(d.cancel.load(SeqCst)); assert_eq!(plan("", "鱼")["ok"], true); let s = ask(&d, "status", ""); assert_eq!((&s["duty"], &s["first"]), (&json!("wash"), &json!("fish")));
        plan("none", ""); let s = ask(&d, "status", ""); assert_eq!((&s["duty"], &s["first"]), (&json!(null), &json!("fish"))); plan("", "none"); assert_eq!(ask(&d, "status", "")["first"], json!(null));
        for (a, b) in [("dance", ""), ("", "石头"), ("", "")] { assert_eq!(plan(a, b)["ok"], false); }
    }
    #[test] fn dishes_are_not_fetched() { let d = desk(); d.live.lock().unwrap().items.push("SushiFish".into()); for s in ["先做鱼的", "你来做鱼寿司", "Make the fish first"] { assert_eq!(ask(&d, "heard", s)["ok"], false, "{s}"); } assert_eq!(jobs(&d), 0); assert_eq!(ask(&d, "heard", "先给我拿条鱼")["ok"], true); }
    #[test] fn nothing_outside_a_round() { let d = Desk::default(); assert_eq!(ask(&d, "heard", "拿个黄瓜")["ok"], false); assert_eq!(ask(&d, "fetch", "黄瓜")["ok"], false); assert_eq!(ask(&d, "start", "")["ok"], false); }
    #[test] fn chopping_is_not_fetching() { let d = desk(); assert_eq!(ask(&d, "heard", "切一下黄瓜吧")["ok"], true); assert_eq!(ask(&d, "fetch", "黄瓜")["ok"], true); assert_eq!(ask(&d, "chop", "黄瓜")["ok"], true); assert_eq!(jobs(&d), 1); assert_eq!(d.q.lock().unwrap().jobs[0].task, Task::Chop("cucumber".into())); }
    #[test] fn a_bare_no_drops_the_standing_job() { let d = desk(); d.q.lock().unwrap().plan.duty = Some(Duty::Wash); assert_eq!(ask(&d, "correct", "")["ok"], true); assert_eq!(d.q.lock().unwrap().plan.duty, None); }
    #[test] fn knows_when_time_is_up() { use crate::game::time_is_up; let t = Instant::now(); let at = |ms: u64| t + Duration::from_millis(ms); let mut c = (0., t);
        assert!(!time_is_up(&mut c, 239.8, false, at(0))); assert!(!time_is_up(&mut c, 240., false, at(200))); assert!(!time_is_up(&mut c, 240., false, at(1000))); assert!(time_is_up(&mut c, 240., false, at(1500)));
        assert!(!time_is_up(&mut c, 0., false, at(9000)));                                                   // the next round: standing at zero is not the end
        assert!(!time_is_up(&mut c, 90., false, at(9100))); assert!(!time_is_up(&mut c, 90., true, at(12000))); assert!(!time_is_up(&mut c, 90., false, at(12300))); } // paused
    #[test] fn who_does_what() { let d = desk(); let q = |d: &Desk| d.q.lock().unwrap().hands_off.map(|h| h.0);
        assert_eq!(ask(&d, "heard", "去接你去接，我去洗，我去洗。")["ok"], false); assert_eq!((q(&d), jobs(&d)), (Some(Duty::Wash), 0));        // he washes, no order for us
        let d = desk(); assert_eq!(ask(&d, "heard", "你去切黄瓜，我去洗。")["ok"], true); assert_eq!((q(&d), jobs(&d)), (Some(Duty::Wash), 1)); assert_eq!(d.q.lock().unwrap().jobs[0].task, Task::Chop("cucumber".into()));
        let d = desk(); ask(&d, "strategy", ""); d.q.lock().unwrap().plan.leave = Some(Duty::Wash); assert_eq!(ask(&d, "heard", "你洗你洗，我才不要洗。")["ok"], true); assert_eq!(d.q.lock().unwrap().jobs[0].task, Task::Now(Duty::Wash)); assert_eq!(d.q.lock().unwrap().plan.leave, None); }
    #[test] fn washes_later() { let d = desk(); d.live.lock().unwrap().kitchen = "Plates: clean 3, dirty 0.".into(); assert_eq!(ask(&d, "heard", "你去洗碗")["ok"], true); assert_eq!(jobs(&d), 0); assert!(d.q.lock().unwrap().wash_later.is_some()); }
    #[test] fn never_the_same_kitchen_twice() { for last in 0..LEVELS.len() { for n in 0..50 { let i = choose(n, last); assert!(i < LEVELS.len() && i != last); } } assert_eq!(choose(3, usize::MAX), 3); }
    #[test] fn things_worth_saying() { let mut l = Live::default(); l.notice(true, 0, false); assert_eq!(l.event_id, 1); l.in_round = true; l.notice(true, 0, false); assert_eq!(l.event_id, 1); l.notice(true, 60, false); assert!(l.event.as_ref().unwrap().contains("+60")); l.score = 60;
        l.notice(true, 60, true); assert!(l.event.as_ref().unwrap().contains("fire")); l.fire = true; l.notice(true, 60, true); assert_eq!(l.event_id, 3); l.notice(false, 60, false); assert!(l.event.as_ref().unwrap().contains("over")); }
    #[test] fn finds_the_order_in_a_long_sentence() { let d = desk(); assert_eq!(ask(&d, "heard", "哎，米饭好像要熟了哦，你洗个碗没帮我洗碗。")["ok"], true); assert_eq!(d.q.lock().unwrap().jobs[0].task, Task::Now(Duty::Wash));
        let d = desk(); assert_eq!(ask(&d, "heard", "太棒太棒，咱们咱们配合的无敌啊，你的反应好快啊。")["ok"], false); assert_eq!(ask(&d, "heard", "好了好了，我要上菜了，今天可以上吗？")["ok"], false); }
    #[test] fn does_not_promise_to_wash_clean_plates() { let d = desk(); d.live.lock().unwrap().kitchen = "Clean plates 3, dirty 0. ".into(); let r = ask(&d, "heard", "你洗个碗吧"); assert!(r["did"].as_str().unwrap().contains("as soon as they come back")); assert_eq!(jobs(&d), 0); d.live.lock().unwrap().kitchen = "Clean plates 1, dirty 2. ".into(); assert_eq!(ask(&d, "heard", "你洗个碗吧")["ok"], true); }
}
