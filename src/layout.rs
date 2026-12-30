//! Free layout: unlocked, each element of the interface can be dragged anywhere over the page and stretched by its corner.
//! Elements are drawn at their usual place, then moved as a whole: what is seen and what is clicked follow together.
use super::*; use super::ui::{mele, puce_l, Bloc, Scene, Zone, P}; use crate::peint::{Cote::*, Police::*, *}; use crate::store::Place;
/// Start of an element in the scene: drawings, areas to touch, cut-outs.
pub type Marque = (usize, usize, usize);
/// Groups of buttons that can be taken apart.
const GROUPES: [&str; 4] = ["outils", "nav", "actions", "fenetre"];
/// Element being dragged: its name, by its corner or not, where the mouse took it, its place and its scale then.
#[derive(Clone)] pub struct Prise { pub nom: String, coin: bool, x: f32, y: f32, r: Rect, s: f32 }
/// Where an element settles: its name, its place, whether the user put it somewhere, and whether it had to change to fit.
#[derive(Clone)] pub struct Pose { pub nom: String, pub r: Rect, pub mis: bool, pub autre: bool }
/// A shape an element can take: width, height, what giving up the first one costs, and the height really taken.
type Forme = (f32, f32, f32, f32);
/// Room kept between two elements that had to make way for each other.
const AIR: f32 = 7.0;
pub fn marque(p: &P) -> Marque { (p.s.d.len(), p.s.z.len(), p.s.creux.len()) }
/// Settles on a nearby line, and says which one to show. The middle of the window holds a little more than the rest; everywhere else, nothing holds.
fn aimante(v: f32, lignes: &[(f32, f32, f32)]) -> (f32, Option<f32>) { lignes.iter().filter(|l| (l.0 - v).abs() < l.2).min_by(|a, b| (a.0 - v).abs().total_cmp(&(b.0 - v).abs())).map_or((v, None), |l| (l.0, Some(l.1))) }
/// Position kept as a share of the room left, so that an element stays on its side when the window changes size.
fn part(v: f32, libre: f32) -> f32 { if libre > 1.0 { (v / libre).clamp(0.0, 1.0) } else { 0.0 } }
fn union(l: impl Iterator<Item = Rect>) -> Option<Rect> { l.filter(|r| r[2] > 0.0 && r[3] > 0.0).reduce(|a, b| { let (x, y) = (a[0].min(b[0]), a[1].min(b[1])); [x, y, (a[0] + a[2]).max(b[0] + b[2]) - x, (a[1] + a[3]).max(b[1] + b[3]) - y] }) }
/// Space between the buttons of a group laid out again.
const ECART: f32 = 6.0;
/// Columns and size of the buttons that fill a frame best.
fn grille(n: usize, w: f32, h: f32) -> (usize, f32) { (1..=n.max(1)).map(|c| { let ra = n.div_ceil(c) as f32; (c, ((w - (c as f32 - 1.0) * ECART) / c as f32).min((h - (ra - 1.0) * ECART) / ra)) }).max_by(|a, b| a.1.total_cmp(&b.1)).map_or((1, 24.0), |(c, s)| (c, (s.clamp(16.0, 56.0) * 2.0).round() / 2.0)) }
fn croise(a: Rect, b: Rect) -> bool { a[0] < b[0] + b[2] && b[0] < a[0] + a[2] && a[1] < b[1] + b[3] && b[1] < a[1] + a[3] }
/// Two elements cover each other, or as good as touch.
fn couvre(a: Rect, b: Rect) -> bool { croise([a[0] - 1.5, a[1] - 1.5, a[2] + 3.0, a[3] + 3.0], [b[0] - 1.5, b[1] - 1.5, b[2] + 3.0, b[3] + 3.0]) }
/// Side of the window an element folds into, or 4 when it stands too far from all of them.
fn cote(r: Rect, l: f32, h: f32, loin: f32) -> (usize, usize) { let (i, d) = [r[0], r[1], l - r[0] - r[2], h - r[1] - r[3]].into_iter().enumerate().min_by(|a, b| a.1.total_cmp(&b.1)).unwrap(); (i, if d > loin { 4 } else { i }) }
fn cadre(n: usize, c: usize, t: f32) -> (f32, f32) { let pas = t + ECART; (c as f32 * pas - ECART, n.div_ceil(c) as f32 * pas - ECART) }
/// Finds room for an element: the shape and the place that change the least, clear of everything already there.
fn loge(formes: &[Forme], (fx, fy): (f32, f32), (l, h): (f32, f32), pris: &[Rect]) -> (usize, Rect) {
    let mut mieux: Option<(f32, usize, Rect)> = None;
    for (i, f) in formes.iter().enumerate() { if f.0 > l || f.1 > h || mieux.is_some_and(|m| m.0 <= f.2) { continue } let (x0, y0) = (fx * (l - f.0), fy * (h - f.1)); let (mut xs, mut ys) = (vec![x0], vec![y0]);
        for o in pris { xs.extend([o[0] - f.0 - AIR, o[0] + o[2] + AIR]); ys.extend([o[1] - f.3 - AIR, o[1] + o[3] + AIR]) } xs.retain(|x| *x >= 0.0 && *x <= l - f.0); ys.retain(|y| *y >= 0.0 && *y <= h - f.1);
        for x in &xs { for y in &ys { let c = f.2 + (x - x0).hypot(y - y0); if mieux.is_none_or(|m| c < m.0) && !pris.iter().any(|o| couvre([*x, *y, f.0, f.3], *o)) { mieux = Some((c, i, [*x, *y, f.0, f.1])) } } } }
    mieux.map_or_else(|| { let i = formes.len() - 1; let f = formes[i]; let (w, t) = (f.0.min(l), f.1.min(h)); (i, [fx * (l - w), fy * (h - t), w, t]) }, |m| (m.1, m.2))
}
/// Room taken by drawings, as cut by their clips.
fn etendue(d: &[D]) -> Rect { let mut c: Option<Rect> = None; let mut v = vec![]; for d in d { if let D::Coupe(r) = d { c = *r; continue } if let Some(r) = d.etendue() { v.push(match c { None => r, Some(c) => { let (x, y) = (r[0].max(c[0]), r[1].max(c[1])); [x, y, (r[0] + r[2]).min(c[0] + c[2]) - x, (r[1] + r[3]).min(c[1] + c[3]) - y] } }) } } union(v.into_iter()).unwrap_or([0.0; 4]) }
impl App {
    pub fn libre(&self) -> bool { self.agence || !self.st.set.blocs.is_empty() }
    pub fn bloc_l(&self, nom: &str) -> Option<f32> { self.st.set.blocs.get(nom).map(|b| b.w).filter(|w| *w > 0.0) }
    pub fn bloc_h(&self, nom: &str) -> Option<f32> { self.st.set.blocs.get(nom).map(|b| b.h).filter(|h| *h > 0.0) }
    /// Whether the user put this element somewhere: nothing of it is dropped for lack of room at its usual place.
    pub fn a_part(&self, nom: &str) -> bool { self.st.set.blocs.contains_key(nom) || self.st.set.blocs_seuls && GROUPES.contains(&nom) }
    /// Where an element folds: with the panel or the bar it belongs to, or into the closest side once it has been moved.
    fn repli(&self, nom: &str, r: Rect) -> (usize, usize) {
        let d = self.st.set.disposition.as_str(); if d == "rosace" && (nom == "cadran" || nom.starts_with("b:") && r[1] > 60.0 && r[0] > 140.0) { return (2, 2) } if d == "dock" && r[1] > 60.0 || d == "vague" && nom.starts_with("b:") && r[1] > 60.0 { return (3, 3) }
        if self.st.set.blocs.contains_key(nom) { let (l, h) = self.taille(); return cote(r, l, h, 40.0) }
        let i = if matches!(nom, "nav" | "actions" | "adresse") || !self.volet { 3 } else { match self.st.set.volet.as_str() { "haut" => 1, "droite" => 2, "bas" => 3, _ => 0 } }; (i, i)
    }
    fn tenu(&self, nom: &str) -> bool { self.bloc_tire.as_ref().is_some_and(|t| t.nom == nom) }
    /// Whatever the size of the window, an element keeps its place as long as it covers nothing; otherwise it changes shape or moves aside.
    fn bloc_loge(&self, p: &P, nom: &str, formes: &[Forme], f: (f32, f32)) -> (usize, Rect) {
        let (l, h) = self.taille(); let a = formes[0]; let r = [f.0 * (l - a.0).max(0.0), f.1 * (h - a.1).max(0.0), a.0, a.1]; if !self.libre() || self.tenu(nom) { return (0, r) } let b = &self.st.set.blocs; let mis = b.contains_key(nom); let sur = |a: &str, c: &str| b.get(a).is_some_and(|q| q.sur.iter().any(|s| s == c));
        let v: Vec<&Pose> = p.s.places.iter().filter(|o| !self.tenu(&o.nom) && !sur(nom, &o.nom) && !sur(&o.nom, nom)).collect(); let ici = [r[0], r[1], r[2], a.3]; if a.0 <= l && a.1 <= h && !v.iter().any(|o| (mis || o.mis) && couvre(ici, o.r)) { return (0, r) } loge(formes, f, (l, h), &v.iter().map(|o| o.r).collect::<Vec<_>>())
    }
    /// The tabs and the address give up length before anything else: it has to be known before they are drawn.
    pub fn bloc_prevoit(&self, p: &mut P, nom: &str, c: Rect, haut: bool) -> Rect {
        if !self.libre() || self.classique() { return c } let (l, h) = self.taille(); let plein = if haut { self.scene.phaut.max(60.0) } else { c[3] }; let (lg, min) = if haut { (c[3].min(h - 8.0), 90.0) } else { (c[2].min(l - 16.0), 150.0f32) }; let formes: Vec<Forme> = [1.0, 0.8, 0.64, 0.5, 0.38, 0.28].iter().filter(|k| **k == 1.0 || lg * **k >= min).map(|k| { let v = (lg * k).round(); let (w, t) = if haut { (c[2], v) } else { (v, c[3]) }; (w, t, (1.0 - k) * 60.0, if haut { t.min(plein) } else { t }) }).collect();
        let f = self.st.set.blocs.get(nom).map_or((part(c[0], l - formes[0].0), part(c[1], h - formes[0].1)), |q| (q.x, q.y)); let (i, r) = self.bloc_loge(p, nom, &formes, f); p.s.prevus.push((nom.into(), r, i > 0)); [c[0], c[1], r[2], r[3]]
    }
    /// One button of a group: an element of its own when they are taken apart, otherwise noted so that the group can be laid out again.
    pub fn bloc_un(&self, p: &mut P, a: &str, m: Marque, r: Rect) { if self.classique() { return } if !self.st.set.blocs_seuls { let f = marque(p); p.s.unites.push((m, f, r)) } else { self.bloc(p, &format!("b:{}", a.replace('\t', "-")), m, Some(r)) } }
    /// Everything drawn since `m` is one element: it goes where it was put. `vrai`: its extent, when it is not simply what it draws.
    pub fn bloc(&self, p: &mut P, nom: &str, m: Marque, vrai: Option<Rect>) {
        if self.classique() { return }
        let groupe = GROUPES.contains(&nom); let u = if groupe { std::mem::take(&mut p.s.unites) } else { vec![] }; if p.s.d.len() == m.0 || self.st.set.blocs_seuls && groupe { return }
        let Some(mut b) = vrai.or_else(|| union(p.s.z[m.1..].iter().map(|z| z.r).chain(p.s.creux[m.2..].iter().filter(|c| c[4] == 0.0).map(|c| [c[0], c[1], c[2], c[3]])))) else { return }; let (l, h) = self.taille(); let k = self.k(); let mut s = 1.0; let mut but = b; let mut autre = false;
        if let Some(i) = p.s.prevus.iter().position(|v| v.0 == nom) { let v = p.s.prevus.remove(i); but = v.1; autre = v.2 }
        else if self.libre() {
            let q = self.st.set.blocs.get(nom); s = q.map_or(1.0, |q| q.s.clamp(0.7, 2.0)); let cadree = q.filter(|q| groupe && !u.is_empty() && q.w > 0.0 && q.h > 0.0); let nb = u.len(); let taille = u.first().map_or(0.0, |u| u.2[2] * s); let mut f = q.map(|q| (q.x, q.y)); let mut grilles: Vec<(usize, f32)> = vec![]; let mut formes: Vec<Forme> = vec![];
            if let Some(q) = cadree { let (c, t) = grille(nb, q.w.min(l - 8.0), q.h.min(h - 8.0)); let (w, v) = cadre(nb, c, t); grilles.push((c, t)); formes.push((w, v, 0.0, v)) } else { grilles.push((0, taille)); formes.push((b[2] * s, b[3] * s, 0.0, b[3] * s)) }
            // A group first tries other rows and columns, then smaller buttons; anything else can only shrink a little
            if nb > 1 { let t0 = grilles[0].1; for (k, prix) in [(1.0, 24.0), (0.85, 60.0), (0.72, 100.0)] { let t = ((t0 * k * 2.0).round() / 2.0).max(t0.min(20.0)); for c in (1..=nb).filter(|c| nb.div_ceil(*c) != nb.div_ceil(c + 1) || *c == nb) { let (w, v) = cadre(nb, c, t); grilles.push((c, t)); formes.push((w, v, prix, v)) } } }
            else { for (k, prix) in [(0.85, 50.0), (0.72, 90.0)] { if s * k >= 0.6 { grilles.push((0, k)); formes.push((b[2] * s * k, b[3] * s * k, prix, b[3] * s * k)) } } }
            let f = *f.get_or_insert((part(b[0], l - formes[0].0), part(b[1], h - formes[0].1))); let (i, r) = self.bloc_loge(p, nom, &formes, f); but = r; autre = i > 0;
            if cadree.is_some() || nb > 1 && i > 0 { b = self.bloc_range(p, u, grilles[i]); s = 1.0 } else if i > 0 { s *= grilles[i].1 }
        }
        { let mut r = but; if nom == "onglets" && !p.s.axe { r[3] = r[3].min(p.s.phaut.max(60.0)) } p.s.places.push(Pose { nom: nom.into(), r, mis: self.st.set.blocs.contains_key(nom), autre }) }
        // It glides to its place like something carried by the air, and rests on whole pixels
        let tenu = self.tenu(nom); if self.libre() { for (i, c) in ["bloc-x", "bloc-y"].into_iter().enumerate() { but[i] = (p.res((c, nom), but[i], but[i], if tenu { 5.0 } else { 1.0 }, but).0 * k).round() / k } } let fin = but;
        if fin != b { let f = |r: Rect| [fin[0] + (r[0] - b[0]) * s, fin[1] + (r[1] - b[1]) * s, r[2] * s, r[3] * s];
            for d in &mut p.s.d[m.0..] { d.place(&f, s) } for z in &mut p.s.z[m.1..] { z.r = f(z.r) } if s != 1.0 { p.s.d.insert(m.0, D::Echelle(s)); p.s.d.push(D::Echelle(1.0)) }
            let Scene { champ, charge, ram, plateau, file, actif, vue, estompe, .. } = &mut p.s; match nom { "adresse" => { *champ = f(*champ); *charge = charge.map(f) } "cadran" => *ram = f(*ram), "onglets" => { *plateau = f(*plateau); *file = f(*file); *actif = f(*actif); *vue *= s; if let Some(e) = estompe { e.0 = f(e.0) } } _ => {} } }
        if GROUPES.contains(&nom) { let v: Vec<_> = p.s.z[m.1..].iter().filter(|z| z.r[2] > 8.0).map(|z| (format!("b:{}", z.a.replace('\t', "-")), z.r, s)).collect(); p.s.boutons.extend(v) }
        if self.agence { let e = 5.0; let r = [fin[0] - e, fin[1] - e, fin[2] + 2.0 * e, fin[3] + 2.0 * e]; let t = p.t; let ray = (r[2].min(r[3]) / 2.0).min(18.0); let ici = tenu || self.bloc_choisi == nom; p.s.d.splice(m.0..m.0, [D::Rond(r, ray, t.ac), D::Rond([r[0] + 1.6, r[1] + 1.6, r[2] - 3.2, r[3] - 3.2], ray - 1.6, mele(t.bg, t.ac, if ici { 0.38 } else { 0.16 }))]);
            let c = [r[0] + r[2] - 14.0, r[1] + r[3] - 14.0, 17.0, 17.0]; p.s.d.push(D::Rond(c, 8.5, t.bg)); p.s.d.push(D::Rond([c[0] + 2.0, c[1] + 2.0, 13.0, 13.0], 6.5, t.ac)); p.s.d.push(D::Trait { p: vec![(c[0] + 6.0, c[1] + 11.0), (c[0] + 11.0, c[1] + 11.0), (c[0] + 11.0, c[1] + 6.0)], l: 1.6, c: t.bg, flou: 0.0 }) }
        self.nappe(p, nom, m, fin, s)
    }
    /// A stretched group is laid out again to fill its frame: a row, a column or a grid, with buttons as large as they can be.
    fn bloc_range(&self, p: &mut P, u: Vec<(Marque, Marque, Rect)>, (c, n): (usize, f32)) -> Rect {
        let ra = u.len().div_ceil(c); let pas = n + ECART;
        for (i, (a, z, r)) in u.iter().enumerate().rev() { let (li, co) = (i / c, i % c); let ici = if li + 1 == ra { u.len() - li * c } else { c }; let (x, y) = ((c - ici) as f32 * pas / 2.0 + co as f32 * pas, li as f32 * pas); let s = n / r[2]; let f = |o: Rect| [x + (o[0] - r[0]) * s, y + (o[1] - r[1]) * s, o[2] * s, o[3] * s];
            for d in &mut p.s.d[a.0..z.0] { d.place(&f, s) } for o in &mut p.s.z[a.1..z.1] { o.r = f(o.r) } for o in &mut p.s.creux[a.2..z.2] { let v = f([o[0], o[1], o[2], o[3]]); *o = [v[0], v[1], v[2], v[3], o[4]] } p.s.d.insert(z.0, D::Echelle(1.0)); p.s.d.insert(a.0, D::Echelle(s)) }
        let (w, h) = cadre(u.len(), c, n); [0.0, 0.0, w, h]
    }
    /// Hidden until the mouse comes near: which elements do that.
    fn cachable(&self, nom: &str) -> bool { !self.agence && !interne(&self.cur_ref().url) && !nom.starts_with('_') && match self.st.set.cache.as_str() { "jamais" => false, "tout" => !(nom == "adresse" && self.edite != Edite::Non), _ => matches!(nom, "onglets" | "espaces") } }
    /// Shows an element for a while, then lets it go once the mouse has left.
    pub fn eveille(&mut self, nom: &str, duree: i32) { if let Some(v) = self.eveil.iter_mut().find(|v| v.0 == nom) { v.1 = v.1.min(-duree) } else { self.eveil.push((nom.into(), -duree)); self.refait(None) } unsafe { SetTimer(Some(self.h), 10, 200, None); } }
    /// Mouse over the thin edge left by hidden elements: all those folded there come back together.
    pub fn eveil_touche(&mut self, x: f32, y: f32) { let Some(b) = self.scene.blocs.iter().find(|b| b.nom.starts_with("_bord-") && x >= b.r[0] && y >= b.r[1] && x < b.r[0] + b.r[2] && y < b.r[1] + b.r[3]).map(|b| b.nom.clone()) else { return }; let v: Vec<String> = self.scene.bords.iter().filter(|q| q.1 == b).map(|q| q.0.clone()).collect(); for n in v { self.eveille(&n, 0) } }
    /// Five times a second while something is shown: is the mouse still there?
    pub fn eveil_tic(&mut self) {
        let k = self.k(); let mut p = POINT::default(); unsafe { let _ = GetCursorPos(&mut p); let _ = ScreenToClient(self.h, &mut p); } let (x, y) = (p.x as f32 / k, p.y as f32 / k); let tenu = self.pan.is_some() || self.tire.is_some() || self.glisse || self.agence; let mut v = std::mem::take(&mut self.eveil); let n = v.len();
        // What folded together stays together, gaps included
        let souris = [x - 26.0, y - 26.0, 52.0, 52.0]; let ensemble: Vec<Option<Rect>> = (0..4).map(|i| union(self.scene.places.iter().filter(|o| v.iter().any(|e| e.0 == o.nom) && self.repli(&o.nom, o.r).1 == i).map(|o| o.r))).collect();
        let la: Vec<(String, usize, bool)> = self.scene.places.iter().filter(|o| v.iter().any(|e| e.0 == o.nom)).map(|o| (o.nom.clone(), self.repli(&o.nom, o.r).1, croise(o.r, souris))).collect();
        v.retain_mut(|(nom, t)| { let ici = la.iter().find(|o| o.0 == *nom).is_some_and(|o| o.2 || ensemble.get(o.1).copied().flatten().is_some_and(|r| croise(r, souris))); *t = if (tenu || ici) && *t >= 0 { 0 } else { *t + 1 }; *t < 4 }); let change = v.len() != n; self.eveil = v; if self.eveil.is_empty() { unsafe { let _ = KillTimer(Some(self.h), 10); } } if change { self.refait(None) }
    }
    /// One thin edge for each side of the window, however many elements are folded there.
    pub fn bords_pose(&self, p: &mut P) {
        let mut v: Vec<Bloc> = vec![]; let t = p.t; for (_, b, r, op) in &p.s.bords { if let Some(q) = v.iter_mut().find(|q| q.nom == *b) { q.r = union([q.r, *r].into_iter()).unwrap(); q.op = q.op.max(*op) } else { v.push(Bloc { nom: b.clone(), r: *r, s: 1.0, d: vec![], etendue: *r, estompe: None, op: *op }) } }
        for mut b in v { b.etendue = b.r; b.d = vec![D::Rond(b.r, b.r[2].min(b.r[3]) / 2.0, mele(t.bg, t.ac, 0.7))]; p.s.blocs.push(b) }
    }
    /// Over a page, what was drawn since `m` leaves the window and becomes a transparent sheet of its own.
    fn nappe(&self, p: &mut P, nom: &str, m: Marque, r: Rect, s: f32) {
        let mut op = 1.0; if self.cachable(nom) { let la = self.eveil.iter().any(|e| e.0 == nom); let but = if la { 1.0 } else { 0.0 }; op = p.res(("voit", nom), but, but, 0.55, r).0.clamp(0.0, 1.0); let (l, h) = self.taille();
            // It fades away, and only a thin edge stays on the closest side. Windows does the fading: nothing is drawn again
            let (i, seul) = self.repli(nom, r);
            if op < 0.5 { p.s.z.truncate(m.1) } if !la { let fin = 7.0; let b = if seul == 4 { [r[0] + r[2] / 2.0 - 22.0, r[1] + r[3] / 2.0 - 5.0, 44.0, 10.0] } else { match i { 0 => [0.0, r[1], fin, r[3]], 1 => [r[0], 0.0, r[2], fin], 2 => [l - fin, r[1], fin, r[3]], _ => [r[0], h - fin, r[2], fin] } }; p.s.bords.push((nom.into(), if seul == 4 { format!("_bord-{nom}") } else { format!("_bord-{i}") }, b, 0.32 * (1.0 - op))) } }
        let mut d = vec![]; let mut e = r; if p.s.vole { d = p.s.d.drain(m.0..).collect(); p.s.creux.truncate(m.2); e = etendue(&d); let z: Vec<Zone> = p.s.z.drain(m.1..).collect(); p.s.z_haut.extend(z) } let estompe = if nom == "onglets" { p.s.estompe.take() } else { None }; p.s.blocs.push(Bloc { nom: nom.into(), r, s, d, etendue: e, estompe, op })
    }
    /// Unlocked: every element shows its frame and its corner, and nothing else answers the mouse.
    pub fn agence_dessine(&self, p: &mut P) {
        if !self.agence { return } p.s.cadenas = p.s.z.iter().chain(&p.s.z_haut).find(|z| z.a == "agencer").map_or([0.0; 4], |z| z.r); let t = p.t; let (l, h) = self.taille(); p.s.z.clear(); p.s.z_haut.clear(); let v: Vec<(String, Rect)> = p.s.blocs.iter().map(|b| (b.nom.clone(), b.r)).collect(); for (nom, r) in &v { p.zone([r[0] - 5.0, r[1] - 5.0, r[2] + 10.0, r[3] + 10.0], format!("bloc\t{nom}"), 0, "") } for (nom, r) in &v { let c = (r[2].min(r[3]) * 0.4).clamp(5.0, 11.0); p.zone([r[0] + r[2] - c, r[1] + r[3] - c, c + 10.0, c + 10.0], format!("bloc-coin\t{nom}"), 0, "") }
        // Lines it settles on, shown while dragging; the middle of the window is always there as a landmark
        if self.bloc_tire.as_ref().is_some_and(|b| !b.coin) { for (n, x, nom) in [(0, true, "_axe-x"), (1, false, "_axe-y")] { let g = self.guides[n]; let m = marque(p); let (c, e) = if g.is_some() { (t.ac, 2.0) } else { (mele(t.bg, t.mu, 0.6), 1.0) }; let v = g.unwrap_or(if x { l / 2.0 } else { h / 2.0 }); let r = if x { [v - e / 2.0, 0.0, e, h] } else { [0.0, v - e / 2.0, l, e] }; p.s.d.push(D::Rond(r, e / 2.0, c)); self.nappe(p, nom, m, r, 1.0) } return }
        // What can be done, away from the chosen element
        let choisi = v.iter().find(|b| b.0 == self.bloc_choisi).map(|b| b.1); let mut puces: Vec<(&str, &str, bool)> = vec![]; if choisi.is_some() { puces.extend([("Centrer en largeur", "blocs-centre\tx", false), ("Centrer en hauteur", "blocs-centre\ty", false)]) } puces.extend([("Un par un", "blocs-seuls", self.st.set.blocs_seuls), ("Remettre en place", "blocs-remet", false), ("Terminé", "agencer", true)]);
        let dit = "Fais glisser les éléments, étire-les par leur coin"; let ll = (l - 40.0).clamp(200.0, 760.0); let mut rangs: Vec<Vec<usize>> = vec![vec![]]; let mut x = 0.0; let mut large = (p.m)(dit, Texte).min(ll - 30.0); for (i, q) in puces.iter().enumerate() { let w = puce_l(p, q.0) + 8.0; if x + w > ll - 30.0 && x > 0.0 { rangs.push(vec![]); x = 0.0 } rangs.last_mut().unwrap().push(i); x += w; large = large.max(x - 8.0) }
        let (w_, h_) = (large + 36.0, 46.0 + rangs.len() as f32 * 42.0); let x0 = ((l - w_) / 2.0).round(); let y0 = [0.36, 0.7, 0.1].map(|y| (y * (h - h_)).round()).into_iter().find(|y| choisi.is_none_or(|c| !croise([x0, *y, w_, h_], [c[0] - 12.0, c[1] - 12.0, c[2] + 24.0, c[3] + 24.0]))).unwrap_or(0.36 * (h - h_)); let m = marque(p); let r = [x0, y0, w_, h_];
        p.galbe(r, 24.0, 6.0); p.zone(r, "ui:rien", 0, ""); p.txt([x0 + 18.0, y0 + 10.0, w_ - 36.0, 26.0], dit, Texte, t.mu, C); for (n, g) in rangs.iter().enumerate() { let tot: f32 = g.iter().map(|i| puce_l(p, puces[*i].0) + 8.0).sum::<f32>() - 8.0; let mut x = x0 + (w_ - tot) / 2.0; for i in g { let q = puces[*i]; x += p.puce(x, y0 + 42.0 + n as f32 * 42.0, q.0, q.1, q.2) + 8.0 } } self.nappe(p, "_aide", m, r, 1.0); let haut = std::mem::take(&mut p.s.z_haut); p.s.z.extend(haut)
    }
    pub fn agence_bascule(&mut self) { self.agence ^= true; self.bloc_tire = None; self.bloc_choisi.clear(); self.ferme_pan(); self.ferme_champ(); if !self.agence { self.st.save_settings() } self.sale = true; self.refait(None); self.place() }
    /// Ready-made layout: worked out again when the window or the buttons change.
    pub fn dispose(&mut self) {
        let d = self.st.set.disposition.clone(); if d.is_empty() || self.app() || self.classique() { return } let o = self.cur_ref(); let (l, h) = self.taille(); let web = !super::interne(&o.url); let s = |v: &str| v.replace('\t', "-"); let mut nav = vec![]; if self.st.set.blocs_seuls { if o.bk { nav.push(s("back")) } if o.fw { nav.push(s("fwd")) } } else if o.bk || o.fw { nav.extend([s("back"), s("fwd")]) } nav.push(s("reload"));
        let mut actions = vec![]; if web && o.url.starts_with("http") { actions.push(s("reader")) } if !o.prive { actions.push(s("ui:ext")) } actions.extend([s("shield"), s("agencer"), s("ui:menu")]); let b = super::dispositions::Boutons { outils: self.outils_noms(), nav, actions };
        let cle = format!("{d} {l} {h} {:?} {:?} {:?}", b.outils, b.nav, b.actions); if self.x.dispo_vue == cle { return } self.x.dispo_vue = cle; self.st.set.blocs = super::dispositions::places(&d, l, h, &b);
    }
    pub fn dispose_choisit(&mut self, d: &str) { let Some(q) = super::dispositions::DISPOSITIONS.iter().find(|q| q.0 == d) else { // Souffle: the bar as it was on the first day, on the left, each tab by itself
            let s = &mut self.st.set; let d = crate::store::Settings::default(); s.volet = d.volet; s.volet_l = d.volet_l; s.rangs = d.rangs; s.ong_style = d.ong_style; s.ong_titres = d.ong_titres; s.ong_taille = d.ong_taille; s.ong_large = d.ong_large; self.volet = true; self.pdef = 0.0; self.x.dispo_vue.clear(); return self.blocs_remet() }; let s = &mut self.st.set; s.blocs.clear(); s.blocs_seuls = super::dispositions::seuls(d); { // The ribbon belongs to its two layouts: it comes and goes with them
            let ruban = |d: &str| matches!(d, "bandeau" | "colonne"); if ruban(d) { s.ong_style = "bandeau".into(); s.ong_titres = if d == "colonne" { "aucun" } else { "" }.into() } else if ruban(&s.disposition) { s.ong_style.clear(); s.ong_titres.clear() } ; if d.starts_with("classique") { if s.disposition == "colonne" { s.ong_titres.clear() } s.ong_style.clear() } } s.disposition = d.into(); s.volet = q.2.into(); s.rangs = false; self.volet = true; self.pdef = 0.0; self.x.dispo_vue.clear(); self.bloc_choisi.clear(); self.st.save_settings(); self.montre_act = true; self.sale = true; self.refait(None); self.place() }
    pub fn blocs_remet(&mut self) { if matches!(self.st.set.disposition.as_str(), "bandeau" | "colonne") { self.st.set.ong_style.clear(); self.st.set.ong_titres.clear() } self.st.set.disposition.clear(); self.st.set.blocs.clear(); self.st.set.blocs_seuls = false; self.bloc_choisi.clear(); self.st.save_settings(); self.montre_act = true; self.sale = true; self.refait(None); self.place() }
    /// Takes the groups of buttons apart, each button staying where it is, or puts them together again.
    pub fn blocs_seuls(&mut self) { self.st.set.disposition.clear(); let on = !self.st.set.blocs_seuls; let (l, h) = self.taille(); let v: Vec<(String, Rect, f32)> = self.scene.boutons.clone(); let b = &mut self.st.set.blocs; b.retain(|n, _| !n.starts_with("b:") && !GROUPES.contains(&n.as_str())); if on { for (n, r, s) in v { b.insert(n, Place { x: part(r[0], l - r[2]), y: part(r[1], h - r[3]), s, w: 0.0, h: 0.0, sur: vec![] }); } } self.st.set.blocs_seuls = on; self.bloc_choisi.clear(); self.st.save_settings(); self.refait(None) }
    /// Puts the chosen element in the middle of the window, across or down.
    pub fn bloc_centre(&mut self, axe: &str) { let nom = self.bloc_choisi.clone(); let Some((r, s)) = self.scene.blocs.iter().find(|b| b.nom == nom).map(|b| (b.r, b.s)) else { return }; let (l, h) = self.taille(); let mut c = r; if axe == "x" { c[0] = (l - r[2]) / 2.0 } else { c[1] = (h - r[3]) / 2.0 } self.st.set.disposition.clear(); let q = self.st.set.blocs.entry(nom.clone()).or_insert(Place { x: part(r[0], l - r[2]), y: part(r[1], h - r[3]), s, w: 0.0, h: 0.0, sur: vec![] }); if axe == "x" { q.x = 0.5 } else { q.y = 0.5 } self.bloc_couvre(&nom, c); self.st.save_settings(); self.refait(None) }
    /// Mouse down on an element that can be moved.
    pub fn bloc_prend(&mut self, z: &Zone, x: f32, y: f32) -> bool { let Some((o, n)) = z.a.split_once('\t').filter(|a| matches!(a.0, "bloc" | "bloc-coin")) else { return false }; let Some((r, s)) = self.scene.blocs.iter().find(|b| b.nom == n).map(|b| (b.r, b.s)) else { return false }; self.bloc_choisi = n.into(); self.guides = [None; 2]; self.bloc_tire = Some(Prise { nom: n.into(), coin: o == "bloc-coin", x, y, r, s }); true }
    /// What an element is laid over when the user lets go of it is on purpose: those stay together, all others make way.
    fn bloc_couvre(&mut self, nom: &str, r: Rect) { let v: Vec<String> = self.scene.places.iter().filter(|o| o.nom != nom && couvre(o.r, r)).map(|o| o.nom.clone()).collect(); for (n, q) in &mut self.st.set.blocs { if n == nom { q.sur = v.clone() } else { q.sur.retain(|s| s != nom) } } }
    /// Mouse released: the element stays there; a plain click on the padlock locks everything again.
    pub fn bloc_lache(&mut self, x: f32, y: f32) { let Some(b) = self.bloc_tire.take() else { return }; let c = self.scene.cadenas; if (x - b.x).abs() + (y - b.y).abs() < 3.0 { if x >= c[0] && y >= c[1] && x < c[0] + c[2] && y < c[1] + c[3] { return self.agence_bascule() } } else if let Some(r) = self.scene.places.iter().find(|o| o.nom == b.nom).map(|o| o.r) { self.bloc_couvre(&b.nom, r) } self.st.save_settings(); self.refait(None) }
    pub fn bloc_va(&mut self, x: f32, y: f32) {
        let Some(b) = self.bloc_tire.clone() else { return }; let (l, h) = self.taille(); let (dx, dy) = (x - b.x, y - b.y); if dx.abs() + dy.abs() < 3.0 && !self.st.set.blocs.contains_key(&b.nom) { return } if dx.abs() + dy.abs() < 3.0 && !self.st.set.disposition.is_empty() { return } self.st.set.disposition.clear(); let mut q = self.st.set.blocs.get(&b.nom).cloned().unwrap_or(Place { x: 0.0, y: 0.0, s: 1.0, w: 0.0, h: 0.0, sur: vec![] }); let mut r = b.r; if !b.coin && GROUPES.contains(&b.nom.as_str()) && self.scene.places.iter().any(|o| o.nom == b.nom && o.autre) { q.w = r[2]; q.h = r[3]; q.s = 1.0 } let vert = !matches!(self.st.set.volet.as_str(), "haut" | "bas");
        if b.coin { match b.nom.as_str() {
            "onglets" => { r[2] = (r[2] + dx).clamp(super::ui::VOLET, 460.0); if vert { if r[2] < 150.0 { r[2] = super::ui::VOLET } else { r[2] = r[2].max(176.0) } self.st.set.volet_l = r[2]; r[3] = (r[3] + dy).clamp(90.0, h); q.h = r[3] } else { r[2] = (b.r[2] + dx).clamp(200.0, l); q.w = r[2] } }
            "adresse" => { r[2] = (r[2] + dx).clamp(200.0, l); q.w = r[2] }
            n if GROUPES.contains(&n) => { q.s = 1.0; q.w = (r[2] + dx).clamp(18.0, l); q.h = (r[3] + dy).clamp(18.0, h); r[2] = q.w; r[3] = q.h }
            _ => { let (w0, h0) = (b.r[2] / b.s, b.r[3] / b.s); let s = ((b.r[2] + dx) / w0).max((b.r[3] + dy) / h0).clamp(0.7, 2.0); q.s = s; r[2] = w0 * s; r[3] = h0 * s } } }
        else { // Free everywhere; Alt lets go of the lines
            let mut g: [Vec<(f32, f32, f32)>; 2] = [vec![((l - r[2]) / 2.0, l / 2.0, 7.0)], vec![((h - r[3]) / 2.0, h / 2.0, 7.0)]]; for o in self.scene.blocs.iter().filter(|o| o.nom != b.nom && !o.nom.starts_with('_')) { for (i, g) in g.iter_mut().enumerate() { let (a, n, m) = (o.r[i], o.r[i + 2], r[i + 2]); g.push((a + (n - m) / 2.0, a + n / 2.0, 3.0)); } }
            let tient = unsafe { GetKeyState(VK_MENU.0 as i32) } < 0; for (i, d) in [dx, dy].into_iter().enumerate() { let v = r[i] + d; let (v, trait_) = if tient { (v, None) } else { aimante(v, &g[i]) }; r[i] = v; self.guides[i] = trait_ } if b.nom == "onglets" && vert && q.h <= 0.0 { q.h = r[3] } }
        r[0] = r[0].clamp(0.0, (l - r[2]).max(0.0)); r[1] = r[1].clamp(0.0, (h - r[3]).max(0.0)); q.x = part(r[0], l - r[2]); q.y = part(r[1], h - r[3]); self.st.set.blocs.insert(b.nom, q); self.refait(None)
    }
}
#[cfg(test)] mod tests { use super::*;
    #[test] fn grilles() { assert_eq!(grille(6, 200.0, 24.0), (6, 24.0)); assert_eq!(grille(6, 24.0, 200.0).0, 1); assert_eq!(grille(6, 60.0, 90.0), (2, 26.0)); assert_eq!(grille(4, 400.0, 400.0), (2, 56.0)) }
    #[test] fn places() { assert_eq!(aimante(10.0, &[(4.0, 50.0, 7.0), (100.0, 1.0, 7.0)]), (4.0, Some(50.0))); assert_eq!(aimante(20.0, &[(4.0, 50.0, 7.0)]), (20.0, None)); assert_eq!(part(50.0, 100.0), 0.5); assert_eq!(part(50.0, 0.0), 0.0); assert_eq!(union([[0.0, 0.0, 10.0, 10.0], [20.0, 5.0, 10.0, 10.0]].into_iter()), Some([0.0, 0.0, 30.0, 15.0])); assert!(croise([0.0, 0.0, 5.0, 5.0], [4.0, 4.0, 5.0, 5.0]) && !croise([0.0, 0.0, 5.0, 5.0], [6.0, 0.0, 5.0, 5.0])) }
    #[test] fn logement() { let f = [(300.0, 40.0, 0.0, 40.0), (40.0, 300.0, 24.0, 300.0)];
        assert_eq!(loge(&f, (0.5, 1.0), (1000.0, 700.0), &[]), (0, [350.0, 660.0, 300.0, 40.0])); // Free: it stays where it was put
        let (i, r) = loge(&f, (0.5, 1.0), (1000.0, 700.0), &[[300.0, 690.0, 400.0, 10.0]]); assert!(i == 0 && !couvre(r, [300.0, 690.0, 400.0, 10.0])); // Taken: it moves aside
        let mur = [[60.0, 0.0, 900.0, 700.0]]; let (i, r) = loge(&f, (0.0, 0.0), (1000.0, 700.0), &mur); assert!(i == 1 && !couvre(r, mur[0])); // No room for a row: a column
        for l in (120..1400).step_by(70) { for h in (120..900).step_by(70) { let (l, h) = (l as f32, h as f32); let r = loge(&f, (0.9, 0.9), (l, h), &[[0.0, 0.0, 60.0, 60.0]]).1; assert!(r[0] >= 0.0 && r[1] >= 0.0 && r[0] + r[2] <= l + 0.1 && r[1] + r[3] <= h + 0.1, "{l} {h} {r:?}") } } }
}
