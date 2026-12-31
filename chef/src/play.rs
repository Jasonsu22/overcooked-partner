//! Voice play: the listener writes what it heard, this turns it into tasks and runs them one by one.
use crate::{llm::Llm, memory::Memory, brain::{advice, choices, counts, describe, ashore, cargo, decide, leaving, sail_to_fire, Avoid, Duty, Kitchen, Leave, Step, Strategy}, game::*, skills::*, words::*};
use crate::trace; use serde::Deserialize; use serde_json::json;
use std::{collections::{HashMap, VecDeque}, io::{BufRead, BufReader}, process::{Child, Command, Stdio}, sync::{atomic::{AtomicBool, Ordering::SeqCst}, Arc, Mutex}, time::Instant};

#[derive(Deserialize, Default)]
#[serde(default)]
struct Line { utt: u64, kind: String, text: String, since_speech_ms: u64, asr_ms: u64 }
pub struct Job { pub utt: u64, pub task: Task, pub heard: Instant }
#[derive(Default)]
pub struct Queue { pub jobs: VecDeque<Job>, pub running: Option<u64>, acted: Option<(u64, Heard)>, pub paused: bool, /// Standing instructions; the planner reads them before every action.
    pub plan: Strategy, /// The player is doing this kind of work for now: he said so, or was asked to.
    pub hands_off: Option<(Duty, Instant)>, /// Asked to wash when there was nothing to wash: do it when plates come back.
    pub wash_later: Option<Instant> }
struct Listener(Child);
impl Drop for Listener { fn drop(&mut self) { let _ = self.0.kill(); let _ = self.0.wait(); } }

fn listen(out: impl std::io::Read, q: Arc<Mutex<Queue>>, cancel: Arc<AtomicBool>, done: Arc<AtomicBool>) {
    for line in BufReader::new(out).lines().map_while(Result::ok) {
        let Ok(l) = serde_json::from_str::<Line>(&line) else { continue };
        if l.kind == "ready" { println!("Listening. He cooks on his own; you can say \"grab me a cucumber\", \"两只虾\", \"stop\", \"continue\"."); continue; }
        let heard = parse(&l.text);
        if l.kind == "partial" && heard != Heard::Stop { continue; } // mid-sentence only "stop" counts
        let mut q = q.lock().unwrap();
        let repeat = q.acted.as_ref().map_or(false, |(u, h)| *u == l.utt && *h == heard);
        if repeat || (heard == Heard::Nothing && l.kind != "final") { continue; }
        println!("heard \"{}\" ({} ms after you spoke, {} ms to transcribe)", l.text, l.since_speech_ms, l.asr_ms);
        match &heard {
            Heard::Nothing => { println!("  not a request"); continue }
            Heard::NotYet => println!("  he does the cooking on his own; on request he can only fetch things so far"),
            Heard::Resume => { q.paused = false; println!("  back to work"); }
            Heard::Stop => { q.jobs.clear(); if q.running.is_some() { cancel.store(true, SeqCst); } println!("  dropped the order, still cooking"); }
            Heard::Fix(item) => { q.jobs.clear(); cancel.store(true, SeqCst); println!("  dropping that{}", item.as_ref().map(|i| format!(", {i:?} instead")).unwrap_or_default()); if let Some(i) = item { q.jobs.push_back(Job { utt: l.utt, task: i.clone(), heard: Instant::now() }); } }
            Heard::Do(tasks) => {
                // the same sentence, now heard more completely: replace what its first half asked for
                if q.acted.as_ref().map_or(false, |a| a.0 == l.utt) { q.jobs.retain(|j| j.utt != l.utt); if q.running == Some(l.utt) { cancel.store(true, SeqCst); } }
                if q.running.is_none() { cancel.store(true, SeqCst); } // drop his own work at once: you go first
                for t in tasks { q.jobs.push_back(Job { utt: l.utt, task: t.clone(), heard: Instant::now() }); }
            }
        }
        q.acted = Some((l.utt, heard));
    }
    done.store(true, SeqCst);
}

impl Worker {
    /// Keep one plan for both players: make it, watch the player's half, and pick up from there.
    fn together(&mut self, g: &Game, me: &Chef, partner: Option<&Chef>, nav: &Nav, avoid: &Avoid) {
        use crate::plan::*; let Some(live) = g.live.clone() else { return }; let k = Kitchen { things: &g.entities, orders: &g.orders, me, partner, nav, aboard: &g.aboard };
        let now = live.lock().unwrap().shared.clone(); let show = |s: &Shared, state: &str| trace::send("rules", "link", "plan", &s.text, json!({"kind": format!("{:?}", s.yours.kind), "what": s.yours.what, "state": state, "you": s.yours.chinese(), "chef": s.mine, "then": s.yours.then().map(|t| t.1)}));
        if let Some(s) = &now {
            let p = progress(&s.yours, &g.entities, g.score as i64); live.lock().unwrap().progress = p;
            if p > s.base { // done, by whoever: go on from there
                if s.asked.is_some() { self.asked_for.push(s.yours.clone()); if self.asked_for.len() > 2 { self.asked_for.remove(0); } if let Some((what, _)) = s.yours.then() { self.focus = Some((what, Instant::now() + std::time::Duration::from_secs(if s.yours.kind == Kind::Cook { 32 } else { 15 }))); } show(s, "done"); let mut l = live.lock().unwrap(); l.happened(format!("teamwork done: {}", s.yours.chinese())); }
                live.lock().unwrap().shared = None; self.theirs = None;
            } else if s.asked.map_or(s.made.elapsed().as_secs() >= 8, |t| t.elapsed() > crate::crew::WAIT) { // never asked, or nobody did it
                if s.asked.is_some() { self.asked_for.push(s.yours.clone()); if self.asked_for.len() > 2 { self.asked_for.remove(0); } show(s, "nobody did it"); let mut l = live.lock().unwrap(); l.happened(format!("teamwork late: {}", s.yours.chinese())); self.focus = Some((s.yours.what.clone(), Instant::now() + std::time::Duration::from_secs(15))); }
                live.lock().unwrap().shared = None; self.theirs = None;
            } else { if p < s.base { if let Some(x) = &mut live.lock().unwrap().shared { x.base = p; } } self.theirs = s.asked.map(|_| s.yours.clone()); return; }
        }
        let Some(l) = &mut self.llm else { return };
        if let Some((id, v, t)) = self.planning.take() {
            match l.answer(id, std::time::Duration::ZERO) {
                Some(i) if i < v.len() => { let (yours, mine, text) = v[i].clone(); let s = Shared { base: progress(&yours, &g.entities, g.score as i64), yours, mine: mine.why, text, made: Instant::now(), asked: None }; show(&s, "new"); live.lock().unwrap().shared = Some(s); }
                _ if t.elapsed().as_secs() < 5 => self.planning = Some((id, v, t)), _ => {} }
        } else if self.planned.map_or(true, |t| t.elapsed().as_secs() >= 3) {
            let v = fresh(pairs(&k, avoid), &self.asked_for); if v.is_empty() { return; } self.planned = Some(Instant::now());
            let names: Vec<String> = v.iter().map(|x| x.2.clone()).collect(); trace::send("rules", "model", "moves", "plans for both of you", json!({"moves": names})); if let Some(id) = l.ask(&format!("Plan for both chefs. {}", describe(&k, avoid)), &names) { self.planning = Some((id, v, Instant::now())); }
        }
    }
}
/// Has this move just been made twice, with nothing but putting down in between?
pub fn circling(trail: &[(u32, Act)], now: (u32, Act)) -> bool { let n = trail.len(); n >= 4 && trail[n - 2] == now && trail[n - 4] == now && trail[n - 1].1 == Act::Place && trail[n - 3].1 == Act::Place && trail[n - 1].0 == trail[n - 3].0 }
/// Thrown twice already, and here it is again?
pub fn comes_back(thrown: &[u32], item: u32) -> bool { thrown.iter().filter(|t| **t == item).count() >= 2 }
/// His own work: one action at a time, chosen fresh from the live kitchen.
#[derive(Default)]
struct Worker { failed: HashMap<(u32, Act), Instant>, given: HashMap<u32, Instant>, last: String, idle: Option<Instant>, sailed: Option<Instant>, burning: Option<Instant>, plan: Strategy, care: u32, pub llm: Option<Llm>, told: Option<Instant>, pressed: Option<Instant>, lead: bool, wished: Vec<(String, Instant)>, /// The next move, asked for while the current one is under way.
    ahead: Option<(u64, Vec<(u32, Act)>, Instant)>, /// The shared plan the model is thinking about.
    planning: Option<(u64, Vec<(crate::plan::Job, Step, String)>, Instant)>, theirs: Option<crate::plan::Job>, focus: Option<(String, Instant)>, planned: Option<Instant>, /// What the player was asked for last.
    asked_for: Vec<crate::plan::Job>, /// His last moves, and those that only led round in a circle.
    stuck: Option<Instant>, /// He put something on the raft since the last crossing; crossings in a row that changed nothing, and what was aboard then.
    loaded: bool, crossed: u32, cargo: Vec<u32>, trail: Vec<(u32, Act, Instant)>, circles: HashMap<(u32, Act), Instant>, /// What he threw lately: an item that keeps coming back into his hands goes onto a counter instead.
    thrown: Vec<(u32, Instant)> }
impl Worker {
    fn step(&mut self, g: &mut Game) {
        let (Some(nav), Ok(me)) = (g.nav.clone(), g.chef().cloned()) else { return };
        if g.finished || g.paused || !me.active || me.respawning || g.entities.is_empty() { return; }
        self.failed.retain(|_, t| t.elapsed().as_secs() < 5); self.circles.retain(|_, t| t.elapsed().as_secs() < 12); self.given.retain(|_, t| t.elapsed().as_secs() < 40);
        if g.entities.values().any(|e| e.fire) { self.burning.get_or_insert_with(Instant::now); } else { self.burning = None; }
        self.thrown.retain(|t| t.1.elapsed().as_secs() < 30);
        let mut avoid = Avoid { recipes: g.recipes.clone(), gate: g.gate.shut(), plan: self.plan.clone(), care: self.care, lead: self.lead, theirs: self.theirs.clone(), focus: self.focus.as_ref().filter(|f| f.1 > Instant::now()).map(|f| f.0.clone()), fire_waits: self.burning.map_or(false, |t| t.elapsed().as_secs() >= 3), failed: self.failed.keys().chain(self.circles.keys()).copied().collect(), items: self.given.keys().copied().collect(), impatient: self.idle.map_or(false, |t| t.elapsed().as_secs() >= 3) };
        if me.carry_id.map_or(false, |i| comes_back(&self.thrown.iter().map(|t| t.0).collect::<Vec<_>>(), i)) { avoid.failed.insert((0, Act::Throw)); }
        let partner = g.partner().cloned();
        let (mut step, to_fire, leave, on_land, loaded) = { let k = Kitchen { things: &g.entities, orders: &g.orders, me: &me, partner: partner.as_ref(), nav: &nav, aboard: &g.aboard }; (decide(&k, &avoid), sail_to_fire(&k, &avoid), leaving(&k, &avoid), ashore(&k, &avoid), cargo(&k)) };
        let raft = if g.afloat() { None } else { nearest(g, |e| e.name.contains("ControlTerminal")) };
        if to_fire && raft.is_some() { step = None; self.idle = Instant::now().checked_sub(std::time::Duration::from_secs(5)); self.sailed = None; } // no time to lose
        // raft manners: after it docks, others get time to step off; whoever cannot step off here takes it across; the rest only if idle for long
        let docked_for = g.raft_moved.map_or(99., |t| t.elapsed().as_secs_f32()); let idle_for = self.idle.map_or(0., |t| t.elapsed().as_secs_f32());
        let mate_near = match (partner.as_ref(), g.raft) { (Some(p), Some(r)) => (p.pos[0] - r.0).abs() < 7., _ => false };
        // not by the clock: stay while the partner still has business with the raft, go when he has none
        let (mate_here, mate_uses) = if g.aboard.is_empty() { (false, false) } else { crate::brain::mate_needs_raft(&Kitchen { things: &g.entities, orders: &g.orders, me: &me, partner: partner.as_ref(), nav: &nav, aboard: &g.aboard }) };
        let patience = if to_fire { 0. } else if !on_land { 1. } else if loaded { 1.5 } else if !mate_near { 2.5 } else { 7. };
        // food on the other shore is about to burn, and we are the one on the raft: back at once
        let far = { let k = Kitchen { things: &g.entities, orders: &g.orders, me: &me, partner: partner.as_ref(), nav: &nav, aboard: &g.aboard }; if g.aboard.is_empty() { 99. } else { crate::brain::burning_over_there(&k) } }; let on = |p: &[f32; 3]| g.raft.map_or(false, |r| (p[0] - r.0).abs() < 2.2);
        let hurry = far < 9. && raft.is_some() && !to_fire && on(&me.pos) && !partner.as_ref().map_or(false, |p| on(&p.pos)) && me.carrying.is_none(); if hurry { step = None; }
        // the partner over there is stuck, and what he needs is aboard: go now, our own work can wait (but finish what is in hand or goes on the raft)
        let stuck = raft.is_some() && loaded && crate::brain::mate_stuck(&Kitchen { things: &g.entities, orders: &g.orders, me: &me, partner: partner.as_ref(), nav: &nav, aboard: &g.aboard });
        if stuck { self.stuck.get_or_insert_with(Instant::now); } else { self.stuck = None; }
        let aboard_now = { let mut v: Vec<u32> = g.entities.values().filter(|e| g.aboard.contains(&e.id)).filter_map(|e| e.holds_id.flatten()).collect(); v.sort(); v }; if aboard_now != self.cargo { self.cargo = aboard_now; self.crossed = 0; }
        let deliver = self.loaded && self.stuck.map_or(false, |t| t.elapsed().as_secs_f32() > 1.5) && docked_for > 4. && !g.afloat() && !to_fire && me.carrying.is_none() && leave == Leave::Go
            && !step.as_ref().map_or(false, |s| g.aboard.contains(&s.at) || s.why.contains("onto the raft") || s.why.contains("fire") || s.why.contains("burn") || s.why.starts_with("serve"));
        if deliver { step = None; }
        if step.is_none() { self.idle.get_or_insert_with(Instant::now); }
        if step.is_none() && !g.orders.is_empty() && !g.afloat() && (hurry || deliver || idle_for > patience) && (to_fire || hurry || deliver || docked_for > if mate_uses { 11. } else if mate_here { 2.5 } else { 1.5 } + self.crossed.min(3) as f32 * 4.) { // not back and forth for nothing
            // nothing left to do on this side: if there is a raft, take it across
            if let (Some(_), false, Leave::First(s)) = (raft, to_fire, &leave) { step = Some(s.clone()); }
            else if let (Some(id), true) = (raft, to_fire || hurry || leave == Leave::Go) {
                println!("[{:3.0}s] take the raft across", g.elapsed); self.last.clear(); g.cancel.store(false, SeqCst);
                if me.carrying.is_some() { if let Err(e) = put_down(g) { println!("        {e}"); } }
                if let Err(e) = sail(g, id) { println!("        {e}"); } self.sailed = Some(Instant::now()); self.idle = None; self.loaded = false; self.crossed += 1; return;
            }
        }
        if g.live.is_some() && self.told.map_or(true, |t| t.elapsed().as_millis() > 400) { // what XiaoZhi sees when he looks
            let s = describe(&Kitchen { things: &g.entities, orders: &g.orders, me: &me, partner: partner.as_ref(), nav: &nav, aboard: &g.aboard }, &Avoid::default()); let a = advice(&Kitchen { things: &g.entities, orders: &g.orders, me: &me, partner: partner.as_ref(), nav: &nav, aboard: &g.aboard }, step.as_ref()); let n = counts(&Kitchen { things: &g.entities, orders: &g.orders, me: &me, partner: partner.as_ref(), nav: &nav, aboard: &g.aboard }); g.tell(|l| { l.kitchen = s; l.ask_player = a; l.counts = n; }); self.told = Some(Instant::now()); }
        if g.live.is_some() && g.aboard.is_empty() { self.together(g, &me, partner.as_ref(), &nav, &avoid); }
        let mut decided = json!({"by": "rules"});
        // the rules say what is possible, the model says which
        if let (Some(l), true, Some(first)) = (&mut self.llm, step.is_some(), &step) {
            let k = Kitchen { things: &g.entities, orders: &g.orders, me: &me, partner: partner.as_ref(), nav: &nav, aboard: &g.aboard }; let c = choices(&k, &avoid);
            if c.len() > 1 && c[0].at == first.at { let names: Vec<String> = c.iter().map(|s| s.why.clone()).collect(); let asked = Instant::now();
                // thought about it on the way here: use that if the move is still possible, otherwise ask now
                let ready = self.ahead.take().filter(|a| a.2.elapsed().as_secs() < 12).and_then(|a| l.answer(a.0, std::time::Duration::from_millis(120)).and_then(|p| a.1.get(p).cloned())).and_then(|w| c.iter().position(|s| (s.at, s.act) == w)); let early = ready.is_some();
                let answer = ready.or_else(|| l.pick(&describe(&k, &avoid), &names)); let ms = asked.elapsed().as_millis() as u64;
                if answer.is_none() { decided = json!({"by": if ms > 400 { "late" } else { "rules" }, "moves": names, "pick": 0, "ms": ms}); }
                if let Some(mut i) = answer { let wish = i;
                // the same wish again within seconds: it led nowhere, so the rules decide
                if i > 0 { let again = self.wished.iter().filter(|w| w.0 == names[i] && w.1.elapsed().as_secs() < 8).count(); if again >= 1 { i = 0; } else { self.wished.push((names[i].clone(), Instant::now())); if self.wished.len() > 6 { self.wished.remove(0); } } }
                decided = json!({"ahead": early, "by": if wish != i { "overruled" } else { "model" }, "moves": names, "pick": i, "wish": wish, "ms": ms});
                if i > 0 { println!("        model: {} (rules: {})", names[i], names[0]); } step = Some(c[i].clone()); } }
            if l.asked > 0 && l.asked % 25 == 0 { println!("        model: {} choices, {} other than the rules, {} too late, {} ms on average", l.asked, l.differed, l.late, l.took.as_millis() / (l.asked - l.late).max(1) as u128); }
        }
        // stuck, and there is a button: press it. The nearer chef does, and not again until it has had time to work
        if step.is_none() && !g.orders.is_empty() && idle_for > 2.5 && self.pressed.map_or(true, |t| t.elapsed().as_secs() >= 7) {
            if let Some(b) = nearest(g, is_button) { let p = g.entities[&b].pos; let d = |q: &[f32; 3]| (q[0] - p[0]).hypot(q[2] - p[2]);
                if partner.as_ref().map_or(true, |q| d(&me.pos) <= d(&q.pos)) || idle_for > 6. {
                    println!("[{:3.0}s] press the button", g.elapsed); g.cancel.store(false, SeqCst); if me.carrying.is_some() { let _ = put_down(g); }
                    match interact(g, b, Act::Use) { Ok(()) => g.tell(|l| l.did("pressed the button")), Err(e) => println!("        {e}") } self.pressed = Some(Instant::now()); self.idle = None; self.last.clear(); return;
                } }
        }
        let Some(step) = step else {
            if self.idle.get_or_insert_with(Instant::now).elapsed().as_millis() > 1500 {
                let why = format!("waiting ({})", crate::brain::explain(&Kitchen { things: &g.entities, orders: &g.orders, me: &me, partner: partner.as_ref(), nav: &nav, aboard: &g.aboard }, &avoid)); g.tell(|l| l.chef_is = why.clone());
                let head: String = why.chars().filter(|c| !c.is_ascii_digit()).collect(); if head != self.last { println!("[{:3.0}s] {why}", g.elapsed); self.last = head; }
            }
            return
        };
        // pick up, put down, pick up, put down: whatever the reason, leave that thing alone for a while
        let now = (step.at, step.act); self.trail.retain(|x| x.2.elapsed().as_secs() < 9);
        if step.act == Act::Pick && circling(&self.trail.iter().map(|x| (x.0, x.1)).collect::<Vec<_>>(), now) { println!("        going in circles, doing something else"); self.circles.insert(now, Instant::now()); self.trail.clear(); self.ahead = None; return; }
        self.trail.push((now.0, now.1, Instant::now())); if self.trail.len() > 8 { self.trail.remove(0); }
        self.idle = None;
        if g.live.is_some() { // for the dashboard
            if let Some(m) = decided["moves"].as_array() { trace::send("rules", "model", "moves", &format!("{} possible moves", m.len()), json!({"moves": m})); if decided["by"] != "late" { trace::send("model", "rules", "pick", decided["wish"].as_u64().or(Some(0)).and_then(|w| m[w as usize].as_str()).unwrap_or(""), decided.clone()); } }
            else { decided["why"] = json!(if me.carrying.is_some() { "hands full: finish this first" } else if avoid.plan.duty.map_or(false, |d| d.covers(&step.why)) { "the job you gave him" } else if step.why.contains("fire") || step.why.contains("burn") { "emergency" } else { "only one sensible move" }); }
            trace::send("rules", "hands", "move", &step.why, decided); }
        // while this move is under way, let the model think about the next one
        self.ahead = None;
        if let (Some(l), Some((t, c))) = (&mut self.llm, crate::brain::after(&g.entities, &me, &step)) { let k = Kitchen { things: &t, orders: &g.orders, me: &c, partner: partner.as_ref(), nav: &nav, aboard: &g.aboard }; let v = choices(&k, &avoid);
            if v.len() > 1 { let names: Vec<String> = v.iter().map(|s| s.why.clone()).collect(); if let Some(id) = l.ask(&describe(&k, &avoid), &names) { self.ahead = Some((id, v.iter().map(|s| (s.at, s.act)).collect(), Instant::now())); } } }
        let began = Instant::now();
        g.tell(|l| l.chef_is = step.why.clone());
        if step.why != self.last { println!("[{:3.0}s] {}", g.elapsed, step.why); self.last = step.why.clone(); }
        g.cancel.store(false, SeqCst);
        let held = me.carry_id;
        match interact(g, step.at, step.act) {
            Ok(()) => { if let (Act::Throw, Some(i)) = (step.act, held) { self.thrown.push((i, Instant::now())); } self.crossed = 0; if step.act == Act::Place && g.aboard.contains(&step.at) { self.loaded = true; } if g.live.is_some() { trace::send("hands", "game", "done", &step.why, json!({"ms": began.elapsed().as_millis() as u64})); } g.tell(|l| l.did(&step.why)); if let (true, Some(i)) = (step.handover, held) { self.given.insert(i, Instant::now()); } let n = g.entity_updates + 1; while g.entity_updates < n { if g.next().is_err() { return; } } } // see the result before deciding again
            Err(e) => { if g.live.is_some() { trace::send("hands", "rules", if g.stopped() { "dropped" } else { "failed" }, &format!("{}: {e}", step.why), json!({"ms": began.elapsed().as_millis() as u64})); } if !g.stopped() { println!("        {e}"); let urgent = crate::skills::new("rescue") && step.why.starts_with("save food"); // burning food is worth another try right away
                self.failed.insert((step.at, step.act), if urgent { Instant::now().checked_sub(std::time::Duration::from_secs(4)).unwrap_or_else(Instant::now) } else { Instant::now() }); } }
        }
    }
}

pub fn play(g: &mut Game, wavs: &[String], voice_on: bool) -> Res<()> {
    if !voice_on { let mut w = Worker { lead: std::env::var("CHEF_LLM").map_or(false, |v| v == "lead"), llm: if std::env::var_os("CHEF_LLM").is_some() { Llm::start() } else { None }, ..Default::default() }; loop { g.next()?; w.step(g); } }
    let voice = std::env::current_exe().map_err(|e| e.to_string())?.ancestors().nth(4).ok_or("bad install")?.join("voice");
    let mut cmd = Command::new(voice.join(".venv/bin/python")); cmd.arg("-I").arg(voice.join("listen.py"));
    if !wavs.is_empty() { cmd.arg("--wav").args(wavs); }
    let log = std::fs::File::create(voice.join("listen.log")).map_err(|e| e.to_string())?;
    let mut child = Listener(cmd.stdin(Stdio::null()).stdout(Stdio::piped()).stderr(log).spawn().map_err(|e| format!("listener: {e}"))?);
    let out = child.0.stdout.take().unwrap(); let q = Arc::new(Mutex::new(Queue::default())); let done = Arc::new(AtomicBool::new(false));
    { let (q, c, d) = (q.clone(), g.cancel.clone(), done.clone()); std::thread::spawn(move || listen(out, q, c, d)); }
    work(g, &q, &done, !wavs.is_empty(), None, None)
}
/// Requests first, his own cooking in between. Runs until the game or the listener goes away.
pub fn work(g: &mut Game, q: &Mutex<Queue>, done: &AtomicBool, test: bool, level: Option<&Mutex<Option<String>>>, memory: Option<&Mutex<Memory>>) -> Res<()> {
    let mut last: Option<String> = None; let mut worker = Worker { lead: std::env::var("CHEF_LLM").map_or(false, |v| v == "lead"), llm: if std::env::var_os("CHEF_LLM").is_some() { Llm::start() } else { None }, ..Default::default() }; let mut asked: Option<Instant> = None;
    loop {
        if let Some(l) = level { // a new round was asked for: the menus may need a few seconds before they take it
            let mut l = l.lock().unwrap(); if l.as_deref().map_or(false, |n| n == g.scene && g.elapsed > 0.) { *l = None; asked = None; }
            if let (Some(n), true) = (l.as_ref(), ["StartScreen", "Lobbies"].contains(&g.scene.as_str()) && asked.map_or(true, |t| t.elapsed().as_secs() > 15)) { println!("starting {n}"); g.start_level(n); asked = Some(Instant::now()); }
        }
        g.next()?; // while idle we send nothing, so chef 2 stays free
        if let Some(m) = memory { let mut m = m.lock().unwrap(); m.watch(g); worker.care = m.care(&g.scene);
            // a standing job belongs to the kitchen it was given in
            if g.nav.is_some() && !g.entities.is_empty() && g.elapsed > 0. && !g.finished { let mut q = q.lock().unwrap(); if m.leaves_behind(&g.scene, &q.plan) { println!("new kitchen: the old standing jobs end here"); q.plan = Default::default(); m.set_plan(&q.plan); } } }
        { let mut q = q.lock().unwrap(); if q.wash_later.map_or(false, |t| t.elapsed().as_secs() > 60) || g.finished { q.wash_later = None; }
          if q.wash_later.is_some() && q.jobs.is_empty() && g.entities.values().any(|e| (e.sink.unwrap_or(0) > 0 || e.holds_id.flatten().and_then(|i| g.entities.get(&i)).map_or(false, |i| i.dirty.unwrap_or(0) > 0)) && crate::skills::cost(g, e.id).is_some()) { q.wash_later = None; q.jobs.push_back(Job { utt: 0, task: Task::Now(Duty::Wash), heard: Instant::now() }); } }
        let job = { let mut q = q.lock().unwrap(); let j = q.jobs.pop_front(); q.running = j.as_ref().map(|j| j.utt); if j.is_some() { g.cancel.store(false, SeqCst); } j };
        if job.is_none() && !q.lock().unwrap().paused && !done.load(SeqCst) { worker.plan = { let q = q.lock().unwrap(); let mut p = q.plan.clone(); if p.leave.is_none() { p.leave = q.hands_off.filter(|h| h.1.elapsed() < crate::crew::WAIT).map(|h| h.0).filter(|d| p.duty != Some(*d)); } p }; worker.step(g); continue; }
        let Some(mut job) = job else {
            if done.load(SeqCst) { return if !test { Err("the listener stopped; see voice/listen.log".into()) } else { Ok(()) }; }
            continue
        };
        let in_round = g.nav.is_some() && !g.entities.is_empty() && g.chef().is_ok();
        if !in_round { println!("  no round running, skipped {:?}", job.task); continue; }
        if g.live.is_some() { trace::send("link", "hands", "order", &format!("{:?}", job.task), json!({"waited": job.heard.elapsed().as_millis() as u64})); }
        g.tell(|l| l.chef_is = format!("doing the player's request: {:?}", job.task));
        match &job.task { // "another one" repeats the last item asked for
            Task::Again => match &last { Some(i) => job.task = Task::Fetch(i.clone()), None => { println!("  another what? nothing was asked for yet"); continue } },
            Task::Fetch(i) => last = Some(i.clone()), _ => {}
        }
        g.moved_after = Some(job.heard);
        let r = match &job.task {
            Task::Again => unreachable!(),
            Task::Chop(i) => chop(g, i).map(|s| { let b = nearest(g, |e| e.chop_board && e.holds.is_some()).and_then(|b| g.entities.get(&b)).and_then(|e| e.holds_id.flatten()); if let Some(i) = b { worker.given.insert(i, Instant::now()); } s }),
            Task::Now(d) => { let d = *d; put_down(g).and_then(|_| { // that work and nothing else, until there is none left
                let t = Instant::now(); let mut did = 0; worker.plan = Strategy { duty: Some(d), leave: None, first: worker.plan.first.clone() }; worker.idle = None;
                while t.elapsed().as_secs() < 20 && did < 6 && !g.stopped() && (did == 0 || q.lock().unwrap().jobs.is_empty()) { // a newer order does not wait for all of it
                    let n = g.entity_updates + 1; while g.entity_updates < n { g.next()?; } let (Some(nav), me) = (g.nav.clone(), g.chef()?.clone()) else { break }; let partner = g.partner().cloned();
                    let avoid = Avoid { plan: worker.plan.clone(), failed: worker.failed.iter().filter(|x| x.1.elapsed().as_secs() < 5).map(|x| *x.0).collect(), items: worker.given.keys().copied().collect(), ..Default::default() };
                    let step = decide(&Kitchen { things: &g.entities, orders: &g.orders, me: &me, partner: partner.as_ref(), nav: &nav, aboard: &g.aboard }, &avoid);
                    let Some(s) = step.filter(|s| me.carrying.is_some() || d.covers(&s.why)) else { break }; println!("[{:3.0}s] {}", g.elapsed, s.why); g.tell(|l| l.chef_is = s.why.clone());
                    match interact(g, s.at, s.act) { Ok(()) => { did += 1; g.tell(|l| l.did(&s.why)); if d == Duty::Serve && s.act == Act::Place && s.why.starts_with("serve ") { break; } } Err(e) => { if g.stopped() { return Err("stopped".into()); } println!("        {e}"); worker.failed.insert((s.at, s.act), Instant::now()); } }
                }
                if did > 0 { Ok(format!("{d:?} done").to_lowercase()) } else { Err(match d { Duty::Wash => { q.lock().unwrap().wash_later = Some(Instant::now()); return Ok("no dirty plates yet, washing them as soon as they come back".into()); } Duty::Serve => "nothing is ready to serve yet".into(), _ => "there is nothing of that to do".to_string() }) } }) }
            Task::Raft => match nearest(g, |e| e.name.contains("ControlTerminal")) {
                None => Err("the raft is not on my side, or there is none".into()),
                Some(_) if mate_gets(g, |e| e.name.contains("ControlTerminal")) => Ok("the raft is already with the player".into()),
                Some(t) => { worker.crossed = 2; worker.loaded = false; sail(g, t).map(|_| "brought the raft over to the player".to_string()) } }, // and stays there a while
            Task::PutDown => put_down(g).map(|_| "put it down".to_string()),
            Task::Fetch(i) => put_down(g).and_then(|_| fetch(g, i)).map(|(at, got)| { if let Some(i) = g.entities.get(&at).and_then(|e| e.holds_id.flatten()) { worker.given.insert(i, Instant::now()); } if !g.aboard.is_empty() && g.aboard.contains(&at) { format!("{got} came over to you on the raft") } else { format!("{got} is on the counter for you") } }),
        };
        g.send(Pad::default())?;
        let dropped = r.is_err() && g.stopped();
        if let Ok(s) = &r { g.tell(|l| l.did(s)); }
        if r.is_err() && !dropped { g.tell(|l| l.requests_failed += 1); }
        g.tell(|l| l.last_request = match &r { Ok(s) => format!("done: {s}"), _ if dropped => "dropped, because the player changed their mind".into(), Err(e) => format!("failed: {e}") });
        if g.live.is_some() { let (k, m) = match &r { Ok(s) => ("order_done", s.clone()), _ if dropped => ("dropped", "the player changed their mind".into()), Err(e) => ("order_failed", e.clone()) }; trace::send("hands", "link", k, &m, json!({"ms": job.heard.elapsed().as_millis() as u64})); }
        match r { Ok(s) => println!("  done: {s} ({:.1}s)", job.heard.elapsed().as_secs_f32()), Err(e) => println!("  {e}") }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn stops_throwing_what_comes_back() { assert!(comes_back(&[7, 3, 7], 7)); assert!(!comes_back(&[7, 3, 4], 7)); }
    #[test] fn notices_going_in_circles() { use Act::*; assert!(circling(&[(7, Pick), (8, Place), (7, Pick), (8, Place)], (7, Pick))); assert!(!circling(&[(7, Pick), (8, Place)], (7, Pick)));
        assert!(!circling(&[(1, Pick), (5, Place), (1, Pick), (6, Place)], (1, Pick))); } // two portions of rice into two pots is honest work
}
