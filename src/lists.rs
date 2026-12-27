//! Public blocker lists: EasyList, EasyPrivacy and Liste FR, refreshed every four days.
//! They become one file: sorted hashes of whole domains, address rules found through one of their words, and elements to hide.
//! It is looked up in place: Windows only loads the useful pages, outside private memory.
use std::{collections::{HashMap, HashSet}, path::Path};
pub const SOURCES: [(&str, &str); 3] = [("EasyList", "https://easylist.to/easylist/easylist.txt"), ("EasyPrivacy", "https://easylist.to/easylist/easyprivacy.txt"), ("Liste FR", "https://easylist-downloads.adblockplus.org/liste_fr.txt")];
/// Below this, the answer is not a real list: the previous one stays in place.
pub const MINIMUM: usize = 20_000;
const MAGIE: &[u8; 8] = b"SFLIST2\0";
/// Kinds of request, one bit each.
pub mod genre { pub const SCRIPT: u16 = 1; pub const IMAGE: u16 = 2; pub const STYLE: u16 = 4; pub const XHR: u16 = 8; pub const CADRE: u16 = 16; pub const MEDIA: u16 = 32; pub const POLICE: u16 = 64; pub const PING: u16 = 128; pub const SOCKET: u16 = 256; pub const AUTRE: u16 = 512; pub const TOUS: u16 = 1023; }
use genre::*;
// Sections: domains, then index and text of refusals, of exceptions, of elements to hide, then simple generic names, complex generic selectors, and sites without hiding
const N: usize = 10; const TETE: usize = 24 + N * 16;

pub fn empreinte(s: &str) -> u64 { let mut h = 0xcbf2_9ce4_8422_2325u64; for b in s.bytes() { h = (h ^ b as u64).wrapping_mul(0x0100_0000_01b3) } h ^= h >> 32; h = h.wrapping_mul(0xd6e8_feb8_6659_fd93); h ^ h >> 32 }
fn domaine(s: &str) -> bool { s.contains('.') && s.len() < 254 && !s.starts_with('.') && !s.ends_with('.') && !s.contains("..") && s.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'.' || b == b'-') && !s.bytes().all(|b| b.is_ascii_digit() || b == b'.') }
fn dessous<'a>(h: &'a str, mut f: impl FnMut(&'a str) -> bool) -> bool { let mut h = h; loop { if f(h) { return true } match h.find('.') { Some(i) => h = &h[i + 1..], None => return false } } }
fn mot(b: u8) -> bool { b.is_ascii_alphanumeric() || b == b'%' }
/// Whole words of an address.
fn mots(u: &str) -> impl Iterator<Item = &str> { u.split(|c: char| !c.is_ascii() || !mot(c as u8)).filter(|m| m.len() > 1) }
/// The longest word a pattern is sure to find whole in an address; the most common ones only as a last resort.
fn clef(p: &str) -> Option<&str> {
    let b = p.as_bytes(); let (mut i, mut r): (usize, Option<(usize, &str)>) = (0, None);
    while i < b.len() { if !mot(b[i]) { i += 1; continue } let d = i; while i < b.len() && mot(b[i]) { i += 1 } let avant = d > 0 && b[d - 1] != b'*'; let apres = i < b.len() && b[i] != b'*'; let m = &p[d..i]; if !avant || !apres || m.len() < 2 { continue }
        let poids = if matches!(m, "com" | "net" | "org" | "www" | "http" | "https" | "js" | "html" | "php" | "images" | "img" | "static" | "cdn" | "api" | "assets" | "png" | "gif" | "jpg" | "css" | "ads" | "ad" | "js2") { 1 } else { m.len() + 10 }; if r.is_none_or(|r| poids > r.0) { r = Some((poids, m)) } } r.map(|r| r.1)
}
/// A network rule: pattern, kinds it covers, 1 third-party only or 2 first-party only, sites it applies to.
struct Regle { p: String, g: u16, tiers: u8, sites: String }
fn regle(l: &str) -> Option<Regle> {
    let (p, o) = match l.rfind('$') { Some(i) if l[i + 1..].bytes().next().is_some_and(|b| b.is_ascii_lowercase() || b == b'~') => (&l[..i], &l[i + 1..]), _ => (l, "") }; if p.len() < 4 || p.starts_with('/') && p.ends_with('/') && p.contains('\\') || p.contains(['\t', '\n', ' ']) || !p.is_ascii() { return None }
    let (mut oui, mut non, mut tiers, mut sites, mut autre) = (0u16, 0u16, 0u8, String::new(), false);
    for o in o.split(',').filter(|o| !o.is_empty()) { let (n, o) = match o.strip_prefix('~') { Some(o) => (true, o), None => (false, o) }; let g = match o { "script" => SCRIPT, "image" => IMAGE, "stylesheet" => STYLE, "xmlhttprequest" | "xhr" => XHR, "subdocument" => CADRE, "media" => MEDIA, "font" => POLICE, "ping" | "beacon" => PING, "websocket" => SOCKET, "other" | "object" => AUTRE, _ => 0 };
        if g != 0 { if n { non |= g } else { oui |= g } continue } match o { "third-party" | "3p" => tiers = if n { 2 } else { 1 }, "1p" | "first-party" => tiers = if n { 1 } else { 2 }, "all" | "important" | "match-case" => {} "popup" | "document" | "doc" if !n => autre = true, _ => match o.strip_prefix("domain=") { Some(d) => { sites = d.split('|').filter(|d| domaine(d.trim_start_matches('~'))).collect::<Vec<_>>().join(" "); if sites.is_empty() { return None } } None => return None } } }
    let g = if oui != 0 { oui } else if autre { return None } else { TOUS & !non }; Some(Regle { p: p.to_ascii_lowercase(), g, tiers, sites })
}
/// Selectors the engine itself does not know.
fn etranger(s: &str) -> bool { s.contains(['\t', '{', '}']) || s.len() > 400 || s.starts_with(['+', '^']) || [":-abp", ":has-text", ":matches", ":xpath", ":style(", ":remove(", ":upward(", ":contains(", ":watch", ":min-text", ":others", ":if("].iter().any(|x| s.contains(x)) }
fn simple(s: &str) -> bool { s.len() > 2 && s.starts_with(['.', '#']) && s[1..].bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_') }

#[derive(Default)] struct Tas { v: Vec<(u64, u32)>, t: String }
impl Tas { fn met(&mut self, k: &str, l: &str) { self.v.push((empreinte(k), self.t.len() as u32)); self.t += l; self.t.push('\n') } fn index(mut self) -> (Vec<u8>, Vec<u8>) { self.v.sort_unstable(); (self.v.iter().flat_map(|(h, o)| h.to_le_bytes().into_iter().chain(o.to_le_bytes())).collect(), self.t.into_bytes()) } }
/// Turns lists in Adblock format into a Souffle file.
pub fn fabrique(textes: &[String], date: u64) -> Option<Vec<u8>> {
    let mut b: HashSet<&str> = HashSet::new(); let (mut refus, mut exc) = (Tas::default(), Tas::default()); let mut sel: HashMap<&str, String> = HashMap::new(); let (mut noms, mut gen_, mut sans): (HashSet<&str>, String, HashSet<&str>) = Default::default();
    for l in textes.iter().flat_map(|t| t.lines()).map(str::trim) { if l.is_empty() || l.starts_with(['!', '[']) { continue }
        if let Some(i) = l.find('#') { let r = &l[i..]; if ["#?#", "#$#", "#@?#", "#@$#", "#%#", "#@%#"].iter().any(|x| r.starts_with(x)) { continue } let (sauf, s) = if let Some(s) = r.strip_prefix("#@#") { (true, s) } else if let Some(s) = r.strip_prefix("##") { (false, s) } else { ("".len() > 1, "") };
            if !s.is_empty() { if etranger(s) { continue } let d = &l[..i]; if d.is_empty() { if sauf { continue } if simple(s) { noms.insert(s); } else { gen_ += s; gen_.push('\n') } continue }
                let mut general = !sauf; for d in d.split(',') { let (n, d) = match d.strip_prefix('~') { Some(d) => (true, d), None => { general = false; (false, d) } }; if !domaine(d) { continue } let x = sel.entry(d).or_default(); if n != sauf { x.push('!') } *x += s; x.push('\t') } if general { if simple(s) { noms.insert(s); } else { gen_ += s; gen_.push('\n') } } continue } }
        if let Some(r) = l.strip_prefix("@@") { if let Some((p, o)) = r.rsplit_once('$') { if o.split(',').any(|o| matches!(o, "generichide" | "ghide" | "elemhide" | "ehide")) { if let Some(h) = p.strip_prefix("||").map(|h| h.trim_end_matches('^')).filter(|h| domaine(h)) { sans.insert(h); } continue } } if let Some(r) = regle(r) { if let Some(k) = clef(&r.p) { exc.met(k, &format!("{}\t{}\t{}\t{}", r.p, r.g, r.tiers, r.sites)) } } continue }
        if let Some((d, o)) = l.strip_prefix("||").and_then(|r| r.split_once('^')) { let ok = match o.strip_prefix('$') { None => o.is_empty(), Some(o) => o.split(',').all(|o| matches!(o, "third-party" | "3p" | "all" | "important" | "document" | "popup")) && o.contains(['r', 'a', 'd']) && !matches!(o, "popup" | "document" | "popup,third-party" | "third-party,popup" | "document,popup" | "popup,document") }; if ok && domaine(d) { b.insert(d); continue } }
        if let Some(r) = regle(l) { if let Some(k) = clef(&r.p) { refus.met(k, &format!("{}\t{}\t{}\t{}", r.p, r.g, r.tiers, r.sites)) } }
    }
    if b.len() < if cfg!(test) { 1 } else { MINIMUM } { return None }
    let tri = |i: &mut dyn Iterator<Item = &&str>| { let mut v: Vec<u64> = i.map(|d| empreinte(d)).collect(); v.sort_unstable(); v.dedup(); v.iter().flat_map(|x| x.to_le_bytes()).collect::<Vec<u8>>() }; let mut cache = Tas::default(); let mut d: Vec<_> = sel.into_iter().collect(); d.sort(); for (d, s) in d { cache.met(d, &s) }
    let (ri, rt) = refus.index(); let (ei, et) = exc.index(); let (ci, ct) = cache.index(); let sections: [Vec<u8>; N] = [tri(&mut b.iter()), ri, rt, ei, et, ci, ct, tri(&mut noms.iter()), gen_.into_bytes(), tri(&mut sans.iter())];
    let mut o = Vec::with_capacity(TETE + sections.iter().map(Vec::len).sum::<usize>()); o.extend(MAGIE); o.extend(date.to_le_bytes()); o.extend(0u64.to_le_bytes()); let mut p = TETE as u64; for s in &sections { o.extend(p.to_le_bytes()); o.extend((s.len() as u64).to_le_bytes()); p += s.len() as u64 } for s in sections { o.extend(s) } Some(o)
}
fn separe(b: u8) -> bool { !(b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-' | b'.' | b'%')) }
/// Does pattern `p`, read from its start, fit `u` from its start? `*` anything, `^` a separator or the end, `|` the end.
fn colle(p: &[u8], u: &[u8]) -> bool { let (mut i, mut j) = (0, 0); let mut retour: Option<(usize, usize)> = None; loop {
    let ok = match p.get(i) { None => return true, Some(b'*') => { retour = Some((i + 1, j)); i += 1; continue } Some(b'|') if i + 1 == p.len() => { if j == u.len() { return true } false } Some(b'^') => { if j == u.len() { if p[i + 1..].iter().all(|c| matches!(c, b'^' | b'*' | b'|')) { return true } false } else { separe(u[j]) } } Some(c) => u.get(j) == Some(c) };
    if ok { i += 1; j += 1; continue } match &mut retour { Some((a, b)) if *b < u.len() => { *b += 1; i = *a; j = *b } _ => return false } } }
/// `u` in lower case; `h0..h1` is its host.
pub fn motif(p: &str, u: &str, h0: usize, h1: usize) -> bool { let (p, u) = (p.as_bytes(), u.as_bytes()); if let Some(p) = p.strip_prefix(b"||") { let mut i = h0; loop { if colle(p, &u[i..]) { return true } match u[i..h1].iter().position(|c| *c == b'.') { Some(k) => i += k + 1, None => return false } } } if let Some(p) = p.strip_prefix(b"|") { return colle(p, u) } (0..u.len()).any(|i| (p[0] == u[i] || matches!(p[0], b'*' | b'^')) && colle(p, &u[i..])) }

pub struct Listes { v: Vue, s: [(usize, usize); N], pub date: u64 }
impl Listes {
    pub fn ouvre(f: &Path) -> Option<Listes> { let v = Vue::ouvre(f)?; let b = v.o(); if b.get(..8)? != MAGIE || b.len() < TETE { return None } let q = |i: usize| Some(u64::from_le_bytes(b.get(i..i + 8)?.try_into().ok()?)); let mut s = [(0, 0); N]; for (i, s) in s.iter_mut().enumerate() { *s = (q(24 + i * 16)? as usize, q(32 + i * 16)? as usize); if s.0.checked_add(s.1)? > b.len() { return None } } let date = q(8)?; Some(Listes { s, date, v }) }
    fn sec(&self, i: usize) -> &[u8] { &self.v.o()[self.s[i].0..self.s[i].0 + self.s[i].1] }
    fn txt(&self, i: usize) -> &str { std::str::from_utf8(self.sec(i)).unwrap_or("") }
    pub fn nombre(&self) -> usize { self.s[0].1 / 8 }
    /// Address rules and elements to hide.
    pub fn regles(&self) -> usize { (self.s[1].1 + self.s[5].1) / 12 + self.s[7].1 / 8 }
    fn a(&self, i: usize, h: &str) -> bool { let c = empreinte(h); let b = self.sec(i); let (mut g, mut d) = (0, b.len() / 8); while g < d { let m = (g + d) / 2; let x = u64::from_le_bytes(b[m * 8..m * 8 + 8].try_into().unwrap()); if x == c { return true } if x < c { g = m + 1 } else { d = m } } false }
    /// Lines stored under a word, in the index `i` whose text is the next section.
    fn lignes(&self, i: usize, k: &str) -> impl Iterator<Item = &str> { let c = empreinte(k); let b = self.sec(i); let n = b.len() / 12; let h = move |m: usize| u64::from_le_bytes(b[m * 12..m * 12 + 8].try_into().unwrap()); let (mut g, mut d) = (0, n); while g < d { let m = (g + d) / 2; if h(m) < c { g = m + 1 } else { d = m } } let t = self.sec(i + 1); (g..n).take_while(move |m| h(*m) == c).filter_map(move |m| { let o = u32::from_le_bytes(b[m * 12 + 8..m * 12 + 12].try_into().unwrap()) as usize; let r = t.get(o..)?; std::str::from_utf8(&r[..r.iter().position(|c| *c == b'\n')?]).ok() }) }
    fn cherche(&self, i: usize, page: &str, u: &str, h0: usize, h1: usize, tiers: bool, g: u16) -> bool { mots(u).any(|m| self.lignes(i, m).any(|l| { let mut c = l.split('\t'); let (Some(p), Some(k), Some(t), Some(s)) = (c.next(), c.next(), c.next(), c.next()) else { return false }; if k.parse::<u16>().unwrap_or(0) & g == 0 || t == "1" && !tiers || t == "2" && tiers { return false }
        if !s.is_empty() { let (mut oui, mut veut) = (false, false); for d in s.split(' ') { match d.strip_prefix('~') { Some(d) => if dessous(page, |p| p == d) { return false }, None => { veut = true; oui |= dessous(page, |p| p == d) } } } if veut && !oui { return false } } motif(p, u, h0, h1) })) }
    /// Should this request be refused? `page` is the host of the page, `u` the address, `h` its host.
    pub fn refuse(&self, page: &str, u: &str, h: &str, tiers: bool, g: u16) -> bool { let u = u.to_ascii_lowercase(); let u = &u[..u.len().min(2000)]; let h0 = u.find("://").map_or(0, |i| i + 3); let h1 = (h0 + h.len()).min(u.len()); (tiers && dessous(h, |h| h.contains('.') && self.a(0, h)) || self.cherche(1, page, u, h0, h1, tiers, g)) && !self.cherche(3, page, u, h0, h1, tiers, g) }
    pub fn excepte(&self, page: &str, u: &str, h: &str, tiers: bool, g: u16) -> bool { let u = u.to_ascii_lowercase(); let h0 = u.find("://").map_or(0, |i| i + 3); self.cherche(3, page, &u, h0, (h0 + h.len()).min(u.len()), tiers, g) }
    /// Selectors to keep visible, and selectors to hide, on this very site.
    fn du_site(&self, page: &str) -> (HashSet<&str>, Vec<&str>) { let (mut non, mut oui) = (HashSet::new(), vec![]); dessous(page, |d| { for l in self.lignes(5, d) { for s in l.split('\t').filter(|s| !s.is_empty()) { match s.strip_prefix('!') { Some(s) => { non.insert(s); } None => oui.push(s) } } } false }); oui.retain(|s| !non.contains(s)); (non, oui) }
    /// Elements to hide as soon as the page starts.
    pub fn cache(&self, page: &str) -> Vec<&str> { let (non, mut v) = self.du_site(page); if !dessous(page, |h| self.a(9, h)) { v.extend(self.txt(8).lines().filter(|s| !non.contains(s))) } v }
    /// Among the class and id names seen in the page, those of known ads.
    pub fn connus<'a>(&self, page: &str, l: &'a [String]) -> Vec<&'a str> { if dessous(page, |h| self.a(9, h)) { return vec![] } let v: Vec<&str> = l.iter().map(String::as_str).filter(|s| simple(s) && self.a(7, s)).collect(); if v.is_empty() { return v } let (non, _) = self.du_site(page); v.into_iter().filter(|s| !non.contains(s)).collect() }
}
#[cfg(not(windows))] struct Vue(Vec<u8>);
#[cfg(not(windows))] impl Vue { fn ouvre(f: &Path) -> Option<Vue> { std::fs::read(f).ok().map(Vue) } fn o(&self) -> &[u8] { &self.0 } }
/// File seen through memory, read-only.
#[cfg(windows)] struct Vue { p: *const u8, n: usize }
#[cfg(windows)] impl Vue {
    fn ouvre(f: &Path) -> Option<Vue> { use std::os::windows::io::AsRawHandle; use windows::{core::PCWSTR, Win32::{Foundation::*, System::Memory::*}}; let f = std::fs::File::open(f).ok()?; let n = f.metadata().ok()?.len() as usize; if n < TETE { return None } unsafe { let m = CreateFileMappingW(HANDLE(f.as_raw_handle()), None, PAGE_READONLY, 0, 0, PCWSTR::null()).ok()?; let p = MapViewOfFile(m, FILE_MAP_READ, 0, 0, n).Value as *const u8; let _ = CloseHandle(m); (!p.is_null()).then_some(Vue { p, n }) } }
    fn o(&self) -> &[u8] { unsafe { std::slice::from_raw_parts(self.p, self.n) } }
}
#[cfg(windows)] impl Drop for Vue { fn drop(&mut self) { unsafe { let _ = windows::Win32::System::Memory::UnmapViewOfFile(windows::Win32::System::Memory::MEMORY_MAPPED_VIEW_ADDRESS { Value: self.p as _ }); } } }
/// Fetches the lists on the side, then notifies window `h` with message `m`: 1 if file `vers` is ready.
#[cfg(windows)] pub fn recupere(h: isize, m: u32, vers: std::path::PathBuf) { std::thread::spawn(move || { let r = (|| { let mut t = vec![]; for (i, s) in SOURCES.iter().enumerate() { match crate::maj::lit_web(s.1, 12 << 20, "") { Some(b) => t.push(String::from_utf8_lossy(&b).into_owned()), None if i == 0 => return None, None => {} } } std::fs::write(&vers, fabrique(&t, crate::store::now())?).ok() })(); unsafe { use windows::Win32::{Foundation::*, UI::WindowsAndMessaging::PostMessageW}; let _ = PostMessageW(Some(HWND(h as _)), m, WPARAM(r.is_some() as usize), LPARAM(0)); } }); }

#[cfg(test)] mod essais { use super::*;
    fn l(t: &str, n: &str) -> Listes { let f = std::env::temp_dir().join(format!("souffle-listes-{n}")); std::fs::write(&f, fabrique(&[t.into()], 7).unwrap()).unwrap(); Listes::ouvre(&f).unwrap() }
    fn r(l: &Listes, page: &str, u: &str, g: u16) -> bool { let x = url::Url::parse(u).unwrap(); let h = x.host_str().unwrap(); let site = |h: &str| h.rsplitn(3, '.').take(2).collect::<Vec<_>>().join("."); l.refuse(page, u, h, site(page) != site(h), g) }
    #[test] fn regles() {
        let l = l("[Adblock Plus 2.0]\n! note\n||pub.com^\n||trace.net^$third-party\n||seulement.fr^$script\n||chemin.fr/pub/$image\n-banniere-468x60.\n/annonces/*/v2^$~stylesheet,domain=journal.fr|~sport.journal.fr\n||ici.fr^$~third-party,script\n@@||cdn.pub.com/lecteur/*.js$script\n@@||trace.net^$domain=banque.fr|revue.fr\n@@||pub.com^$popup\n|https://debut.fr/x|\n", "a"); assert_eq!((l.nombre(), l.date), (2, 7));
        assert!(r(&l, "site.fr", "https://pub.com/x", SCRIPT) && r(&l, "site.fr", "https://a.b.pub.com/x", IMAGE) && !r(&l, "site.fr", "https://epub.com/x", IMAGE)); assert!(!r(&l, "www.pub.com", "https://pub.com/x", SCRIPT));
        assert!(r(&l, "site.fr", "https://seulement.fr/a.js", SCRIPT) && !r(&l, "site.fr", "https://seulement.fr/a.png", IMAGE)); assert!(r(&l, "chemin.fr", "https://chemin.fr/pub/a.png", IMAGE) && !r(&l, "chemin.fr", "https://chemin.fr/public/a.png", IMAGE));
        assert!(r(&l, "site.fr", "https://site.fr/i/x-banniere-468x60.PNG", IMAGE)); assert!(r(&l, "www.journal.fr", "https://journal.fr/annonces/1/v2?z", XHR) && !r(&l, "sport.journal.fr", "https://journal.fr/annonces/1/v2", XHR) && !r(&l, "autre.fr", "https://journal.fr/annonces/1/v2", XHR) && !r(&l, "journal.fr", "https://journal.fr/annonces/1/v2", STYLE));
        assert!(r(&l, "ici.fr", "https://ici.fr/a.js", SCRIPT) && !r(&l, "autre.fr", "https://ici.fr/a.js", SCRIPT)); assert!(!r(&l, "site.fr", "https://cdn.pub.com/lecteur/v2.js", SCRIPT) && r(&l, "site.fr", "https://cdn.pub.com/autre/v2.js", SCRIPT)); assert!(!r(&l, "www.banque.fr", "https://trace.net/", XHR) && r(&l, "site.fr", "https://trace.net/", XHR)); assert!(r(&l, "a.fr", "https://debut.fr/x", XHR) && !r(&l, "a.fr", "https://debut.fr/xy", XHR));
    }
    #[test] fn motifs() { for (p, u, v) in [("a*c", "xabbc", true), ("a*c|", "xabcd", false), ("^b^", "a/b/c", true), ("^b^", "a/b", true), ("^b^", "a-b-c", false), ("ab*", "ab", true), ("a**b*c", "azzbc", true), ("abc", "ab", false)] { assert_eq!(motif(p, u, 0, 0), v, "{p} {u}") } }
    #[test] fn cadres() { let l = l("||x.com^\n##.pub-haut\n###annonce\n##a[href^=\"https://pub.\"]\njournal.fr,revue.fr##.encart > div\n~sport.fr##.partout\nbanque.fr#@#.pub-haut\njeux.fr#?#.x:has-text(y)\nbad.fr##.y:has-text(z)\n@@||libre.fr^$generichide\nlibre.fr##.precis\n", "c"); let n: Vec<String> = [".pub-haut", "#annonce", ".rien", ".partout", "#a b"].map(String::from).to_vec();
        assert_eq!(l.connus("www.site.fr", &n), [".pub-haut", "#annonce", ".partout"]); assert_eq!(l.connus("www.banque.fr", &n), ["#annonce", ".partout"]); assert_eq!(l.connus("sport.fr", &n), [".pub-haut", "#annonce"]); assert!(l.connus("libre.fr", &n).is_empty()); assert_eq!(l.cache("libre.fr"), [".precis"]); assert_eq!(l.cache("www.revue.fr"), [".encart > div", "a[href^=\"https://pub.\"]"]); assert_eq!(l.cache("bad.fr").len(), 1) }
    #[test] fn vraies_listes() { let v: Vec<String> = ["easylist", "easyprivacy", "liste_fr"].iter().filter_map(|n| std::fs::read_to_string(format!("/tmp/dl_{n}.txt")).ok()).collect(); if v.len() < 3 { return } let t0 = std::time::Instant::now(); let b = fabrique(&v, 1).unwrap(); println!("{} Ko en {:?}", b.len() / 1024, t0.elapsed()); let f = std::env::temp_dir().join("souffle-listes-vraies"); std::fs::write(&f, b).unwrap(); let l = Listes::ouvre(&f).unwrap(); println!("{} domaines, {} regles", l.nombre(), l.regles()); assert!(l.nombre() > 80_000 && l.regles() > 25_000);
        for u in ["https://securepubads.g.doubleclick.net/tag/js/gpt.js", "https://static.criteo.com/js/ld/ld.js", "https://www.google-analytics.com/analytics.js", "https://exemple.fr/ads/banner-468x60.gif"] { println!("{u} {}", r(&l, "www.exemple.fr", u, if u.ends_with("js") { SCRIPT } else { IMAGE })) } assert!(r(&l, "www.exemple.fr", "https://securepubads.g.doubleclick.net/tag/js/gpt.js", SCRIPT));
        for (p, u, g) in [("www.google.com", "https://www.google.com/xjs/_/js/k=xjs.js", SCRIPT), ("github.com", "https://github.githubassets.com/assets/app.js", SCRIPT), ("exemple.fr", "https://cdn.jsdelivr.net/npm/vue@3/dist/vue.global.js", SCRIPT), ("exemple.fr", "https://ajax.googleapis.com/ajax/libs/jquery/3.7.1/jquery.min.js", SCRIPT), ("www.youtube.com", "https://i.ytimg.com/vi/abc/hqdefault.jpg", IMAGE), ("www.youtube.com", "https://www.youtube.com/youtubei/v1/browse?prettyPrint=false", XHR), ("exemple.fr", "https://js.stripe.com/v3/", SCRIPT), ("exemple.fr", "https://www.paypal.com/sdk/js?client-id=x", SCRIPT), ("exemple.fr", "https://challenges.cloudflare.com/turnstile/v0/api.js", SCRIPT), ("exemple.fr", "https://www.google.com/recaptcha/api.js", SCRIPT), ("exemple.fr", "https://fonts.gstatic.com/s/roboto/v30/a.woff2", POLICE), ("www.pineau-cognac.fr", "https://www.pineau-cognac.fr/wp-content/plugins/woocommerce/assets/js/frontend/add-to-cart.min.js", SCRIPT), ("www.netflix.com", "https://assets.nflxext.com/ffe/player/html/cadmium-playercore.js", SCRIPT)] { assert!(!r(&l, p, u, g), "{u}") }
        println!("cache {} selecteurs pour youtube, {} pour lemonde", l.cache("www.youtube.com").len(), l.cache("www.lemonde.fr").len()); let t0 = std::time::Instant::now(); for _ in 0..2000 { r(&l, "exemple.fr", "https://cdn.autre-exemple.com/assets/images/2026/12/photo-de-famille-large.webp?width=1200&quality=80", IMAGE); } println!("{:?} par requete", t0.elapsed() / 2000) }
    #[test] fn abime() { let f = std::env::temp_dir().join("souffle-listes-abime"); let mut b = b"SFLIST2\0".to_vec(); b.extend([0xff; 300]); std::fs::write(&f, b).unwrap(); assert!(Listes::ouvre(&f).is_none()); std::fs::write(&f, b"SFLIST1\0").unwrap(); assert!(Listes::ouvre(&f).is_none()) }
}
