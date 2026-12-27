//! Animations: small damped springs. Nothing runs at rest; a timer only exists while something moves.
use std::{collections::{HashMap, hash_map::DefaultHasher}, hash::{Hash, Hasher}, time::Instant};
type Rect = [f32; 4];
struct Ressort { x: f32, v: f32, cible: f32, raide: f32, r: Rect, vu: bool }
#[derive(Default)] pub struct Anime { m: HashMap<u64, Ressort>, pub on: bool, vivant: bool, pub t: Option<Instant> }
fn repos(x: f32, v: f32, c: f32) -> bool { let e = if c.abs() > 3.0 || x.abs() > 3.0 { 0.2 } else { 0.006 }; (x - c).abs() < e && v.abs() < e * 12.0 }
/// One spring step, barely under-damped: it drifts to its target like something carried by the air.
pub fn pas(x: &mut f32, v: &mut f32, c: f32, raide: f32, dt: f32) { let (k, d) = (210.0 * raide, 25.5 * raide.sqrt()); let n = 4; let h = dt / n as f32; for _ in 0..n { *v += (k * (c - *x) - d * *v) * h; *x += *v * h } if repos(*x, *v, c) { *x = c; *v = 0.0 } }
pub fn cle<K: Hash>(k: K) -> u64 { let mut h = DefaultHasher::new(); k.hash(&mut h); h.finish() }
impl Anime {
    /// Current value towards this target, and its speed. A new item starts from `depart`.
    pub fn vers(&mut self, k: u64, cible: f32, depart: f32, raide: f32, r: Rect) -> (f32, f32) {
        if !self.on { self.m.remove(&k); return (cible, 0.0) } let x = if self.vivant { depart } else { cible };
        let e = self.m.entry(k).or_insert(Ressort { x, v: 0.0, cible, raide, r, vu: true }); e.cible = cible; e.r = r; e.vu = true; (e.x, e.v)
    }
    /// End of a scene: whatever is no longer shown is forgotten.
    pub fn range(&mut self) { self.m.retain(|_, r| std::mem::take(&mut r.vu)); self.vivant = true }
    pub fn bouge(&self) -> bool { self.m.values().any(|r| !repos(r.x, r.v, r.cible)) }
    /// Moves everything forward; returns the area to redraw.
    pub fn avance(&mut self, dt: f32) -> Option<Rect> {
        let mut z: Option<Rect> = None; for r in self.m.values_mut().filter(|r| !repos(r.x, r.v, r.cible)) { pas(&mut r.x, &mut r.v, r.cible, r.raide, dt); let q = r.r; z = Some(match z { None => q, Some(a) => { let (x, y) = (a[0].min(q[0]), a[1].min(q[1])); [x, y, (a[0] + a[2]).max(q[0] + q[2]) - x, (a[1] + a[3]).max(q[1] + q[3]) - y] } }) } z
    }
}
#[cfg(test)] mod tests { use super::*;
    #[test] fn se_pose() { let mut a = Anime { on: true, ..Default::default() }; let r = [0.0, 0.0, 10.0, 10.0]; assert_eq!(a.vers(1, 1.0, 0.0, 1.0, r).0, 1.0); a.range(); assert_eq!(a.vers(1, 5.0, 0.0, 1.0, r).0, 1.0); assert_eq!(a.vers(2, 5.0, 0.0, 1.0, r).0, 0.0); let mut n = 0; let mut max = 0f32; while a.bouge() { a.avance(0.016); max = max.max(a.vers(1, 5.0, 0.0, 1.0, r).0); n += 1; assert!(n < 80) } assert!(max >= 5.0 && max < 5.2, "{max}"); a.range(); a.range(); assert!(a.m.is_empty()); a.on = false; assert_eq!(a.vers(3, 7.0, 0.0, 1.0, r).0, 7.0) }
}
