//! Free layout: unlocked, each element of the interface can be dragged anywhere over the page and stretched by its corner.
//! Elements are drawn at their usual place, then moved as a whole: what is seen, what is clicked and what is cut out of the page follow together.
use super::*; use super::ui::{mele, Scene, Zone, P}; use crate::peint::{Cote::*, Police::*, *}; use crate::store::Place;
/// Start of an element in the scene: drawings, areas to touch, cut-outs.
pub type Marque = (usize, usize, usize);
/// Element being dragged: its name, by its corner or not, where the mouse took it, its place and its scale then.
#[derive(Clone)] pub struct Prise { pub nom: &'static str, coin: bool, x: f32, y: f32, r: Rect, s: f32 }
pub fn marque(p: &P) -> Marque { (p.s.d.len(), p.s.z.len(), p.s.creux.len()) }
/// Sticks to a line when close to it.
fn aimante(v: f32, lignes: &[f32]) -> f32 { lignes.iter().copied().filter(|l| (l - v).abs() < 7.0).min_by(|a, b| (a - v).abs().total_cmp(&(b - v).abs())).unwrap_or(v) }
/// Position kept as a share of the room left, so that an element stays on its side when the window changes size.
fn part(v: f32, libre: f32) -> f32 { if libre > 1.0 { (v / libre).clamp(0.0, 1.0) } else { 0.0 } }
fn union(l: impl Iterator<Item = Rect>) -> Option<Rect> { l.filter(|r| r[2] > 0.0 && r[3] > 0.0).reduce(|a, b| { let (x, y) = (a[0].min(b[0]), a[1].min(b[1])); [x, y, (a[0] + a[2]).max(b[0] + b[2]) - x, (a[1] + a[3]).max(b[1] + b[3]) - y] }) }
impl App {
    pub fn libre(&self) -> bool { self.agence || !self.st.set.blocs.is_empty() }
    pub fn bloc_l(&self, nom: &str) -> Option<f32> { self.st.set.blocs.get(nom).map(|b| b.w).filter(|w| *w > 0.0) }
    pub fn bloc_h(&self, nom: &str) -> Option<f32> { self.st.set.blocs.get(nom).map(|b| b.h).filter(|h| *h > 0.0) }
    /// Everything drawn since `m` is one element: it goes where it was put. `vrai`: its extent, when it is not simply what it draws.
    pub fn bloc(&self, p: &mut P, nom: &'static str, m: Marque, vrai: Option<Rect>) {
        if p.s.d.len() == m.0 { return } let Some(b) = vrai.or_else(|| union(p.s.z[m.1..].iter().map(|z| z.r))) else { return }; let (l, h) = self.taille(); let mut fin = b; let mut s = 1.0;
        if let Some(q) = self.st.set.blocs.get(nom) { s = q.s.clamp(0.7, 2.0); let (w_, h_) = (b[2] * s, b[3] * s); fin = [q.x * (l - w_).max(0.0), q.y * (h - h_).max(0.0), w_, h_]; let f = |r: Rect| [fin[0] + (r[0] - b[0]) * s, fin[1] + (r[1] - b[1]) * s, r[2] * s, r[3] * s];
            for d in &mut p.s.d[m.0..] { d.place(&f, s) } for z in &mut p.s.z[m.1..] { z.r = f(z.r) } for c in &mut p.s.creux[m.2..] { let r = f([c[0], c[1], c[2], c[3]]); *c = [r[0], r[1], r[2], r[3], c[4] * s] } if s != 1.0 { p.s.d.insert(m.0, D::Echelle(s)); p.s.d.push(D::Echelle(1.0)) }
            let Scene { champ, charge, ram, plateau, file, actif, vue, .. } = &mut p.s; match nom { "adresse" => { *champ = f(*champ); *charge = charge.map(f) } "cadran" => *ram = f(*ram), "onglets" => { *plateau = f(*plateau); *file = f(*file); *actif = f(*actif); *vue *= s } _ => {} } }
        if self.agence { let e = 5.0; let r = [fin[0] - e, fin[1] - e, fin[2] + 2.0 * e, fin[3] + 2.0 * e]; let t = p.t; let ray = (r[2].min(r[3]) / 2.0).min(18.0); p.s.creux.push([r[0], r[1], r[2], r[3], ray]); let ici = self.bloc_tire.as_ref().is_some_and(|b| b.nom == nom); p.s.d.splice(m.0..m.0, [D::Rond(r, ray, t.ac), D::Rond([r[0] + 1.6, r[1] + 1.6, r[2] - 3.2, r[3] - 3.2], ray - 1.6, mele(t.bg, t.ac, if ici { 0.34 } else { 0.16 }))]); }
        p.s.blocs.push((nom, fin, s))
    }
    /// Unlocked: every element shows its frame and its corner, and nothing else answers the mouse.
    pub fn agence_dessine(&self, p: &mut P) {
        if !self.agence { return } let t = p.t; let (l, _) = self.taille(); p.s.z.clear(); for (nom, r, _) in p.s.blocs.clone() { p.zone([r[0] - 5.0, r[1] - 5.0, r[2] + 10.0, r[3] + 10.0], format!("bloc\t{nom}"), 0, ""); let c = [r[0] + r[2] - 8.0, r[1] + r[3] - 8.0, 17.0, 17.0]; p.galbe(c, 8.5, 2.0); p.s.d.push(D::Rond([c[0] + 2.0, c[1] + 2.0, 13.0, 13.0], 6.5, t.ac)); p.s.d.push(D::Trait { p: vec![(c[0] + 6.0, c[1] + 11.0), (c[0] + 11.0, c[1] + 11.0), (c[0] + 11.0, c[1] + 6.0)], l: 1.6, c: t.bg, flou: 0.0 }) }
        for (nom, r, _) in p.s.blocs.clone() { p.zone([r[0] + r[2] - 11.0, r[1] + r[3] - 11.0, 23.0, 23.0], format!("bloc-coin\t{nom}"), 0, "") }
        // What to do, and the way out
        let dit = "Fais glisser les éléments, étire-les par leur coin"; let (a, b) = ("Remettre en place", "Terminé"); let (ld, la, lb) = ((p.m)(dit, Texte) + 20.0, (p.m)(a, Texte) + 26.0, (p.m)(b, Texte) + 26.0); let long = ld + la + lb + 40.0 < l; let lt = if long { ld } else { 0.0 } + la + lb + 34.0; let r = [(l - lt) / 2.0, self.taille().1 * 0.38, lt, 52.0]; p.galbe(r, 26.0, 6.0); p.zone(r, "ui:rien", 0, ""); let mut x = r[0] + 14.0; if long { p.txt([x + 4.0, r[1], ld, 52.0], dit, Texte, t.tx, G); x += ld } x += p.puce(x, r[1] + 10.0, a, "blocs-remet", false) + 8.0; p.puce(x, r[1] + 10.0, b, "agencer", true);
    }
    pub fn agence_bascule(&mut self) { self.agence ^= true; self.bloc_tire = None; self.ferme_pan(); self.ferme_champ(); if !self.agence { self.st.save_settings() } self.sale = true; self.refait(None); self.place() }
    pub fn blocs_remet(&mut self) { self.st.set.blocs.clear(); self.st.save_settings(); self.montre_act = true; self.sale = true; self.refait(None); self.place() }
    /// Mouse down on an element that can be moved.
    pub fn bloc_prend(&mut self, z: &Zone, x: f32, y: f32) -> bool { let Some((o, n)) = z.a.split_once('\t').filter(|a| a.0.starts_with("bloc")) else { return false }; let Some((nom, r, s)) = self.scene.blocs.iter().find(|b| b.0 == n).copied() else { return false }; self.bloc_tire = Some(Prise { nom, coin: o == "bloc-coin", x, y, r, s }); true }
    pub fn bloc_va(&mut self, x: f32, y: f32) {
        let Some(b) = self.bloc_tire.clone() else { return }; let (l, h) = self.taille(); let (dx, dy) = (x - b.x, y - b.y); let mut q = self.st.set.blocs.get(b.nom).cloned().unwrap_or(Place { x: 0.0, y: 0.0, s: 1.0, w: 0.0, h: 0.0 }); let mut r = b.r; let vert = !matches!(self.st.set.volet.as_str(), "haut" | "bas");
        if b.coin { match b.nom {
            "onglets" => { r[2] = (r[2] + dx).clamp(super::ui::VOLET, 460.0); if vert { if r[2] < 150.0 { r[2] = super::ui::VOLET } else { r[2] = r[2].max(176.0) } self.st.set.volet_l = r[2]; r[3] = (r[3] + dy).clamp(90.0, h - 12.0); q.h = r[3] } else { r[2] = (b.r[2] + dx).clamp(200.0, l - 12.0); q.w = r[2] } }
            "adresse" => { r[2] = (r[2] + dx).clamp(200.0, l - 12.0); q.w = r[2] }
            _ => { let (w0, h0) = (b.r[2] / b.s, b.r[3] / b.s); let s = ((b.r[2] + dx) / w0).max((b.r[3] + dy) / h0).clamp(0.7, 2.0); q.s = s; r[2] = w0 * s; r[3] = h0 * s } } }
        else { let (mut gx, mut gy) = (vec![4.0, l - 4.0 - r[2], (l - r[2]) / 2.0], vec![4.0, h - 4.0 - r[3], (h - r[3]) / 2.0]); for (n, o, _) in &self.scene.blocs { if *n != b.nom { gx.extend([o[0], o[0] + o[2] - r[2], o[0] + o[2] + 8.0, o[0] - r[2] - 8.0, o[0] + (o[2] - r[2]) / 2.0]); gy.extend([o[1], o[1] + o[3] - r[3], o[1] + o[3] + 8.0, o[1] - r[3] - 8.0, o[1] + (o[3] - r[3]) / 2.0]) } } r[0] = aimante(r[0] + dx, &gx); r[1] = aimante(r[1] + dy, &gy); if b.nom == "onglets" && vert && q.h <= 0.0 { q.h = r[3] } }
        r[0] = r[0].clamp(0.0, (l - r[2]).max(0.0)); r[1] = r[1].clamp(0.0, (h - r[3]).max(0.0)); q.x = part(r[0], l - r[2]); q.y = part(r[1], h - r[3]); self.st.set.blocs.insert(b.nom.into(), q); self.refait(None)
    }
}
#[cfg(test)] mod tests { use super::*;
    #[test] fn places() { assert_eq!(aimante(10.0, &[4.0, 100.0]), 4.0); assert_eq!(aimante(20.0, &[4.0, 100.0]), 20.0); assert_eq!(part(50.0, 100.0), 0.5); assert_eq!(part(50.0, 0.0), 0.0); assert_eq!(union([[0.0, 0.0, 10.0, 10.0], [20.0, 5.0, 10.0, 10.0]].into_iter()), Some([0.0, 0.0, 30.0, 15.0])); }
}
