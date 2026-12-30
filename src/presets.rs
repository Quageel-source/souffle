//! Ready-made layouts. Each one is worked out again for the size of the window; moving an element by hand turns it into the user's own.
use crate::store::Place; use std::{collections::BTreeMap, f32::consts::{PI, TAU}};
/// Order, name, and side of the tabs each one starts from.
pub const DISPOSITIONS: [(&str, &str, &str); 9] = [("classique", "Classique", "haut"), ("classique-v", "Classique vertical", "gauche"), ("bandeau", "Bandeau", "haut"), ("colonne", "Colonne", "gauche"), ("moderne", "Moderne", "haut"), ("dock", "Dock", "bas"), ("atypique", "Atypique", "droite"), ("vague", "Vague", "gauche"), ("rosace", "Rosace", "haut")];
/// Buttons there are to place, by the name of their action.
#[derive(Default)] pub struct Boutons { pub outils: Vec<String>, pub nav: Vec<String>, pub actions: Vec<String> }
/// Layouts where each button stands alone.
pub fn seuls(nom: &str) -> bool { matches!(nom, "vague" | "rosace") }
const T: f32 = 34.0; const PAS: f32 = 40.0; const M: f32 = 9.0;
fn rang(n: usize) -> f32 { (n as f32 * PAS - 6.0).max(T) }
pub fn places(nom: &str, l: f32, h: f32, b: &Boutons) -> BTreeMap<String, Place> {
    let mut v = BTreeMap::new(); let p = |x: f32, w: f32, tout: f32| if tout - w > 1.0 { (x / (tout - w)).clamp(0.0, 1.0) } else { 0.0 };
    // In pixels from the top left: place, size taken, then the size to keep when the element has one of its own
    let mut au = |n: &str, x: f32, y: f32, w: f32, t: f32, garde: (f32, f32)| { v.insert(n.to_string(), Place { x: p(x, w, l), y: p(y, t, h), s: 1.0, w: garde.0, h: garde.1, sur: vec![] }); };
    let (no, na, nn) = (rang(b.outils.len()), rang(b.actions.len()), rang(b.nav.len())); let bas = h - M - T; let milieu = |w: f32| (l - w) / 2.0;
    match nom {
        // Everything on the middle line: tabs above, address below, the tools standing on the right
        "moderne" => { let (wt, wa) = ((l - 340.0).clamp(220.0, 780.0), (l * 0.42).clamp(220.0, 600.0)); au("logo", M, 5.0, 42.0, 42.0, (0.0, 0.0)); au("fenetre", l - M - 98.0, 12.0, 98.0, 26.0, (0.0, 0.0)); au("onglets", milieu(wt), 5.0, wt, 40.0, (wt, 0.0)); let x = milieu(wa); let y = h - M - 40.0;
            au("adresse", x, y, wa, 40.0, (wa, 0.0)); au("nav", x - 14.0 - nn, y + 3.0, nn, T, (0.0, 0.0)); au("actions", x + wa + 14.0, y + 3.0, na, T, (na, T)); au("outils", l - M - T, (h - no) / 2.0, T, no, (T, no)); au("cadran", M, h - M - 50.0, 50.0, 50.0, (0.0, 0.0)) }
        // Two lines at the top: the ribbon of tabs, then the address between the buttons
        "bandeau" => { au("logo", M, 5.0, 40.0, 40.0, (0.0, 0.0)); au("fenetre", l - M - 98.0, 11.0, 98.0, 26.0, (0.0, 0.0)); let wt = (l - 182.0).max(200.0); au("onglets", 58.0, 4.0, wt, 40.0, (wt, 0.0)); let y = 50.0; let place = l > 820.0; let droite = na + 14.0 + if place { no + 14.0 + 48.0 } else { 0.0 }; let x = M + nn + 12.0; let wa = (l - x - droite - M).max(180.0);
            au("nav", M, y + 3.0, nn, T, (0.0, 0.0)); au("adresse", x, y, wa, 40.0, (wa, 0.0)); let mut d = x + wa + 14.0; au("actions", d, y + 3.0, na, T, (na, T)); d += na + 14.0; if place { au("outils", d, y + 3.0, no, T, (no, T)); au("cadran", l - M - 40.0, y - 2.0, 44.0, 44.0, (0.0, 0.0)) } }
        // The ribbon stands on the left; the address takes the first line
        "colonne" => { au("logo", M, 5.0, 42.0, 42.0, (0.0, 0.0)); au("fenetre", l - M - 98.0, 12.0, 98.0, 26.0, (0.0, 0.0)); let x = 66.0 + nn + 12.0; let wa = (l - x - na - 14.0 - 98.0 - 28.0).max(180.0); au("nav", 66.0, 8.0, nn, T, (0.0, 0.0)); au("adresse", x, 5.0, wa, 40.0, (wa, 0.0)); au("actions", x + wa + 14.0, 8.0, na, T, (na, T)); let ht = (h - 56.0 - 160.0).max(120.0); au("onglets", 2.0, 56.0, 56.0, ht, (0.0, ht)) }
        // Two floors at the bottom, like a dock: the address on the tabs
        "dock" => { let wt = (l - no - 150.0).clamp(200.0, 620.0); let wa = (wt * 0.62).clamp(200.0, 400.0); let tout = no + 14.0 + wt + 14.0 + 50.0; let x = milieu(tout).max(M); let y = h - 100.0; let xa = milieu(wa);
            au("logo", M, 5.0, 42.0, 42.0, (0.0, 0.0)); au("fenetre", l - M - 98.0, 12.0, 98.0, 26.0, (0.0, 0.0)); au("outils", x, bas - 2.0, no, T, (no, T)); au("onglets", x + no + 14.0, h - M - 41.0, wt, 40.0, (wt, 0.0)); au("cadran", x + no + 28.0 + wt, h - M - 48.0, 50.0, 50.0, (0.0, 0.0));
            au("adresse", xa, y, wa, 40.0, (wa, 0.0)); au("nav", xa - 14.0 - nn, y + 3.0, nn, T, (0.0, 0.0)); au("actions", xa + wa + 14.0, y + 3.0, na, T, (na, T)) }
        // Nothing where it is expected: address at the top left, tools on the left edge, tabs hanging on the right
        "atypique" => { let wa = (l * 0.38).clamp(200.0, 520.0); let ht = (h * 0.5).max(150.0); au("adresse", 14.0, M, wa, 40.0, (wa, 0.0)); au("nav", 14.0 + wa + 14.0, M + 3.0, nn, T, (0.0, 0.0)); au("fenetre", l - M - 98.0, 12.0, 98.0, 26.0, (0.0, 0.0)); au("outils", M, (h - no) / 2.0, T, no, (T, no));
            v.insert("onglets".into(), Place { x: 1.0, y: 0.46, s: 1.0, w: 0.0, h: ht, sur: vec![] }); v.insert("cadran".into(), Place { x: 0.994, y: 0.988, s: 1.0, w: 0.0, h: 0.0, sur: vec![] }); v.insert("logo".into(), Place { x: 0.008, y: 0.988, s: 1.0, w: 0.0, h: 0.0, sur: vec![] }); let x = milieu(na); v.insert("actions".into(), Place { x: p(x, na, l), y: 0.988, s: 1.0, w: na, h: T, sur: vec![] }); }
        // The buttons ride a wave along the bottom, the address floats above
        "vague" => { let wa = (l * 0.44).clamp(220.0, 620.0); au("adresse", milieu(wa), M, wa, 40.0, (wa, 0.0)); au("fenetre-", 0.0, 0.0, 1.0, 1.0, (0.0, 0.0)); for (i, a) in ["win-min", "win-max", "win-close"].iter().enumerate() { au(&format!("b:{a}"), l - M - 98.0 + i as f32 * 36.0, 12.0, 26.0, 26.0, (0.0, 0.0)) }
            let tous: Vec<&String> = b.nav.iter().chain(&b.outils).chain(&b.actions).collect(); let n = tous.len().max(2) as f32; let x0 = if l > 760.0 { 236.0 } else { 78.0 }; let x1 = l - 20.0 - T; let creux = 24.0f32.min(h * 0.05); for (i, a) in tous.iter().enumerate() { let t = i as f32 / (n - 1.0); au(&format!("b:{a}"), x0 + (x1 - x0) * t, bas - creux * (1.0 + (t * TAU * 1.5 - PI / 2.0).sin()), T, T, (0.0, 0.0)) } }
        // The dial in the corner, and the buttons around it, in quarter circles
        "rosace" => { au("logo", M, 5.0, 42.0, 42.0, (0.0, 0.0)); for (i, a) in ["win-min", "win-max", "win-close"].iter().enumerate() { au(&format!("b:{a}"), l - M - 98.0 + i as f32 * 36.0, 12.0, 26.0, 26.0, (0.0, 0.0)) } let wt = (l - 330.0).max(200.0); au("onglets", 70.0, 5.0, wt, 40.0, (wt, 0.0));
            let (cx, cy) = (l - 38.0, h - 38.0); au("cadran", cx - 25.0, cy - 25.0, 50.0, 50.0, (0.0, 0.0)); let tous: Vec<&String> = b.actions.iter().chain(&b.outils).collect(); let (mut i, mut ray) = (0, 74.0f32); while i < tous.len() { let place = (ray * PI / 2.0 / 37.5) as usize + 1; let k = place.min(tous.len() - i); for j in 0..k { let a = PI + PI / 2.0 * (j as f32 + if k < place { 0.5 } else { 0.0 }) / if k < place { k as f32 } else { (k - 1).max(1) as f32 }; au(&format!("b:{}", tous[i + j]), cx + ray * a.cos() - T / 2.0, cy + ray * a.sin() - T / 2.0, T, T, (0.0, 0.0)) } i += k; ray += 46.0 }
            let mut x = 14.0; for a in &b.nav { au(&format!("b:{a}"), x, bas, T, T, (0.0, 0.0)); x += PAS } let wa = (l - ray - x - 24.0).clamp(180.0, 760.0); au("adresse", x + 8.0, h - M - 38.0, wa, 40.0, (wa, 0.0)) }
        _ => {}
    }
    v.remove("fenetre-");
    // On a circle, the squares around two round buttons may overlap although the buttons do not: they stay where they are
    if nom == "rosace" { let tous: Vec<String> = v.keys().filter(|k| k.starts_with("b:") || *k == "cadran").cloned().collect(); for (n, q) in &mut v { if n.starts_with("b:") { q.sur = tous.clone() } } } v
}
#[cfg(test)] mod tests { use super::*;
    #[test] fn dedans() { let s = |v: &[&str]| v.iter().map(|s| s.to_string()).collect::<Vec<_>>(); let b = Boutons { outils: s(&["new", "prive", "home", "down", "clock", "gear"]), nav: s(&["back", "fwd", "reload"]), actions: s(&["ui:menu", "agencer", "shield", "ui:ext", "reader"]) };
        for d in DISPOSITIONS.iter().filter(|d| !d.0.starts_with("classique")) { for l in (500..3000).step_by(130) { for h in (420..1700).step_by(110) { let v = places(d.0, l as f32, h as f32, &b); assert!(v.contains_key("adresse")); for (n, p) in &v { assert!((0.0..=1.0).contains(&p.x) && (0.0..=1.0).contains(&p.y) && p.w <= l as f32 && p.h <= h as f32, "{} {n} {l} {h} {p:?}", d.0) } } } }
        assert_eq!(places("vague", 1240.0, 780.0, &b).keys().filter(|k| k.starts_with("b:")).count(), 17); assert_eq!(places("rosace", 1240.0, 780.0, &b).keys().filter(|k| k.starts_with("b:")).count(), 17) }
}
