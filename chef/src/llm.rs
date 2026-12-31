//! The language model that picks among the moves the rules allow. It runs beside us; if it is slow or gone, the rules decide.
//! CHEF_MODEL says which: "builtin" (Qwen through pick.py) or "ollama:NAME", any model Ollama has on this computer.
use serde::Deserialize;
use std::{io::{BufRead, BufReader, Read, Write}, net::TcpStream, process::{Child, Command, Stdio}, sync::{mpsc::{channel, Receiver, Sender}, Mutex}, time::{Duration, Instant}};
/// How the model is doing, for the window in the game.
#[derive(serde::Serialize, Clone, Default)]
pub struct Health { pub model: String, pub model_state: String, pub model_ms: u32, pub model_asked: u32, pub model_late: u32 }
pub static HEALTH: Mutex<Option<Health>> = Mutex::new(None);
const HEAD: &str = include_str!("../head.txt");
fn health(f: impl FnOnce(&mut Health)) { f(HEALTH.lock().unwrap().get_or_insert_with(Default::default)); }

/// One request to Ollama on this computer. HTTP/1.0, so the whole answer comes in one piece and the connection ends.
fn ollama(path: &str, body: &serde_json::Value, wait: Duration) -> Result<serde_json::Value, String> {
    let at = std::env::var("OLLAMA_AT").unwrap_or("127.0.0.1:11434".into()); let e = |x: std::io::Error| x.to_string(); let mut s = TcpStream::connect(&at).map_err(e)?; s.set_read_timeout(Some(wait)).map_err(e)?; s.set_nodelay(true).map_err(e)?;
    let b = body.to_string(); write!(s, "POST {path} HTTP/1.0\r\nHost: {at}\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{b}", b.len()).map_err(e)?;
    let mut a = String::new(); s.read_to_string(&mut a).map_err(e)?; let (head, rest) = a.split_once("\r\n\r\n").ok_or("no answer")?; let v: serde_json::Value = serde_json::from_str(rest.trim()).map_err(|x| x.to_string())?;
    if head.lines().next().map_or(false, |l| l.contains(" 200")) { Ok(v) } else { Err(v["error"].as_str().unwrap_or("refused").to_string()) }
}
/// The letter the model chose. Some models put a word or a bracket around it.
fn letter(said: &str, moves: usize) -> Option<usize> { let t = said.rsplit("</think>").next().unwrap_or("").trim(); let c: Vec<char> = t.chars().collect(); (0..c.len()).find(|&i| c[i].is_ascii_uppercase() && (c[i] as usize - 65) < moves && !(i > 0 && c[i - 1].is_alphanumeric()) && !c.get(i + 1).map_or(false, |n| n.is_alphanumeric())).map(|i| c[i] as usize - 65) }
fn ask_ollama(model: &str, think: &mut bool, kitchen: &str, moves: &[String], wait: Duration) -> Result<Option<usize>, String> {
    let list: Vec<String> = moves.iter().take(6).enumerate().map(|(i, m)| format!("{} {m}", (65 + i as u8) as char)).collect();
    let mut q = serde_json::json!({"model": model, "stream": false, "keep_alive": "30m", "options": {"temperature": 0, "num_predict": 3, "num_ctx": 2048}, "messages": [{"role": "user", "content": format!("{HEAD}\n{kitchen}\nMoves:\n{}", list.join("\n"))}]});
    if *think { q["think"] = false.into(); }
    match ollama("/api/chat", &q, wait) { Err(e) if *think && e.contains("think") => { *think = false; ask_ollama(model, think, kitchen, moves, wait) } Err(e) => Err(e), Ok(v) => Ok(letter(v["message"]["content"].as_str().unwrap_or(""), moves.len())) }
}
#[derive(Deserialize)]
struct Question { id: u64, kitchen: String, moves: Vec<String> }
#[derive(Deserialize, Default)]
#[serde(default)]
struct Reply { ready: bool, id: u64, pick: usize, /// It answered, but not with one of the letters.
    unclear: bool }
pub struct Llm { child: Option<Child>, tx: Box<dyn Write + Send>, rx: Receiver<Reply>, ready: bool, id: u64, early: Vec<(u64, usize)>, pub asked: u32, pub late: u32, pub differed: u32, pub took: Duration }
impl Drop for Llm { fn drop(&mut self) { if let Some(c) = &mut self.child { let _ = c.kill(); let _ = c.wait(); } } }
impl Llm {
    pub fn start() -> Option<Llm> {
        let which = std::env::var("CHEF_MODEL").unwrap_or("builtin".into()); health(|h| *h = Health { model: which.clone(), model_state: "starting".into(), ..Default::default() });
        let l = if let Some(name) = which.strip_prefix("ollama:") { Some(Self::through_ollama(name.to_string())) } else { Self::builtin() }; if l.is_none() { health(|h| h.model_state = "missing".into()); } l
    }
    fn new(child: Option<Child>, tx: Box<dyn Write + Send>, rx: Receiver<Reply>) -> Llm { Llm { child, tx, rx, ready: false, id: 0, early: vec![], asked: 0, late: 0, differed: 0, took: Duration::ZERO } }
    /// Any model Ollama has here. A thread asks it one question after the other; an old question nobody waits for any more is dropped.
    fn through_ollama(model: String) -> Llm {
        struct Lines(Sender<String>); impl Write for Lines { fn write(&mut self, b: &[u8]) -> std::io::Result<usize> { let _ = self.0.send(String::from_utf8_lossy(b).into_owned()); Ok(b.len()) } fn flush(&mut self) -> std::io::Result<()> { Ok(()) } }
        let (tx, questions) = channel::<String>(); let (s, rx) = channel(); std::thread::spawn(move || {
            let mut think = true; let two = ["serve it".to_string(), "wash plates".to_string()]; let mut told = String::new();
            loop { // loading a model can take a minute the first time
                match ask_ollama(&model, &mut think, "Orders: Sushi", &two, Duration::from_secs(120)) { Ok(_) => break, Err(e) => { if e != told { println!("ollama ({model}): {e}"); told = e; } health(|h| h.model_state = "missing".into()); std::thread::sleep(Duration::from_secs(5)); } } }
            health(|h| h.model_state = "ready".into()); if s.send(Reply { ready: true, ..Default::default() }).is_err() { return; } let mut open = String::new();
            while let Ok(part) = questions.recv() { open += &part; while let Ok(p) = questions.try_recv() { open += &p; } let lines: Vec<&str> = open.split_inclusive('\n').filter(|l| l.ends_with('\n')).collect(); let Some(q) = lines.last().and_then(|l| serde_json::from_str::<Question>(l).ok()) else { continue }; open.clear();
                let r = match ask_ollama(&model, &mut think, &q.kitchen, &q.moves, Duration::from_secs(8)) { Ok(Some(pick)) => Reply { id: q.id, pick, ..Default::default() }, Ok(None) => Reply { id: q.id, unclear: true, ..Default::default() }, Err(e) => { if e != told { println!("ollama ({model}): {e}"); told = e; } continue } };
                if s.send(r).is_err() { return; } }
        }); Self::new(None, Box::new(Lines(tx)), rx)
    }
    fn builtin() -> Option<Llm> {
        let home = std::env::current_exe().ok()?; let home = home.ancestors().nth(4)?.to_path_buf(); let home = std::env::var_os("CHEF_HOME").map(Into::into).unwrap_or(home);
        let log = std::fs::File::create(home.join("pick.log")).ok()?;
        let mut child = Command::new(home.join("voice/.venv/bin/python")).arg("-I").arg(home.join("agent/pick.py")).env("HF_HUB_OFFLINE", "1").stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(log).spawn().ok()?;
        let tx = child.stdin.take()?; let out = child.stdout.take()?; let (s, rx) = channel();
        std::thread::spawn(move || for l in BufReader::new(out).lines().map_while(Result::ok) { if let Ok(r) = serde_json::from_str::<Reply>(&l) { if r.ready { health(|h| h.model_state = "ready".into()); } if s.send(r).is_err() { break; } } });
        Some(Self::new(Some(child), Box::new(tx), rx))
    }
    /// Ask without waiting for the answer. None: the model is not ready.
    pub fn ask(&mut self, kitchen: &str, moves: &[String]) -> Option<u64> {
        while let Ok(r) = self.rx.try_recv() { self.note(r); } if !self.ready { return None; }
        self.id += 1; writeln!(self.tx, "{}", serde_json::json!({"id": self.id, "kitchen": kitchen, "moves": moves})).ok()?; self.asked += 1; Some(self.id)
    }
    fn note(&mut self, r: Reply) { if r.ready { self.ready = true; health(|h| h.model_state = "ready".into()); println!("the model is ready to choose moves"); } else if !r.unclear { self.early.push((r.id, r.pick)); if self.early.len() > 8 { self.early.remove(0); } } }
    /// The answer to an earlier question, if it comes within `wait`.
    pub fn answer(&mut self, id: u64, wait: Duration) -> Option<usize> {
        let t = Instant::now();
        loop { if let Some(i) = self.early.iter().position(|e| e.0 == id) { return Some(self.early.remove(i).1); } match self.rx.recv_timeout(wait.saturating_sub(t.elapsed())) { Ok(r) => self.note(r), Err(_) => return None } }
    }
    /// Index of the chosen move. None: not ready, too slow, or gone.
    pub fn pick(&mut self, kitchen: &str, moves: &[String]) -> Option<usize> {
        let t = Instant::now(); let id = self.ask(kitchen, moves)?;
        let a = self.answer(id, Duration::from_millis(450)); let ms = t.elapsed().as_millis() as u32; let late = a.is_none(); health(|h| { h.model_asked += 1; h.model_late += late as u32; h.model_ms = if h.model_ms == 0 { ms } else { (h.model_ms * 7 + ms) / 8 }; });
        match a { Some(p) => { self.took += t.elapsed(); if p != 0 { self.differed += 1; } (p < moves.len()).then_some(p) } None => { self.late += 1; None } }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn reads_the_letter() { assert_eq!(letter("B", 3), Some(1)); assert_eq!(letter(" (C) wash", 3), Some(2)); assert_eq!(letter("<think>\nA?\n</think>\n\nB.", 2), Some(1)); assert_eq!(letter("Answer: A", 2), Some(0)); assert_eq!(letter("D", 3), None); assert_eq!(letter("", 3), None); assert_eq!(letter("Because", 3), None); }
    #[test] fn picks_through_ollama() { // a stand-in that knows no "think" switch and always takes the second move
        let l = std::net::TcpListener::bind("127.0.0.1:0").unwrap(); std::env::set_var("OLLAMA_AT", l.local_addr().unwrap().to_string());
        std::thread::spawn(move || for c in l.incoming().flatten() { let mut c = c; let mut r = BufReader::new(c.try_clone().unwrap()); let mut n = 0; loop { let mut h = String::new(); r.read_line(&mut h).unwrap(); if let Some(v) = h.strip_prefix("Content-Length: ") { n = v.trim().parse().unwrap(); } if h == "\r\n" { break; } }
            let mut b = vec![0; n]; r.read_exact(&mut b).unwrap(); let q: serde_json::Value = serde_json::from_slice(&b).unwrap(); assert_eq!(q["model"], "tiny"); let (code, a) = if q.get("think").is_some() { ("400 Bad Request", r#"{"error":"\"tiny\" does not support thinking"}"#) } else { ("200 OK", r#"{"message":{"role":"assistant","content":"B"}}"#) }; let _ = write!(c, "HTTP/1.0 {code}\r\n\r\n{a}"); });
        let mut m = Llm::through_ollama("tiny".into()); let moves: Vec<String> = ["serve it", "wash plates", "chop"].map(String::from).to_vec(); let t = Instant::now(); let mut p = None; while p.is_none() && t.elapsed() < Duration::from_secs(5) { p = m.pick("Orders: Sushi", &moves); std::thread::sleep(Duration::from_millis(20)); } assert_eq!(p, Some(1));
        let h = HEALTH.lock().unwrap().clone().unwrap(); assert!(h.model_state == "ready" && h.model_asked >= 1); }
}
