//! Spaces: several sets of pages, each with its groups, its colors and its background. Only one is on screen; the others keep their pages.
//! They share the same cookies, history and favorites: a space tidies, it does not isolate.
use super::*; use super::ui::{ent, haute, Ent, Ic};
pub const MAX: usize = 8;
impl App {
    pub fn esp_nom(&self, e: u32) -> String { self.esps.iter().find(|x| x.id == e).map(|x| x.nom.clone()).unwrap_or_default() }
    /// Colors in use are those of the current space: they are noted before leaving it, or before saving.
    pub fn esp_note(&mut self) { let s = &self.st.set; let (act, e) = (self.act, self.esp); if let Some(x) = self.esps.iter_mut().find(|x| x.id == e) { x.ton = s.ton.clone(); x.accent = s.accent.clone(); x.ambiance = s.ambiance.clone(); x.fond = s.acc_fond.clone(); if self.ong.iter().any(|t| t.id == act && t.esp == e) { x.act = act } } }
    pub fn esp_garde(&mut self) { self.esp_note(); let v = Espaces { ici: self.esp, liste: self.esps.clone() }; self.st.write("espaces.json", &v) }
    /// Reads the spaces back, before the pages.
    pub fn esp_lit(&mut self) { let v = self.st.read::<Espaces>("espaces.json").unwrap_or_default(); self.esps = v.liste; self.esps.truncate(MAX); self.esp = self.esps.iter().find(|x| x.id == v.ici).or(self.esps.first()).map_or(0, |x| x.id) }
    /// A page whose space no longer exists goes to the first one.
    pub fn esp_valide(&self, e: u32) -> u32 { if self.esps.iter().any(|x| x.id == e) { e } else { self.esps.first().map_or(0, |x| x.id) } }
    /// Changes space; the page to show is chosen by the caller.
    pub fn esp_change(&mut self, e: u32) { self.esp_note(); self.esp = e; self.pdef = 0.0; let Some(x) = self.esps.iter().find(|x| x.id == e).cloned() else { return }; let s = &mut self.st.set; if !x.ton.is_empty() { s.ton = x.ton } if !x.accent.is_empty() { s.accent = x.accent } if !x.fond.is_empty() { s.acc_fond = x.fond } s.ambiance = x.ambiance; if !self.saisons_suit() { self.regle() } }
    /// Goes to a space, on the page last seen there.
    pub fn esp_va(&mut self, e: u32) { if e == self.esp || !self.esps.iter().any(|x| x.id == e) { return } let vu = self.esps.iter().find(|x| x.id == e).map_or(0, |x| x.act); let l: Vec<u64> = self.ong.iter().filter(|t| t.esp == e).map(|t| t.id).collect(); let i = if l.contains(&vu) { vu } else { match l.last() { Some(i) => *i, None => { self.esp_note(); let av = std::mem::replace(&mut self.esp, e); let u = self.st.set.accueil(); let i = self.ajoute(&u, None, false); self.esp = av; i } } }; self.active(i) }
    /// Name typed: a new space (`e` = u32::MAX), or a new name.
    pub fn esp_nomme(&mut self, e: u32, q: &str) {
        let q: String = q.chars().take(24).collect(); if q.is_empty() { return } if let Some(x) = self.esps.iter_mut().find(|x| x.id == e) { x.nom = q; return self.esp_garde() } if e != u32::MAX || self.esps.len() >= MAX { return }
        if self.esps.is_empty() { self.esps.push(Espace { id: self.esp, nom: tr("Perso").into_owned(), ..Default::default() }) } self.esp_note(); let id = self.esps.iter().map(|x| x.id).max().unwrap_or(0) + 1; const A: [&str; 7] = ["foret", "crepuscule", "ocean", "lavande", "automne", "boreale", "braise"]; let a = colors::AMBIANCES.iter().find(|a| a.0 == A[(self.esps.len() - 1) % A.len()]).unwrap();
        self.esps.push(Espace { id, nom: q, ton: a.2.into(), accent: a.3.into(), fond: self.st.set.acc_fond.clone(), ..Default::default() }); self.esp_va(id); self.esp_garde()
    }
    /// Sends pages to another space. They keep their group, unless a single page leaves it.
    pub fn esp_envoie(&mut self, l: &[u64], e: u32, seule: bool) {
        if l.is_empty() || !self.esps.iter().any(|x| x.id == e) || self.imp.is_some() { return } let ici = self.esp; if l.contains(&self.act) { let i = match self.ong.iter().filter(|t| t.esp == ici && !l.contains(&t.id)).min_by_key(|t| t.vu.elapsed()).map(|t| t.id) { Some(i) => i, None => { let u = self.st.set.accueil(); self.ajoute(&u, None, false) } }; self.active(i) }
        for i in l { let f = self.suivant; if let Some(t) = self.t(*i) { t.esp = e; if seule { t.fil = f } } if seule { self.suivant += 1 } } let n = self.esp_nom(e); self.dire(&format!("Envoyé dans {n}")); self.sale = true
    }
    /// Removes the current space; its pages join another one.
    fn esp_retire(&mut self) {
        let e = self.esp; if self.esps.len() < 2 { return } let k = self.esps.iter().position(|x| x.id == e).unwrap_or(0); let v = self.esps[if k == 0 { 1 } else { k - 1 }].clone(); if !self.confirme(&format!("Retirer « {} » ?\n\nSes pages ne sont pas fermées : elles rejoignent « {} ».", self.esps[k].nom, v.nom)) { return }
        self.esp_change(v.id); for t in self.ong.iter_mut().filter(|t| t.esp == e) { t.esp = v.id } self.esps.retain(|x| x.id != e); self.sale = true; self.montre_act = true; self.esp_garde()
    }
    /// Menu of spaces. `quoi`: what to send there; nothing, to go there.
    fn esp_liste(&mut self, quoi: &str) {
        let t = haute(&self.st.set); let mut l: Vec<Ent> = vec![]; self.esp_note(); for x in &self.esps { let n = self.ong.iter().filter(|o| o.esp == x.id && !interne(&o.url)).count(); let ici = x.id == self.esp; if ici && !quoi.is_empty() && !quoi.starts_with("coches") { continue } let a = if quoi.is_empty() { format!("espace\t{}", x.id) } else { format!("envoyer\t{}:{quoi}", x.id) }; let mut e = ent(&a, &brut(&x.nom), &if ici { "Affiché".to_string() } else if n == 1 { "1 page".to_string() } else { format!("{n} pages") }, ""); e.ic = Ic::C(colors::accent(&x.accent, t.bg, self.st.set.dark)); l.push(e) }
        if quoi.is_empty() { if !l.is_empty() { l.push(ent("", "", "", "")) } if self.esps.len() < MAX { l.push(ent("espace-neuf", "Nouvel espace", "", "plus")) } if self.esps.len() > 1 { l.push(ent("espace-nom", "Renommer cet espace", "", "crayon")); l.push(ent("espace-retirer", "Retirer cet espace", "", "poubelle")) } }
        let (w, h) = self.taille(); let (x, y) = if !quoi.is_empty() { self.ancre } else { self.zone_de("espaces", 0).map_or((w - 290.0, h - 66.0), |r| (r[0], r[1] + r[3] + 8.0)) }; self.ouvre_pan(Pan::Liste(l), x, y)
    }
    pub fn esp_ordre(&mut self, o: &str, a: &str) { let n = a.parse::<u32>().unwrap_or(0); match o {
        "espaces" => self.esp_liste(a), "espace" => self.esp_va(n), "espace-neuf" => self.invite(Inv::Espace(u32::MAX), ""), "espace-nom" => { let (e, n) = (self.esp, self.esp_nom(self.esp)); self.invite(Inv::Espace(e), &n) } "espace-retirer" => self.esp_retire(),
        "espace-suite" | "espace-avant" => { let k = self.esps.len(); if k > 1 { let i = self.esps.iter().position(|x| x.id == self.esp).unwrap_or(0); let e = self.esps[(i + if o == "espace-suite" { 1 } else { k - 1 }) % k].id; self.esp_va(e) } }
        // "space:page\tid" or "space:group\tid"
        _ => { let mut p = a.split(':'); if let (Some(e), Some(q), Some(i)) = (p.next().and_then(|v| v.parse().ok()), p.next(), p.next().and_then(|v| v.parse::<u64>().ok())) {
            // Ticked in the overview: a group ticked in full stays together, the others leave theirs
            if q == "coches" { let l: Vec<u64> = self.choisies().into_iter().filter(|i| self.ong.iter().any(|t| t.id == *i && t.esp != e)).collect(); let (ens, seules): (Vec<u64>, Vec<u64>) = l.iter().partition(|i| { let f = self.ong.iter().find(|t| t.id == **i).map(|t| t.fil); self.ong.iter().filter(|t| Some(t.fil) == f).all(|t| l.contains(&t.id)) }); self.esp_envoie(&ens, e, false); self.esp_envoie(&seules, e, true); self.coches.clear(); return }
            let seule = q == "page"; let l: Vec<u64> = self.ong.iter().filter(|t| if seule { t.id == i } else { t.fil == i && !t.ep }).map(|t| t.id).collect(); self.esp_envoie(&l, e, seule) } }
    } }
}
