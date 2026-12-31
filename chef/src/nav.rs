//! Shortest walkable path on the mod's floor map.
use crate::game::Nav;
use std::{cmp::Reverse, collections::BinaryHeap};
pub const RUN: f32 = 6.0; // rough chef speed, floor units per second

pub type Cell = (i32, i32);
impl Nav {
    /// Floor next to a station at (x, z), straight in front of it. If there is none, a little to the side also works.
    pub fn fronts(&self, x: f32, z: f32) -> Vec<Cell> {
        let c = self.cell(x, z); let mut near: Vec<(f32, Cell)> = vec![];
        for a in -3..=3i32 { for b in -3..=3i32 {
            let cell = (c.0 + a, c.1 + b); if !self.free(cell) { continue; } let p = self.point(cell); let (dx, dz) = ((p.0 - x).abs(), (p.1 - z).abs());
            if dx.min(dz) < 0.68 && (0.8..1.45).contains(&dx.max(dz)) { near.push((dx.min(dz), cell)); }
        } }
        let straight: Vec<Cell> = near.iter().filter(|n| n.0 < 0.35).map(|n| n.1).collect();
        if straight.is_empty() { near.into_iter().map(|n| n.1).collect() } else { straight }
    }
    /// Where to stand for a station. One that slides past may stop a step beyond the last sure floor: he walks up to it from there.
    /// The same for one that sticks out of its row, so that no floor lies right next to it.
    pub fn reach(&self, e: &crate::game::Entity) -> Vec<Cell> {
        let mut v = self.fronts(e.pos[0], e.pos[2]); if !e.slides && !(v.is_empty() && crate::skills::new("back")) { return v; } let c = self.cell(e.pos[0], e.pos[2]); // the floor next to it may be the other side's: ours counts too
        let far: Vec<Cell> = (-3..=3i32).flat_map(|a| (-3..=3i32).map(move |b| (c.0 + a, c.1 + b))).filter(|k| { let p = self.point(*k); let (dx, dz) = ((p.0 - e.pos[0]).abs(), (p.1 - e.pos[2]).abs()); self.free(*k) && dx.min(dz) < 0.35 && (1.45..if e.slides { 1.95 } else { 1.65 }).contains(&dx.max(dz)) }).collect(); v.extend(far); v
    }
    pub fn belt(&self, c: Cell) -> (f32, f32) { self.belts.iter().find(|b| (b.0, b.1) == c).map_or((0., 0.), |b| (b.2, b.3)) }
    /// Cost of one step: walking with a belt is cheap, against it expensive.
    fn step_cost(&self, belts: &std::collections::HashMap<Cell, (f32, f32)>, from: Cell, a: i32, b: i32) -> u32 {
        let base = if a != 0 && b != 0 { 14. } else { 10. }; let Some(v) = belts.get(&from) else { return base as u32 };
        let l = ((a * a + b * b) as f32).sqrt(); let help = (v.0 * a as f32 + v.1 * b as f32) / l / RUN; (base / (1. + help).clamp(0.35, 1.8)) as u32
    }
    fn belt_map(&self) -> std::collections::HashMap<Cell, (f32, f32)> { self.belts.iter().map(|b| ((b.0, b.1), (b.2, b.3))).collect() }
    pub fn block(&mut self, (c, r): Cell) { if self.free((c, r)) { self.rows[r as usize].replace_range(c as usize..c as usize + 1, "#"); } }
    pub fn free(&self, (c, r): Cell) -> bool {
        r >= 0 && c >= 0 && self.rows.get(r as usize).and_then(|s| s.as_bytes().get(c as usize)) == Some(&b'.')
    }
    pub fn cell(&self, x: f32, z: f32) -> Cell { (((x - self.x0) / self.step).round() as i32, ((z - self.z0) / self.step).round() as i32) }
    pub fn point(&self, (c, r): Cell) -> (f32, f32) { (self.x0 + c as f32 * self.step, self.z0 + r as f32 * self.step) }
    pub fn nearest_free(&self, from: Cell) -> Option<Cell> {
        (-3..=3).flat_map(|a| (-3..=3).map(move |b| (a, b))).filter(|&(a, b)| self.free((from.0 + a, from.1 + b)))
            .min_by_key(|&(a, b)| a * a + b * b).map(|(a, b)| (from.0 + a, from.1 + b))
    }
    /// Path to the cheapest goal. `avoid` (the partner) costs extra but does not block.
    pub fn path(&self, from: Cell, goals: &[Cell], avoid: Option<Cell>) -> Option<(Vec<Cell>, u32)> { self.path_safe(from, goals, avoid, &|_| false) }
    /// The same, never entering a dangerous cell.
    pub fn path_safe(&self, from: Cell, goals: &[Cell], avoid: Option<Cell>, danger: &dyn Fn(Cell) -> bool) -> Option<(Vec<Cell>, u32)> {
        let start = self.nearest_free(from)?; let belts = self.belt_map();
        let (h, w) = (self.rows.len() as i32, self.rows.first()?.len() as i32);
        let ix = |(c, r): Cell| (r * w + c) as usize;
        let (mut dist, mut prev) = (vec![u32::MAX; (w * h) as usize], vec![None; (w * h) as usize]);
        let mut q = BinaryHeap::from([Reverse((0u32, start))]); dist[ix(start)] = 0;
        while let Some(Reverse((d, u))) = q.pop() {
            if goals.contains(&u) {
                let mut p = vec![u]; while let Some(v) = prev[ix(*p.last().unwrap())] { p.push(v); } p.reverse(); return Some((p, d));
            }
            if d > dist[ix(u)] { continue; }
            for (a, b) in [(1, 0), (-1, 0), (0, 1), (0, -1), (1, 1), (1, -1), (-1, 1), (-1, -1)] {
                let v = (u.0 + a, u.1 + b);
                if !self.free(v) || (a != 0 && b != 0 && !(self.free((u.0 + a, u.1)) && self.free((u.0, u.1 + b)))) { continue; }
                if danger(v) { continue; }
                let near = avoid.map_or(false, |p| (p.0 - v.0).abs().max((p.1 - v.1).abs()) <= 1);
                let nd = d + self.step_cost(&belts, u, a, b) + if near { 60 } else { 0 };
                if nd < dist[ix(v)] { dist[ix(v)] = nd; prev[ix(v)] = Some(u); q.push(Reverse((nd, v))); }
            }
        }
        None
    }
}
impl Nav {
    /// Walking cost from one cell to every cell (u32::MAX where there is no way).
    pub fn field(&self, from: Cell) -> Vec<u32> {
        let (h, w) = (self.rows.len() as i32, self.rows.first().map_or(0, |r| r.len()) as i32);
        let mut dist = vec![u32::MAX; (w * h) as usize]; let ix = |(c, r): Cell| (r * w + c) as usize;
        let Some(start) = self.nearest_free(from) else { return dist }; let belts = self.belt_map();
        let mut q = BinaryHeap::from([Reverse((0u32, start))]); dist[ix(start)] = 0;
        while let Some(Reverse((d, u))) = q.pop() {
            if d > dist[ix(u)] { continue; }
            for (a, b) in [(1, 0), (-1, 0), (0, 1), (0, -1), (1, 1), (1, -1), (-1, 1), (-1, -1)] {
                let v = (u.0 + a, u.1 + b);
                if !self.free(v) || (a != 0 && b != 0 && !(self.free((u.0 + a, u.1)) && self.free((u.0, u.1 + b)))) { continue; }
                let nd = d + self.step_cost(&belts, u, a, b); if nd < dist[ix(v)] { dist[ix(v)] = nd; q.push(Reverse((nd, v))); }
            }
        }
        dist
    }
    pub fn at(&self, field: &[u32], c: Cell) -> Option<u32> { if !self.free(c) { return None; } field.get((c.1 * self.rows[0].len() as i32 + c.0) as usize).copied().filter(|d| *d != u32::MAX) }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn nav(rows: &[&str]) -> Nav { Nav { x0: 0., z0: 0., step: 0.6, rows: rows.iter().map(|s| s.to_string()).collect(), belts: vec![], moving: false } }
    #[test] fn rides_the_belt_that_helps() { let mut n = nav(&["......", "......", "......"]); for c in 0..6 { n.belts.push((c, 0, -4., 0.)); n.belts.push((c, 2, 4., 0.)); } let (p, _) = n.path((0, 1), &[(5, 1)], None).unwrap(); assert!(p.iter().any(|c| c.1 == 2) && p.iter().all(|c| c.1 != 0)); }
    #[test] fn waits_for_danger() { let n = nav(&["....."]); assert!(n.path_safe((0, 0), &[(4, 0)], None, &|c| c.0 == 2).is_none()); }
    #[test] fn stands_at_an_angle_only_if_needed() { let mut n = nav(&["......", "######", "######"]); assert_eq!(n.fronts(1.2, 1.2), vec![(2, 0)]); n.rows[0] = "...#..".into(); assert!(!n.fronts(1.8, 1.2).is_empty()); }
    #[test] fn goes_round_walls() { let n = nav(&["...", "##.", "..."]); let (p, _) = n.path((0, 0), &[(0, 2)], None).unwrap(); assert!(p.contains(&(2, 1)) && p.last() == Some(&(0, 2))); }
    #[test] fn no_corner_cutting() { let n = nav(&[".#", ".."]); assert_eq!(n.path((0, 0), &[(1, 1)], None).unwrap().0, vec![(0, 0), (0, 1), (1, 1)]); }
    #[test] fn unreachable_is_none() { let n = nav(&[".#."]); assert!(n.path((0, 0), &[(2, 0)], None).is_none()); }
    #[test] fn prefers_not_to_bump_partner() { let n = nav(&[".......", ".......", ".......", ".......", "......."]); let (p, _) = n.path((0, 0), &[(6, 0)], Some((3, 0))).unwrap(); assert!(p.iter().all(|c| (c.0 - 3).abs().max(c.1) > 1)); }
}
