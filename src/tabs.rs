//! Keeping many tabs tidy: duplicates, pages set aside after a long time, and the overview. Each is an option, off until you ask for it.
use super::*;
/// Oldest date a page can have been put aside for, and how many are kept.
const MAX: usize = 3000;
/// Among pages holding the same address, the ones to close: each entry is (id, group key, protected, rank). The highest rank stays, protected ones too.
fn en_trop(v: &[(u64, String, bool, u64)]) -> Vec<u64> {
    let mut m: HashMap<&str, Vec<&(u64, String, bool, u64)>> = HashMap::new(); for x in v { m.entry(&x.1).or_default().push(x) } let mut r = vec![];
    for l in m.into_values().filter(|l| l.len() > 1) { let garde = l.iter().max_by_key(|x| (x.2, x.3, x.0)).unwrap().0; r.extend(l.iter().filter(|x| x.0 != garde && !x.2).map(|x| x.0)) } r.sort(); r
}
impl App {
    /// A page that must stay where it is: shown, pinned, being filled in, playing, or kept by you.
    fn tient(&self, t: &Onglet) -> bool { self.montree(t.id) || t.ep || t.garde || t.saisi || t.son == 1 || self.pip == Some(t.id) || self.imp.as_ref().is_some_and(|i| i.src == t.id) }
    /// Pages open several times in the same space.
    pub fn doublons(&self) -> Vec<u64> { if !self.st.set.doublons { return vec![] } let v: Vec<_> = self.ong.iter().filter(|t| !interne(&t.url)).map(|t| (t.id, format!("{} {} {}", t.esp, t.prive, t.url.trim_end_matches('#')), self.tient(t), t.date)).collect(); en_trop(&v) }
    fn doublons_ferme(&mut self) { let l = self.doublons(); if l.is_empty() { return self.dire("Aucune page en double") } let n = l.len(); if !self.confirme(&format!("{}\n\nLa plus récente de chacune reste ouverte.", if n == 1 { "Fermer 1 page en double ?".to_string() } else { format!("Fermer {n} pages en double ?") })) { return } self.copie_avant(); for i in l { self.ferme(i) } self.sale = true }
    /// Pages not seen for as long as you chose: they leave the panel for a list. Pinned pages and groups you named do not move.
    pub fn oubli_tic(&mut self, n: u32) {
        let j = self.st.set.oubli_jours as u64; if j == 0 || n % 600 != 40 { return } let lim = store::now().saturating_sub(j * 86400); let l: Vec<u64> = self.ong.iter().filter(|t| t.date < lim && !t.prive && !t.ch && !interne(&t.url) && !self.tient(t) && self.groupes.get(&t.fil).is_none_or(|g| g.nom.is_empty())).map(|t| t.id).collect(); if l.is_empty() { return }
        let k = l.len(); for i in l { let Some(t) = self.t(i) else { continue }; let o = Oubliee { url: t.url.clone(), title: t.titre.clone(), vu: t.date }; self.oubliees.push(o); self.ferme(i); self.fermes.pop(); } let trop = self.oubliees.len().saturating_sub(MAX); self.oubliees.drain(..trop); self.oubli_garde(); self.garde_session(); self.dire(&if k == 1 { "1 page rangée".to_string() } else { format!("{k} pages rangées") }); self.sale = true
    }
    fn oubli_garde(&mut self) { self.st.write("oubliees.json", &self.oubliees) }
    /// Pages ticked in the overview, still open.
    pub fn choisies(&self) -> Vec<u64> { self.ong.iter().filter(|t| self.coches.contains(&t.id)).map(|t| t.id).collect() }
    /// Pages listed by the overview, after the filter.
    pub fn listees(&self) -> Vec<&Onglet> { let f = &self.filtre; self.ong.iter().filter(|t| !interne(&t.url) && (f.is_empty() || t.titre.to_lowercase().contains(f) || t.url.to_lowercase().contains(f))).collect() }
    /// Sections of the overview: title, color of the space or of the group, pages.
    pub fn sections(&self) -> Vec<(String, Vec<&Onglet>)> {
        let mut l = self.listees(); let mut v: Vec<(String, Vec<&Onglet>)> = vec![]; match self.st.set.vue_tri.as_str() {
            "site" => { let mut m: HashMap<String, Vec<&Onglet>> = HashMap::new(); for t in l { m.entry(hote(&t.url).trim_start_matches("www.").to_string()).or_default().push(t) } v = m.into_iter().map(|(k, l)| (brut(&k), l)).collect(); v.sort_by(|a, b| b.1.len().cmp(&a.1.len()).then(a.0.cmp(&b.0))) }
            "date" => { l.sort_by_key(|t| std::cmp::Reverse(if t.id == self.act { u64::MAX } else { t.date })); let auj = store::now() / 86400; for t in l { let n = match auj.saturating_sub(t.date / 86400) { 0 => "Aujourd’hui", 1 => "Hier", 2..=6 => "Cette semaine", 7..=30 => "Ce mois-ci", _ => "Plus ancien" }; if v.last().is_none_or(|x| x.0 != n) { v.push((n.into(), vec![])) } v.last_mut().unwrap().1.push(t) } }
            "groupe" => { let mut seules = vec![]; let mut rang: Vec<u64> = vec![]; for t in &l { if !rang.contains(&t.fil) { rang.push(t.fil) } } for f in rang { let q: Vec<&Onglet> = l.iter().filter(|t| t.fil == f).copied().collect(); let nom = self.groupes.get(&f).map(|g| g.nom.clone()).unwrap_or_default(); if q.len() < 2 && nom.is_empty() { seules.extend(q) } else { v.push((brut(&if nom.is_empty() { hote(&q[0].url) } else { nom }), q)) } } if !seules.is_empty() { v.push(("Sans groupe".into(), seules)) } }
            _ => if self.esps.is_empty() { if !l.is_empty() { v.push(("Pages ouvertes".into(), l)) } } else { for e in &self.esps { let q: Vec<&Onglet> = l.iter().filter(|t| t.esp == e.id).copied().collect(); if !q.is_empty() { v.push((brut(&e.nom), q)) } } }
        } v
    }
    pub fn rangement(&mut self, o: &str, a: &str) { let n = a.parse::<usize>().unwrap_or(usize::MAX); match o {
        "onglets" => if self.st.set.vue { self.coches.clear(); self.page_interne("neo://onglets") } else { self.dire("Active la vue d’ensemble dans Réglages, Onglets") },
        "oubliees" => self.page_interne("neo://oubliees"), "copies" => { self.copies_liste(); self.page_interne("neo://copies") } "copie-reprendre" => self.copie_reprend(n as u64), "doublons" => self.doublons_ferme(), "vue-tri" => { self.st.set.vue_tri = a.into(); self.st.save_settings(); self.defile = 0.0 }
        "coche" => { let i = n as u64; if !self.coches.remove(&i) { self.coches.insert(i); } }
        // A whole section, or everything: ticks it, or unticks it if it already is
        "coche-tout" => { let l: Vec<u64> = if a == "tout" { self.listees().iter().map(|t| t.id).collect() } else { self.sections().get(n).map(|s| s.1.iter().map(|t| t.id).collect()).unwrap_or_default() }; if l.iter().all(|i| self.coches.contains(i)) { for i in &l { self.coches.remove(i); } } else { self.coches.extend(l) } } "coche-rien" => self.coches.clear(),
        "vue-fermer" => { let l = self.choisies(); if l.is_empty() || l.len() > 1 && !self.confirme(&format!("Fermer {} pages ?", l.len())) { return } self.copie_avant(); for i in l { self.ferme(i) } self.coches.clear() }
        "vue-veille" => { let l = self.choisies(); let av = self.ong.iter().filter(|t| t.vue.is_some()).count(); for i in l { self.decharge(i) } let k = av - self.ong.iter().filter(|t| t.vue.is_some()).count(); self.coches.clear(); self.dire(&match k { 0 => "Ces pages sont déjà en veille".to_string(), 1 => "1 page déchargée".to_string(), k => format!("{k} pages déchargées") }) }
        "vue-grouper" => { let l = self.choisies(); if l.len() < 2 { return self.dire("Coche au moins deux pages") } let f = self.suivant; self.suivant += 1; let e = self.esp; for i in &l { if let Some(t) = self.t(*i) { t.fil = f; t.esp = e; t.ep = false } } self.coches.clear(); self.groupes.entry(f).or_default().ouvert = Some(false); self.invite(Inv::Groupe(f), "") }
        "vue-envoyer" => { if let Some(z) = self.zone_de("vue-envoyer", 0) { self.ancre = (z[0], z[1] + z[3] + 8.0) } self.esp_ordre("espaces", "coches:0") }
        "oubli-rouvrir" => if n < self.oubliees.len() { let x = self.oubliees.remove(n); self.oubli_garde(); let i = self.ouvre(&x.url, None, false, true); if let Some(t) = self.t(i) { t.titre = x.title } },
        "oubli-retirer" => if n < self.oubliees.len() { self.oubliees.remove(n); self.oubli_garde() },
        "oubli-vider" => if self.confirme("Supprimer toutes les pages rangées ?\n\nTes pages ouvertes et ton historique ne changent pas.") { self.oubliees.clear(); self.oubli_garde() }, _ => {}
    } self.sale = true }
}
#[cfg(test)] mod essais { use super::*;
    #[test] fn duplicates() {
        let t = |i, k: &str, p, d| (i, k.to_string(), p, d); assert_eq!(en_trop(&[t(1, "a", false, 5), t(2, "b", false, 9), t(3, "a", false, 8)]), [1]); assert!(en_trop(&[t(1, "a", false, 5), t(2, "b", false, 5)]).is_empty());
        // A protected page wins over a more recent one, and two protected pages both stay
        assert_eq!(en_trop(&[t(1, "a", true, 1), t(2, "a", false, 9)]), [2]); assert_eq!(en_trop(&[t(1, "a", true, 1), t(2, "a", true, 9), t(3, "a", false, 99)]), [3]);
    }
}
