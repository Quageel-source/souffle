//! Reads bookmarks, history and tabs from another browser, and the passwords it exported.
//! The password store and cookies of other browsers are never opened.
use std::{collections::{BTreeMap, HashMap}, path::{Path, PathBuf}};

#[derive(Clone, Copy, PartialEq, Debug)] pub enum Genre { Chromium, Firefox }
#[derive(Clone, Debug)] pub struct Source { pub nom: String, pub genre: Genre, pub dir: PathBuf }
pub struct Lien { pub url: String, pub titre: String, pub t: u64, pub dossier: String }
/// Separates nested folders: a character no name contains.
pub const SEP: char = '\u{1f}';
/// Appends a subfolder to a path.
pub fn sous(d: &str, n: &str) -> String { let n: String = n.chars().filter(|c| !c.is_control()).take(80).collect(); let n = n.trim(); if n.is_empty() || d.matches(SEP).count() > 8 { d.into() } else if d.is_empty() { n.into() } else { format!("{d}{SEP}{n}") } }
pub struct Onglet { pub url: String, pub titre: String, pub fenetre: u32, pub epingle: bool }
#[derive(serde::Serialize, serde::Deserialize, Clone, PartialEq)] pub struct Secret { pub url: String, pub nom: String, pub mdp: String }
impl Drop for Secret { fn drop(&mut self) { for b in unsafe { self.mdp.as_bytes_mut() } { unsafe { std::ptr::write_volatile(b, 0) } } } }

fn web(u: &str) -> bool { (u.starts_with("http://") || u.starts_with("https://")) && u.len() < 4000 }
/// Installed browsers, one entry per profile.
pub fn sources(local: &Path, itinerant: &Path) -> Vec<Source> {
    let mut v = vec![]; let mut ajoute = |nom: &str, base: PathBuf| { let mut p: Vec<PathBuf> = std::fs::read_dir(&base).into_iter().flatten().flatten().map(|e| e.path()).filter(|p| p.file_name().is_some_and(|n| { let n = n.to_string_lossy(); n == "Default" || n.starts_with("Profile ") }) && (p.join("Bookmarks").is_file() || p.join("History").is_file())).collect(); if p.is_empty() && (base.join("Bookmarks").is_file() || base.join("History").is_file()) { p.push(base) } p.sort(); let n = p.len(); for d in p { let q = nom_profil(&d); v.push(Source { nom: if n > 1 { format!("{nom}, {q}") } else { nom.into() }, genre: Genre::Chromium, dir: d }) } };
    for (n, d) in [("Google Chrome", "Google/Chrome/User Data"), ("Microsoft Edge", "Microsoft/Edge/User Data"), ("Brave", "BraveSoftware/Brave-Browser/User Data"), ("Vivaldi", "Vivaldi/User Data"), ("Chromium", "Chromium/User Data")] { ajoute(n, local.join(d)) }
    for (n, d) in [("Opera", "Opera Software/Opera Stable"), ("Opera GX", "Opera Software/Opera GX Stable")] { ajoute(n, itinerant.join(d)) }
    let mut f: Vec<PathBuf> = std::fs::read_dir(itinerant.join("Mozilla/Firefox/Profiles")).into_iter().flatten().flatten().map(|e| e.path()).filter(|p| p.join("places.sqlite").is_file()).collect(); f.sort(); let n = f.len(); for d in f { let q = d.file_name().map(|n| n.to_string_lossy().split_once('.').map_or(String::new(), |x| x.1.to_string())).unwrap_or_default(); v.push(Source { nom: if n > 1 { format!("Firefox, {q}") } else { "Firefox".into() }, genre: Genre::Firefox, dir: d }) } v
}
fn nom_profil(d: &Path) -> String { std::fs::read(d.join("Preferences")).ok().and_then(|b| serde_json::from_slice::<serde_json::Value>(&b).ok()).and_then(|v| v.pointer("/profile/name")?.as_str().map(String::from)).unwrap_or_else(|| d.file_name().map(|n| n.to_string_lossy().into()).unwrap_or_default()) }

// --- Chromium bookmarks: a JSON file
pub fn favoris_chromium(d: &Path) -> Option<Vec<Lien>> {
    fn va(n: &serde_json::Value, v: &mut Vec<Lien>, p: u32, d: &str) { if p > 40 || v.len() > 5000 { return } if let (Some(u), Some("url")) = (n["url"].as_str(), n["type"].as_str()) { if web(u) { v.push(Lien { url: u.into(), titre: n["name"].as_str().unwrap_or("").into(), t: 0, dossier: d.into() }) } } for c in n["children"].as_array().into_iter().flatten() { if c["type"] == "folder" { va(c, v, p + 1, &sous(d, c["name"].as_str().unwrap_or(""))) } else { va(c, v, p + 1, d) } } }
    let j: serde_json::Value = serde_json::from_slice(&std::fs::read(d.join("Bookmarks")).ok()?).ok()?; let mut v = vec![]; for k in ["bookmark_bar", "other", "synced"] { va(&j["roots"][k], &mut v, 0, "") } Some(v)
}
// --- Chromium tabs: "SNSS" session log
pub fn onglets_chromium(d: &Path) -> Option<Vec<Onglet>> {
    let mut f: Vec<PathBuf> = std::fs::read_dir(d.join("Sessions")).ok()?.flatten().map(|e| e.path()).filter(|p| p.file_name().is_some_and(|n| n.to_string_lossy().starts_with("Session_"))).collect(); f.sort(); let mut lu = false;
    for p in f.into_iter().rev().take(3) { if let Ok(b) = std::fs::read(&p) { lu = true; let v = snss(&b); if !v.is_empty() { return Some(v) } } } lu.then(Vec::new)
}
fn snss(b: &[u8]) -> Vec<Onglet> {
    #[derive(Default)] struct T { nav: BTreeMap<i32, (String, String)>, sel: i32, fen: u32, rang: i32, ep: bool }
    if b.len() < 8 || &b[..4] != b"SNSS" { return vec![] } let mut t: HashMap<i32, T> = HashMap::new(); let mut i = 8; let i32a = |p: &[u8], o: usize| p.get(o..o + 4).map(|x| i32::from_le_bytes(x.try_into().unwrap()));
    while i + 3 <= b.len() { let n = u16::from_le_bytes([b[i], b[i + 1]]) as usize; if n == 0 || i + 2 + n > b.len() { break } let (c, p) = (b[i + 2], &b[i + 3..i + 2 + n]); i += 2 + n;
        if c == 6 { let Some(id) = i32a(p, 4) else { continue }; let Some(k) = i32a(p, 8) else { continue }; let Some(l) = i32a(p, 12) else { continue }; let l = l.max(0) as usize; let Some(u) = p.get(16..16 + l) else { continue }; let o = 16 + l.div_ceil(4) * 4; let m = i32a(p, o).unwrap_or(0).max(0) as usize; let ti = p.get(o + 4..o + 4 + m * 2).map(|x| String::from_utf16_lossy(&x.chunks_exact(2).map(|c| u16::from_le_bytes([c[0], c[1]])).collect::<Vec<_>>())).unwrap_or_default(); t.entry(id).or_default().nav.insert(k, (String::from_utf8_lossy(u).into(), ti)); continue }
        let (Some(a), v) = (i32a(p, 0), i32a(p, 4)) else { continue }; match c { 0 => if let Some(v) = v { t.entry(v).or_default().fen = a as u32 }, 2 => if let Some(v) = v { t.entry(a).or_default().rang = v }, 5 => if let (Some(v), Some(x)) = (v, t.get_mut(&a)) { x.nav.retain(|k, _| *k < v) }, 7 => if let Some(v) = v { t.entry(a).or_default().sel = v }, 12 => if let Some(e) = p.get(4) { t.entry(a).or_default().ep = *e != 0 }, 16 => { t.remove(&a); } 17 => t.retain(|_, x| x.fen != a as u32), _ => {} } }
    let mut v: Vec<T> = t.into_values().collect(); v.sort_by_key(|x| (x.fen, x.rang)); v.into_iter().filter_map(|x| { let (u, n) = x.nav.get(&x.sel).or_else(|| x.nav.values().next_back())?.clone(); web(&u).then_some(Onglet { url: u, titre: n, fenetre: x.fen, epingle: x.ep }) }).take(400).collect()
}
// --- Firefox tabs: "mozLz40" compressed JSON
pub fn onglets_firefox(d: &Path) -> Option<Vec<Onglet>> {
    for f in ["sessionstore-backups/recovery.jsonlz4", "sessionstore.jsonlz4", "sessionstore-backups/previous.jsonlz4"] { let Some(j) = std::fs::read(d.join(f)).ok().and_then(|b| mozlz4(&b)).and_then(|b| serde_json::from_slice::<serde_json::Value>(&b).ok()) else { continue }; let mut v = vec![];
        for (n, w) in j["windows"].as_array().into_iter().flatten().enumerate() { for t in w["tabs"].as_array().into_iter().flatten() { let Some(e) = t["entries"].as_array() else { continue }; let i = (t["index"].as_u64().unwrap_or(1) as usize).clamp(1, e.len().max(1)) - 1; if let Some(u) = e.get(i).and_then(|x| x["url"].as_str()).filter(|u| web(u)) { v.push(Onglet { url: u.into(), titre: e[i]["title"].as_str().unwrap_or("").into(), fenetre: n as u32, epingle: t["pinned"].as_bool().unwrap_or(false) }) } } } if !v.is_empty() { v.truncate(400); return Some(v) } } None
}
fn mozlz4(b: &[u8]) -> Option<Vec<u8>> {
    let n = u32::from_le_bytes(b.get(8..12)?.try_into().ok()?) as usize; if &b[..8] != b"mozLz40\0" || n > 200 << 20 { return None } let (s, mut i, mut o) = (&b[12..], 0usize, Vec::with_capacity(n)); let long = |s: &[u8], i: &mut usize, b: usize| -> Option<usize> { let mut n = b; if b == 15 { loop { let x = *s.get(*i)?; *i += 1; n += x as usize; if x != 255 { break } } } Some(n) };
    while i < s.len() { let j = s[i]; i += 1; let l = long(s, &mut i, (j >> 4) as usize)?; o.extend_from_slice(s.get(i..i + l)?); i += l; if i >= s.len() { break } let d = u16::from_le_bytes([*s.get(i)?, *s.get(i + 1)?]) as usize; i += 2; let m = long(s, &mut i, (j & 15) as usize)? + 4; if d == 0 || d > o.len() || o.len() + m > n + 64 { return None } let p = o.len() - d; for k in 0..m { let c = o[p + k]; o.push(c) } } Some(o)
}
// --- Passwords: CSV file exported by the user
pub fn secrets_csv(b: &[u8]) -> Vec<Secret> {
    let s = String::from_utf8_lossy(b.strip_prefix(b"\xef\xbb\xbf").unwrap_or(b)); let sep = if s.lines().next().is_some_and(|l| l.matches(';').count() > l.matches(',').count()) { ';' } else { ',' }; let mut lignes: Vec<Vec<String>> = vec![]; let (mut l, mut c, mut g) = (vec![], String::new(), false); let mut it = s.chars().peekable();
    while let Some(x) = it.next() { match x { '"' if g => if it.peek() == Some(&'"') { it.next(); c.push('"') } else { g = false }, '"' if c.is_empty() => g = true, x if x == sep && !g => l.push(std::mem::take(&mut c)), '\r' if !g => {} '\n' if !g => { l.push(std::mem::take(&mut c)); lignes.push(std::mem::take(&mut l)) } x => c.push(x) } } if !c.is_empty() || !l.is_empty() { l.push(c); lignes.push(l) }
    let Some(t) = lignes.first() else { return vec![] }; let col = |n: &[&str]| t.iter().position(|h| n.contains(&h.trim().to_lowercase().as_str())); let (Some(u), Some(n), Some(p)) = (col(&["url", "login_uri", "website", "site", "hostname", "origin"]), col(&["username", "login_username", "user", "login", "email", "nom d'utilisateur"]), col(&["password", "login_password", "mot de passe"])) else { return vec![] };
    lignes.iter().skip(1).filter_map(|l| { let (u, p) = (l.get(u)?.trim(), l.get(p)?); let u = if u.contains("://") { u.to_string() } else { format!("https://{u}") }; (web(&u) && !p.is_empty()).then(|| Secret { url: u, nom: l.get(n).cloned().unwrap_or_default(), mdp: p.clone() }) }).take(10_000).collect()
}
pub fn csv(v: &[Secret]) -> String { let q = |s: &str| format!("\"{}\"", s.replace('"', "\"\"")); let mut o = String::from("name,url,username,password\r\n"); for s in v { o += &format!("{},{},{},{}\r\n", q(url::Url::parse(&s.url).ok().and_then(|u| u.host_str().map(String::from)).as_deref().unwrap_or("")), q(&s.url), q(&s.nom), q(&s.mdp)) } o }
/// Bookmarks in the HTML format shared by all browsers: (address, title, folder).
pub fn favoris_html(v: &[(String, String, String)]) -> String {
    let e = |s: &str| s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;"); let mut o = String::from("<!DOCTYPE NETSCAPE-Bookmark-file-1>\n<META HTTP-EQUIV=\"Content-Type\" CONTENT=\"text/html; charset=UTF-8\">\n<TITLE>Favoris de Souffle</TITLE>\n<H1>Favoris</H1>\n<DL><p>\n");
    // A tree first: a folder and its subfolders are only written once
    #[derive(Default)] struct N<'a> { l: Vec<&'a (String, String, String)>, d: Vec<(&'a str, N<'a>)> } let mut a = N::default();
    for x in v { let mut n = &mut a; for p in x.2.split(SEP).filter(|p| !p.is_empty()) { let i = n.d.iter().position(|d| d.0 == p).unwrap_or_else(|| { n.d.push((p, N::default())); n.d.len() - 1 }); n = &mut n.d[i].1 } n.l.push(x) }
    fn ecrit(n: &N, o: &mut String, e: &dyn Fn(&str) -> String) { for x in &n.l { *o += &format!("<DT><A HREF=\"{}\">{}</A>\n", e(&x.0), e(&x.1)) } for (t, d) in &n.d { *o += &format!("<DT><H3>{}</H3>\n<DL><p>\n", e(t)); ecrit(d, o, e); *o += "</DL><p>\n" } } ecrit(&a, &mut o, &e); o + "</DL><p>\n"
}
pub fn lit_html(s: &str) -> Vec<Lien> {
    let d = |s: &str| s.replace("&lt;", "<").replace("&gt;", ">").replace("&quot;", "\"").replace("&#39;", "'").replace("&amp;", "&"); let bas = s.to_ascii_lowercase(); let mut v = vec![]; let mut i = 0; let (mut pile, mut attend, mut cur): (Vec<String>, Option<String>, String) = (vec![], None, String::new());
    while let Some(p) = bas[i..].find('<') { let a = i + p; let Some(f) = bas[a..].find('>') else { break }; let f = a + f; i = f + 1; let b = &bas[a + 1..f]; let nu = b.split([' ', '\t', '\n', '\r']).next().unwrap_or("");
        match nu {
            // Bookmarks bar and other roots: their links stay outside any folder
            "h3" => { let fin = bas[f..].find("</h3>").map_or(f + 1, |x| f + x); let racine = b.contains("personal_toolbar_folder") || b.contains("unfiled_bookmarks_folder"); attend = Some(if racine { cur.clone() } else { sous(&cur, &d(s.get(f + 1..fin).unwrap_or(""))) }); i = fin.max(i) }
            "dl" => { pile.push(std::mem::take(&mut cur)); cur = attend.take().unwrap_or_else(|| pile.last().cloned().unwrap_or_default()) } "/dl" => cur = pile.pop().unwrap_or_default(),
            "a" => { let Some(h) = b.find("href=\"") else { continue }; let h = a + 1 + h + 6; let Some(g) = s[h..f].find('"') else { continue }; let fin = bas[f..].find("</a>").map_or(f + 1, |x| f + x); let u = d(&s[h..h + g]); if web(&u) { v.push(Lien { url: u, titre: d(s.get(f + 1..fin).unwrap_or("")).trim().into(), t: 0, dossier: cur.clone() }) } i = fin.max(i); if v.len() >= 5000 { break } } _ => {} } } v
}

// --- SQLite databases, read by the library shipped with Windows, on a copy
#[cfg(windows)] pub fn requete(db: &Path, tmp: &Path, sql: &str, n: i32) -> Option<Vec<Vec<String>>> { unsafe {
    use windows::{core::*, Win32::{Foundation::*, System::LibraryLoader::*}}; use std::ffi::{c_char, c_int, c_void};
    std::fs::create_dir_all(tmp).ok()?; let c = tmp.join("lecture.db"); let w = |p: &Path, s: &str| { let mut o = p.as_os_str().to_os_string(); o.push(s); PathBuf::from(o) }; let menage = || { for s in ["", "-wal", "-shm", "-journal"] { let _ = std::fs::remove_file(w(&c, s)); } }; menage(); std::fs::copy(db, &c).ok()?; if w(db, "-wal").is_file() { let _ = std::fs::copy(w(db, "-wal"), w(&c, "-wal")); }
    let r = (|| { let l = LoadLibraryExW(w!("winsqlite3.dll"), None, LOAD_LIBRARY_SEARCH_SYSTEM32).ok()?; macro_rules! f { ($n:literal, $t:ty) => { std::mem::transmute::<unsafe extern "system" fn() -> isize, $t>(GetProcAddress(l, s!($n))?) } }
        type P = *mut c_void; let ouvre = f!("sqlite3_open_v2", unsafe extern "system" fn(*const c_char, *mut P, c_int, *const c_char) -> c_int); let prep = f!("sqlite3_prepare_v2", unsafe extern "system" fn(P, *const c_char, c_int, *mut P, *mut *const c_char) -> c_int); let pas = f!("sqlite3_step", unsafe extern "system" fn(P) -> c_int); let txt = f!("sqlite3_column_text", unsafe extern "system" fn(P, c_int) -> *const c_char); let fini = f!("sqlite3_finalize", unsafe extern "system" fn(P) -> c_int); let ferme = f!("sqlite3_close", unsafe extern "system" fn(P) -> c_int);
        let ch = std::ffi::CString::new(c.to_string_lossy().as_bytes()).ok()?; let q = std::ffi::CString::new(sql).ok()?; let (mut d, mut s): (P, P) = (std::ptr::null_mut(), std::ptr::null_mut()); let mut v = vec![]; let mut ok = false; if ouvre(ch.as_ptr(), &mut d, 2, std::ptr::null()) == 0 && prep(d, q.as_ptr(), -1, &mut s, std::ptr::null_mut()) == 0 { ok = true; while pas(s) == 100 { v.push((0..n).map(|i| { let p = txt(s, i); if p.is_null() { String::new() } else { std::ffi::CStr::from_ptr(p).to_string_lossy().into_owned() } }).collect()); if v.len() >= 5000 { break } } fini(s); } ferme(d); let _ = FreeLibrary(l); ok.then_some(v) })(); menage(); r
} }
#[cfg(windows)] pub fn favoris(s: &Source, tmp: &Path) -> Option<Vec<Lien>> { match s.genre { Genre::Chromium => favoris_chromium(&s.dir), Genre::Firefox => Some(requete(&s.dir.join("places.sqlite"), tmp, "WITH RECURSIVE d(id, ch, n) AS (SELECT id, '', 0 FROM moz_bookmarks WHERE guid IN ('menu________','toolbar_____','unfiled_____','mobile______') UNION ALL SELECT b.id, d.ch || char(31) || replace(coalesce(b.title, ''), char(31), ' '), d.n + 1 FROM moz_bookmarks b JOIN d ON b.parent = d.id WHERE b.type = 2 AND d.n < 20) SELECT p.url, b.title, d.ch FROM moz_bookmarks b JOIN d ON b.parent = d.id JOIN moz_places p ON b.fk = p.id WHERE b.type = 1 ORDER BY d.ch, b.position", 3)?.into_iter().filter(|l| web(&l[0])).map(|l| Lien { url: l[0].clone(), titre: l[1].clone(), t: 0, dossier: l[2].split(SEP).fold(String::new(), |d, n| sous(&d, n)) }).collect()) } }
#[cfg(windows)] pub fn historique(s: &Source, tmp: &Path) -> Option<Vec<Lien>> { let (f, q) = match s.genre { Genre::Chromium => ("History", "SELECT url, title, last_visit_time/1000000-11644473600 FROM urls WHERE hidden=0 ORDER BY last_visit_time DESC LIMIT 3000"), Genre::Firefox => ("places.sqlite", "SELECT url, title, last_visit_date/1000000 FROM moz_places WHERE hidden=0 AND last_visit_date>0 ORDER BY last_visit_date DESC LIMIT 3000") }; Some(requete(&s.dir.join(f), tmp, q, 3)?.into_iter().filter(|l| web(&l[0])).map(|l| Lien { url: l[0].clone(), titre: l[1].clone(), t: l[2].parse().unwrap_or(0), dossier: String::new() }).collect()) }
pub fn onglets(s: &Source) -> Option<Vec<Onglet>> { match s.genre { Genre::Chromium => onglets_chromium(&s.dir), Genre::Firefox => onglets_firefox(&s.dir) } }

#[cfg(test)]
mod essais { use super::*;
    #[test] fn csv_lu() { let v = secrets_csv("\u{feff}name,url,username,password,note\r\nx,https://a.fr/login,moi,\"a,\"\"b\"\"\",\r\ny,android://zz,u,p,\r\nz,b.fr,\"é;è\",mot,\"deux\nlignes\"\r\n".as_bytes()); assert_eq!(v.len(), 2); assert_eq!(v[0].mdp, "a,\"b\""); assert_eq!(v[1].url, "https://b.fr"); let w = secrets_csv(csv(&v).as_bytes()); assert!(w == v); assert_eq!(secrets_csv(b"\"url\",\"username\",\"password\",\"httpRealm\"\n\"https://c.fr\",\"u\",\"p\",").len(), 1); assert!(secrets_csv(b"bonjour").is_empty()) }
    #[test] fn html() { let x = |u: &str, t: &str, d: &str| (format!("https://a.fr/{u}"), t.to_string(), d.to_string()); let v = vec![x("?x=1&y=2", "A & <b>", ""), x("1", "un", "Vins"), x("2", "deux", "Vins\u{1f}Rouges"), x("3", "trois", "Vins"), x("4", "quatre", "")]; let r = lit_html(&favoris_html(&v)); let mut r: Vec<_> = r.into_iter().map(|l| (l.url, l.titre, l.dossier)).collect(); r.sort(); let mut v = v; v.sort(); assert_eq!(r, v);
        // Chrome export: the bookmarks bar is not a folder
        let r = lit_html("<DL><p>\n<DT><H3 ADD_DATE=\"1\" PERSONAL_TOOLBAR_FOLDER=\"true\">Barre</H3>\n<DL><p>\n<DT><A HREF=\"https://a.fr/\" ICON=\"data:x\">é a</A>\n<DT><H3>Pro</H3>\n<DL><p>\n<DT><A HREF=\"https://b.fr/\">b</A>\n</DL><p>\n</DL><p>\n<DT><A HREF=\"https://c.fr/\">c</A></DL><p>"); assert_eq!(r.iter().map(|l| (l.titre.as_str(), l.dossier.as_str())).collect::<Vec<_>>(), [("é a", ""), ("b", "Pro"), ("c", "")]) }
    #[test] fn lz4() { let mut b = b"mozLz40\0".to_vec(); b.extend(11u32.to_le_bytes()); b.extend([0x32, b'a', b'b', b'c', 3, 0, 0x20, b'x', b'y']); assert_eq!(mozlz4(&b).unwrap(), b"abcabcabcxy") }
    #[test] fn vrai_profil() { let Some(d) = std::env::var_os("PROFIL_ESSAI") else { return }; let d = PathBuf::from(d); for o in onglets_chromium(&d).unwrap() { println!("ONGLET {} | {} | {} {}", o.url, o.titre, o.fenetre, o.epingle) } for f in favoris_chromium(&d).unwrap_or_default() { println!("FAVORI {} {}", f.url, f.titre) } }
}
