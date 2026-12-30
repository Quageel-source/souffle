//! Firewall: decides the fate of every request Chromium is about to send.
use crate::{adblock, listes::genre::*, store};
use std::{collections::{HashMap, HashSet, VecDeque}, net::IpAddr};
use url::Url;

#[derive(serde::Serialize)]
pub struct Entree { pub t: u64, pub page: String, pub dest: String, pub why: &'static str, pub n: u32, pub grave: bool }
#[derive(Default)]
pub struct PareFeu { pub mode: String, pub pubs: bool, pub images: bool, pub permis: HashSet<String>, pub bloque: HashSet<String>, pub http_ok: HashSet<String>, pub quarantaine: HashSet<String>, /// Sites whose certificate is not valid: their padlock stays open.
    pub faux: HashSet<String>, pub journal: VecDeque<Entree>, pages: HashMap<u64, Page>, vers: HashMap<u64, Url>, pub listes: Option<crate::listes::Listes>, /// Page the inspector is watching, and why each of its addresses was refused.
    pub suivi: Option<(u64, HashMap<String, &'static str>)>, /// Why each quarantined site is there: the last fault, and the address it aimed at.
    /// Window driven by an AI: private addresses the user agreed to.
    pub ia: bool, pub proches: HashSet<String>,
    pub causes: HashMap<String, (&'static str, String)>, /// Pages held back by the quarantine since the last call to `retenues`: page, then site.
    avis: Vec<(u64, String)> }
struct Page { url: Url, refus: u32, fautes: u32, vides: Vec<String> }

pub fn hote(u: &Url) -> String { u.host_str().unwrap_or("").trim_end_matches('.').to_ascii_lowercase() }
fn ip_privee(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(i) => { let o = i.octets(); i.is_private() || i.is_loopback() || i.is_link_local() || i.is_unspecified() || i.is_broadcast() || i.is_multicast() || o[0] == 0 || o[0] == 100 && (64..128).contains(&o[1]) || o[0] >= 240 }
        IpAddr::V6(i) => { if let Some(v4) = i.to_ipv4_mapped() { return ip_privee(v4.into()) } let s = i.segments(); i.is_loopback() || i.is_unspecified() || i.is_multicast() || s[0] & 0xfe00 == 0xfc00 || s[0] & 0xffc0 == 0xfe80 }
    }
}
fn ip(u: &Url) -> Option<IpAddr> { match u.host()? { url::Host::Ipv4(i) => Some(i.into()), url::Host::Ipv6(i) => Some(i.into()), _ => None } }
pub fn local(u: &Url) -> bool { let h = hote(u); ip(u).is_some_and(ip_privee) || h == "localhost" || [".localhost", ".local", ".lan", ".home", ".internal", ".home.arpa"].iter().any(|s| h.ends_with(s)) || !h.contains('.') && !h.contains(':') }
fn liste(l: &HashSet<String>, h: &str) -> bool { let mut h = h; loop { if l.contains(h) { return true } match h.find('.') { Some(i) => h = &h[i + 1..], None => return false } } }
/// Registrable domain, approximated: "example.fr", "example.co.uk".
pub fn site(u: &Url) -> String {
    let h = hote(u); if ip(u).is_some() { return h }
    let p: Vec<&str> = h.split('.').collect(); let n = p.len(); if n <= 2 { return h }
    let deux = p[n - 1].len() == 2 && matches!(p[n - 2], "co" | "com" | "org" | "net" | "gov" | "gob" | "edu" | "ac" | "or" | "ne" | "go" | "gouv" | "asso" | "ltd" | "plc") || matches!((p[n - 2], p[n - 1]), ("github", "io") | ("gitlab", "io") | ("pages", "dev") | ("workers", "dev") | ("vercel", "app") | ("netlify", "app") | ("web", "app") | ("herokuapp", "com") | ("blogspot", "com"));
    p[n - if deux { 3 } else { 2 }..].join(".")
}

impl PareFeu {
    pub fn regle(&mut self, s: &store::Settings) { self.mode = s.pare_feu.clone(); self.pubs = s.adblock; self.images = s.images; self.permis = s.allow.iter().cloned().collect(); self.bloque = s.block.iter().cloned().collect(); }
    /// Page `id` asks to go to `u`. Until the new document is really there, the old one is still alive: its requests go on being judged by its own address.
    pub fn part(&mut self, id: u64, u: &Url) { let mut u = u.clone(); u.set_fragment(None); self.vers.insert(id, u); }
    /// The document at `u` has replaced the previous one.
    pub fn page(&mut self, id: u64, u: &str) { self.vers.remove(&id); if let Ok(url) = Url::parse(u) { let f = self.pages.get(&id).filter(|p| site(&p.url) == site(&url)).map_or(0, |p| p.fautes); self.pages.insert(id, Page { url, refus: 0, fautes: f, vides: vec![] }); } }
    /// Known ad network or tracker: the small built-in list, then the public lists and their exceptions.
    fn pub_(&self, page: &str, h: &str, u: &Url, tiers: bool, g: u16) -> bool { let l = self.listes.as_ref(); if tiers && adblock::blocked(h) { return l.is_none_or(|l| !l.excepte(page, u.as_str(), h, tiers, g)) } l.is_some_and(|l| l.refuse(page, u.as_str(), h, tiers, g)) }
    /// Addresses of images and frames refused since the last call.
    pub fn vides(&mut self, id: u64) -> Vec<String> { self.pages.get_mut(&id).map(|p| std::mem::take(&mut p.vides)).unwrap_or_default() }
    /// Lists that apply to the elements of this page, unless the user allowed the site.
    pub fn voile(&self, page: &str) -> Option<&crate::listes::Listes> { if self.pubs && !liste(&self.permis, page) { self.listes.as_ref() } else { None } }
    pub fn oublie(&mut self, id: u64) { self.vers.remove(&id); self.pages.remove(&id); }
    pub fn refus(&self, id: u64) -> u32 { self.pages.get(&id).map_or(0, |p| p.refus) }
    /// Main navigation: only the user's choices and the quarantine count.
    pub fn navigue(&mut self, u: &Url) -> Result<(), &'static str> {
        let h = hote(u); let r = if self.mode == "coupe" { "Réseau coupé" } else if liste(&self.bloque, &h) { "Domaine bloqué par toi" } else if liste(&self.quarantaine, &h) { "Site en quarantaine" } else if self.ia && local(u) && !self.proches.contains(&h) { "Accès au réseau local" } else { return Ok(()) };
        self.note(None, &h, r, false); Err(r)
    }
    /// Request from a page. `g`: its kind, among those of the lists.
    pub fn demande(&mut self, id: u64, u: &str, g: u16) -> Result<(), &'static str> {
        if !u.starts_with("http") && !u.starts_with("ws") { return Ok(()) }
        let Ok(u) = Url::parse(u) else { return Ok(()) }; let h = hote(&u);
        // The document of the page itself: already judged by `navigue`
        if g == CADRE && self.mode != "coupe" && self.vers.get(&id) == Some(&u) { return Ok(()) }
        let (tiers, public, hp) = match self.pages.get(&id) { Some(p) => (site(&p.url) != site(&u), !local(&p.url), hote(&p.url)), None => (false, true, String::new()) };
        let port = u.port_or_known_default().unwrap_or(0);
        let (why, grave) = if self.mode == "coupe" { ("Réseau coupé", false) }
            else if liste(&self.bloque, &h) { ("Domaine bloqué par toi", false) }
            else if liste(&self.quarantaine, &h) || liste(&self.quarantaine, &hp) { if let Some(p) = self.pages.get(&id) { let a = (id, site(&p.url)); if self.quarantaine.contains(&a.1) && !self.avis.contains(&a) { self.avis.push(a) } } ("Site en quarantaine", false) }
            else if public && !hp.is_empty() && local(&u) { ("Accès au réseau local", true) }
            else if tiers && matches!(port, 1..=79 | 110 | 111 | 135..=139 | 143 | 389 | 445 | 465 | 514 | 587 | 993 | 995 | 3306 | 3389 | 5432 | 5900 | 6379 | 6667 | 27017) { ("Port inhabituel", true) }
            else if liste(&self.permis, &h) || liste(&self.permis, &hp) { return Ok(()) }
            else if g == IMAGE && !self.images { ("Images désactivées", false) }
            else if self.pubs && !hp.is_empty() && !(g == CADRE && self.pages.get(&id).is_some_and(|p| p.url == u)) && self.pub_(&hp, &h, &u, tiers, g) { ("Publicité ou traceur", false) }
            else if tiers && ip(&u).is_some() && !local(&u) { ("Adresse IP brute", true) }
            else if self.mode == "strict" && tiers { ("Site tiers (mode strict)", false) }
            else { return Ok(()) };
        if matches!(g, IMAGE | CADRE) { if let Some(p) = self.pages.get_mut(&id).filter(|p| p.vides.len() < 200) { p.vides.push(u.to_string()) } } if let Some(s) = self.suivi.as_mut().filter(|s| s.0 == id && s.1.len() < 3000) { let mut v = u.clone(); v.set_fragment(None); s.1.insert(v.into(), why); } self.note(Some(id), &h, why, grave); Err(why)
    }
    /// Quarantine decided in another window.
    pub fn isole(&mut self, s: &str, why: &'static str, dest: &str) { if !liste(&self.permis, s) && self.quarantaine.insert(s.into()) { self.causes.insert(s.into(), (why, dest.into())); } }
    /// Pages held back by the quarantine since the last call.
    pub fn retenues(&mut self) -> Vec<(u64, String)> { std::mem::take(&mut self.avis) }
    /// Out of quarantine, but not above suspicion: its faults are counted again from zero, and three more bring it back.
    pub fn libere(&mut self, s: &str) { self.quarantaine.remove(s); self.causes.remove(s); self.avis.retain(|a| a.1 != s); for p in self.pages.values_mut().filter(|p| site(&p.url) == s) { p.fautes = 0 } }
    /// Three serious faults put the site in quarantine until Souffle closes.
    fn note(&mut self, id: Option<u64>, dest: &str, why: &'static str, grave: bool) {
        let mut page = String::new(); let mut mise = None;
        if let Some(p) = id.and_then(|i| self.pages.get_mut(&i)) { page = hote(&p.url); p.refus += 1; if grave { p.fautes += 1; if p.fautes == 3 { mise = Some(site(&p.url)) } } }
        if let Some(e) = self.journal.iter_mut().rev().take(60).find(|e| e.page == page && e.dest == dest && e.why == why) { e.n += 1; e.t = store::now() }
        else { self.journal.push_back(Entree { t: store::now(), page, dest: dest.into(), why, n: 1, grave }); if self.journal.len() > 300 { self.journal.pop_front(); } }
        if let Some(s) = mise.filter(|s| !liste(&self.permis, s)) { self.quarantaine.insert(s.clone()); self.causes.insert(s.clone(), (why, dest.into())); if let Some(i) = id { self.avis.push((i, s.clone())) } self.journal.push_back(Entree { t: store::now(), page: s.clone(), dest: s, why: "Site mis en quarantaine", n: 1, grave: true }) }
    }
}

#[cfg(test)]
mod essais {
    use super::*;
    fn pf() -> PareFeu { let mut p = PareFeu { mode: "normal".into(), pubs: true, images: true, ..Default::default() }; p.page(1, "https://www.exemple.fr/"); p }
    #[test] fn regles() {
        let mut p = pf(); assert!(p.demande(1, "https://cdn.exemple.fr/a.js", SCRIPT).is_ok()); assert!(p.demande(1, "https://autre.com/a.js", SCRIPT).is_ok());
        assert_eq!(p.demande(1, "https://www.google-analytics.com/a.js", SCRIPT), Err("Publicité ou traceur"));
        assert_eq!(p.demande(1, "http://192.168.1.1/", SCRIPT), Err("Accès au réseau local"));
        assert_eq!(p.demande(1, "http://[::1]/", SCRIPT), Err("Accès au réseau local"));
        assert_eq!(p.demande(1, "https://8.8.8.8/", SCRIPT), Err("Adresse IP brute"));
        assert_eq!(p.demande(1, "https://cdn.exemple.fr/a.js", SCRIPT), Err("Site en quarantaine")); assert_eq!(p.refus(1), 5);
    }
    #[test] fn driven() {
        // An AI never reaches the local network by itself, not even through a redirection
        let mut p = pf(); let u = |s: &str| Url::parse(s).unwrap(); assert!(p.navigue(&u("http://192.168.1.1/")).is_ok()); p.ia = true; for s in ["http://192.168.1.1/", "http://localhost:3000/", "http://[::1]/", "http://routeur.lan/"] { assert!(p.navigue(&u(s)).is_err(), "{s}") } assert!(p.navigue(&u("https://exemple.fr/")).is_ok()); p.proches.insert("localhost".into()); assert!(p.navigue(&u("http://localhost:3000/")).is_ok() && p.navigue(&u("http://192.168.1.1/")).is_err());
    }
    #[test] fn release() {
        let mut p = pf(); let tape = |p: &mut PareFeu| for i in 1..4 { assert!(p.demande(1, &format!("http://192.168.1.{i}/"), SCRIPT).is_err()) }; assert!(p.retenues().is_empty()); tape(&mut p);
        // Told once, with the reason; another page of the same site is told in its turn, a page of another site is not
        assert_eq!(p.retenues(), vec![(1, "exemple.fr".to_string())]); assert_eq!(p.causes["exemple.fr"], ("Accès au réseau local", "192.168.1.3".to_string()));
        p.page(2, "https://m.exemple.fr/"); p.page(3, "https://autre.com/"); for i in 2..4 { for _ in 0..2 { assert!(p.demande(i, "https://m.exemple.fr/a.js", SCRIPT).is_err()) } } assert_eq!(p.retenues(), vec![(2, "exemple.fr".to_string())]);
        // Released: it works again, still cannot reach the local network, and three new faults bring the quarantine back
        p.libere("exemple.fr"); assert!(p.demande(1, "https://cdn.exemple.fr/a.js", SCRIPT).is_ok()); assert!(p.causes.is_empty()); tape(&mut p); assert_eq!(p.demande(1, "https://cdn.exemple.fr/a.js", SCRIPT), Err("Site en quarantaine"));
    }
    #[test] fn pending() {
        // A page that starts going to a local address, without ever arriving, gains no right over the local network
        let mut p = pf(); let l = Url::parse("http://localhost:9/#x").unwrap(); p.part(1, &l); assert!(p.demande(1, "http://localhost:9/", CADRE).is_ok()); assert_eq!(p.demande(1, "http://192.168.1.1/", SCRIPT), Err("Accès au réseau local")); assert_eq!(p.demande(1, "http://localhost:9/a", SCRIPT), Err("Accès au réseau local"));
        p.page(1, "http://localhost:9/"); assert!(p.demande(1, "http://127.0.0.1:9000/", SCRIPT).is_ok());
    }
    #[test] fn choix() {
        let mut p = pf(); p.permis.insert("google-analytics.com".into()); assert!(p.demande(1, "https://www.google-analytics.com/a.js", SCRIPT).is_ok());
        assert_eq!(p.demande(1, "http://127.0.0.1/", SCRIPT), Err("Accès au réseau local")); p.mode = "strict".into(); assert_eq!(p.demande(1, "https://autre.com/", SCRIPT), Err("Site tiers (mode strict)"));
        p.mode = "coupe".into(); assert!(p.navigue(&Url::parse("https://a.fr").unwrap()).is_err());
        let mut p = pf(); p.page(2, "http://localhost:8000/"); assert!(p.demande(2, "http://127.0.0.1:9000/", SCRIPT).is_ok()); p.images = false; assert!(p.demande(1, "https://autre.com/a.png", IMAGE).is_err());
    }
    #[test] fn domaines() { for (u, s) in [("https://a.b.exemple.fr", "exemple.fr"), ("https://www.bbc.co.uk", "bbc.co.uk"), ("https://www.sfr.fr", "sfr.fr"), ("https://x.github.io", "x.github.io"), ("https://1.2.3.4", "1.2.3.4")] { assert_eq!(site(&Url::parse(u).unwrap()), s) } }
}
