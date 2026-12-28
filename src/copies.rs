//! Safety copies of the open pages: a power cut, a damaged file or a wrong click must never cost a hundred tabs.
//! They stay on this PC, encrypted like the rest, and disappear if you asked for everything to be erased on exit.
use super::*;
/// One copy: the pages, the groups and the spaces at a given time.
#[derive(serde::Serialize, serde::Deserialize, Default)] #[serde(default)] struct Copie { t: u64, pages: Vec<SavedTab>, groupes: HashMap<u64, Groupe>, espaces: Vec<Espace> }
/// Copies to delete among these dates, newest first: the last six stay, then one a day for a week.
fn en_trop(v: &[u64], ici: u64) -> Vec<u64> { let mut jours = std::collections::HashSet::new(); v.iter().enumerate().filter(|(k, t)| { let neuf = jours.insert(**t / 86400); *k >= 6 && !(neuf && ici.saturating_sub(**t) < 7 * 86400) }).map(|x| *x.1).collect() }
impl App {
    fn copies_dir(&self) -> std::path::PathBuf { self.st.dir.join("copies") }
    /// Dates of the copies, newest first.
    fn copies_dates(&self) -> Vec<u64> { let mut v: Vec<u64> = std::fs::read_dir(self.copies_dir()).into_iter().flatten().flatten().filter_map(|f| f.file_name().to_str()?.strip_suffix(".json")?.parse().ok()).collect(); v.sort_by(|a, b| b.cmp(a)); v }
    fn copie_lit(&self, t: u64) -> Option<Copie> { self.st.read(&format!("copies/{t}.json")) }
    pub fn copies_efface(&mut self) { let _ = std::fs::remove_dir_all(self.copies_dir()); self.copie_vue = u64::MAX }
    /// Pages of the last session. If its file is missing or unreadable, those of the newest readable copy.
    pub fn copie_ouvre(&mut self) -> Vec<SavedTab> {
        if let Some(v) = self.st.read::<Vec<SavedTab>>("session.json") { let g = self.st.read("groupes.json").unwrap_or_default(); self.copie_garde(v.clone(), g, true); return v }
        for t in self.copies_dates() { let Some(c) = self.copie_lit(t).filter(|c| !c.pages.is_empty()) else { continue }; self.groupes = c.groupes; if self.esps.is_empty() && !c.espaces.is_empty() { self.esp = c.espaces[0].id; self.esps = c.espaces } envoie(Msg::Dire(if c.pages.len() == 1 { "1 page retrouvée dans une copie".to_string() } else { format!("{} pages retrouvées dans une copie", c.pages.len()) })); return c.pages } vec![]
    }
    /// Writes a copy at startup, before closing many pages, and every two hours if something changed.
    pub fn copie_garde(&mut self, pages: Vec<SavedTab>, groupes: HashMap<u64, Groupe>, force: bool) {
        let t = store::now(); if pages.is_empty() || self.st.set.wipe || self.copie_vue == u64::MAX || !force && t.saturating_sub(self.copie_vue) < 7200 { return } self.copie_vue = t; let cle = |p: &[SavedTab]| p.iter().map(|x| (x.url.clone(), x.thread, x.espace)).collect::<Vec<_>>(); let d = self.copies_dates(); if d.first().and_then(|t| self.copie_lit(*t)).is_some_and(|c| cle(&c.pages) == cle(&pages)) { return }
        let _ = std::fs::create_dir_all(self.copies_dir()); let c = Copie { t, pages, groupes, espaces: self.esps.clone() }; self.st.write(&format!("copies/{t}.json"), &c); for t in en_trop(&self.copies_dates(), t) { let _ = std::fs::remove_file(self.copies_dir().join(format!("{t}.json"))); }
    }
    /// Right before several pages are closed at once.
    pub fn copie_avant(&mut self) { if self.copie_vue != u64::MAX { self.copie_vue = 0 } self.garde_session() }
    pub fn copies_liste(&mut self) { self.copies = self.copies_dates().into_iter().filter_map(|t| Some((t, self.copie_lit(t)?.pages.len()))).collect() }
    /// Brings back the pages of a copy that are no longer open. Nothing is closed.
    pub fn copie_reprend(&mut self, t: u64) {
        let Some(c) = self.copie_lit(t) else { return self.dire("Cette copie est illisible") }; let mut fils: HashMap<u64, u64> = HashMap::new(); let mut k = 0;
        for s in &c.pages { if let Some(o) = self.ong.iter().find(|o| o.url == s.url) { fils.entry(s.thread).or_insert(o.fil); } }
        for s in c.pages { if self.ong.iter().any(|o| o.url == s.url) || self.ong.len() >= 500 { continue } let e = self.esp_valide(s.espace); let i = self.ajoute(&s.url, None, false); let f = *fils.entry(s.thread).or_insert(i); if f == i && let Some(g) = c.groupes.get(&s.thread) { self.groupes.insert(i, g.clone()); } let e = self.ong.iter().find(|o| o.fil == f && o.id != i).map_or(e, |o| o.esp); if let Some(o) = self.t(i) { o.fil = f; o.esp = e; o.ep = s.pinned; if s.vu > 0 { o.date = s.vu } if !s.title.is_empty() { o.titre = s.title } } k += 1 }
        self.dire(&match k { 0 => "Toutes ces pages sont déjà ouvertes".to_string(), 1 => "1 page retrouvée".to_string(), k => format!("{k} pages retrouvées") }); self.garde_session(); self.sale = true
    }
}
#[cfg(test)] mod essais { use super::*;
    #[test] fn copies() { let j = 86400u64; let ici = 100 * j; let v: Vec<u64> = (0..10).map(|i| ici - i * 3600).collect(); assert_eq!(en_trop(&v, ici), v[6..]); assert!(en_trop(&v[..6], ici).is_empty());
        let v: Vec<u64> = (0..12).map(|i| ici - i * j).collect(); assert_eq!(en_trop(&v, ici), v[7..]); }
}
