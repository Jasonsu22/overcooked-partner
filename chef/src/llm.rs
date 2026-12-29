//! The language model that picks among the moves the rules allow. It runs beside us; if it is slow or gone, the rules decide.
use serde::Deserialize;
use std::{io::{BufRead, BufReader, Write}, process::{Child, ChildStdin, Command, Stdio}, sync::mpsc::{channel, Receiver}, time::{Duration, Instant}};
#[derive(Deserialize, Default)]
#[serde(default)]
struct Reply { ready: bool, id: u64, pick: usize }
pub struct Llm { child: Child, tx: ChildStdin, rx: Receiver<Reply>, ready: bool, id: u64, early: Vec<(u64, usize)>, pub asked: u32, pub late: u32, pub differed: u32, pub took: Duration }
impl Drop for Llm { fn drop(&mut self) { let _ = self.child.kill(); let _ = self.child.wait(); } }
impl Llm {
    pub fn start() -> Option<Llm> {
        let home = std::env::current_exe().ok()?; let home = home.ancestors().nth(4)?.to_path_buf(); let home = std::env::var_os("CHEF_HOME").map(Into::into).unwrap_or(home);
        let log = std::fs::File::create(home.join("pick.log")).ok()?;
        let mut child = Command::new(home.join("voice/.venv/bin/python")).arg("-I").arg(home.join("agent/pick.py")).env("HF_HUB_OFFLINE", "1").stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(log).spawn().ok()?;
        let tx = child.stdin.take()?; let out = child.stdout.take()?; let (s, rx) = channel();
        std::thread::spawn(move || for l in BufReader::new(out).lines().map_while(Result::ok) { if let Ok(r) = serde_json::from_str(&l) { if s.send(r).is_err() { break; } } });
        Some(Llm { child, tx, rx, ready: false, id: 0, early: vec![], asked: 0, late: 0, differed: 0, took: Duration::ZERO })
    }
    /// Ask without waiting for the answer. None: the model is not ready.
    pub fn ask(&mut self, kitchen: &str, moves: &[String]) -> Option<u64> {
        while let Ok(r) = self.rx.try_recv() { self.note(r); } if !self.ready { return None; }
        self.id += 1; writeln!(self.tx, "{}", serde_json::json!({"id": self.id, "kitchen": kitchen, "moves": moves})).ok()?; self.asked += 1; Some(self.id)
    }
    fn note(&mut self, r: Reply) { if r.ready { self.ready = true; println!("the model is ready to choose moves"); } else { self.early.push((r.id, r.pick)); if self.early.len() > 8 { self.early.remove(0); } } }
    /// The answer to an earlier question, if it comes within `wait`.
    pub fn answer(&mut self, id: u64, wait: Duration) -> Option<usize> {
        let t = Instant::now();
        loop { if let Some(i) = self.early.iter().position(|e| e.0 == id) { return Some(self.early.remove(i).1); } match self.rx.recv_timeout(wait.saturating_sub(t.elapsed())) { Ok(r) => self.note(r), Err(_) => return None } }
    }
    /// Index of the chosen move. None: not ready, too slow, or gone.
    pub fn pick(&mut self, kitchen: &str, moves: &[String]) -> Option<usize> {
        let t = Instant::now(); let id = self.ask(kitchen, moves)?;
        match self.answer(id, Duration::from_millis(450)) { Some(p) => { self.took += t.elapsed(); if p != 0 { self.differed += 1; } (p < moves.len()).then_some(p) } None => { self.late += 1; None } }
    }
}
