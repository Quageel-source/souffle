//! Public blocker lists: EasyList, EasyPrivacy and Liste FR, refreshed every four days.
//! Only rules targeting a whole domain are used, with their exceptions. They become a file
//! of sorted hashes, looked up in place: Windows only loads the useful pages, outside private memory.
use std::{collections::HashSet, path::Path};
pub const SOURCES: [(&str, &str); 3] = [("EasyList", "https://easylist.to/easylist/easylist.txt"), ("EasyPrivacy", "https://easylist.to/easylist/easyprivacy.txt"), ("Liste FR", "https://easylist-downloads.adblockplus.org/liste_fr.txt")];
/// Below this, the answer is not a real list: the previous one stays in place.
pub const MINIMUM: usize = 20_000;
const MAGIE: &[u8; 8] = b"SFLIST1\0";

pub fn empreinte(s: &str) -> u64 { let mut h = 0xcbf2_9ce4_8422_2325u64; for b in s.bytes() { h = (h ^ b as u64).wrapping_mul(0x0100_0000_01b3) } h ^= h >> 32; h = h.wrapping_mul(0xd6e8_feb8_6659_fd93); h ^ h >> 32 }
fn domaine(s: &str) -> bool { s.contains('.') && s.len() < 254 && !s.starts_with('.') && !s.ends_with('.') && !s.contains("..") && s.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'.' || b == b'-') && !s.bytes().all(|b| b.is_ascii_digit() || b == b'.') }
fn dessous<'a>(h: &'a str, mut f: impl FnMut(&'a str) -> bool) -> bool { let mut h = h; loop { if f(h) { return true } match h.find('.') { Some(i) => h = &h[i + 1..], None => return false } } }

/// Turns lists in Adblock format into a Souffle file.
pub fn fabrique(textes: &[String], date: u64) -> Option<Vec<u8>> {
    let mut b: HashSet<&str> = HashSet::new(); let mut ex: Vec<&str> = vec![];
    for l in textes.iter().flat_map(|t| t.lines()).map(str::trim) {
        if let Some(r) = l.strip_prefix("@@||") { ex.push(r); continue }
        let Some(r) = l.strip_prefix("||") else { continue }; let Some((d, o)) = r.split_once('^') else { continue };
        let ok = match o.strip_prefix('$') { None => o.is_empty(), Some(o) => o.split(',').all(|o| matches!(o, "third-party" | "3p" | "all" | "important")) }; if ok && domaine(d) { b.insert(d); }
    }
    if b.len() < if cfg!(test) { 1 } else { MINIMUM } { return None }
    // Exceptions touching a blocked domain: host, allowed path, sites where they apply
    let mut t = String::new();
    for r in ex { let (m, o) = r.rsplit_once('$').unwrap_or((r, "")); let f = m.find(['/', '^', '*', '|', ':', '?']).unwrap_or(m.len()); let (h, c) = m.split_at(f); if !domaine(h) || !dessous(h, |h| b.contains(h)) { continue }
        let mut sites = String::new(); let mut vaut = true; for o in o.split(',') { if matches!(o, "popup" | "generichide" | "elemhide" | "genericblock" | "document" | "~third-party" | "specifichide") { vaut = false } if let Some(d) = o.strip_prefix("domain=") { let v: Vec<&str> = d.split('|').filter(|d| domaine(d)).collect(); if v.is_empty() { vaut = false } sites = v.join(" ") } }
        if vaut { t += &format!("{h}\t{}\t{sites}\n", c.replace(['^', '|'], "*")) } }
    let mut v: Vec<u64> = b.iter().map(|d| empreinte(d)).collect(); v.sort_unstable(); v.dedup();
    let mut o = Vec::with_capacity(24 + v.len() * 8 + t.len()); o.extend(MAGIE); o.extend(date.to_le_bytes()); o.extend((v.len() as u64).to_le_bytes()); for x in &v { o.extend(x.to_le_bytes()) } o.extend(t.as_bytes()); Some(o)
}
/// Pattern of an exception, piece by piece: "/a/*/b.js".
fn motif(m: &str, s: &str) -> bool { let mut p = m.split('*'); let Some(mut r) = s.strip_prefix(p.next().unwrap_or("")) else { return false }; for x in p { match r.find(x) { Some(i) => r = &r[i + x.len()..], None => return false } } true }

pub struct Listes { v: Vue, n: usize, pub date: u64 }
impl Listes {
    pub fn ouvre(f: &Path) -> Option<Listes> { let v = Vue::ouvre(f)?; let b = v.o(); if b.get(..8)? != MAGIE { return None } let q = |i: usize| Some(u64::from_le_bytes(b.get(i..i + 8)?.try_into().ok()?)); let (date, n) = (q(8)?, q(16)? as usize); if n > 5_000_000 || b.len() < 24 + n * 8 { return None } Some(Listes { v, n, date }) }
    pub fn nombre(&self) -> usize { self.n }
    fn a(&self, h: &str) -> bool { let c = empreinte(h); let b = &self.v.o()[24..24 + self.n * 8]; let (mut g, mut d) = (0, self.n); while g < d { let m = (g + d) / 2; let x = u64::from_le_bytes(b[m * 8..m * 8 + 8].try_into().unwrap()); if x == c { return true } if x < c { g = m + 1 } else { d = m } } false }
    /// `page` requests `h` followed by `chemin`: should it be refused?
    pub fn bloque(&self, page: &str, h: &str, chemin: &str) -> bool { dessous(h, |h| h.contains('.') && self.a(h)) && !self.excepte(page, h, chemin) }
    pub fn excepte(&self, page: &str, h: &str, chemin: &str) -> bool { let t = std::str::from_utf8(&self.v.o()[24 + self.n * 8..]).unwrap_or(""); t.lines().any(|l| { let mut c = l.split('\t'); let (Some(d), Some(m), Some(s)) = (c.next(), c.next(), c.next()) else { return false }; (h == d || h.strip_suffix(d).is_some_and(|x| x.ends_with('.'))) && motif(m, chemin) && (s.is_empty() || s.split(' ').any(|s| dessous(page, |p| p == s))) }) }
}
#[cfg(not(windows))] struct Vue(Vec<u8>);
#[cfg(not(windows))] impl Vue { fn ouvre(f: &Path) -> Option<Vue> { std::fs::read(f).ok().map(Vue) } fn o(&self) -> &[u8] { &self.0 } }
/// File seen through memory, read-only.
#[cfg(windows)] struct Vue { p: *const u8, n: usize }
#[cfg(windows)] impl Vue {
    fn ouvre(f: &Path) -> Option<Vue> { use std::os::windows::io::AsRawHandle; use windows::{core::PCWSTR, Win32::{Foundation::*, System::Memory::*}}; let f = std::fs::File::open(f).ok()?; let n = f.metadata().ok()?.len() as usize; if n < 24 { return None } unsafe { let m = CreateFileMappingW(HANDLE(f.as_raw_handle()), None, PAGE_READONLY, 0, 0, PCWSTR::null()).ok()?; let p = MapViewOfFile(m, FILE_MAP_READ, 0, 0, n).Value as *const u8; let _ = CloseHandle(m); (!p.is_null()).then_some(Vue { p, n }) } }
    fn o(&self) -> &[u8] { unsafe { std::slice::from_raw_parts(self.p, self.n) } }
}
#[cfg(windows)] impl Drop for Vue { fn drop(&mut self) { unsafe { let _ = windows::Win32::System::Memory::UnmapViewOfFile(windows::Win32::System::Memory::MEMORY_MAPPED_VIEW_ADDRESS { Value: self.p as _ }); } } }
/// Fetches the lists on the side, then notifies window `h` with message `m`: 1 if file `vers` is ready.
#[cfg(windows)] pub fn recupere(h: isize, m: u32, vers: std::path::PathBuf) { std::thread::spawn(move || { let r = (|| { let mut t = vec![]; for (i, s) in SOURCES.iter().enumerate() { match crate::maj::lit_web(s.1, 12 << 20, "") { Some(b) => t.push(String::from_utf8_lossy(&b).into_owned()), None if i == 0 => return None, None => {} } } std::fs::write(&vers, fabrique(&t, crate::store::now())?).ok() })(); unsafe { use windows::Win32::{Foundation::*, UI::WindowsAndMessaging::PostMessageW}; let _ = PostMessageW(Some(HWND(h as _)), m, WPARAM(r.is_some() as usize), LPARAM(0)); } }); }

#[cfg(test)] mod essais { use super::*;
    fn l(t: &str, n: &str) -> Listes { let f = std::env::temp_dir().join(format!("souffle-listes-{n}")); std::fs::write(&f, fabrique(&[t.into()], 7).unwrap()).unwrap(); Listes::ouvre(&f).unwrap() }
    #[test] fn regles() {
        let l = l("[Adblock Plus 2.0]\n! note\n||pub.com^\n||trace.net^$third-party\n||seulement.fr^$script\n||chemin.fr/pub^\nexemple.fr##.pub\n@@||cdn.pub.com/lecteur/*.js$script\n@@||trace.net^$domain=banque.fr|journal.fr\n@@||autre.org^\n@@||pub.com^$popup\n", "a"); assert_eq!((l.nombre(), l.date), (2, 7));
        assert!(l.bloque("site.fr", "pub.com", "/x")); assert!(l.bloque("site.fr", "a.b.pub.com", "/x")); assert!(!l.bloque("site.fr", "epub.com", "/x")); assert!(!l.bloque("site.fr", "seulement.fr", "/")); assert!(!l.bloque("site.fr", "chemin.fr", "/pub"));
        assert!(!l.bloque("site.fr", "cdn.pub.com", "/lecteur/v2.js")); assert!(l.bloque("site.fr", "cdn.pub.com", "/autre/v2.js")); assert!(!l.bloque("www.banque.fr", "trace.net", "/")); assert!(l.bloque("site.fr", "trace.net", "/"));
    }
    #[test] fn vraies_listes() { let v: Vec<String> = ["easylist", "easyprivacy", "liste_fr"].iter().filter_map(|n| std::fs::read_to_string(format!("/tmp/dl_{n}.txt")).ok()).collect(); if v.len() < 3 { return } let t0 = std::time::Instant::now(); let b = fabrique(&v, 1).unwrap(); println!("{} Ko en {:?}", b.len() / 1024, t0.elapsed()); let f = std::env::temp_dir().join("souffle-listes-vraies"); std::fs::write(&f, b).unwrap(); let l = Listes::ouvre(&f).unwrap(); println!("{} domaines", l.nombre()); assert!(l.nombre() > 80_000); for h in ["ad.doubleclick.net", "securepubads.g.doubleclick.net", "criteo.com"] { assert!(l.bloque("exemple.fr", h, "/x"), "{h}") } for h in ["www.google.com", "github.com", "cdn.jsdelivr.net", "ajax.googleapis.com", "www.youtube.com", "i.ytimg.com", "js.stripe.com", "www.paypal.com", "challenges.cloudflare.com", "www.gstatic.com"] { assert!(!l.bloque("exemple.fr", h, "/x"), "{h}") } let t0 = std::time::Instant::now(); for _ in 0..10_000 { l.bloque("exemple.fr", "a.b.exemple.fr", "/"); } println!("{:?} pour 10000", t0.elapsed()) }
    #[test] fn abime() { let f = std::env::temp_dir().join("souffle-listes-abime"); std::fs::write(&f, b"SFLIST1\0\0\0\0\0\0\0\0\0\xff\xff\0\0\0\0\0\0").unwrap(); assert!(Listes::ouvre(&f).is_none()) }
}
