//! What passes between the parts, one JSON line each, for the dashboard (dash/). Only on this Mac; starts afresh when it gets large.
use serde_json::{json, Value};
use std::{fs::{File, OpenOptions}, io::Write, path::PathBuf, sync::Mutex, time::{SystemTime, UNIX_EPOCH}};
static OUT: Mutex<Option<(File, u64)>> = Mutex::new(None);
const LIMIT: u64 = 8_000_000;
fn path() -> Option<PathBuf> { Some(std::env::current_exe().ok()?.ancestors().nth(4)?.join("dash/chef.jsonl")) }
/// Recording is on only for `remote`, the program that works with XiaoZhi.
pub fn start() { if let Some(p) = path() { if let Some(d) = p.parent() { std::fs::create_dir_all(d).ok(); } if let Ok(f) = OpenOptions::new().create(true).write(true).truncate(true).open(p) { *OUT.lock().unwrap() = Some((f, 0)); } } }
/// `from` and `to` are parts: player, xiaozhi, link, rules, model, hands, game.
pub fn send(from: &str, to: &str, kind: &str, text: &str, more: Value) {
    let mut o = OUT.lock().unwrap(); let Some((f, n)) = o.as_mut() else { return };
    let t = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_millis() as u64); let l = format!("{}\n", json!({"t": t, "from": from, "to": to, "kind": kind, "text": text, "more": more}));
    if *n > LIMIT { if f.set_len(0).is_err() { return; } use std::io::Seek; f.rewind().ok(); *n = 0; } if f.write_all(l.as_bytes()).is_ok() { *n += l.len() as u64; }
}
