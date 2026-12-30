//! Received links, blocker lists, permissions, new passwords, translation, bookmark folders and extensions.
use super::*; use super::ui::*;
use crate::{import::{self, Secret, SEP}, lien, listes, traduit};
use serde_json::{json, Value}; use std::path::PathBuf;

/// Request from a page, waiting for an answer. Forgotten, it counts as a refusal.
pub struct Demande { args: ICoreWebView2PermissionRequestedEventArgs, def: Option<ICoreWebView2Deferral> }
impl Demande { fn rend(&mut self, oui: bool) { if let Some(d) = self.def.take() { unsafe { let _ = self.args.SetState(if oui { COREWEBVIEW2_PERMISSION_STATE_ALLOW } else { COREWEBVIEW2_PERMISSION_STATE_DENY }); let _ = d.Complete(); } } } }
impl Drop for Demande { fn drop(&mut self) { self.rend(false) } }
pub enum Quoi { Droit(&'static str, Demande), Garde(Secret, bool), Neuf(usize), /// The firewall has put the site of this page in quarantine: why, and the address aimed at.
    Quarantaine(&'static str, String) }
pub struct Question { pub n: u64, pub tab: u64, pub site: String, pub q: Quoi, pub t: Instant }
/// What a site may ask for: internal name, kind, question, short name, icon.
pub const DROITS: [(&str, COREWEBVIEW2_PERMISSION_KIND, &str, &str, &str); 9] = [("camera", COREWEBVIEW2_PERMISSION_KIND_CAMERA, "veut utiliser ta caméra", "Caméra", "photo"), ("micro", COREWEBVIEW2_PERMISSION_KIND_MICROPHONE, "veut utiliser ton micro", "Micro", "son"), ("lieu", COREWEBVIEW2_PERMISSION_KIND_GEOLOCATION, "veut connaître ta position", "Position", "globe"), ("notifs", COREWEBVIEW2_PERMISSION_KIND_NOTIFICATIONS, "veut t’envoyer des notifications", "Notifications", "cloche"), ("presse", COREWEBVIEW2_PERMISSION_KIND_CLIPBOARD_READ, "veut lire ton presse-papiers", "Presse-papiers", "feuille"), ("charge", COREWEBVIEW2_PERMISSION_KIND_MULTIPLE_AUTOMATIC_DOWNLOADS, "veut télécharger plusieurs fichiers", "Téléchargements multiples", "down"), ("capteurs", COREWEBVIEW2_PERMISSION_KIND_OTHER_SENSORS, "veut lire les capteurs de mouvement", "Capteurs", "ram"), ("polices", COREWEBVIEW2_PERMISSION_KIND_LOCAL_FONTS, "veut voir la liste de tes polices", "Polices installées", "read"), ("ecrans", COREWEBVIEW2_PERMISSION_KIND_WINDOW_MANAGEMENT, "veut placer des fenêtres sur tes écrans", "Écrans", "dup")];
pub fn droit(q: &str) -> &'static (&'static str, COREWEBVIEW2_PERMISSION_KIND, &'static str, &'static str, &'static str) { DROITS.iter().find(|d| d.0 == q).unwrap_or(&DROITS[0]) }

pub enum Ev { Page(u64), Monde(u64, i64), Foyer(u64), Lien(String), Listes(bool), Droit(u64, String, COREWEBVIEW2_PERMISSION_KIND, Demande), Secret(u64, String), Langue(u64, Option<(i64, String)>), Modeles(usize), Ne(u64, HWND, Option<ICoreWebView2Controller>), Mot(String), Blocs(u64, Option<Vec<usize>>), Textes(u64, Option<Vec<String>>), Posee(u64, bool), Ext(Vec<ICoreWebView2BrowserExtension>, ICoreWebView2Profile7), ExtMise(String, Option<String>), Magasin, Bulle(super::ext::EvB), Clic(u64, ICoreWebView2ContextMenuRequestedEventArgs, ICoreWebView2Deferral), Video(u64, String, bool), Insp(u64, u64, super::inspecteur::EvI), Legere(u64, String), Fige(u64, i64), Bords(u64, Option<Vec<i64>>), #[cfg(feature = "essai")] Compte(i64) }
pub struct Trad { n: u64, pub tab: u64, ctx: i64, de: String, vers: String, attend: bool, vue: Option<Vue>, reste: std::collections::VecDeque<Vec<usize>>, cours: Vec<usize>, pub total: usize, pub faits: usize }
#[derive(Default)] pub struct Plus { /// Looking for a tab in the address field, and how far its list has been turned.
    pub quete: bool, pub quete_d: usize, pub ia: super::ia::Ia, pub questions: VecDeque<Question>, /// Tries left to put the new blocking lists in place.
    pub listes_pose: u8, /// Quarantined sites the user chose to keep blocked: not asked about again.
    gardes_q: std::collections::HashSet<String>, vue_q: u64, vu: Option<Instant>, pub droits: Vec<Droit>, fois: std::collections::HashSet<(u64, String, &'static str)>, nom_vu: Option<(String, String)>, pub trad: Option<Trad>, pub traduites: std::collections::HashMap<u64, i64>, langue_de: Option<(u64, i64)>, pub ext: Vec<Extension>, pub defaut: bool, purge: bool, pub ext_vu: bool, pub e: super::ext::Etat, dit: bool, n: u64, gardes: Vec<(u64, ICoreWebView2DevToolsProtocolEventReceiver)>, pub listes_cours: bool, mondes: std::collections::HashMap<u64, i64>, pub page_vue: (u64, String), pub deux: Option<(u64, u64)>, pub part: f32, pub couture: bool, pub phrase: Phrase, pub insp: Option<super::inspecteur::Insp>, /// Seconds since the window was left, and how light the page was made: 0 as usual, 1 lighter, 2 no longer drawn.
    pub absence: u32, pub leger: u8, /// Script of the lighter video in each tab; pages whose animations are stopped, with the world where that was done.
    pub legeres: std::collections::HashMap<u64, String>, pub fige: bool, pub figees: Vec<(u64, i64)>, /// Color of each page along its sides, and the page last asked.
    pub bords: std::collections::HashMap<u64, [u32; 4]>, pub bords_vus: Option<(u64, String)>, /// Page whose color is not sure yet, and the last color known for each site.
    pub bords_doute: Option<(u64, u8)>, pub bords_fin: Option<Instant>, pub bords_sites: std::collections::HashMap<String, [u32; 4]>, /// What the ready-made layout was last worked out for.
    pub dispo_vue: String,
    /// Page just loaded: when it was done, the tidying steps already taken, and the moment of the last one.
    pub range: Option<(u64, Instant, u8, Instant)>, #[cfg(feature = "essai")] pub main: bool }
/// What a passphrase being typed is for. The phrase itself is erased from memory when dropped.
#[derive(Default)] pub enum Phrase { #[default] Rien, Encore(Secret), Ouvre(Vec<u8>) }

pub type Suite = Box<dyn FnOnce(Option<Value>)>;
/// Command of the developer protocol, to act out of the page's reach.
pub fn cdp(web: &ICoreWebView2, m: &str, p: Value, f: Suite) { unsafe { let _ = web.CallDevToolsProtocolMethod(&w(m), &w(&p.to_string()), &CallDevToolsProtocolMethodCompletedHandler::create(Box::new(move |r, s| { f(r.is_ok().then(|| serde_json::from_str(&s).ok()).flatten()); Ok(()) }))); } }
/// Evaluates `js` in the isolated world `ctx`.
pub fn calcule(web: &ICoreWebView2, ctx: i64, js: String, f: Suite) { cdp(web, "Runtime.evaluate", json!({ "expression": js, "contextId": ctx, "returnByValue": true }), Box::new(move |v| f(v.filter(|v| v.get("exceptionDetails").is_none()).map(|mut v| v["result"]["value"].take())))) }
pub fn dir_trad() -> PathBuf { boite().join("Traduction") }
pub fn dir_ext() -> PathBuf { boite().join("Extensions") }
const HOTE_T: &str = "traducteur.souffle"; const PAGE_T: &str = include_str!("translation/page.js");
/// Routes the permission requests of a page to Souffle.
pub fn ecoute_droits(id: u64, web: &ICoreWebView2) -> R<()> { unsafe { let mut j = 0i64; web.add_PermissionRequested(&PermissionRequestedEventHandler::create(Box::new(move |_, a| { let Some(a) = a else { return Ok(()) }; let mut k = COREWEBVIEW2_PERMISSION_KIND::default(); a.PermissionKind(&mut k)?; if let Ok(x) = a.cast::<ICoreWebView2PermissionRequestedEventArgs3>() { let _ = x.SetSavesInProfile(false); }
    if !DROITS.iter().any(|d| d.1 == k) { return Ok(()) } let u = lis!(|p: &mut PWSTR| a.Uri(p)); let d = a.GetDeferral()?; envoie(Msg::Plus(Ev::Droit(id, u, k, Demande { args: a, def: Some(d) }))); Ok(()) })), &mut j) } }

impl App {
    pub fn web_de(&self, id: u64) -> Option<ICoreWebView2> { self.ong.iter().find(|t| t.id == id)?.vue.as_ref().map(|v| v.web.clone()) }
    pub fn plus_ouvre(&mut self, premier: bool) { self.x.droits = self.st.read("droits.json").unwrap_or_default(); self.x.ext = self.st.read("extensions.json").unwrap_or_default(); if premier { self.ext_prete() } self.x.defaut = lien::choisi(); self.listes_charge() }
    pub fn plus_ferme(&mut self) { self.x.trad = None; self.x.e.bulle = None; self.x.e.clic = None; self.x.questions.clear() }
    /// Page `id` closes, or goes elsewhere.
    pub fn plus_oublie(&mut self, id: u64, ailleurs: bool) { self.x.traduites.remove(&id); if self.x.trad.as_ref().is_some_and(|t| t.tab == id) { self.x.trad = None } if ailleurs { self.x.fois.retain(|f| f.0 != id) } self.x.questions.retain(|q| q.tab != id || matches!(q.q, Quoi::Garde(..) | Quoi::Quarantaine(..))) }
    pub fn plus_perd(&mut self, id: u64) { self.insp_perd(id); self.plus_oublie(id, false); self.x.questions.retain(|q| q.tab != id); self.x.fois.retain(|f| f.0 != id); self.x.gardes.retain(|g| g.0 != id); self.x.mondes.remove(&id); self.x.legeres.remove(&id); self.x.bords.remove(&id); if self.x.deux.is_some_and(|d| d.0 == id || d.1 == id) { self.x.deux = None } }
    /// A web page was just created.
    pub fn plus_nee(&mut self, id: u64, web: &ICoreWebView2, prive: bool) {
        self.x.gardes.retain(|g| g.0 != id); if super::ia::ici() { return } if let Some(r) = garde(id, web) { self.x.gardes.push((id, r)) } if prive { return }
        // Before 0.12 the engine kept permissions by itself: they now go through Souffle
        if !std::mem::replace(&mut self.x.purge, true) { if let Ok(p) = unsafe { web.cast::<ICoreWebView2_13>().and_then(|x| x.Profile()) }.and_then(|p| p.cast::<ICoreWebView2Profile4>()) { let q = p.clone(); unsafe { let _ = p.GetNonDefaultPermissionSettings(&GetNonDefaultPermissionSettingsCompletedHandler::create(Box::new(move |_, l| { if let Some(l) = l { let mut n = 0; let _ = l.Count(&mut n); for i in 0..n { if let Ok(s) = l.GetValueAtIndex(i) { let mut k = COREWEBVIEW2_PERMISSION_KIND::default(); let _ = s.PermissionKind(&mut k); let o = lis!(|p: &mut PWSTR| s.PermissionOrigin(p)); let _ = q.SetPermissionState(k, &w(&o), COREWEBVIEW2_PERMISSION_STATE_DEFAULT, &SetPermissionStateCompletedHandler::create(Box::new(|_| Ok(())))); } } } Ok(()) }))); } } }
        if self.st.set.extensions && !std::mem::replace(&mut self.x.ext_vu, true) { self.ext_accorde(web) }
    }
    pub fn plus(&mut self, e: Ev) { self.sale = true; match e {
        Ev::Lien(u) => { if self.app() { return fenetres::pleine(Mot::Lien(u)) } let c = self.cur(); if c.url == "neo://accueil" && !c.prive { let id = self.act; self.va(id, &u) } else { self.ouvre(&u, None, false, true); } unsafe { if IsIconic(self.h).as_bool() { let _ = ShowWindow(self.h, SW_RESTORE); } let _ = SetForegroundWindow(self.h); } }
        Ev::Listes(ok) => { self.x.listes_cours = false; let d = std::mem::take(&mut self.x.dit); let b = boite(); if ok { self.pf.borrow_mut().listes = None; if !fenetres::seule(self.h, false) { fenetres::dit(self.h, Mot::Lache) } self.x.listes_pose = 20; self.listes_place() } else { let _ = std::fs::remove_file(b.join("listes.tmp")); } self.note(&format!("listes {ok}")); if d { self.dire(if ok { "Listes du bloqueur à jour" } else { "Les listes n’ont pas pu être relues : les anciennes restent actives" }) } }
        Ev::Video(i, s, m) => self.video_dit(i, &s, m), Ev::Legere(i, n) => self.legere_notee(i, n), Ev::Fige(i, c) => self.figee(i, c), Ev::Bords(i, l) => self.bords_dit(i, l), #[cfg(feature = "essai")] Ev::Compte(n) => self.note(&format!("arretees {n}")), Ev::Page(i) => self.monde_ouvre(i), Ev::Monde(i, c) => self.monde_pret(i, c), Ev::Foyer(i) => if i != self.act && self.montree(i) && !self.plein { self.act = i; self.montre_act = true; if let Some(t) = self.t(i) { t.vu = Instant::now() } if self.cherche { self.find_stop() } }
        Ev::Droit(i, u, k, d) => self.droit_demande(i, u, k, d), Ev::Secret(i, s) => self.secret_vu(i, s),
        Ev::Langue(i, r) => self.trad_langue(i, r), Ev::Modeles(r) => match r { 1 => self.trad_demarre(), r => if self.x.trad.take().is_some() { self.dire(if r == 2 { "Aucune traduction disponible pour cette langue" } else { "Le téléchargement a échoué. Réessaie plus tard." }) } },
        Ev::Ne(n, h, c) => self.trad_nee(n, h, c), Ev::Mot(s) => self.trad_mot(&s), Ev::Blocs(n, l) => self.trad_blocs(n, l), Ev::Textes(n, l) => self.trad_textes(n, l), Ev::Posee(n, ok) => self.trad_posee(n, ok),
        Ev::Insp(t, n, e) => self.insp_ev(t, n, e), Ev::Magasin => self.ext_reponse(), Ev::Bulle(e) => self.ext_bulle(e), Ev::Clic(i, a, d) => self.clic_droit(i, a, d), Ev::Ext(l, p) => self.ext_compare(l, p), Ev::ExtMise(d, id) => { let ok = id.is_some(); if let Some(e) = self.x.ext.iter_mut().find(|e| e.dossier == d) { e.id = id.unwrap_or_default() } self.ext_range(); if !ok { self.dire("Le moteur a refusé cette extension") } } } }

    // --- Default browser
    pub fn defaut_choisit(&mut self) { if !lien::enregistre() { return self.dire("Windows a refusé l’inscription de Souffle") } unsafe { ShellExecuteW(None, w!("open"), w!("ms-settings:defaultapps?registeredAppUser=Souffle"), None, None, SW_SHOWNORMAL); } self.dire("Dans la fenêtre de Windows, choisis Souffle pour HTTP et HTTPS") }

    // --- Colors
    /// Any color, through Souffle's own picker.
    pub fn couleur_libre(&mut self, ton: bool) { let Some(v) = self.palette(ton) else { return }; let s = &mut self.st.set; if ton { s.ton = v } else { s.accent = v } s.ambiance.clear(); self.regle() }

    // --- Blocker lists
    /// Puts the new lists in place, as soon as no window reads the old ones any more.
    fn listes_place(&mut self) { if self.x.listes_pose == 0 { return } self.x.listes_pose -= 1; let b = boite(); if std::fs::rename(b.join("listes.tmp"), b.join("listes.bin")).is_ok() { self.x.listes_pose = 0 } if self.x.listes_pose == 0 { self.listes_charge(); fenetres::dit(self.h, Mot::Listes) } }
    pub fn libere(&mut self, s: &str) { self.pf.borrow_mut().libere(s); fenetres::dit(self.h, Mot::Libere(s.into())) }
    pub fn listes_charge(&mut self) { self.pf.borrow_mut().listes = listes::Listes::ouvre(&if super::ia::ici() { let c = boite().join("IA-listes.bin"); let _ = std::fs::copy(boite().join("listes.bin"), &c); c } else { boite().join("listes.bin") }); }
    pub fn listes_cherche(&mut self, dit: bool) { if self.x.listes_cours { return } if self.st.set.pare_feu == "coupe" { return self.dire("Réseau coupé") } self.x.listes_cours = true; self.x.dit = dit; self.st.set.listes_vue = store::now(); self.st.save_settings(); let _ = std::fs::create_dir_all(boite()); listes::recupere(self.h.0 as isize, LISTES, boite().join("listes.tmp")); self.sale = true }
    pub fn plus_tic(&mut self, n: u32) {
        self.ext_tic(n);
        let s = &self.st.set; let m = store::now(); if n % 600 == 40 && !super::ia::ici() && fenetres::mene(self.h, false) && s.adblock && s.listes && s.accueilli && s.pare_feu != "coupe" && m.saturating_sub(s.listes_vue) > if self.pf.borrow().listes.is_some() { 6 * 3600 } else { 600 } && self.pf.borrow().listes.as_ref().is_none_or(|l| m.saturating_sub(l.date) > 4 * 86_400) { self.listes_cherche(false) }
        if n % 2 == 0 && self.cur().url == "neo://reglages" { let d = lien::choisi(); if d != self.x.defaut { self.x.defaut = d; self.sale = true } }
        for i in self.ong.iter().map(|t| t.id).filter(|i| self.montree(*i) && self.x.mondes.contains_key(i)).collect::<Vec<_>>() { let v = self.pf.borrow_mut().vides(i); if !v.is_empty() { if let (Some(w), Some(c)) = (self.web_de(i), self.x.mondes.get(&i)) { calcule(&w, *c, format!("globalThis.souffleVide?.({})", json!(v)), Box::new(|_| {})) } } }
        self.quarantaine_dit(); self.listes_place();
        let q = self.x.questions.len(); self.x.questions.retain(|q| matches!(q.q, Quoi::Droit(..)) || q.t.elapsed().as_secs() < 90); if q != self.x.questions.len() { self.sale = true }
    }

    // --- Questions asked by pages
    pub fn question(&self) -> Option<&Question> { self.x.questions.iter().find(|q| q.tab == self.act) }
    fn demande(&mut self, tab: u64, site: String, q: Quoi) { self.x.n += 1; self.x.questions.push_back(Question { n: self.x.n, tab, site, q, t: Instant::now() }) }
    /// Shows the question of the visible page, or removes a panel that no longer applies.
    pub fn question_montre(&mut self) {
        let Some((n, droit)) = self.question().map(|q| (q.n, matches!(q.q, Quoi::Droit(..)))) else { if matches!(self.pan, Some(Pan::Question)) { self.ferme_pan(); self.sale = false } return }; if self.edite != Edite::Non || self.pan.is_some() && !matches!(self.pan, Some(Pan::Maj)) && (!matches!(self.pan, Some(Pan::Question)) || self.x.vue_q == n) { return }
        // In full screen a page could imitate Souffle: leave it before asking
        if self.plein { if !droit { return } self.plein_ecran(false) } if self.x.vue_q != n { self.x.vue_q = n; self.x.vu = Some(Instant::now()) } let t = self.scene.trou; self.ouvre_pan(Pan::Question, t[0] + 14.0, t[1] + 14.0)
    }
    /// A quarantine is never silent: the page it holds back says so, with the reason. Not seen yet (hidden page, full screen), the message waits.
    fn quarantaine_dit(&mut self) {
        let l = self.pf.borrow_mut().retenues(); for (id, s) in l { if let Some((w, d)) = self.pf.borrow().causes.get(&s).cloned() { fenetres::dit(self.h, Mot::Quarantaine(s.clone(), w, d)) } if self.x.gardes_q.contains(&s) || self.t(id).is_none() || self.x.questions.iter().any(|q| q.tab == id && matches!(q.q, Quoi::Quarantaine(..))) { continue } let Some((why, dest)) = self.pf.borrow().causes.get(&s).cloned() else { continue }; self.demande(id, s, Quoi::Quarantaine(why, dest)); self.sale = true }
        let (act, plein) = (self.act, self.plein); let pf = self.pf.clone(); let pf = pf.borrow(); let n = self.x.questions.len(); self.x.questions.retain_mut(|q| { if !matches!(q.q, Quoi::Quarantaine(..)) { return true } if q.tab != act || plein { q.t = Instant::now() } pf.quarantaine.contains(&q.site) && !self.x.gardes_q.contains(&q.site) }); if n != self.x.questions.len() { self.sale = true }
    }
    pub fn question_repond(&mut self, a: &str) {
        // A click already under way when the panel appears answers nothing
        if self.x.vu.is_none_or(|v| v.elapsed() < Duration::from_millis(500)) { return } let Some(i) = self.x.questions.iter().position(|q| q.tab == self.act) else { return }; let Some(q) = self.x.questions.remove(i) else { return }; let prive = self.cur().prive;
        match q.q { Quoi::Droit(d, mut x) => { x.rend(a != "non"); if a == "fois" { self.x.fois.insert((q.tab, q.site, d)); } else if !prive { self.droit_pose(&q.site, d, Some(a == "oui")) } }
            Quoi::Quarantaine(..) => if a == "liberer" { self.libere(&q.site); if let Some(w) = self.web_de(q.tab) { unsafe { let _ = w.Reload(); } } } else { self.x.gardes_q.insert(q.site); },
            Quoi::Neuf(n) => if a == "oui" { let mut m = Secret { url: String::new(), nom: String::new(), mdp: neuf(n) }; if m.mdp.is_empty() { return self.dire("Windows n’a pas fourni de hasard") } if let (Some(w), Some(c)) = (self.web_de(q.tab), self.x.mondes.get(&q.tab)) { calcule(&w, *c, format!("souffleRemplit({})", json!(m.mdp)), Box::new(|v| envoie(Msg::Dire(if v.and_then(|v| v.as_u64()).unwrap_or(0) > 0 { "Mot de passe rempli. Souffle proposera de le garder à l’envoi." } else { "Aucun champ à remplir" }.into())))) } m.nom.clear() },
            Quoi::Garde(s, _) => match a { "oui" => { let mut v = self.coffre(); let h = hote(&s.url); match v.iter_mut().find(|x| hote(&x.url) == h && x.nom == s.nom) { Some(x) => *x = s, None => v.push(s) } if self.range(&v) { self.dire("Mot de passe gardé dans le coffre") } drop(v); if !self.secrets.is_empty() { self.lit_coffre() } } "jamais" => { let h = hote(&s.url); if !self.st.set.mdp_jamais.contains(&h) { self.st.set.mdp_jamais.push(h); self.st.save_settings() } } _ => {} } }
    }

    // --- Permissions
    fn droit_demande(&mut self, id: u64, u: String, k: COREWEBVIEW2_PERMISSION_KIND, mut d: Demande) {
        if super::ia::ici() { return }
        let Some(q) = DROITS.iter().find(|d| d.1 == k).map(|d| d.0) else { return }; let site = hote(&u); let Some(prive) = self.t(id).map(|t| t.prive) else { return }; let sur = Url::parse(&u).is_ok_and(|x| x.scheme() == "https" || parefeu::local(&x)); if site.is_empty() || !sur || self.st.set.droits_non.iter().any(|x| x == q) { return }
        if self.x.fois.contains(&(id, site.clone(), q)) { return d.rend(true) } if !prive { if let Some(r) = self.x.droits.iter().find(|x| x.site == site && x.quoi == q) { return d.rend(r.oui) } }
        if self.x.questions.iter().filter(|x| x.tab == id).count() >= 4 || self.x.questions.iter().any(|x| x.tab == id && x.site == site && matches!(x.q, Quoi::Droit(y, _) if y == q)) { return } self.demande(id, site, Quoi::Droit(q, d))
    }
    pub fn droit_pose(&mut self, site: &str, q: &str, oui: Option<bool>) { self.x.droits.retain(|d| d.site != site || d.quoi != q); self.x.fois.retain(|f| f.1 != site || f.2 != q); if let Some(oui) = oui { self.x.droits.push(Droit { site: site.into(), quoi: q.into(), oui }); self.x.droits.sort_by(|a, b| (&a.site, &a.quoi).cmp(&(&b.site, &b.quoi))) } self.st.write("droits.json", &self.x.droits); self.sale = true }

    // --- New passwords
    fn secret_vu(&mut self, id: u64, s: String) {
        let Ok(mut v) = serde_json::from_str::<Value>(&s) else { return }; if v["n"].is_array() { return self.noms_vus(id, serde_json::from_value(v["n"].take()).unwrap_or_default()) } drop(Secret { url: String::new(), nom: String::new(), mdp: s }); let Some(t) = self.t(id) else { return }; let (u, prive) = (t.url.clone(), t.prive); if prive || !u.starts_with("https:") || !self.st.set.retenir { return }
        let Some(h) = Url::parse(&u).ok().and_then(|x| x.host_str().map(String::from)) else { return }; if v["h"].as_str() != Some(&h) { return } if let Some(n) = v["neuf"].as_u64() { let site = hote(&u); if n >= 8 && !self.x.questions.iter().any(|q| q.tab == id) { self.demande(id, site, Quoi::Neuf(n.min(20) as usize)); self.sale = true } return } let mut p = |k: &str| if let Value::String(s) = v[k].take() { s } else { String::new() }; let (mut nom, mdp) = (p("u"), p("p")); let site = hote(&u);
        if mdp.is_empty() { self.x.nom_vu = Some((parefeu::site(&Url::parse(&u).unwrap()), nom)); return } let dom = Url::parse(&u).map(|u| parefeu::site(&u)).unwrap_or_default(); if nom.is_empty() { if let Some((d, n)) = &self.x.nom_vu { if *d == dom { nom = n.clone() } } } self.x.nom_vu = None;
        let s = Secret { url: format!("https://{h}/"), nom, mdp }; if self.st.set.mdp_jamais.contains(&site) { return } let c = self.coffre(); let l: Vec<&Secret> = c.iter().filter(|x| parents(&hote(&x.url), &site)).collect(); if l.iter().any(|x| x.mdp == s.mdp && (x.nom == s.nom || s.nom.is_empty())) { return }
        let mut s = s; if s.nom.is_empty() && l.len() == 1 { s.nom = l[0].nom.clone() } let maj = l.iter().any(|x| x.nom == s.nom); self.x.questions.retain(|q| q.tab != id || !matches!(q.q, Quoi::Garde(..))); self.demande(id, site, Quoi::Garde(s, maj)); self.sale = true
    }

    // --- What Souffle adds to a page: hidden ads, watched sign-in forms
    fn monde_ouvre(&mut self, id: u64) { self.x.mondes.remove(&id); let Some(web) = self.web_de(id) else { return }; let u = unsafe { lis!(|p: &mut PWSTR| web.Source(p)) }; if !u.starts_with("http") { return } let prive = self.t(id).is_some_and(|t| t.prive); let garde = !prive && self.st.set.retenir && u.starts_with("https:"); let voile = Url::parse(&u).is_ok_and(|u| self.pf.borrow().voile(&parefeu::hote(&u)).is_some()); if garde || voile { isole(&web, "souffle", Box::new(move |_, c| if let Some(c) = c { envoie(Msg::Plus(Ev::Monde(id, c))) })) } }
    /// The inspector has closed: the engine forgot the only word the watching world may send to Souffle. It is given back, without running anything twice.
    pub fn garde_refait(&mut self, id: u64) { let (Some(web), Some(c)) = (self.web_de(id), self.x.mondes.get(&id).copied()) else { return }; cdp(&web, "Runtime.addBinding", json!({ "name": "souffleGarde", "executionContextId": c }), Box::new(|_| {})) }
    fn monde_pret(&mut self, id: u64, c: i64) { let Some(web) = self.web_de(id) else { return }; self.x.mondes.insert(id, c); let u = unsafe { lis!(|p: &mut PWSTR| web.Source(p)) }; let mut js = String::new(); if let Ok(x) = Url::parse(&u) { let h = parefeu::hote(&x); if let Some(l) = self.pf.borrow().voile(&h) { js = format!("{};souffleVoile({});", include_str!("hide.js"), json!(l.cache(&h))) } } let prive = self.t(id).is_some_and(|t| t.prive); if !prive && self.st.set.retenir { js += include_str!("login.js") } if js.is_empty() { return }
        let w2 = web.clone(); cdp(&web, "Runtime.addBinding", json!({ "name": "souffleGarde", "executionContextId": c }), Box::new(move |v| if v.is_some() { calcule(&w2, c, js, Box::new(|_| {})) })) }
    /// Class and id names met by a page: the known ads among them are hidden.
    fn noms_vus(&mut self, id: u64, l: Vec<String>) { let (Some(web), Some(c)) = (self.web_de(id), self.x.mondes.get(&id).copied()) else { return }; let h = Url::parse(&unsafe { lis!(|p: &mut PWSTR| web.Source(p)) }).map(|u| parefeu::hote(&u)).unwrap_or_default(); let js = { let p = self.pf.borrow(); let Some(x) = p.voile(&h) else { return }; let v = x.connus(&h, &l); if v.is_empty() { return } self.note(&format!("caches {}", v.len())); format!("souffleVoile({})", json!(v)) }; calcule(&web, c, js, Box::new(|_| {})) }

    // --- Two pages side by side
    /// The two pages shown together, if the visible one is part of a pair and there is room for both.
    pub fn paire(&self) -> Option<(u64, u64)> { let d = self.x.deux.filter(|d| d.0 == self.act || d.1 == self.act)?; if self.plein || self.insp_la().is_some_and(|i| i.ecran.is_some()) || self.scene.trou[2] < 520.0 || [d.0, d.1].iter().any(|i| self.ong.iter().find(|t| t.id == *i).is_none_or(|t| interne(&t.url))) { return None } Some(d) }
    pub fn montree(&self, id: u64) -> bool { id == self.act || self.paire().is_some_and(|d| d.0 == id || d.1 == id) }
    pub fn moities(&self, t: [f32; 4]) -> ([f32; 4], [f32; 4]) { let e = 12.0; let l = t[2] - e; let a = (l * if self.x.part > 0.0 { self.x.part } else { 0.5 }).clamp(l * 0.2, l * 0.8).max(230.0).min(l - 230.0); ([t[0], t[1], a, t[3]], [t[0] + a + e, t[1], l - a, t[3]]) }
    /// Brings what is on screen in line with the pages to show.
    fn memoire(&mut self, id: u64, basse: bool) { if let Some(x) = self.t(id).and_then(|t| t.vue.as_ref()).and_then(|v| v.web.cast::<ICoreWebView2_19>().ok()) { unsafe { let _ = x.SetMemoryUsageTargetLevel(if basse { COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_LOW } else { COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_NORMAL }); } } }
    /// A page starts loading: it gets all the memory it wants.
    pub fn debride(&mut self, id: u64) { if self.x.range.is_some_and(|r| r.0 == id) { self.x.range = None } if self.montree(id) { if self.x.leger == 1 { self.x.leger = 0 } if self.x.leger == 0 { self.memoire(id, false) } } }
    pub fn a_ranger(&mut self, id: u64) { #[cfg(feature = "essai")] if self.x.main { return } if self.montree(id) { let t = Instant::now(); self.x.range = Some((id, t, 0, t)) } }
    /// Hands Windows the memory these processes hold without using it: it compresses it, and gives it back untouched if it is needed. `tout`: the page and the display too.
    fn serre(&self, tout: bool) { let moi = unsafe { GetCurrentProcessId() }; for (n, id, _) in &self.mem { if *id == moi || !tout && !matches!(n.as_str(), "Moteur" | "Réseau et services") { continue } unsafe { if let Ok(h) = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION | PROCESS_SET_QUOTA, false, *id) { let _ = windows::Win32::System::ProcessStatus::K32EmptyWorkingSet(h); let _ = CloseHandle(h); } } } }
    /// Gives memory back, from the lightest step to the deepest: what the services no longer use, then what scripts left behind and what the page can read again. The second one makes the next page of the same site a tenth of a second slower: it waits for a really quiet moment.
    pub fn palier(&mut self, id: u64, n: u8) { let Some(web) = self.web_de(id) else { return }; match n { 1 => self.serre(false), _ => { cdp(&web, "HeapProfiler.collectGarbage", json!({}), Box::new(|_| {})); self.memoire(id, true) } } self.note(&format!("palier {n}")) }
    /// After a load, step by step, and only while nobody touches anything. The last step is brief: kept low, the engine would read everything again at the first scroll.
    pub fn range_tic(&mut self) {
        let Some((id, fini, n, la)) = self.x.range else { return }; let calme = unsafe { let mut i = LASTINPUTINFO { cbSize: size_of::<LASTINPUTINFO>() as u32, dwTime: 0 }; let _ = GetLastInputInfo(&mut i); windows::Win32::System::SystemInformation::GetTickCount().wrapping_sub(i.dwTime) / 1000 };
        if n == 2 { if calme < 2 || la.elapsed().as_secs() >= 3 { self.x.range = None; if self.x.leger == 0 { self.memoire(id, false) } self.note("rangee") } return } if self.x.leger > 0 || !self.montree(id) { self.x.range = None; return }
        let (attend, repos) = [(8, 2), (30, 8)][n as usize]; if fini.elapsed().as_secs() < attend || calme < repos || self.x.insp.is_some() || self.t(id).is_none_or(|t| t.ch || t.son == 1) { return } self.palier(id, n + 1); self.x.range = Some((id, fini, n + 1, Instant::now()))
    }
    /// Window left for another program: the visible page gives back what it can. Minimized, it is no longer drawn either. A page that plays sound is left alone.
    pub fn absence_tic(&mut self) {
        if super::ia::ici() { return }
        #[cfg(feature = "essai")] if self.x.main { return }
        let (devant, reduite) = unsafe { let mut p = 0; GetWindowThreadProcessId(GetForegroundWindow(), Some(&mut p)); (p == GetCurrentProcessId(), IsIconic(self.h).as_bool()) }; if devant && !reduite { self.x.absence = 0; return self.revient() } self.x.absence += 1; let reduite = reduite || !self.plein && self.x.absence >= 5 && self.couverte();
        // No longer hidden, without being clicked: drawn again
        if !reduite && self.x.leger == 2 { self.revient() } if !reduite && self.x.absence >= 5 { self.fige() }
        let but = if reduite && self.x.absence >= 5 { 2 } else if !reduite && self.x.absence >= 60 { 1 } else { return }; if self.x.leger == but || but == 1 && self.x.leger == 2 { return } if self.x.insp.is_some() || self.ong.iter().any(|t| self.montree(t.id) && (t.son == 1 || t.ch)) { return }
        self.x.leger = but; self.note(&format!("allegee {but}")); let l: Vec<u64> = self.ong.iter().filter(|t| self.montree(t.id) && self.pip != Some(t.id)).map(|t| t.id).collect(); for i in l { if let Some(v) = self.t(i).and_then(|t| t.vue.as_ref()) { unsafe { if but == 2 { let _ = v.ctl.SetIsVisible(false); } if let Ok(x) = v.web.cast::<ICoreWebView2_19>() { let _ = x.SetMemoryUsageTargetLevel(COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_LOW); } } } } self.serre(but == 2)
    }
    /// Back in the window: everything as before, at once.
    pub fn revient(&mut self) { self.defige(); if std::mem::take(&mut self.x.leger) == 0 { return } self.note("revenue"); let l: Vec<u64> = self.ong.iter().filter(|t| self.montree(t.id)).map(|t| t.id).collect(); for i in l { if let Some(v) = self.t(i).and_then(|t| t.vue.as_ref()) { unsafe { let _ = v.ctl.SetIsVisible(true); if let Ok(x) = v.web.cast::<ICoreWebView2_19>() { let _ = x.SetMemoryUsageTargetLevel(COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_NORMAL); } } } } }
    pub fn vues(&mut self) { if self.x.leger == 2 { return } let l: Vec<(u64, bool, Option<bool>, bool)> = self.ong.iter().map(|t| (t.id, self.montree(t.id), t.vue.as_ref().map(|v| unsafe { oui!(|b: &mut BOOL| v.ctl.IsVisible(b)) }), t.nait.is_some() || t.veut)).collect(); let mut change = false;
        for (i, veut, vue, vient) in l { match (veut, vue) { (true, Some(false)) => { if let Some(t) = self.t(i) { t.gele = false; t.vu = Instant::now(); if let Some(v) = &t.vue { unsafe { let _ = v.ctl.SetIsVisible(true); if let Ok(x) = v.web.cast::<ICoreWebView2_19>() { let _ = x.SetMemoryUsageTargetLevel(COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_NORMAL); } } } } change = true } (false, Some(true)) => { self.quitte(i); change = true } (true, None) if i != self.act && !vient => { if let Some(t) = self.t(i) { t.ch = true } self.naitre(i) } _ => {} } } if change { self.place() } }
    /// `a`: a page to put beside the visible one, or nothing to choose one, or to separate them.
    pub fn cote(&mut self, a: &str) {
        if a.is_empty() && self.paire().is_some() { self.x.deux = None; self.place(); return } if interne(&self.cur().url) { return self.dire("Ouvre d’abord une page web") } if self.scene.trou[2] < 520.0 { return self.dire("La fenêtre est trop étroite pour deux pages") } let act = self.act;
        if a == "neuve" { let u = store::racine(&self.st.set.engine); let (f, p) = { let t = self.cur(); (t.fil, t.prive) }; let id = self.ajoute(u, Some(f), p); self.x.deux = Some((act, id)); self.sale = true; return self.apres_cote() }
        if let Ok(n) = a.parse::<u64>() { if n == act || self.ong.iter().find(|t| t.id == n).is_none_or(|t| interne(&t.url)) { return self.dire("Choisis une autre page web") } self.x.deux = Some((act, n)); return self.apres_cote() }
        let mut l = vec![ent("cote\tneuve", "Nouvelle recherche à côté", "", "loupe")]; for t in self.ong.iter().filter(|t| t.id != act && t.esp == self.esp && !interne(&t.url)).take(12) { l.push(ent(&format!("cote\t{}", t.id), &titre_vu(t), &hote(&t.url), "deux")) } let (w, h) = self.taille(); self.ouvre_pan(Pan::Liste(l), w - 300.0, h - 70.0)
    }
    pub fn apres_cote(&mut self) { self.x.part = 0.5; self.sale = true; self.vues(); self.place() }

    // --- Password generator and check
    pub fn mdp_genere(&mut self) { let s = Secret { url: String::new(), nom: String::new(), mdp: neuf(20) }; if s.mdp.is_empty() { return self.dire("Windows n’a pas fourni de hasard") } self.secret_copie(&s.mdp, "Nouveau mot de passe copié : il sera effacé du presse-papiers dans 30 secondes") }

    // --- Encrypted backup
    pub fn sauve_phrase(&mut self) { self.x.phrase = Phrase::Rien; self.invite(Inv::Phrase, "") }
    /// The passphrase was typed: a first time, a second time, or to open a backup.
    pub fn phrase_dite(&mut self, q: String) { let q = Secret { url: String::new(), nom: String::new(), mdp: q }; match std::mem::take(&mut self.x.phrase) {
        Phrase::Ouvre(b) => self.restaure(&b, &q.mdp), Phrase::Rien if q.mdp.is_empty() => {} Phrase::Rien => if q.mdp.chars().count() < 12 { self.dire("Trop courte : douze caractères au moins"); self.invite(Inv::Phrase, "") } else { self.x.phrase = Phrase::Encore(q); self.invite(Inv::PhraseEncore, "") }
        Phrase::Encore(p) => if p.mdp != q.mdp { self.dire("Les deux phrases ne sont pas les mêmes : rien n’a été sauvegardé") } else { self.sauve(&p.mdp) } } }
    fn sauve(&mut self, phrase: &str) {
        let j = json!({ "souffle": VERSION, "reglages": self.st.set, "favoris": self.st.marks, "droits": self.x.droits }); let mut b = serde_json::to_vec(&j).unwrap_or_default(); let c = Clair(serde_json::to_vec(&self.coffre()).unwrap_or_default()); let mut t = Clair((b.len() as u64).to_le_bytes().to_vec()); t.0.append(&mut b); t.0.extend(&c.0); let Some(f) = crate::sec::sauve(&t.0, phrase) else { return self.dire("Le chiffrement a échoué : rien n’a été sauvegardé") };
        if let Some(p) = choisit(self.h, "Enregistrer la sauvegarde", "Sauvegarde Souffle|*.souffle", Some(("Sauvegarde Souffle.souffle", "souffle"))) { let ok = std::fs::write(&p, f).is_ok(); self.dire(if ok { "Sauvegarde enregistrée. Sans la phrase secrète, elle est illisible." } else { "Le fichier n’a pas pu être écrit" }) } }
    pub fn restaure_choisit(&mut self) { let Some(p) = choisit(self.h, "Choisir une sauvegarde", "Sauvegarde Souffle|*.souffle", None) else { return }; if std::fs::metadata(&p).is_ok_and(|m| m.len() > 64 << 20) { return self.dire("Ce fichier n’est pas une sauvegarde de Souffle") } let b = std::fs::read(&p).unwrap_or_default(); if !b.starts_with(b"SFSAVE1\0") { return self.dire("Ce fichier n’est pas une sauvegarde de Souffle") } self.x.phrase = Phrase::Ouvre(b); self.invite(Inv::PhraseOuvre, "") }
    fn restaure(&mut self, b: &[u8], phrase: &str) {
        let Some(t) = crate::sec::rouvre(b, phrase).map(Clair) else { return self.dire("Phrase incorrecte, ou fichier abîmé") }; let lu = (|| { let n = u64::from_le_bytes(t.0.get(..8)?.try_into().ok()?) as usize; let j: Value = serde_json::from_slice(t.0.get(8..8usize.checked_add(n)?)?).ok()?; let s: Vec<Secret> = serde_json::from_slice(t.0.get(8 + n..)?).ok()?; Some((j, s)) })(); let Some((mut j, s)) = lu else { return self.dire("Ce fichier n’est pas une sauvegarde de Souffle") };
        if !self.confirme("Restaurer cette sauvegarde ?\n\nLes réglages sont remplacés. Les favoris, les mots de passe et les autorisations s’ajoutent à ceux de ce PC.") { return }
        if let Ok(mut r) = serde_json::from_value::<Settings>(j["reglages"].take()) { r.accueilli = true; r.extensions = self.st.set.extensions; r.ia = self.st.set.ia; r.maj_vue = self.st.set.maj_vue; r.listes_vue = self.st.set.listes_vue; self.st.set = r; langue::choisit(&self.st.set.langue) }
        let mut nf = 0; for m in serde_json::from_value::<Vec<Bookmark>>(j["favoris"].take()).unwrap_or_default() { if (m.url.starts_with("http://") || m.url.starts_with("https://")) && !self.st.is_marked(&m.url) { self.st.marks.push(m); nf += 1 } } self.st.save_marks();
        for d in serde_json::from_value::<Vec<Droit>>(j["droits"].take()).unwrap_or_default() { if DROITS.iter().any(|x| x.0 == d.quoi) && !self.x.droits.iter().any(|x| x.site == d.site && x.quoi == d.quoi) { self.x.droits.push(d) } } self.st.write("droits.json", &self.x.droits);
        let mut v = self.coffre(); let mut ns = 0; for s in s { let h = hote(&s.url); if !v.iter().any(|x| hote(&x.url) == h && x.nom == s.nom) { v.push(s); ns += 1 } } if ns > 0 && !self.range(&v) { return } drop(v); self.regle(); self.dire(&format!("Restauré : {nf} favoris, {ns} mots de passe"))
    }

    // --- Translation, on this PC
    /// Translates the page, restores the original, or stops a translation in progress.
    pub fn traduit(&mut self, de: &str) {
        let id = self.act; if let Some(t) = self.x.trad.take() { self.x.traduites.insert(t.tab, t.ctx); if t.tab != id { self.note("traduction laissee") } } let Some(web) = self.web_de(id) else { return self.dire("Ouvre une page web pour la traduire") };
        if !de.is_empty() { let Some((i, ctx)) = self.x.langue_de.take().filter(|x| x.0 == id) else { return }; return self.trad_prepare(i, ctx, de) }
        if let Some(ctx) = self.x.traduites.remove(&id) { calcule(&web, ctx, "souffle.rend()".into(), Box::new(|_| {})); return self.dire("Texte d’origine rétabli") }
        isole(&web, "souffle-traduction", Box::new(move |w, c| { let Some(c) = c else { return envoie(Msg::Plus(Ev::Langue(id, None))) }; calcule(&w, c, format!("{PAGE_T};souffle.langue()"), Box::new(move |v| envoie(Msg::Plus(Ev::Langue(id, v.map(|v| (c, v.as_str().unwrap_or("").to_string()))))))) }))
    }
    fn trad_langue(&mut self, id: u64, r: Option<(i64, String)>) {
        if id != self.act { return } let Some((ctx, l)) = r else { return self.dire("Cette page ne peut pas être traduite") }; self.note(&format!("langue {l}")); let l = match l.as_str() { "no" | "nn" => "nb".into(), l => l.to_string() }; if traduit::nom(&l).is_some() && l != langue::code() { return self.trad_prepare(id, ctx, &l) }
        self.x.langue_de = Some((id, ctx)); if l == langue::code() { self.dire("Cette page est déjà dans ta langue") } let v = traduit::LANGUES.iter().filter(|x| x.0 != langue::code()).take(16).map(|x| ent(&format!("traduire\t{}", x.0), x.1, "", "langue")).collect(); let (l, h) = self.taille(); self.ouvre_pan(Pan::Liste(v), l - 300.0, h - 70.0)
    }
    fn trad_prepare(&mut self, tab: u64, ctx: i64, de: &str) {
        let vers = langue::code(); let d = dir_trad(); let p = traduit::paires(de, vers); let manque = p.iter().filter(|p| !traduit::presente(&d, p)).count(); let pret = manque == 0 && traduit::moteur_la(&d);
        if !pret { if self.st.set.pare_feu == "coupe" { return self.dire("Réseau coupé") } let (a, b) = (tr(traduit::nom(de).unwrap_or(de)).into_owned(), tr(traduit::nom(vers).unwrap_or(vers)).into_owned()); if !self.confirme(&format!("Traduire {a} → {b} ?\n\nSouffle doit d’abord télécharger environ {} Mo auprès de Mozilla et de npm, une seule fois.\n\nLa traduction se fait ensuite sur ce PC : le texte des pages n’est envoyé à personne.", manque * 26 + 2)) { return } }
        self.x.n += 1; self.x.trad = Some(Trad { n: self.x.n, tab, ctx, de: de.into(), vers: vers.into(), attend: true, vue: None, reste: Default::default(), cours: vec![], total: 0, faits: 0 }); if pret { self.trad_demarre() } else { self.dire("Téléchargement de la traduction…"); traduit::recupere(self.h.0 as isize, TRAD, d, p) } self.sale = true
    }
    fn trad_demarre(&mut self) { unsafe {
        let Some(t) = &mut self.x.trad else { return }; if !std::mem::take(&mut t.attend) { return } let n = t.n; traduit::prepare(&dir_trad()); let Some(env) = self.env.clone() else { self.x.trad = None; return }; let Ok(hv) = CreateWindowExW(WINDOW_EX_STYLE(0), w!("SouffleVue"), None, WS_CHILD, 0, 0, 10, 10, Some(self.h), None, None, None) else { return }; let hh = hv.0 as isize;
        let fin = CreateCoreWebView2ControllerCompletedHandler::create(Box::new(move |_, c| { envoie(Msg::Plus(Ev::Ne(n, HWND(hh as _), c))); Ok(()) })); let r = (|| { let e: ICoreWebView2Environment10 = env.cast()?; let o = e.CreateCoreWebView2ControllerOptions()?; o.SetProfileName(w!("Traducteur"))?; o.SetIsInPrivateModeEnabled(true)?; e.CreateCoreWebView2ControllerWithOptions(hv, &o, &fin) })(); if r.is_err() { let _ = DestroyWindow(hv); self.x.trad = None }
    } }
    fn trad_nee(&mut self, n: u64, h: HWND, c: Option<ICoreWebView2Controller>) { unsafe {
        let Some(c) = c else { let _ = DestroyWindow(h); self.x.trad = None; return self.dire("La traduction n’a pas pu démarrer") }; let Ok(web) = c.CoreWebView2() else { return }; let vue = Vue { ctl: c.clone(), web: web.clone(), h }; let Some(t) = self.x.trad.as_mut().filter(|t| t.n == n) else { return }; let env = self.env.clone();
        // This page never leaves its folder: the rest of the network is closed to it
        let r = (|| -> R<()> { let mut j = 0i64; c.SetIsVisible(false)?; let s = web.Settings()?; s.SetIsWebMessageEnabled(true)?; s.SetAreHostObjectsAllowed(false)?; s.SetAreDevToolsEnabled(false)?; web.cast::<ICoreWebView2_3>()?.SetVirtualHostNameToFolderMapping(&w(HOTE_T), &w(&dir_trad().to_string_lossy()), COREWEBVIEW2_HOST_RESOURCE_ACCESS_KIND_DENY_CORS)?;
            web.AddWebResourceRequestedFilter(w!("*"), COREWEBVIEW2_WEB_RESOURCE_CONTEXT_ALL)?; web.add_WebResourceRequested(&WebResourceRequestedEventHandler::create(Box::new(move |_, a| { let Some(a) = a else { return Ok(()) }; let r = a.Request()?; let u = lis!(|p: &mut PWSTR| r.Uri(p)); if !u.starts_with(&format!("https://{HOTE_T}/")) && !u.starts_with("blob:") { if let Some(e) = &env { a.SetResponse(&e.CreateWebResourceResponse(None, 403, w!("Bloque"), w!(""))?)?; } } Ok(()) })), &mut j)?;
            web.add_WebMessageReceived(&WebMessageReceivedEventHandler::create(Box::new(move |_, a| { if let Some(a) = a { if lis!(|p: &mut PWSTR| a.Source(p)).starts_with(&format!("https://{HOTE_T}/")) { envoie(Msg::Plus(Ev::Mot(lis!(|p: &mut PWSTR| a.WebMessageAsJson(p))))) } } Ok(()) })), &mut j)?; web.Navigate(&w(&format!("https://{HOTE_T}/traducteur.html"))) })(); if r.is_err() { self.x.trad = None; return } t.vue = Some(vue);
    } }
    fn trad_mot(&mut self, s: &str) {
        let Ok(mut v) = serde_json::from_str::<Value>(s) else { return }; let Some(t) = &self.x.trad else { return }; let (n, ctx) = (t.n, t.ctx); let Some(web) = self.web_de(t.tab) else { self.x.trad = None; return }; self.note(&format!("traducteur {}", s.chars().take(120).collect::<String>()));
        if v["pret"] == 1 { return calcule(&web, ctx, "souffle.ramasse()".into(), Box::new(move |v| envoie(Msg::Plus(Ev::Blocs(n, v.and_then(|v| serde_json::from_value(v).ok())))))) } if v["n"].as_u64() != Some(n) { return }
        let r: Option<Vec<String>> = serde_json::from_value(v["r"].take()).ok(); match r { Some(r) if r.len() == t.cours.len() => calcule(&web, ctx, format!("souffle.pose({},{});1", json!(t.cours), json!(r)), Box::new(move |v| envoie(Msg::Plus(Ev::Posee(n, v.is_some()))))), _ => { self.x.trad = None; self.dire("La traduction s’est interrompue") } }
    }
    fn trad_blocs(&mut self, n: u64, l: Option<Vec<usize>>) { let Some(t) = self.x.trad.as_mut().filter(|t| t.n == n) else { return }; let l = l.unwrap_or_default(); t.total = l.len(); if l.is_empty() { self.x.trad = None; return self.dire("Rien à traduire sur cette page") }
        // Small batches first: the top of the page changes at once
        let mut i = 0; let mut k = 6; while i < l.len() { let f = (i + k).min(l.len()); t.reste.push_back(l[i..f].to_vec()); i = f; k = (k * 2).min(40) } self.trad_suite() }
    fn trad_suite(&mut self) { let Some(t) = &mut self.x.trad else { return }; let (n, ctx, tab) = (t.n, t.ctx, t.tab); let Some(l) = t.reste.pop_front() else { let t = self.x.trad.take().unwrap(); self.x.traduites.insert(tab, ctx); let f = |c: &str| tr(traduit::nom(c).unwrap_or("")).into_owned(); self.sale = true; return self.dire(&format!("Page traduite : {} → {}", f(&t.de), f(&t.vers))) }; let js = format!("souffle.lit({})", json!(l)); t.cours = l; let Some(web) = self.web_de(tab) else { self.x.trad = None; return }; calcule(&web, ctx, js, Box::new(move |v| envoie(Msg::Plus(Ev::Textes(n, v.and_then(|v| serde_json::from_value(v).ok())))))) }
    fn trad_textes(&mut self, n: u64, l: Option<Vec<String>>) { let Some(t) = self.x.trad.as_ref().filter(|t| t.n == n) else { return }; let (Some(l), Some(v)) = (l, &t.vue) else { self.x.trad = None; return }; let _ = unsafe { v.web.PostWebMessageAsJson(&w(&json!({ "n": n, "de": t.de, "vers": t.vers, "t": l }).to_string())) }; }
    fn trad_posee(&mut self, n: u64, ok: bool) { let Some(t) = self.x.trad.as_mut().filter(|t| t.n == n) else { return }; if !ok { self.x.trad = None; return } t.faits += t.cours.len(); self.trad_suite() }
    pub fn trad_vide(&mut self) { self.x.trad = None; let _ = std::fs::remove_dir_all(dir_trad()); self.dire("Traductions supprimées de ce PC") }

    // --- Bookmark folders
    pub fn fav_ordre(&mut self, o: &str, a: &str) {
        let n = a.split(':').next().and_then(|n| n.parse::<usize>().ok()).unwrap_or(usize::MAX); let ds = self.st.dossiers();
        match o {
            "fav-ranger" => { if n >= self.st.marks.len() { return } let ici = self.st.marks[n].dossier.clone(); let mut l = vec![ent(&format!("fav-neuf\t{n}"), "Nouveau dossier", "", "plus")]; if !ici.is_empty() { l.push(ent(&format!("fav-dans\t{n}:-"), "Hors dossier", "", "star")) } l.extend(ds.iter().enumerate().filter(|d| *d.1 != ici).take(16).map(|(k, d)| ent(&format!("fav-dans\t{n}:{k}"), &brut(&d.replace(SEP, " › ")), "", "dossier"))); let r = self.zone_de(&format!("fav-ranger\t{n}"), 0).unwrap_or([300.0, 200.0, 0.0, 0.0]); self.ouvre_pan(Pan::Liste(l), r[0] - 100.0, r[1] + 38.0) }
            "fav-dans" => { let d = a.split_once(':').and_then(|x| x.1.parse::<usize>().ok()).and_then(|k| ds.get(k).cloned()).unwrap_or_default(); if let Some(m) = self.st.marks.get_mut(n) { m.dossier = d; self.st.save_marks() } }
            "fav-neuf" => self.invite(Inv::Dossier(n), ""), "dos-nom" => if let Some(d) = ds.get(n) { let t = d.rsplit(SEP).next().unwrap_or("").to_string(); self.invite(Inv::DossierNom(n), &t) },
            "dos-plier" => if let Some(d) = ds.get(n) { let v = &mut self.st.set.fav_ouverts; if let Some(i) = v.iter().position(|x| x == d) { v.remove(i); } else { v.push(d.clone()) } self.st.save_settings() },
            "dos-retirer" => if let Some(d) = ds.get(n).cloned() { if self.confirme(&format!("Supprimer le dossier « {} » ?\n\nSes favoris sont gardés, dans le dossier au-dessus.", d.rsplit(SEP).next().unwrap_or(""))) { let haut = d.rsplit_once(SEP).map_or("", |x| x.0).to_string(); self.dos_change(&d, &haut) } }
            "fav-trier" => { self.st.marks.sort_by_cached_key(|m| m.title.to_lowercase()); self.st.save_marks(); self.dire("Favoris triés par nom") }
            "monter" => { if n < self.st.marks.len() { let d = self.st.marks[n].dossier.clone(); if let Some(j) = self.st.marks[..n].iter().rposition(|m| m.dossier == d) { self.st.marks.swap(n, j); self.st.save_marks() } } } _ => {} }
        self.sale = true }
    fn dos_change(&mut self, de: &str, vers: &str) { let p = format!("{de}{SEP}"); let f = |d: &str| if d == de { Some(vers.to_string()) } else { d.strip_prefix(&p).map(|r| r.split(SEP).fold(vers.to_string(), |d, n| import::sous(&d, n))) }; for m in &mut self.st.marks { if let Some(n) = f(&m.dossier) { m.dossier = n } } for d in &mut self.st.set.fav_ouverts { if let Some(n) = f(d) { *d = n } } self.st.set.fav_ouverts.retain(|d| !d.is_empty()); self.st.save_marks(); self.st.save_settings(); self.sale = true }
    pub fn dos_nomme(&mut self, i: Inv, q: &str) { if q.is_empty() { return } match i { Inv::Dossier(n) => { let d = q.split('/').fold(String::new(), |d, n| import::sous(&d, n)); if let Some(m) = self.st.marks.get_mut(n) { m.dossier = d.clone(); self.st.save_marks() } if !self.st.set.fav_ouverts.contains(&d) { self.st.set.fav_ouverts.push(d); self.st.save_settings() } } Inv::DossierNom(n) => if let Some(d) = self.st.dossiers().get(n).cloned() { let v = import::sous(d.rsplit_once(SEP).map_or("", |x| x.0), q); if v != d { self.dos_change(&d, &v) } }, _ => {} } }
}
/// Listens to the world Souffle adds to each page, which the page cannot see.
fn garde(id: u64, web: &ICoreWebView2) -> Option<ICoreWebView2DevToolsProtocolEventReceiver> { unsafe {
    let r = web.GetDevToolsProtocolEventReceiver(w!("Runtime.bindingCalled")).ok()?; let mut j = 0i64; r.add_DevToolsProtocolEventReceived(&DevToolsProtocolEventReceivedEventHandler::create(Box::new(move |_, a| { if let Some(a) = a { let s = lis!(|p: &mut PWSTR| a.ParameterObjectAsJson(p)); if let Ok(mut v) = serde_json::from_str::<Value>(&s) { if v["name"] == "souffleGarde" { if let Value::String(p) = v["payload"].take() { if p.len() < 60_000 { envoie(Msg::Plus(Ev::Secret(id, p))) } } } } } Ok(()) })), &mut j).ok()?;
    // Each new document gets a world of its own; the binding only exists there
    web.cast::<ICoreWebView2>().ok()?.add_ContentLoading(&ContentLoadingEventHandler::create(Box::new(move |_, _| { envoie(Msg::Plus(Ev::Page(id))); Ok(()) })), &mut j).ok()?; cdp(web, "Page.enable", json!({}), Box::new(|_| {})); Some(r)
} }
/// Strong password, or nothing if Windows gives no randomness.
fn neuf(n: usize) -> String { let mut ok = true; let mut a = || { let mut b = [0u8; 1]; ok &= crate::sec::alea(&mut b); if !ok { 7 } else { b[0] } }; let mut g = [0u8; 512]; if !crate::sec::alea(&mut g) { return String::new() } let mut i = 0; let m = mot_de_passe(n, &mut || { i += 1; if i <= g.len() { g[i - 1] } else { a() } }); for b in &mut g { unsafe { std::ptr::write_volatile(b, 0) } } if ok { m } else { String::new() } }
/// Bytes holding secrets in clear, erased when dropped.
struct Clair(Vec<u8>); impl Drop for Clair { fn drop(&mut self) { for b in &mut self.0 { unsafe { std::ptr::write_volatile(b, 0) } } } }
/// Opens in the page a JavaScript world it cannot see.
pub fn isole(web: &ICoreWebView2, nom: &'static str, f: Box<dyn FnOnce(ICoreWebView2, Option<i64>)>) { let w2 = web.clone(); cdp(web, "Page.getFrameTree", json!({}), Box::new(move |v| { let Some(i) = v.and_then(|v| v["frameTree"]["frame"]["id"].as_str().map(String::from)) else { return f(w2, None) }; let w3 = w2.clone(); cdp(&w2, "Page.createIsolatedWorld", json!({ "frameId": i, "worldName": nom }), Box::new(move |v| f(w3, v.and_then(|v| v["executionContextId"].as_i64())))) })) }
