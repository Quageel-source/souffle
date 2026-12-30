//! Several windows in one program. Each lives on its own thread, with its own pages; the engine, the files and the protections are shared. They only talk through the mailboxes kept here: no window ever touches the state of another.
use super::*;
use std::sync::{Condvar, Mutex, MutexGuard};

/// The first window keeps the session; the others are lighter; an app window shows one site, without tabs or address.
#[derive(Clone, Copy, PartialEq, Debug)] pub enum Genre { Premiere, Autre, App }
/// What a window tells the others.
#[derive(Clone)] pub enum Mot { /// A file was written by another window.
    Relire(String), Visite(Visit), Quarantaine(String, &'static str, String), Libere(String), /// The blocking lists are about to be replaced: let go of them; then: they are there.
    Lache, Listes, /// Pages of a window that was closed.
    Fermees(Vec<SavedTab>), Ordre(String), Lien(String), Interne(String), /// Whoever holds the engine clears cookies, storage and cache.
    Efface, Devant, Fin }
struct Fiche { n: u32, h: isize, genre: Genre, pages: Vec<SavedTab>, groupes: HashMap<u64, Groupe>, mots: VecDeque<Mot> }
struct Etat { l: Vec<Fiche>, n: u32, vivantes: usize, quitte: bool, quarantaine: Vec<(String, &'static str, String)>, /// Windows using the engine, and what it was started with: the same is required of all.
    moteurs: usize, reglage: (bool, String) }
static ETAT: Mutex<Etat> = Mutex::new(Etat { l: vec![], n: 0, vivantes: 0, quitte: false, quarantaine: vec![], moteurs: 0, reglage: (false, String::new()) }); static FINI: Condvar = Condvar::new();
fn etat() -> MutexGuard<'static, Etat> { ETAT.lock().unwrap_or_else(|e| e.into_inner()) }
fn sonne(h: isize) { unsafe { let _ = PostMessageW(Some(HWND(h as _)), COURRIER, WPARAM(0), LPARAM(0)); } }

/// Counts a window in for as long as it lives, whatever happens to it.
pub struct Presence; impl Presence { pub fn neuve() -> Presence { etat().vivantes += 1; Presence } } impl Drop for Presence { fn drop(&mut self) { etat().vivantes -= 1; FINI.notify_all() } }
/// Waits until every window is gone.
pub fn attend() { let mut e = etat(); while e.vivantes > 0 { e = FINI.wait(e).unwrap_or_else(|e| e.into_inner()) } }
pub fn ouvre(genre: Genre, lien: Option<String>, mots: Vec<Mot>) { let p = Presence::neuve(); std::thread::spawn(move || { let _p = p; super::vit(genre, lien, mots) }); }

/// A window is there. The first one gets back the pages of windows closed since the start.
pub fn entre(h: HWND, genre: Genre, mots: Vec<Mot>) -> Option<(Vec<SavedTab>, HashMap<u64, Groupe>)> {
    let mut e = etat(); let mut rendu = None; if genre == Genre::Premiere { let v: Vec<Fiche> = { let (a, b) = std::mem::take(&mut e.l).into_iter().partition(|f| f.h == 0); e.l = b; a }; if !v.is_empty() { rendu = Some(store::reunit(v.iter().map(|f| (&f.pages[..], &f.groupes)))) } }
    let n = e.n; e.n += 1; e.l.push(Fiche { n, h: h.0 as isize, genre, pages: vec![], groupes: HashMap::new(), mots: mots.into() }); rendu
}
/// A window leaves. `garde`: its pages stay in the session.
pub fn sort(h: HWND, garde: bool) { let mut e = etat(); let h = h.0 as isize; if garde { for f in e.l.iter_mut().filter(|f| f.h == h) { f.h = 0; f.mots.clear() } } else { e.l.retain(|f| f.h != h) } }
/// Pages of all windows, once those of this one are noted.
pub fn seance(h: HWND, pages: Vec<SavedTab>, groupes: HashMap<u64, Groupe>) -> (Vec<SavedTab>, HashMap<u64, Groupe>) {
    let mut e = etat(); if let Some(f) = e.l.iter_mut().find(|f| f.h == h.0 as isize) { f.pages = pages; f.groupes = groupes } let mut l: Vec<&Fiche> = e.l.iter().filter(|f| f.genre != Genre::App).collect(); l.sort_by_key(|f| (f.genre != Genre::Premiere, f.n)); store::reunit(l.iter().map(|f| (&f.pages[..], &f.groupes)))
}
/// Is no other window open? `pleine`: leaving app windows aside.
pub fn seule(h: HWND, pleine: bool) -> bool { !etat().l.iter().any(|f| f.h != 0 && f.h != h.0 as isize && !(pleine && f.genre == Genre::App)) }
/// Does this window do the work that is done once for all? `pleine`: work that needs the full interface.
pub fn mene(h: HWND, pleine: bool) -> bool { etat().l.iter().find(|f| f.h != 0 && !(pleine && f.genre == Genre::App)).is_some_and(|f| f.h == h.0 as isize) }
pub fn rang(h: HWND) -> u32 { etat().l.iter().find(|f| f.h == h.0 as isize).map_or(0, |f| f.n) }
pub fn quitte() -> bool { etat().quitte }
/// Wakes every window; false if there is none.
pub fn sonne_tout() -> bool { let e = etat(); for f in e.l.iter().filter(|f| f.h != 0) { sonne(f.h) } e.l.iter().any(|f| f.h != 0) || e.vivantes > 0 }
/// Closes every window; their pages come back at the next start.
pub fn quitte_tout() { let mut e = etat(); e.quitte = true; for f in e.l.iter_mut().filter(|f| f.h != 0) { f.mots.push_back(Mot::Fin); sonne(f.h) } }

pub fn dit(h: HWND, m: Mot) {
    let mut e = etat(); match &m { Mot::Quarantaine(s, w, d) if !e.quarantaine.iter().any(|q| q.0 == *s) => { let q = (s.clone(), *w, d.clone()); e.quarantaine.push(q) } Mot::Libere(s) => e.quarantaine.retain(|q| q.0 != *s), _ => {} }
    for f in e.l.iter_mut().filter(|f| f.h != 0 && f.h != h.0 as isize) { f.mots.push_back(m.clone()); sonne(f.h) }
}
pub fn releve(h: HWND) -> VecDeque<Mot> { etat().l.iter_mut().find(|f| f.h == h.0 as isize).map(|f| std::mem::take(&mut f.mots)).unwrap_or_default() }
pub fn quarantaine() -> Vec<(String, &'static str, String)> { etat().quarantaine.clone() }
/// Something only a full window can do: the first one takes it, and opens if there is none.
pub fn pleine(m: Mot) { if ia::ici() { return } { let mut e = etat(); if let Some(f) = { let i = e.l.iter().position(|f| f.h != 0 && f.genre == Genre::Premiere).or(e.l.iter().position(|f| f.h != 0 && f.genre == Genre::Autre)); i.map(|i| &mut e.l[i]) } { f.mots.push_back(m); f.mots.push_back(Mot::Devant); return sonne(f.h) } } ouvre(Genre::Premiere, None, vec![m]) }

/// The engine is one for all: a second window starts it with the settings of the first.
pub fn reglage(ext: bool, langue: &str) -> (bool, String) { let mut e = etat(); if e.moteurs == 0 { e.reglage = (ext, langue.into()) } e.reglage.clone() }
pub fn moteur(pris: bool) { let mut e = etat(); e.moteurs = if pris { e.moteurs + 1 } else { e.moteurs.saturating_sub(1) } }
pub fn moteur_la() -> bool { etat().moteurs > 0 }

/// What the command line, or another Souffle, asks for.
pub fn recoit(c: crate::lien::Commande) { use crate::lien::Commande::*; match c { Devant => { let l = etat().l.iter().any(|f| f.h != 0 && f.genre == Genre::Premiere); if l { pleine(Mot::Devant) } else { ouvre(Genre::Premiere, None, vec![]) } } Lien(u) => pleine(Mot::Lien(u)), Fenetre(u) => { let g = if etat().l.iter().any(|f| f.h != 0 && f.genre == Genre::Premiere) { Genre::Autre } else { Genre::Premiere }; match (g, u) { (Genre::Premiere, Some(u)) => ouvre(g, None, vec![Mot::Lien(u)]), (g, u) => ouvre(g, u, vec![]) } } App(u) => ouvre(Genre::App, Some(u), vec![]) } }

/// Name of a file as the others must hear it; nothing for the files that belong to one window.
pub fn ecrit(f: &str) { if matches!(f, "reglages.json" | "favoris.json" | "historique.json" | "historique!" | "droits.json" | "extensions.json" | "oubliees.json" | "cles.json") { dit(HWND(HWND_P.get() as _), Mot::Relire(f.into())) } }
pub fn visite(v: &Visit) { dit(HWND(HWND_P.get() as _), Mot::Visite(v.clone())) }

/// Height of the strip above an app.
pub const HAUT: f32 = 38.0;
impl App {
    pub fn app(&self) -> bool { self.genre == Genre::App }
    /// Height of what stands above the page: the strip, and what an AI asks the user.
    pub fn app_haut(&self) -> f32 { HAUT + if self.ia_question().is_some() { 52.0 } else { 0.0 } }
    /// Outside the site of the app, or not encrypted: its address must then be seen.
    pub fn app_ailleurs(&self) -> Option<(String, bool)> { let u = &self.cur_ref().url; if interne(u) { return None } let x = Url::parse(u).ok()?; let h = parefeu::hote(&x); let sur = x.scheme() == "https" && !self.pf.borrow().faux.contains(&hote(u)) || parefeu::local(&x); (!sur || parefeu::site(&x) != self.app_site).then_some((h, sur)) }
    /// Orders that make no sense without tabs or panel.
    pub fn app_refuse(&self, o: &str) -> bool { matches!(o, "home" | "side" | "agencer" | "cote" | "epingle" | "pin" | "set-home" | "boutons" | "reopen" | "onglets" | "doublons") || o.starts_with("espace") || o.starts_with("bloc") }
    pub fn app_menu(&mut self) {
        let o = self.cur(); let (web, u) = (!interne(&o.url), o.url.clone()); let e = ui::ent; let mut l = vec![e("reload", "Recharger", "F5", "reload")]; if web { l.extend([e("find-open", "Rechercher dans la page", "Ctrl+F", "loupe"), e("zoom+", "Zoom avant", "Ctrl++", "plus"), e("zoom-", "Zoom arrière", "Ctrl+-", "minus"), e("print", "Imprimer", "Ctrl+P", "print"), e("fullscreen", "Plein écran", "F11", "full"), e("traduire", "Traduire la page, ou revenir à l’original", "", "langue"), e("copy-url", "Copier l’adresse", "", "dup"), e("", "", "", "")]); if u.starts_with("http") { l.push(e(&format!("souffle\t{u}"), "Ouvrir dans Souffle", "", "globe")) } }
        l.extend([e("downloads", "Téléchargements", "Ctrl+J", "down"), e("shield", "Pare-feu", "", "shield"), e("settings", "Réglages", "", "gear")]); let x = self.taille().0 - 380.0; self.ouvre_pan(Pan::Liste(l), x.max(8.0), HAUT + 4.0)
    }
    pub fn courrier(&mut self) { for m in releve(self.h) { self.sale = true; match m {
        Mot::Relire(f) => self.relit(&f), Mot::Visite(v) => self.st.note_visite(v), Mot::Quarantaine(s, w, d) => self.pf.borrow_mut().isole(&s, w, &d), Mot::Libere(s) => self.pf.borrow_mut().libere(&s),
        Mot::Lache => self.pf.borrow_mut().listes = None, Mot::Listes => self.listes_charge(), Mot::Fermees(v) => self.fermes.extend(v), Mot::Ordre(o) => self.ordre(&o), Mot::Lien(u) => self.plus(plus::Ev::Lien(u)), Mot::Interne(u) => self.page_interne(&u), Mot::Efface => if self.env.is_some() { self.efface() }, Mot::Devant => self.devant(), Mot::Fin => envoie(Msg::Fin) } } }
    pub fn devant(&self) { unsafe { if IsIconic(self.h).as_bool() { let _ = ShowWindow(self.h, SW_RESTORE); } let _ = SetForegroundWindow(self.h); } }
    fn relit(&mut self, f: &str) { self.st.change_ailleurs(f); match f {
        "reglages.json" => if let Some(s) = self.st.read::<Settings>(f) { self.st.set = s; self.x.dispo_vue.clear(); langue::choisit(&self.st.set.langue); self.pf.borrow_mut().regle(&self.st.set); self.teinte(); self.montre_act = true; self.refait(None); self.place() },
        "favoris.json" => if let Some(v) = self.st.read(f) { self.st.marks = v }, "historique!" => self.st.relit_historique(), "droits.json" => if let Some(v) = self.st.read(f) { self.x.droits = v }, "extensions.json" => if let Some(v) = self.st.read(f) { self.x.ext = v }, "oubliees.json" => if let Some(v) = self.st.read(f) { self.oubliees = v }, "cles.json" => if let Some(v) = self.st.read::<Vec<String>>(f) { self.cles = v.into_iter().collect() }, _ => {} } }
    /// Where this window goes: the first one where it was, an app where that app was, another one a step away from the last.
    pub fn place_lue(&self) -> Option<[i32; 5]> { match self.genre { Genre::Premiere => self.st.read("fenetre.json"), Genre::App => self.st.read::<HashMap<String, [i32; 5]>>("apps.json")?.remove(&self.app_site), Genre::Autre => { let h = etat().l.iter().rev().find(|f| f.h != 0 && f.h != self.h.0 as isize && f.genre != Genre::App).map(|f| f.h)?; let mut p = WINDOWPLACEMENT { length: size_of::<WINDOWPLACEMENT>() as u32, ..Default::default() }; unsafe { GetWindowPlacement(HWND(h as _), &mut p).ok()?; } let (r, d) = (p.rcNormalPosition, (34.0 * self.k()) as i32); Some([r.left + d, r.top + d, r.right - r.left, r.bottom - r.top, 0]) } } }
    pub fn place_garde(&self) { let mut p = WINDOWPLACEMENT { length: size_of::<WINDOWPLACEMENT>() as u32, ..Default::default() }; if unsafe { GetWindowPlacement(self.h, &mut p) }.is_err() { return } let r = p.rcNormalPosition; let q = [r.left, r.top, r.right - r.left, r.bottom - r.top, unsafe { IsZoomed(self.h) }.as_bool() as i32]; match self.genre { Genre::Premiere => self.st.write("fenetre.json", &q), Genre::App => { let mut m = self.st.read::<HashMap<String, [i32; 5]>>("apps.json").unwrap_or_default(); if m.len() > 60 { m.clear() } m.insert(self.app_site.clone(), q); self.st.write("apps.json", &m) } Genre::Autre => {} } }
    /// An app has its own button in the taskbar; pinned there, it opens the app again.
    pub fn app_barre(&self, u: &str) { use windows::Win32::{Foundation::PROPERTYKEY, System::Com::StructuredStorage::PROPVARIANT, UI::Shell::PropertiesSystem::{IPropertyStore, SHGetPropertyStoreForWindow}}; let Ok(exe) = std::env::current_exe() else { return }; let e = exe.to_string_lossy().into_owned(); let nom: String = self.app_site.chars().filter(|c| c.is_ascii_alphanumeric() || *c == '.').take(80).collect(); unsafe { let Ok(s) = SHGetPropertyStoreForWindow::<IPropertyStore>(self.h) else { return }; let k = |pid| PROPERTYKEY { fmtid: GUID::from_u128(0x9f4c2855_9f79_4b39_a8d0_e1d42de1d5f3), pid }; for (i, v) in [(2, format!("\"{e}\" --app={u}")), (4, self.app_site.clone()), (3, format!("{e},0")), (5, format!("Souffle.App.{nom}"))] { let _ = s.SetValue(&k(i), &PROPVARIANT::from(v.as_str())); } } }
    /// The icon of the site becomes that of its window.
    pub fn app_icone(&self, png: &[u8]) { unsafe { if let Ok(i) = CreateIconFromResourceEx(png, true, 0x0003_0000, 0, 0, LR_DEFAULTCOLOR) { for g in [0usize, 1] { let v = SendMessageW(self.h, WM_SETICON, Some(WPARAM(g)), Some(LPARAM(i.0 as isize))); if g == 0 && v.0 != 0 { let _ = DestroyIcon(HICON(v.0 as _)); } } } } }
}
