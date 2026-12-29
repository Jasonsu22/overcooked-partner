mod brain; mod memory; mod game; mod llm; mod trace; mod crew; mod plan; mod nav; mod play; mod remote; mod skills; mod words;
use game::*; use skills::*; use std::time::Instant;

fn ready(g: &mut Game) -> Res<()> { let t = Instant::now(); while g.nav.is_none() || g.entities.is_empty() || g.elapsed < 0.1 || !g.chef().map_or(false, |c| c.active) { g.next()?; if t.elapsed().as_secs() > 40 { return Err("no running round".into()); } } Ok(()) }

/// What the planner would do in a saved kitchen (test-tools/dump.sh), without the game.
fn think(files: &[String]) -> Res<()> {
    for f in files {
        let m: Msg = serde_json::from_str(&std::fs::read_to_string(f).map_err(|e| e.to_string())?).map_err(|e| e.to_string())?; let nav = m.nav.ok_or("no floor map")?; let orders = m.orders.unwrap_or_default();
        let mut things: std::collections::HashMap<u32, Entity> = m.entities.unwrap_or_default().into_iter().map(|e| (e.id, e)).collect(); floor_pots(&mut things); floor_food(&mut things, &m.chefs); println!("## {f}");
        for me in &m.chefs { let k = brain::Kitchen { things: &things, orders: &orders, me, partner: m.chefs.iter().find(|c| c.player != me.player), nav: &nav, aboard: &Default::default() }; let a = brain::Avoid::default();
            println!("{} -> {:?}\n   {}\n   reaches {}", me.player, brain::decide(&k, &a), brain::explain(&k, &a), brain::reach(&k)); }
    } Ok(())
}
/// Test stand-in for the player: chef 1 does what 小智 asks, except every third time. Reads the requests from the dashboard log.
fn helper(secs: u64) -> Res<()> {
    let mut g = Game::connect("One")?; ready(&mut g)?; let t = Instant::now(); let file = std::env::current_exe().ok().and_then(|p| p.ancestors().nth(4).map(|d| d.join("dash/chef.jsonl"))).ok_or("no log")?; let (mut seen, mut n) = (0, 0);
    while t.elapsed().as_secs() < secs { g.next()?;
        let rows: Vec<serde_json::Value> = std::fs::read_to_string(&file).unwrap_or_default().lines().filter_map(|l| serde_json::from_str(l).ok()).collect();
        let Some(i) = rows.iter().rposition(|r| r["kind"] == "turn" && r["more"]["plan"] == "ask") else { continue }; let at = rows[i]["t"].as_u64().unwrap_or(0); if at <= seen { continue; } seen = at; if t.elapsed().as_secs() < 2 { continue; }
        let Some(p) = rows[..i].iter().rev().find(|r| r["kind"] == "plan" && r["more"]["state"] == "new") else { continue }; let kind = p["more"]["kind"].as_str().unwrap_or(""); let what = p["more"]["what"].as_str().unwrap_or("").to_string(); n += 1;
        if n % 3 == 0 { println!("player ignores: {kind} {what}"); continue; } println!("player does: {kind} {what}"); let s = Instant::now(); let mut mine = 0;
        while s.elapsed().as_secs() < 12 && mine < 5 { let k = g.entity_updates + 1; while g.entity_updates < k { g.next()?; } let (Some(nav), me) = (g.nav.clone(), g.chef()?.clone()) else { break }; let partner = g.partner().cloned(); let none = Default::default();
            let k = brain::Kitchen { things: &g.entities, orders: &g.orders, me: &me, partner: partner.as_ref(), nav: &nav, aboard: &none }; let a = brain::Avoid::default();
            let step = if me.carrying.is_some() { brain::decide(&k, &a) } else { brain::choices(&k, &brain::Avoid { lead: true, ..Default::default() }).into_iter().find(|s| plan::job(&s.why).map_or(false, |j| format!("{:?}", j.kind) == kind && j.what == what)) };
            let Some(st) = step else { break }; if let Err(e) = interact(&mut g, st.at, st.act) { println!("   {e}"); } mine += 1; }
        println!("   finished after {:.1}s, {mine} moves", s.elapsed().as_secs_f32()); g.send(Pad::default())?;
    } Ok(())
}
fn run() -> Res<()> {
    let a: Vec<String> = std::env::args().skip(1).collect(); if a.first().map_or(false, |x| x == "remote") { return remote::remote("Two"); } if a.first().map_or(false, |x| x == "helper") { return helper(a.get(1).and_then(|x| x.parse().ok()).unwrap_or(60)); } if a.first().map_or(false, |x| x == "think") { return think(&a[1..]); } let mut g = Game::connect(if a.iter().any(|x| x == "--as-one") { "One" } else { "Two" })?;
    match a.first().map(String::as_str) {
        Some("map") => { ready(&mut g)?; let n = g.nav.clone().unwrap(); let mut rows: Vec<Vec<u8>> = n.rows.iter().map(|r| r.bytes().collect()).collect();
            for (p, m) in g.chefs.iter().map(|c| (c.pos, c.player.as_bytes()[0])).chain(g.entities.values().filter_map(|e| e.gives.as_ref().map(|s| (e.pos, s.as_bytes()[0].to_ascii_lowercase())))) { let (c, r) = n.cell(p[0], p[2]); if let Some(x) = rows.get_mut(r as usize).and_then(|r| r.get_mut(c as usize)) { *x = m; } }
            for r in rows.iter().rev() { println!("{}", String::from_utf8_lossy(r)); } println!("{} orders {:?}", g.scene, g.orders.iter().map(|o| (o.name.as_str(), o.food.as_ref().map(|f| f.parts()))).collect::<Vec<_>>()); }
        Some("probe") => { ready(&mut g)?; for (x, z) in [(1., 0.), (-1., 0.), (0., 1.), (0., -1.)] { let b = g.chef()?.pos; let t = Instant::now(); while t.elapsed().as_millis() < 250 { g.next()?; g.send(Pad { x, z, ..Default::default() })?; } let p = g.chef()?.pos; println!("push x={x} z={z} -> moved x={:+.2} z={:+.2}", p[0] - b[0], p[2] - b[2]); } }
        Some("fetch") => { ready(&mut g)?; let what = a.get(1).ok_or("fetch what?")?.clone(); let mut found: Vec<String> = g.entities.values().filter(|e| cost(&g, e.id).is_some()).filter_map(|e| e.gives.clone()).collect(); found.sort(); found.dedup();
            let list = if what == "all" { found.join(",") } else { what }; println!("{}: fetching {list}", g.scene); let items: Vec<&str> = list.split(',').collect(); let n: usize = a.get(2).and_then(|s| s.parse().ok()).unwrap_or(items.len()); let mut ok = 0;
            for i in 0..n { let item = items[i % items.len()]; let t = Instant::now(); let r = fetch(&mut g, item); let s = t.elapsed().as_secs_f32();
                match &r { Ok((id, got)) => { ok += 1; println!("{:2} ok   {item}: {got} on counter {id} in {s:.1}s", i + 1) } Err(e) => println!("{:2} FAIL {item}: {e} ({s:.1}s)", i + 1) }
                // keep the kitchen clear so a long test does not run out of counters or hands
                if a.iter().any(|x| x == "--tidy") {
                    let bin = nearest(&g, |e| e.name.to_lowercase().contains("bin")).ok_or("no reachable bin")?;
                    if let Ok((id, _)) = r { if let Err(e) = interact(&mut g, id, Act::Pick) { println!("   tidy-up missed: {e}"); } } if g.chef()?.carrying.is_some() { if let Err(e) = interact(&mut g, bin, Act::Place) { println!("   tidy-up missed: {e}"); wait_on_floor(&mut g)?; } } settle(&mut g)?; } }
            println!("{ok}/{n} fetches ok"); }
        Some("play") => play::play(&mut g, &a[1..].iter().filter(|x| x.ends_with(".wav")).cloned().collect::<Vec<_>>(), !a.iter().any(|x| x == "--no-voice"))?,
        _ => return Err("usage: chef-agent play | remote | map | probe | fetch Cucumber,Rice [count] [--tidy]".into()),
    } Ok(())
}
fn main() { if let Err(e) = run() { eprintln!("error: {e}"); std::process::exit(1); } }
