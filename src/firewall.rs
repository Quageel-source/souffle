//! Firewall: decides the fate of every request Chromium is about to send.
use crate::{adblock, store};
use std::{collections::{HashMap, HashSet, VecDeque}, net::IpAddr};
use url::Url;

#[derive(serde::Serialize)]
pub struct Entree { pub t: u64, pub page: String, pub dest: String, pub why: &'static str, pub n: u32, pub grave: bool }
#[derive(Default)]
pub struct PareFeu { pub mode: String, pub pubs: bool, pub images: bool, pub permis: HashSet<String>, pub bloque: HashSet<String>, pub http_ok: HashSet<String>, pub quarantaine: HashSet<String>, pub journal: VecDeque<Entree>, pages: HashMap<u64, Page>, pub listes: Option<crate::listes::Listes> }
struct Page { url: Url, refus: u32, fautes: u32 }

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
    /// Page `id` starts loading `u`.
    pub fn page(&mut self, id: u64, u: &str) { if let Ok(url) = Url::parse(u) { let f = self.pages.get(&id).filter(|p| site(&p.url) == site(&url)).map_or(0, |p| p.fautes); self.pages.insert(id, Page { url, refus: 0, fautes: f }); } }
    /// Known ad network or tracker: the small built-in list, then the public lists and their exceptions.
    fn pub_(&self, page: &str, h: &str, u: &Url) -> bool { let l = self.listes.as_ref(); let ici = adblock::blocked(h); if !ici && l.is_none() { return false } let c = u.query().map_or_else(|| u.path().to_string(), |q| format!("{}?{q}", u.path())); if ici { return l.is_none_or(|l| !l.excepte(page, h, &c)) } l.is_some_and(|l| l.bloque(page, h, &c)) }
    pub fn oublie(&mut self, id: u64) { self.pages.remove(&id); }
    pub fn refus(&self, id: u64) -> u32 { self.pages.get(&id).map_or(0, |p| p.refus) }
    /// Main navigation: only the user's choices and the quarantine count.
    pub fn navigue(&mut self, u: &Url) -> Result<(), &'static str> {
        let h = hote(u); let r = if self.mode == "coupe" { "Réseau coupé" } else if liste(&self.bloque, &h) { "Domaine bloqué par toi" } else if liste(&self.quarantaine, &h) { "Site en quarantaine" } else { return Ok(()) };
        self.note(None, &h, r, false); Err(r)
    }
    /// Request from a page. `image`: it is an image.
    pub fn demande(&mut self, id: u64, u: &str, image: bool) -> Result<(), &'static str> {
        if !u.starts_with("http") && !u.starts_with("ws") { return Ok(()) }
        let Ok(u) = Url::parse(u) else { return Ok(()) }; let h = hote(&u);
        let (tiers, public, hp) = match self.pages.get(&id) { Some(p) => (site(&p.url) != site(&u), !local(&p.url), hote(&p.url)), None => (false, true, String::new()) };
        let port = u.port_or_known_default().unwrap_or(0);
        let (why, grave) = if self.mode == "coupe" { ("Réseau coupé", false) }
            else if liste(&self.bloque, &h) { ("Domaine bloqué par toi", false) }
            else if liste(&self.quarantaine, &h) || liste(&self.quarantaine, &hp) { ("Site en quarantaine", false) }
            else if public && !hp.is_empty() && local(&u) { ("Accès au réseau local", true) }
            else if tiers && matches!(port, 1..=79 | 110 | 111 | 135..=139 | 143 | 389 | 445 | 465 | 514 | 587 | 993 | 995 | 3306 | 3389 | 5432 | 5900 | 6379 | 6667 | 27017) { ("Port inhabituel", true) }
            else if liste(&self.permis, &h) || liste(&self.permis, &hp) { return Ok(()) }
            else if image && !self.images { ("Images désactivées", false) }
            else if self.pubs && tiers && self.pub_(&hp, &h, &u) { ("Publicité ou traceur", false) }
            else if tiers && ip(&u).is_some() && !local(&u) { ("Adresse IP brute", true) }
            else if self.mode == "strict" && tiers { ("Site tiers (mode strict)", false) }
            else { return Ok(()) };
        self.note(Some(id), &h, why, grave); Err(why)
    }
    /// Three serious faults put the site in quarantine until Souffle closes.
    fn note(&mut self, id: Option<u64>, dest: &str, why: &'static str, grave: bool) {
        let mut page = String::new(); let mut mise = None;
        if let Some(p) = id.and_then(|i| self.pages.get_mut(&i)) { page = hote(&p.url); p.refus += 1; if grave { p.fautes += 1; if p.fautes == 3 { mise = Some(site(&p.url)) } } }
        if let Some(e) = self.journal.iter_mut().rev().take(60).find(|e| e.page == page && e.dest == dest && e.why == why) { e.n += 1; e.t = store::now() }
        else { self.journal.push_back(Entree { t: store::now(), page, dest: dest.into(), why, n: 1, grave }); if self.journal.len() > 300 { self.journal.pop_front(); } }
        if let Some(s) = mise.filter(|s| !liste(&self.permis, s)) { self.quarantaine.insert(s.clone()); self.journal.push_back(Entree { t: store::now(), page: s.clone(), dest: s, why: "Site mis en quarantaine", n: 1, grave: true }) }
    }
}

#[cfg(test)]
mod essais {
    use super::*;
    fn pf() -> PareFeu { let mut p = PareFeu { mode: "normal".into(), pubs: true, images: true, ..Default::default() }; p.page(1, "https://www.exemple.fr/"); p }
    #[test] fn regles() {
        let mut p = pf(); assert!(p.demande(1, "https://cdn.exemple.fr/a.js", false).is_ok()); assert!(p.demande(1, "https://autre.com/a.js", false).is_ok());
        assert_eq!(p.demande(1, "https://www.google-analytics.com/a.js", false), Err("Publicité ou traceur"));
        assert_eq!(p.demande(1, "http://192.168.1.1/", false), Err("Accès au réseau local"));
        assert_eq!(p.demande(1, "http://[::1]/", false), Err("Accès au réseau local"));
        assert_eq!(p.demande(1, "https://8.8.8.8/", false), Err("Adresse IP brute"));
        assert_eq!(p.demande(1, "https://cdn.exemple.fr/a.js", false), Err("Site en quarantaine")); assert_eq!(p.refus(1), 5);
    }
    #[test] fn choix() {
        let mut p = pf(); p.permis.insert("google-analytics.com".into()); assert!(p.demande(1, "https://www.google-analytics.com/a.js", false).is_ok());
        assert_eq!(p.demande(1, "http://127.0.0.1/", false), Err("Accès au réseau local")); p.mode = "strict".into(); assert_eq!(p.demande(1, "https://autre.com/", false), Err("Site tiers (mode strict)"));
        p.mode = "coupe".into(); assert!(p.navigue(&Url::parse("https://a.fr").unwrap()).is_err());
        let mut p = pf(); p.page(2, "http://localhost:8000/"); assert!(p.demande(2, "http://127.0.0.1:9000/", false).is_ok()); p.images = false; assert!(p.demande(1, "https://autre.com/a.png", true).is_err());
    }
    #[test] fn domaines() { for (u, s) in [("https://a.b.exemple.fr", "exemple.fr"), ("https://www.bbc.co.uk", "bbc.co.uk"), ("https://www.sfr.fr", "sfr.fr"), ("https://x.github.io", "x.github.io"), ("https://1.2.3.4", "1.2.3.4")] { assert_eq!(site(&Url::parse(u).unwrap()), s) } }
}
