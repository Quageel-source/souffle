//! Settings, bookmarks, history, session and local storage, on disk.
use serde::{Deserialize, Serialize};
use std::{collections::HashMap, path::PathBuf};

/// Place of an element: shares of the free room (0 to 1), scale, and its own width and height when it has them.
#[derive(Clone, Debug, Serialize, Deserialize)] pub struct Place { pub x: f32, pub y: f32, #[serde(default = "un")] pub s: f32, #[serde(default)] pub w: f32, #[serde(default)] pub h: f32, /// Elements it was laid over on purpose.
    #[serde(default)] pub sur: Vec<String> }
fn un() -> f32 { 1.0 }
#[derive(Serialize, Deserialize, Clone)]
#[serde(default)]
pub struct Settings {
    pub dark: bool,
    pub accent: String,
    pub ton: String,
    pub rev: u32,
    pub volet: String,
    pub volet_l: f32,
    pub volet_h: f32,
    pub rangs: bool,
    /// Look of the tabs. Size: "" comfortable, "compact" or "mini"; titles: "" all, "actif" only the page on screen, "aucun"; width of titles side by side: "etroit", "" or "large".
    pub ong_taille: String,
    /// "" each tab floats by itself, "bandeau" bare icons on one band.
    pub ong_style: String,
    pub ong_titres: String,
    pub ong_large: String,
    pub engine: String,
    pub home: String,
    pub restore: bool,
    pub adblock: bool,
    pub scripts: bool,
    pub live_max: u32,
    pub images: bool,
    pub keep_history: bool,
    pub ram_limit: u64,
    pub sleep_min: u64,
    pub decorations: bool,
    pub zoom: HashMap<String, f32>,
    pub js_off: Vec<String>,
    pub pare_feu: String,
    pub allow: Vec<String>,
    pub block: Vec<String>,
    pub wipe: bool,
    pub langue: String,
    pub insp_cote: String,
    pub maj_auto: bool,
    /// Tidying, all optional: offers to close duplicates; days before a page is set aside (0: never); overview and its order.
    pub doublons: bool,
    pub oubli_jours: u32,
    pub vue: bool,
    pub vue_tri: String,
    /// The video follows you when you change page.
    pub video_auto: bool,
    /// YouTube at 720p at most, lower in a small frame.
    pub video_legere: bool,
    /// Behind the buttons: the page itself, unless "couleur" (color of the page) or "teinte" (Souffle's own).
    pub vides: String,
    /// Elements moved or stretched by hand.
    pub blocs: std::collections::BTreeMap<String, Place>,
    /// What hides on web pages until the mouse comes: "jamais", "onglets" or "tout".
    pub cache: String,
    /// Buttons moved one by one instead of by group.
    pub blocs_seuls: bool,
    /// Ready-made layout in use, until something is moved by hand.
    pub disposition: String,
    /// Endless animations and GIFs stop while another program is in front.
    pub pause: bool,
    /// An assistant may drive a window of its own.
    pub ia: bool,
    pub maj_vue: u64,
    pub anim: bool,
    pub outils: Vec<String>,
    pub cadran: String,
    pub accueilli: bool,
    pub acc_titre: String,
    pub acc_fond: String,
    /// "saisons": colors follow the time of year.
    pub ambiance: String,
    pub acc_tuiles: String,
    pub acc_logo: bool,
    pub acc_favoris: bool,
    pub acc_recents: bool,
    pub acc_recherche: bool,
    pub acc_cadran: bool,
    pub acc_reprendre: bool,
    pub acc_etat: bool,
    pub listes: bool,
    pub listes_vue: u64,
    pub retenir: bool,
    pub mdp_jamais: Vec<String>,
    pub droits_non: Vec<String>,
    pub fav_ouverts: Vec<String>,
    pub extensions: bool,
    pub ext_vue: u64,
}
impl Default for Settings {
    fn default() -> Self {
        Settings {
            dark: false, accent: "#3e547d".into(), ton: "brume".into(), rev: 3, volet: "gauche".into(), volet_l: 236.0, volet_h: 108.0, rangs: false, ong_taille: String::new(), ong_style: String::new(), ong_titres: String::new(), ong_large: String::new(), engine: "duckduckgo".into(), home: "neo://accueil".into(),
            restore: true, adblock: true, scripts: true, live_max: 3, images: true, keep_history: true,
            ram_limit: 450, sleep_min: 2, decorations: false, zoom: HashMap::new(), js_off: vec![], pare_feu: "normal".into(), allow: vec![], block: vec![], wipe: false, langue: "auto".into(), insp_cote: String::new(), maj_auto: true, video_auto: false, video_legere: false, pause: true, ia: false, disposition: String::new(), vides: "dessous".into(), blocs: Default::default(), blocs_seuls: false, cache: "tout".into(), doublons: false, oubli_jours: 0, vue: false, vue_tri: "espace".into(), maj_vue: 0, anim: true, outils: outils_defaut(), cadran: "memoire".into(), accueilli: false, acc_titre: "Où va-t-on ?".into(), acc_fond: "vagues".into(), ambiance: String::new(), acc_tuiles: "moyennes".into(), acc_logo: true, acc_favoris: true, acc_recents: true, acc_recherche: true, acc_cadran: true, acc_reprendre: true, acc_etat: true, listes: true, listes_vue: 0, retenir: true, mdp_jamais: vec![], droits_non: vec![], fav_ouverts: vec![], extensions: false, ext_vue: 0,
        }
    }
}
pub fn outils_defaut() -> Vec<String> { ["new", "private", "home", "downloads", "history", "settings"].map(String::from).to_vec() }
impl Settings {
    /// Address opened instead of the home page: "moteur" follows the chosen search engine.
    pub fn accueil(&self) -> String { if self.home == "moteur" { racine(&self.engine).into() } else { self.home.clone() } }
    /// Home page left as it was: no need to keep it in the session, the next start will open it.
    pub fn est_accueil(&self, u: &str) -> bool {
        let a = self.accueil(); if u == a { return true } let (Ok(a), Ok(u)) = (url::Url::parse(&a), url::Url::parse(u)) else { return false };
        let h = |u: &url::Url| u.host_str().unwrap_or("").trim_start_matches("www.").to_string(); self.home == "moteur" && h(&a) == h(&u) && u.path().len() <= 5 && !u.query_pairs().any(|(k, _)| k == "q" || k == "query" || k == "search")
    }
    pub fn search_url(&self, q: &str) -> String { search_on(&self.engine, q) }
}
pub fn nom_moteur(e: &str) -> &'static str { match e { "brave" => "Brave", "bing" => "Bing", "qwant" => "Qwant", "wikipedia" => "Wikipédia", "google" => "Google", "startpage" => "Startpage", _ => "DuckDuckGo" } }
pub fn racine(e: &str) -> &'static str { match e { "brave" => "https://search.brave.com/", "bing" => "https://www.bing.com/", "qwant" => "https://www.qwant.com/", "wikipedia" => "https://fr.wikipedia.org/", "google" => "https://www.google.com/", "startpage" => "https://www.startpage.com/", _ => "https://duckduckgo.com/" } }
pub fn search_on(engine: &str, q: &str) -> String {
    {
        let q: String = url::form_urlencoded::byte_serialize(q.as_bytes()).collect();
        match engine {
            "brave" => format!("https://search.brave.com/search?q={q}"),
            "bing" => format!("https://www.bing.com/search?q={q}"),
            "qwant" => format!("https://www.qwant.com/?q={q}&t=web"),
            "wikipedia" => format!("https://fr.wikipedia.org/w/index.php?search={q}"),
            "google" => format!("https://www.google.com/search?q={q}"),
            "startpage" => format!("https://www.startpage.com/do/search?q={q}"),
            _ => format!("https://duckduckgo.com/?q={q}"),
        }
    }
}
#[derive(Serialize, Deserialize, Clone)]
pub struct Bookmark { pub url: String, pub title: String, #[serde(default, skip_serializing_if = "String::is_empty")] pub dossier: String }
/// Choice kept for a site: "camera", "micro", "lieu"…
#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
pub struct Droit { pub site: String, pub quoi: String, pub oui: bool }
#[derive(Serialize, Deserialize, Clone, Default, Debug)]
#[serde(default)]
pub struct Extension { pub id: String, pub nom: String, pub version: String, pub dossier: String, pub page: String, pub actif: bool, pub retire: bool,
    /// Store it comes from and its identifier there; small window of its button; settings page; icon; rights accepted.
    pub magasin: String, pub mid: String, pub popup: String, pub options: String, pub icone: String, pub droits: Vec<String>,
    /// Newer version received, put in place at the next start; `attend` if it asks for more rights.
    pub neuve: String, pub attend: bool,
    /// Its button is in the bar.
    pub epingle: bool }
#[derive(Serialize, Deserialize, Clone)]
pub struct Visit { pub url: String, pub title: String, pub t: u64 }
#[derive(Serialize, Deserialize, Clone)]
pub struct SavedTab { pub url: String, pub title: String, pub thread: u64, pub pinned: bool, #[serde(default)] pub espace: u32, /// When it was last looked at. 0: unknown.
    #[serde(default)] pub vu: u64 }
/// Page set aside because it had not been seen for a long time.
#[derive(Serialize, Deserialize, Clone, Default)]
#[serde(default)]
pub struct Oubliee { pub url: String, pub title: String, pub vu: u64 }
/// A space: its own pages, groups and colors. `act`: the page last seen there, while Souffle is open.
#[derive(Serialize, Deserialize, Clone, Default)]
#[serde(default)]
pub struct Espace { pub id: u32, pub nom: String, pub ton: String, pub accent: String, pub ambiance: String, pub fond: String, #[serde(skip)] pub act: u64 }
#[derive(Serialize, Deserialize, Default)]
#[serde(default)]
pub struct Espaces { pub ici: u32, pub liste: Vec<Espace> }
/// What you chose for a tab group: its name, its color (0: none), folded or not (nothing: only the one being read is open).
#[derive(Serialize, Deserialize, Clone, Default)]
#[serde(default)]
pub struct Groupe { pub nom: String, pub teinte: u8, pub ouvert: Option<bool> }

#[derive(Default)]
pub struct Store {
    pub dir: PathBuf,
    pub set: Settings,
    pub marks: Vec<Bookmark>,
    pub hist: Vec<Visit>,
    hist_dirty: bool,
    /// Digest of what each file holds, to write only what changes.
    ecrits: std::cell::RefCell<HashMap<String, u64>>,
}
/// Files whose previous version is kept.
const AVANT: [&str; 2] = ["reglages.json", "favoris.json"];
/// Writes beside, waits until the disk really has it, then puts it in place: after a power cut, the file is either the old one or the new one.
pub fn pose(f: &std::path::Path, b: &[u8]) -> bool { use std::io::Write; let mut n = f.as_os_str().to_owned(); n.push(".tmp"); let n = PathBuf::from(n); let ok = std::fs::File::create(&n).and_then(|mut x| { x.write_all(b)?; x.sync_all() }).is_ok(); ok && std::fs::rename(&n, f).is_ok() }
pub fn now() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}
fn env(k: &str) -> Option<PathBuf> { std::env::var_os(k).filter(|v| !v.is_empty()).map(PathBuf::from) }
pub fn home_dir() -> PathBuf { env("USERPROFILE").or_else(|| env("HOME")).unwrap_or_else(|| ".".into()) }
pub fn download_dir() -> PathBuf {
    let h = home_dir();
    for n in ["Downloads", "Téléchargements"] { if h.join(n).is_dir() { return h.join(n); } }
    let d = h.join("Downloads"); let _ = std::fs::create_dir_all(&d); d
}
/// Pages of several windows as one session: the groups of each keep numbers of their own.
pub fn reunit<'a>(l: impl Iterator<Item = (&'a [SavedTab], &'a HashMap<u64, Groupe>)>) -> (Vec<SavedTab>, HashMap<u64, Groupe>) {
    let (mut v, mut g): (Vec<SavedTab>, HashMap<u64, Groupe>) = Default::default(); let mut base = 0;
    for (p, q) in l { let mut max = base; for t in p { let mut t = t.clone(); t.thread += base; max = max.max(t.thread); v.push(t) } for (f, x) in q { max = max.max(f + base); g.insert(f + base, x.clone()); } base = max + 1 } (v, g)
}
/// Told when a file is written, and when a page is visited: other windows may hold a copy.
pub static ECHO: std::sync::OnceLock<(fn(&str), fn(&Visit))> = std::sync::OnceLock::new();
fn echo(f: &str) { if let Some(e) = ECHO.get() { e.0(f) } }
static PLUME: std::sync::Mutex<()> = std::sync::Mutex::new(());
impl Store {
    pub fn open() -> Self {
        let dir = env("SOUFFLE_PROFIL")
            .or_else(|| env("APPDATA").map(|p| p.join("Souffle")))
            .or_else(|| env("XDG_CONFIG_HOME").map(|p| p.join("souffle")))
            .unwrap_or_else(|| home_dir().join(".config/souffle"));
        let _ = std::fs::create_dir_all(&dir);
        let mut s = Store { dir, ..Default::default() };
        s.set = s.read("reglages.json").unwrap_or_default();
        // First version: orange was the default color, the blue of the logo replaces it once
        if s.read::<serde_json::Value>("reglages.json").is_some_and(|v| v.get("rev").is_none()) && s.set.accent == "#c2571a" { s.set.accent = "#3e547d".into() }
        // Profile older than the first-run tour: already configured
        if s.read::<serde_json::Value>("reglages.json").is_some_and(|v| v.get("accueilli").is_none()) { s.set.accueilli = true }
        if s.set.rev < 2 { s.set.rev = 2; if s.set.sleep_min == 5 { s.set.sleep_min = 2 } } if s.set.rev < 3 { s.set.rev = 3; if s.set.cache == "onglets" { s.set.cache = "tout".into() } }
        s.marks = s.read("favoris.json").unwrap_or_default();
        s.hist = s.read("historique.json").unwrap_or_default();
        let _ = std::fs::remove_file(s.dir.join("icones.json"));
        s
    }
    /// Reads a file; if it is damaged, its previous version when there is one.
    pub fn read<T: serde::de::DeserializeOwned>(&self, f: &str) -> Option<T> {
        let lit = |f: &str| serde_json::from_slice(&crate::sec::open(std::fs::read(self.dir.join(f)).ok()?)?).ok();
        lit(f).or_else(|| if AVANT.contains(&f) { lit(&format!("{f}.avant")) } else { None })
    }
    /// Writes a file, unless its content has not changed since the last time.
    pub fn write<T: Serialize>(&self, f: &str, v: &T) {
        let Ok(b) = serde_json::to_vec(v) else { return }; let e = crate::listes::empreinte(&String::from_utf8_lossy(&b)); let c = self.dir.join(f); if self.ecrits.borrow().get(f) == Some(&e) && c.exists() { return }
        if AVANT.contains(&f) && self.read::<serde_json::Value>(f).is_some() { let _ = std::fs::copy(&c, self.dir.join(format!("{f}.avant"))); }
        let ok = { let _p = PLUME.lock().unwrap_or_else(|e| e.into_inner()); pose(&c, &crate::sec::seal(b)) }; if ok { self.ecrits.borrow_mut().insert(f.into(), e); echo(f) }
    }
    pub fn save_settings(&self) { self.write("reglages.json", &self.set) }
    pub fn save_marks(&self) { self.write("favoris.json", &self.marks) }
    pub fn flush(&mut self) {
        if std::mem::take(&mut self.hist_dirty) { self.write("historique.json", &self.hist) }
    }
    pub fn visit(&mut self, url: &str, title: &str) {
        if !self.set.keep_history || !url.starts_with("http") { return }
        let v = Visit { url: url.into(), title: title.into(), t: now() }; if let Some(e) = ECHO.get() { e.1(&v) } self.note_visite(v); self.hist_dirty = true;
    }
    /// A visit, made here or in another window.
    pub fn note_visite(&mut self, v: Visit) { self.hist.retain(|x| x.url != v.url); self.hist.push(v); if self.hist.len() > 5000 { self.hist.drain(..500); } }
    /// Another window has written this file: what we last wrote there no longer says what it holds.
    pub fn change_ailleurs(&self, f: &str) { self.ecrits.borrow_mut().remove(f.trim_end_matches('!')); if f == "historique!" { self.ecrits.borrow_mut().remove("historique.json"); } }
    pub fn relit_historique(&mut self) { self.hist = self.read("historique.json").unwrap_or_default(); self.hist_dirty = false }
    /// History cut short on purpose: written at once, and the others must not bring back what was removed.
    fn coupe_historique(&mut self) { self.hist_dirty = true; self.flush(); echo("historique!") }
    pub fn oublie(&mut self, u: &str) { self.hist.retain(|v| v.url != u); self.coupe_historique() }
    pub fn range_historique(&mut self) { self.hist.sort_by_key(|h| h.t); let n = self.hist.len().saturating_sub(4000); self.hist.drain(..n); self.coupe_historique() }
    pub fn clear_history(&mut self) { self.hist.clear(); self.coupe_historique() }
    /// Bookmark folders, in alphabetical order, parents included.
    pub fn dossiers(&self) -> Vec<String> { let mut v = std::collections::BTreeSet::new(); for m in &self.marks { let mut c = String::new(); for p in m.dossier.split(crate::import::SEP).filter(|p| !p.is_empty()) { c = crate::import::sous(&c, p); v.insert(c.clone()); } } let mut v: Vec<String> = v.into_iter().collect(); v.sort_by_key(|d| d.to_lowercase()); v }
    pub fn is_marked(&self, url: &str) -> bool { self.marks.iter().any(|b| b.url == url) }
}

#[cfg(test)] mod tests { use super::*; #[test] fn windows_together() {
    let t = |u: &str, f: u64| SavedTab { url: u.into(), title: String::new(), thread: f, pinned: false, espace: 0, vu: 0 }; let g = |n: &str| Groupe { nom: n.into(), ..Default::default() };
    let (a, b) = (vec![t("a", 1), t("b", 7), t("c", 7)], vec![t("d", 7), t("e", 1)]); let (ga, gb) = (HashMap::from([(7, g("un"))]), HashMap::from([(7, g("deux"))]));
    let (v, q) = reunit([(&a[..], &ga), (&[][..], &HashMap::new()), (&b[..], &gb)].into_iter()); let f: Vec<u64> = v.iter().map(|t| t.thread).collect();
    assert_eq!(&f[..3], [1, 7, 7]); assert!(f[3] > 7 && f[4] > 7 && f[3] != f[4]); assert_eq!(q[&7].nom, "un"); assert_eq!(q[&f[3]].nom, "deux"); assert_eq!(q.len(), 2);
    let (v, _) = reunit([(&a[..], &ga)].into_iter()); assert_eq!(v.iter().map(|t| t.thread).collect::<Vec<_>>(), [1, 7, 7]) } #[test] fn accueil_moteur() { let mut s = Settings::default(); assert_eq!(s.accueil(), "neo://accueil"); assert!(!s.est_accueil("https://duckduckgo.com/")); s.home = "moteur".into(); s.engine = "google".into(); assert_eq!(s.accueil(), "https://www.google.com/"); assert!(s.est_accueil("https://www.google.com/?gws_rd=ssl")); assert!(!s.est_accueil("https://www.google.com/search?q=vin")); s.engine = "qwant".into(); assert!(s.est_accueil("https://www.qwant.com/")); assert!(!s.est_accueil("https://www.qwant.com/?q=vin&t=web")); } }
