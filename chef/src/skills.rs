//! Closed-loop skills: every feed message re-checks the chef's real position.
use crate::{game::*, nav::Cell};
use std::time::{Duration, Instant};

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Act { Pick, Place, Use, Spray, /// Throw what is in hand to this place.
    Throw }
const SKILL_TIMEOUT: Duration = Duration::from_secs(8);

/// Will a car be here within the next moments? It is given a chef's width of extra room.
pub fn dangerous(cars: &[Car], x: f32, z: f32) -> bool {
    cars.iter().filter(|c| c.vel[0].hypot(c.vel[2]) > 0.5).any(|c| (0..=8).any(|i| { let t = i as f32 * 0.2; (c.pos[0] + c.vel[0] * t - x).abs() < c.half[0] + 0.7 && (c.pos[2] + c.vel[2] * t - z).abs() < c.half[2] + 0.7 }))
}
/// Floor cells next to a station, in line with it so the chef can face it, that the partner is not standing in.
pub fn stand_cells(g: &Game, id: u32) -> Vec<Cell> {
    let (Some(n), Some(e)) = (&g.nav, g.entities.get(&id)) else { return vec![] };
    let partner = g.partner().map(|p| p.pos);
    n.fronts(e.pos[0], e.pos[2]).into_iter().filter(|c| { let p = n.point(*c); !partner.map_or(false, |q| (q[0] - p.0).hypot(q[2] - p.1) < 0.95) }).collect()
}
pub fn cost(g: &Game, id: u32) -> Option<u32> {
    let (n, me) = (g.nav.as_ref()?, g.chef().ok()?);
    n.path(n.cell(me.pos[0], me.pos[2]), &stand_cells(g, id), None).map(|p| p.1)
}

/// Walk to a station, face it, wait until the game itself highlights it, then press.
pub fn interact(g: &mut Game, id: u32, act: Act) -> Res<()> {
    if act == Act::Throw { let p = g.entities.get(&id).map(|e| (e.pos[0], e.pos[2])).or_else(|| g.partner().map(|p| (p.pos[0], p.pos[2]))).ok_or("the target is gone")?; return throw(g, p); }
    let mut id = id;
    let t0 = Instant::now(); let mut facing_since: Option<Instant> = None; let mut skip: Vec<Cell> = vec![]; let mut press_until: Option<Instant> = None;
    let mut work: Option<((Option<i32>, Option<i32>), Instant)> = None; let mut tapped = false; let mut out = 0; let mut drift = 0; let mut stood = (f32::NAN, f32::NAN); let limit = if act == Act::Spray { Duration::from_secs(7) } else if act == Act::Use { Duration::from_secs(20) } else { SKILL_TIMEOUT };
    let had = g.chef()?.carrying.clone(); let had_food = g.chef()?.carry_food.clone(); let start = g.entities.get(&id).cloned().unwrap_or_default(); let mut misses = 0;
    let mut queueing: Option<Instant> = None; let mut heading: Option<Cell> = None; let mut moved = ((f32::NAN, f32::NAN), Instant::now()); // where we are walking to, and when we last got anywhere
    let start_item = start.holds_id.flatten().and_then(|i| g.entities.get(&i).cloned());
    let name = g.entities.get(&id).map(|e| e.name.clone()).unwrap_or_default();
    loop {
        g.next()?;
        if g.stopped() { g.send(Pad::default())?; return Err("stopped".into()); }
        let me = g.chef()?.clone();
        if me.respawning { return Err(format!("chef was knocked out on the way to {name}")); }
        if (act == Act::Pick && me.carrying.is_some()) || (act == Act::Place && (me.carrying.is_none() || me.carry_food != had_food)) { g.send(Pad::default())?; return Ok(()); }
        if t0.elapsed() > limit { g.send(Pad::default())?; return Err(format!("{act:?} at {name} timed out at {:?}, carrying {had:?}", me.pos)); }
        if g.paused { g.send(Pad::default())?; continue; }
        if let (Act::Pick, Some(item), true) = (act, &start_item, start.name.contains("Conveyor")) { // it rides on: go after the item, not the spot
            if let Some(s) = g.entities.values().find(|s| s.holds_id == Some(Some(item.id))) { if s.id != id { id = s.id; facing_since = None; skip.clear(); } } else if g.entities.get(&item.id).is_none() { g.send(Pad::default())?; return Err(format!("{} is gone", item.name)); }
        }
        let Some(e) = g.entities.get(&id).cloned() else { return Err(format!("{name} is gone")) };
        if act == Act::Spray { // hold the extinguisher on it until the fire is out
            if me.carrying.is_none() { return Err("lost the extinguisher".into()); }
            if !e.fire && !e.holds_id.flatten().and_then(|i| g.entities.get(&i)).map_or(false, |i| i.fire) { out += 1; if out > 12 { g.send(Pad::default())?; return Ok(()); } } else { out = 0; }
            let d = (e.pos[0] - me.pos[0], e.pos[2] - me.pos[2]); let l = d.0.hypot(d.1).max(1e-3);
            if l < 1.75 { g.send(Pad { x: d.0 / l * 0.6, z: d.1 / l * 0.6, act: t0.elapsed().as_millis() % 1800 > 120, ..Default::default() })?; continue; } // press afresh now and then, in case the first press was lost
        }
        if act == Act::Use { // chopping: until the item has changed. Washing: until the sink is empty
            let item = e.holds_id.flatten().and_then(|i| g.entities.get(&i));
            let done = if start.name.contains("Terminal") || is_button(&start) || sauce_button(&start) { false } else if start.sink.is_some() { e.sink == Some(0) } else { item.map_or(true, |i| i.becomes.is_none() || Some(i.id) != start_item.as_ref().map(|s| s.id)) };
            if done { g.send(Pad::default())?; return Ok(()); }
        }
        if g.afloat() && !tapped { g.send(Pad::default())?; facing_since = None; if t0.elapsed() > Duration::from_secs(15) { return Err("the raft keeps moving".into()); } continue; } // nobody walks while the raft moves
        let on_it = e.holds_id.flatten(); // the game may highlight the station or the thing on it
        let lit = match act { Act::Pick => me.pickup_id, Act::Place => me.place_id, Act::Use => me.use_id, Act::Spray | Act::Throw => None }.map_or(false, |l| l == id || Some(l) == on_it);
        if act == Act::Use && std::env::var_os("CHEF_DEBUG").is_some() && t0.elapsed() > Duration::from_secs(3) { eprintln!("        use {id}: seen {:?}/{:?}/{:?} on it {on_it:?} lit {lit} work {:?} pos {:?} cells {:?}", me.use_id, me.pickup_id, me.place_id, work.map(|w| w.0), me.pos, stand_cells(g, id)); }
        if act == Act::Use && lit && (e.name.contains("Terminal") || is_button(&e) || sauce_button(&e)) { for on in [true, true, false, false] { g.send(Pad { act: on, ..Default::default() })?; g.next()?; } return Ok(()); }
        let on_belt = !g.belts.is_empty() && { let all = stand_cells(g, id); let n = g.nav.as_ref(); let d = |c: &Cell| n.map_or(0., |n| { let p = n.point(*c); (p.0 - me.pos[0]).hypot(p.1 - me.pos[2]) });
            all.iter().min_by(|a, b| d(a).total_cmp(&d(b))).map_or(false, |c| g.belts.contains(c)) && all.iter().any(|c| !g.belts.contains(c)) };
        if act == Act::Use && lit && !on_belt { // one press starts the work; press again if it is not moving
            let now = (e.sink, on_it.and_then(|i| g.entities.get(&i)).and_then(|i| i.chop).map(|c| (c * 1000.) as i32));
            if work.map_or(true, |(w, _)| w != now) { work = Some((now, Instant::now())); if tapped { g.send(Pad::default())?; continue; } }
            let stale = work.map_or(true, |(_, t)| t.elapsed() > Duration::from_millis(if start.sink.is_some() { 4500 } else { 900 }));
            if !tapped || stale { tapped = true; work = Some((now, Instant::now())); for _ in 0..2 { g.send(Pad { act: true, ..Default::default() })?; g.next()?; } }
            let d = (me.pos[0] - stood.0).hypot(me.pos[2] - stood.1); drift = if d > 0.03 && d < 0.5 { drift + 1 } else { 0 }; stood = (me.pos[0], me.pos[2]);
            if drift >= 3 { // we are standing still and yet moving
                if let Some(n) = &g.nav { let c = stand_cells(g, id).into_iter().min_by(|a, b| { let d = |c: &Cell| { let p = n.point(*c); (p.0 - me.pos[0]).hypot(p.1 - me.pos[2]) }; d(a).total_cmp(&d(b)) }); if let Some(c) = c { if g.belts.insert(c) { eprintln!("        the floor moves here, using another side"); } } }
                drift = 0; tapped = false; g.send(Pad::default())?;
                if stand_cells(g, id).iter().all(|c| g.belts.contains(c)) { return Err(format!("no steady place to stand at {name}")); }
            } else { g.send(Pad::default())?; continue; }
        }
        if let Some(until) = press_until { // hold briefly, then release so the next press is a new one
            let now = Instant::now(); g.send(Pad { pickup: now < until, ..Default::default() })?;
            if now > until + Duration::from_millis(120) { press_until = None; } continue;
        }
        if lit { press_until = Some(Instant::now() + Duration::from_millis(60)); g.send(Pad { pickup: true, ..Default::default() })?; continue; }
        if !((me.pos[0] - moved.0.0).hypot(me.pos[2] - moved.0.1) < 0.12) { moved = ((me.pos[0], me.pos[2]), Instant::now()); }
        if let (Some(c), true) = (heading.take(), moved.1.elapsed() > Duration::from_millis(500)) { // walking on the spot: the map is wrong here, unless the partner is in the way
            // nose to nose with the partner in a narrow place: chef 2 gives way, always, so that it never takes two to decide
            if g.me == "Two" && g.partner().map_or(false, |p| (p.pos[0] - me.pos[0]).hypot(p.pos[2] - me.pos[2]) < 1.6) { give_way(g)?; moved = ((f32::NAN, f32::NAN), Instant::now()); continue; }
            if g.aboard.is_empty() && g.partner().map_or(true, |p| (p.pos[0] - me.pos[0]).hypot(p.pos[2] - me.pos[2]) > 1.6) { g.wall(c); if g.walls.len() < 12 { eprintln!("        cannot get through here, trying another way"); } moved.1 = Instant::now(); }
        }
        let n = g.nav.as_ref().ok_or("no floor map yet")?;
        let mut goals: Vec<Cell> = stand_cells(g, id).into_iter().filter(|c| !skip.contains(c)).collect();
        // long work needs a spot that stays put
        if act == Act::Use && goals.iter().any(|c| !g.belts.contains(c)) { goals.retain(|c| !g.belts.contains(c)); }
        let here = n.cell(me.pos[0], me.pos[2]);
        let near = goals.iter().copied().min_by(|a, b| { let d = |c: &Cell| { let p = n.point(*c); (p.0 - me.pos[0]).hypot(p.1 - me.pos[2]) }; d(a).total_cmp(&d(b)) });
        let Some(near) = near else {
            if !skip.is_empty() { g.send(Pad::default())?; skip.clear(); continue; }
            // the partner stands there: come close and wait a moment, instead of putting everything down and starting over
            let spots = n.fronts(e.pos[0], e.pos[2]); if spots.is_empty() || queueing.get_or_insert_with(Instant::now).elapsed() > patience(act, me.carrying.is_some(), &e) { g.send(Pad::default())?; return Err(format!("{name} is blocked")); }
            let far = g.partner().map_or(0., |p| (p.pos[0] - me.pos[0]).hypot(p.pos[2] - me.pos[2])); let avoid = g.partner().map(|p| n.cell(p.pos[0], p.pos[2]));
            let to = if far > 1.9 && g.cars.is_empty() { n.path(here, &spots, avoid).and_then(|p| p.0.iter().map(|c| n.point(*c)).find(|p| (p.0 - me.pos[0]).hypot(p.1 - me.pos[2]) > 0.4)) } else { None };
            let pad = to.map_or(Pad::default(), |t| { let (x, z) = (t.0 - me.pos[0], t.1 - me.pos[2]); let l = x.hypot(z).max(1e-3); Pad { x: x / l, z: z / l, ..Default::default() } }); g.send(pad)?; continue
        };
        queueing = None;
        let np = n.point(near); let gap = (np.0 - me.pos[0]).hypot(np.1 - me.pos[2]);
        let aim = if gap < if facing_since.is_some() { 0.45 } else { 0.28 } {
            let since = *facing_since.get_or_insert_with(Instant::now);
            if since.elapsed() > Duration::from_millis(700) { skip.push(near); facing_since = None; misses += 1; if misses > 3 { g.send(Pad::default())?; return Err(format!("{name} does not accept {act:?} with {had:?}")); } } // cannot reach from here
            (e.pos[0], e.pos[2])
        } else {
            facing_since = None;
            let avoid = g.partner().map(|p| n.cell(p.pos[0], p.pos[2]));
            let danger = |c: Cell| { let p = n.point(c); dangerous(&g.cars, p.0, p.1) };
            if !g.cars.is_empty() && dangerous(&g.cars, me.pos[0], me.pos[2]) { // get out of the way first
                let safe = (-8..=8).flat_map(|a| (-8..=8).map(move |b| (here.0 + a, here.1 + b))).filter(|c| n.free(*c) && !danger(*c)).min_by_key(|c| (c.0 - here.0).pow(2) + (c.1 - here.1).pow(2));
                if let Some(c) = safe { let p = n.point(c); let (dx, dz) = (p.0 - me.pos[0], p.1 - me.pos[2]); let l = dx.hypot(dz).max(1e-3); g.send(Pad { x: dx / l, z: dz / l, ..Default::default() })?; continue; }
            }
            let route = n.path_safe(here, &goals, avoid, &danger);
            if route.is_none() && n.path(here, &goals, avoid).is_some() { g.send(Pad::default())?; continue; } // only the traffic is in the way: wait
            let (path, _) = route.ok_or_else(|| format!("no path to {name}"))?;
            // aim at the first path cell that is a little ahead
            let ahead = path.iter().map(|c| n.point(*c)).find(|p| (p.0 - me.pos[0]).hypot(p.1 - me.pos[2]) > 0.4).unwrap_or(n.point(*path.last().unwrap()));
            let to = if path.len() <= 2 { n.point(*path.last().unwrap()) } else { ahead }; let c = n.cell(to.0, to.1); if c != here { heading = Some(c); } to
        };
        let (dx, dz) = (aim.0 - me.pos[0], aim.1 - me.pos[2]); let l = dx.hypot(dz).max(1e-3);
        let speed = if facing_since.is_some() { 1.0 } else { (l / 0.5).clamp(0.45, 1.0) };
        // on a belt, steer against its pull
        let v = n.belt(here); let (x, z) = (dx / l * speed - v.0 / crate::nav::RUN, dz / l * speed - v.1 / crate::nav::RUN); let m = x.hypot(z).max(1.);
        g.send(Pad { x: x / m, z: z / m, ..Default::default() })?;
    }
}
/// How long to wait for the partner to leave a station.
pub fn patience(act: Act, hands_full: bool, at: &Entity) -> Duration {
    Duration::from_millis(match act { Act::Place if hands_full && at.chop_board => 700, Act::Place if hands_full => 2000, _ => 500 })
}
/// Wait until the station list has refreshed, so results are read from the game, not assumed.
pub fn settle(g: &mut Game) -> Res<()> { let n = g.entity_updates + 2; while g.entity_updates < n { g.next()?; g.send(Pad::default())?; } Ok(()) }

pub fn nearest<F: Fn(&Entity) -> bool>(g: &Game, f: F) -> Option<u32> {
    g.entities.values().filter(|e| f(e)).filter_map(|e| cost(g, e.id).map(|c| (c, e.id))).min().map(|x| x.1)
}
/// Something to press that changes the kitchen: slides stoves into reach, opens a way.
/// The button that switches the sauce machine to the next sauce.
pub fn sauce_button(e: &Entity) -> bool { e.name.to_lowercase().contains("button_condiment") }
pub fn is_button(e: &Entity) -> bool { let n = e.name.to_lowercase(); if n.contains("pressure") || n.contains("condiment") { return false; } n.contains("button") || n.contains("switch") || n.contains("lever") }
pub fn is_counter(e: &Entity) -> bool {
    let n = e.name.to_lowercase();
    e.holds_id.is_some() && !e.chop_board && !e.serve && !e.bin && e.gives.is_none() && e.sink.is_none() && e.heat.is_none() && !["button", "switch", "lever", "conveyor", "return", "drying", "spawn", "cannon", "portal", "mixer", "washing"].iter().any(|w| n.contains(w))
}

/// After a fall or a car, the chef is gone for a few seconds. Wait until he stands on the floor again.
pub fn wait_on_floor(g: &mut Game) -> Res<()> {
    let t = Instant::now(); let mut steady = 0; let mut last = [f32::NAN; 3];
    while steady < 2 {
        g.next()?; g.send(Pad::default())?;
        let c = g.chef()?.clone(); let ok = c.active && !c.respawning && g.nav.as_ref().map_or(false, |n| { let k = n.cell(c.pos[0], c.pos[2]); n.nearest_free(k).map_or(false, |f| (f.0 - k.0).abs().max((f.1 - k.1).abs()) <= 1) });
        steady = if ok && (c.pos[1] - last[1]).abs() < 0.02 && (c.pos[1]).abs() < 0.3 { steady + 1 } else { 0 }; last = c.pos;
        if t.elapsed() > Duration::from_secs(10) { return Err(format!("chef not back on the floor, at {:?}", c.pos)); }
    }
    if t.elapsed() > Duration::from_secs(1) { eprintln!("   waited {:.1}s for respawn", t.elapsed().as_secs_f32()); }
    Ok(())
}
/// Free our hands: leave whatever we carry on the nearest free counter.
pub fn put_down(g: &mut Game) -> Res<()> {
    wait_on_floor(g)?;
    if g.chef()?.carrying.is_none() { return Ok(()); }
    let dst = nearest(g, |e| is_counter(e) && e.holds.is_none()).ok_or("no free counter")?; interact(g, dst, Act::Place)
}
/// Bring an ingredient to the free counter that is easiest for the partner (or for us, if alone).
pub fn fetch(g: &mut Game, item: &str) -> Res<(u32, String)> {
    wait_on_floor(g)?;
    if g.chef()?.carrying.is_some() { return Err(format!("hands full: {:?}", g.chef()?.carrying)); }
    let want = item.to_lowercase(); let is = |s: &Option<String>| s.as_deref().map_or(false, |s| s.to_lowercase().contains(&want));
    // across the water: he cannot chop there, so it has to arrive chopped, and on the raft
    let across = !g.aboard.is_empty() && !mate_gets(g, |e| is_counter(e) && !g.aboard.contains(&e.id) && cost(g, e.id).is_some());
    if across {
        let chopped = |g: &Game| nearest(g, |e| e.holds_id.flatten().and_then(|i| g.entities.get(&i)).map_or(false, |i| is(&Some(i.name.clone())) && i.becomes.is_none() && i.plate.is_none() && i.cook_step.is_none()));
        if chopped(g).is_none() && !mate_gets(g, |e| e.chop_board) && nearest(g, |e| is(&e.gives_chopped) && e.gives_raw.is_none()).is_some() { chop(g, item)?; }
        if nearest(g, |e| g.aboard.contains(&e.id)).is_some() {
            if let Some(src) = chopped(g).or_else(|| nearest(g, |e| is(&e.gives))) {
                if g.aboard.contains(&src) { let t = nearest(g, |e| e.name.contains("ControlTerminal")).ok_or("I cannot reach the controls of the raft")?; let got = g.entities.get(&src).and_then(|e| e.holds.clone()).unwrap_or_default(); sail(g, t)?; settle(g)?; return Ok((src, got)); }
                let room = |g: &Game| nearest(g, |e| g.aboard.contains(&e.id) && is_counter(e) && e.holds_id == Some(None));
                if room(g).is_none() { // take something loose off first
                    let loose = nearest(g, |e| g.aboard.contains(&e.id) && is_counter(e) && e.holds_id.flatten().and_then(|i| g.entities.get(&i)).map_or(false, |i| i.plate.is_none() && i.cook_step.is_none() && i.dirty.is_none())).ok_or("the raft is full")?;
                    interact(g, loose, Act::Pick)?; let land = nearest(g, |e| is_counter(e) && !g.aboard.contains(&e.id) && e.holds_id == Some(None)).ok_or("no free counter")?; interact(g, land, Act::Place)?; settle(g)?;
                }
                interact(g, src, Act::Pick)?; let got = g.chef()?.carrying.clone().unwrap_or_default(); let dst = room(g).ok_or("the raft is full")?; interact(g, dst, Act::Place)?; settle(g)?;
                let t = nearest(g, |e| e.name.contains("ControlTerminal")).ok_or("I cannot reach the controls of the raft")?; sail(g, t)?; settle(g)?; return Ok((dst, got));
            }
        }
    }
    let mate = g.partner().map(|p| p.pos); // what already lies next to the partner does not need fetching
    let src = nearest(g, |e| is(&e.gives)).or_else(|| nearest(g, |e| is(&e.holds) && mate.map_or(true, |p| (e.pos[0] - p[0]).hypot(e.pos[2] - p[2]) > 1.8)))
        .ok_or(format!("no {item} within reach"))?;
    interact(g, src, Act::Pick)?;
    let got = g.chef()?.carrying.clone().unwrap_or_default();
    let to = g.partner().map(|p| p.pos).unwrap_or(g.chef()?.pos);
    let mut tried = vec![];
    let dst = loop { // the partner may step in front of a counter while we walk, so be ready to pick another
        let dst = g.entities.values().filter(|e| is_counter(e) && e.holds.is_none() && !tried.contains(&e.id) && cost(g, e.id).is_some())
            .min_by(|a, b| { let d = |e: &Entity| (e.pos[0] - to[0]).hypot(e.pos[2] - to[2]); d(a).total_cmp(&d(b)) }).map(|e| e.id).ok_or("no free counter")?;
        match interact(g, dst, Act::Place) { Ok(()) => break dst, Err(e) if tried.len() < 2 && !g.stopped() => { eprintln!("   trying another counter: {e}"); tried.push(dst) } Err(e) => return Err(e) }
    };
    settle(g)?;
    match g.entities.get(&dst).and_then(|e| e.holds.clone()) { Some(h) if h.contains(&got) || got.contains(&h) => Ok((dst, got)), h => Err(format!("counter {dst} holds {h:?}, expected {got}")) }
}

/// Can the player walk to such a station from where he stands?
pub fn mate_gets(g: &Game, f: impl Fn(&Entity) -> bool) -> bool {
    let (Some(n), Some(p)) = (g.nav.as_ref(), g.partner()) else { return true }; let Some(c) = n.nearest_free(n.cell(p.pos[0], p.pos[2])) else { return true }; let field = n.field(c);
    g.entities.values().any(|e| f(e) && n.fronts(e.pos[0], e.pos[2]).into_iter().any(|c| n.at(&field, c).is_some()))
}
/// Chop an ingredient for the player and leave it on the board, ready to take.
pub fn chop(g: &mut Game, item: &str) -> Res<String> {
    wait_on_floor(g)?; let want = item.to_lowercase(); let is = |s: &Option<String>| s.as_deref().map_or(false, |s| s.to_lowercase().contains(&want)); // "ChoppedCucumber" too
    let raw = |g: &Game, s: &Entity| s.holds_id.flatten().and_then(|i| g.entities.get(&i)).map_or(false, |i| is(&i.becomes));
    let mut board = nearest(g, |e| e.chop_board && raw(g, e));
    if board.is_none() {
        put_down(g)?;
        let src = nearest(g, |e| !e.chop_board && raw(g, e)).or_else(|| nearest(g, |e| is(&e.gives_chopped) && e.gives_raw.is_none())).ok_or(format!("no {item} here that can be chopped"))?;
        if nearest(g, |e| e.chop_board && e.holds_id == Some(None)).is_none() { // both boards full: clear one
            let full = nearest(g, |e| e.chop_board && e.holds.is_some()).ok_or("no chopping board within reach")?; interact(g, full, Act::Pick)?; put_down(g)?; settle(g)?; }
        interact(g, src, Act::Pick)?;
        let b = nearest(g, |e| e.chop_board && e.holds_id == Some(None)).ok_or("no free chopping board")?; interact(g, b, Act::Place)?; settle(g)?; board = Some(b);
    }
    interact(g, board.unwrap(), Act::Use)?; settle(g)?; Ok(format!("{item} is chopped and on the board"))
}
/// Where to step aside: the nearest roomy spot that can be reached without going through the partner.
pub fn aside(n: &Nav, me: (f32, f32), mate: (f32, f32)) -> Option<Vec<Cell>> {
    let near = |c: Cell, d: f32| { let p = n.point(c); (p.0 - mate.0).hypot(p.1 - mate.1) < d }; let roomy = |c: Cell| (-2..=2).flat_map(|a| (-2..=2).map(move |b| (a, b))).filter(|(a, b)| n.free((c.0 + a, c.1 + b))).count() >= 15;
    let all: Vec<Cell> = (0..n.rows.len() as i32).flat_map(|r| (0..n.rows[0].len() as i32).map(move |c| (c, r))).filter(|c| n.free(*c) && !near(*c, 2.6) && roomy(*c)).collect();
    n.path_safe(n.cell(me.0, me.1), &all, None, &|c| near(c, 0.9)).map(|x| x.0)
}
/// Go there and let him pass. Gives up after a few seconds, or when he has gone another way.
fn give_way(g: &mut Game) -> Res<()> {
    let t = Instant::now(); let Some(q) = g.partner().map(|p| (p.pos[0], p.pos[2])) else { return Ok(()) }; let me = g.chef()?.clone(); let Some(path) = g.nav.as_ref().and_then(|n| aside(n, (me.pos[0], me.pos[2]), q)) else { return Ok(()) };
    println!("        making room"); let to = g.nav.as_ref().map(|n| n.point(*path.last().unwrap())).unwrap_or(q); let mut i = 0;
    while t.elapsed() < Duration::from_millis(3500) {
        g.next()?; if g.stopped() { g.send(Pad::default())?; return Err("stopped".into()); } let me = g.chef()?.clone(); if me.respawning { return Err("chef was knocked out".into()); }
        let at = (me.pos[0], me.pos[2]); if (at.0 - to.0).hypot(at.1 - to.1) < 0.4 { break; } let Some(n) = &g.nav else { break };
        while i + 1 < path.len() && { let p = n.point(path[i]); (p.0 - at.0).hypot(p.1 - at.1) < 0.45 } { i += 1; } let p = n.point(path[i]); let (dx, dz) = (p.0 - at.0, p.1 - at.1); let l = dx.hypot(dz).max(1e-3); g.send(Pad { x: dx / l, z: dz / l, ..Default::default() })?;
    }
    let w = Instant::now(); while w.elapsed() < Duration::from_millis(1200) { g.next()?; g.send(Pad::default())?; if g.stopped() { return Err("stopped".into()); } let (Some(p), me) = (g.partner(), g.chef()?) else { break }; if (p.pos[0] - me.pos[0]).hypot(p.pos[2] - me.pos[2]) > 3.5 && w.elapsed() > Duration::from_millis(500) { break; } }
    Ok(())
}
/// How far a throw carries, in floor units.
pub const THROW: f32 = 7.4;
/// Walk to the nearest spot within range, turn towards the target while holding the button, and let go.
pub fn throw(g: &mut Game, to: (f32, f32)) -> Res<()> {
    let t0 = Instant::now(); let had = g.chef()?.carrying.clone().ok_or("nothing to throw")?;
    loop { // get within range
        g.next()?; if g.stopped() { g.send(Pad::default())?; return Err("stopped".into()); } if t0.elapsed() > Duration::from_secs(7) { g.send(Pad::default())?; return Err("could not get close enough to throw".into()); }
        let me = g.chef()?.clone(); if me.carrying.is_none() { return Ok(()); } if me.respawning { return Err("chef was knocked out".into()); }
        let d = |p: (f32, f32)| (p.0 - to.0).hypot(p.1 - to.1); if d((me.pos[0], me.pos[2])) < THROW * 0.9 { break; }
        let n = g.nav.as_ref().ok_or("no floor map yet")?; let here = n.cell(me.pos[0], me.pos[2]); let f = n.field(here);
        let cells: Vec<Cell> = (0..n.rows.len() as i32).flat_map(|r| (0..n.rows[0].len() as i32).map(move |c| (c, r))).filter(|c| n.at(&f, *c).is_some() && d(n.point(*c)) < THROW * 0.85).collect();
        let (path, _) = n.path(here, &cells, None).ok_or("nowhere to throw from")?; let p = path.iter().map(|c| n.point(*c)).find(|p| (p.0 - me.pos[0]).hypot(p.1 - me.pos[2]) > 0.4).unwrap_or(n.point(*path.last().unwrap()));
        let (dx, dz) = (p.0 - me.pos[0], p.1 - me.pos[2]); let l = dx.hypot(dz).max(1e-3); g.send(Pad { x: dx / l, z: dz / l, ..Default::default() })?;
    }
    let me = g.chef()?.clone(); let (dx, dz) = (to.0 - me.pos[0], to.1 - me.pos[2]); let l = dx.hypot(dz).max(1e-3); let (x, z) = (dx / l, dz / l);
    let t = Instant::now(); while t.elapsed() < Duration::from_millis(550) { g.next()?; g.send(Pad { x, z, act: true, ..Default::default() })?; }
    for _ in 0..12 { g.next()?; g.send(Pad { x: x * 0.05, z: z * 0.05, ..Default::default() })?; if g.chef()?.carrying.is_none() { g.send(Pad::default())?; return Ok(()); } }
    Err(format!("{had} cannot be thrown"))
}
/// Steer a moving floor (a raft) to its other side: take the controls, hold the stick until it stops, let go.
pub fn sail(g: &mut Game, id: u32) -> Res<()> {
    let at = |g: &Game| g.entities.get(&id).map(|e| (e.pos[0], e.pos[2])).ok_or("the controls are gone");
    let mid = { let v: Vec<f32> = g.entities.values().filter(|e| e.holds_id.is_some()).map(|e| e.pos[0]).collect(); (v.iter().cloned().fold(f32::MAX, f32::min) + v.iter().cloned().fold(f32::MIN, f32::max)) / 2. };
    let away = if at(g)?.0 > mid { -1. } else { 1. };
    interact(g, id, Act::Use)?; // for controls this returns as soon as they are in hand
    let from = at(g)?; let mut moved = false;
    for (x, z) in [(away, 0.), (-away, 0.), (0., 1.), (0., -1.)] {
        let mut last = at(g)?; let mut still = Instant::now(); let t = Instant::now();
        while still.elapsed() < Duration::from_millis(if moved { 700 } else { 1200 }) && t.elapsed() < Duration::from_secs(12) {
            g.next()?; if g.stopped() { break; }
            g.send(Pad { x, z, ..Default::default() })?;
            let p = at(g)?; if (p.0 - last.0).hypot(p.1 - last.1) > 0.05 { last = p; still = Instant::now(); if (p.0 - from.0).hypot(p.1 - from.1) > 0.6 { moved = true; } }
        }
        if moved || g.stopped() { break; }
    }
    for on in [true, true, false, false] { g.next()?; g.send(Pad { dash: on, ..Default::default() })?; } // let go
    let n = g.nav_updates + 1; while g.nav_updates < n { g.next()?; g.send(Pad::default())?; } // the floor map must show the new shore
    if moved { Ok(()) } else { Err("the controls did nothing".into()) }
}

#[cfg(test)]
mod tests {
    use super::*;
    // a corridor one cell high between two rooms; we are in the middle, the partner comes from the right
    fn nav() -> Nav { Nav { x0: 0., z0: 0., step: 0.6, rows: ["......########......", "......########......", "....................", "......########......", "......########......"].iter().map(|s| s.to_string()).collect(), belts: vec![], moving: false } }
    #[test] fn steps_back_out_of_the_corridor() { let n = nav(); let p = aside(&n, (5.4, 1.2), (6.3, 1.2)).unwrap(); let end = n.point(*p.last().unwrap()); assert!(end.0 < 3.1, "{end:?}"); let p = aside(&n, (6.3, 1.2), (5.4, 1.2)).unwrap(); assert!(n.point(*p.last().unwrap()).0 > 8.3); }
    #[test] fn waits_longer_with_full_hands() { let board: Entity = serde_json::from_value(serde_json::json!({"id": 1, "name": "b", "pos": [0,0,0], "chop_board": true})).unwrap(); let sink: Entity = serde_json::from_value(serde_json::json!({"id": 2, "name": "s", "pos": [0,0,0], "sink": 0})).unwrap();
        assert!(patience(Act::Place, true, &sink) > patience(Act::Place, true, &board)); assert!(patience(Act::Pick, false, &sink) < patience(Act::Place, true, &board)); }
}
