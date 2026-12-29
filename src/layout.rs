//! Free layout: unlocked, each element of the interface can be dragged anywhere over the page and stretched by its corner.
//! Elements are drawn at their usual place, then moved as a whole: what is seen and what is clicked follow together.
use super::*; use super::ui::{mele, puce_l, Bloc, Scene, Zone, P}; use crate::peint::{Cote::*, Police::*, *}; use crate::store::Place;
/// Start of an element in the scene: drawings, areas to touch, cut-outs.
pub type Marque = (usize, usize, usize);
/// Groups of buttons that can be taken apart.
const GROUPES: [&str; 4] = ["outils", "nav", "actions", "fenetre"];
/// Element being dragged: its name, by its corner or not, where the mouse took it, its place and its scale then.
#[derive(Clone)] pub struct Prise { pub nom: String, coin: bool, x: f32, y: f32, r: Rect, s: f32 }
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
/// Room taken by drawings, as cut by their clips.
fn etendue(d: &[D]) -> Rect { let mut c: Option<Rect> = None; let mut v = vec![]; for d in d { if let D::Coupe(r) = d { c = *r; continue } if let Some(r) = d.etendue() { v.push(match c { None => r, Some(c) => { let (x, y) = (r[0].max(c[0]), r[1].max(c[1])); [x, y, (r[0] + r[2]).min(c[0] + c[2]) - x, (r[1] + r[3]).min(c[1] + c[3]) - y] } }) } } union(v.into_iter()).unwrap_or([0.0; 4]) }
impl App {
    pub fn libre(&self) -> bool { self.agence || !self.st.set.blocs.is_empty() }
    pub fn bloc_l(&self, nom: &str) -> Option<f32> { self.st.set.blocs.get(nom).map(|b| b.w).filter(|w| *w > 0.0) }
    pub fn bloc_h(&self, nom: &str) -> Option<f32> { self.st.set.blocs.get(nom).map(|b| b.h).filter(|h| *h > 0.0) }
    /// One button of a group: an element of its own when they are taken apart, otherwise noted so that the group can be laid out again.
    pub fn bloc_un(&self, p: &mut P, a: &str, m: Marque, r: Rect) { if !self.st.set.blocs_seuls { let f = marque(p); p.s.unites.push((m, f, r)) } else { self.bloc(p, &format!("b:{}", a.replace('\t', "-")), m, Some(r)) } }
    /// Everything drawn since `m` is one element: it goes where it was put. `vrai`: its extent, when it is not simply what it draws.
    pub fn bloc(&self, p: &mut P, nom: &str, m: Marque, vrai: Option<Rect>) {
        if p.s.d.len() == m.0 || self.st.set.blocs_seuls && GROUPES.contains(&nom) { p.s.unites.clear(); return } let vrai = if GROUPES.contains(&nom) { let u = std::mem::take(&mut p.s.unites); self.bloc_range(p, nom, u).or(vrai) } else { vrai }; let Some(b) = vrai.or_else(|| union(p.s.z[m.1..].iter().map(|z| z.r).chain(p.s.creux[m.2..].iter().filter(|c| c[4] == 0.0).map(|c| [c[0], c[1], c[2], c[3]])))) else { return }; let (l, h) = self.taille(); let k = self.k(); let mut s = 1.0; let mut but = b;
        if let Some(q) = self.st.set.blocs.get(nom) { s = q.s.clamp(0.7, 2.0); let (w_, h_) = (b[2] * s, b[3] * s); but = [q.x * (l - w_).max(0.0), q.y * (h - h_).max(0.0), w_, h_] }
        // It glides to its place like something carried by the air, and rests on whole pixels
        let tenu = self.bloc_tire.as_ref().is_some_and(|t| t.nom == nom); if self.libre() { for (i, c) in ["bloc-x", "bloc-y"].into_iter().enumerate() { but[i] = (p.res((c, nom), but[i], but[i], if tenu { 5.0 } else { 1.0 }, but).0 * k).round() / k } } let fin = but;
        if fin != b { let f = |r: Rect| [fin[0] + (r[0] - b[0]) * s, fin[1] + (r[1] - b[1]) * s, r[2] * s, r[3] * s];
            for d in &mut p.s.d[m.0..] { d.place(&f, s) } for z in &mut p.s.z[m.1..] { z.r = f(z.r) } if s != 1.0 { p.s.d.insert(m.0, D::Echelle(s)); p.s.d.push(D::Echelle(1.0)) }
            let Scene { champ, charge, ram, plateau, file, actif, vue, estompe, .. } = &mut p.s; match nom { "adresse" => { *champ = f(*champ); *charge = charge.map(f) } "cadran" => *ram = f(*ram), "onglets" => { *plateau = f(*plateau); *file = f(*file); *actif = f(*actif); *vue *= s; if let Some(e) = estompe { e.0 = f(e.0) } } _ => {} } }
        if GROUPES.contains(&nom) { let v: Vec<_> = p.s.z[m.1..].iter().filter(|z| z.r[2] > 8.0).map(|z| (format!("b:{}", z.a.replace('\t', "-")), z.r, s)).collect(); p.s.boutons.extend(v) }
        if self.agence { let e = 5.0; let r = [fin[0] - e, fin[1] - e, fin[2] + 2.0 * e, fin[3] + 2.0 * e]; let t = p.t; let ray = (r[2].min(r[3]) / 2.0).min(18.0); let ici = tenu || self.bloc_choisi == nom; p.s.d.splice(m.0..m.0, [D::Rond(r, ray, t.ac), D::Rond([r[0] + 1.6, r[1] + 1.6, r[2] - 3.2, r[3] - 3.2], ray - 1.6, mele(t.bg, t.ac, if ici { 0.38 } else { 0.16 }))]);
            let c = [r[0] + r[2] - 14.0, r[1] + r[3] - 14.0, 17.0, 17.0]; p.s.d.push(D::Rond(c, 8.5, t.bg)); p.s.d.push(D::Rond([c[0] + 2.0, c[1] + 2.0, 13.0, 13.0], 6.5, t.ac)); p.s.d.push(D::Trait { p: vec![(c[0] + 6.0, c[1] + 11.0), (c[0] + 11.0, c[1] + 11.0), (c[0] + 11.0, c[1] + 6.0)], l: 1.6, c: t.bg, flou: 0.0 }) }
        self.nappe(p, nom, m, fin, s)
    }
    /// A stretched group is laid out again to fill its frame: a row, a column or a grid, with buttons as large as they can be.
    fn bloc_range(&self, p: &mut P, nom: &str, u: Vec<(Marque, Marque, Rect)>) -> Option<Rect> {
        let q = self.st.set.blocs.get(nom).filter(|q| q.w > 0.0 && q.h > 0.0)?; if u.is_empty() { return None } let (c, n) = grille(u.len(), q.w, q.h); let ra = u.len().div_ceil(c); let pas = n + ECART;
        for (i, (a, z, r)) in u.iter().enumerate().rev() { let (li, co) = (i / c, i % c); let ici = if li + 1 == ra { u.len() - li * c } else { c }; let (x, y) = ((c - ici) as f32 * pas / 2.0 + co as f32 * pas, li as f32 * pas); let s = n / r[2]; let f = |o: Rect| [x + (o[0] - r[0]) * s, y + (o[1] - r[1]) * s, o[2] * s, o[3] * s];
            for d in &mut p.s.d[a.0..z.0] { d.place(&f, s) } for o in &mut p.s.z[a.1..z.1] { o.r = f(o.r) } for o in &mut p.s.creux[a.2..z.2] { let v = f([o[0], o[1], o[2], o[3]]); *o = [v[0], v[1], v[2], v[3], o[4]] } p.s.d.insert(z.0, D::Echelle(1.0)); p.s.d.insert(a.0, D::Echelle(s)) }
        Some([0.0, 0.0, c as f32 * pas - ECART, ra as f32 * pas - ECART])
    }
    /// Hidden until the mouse comes near: which elements do that.
    fn cachable(&self, nom: &str) -> bool { !self.agence && !interne(&self.cur_ref().url) && !nom.starts_with('_') && match self.st.set.cache.as_str() { "jamais" => false, "tout" => !(nom == "adresse" && self.edite != Edite::Non), _ => matches!(nom, "onglets" | "espaces") } }
    /// Shows an element for a while, then lets it go once the mouse has left.
    pub fn eveille(&mut self, nom: &str, duree: i32) { if let Some(v) = self.eveil.iter_mut().find(|v| v.0 == nom) { v.1 = v.1.min(-duree) } else { self.eveil.push((nom.into(), -duree)); self.refait(None) } unsafe { SetTimer(Some(self.h), 10, 200, None); } }
    /// Mouse over the thin edge left by a hidden element.
    pub fn eveil_touche(&mut self, x: f32, y: f32) { if let Some(n) = self.scene.blocs.iter().find(|b| b.nom.starts_with("_bord-") && x >= b.r[0] && y >= b.r[1] && x < b.r[0] + b.r[2] && y < b.r[1] + b.r[3]).map(|b| b.nom[6..].to_string()) { self.eveille(&n, 0) } }
    /// Five times a second while something is shown: is the mouse still there?
    pub fn eveil_tic(&mut self) {
        let k = self.k(); let mut p = POINT::default(); unsafe { let _ = GetCursorPos(&mut p); let _ = ScreenToClient(self.h, &mut p); } let (x, y) = (p.x as f32 / k, p.y as f32 / k); let tenu = self.pan.is_some() || self.tire.is_some() || self.glisse || self.agence; let mut v = std::mem::take(&mut self.eveil); let n = v.len();
        v.retain_mut(|(nom, t)| { let la = self.scene.blocs.iter().any(|b| b.nom == *nom && croise(b.r, [x - 26.0, y - 26.0, 52.0, 52.0])); *t = if (tenu || la) && *t >= 0 { 0 } else { *t + 1 }; *t < 4 }); let change = v.len() != n; self.eveil = v; if self.eveil.is_empty() { unsafe { let _ = KillTimer(Some(self.h), 10); } } if change { self.refait(None) }
    }
    /// Over a page, what was drawn since `m` leaves the window and becomes a transparent sheet of its own.
    fn nappe(&self, p: &mut P, nom: &str, m: Marque, r: Rect, s: f32) {
        let mut op = 1.0; if self.cachable(nom) { let la = self.eveil.iter().any(|e| e.0 == nom); let but = if la { 1.0 } else { 0.0 }; op = p.res(("voit", nom), but, but, 0.55, r).0.clamp(0.0, 1.0); let (l, h) = self.taille(); let k = self.k();
            // It leaves towards the closest side of the window, and only a thin edge stays there
            let ec = [r[0], r[1], l - r[0] - r[2], h - r[1] - r[3]]; let (i, d) = ec.iter().copied().enumerate().min_by(|a, b| a.1.total_cmp(&b.1)).unwrap(); let (dx, dy) = [(-1.0, 0.0), (0.0, -1.0), (1.0, 0.0), (0.0, 1.0)][i]; let g = 30.0 * (1.0 - op); let (dx, dy) = ((dx * g * k).round() / k, (dy * g * k).round() / k); if g > 0.0 { let f = |r: Rect| [r[0] + dx, r[1] + dy, r[2], r[3]]; for d in &mut p.s.d[m.0..] { d.place(&f, 1.0) } if let Some(e) = &mut p.s.estompe { if nom == "onglets" { e.0 = f(e.0) } } }
            if op < 0.5 { p.s.z.truncate(m.1) } if !la { let fin = 7.0; let b = if d > 40.0 { [r[0] + r[2] / 2.0 - 22.0, r[1] + r[3] / 2.0 - 5.0, 44.0, 10.0] } else { match i { 0 => [0.0, r[1], fin, r[3]], 1 => [r[0], 0.0, r[2], fin], 2 => [l - fin, r[1], fin, r[3]], _ => [r[0], h - fin, r[2], fin] } }; let t = p.t; let ray = b[2].min(b[3]) / 2.0; p.s.blocs.push(Bloc { nom: format!("_bord-{nom}"), r: b, s: 1.0, d: vec![D::Rond(b, ray, mele(t.bg, t.ac, 0.7))], etendue: b, estompe: None, op: 0.32 * (1.0 - op) }) } }
        let mut d = vec![]; let mut e = r; if p.s.vole { d = p.s.d.drain(m.0..).collect(); p.s.creux.truncate(m.2); e = etendue(&d); let z: Vec<Zone> = p.s.z.drain(m.1..).collect(); p.s.z_haut.extend(z) } let estompe = if nom == "onglets" { p.s.estompe.take() } else { None }; p.s.blocs.push(Bloc { nom: nom.into(), r, s, d, etendue: e, estompe, op })
    }
    /// Unlocked: every element shows its frame and its corner, and nothing else answers the mouse.
    pub fn agence_dessine(&self, p: &mut P) {
        if !self.agence { return } let t = p.t; let (l, h) = self.taille(); p.s.z.clear(); p.s.z_haut.clear(); let v: Vec<(String, Rect)> = p.s.blocs.iter().map(|b| (b.nom.clone(), b.r)).collect(); for (nom, r) in &v { p.zone([r[0] - 5.0, r[1] - 5.0, r[2] + 10.0, r[3] + 10.0], format!("bloc\t{nom}"), 0, "") } for (nom, r) in &v { let c = (r[2].min(r[3]) * 0.4).clamp(5.0, 11.0); p.zone([r[0] + r[2] - c, r[1] + r[3] - c, c + 10.0, c + 10.0], format!("bloc-coin\t{nom}"), 0, "") }
        // Lines it settles on, shown while dragging; the middle of the window is always there as a landmark
        if self.bloc_tire.as_ref().is_some_and(|b| !b.coin) { for (n, x, nom) in [(0, true, "_axe-x"), (1, false, "_axe-y")] { let g = self.guides[n]; let m = marque(p); let (c, e) = if g.is_some() { (t.ac, 2.0) } else { (mele(t.bg, t.mu, 0.6), 1.0) }; let v = g.unwrap_or(if x { l / 2.0 } else { h / 2.0 }); let r = if x { [v - e / 2.0, 0.0, e, h] } else { [0.0, v - e / 2.0, l, e] }; p.s.d.push(D::Rond(r, e / 2.0, c)); self.nappe(p, nom, m, r, 1.0) } return }
        // What can be done, away from the chosen element
        let choisi = v.iter().find(|b| b.0 == self.bloc_choisi).map(|b| b.1); let mut puces: Vec<(&str, &str, bool)> = vec![]; if choisi.is_some() { puces.extend([("Centrer en largeur", "blocs-centre\tx", false), ("Centrer en hauteur", "blocs-centre\ty", false)]) } puces.extend([("Un par un", "blocs-seuls", self.st.set.blocs_seuls), ("Remettre en place", "blocs-remet", false), ("Terminé", "agencer", true)]);
        let dit = "Fais glisser les éléments, étire-les par leur coin"; let ll = (l - 40.0).clamp(200.0, 760.0); let mut rangs: Vec<Vec<usize>> = vec![vec![]]; let mut x = 0.0; let mut large = (p.m)(dit, Texte).min(ll - 30.0); for (i, q) in puces.iter().enumerate() { let w = puce_l(p, q.0) + 8.0; if x + w > ll - 30.0 && x > 0.0 { rangs.push(vec![]); x = 0.0 } rangs.last_mut().unwrap().push(i); x += w; large = large.max(x - 8.0) }
        let (w_, h_) = (large + 36.0, 46.0 + rangs.len() as f32 * 42.0); let x0 = ((l - w_) / 2.0).round(); let y0 = [0.36, 0.7, 0.1].map(|y| (y * (h - h_)).round()).into_iter().find(|y| choisi.is_none_or(|c| !croise([x0, *y, w_, h_], [c[0] - 12.0, c[1] - 12.0, c[2] + 24.0, c[3] + 24.0]))).unwrap_or(0.36 * (h - h_)); let m = marque(p); let r = [x0, y0, w_, h_];
        p.galbe(r, 24.0, 6.0); p.zone(r, "ui:rien", 0, ""); p.txt([x0 + 18.0, y0 + 10.0, w_ - 36.0, 26.0], dit, Texte, t.mu, C); for (n, g) in rangs.iter().enumerate() { let tot: f32 = g.iter().map(|i| puce_l(p, puces[*i].0) + 8.0).sum::<f32>() - 8.0; let mut x = x0 + (w_ - tot) / 2.0; for i in g { let q = puces[*i]; x += p.puce(x, y0 + 42.0 + n as f32 * 42.0, q.0, q.1, q.2) + 8.0 } } self.nappe(p, "_aide", m, r, 1.0); let haut = std::mem::take(&mut p.s.z_haut); p.s.z.extend(haut)
    }
    pub fn agence_bascule(&mut self) { self.agence ^= true; self.bloc_tire = None; self.bloc_choisi.clear(); self.ferme_pan(); self.ferme_champ(); if !self.agence { self.st.save_settings() } self.sale = true; self.refait(None); self.place() }
    pub fn blocs_remet(&mut self) { self.st.set.blocs.clear(); self.st.set.blocs_seuls = false; self.bloc_choisi.clear(); self.st.save_settings(); self.montre_act = true; self.sale = true; self.refait(None); self.place() }
    /// Takes the groups of buttons apart, each button staying where it is, or puts them together again.
    pub fn blocs_seuls(&mut self) { let on = !self.st.set.blocs_seuls; let (l, h) = self.taille(); let v: Vec<(String, Rect, f32)> = self.scene.boutons.clone(); let b = &mut self.st.set.blocs; b.retain(|n, _| !n.starts_with("b:") && !GROUPES.contains(&n.as_str())); if on { for (n, r, s) in v { b.insert(n, Place { x: part(r[0], l - r[2]), y: part(r[1], h - r[3]), s, w: 0.0, h: 0.0 }); } } self.st.set.blocs_seuls = on; self.bloc_choisi.clear(); self.st.save_settings(); self.refait(None) }
    /// Puts the chosen element in the middle of the window, across or down.
    pub fn bloc_centre(&mut self, axe: &str) { let nom = self.bloc_choisi.clone(); let Some((r, s)) = self.scene.blocs.iter().find(|b| b.nom == nom).map(|b| (b.r, b.s)) else { return }; let (l, h) = self.taille(); let q = self.st.set.blocs.entry(nom).or_insert(Place { x: part(r[0], l - r[2]), y: part(r[1], h - r[3]), s, w: 0.0, h: 0.0 }); if axe == "x" { q.x = 0.5 } else { q.y = 0.5 } self.st.save_settings(); self.refait(None) }
    /// Mouse down on an element that can be moved.
    pub fn bloc_prend(&mut self, z: &Zone, x: f32, y: f32) -> bool { let Some((o, n)) = z.a.split_once('\t').filter(|a| matches!(a.0, "bloc" | "bloc-coin")) else { return false }; let Some((r, s)) = self.scene.blocs.iter().find(|b| b.nom == n).map(|b| (b.r, b.s)) else { return false }; self.bloc_choisi = n.into(); self.guides = [None; 2]; self.bloc_tire = Some(Prise { nom: n.into(), coin: o == "bloc-coin", x, y, r, s }); true }
    pub fn bloc_va(&mut self, x: f32, y: f32) {
        let Some(b) = self.bloc_tire.clone() else { return }; let (l, h) = self.taille(); let (dx, dy) = (x - b.x, y - b.y); if dx.abs() + dy.abs() < 3.0 && !self.st.set.blocs.contains_key(&b.nom) { return } let mut q = self.st.set.blocs.get(&b.nom).cloned().unwrap_or(Place { x: 0.0, y: 0.0, s: 1.0, w: 0.0, h: 0.0 }); let mut r = b.r; let vert = !matches!(self.st.set.volet.as_str(), "haut" | "bas");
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
}
