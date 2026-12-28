//! Updates from the versions published on GitHub.
//! One small question every few minutes while Souffle is open, without any identifier; GitHub answers "nothing new" in a few bytes. Nothing is installed without a click, and the received file
//! must match the SHA-256 digest announced by GitHub, and carry the signature of Souffle's author: taking over the GitHub account is not enough to send a false update. Everything goes through HTTPS, verified by Windows.
pub const DEPOT: &str = "Quageel-source/souffle";
#[derive(Clone, Debug, PartialEq)] pub struct Version { pub nom: String, pub url: String, pub sha: String, pub taille: u64, pub sig: String }
#[derive(Clone, Default)] pub enum Etat { #[default] Rien, Cherche, AJour, Dispo(Version), Recoit(Version), Echec(&'static str) }
/// `Pareil`: nothing changed since the last answer.
pub enum Reponse { Pareil, Cherche(Result<Option<Version>, &'static str>), Recu(Result<std::path::PathBuf, &'static str>) }

const NON_SIGNEE: &str = "Cette version n’est pas signée par l’auteur de Souffle : elle est refusée";
/// Public keys whose signature is accepted, one per line. Several allow changing key without leaving anyone behind.
#[cfg(windows)] fn cles() -> Vec<String> { if cfg!(feature = "essai") { if let Ok(c) = std::env::var("SOUFFLE_CLE") { return vec![c] } } include_str!("signing-keys.txt").lines().map(|l| l.trim().to_string()).filter(|l| l.len() == 128).collect() }
/// Was this version, with this very installer, signed by the author?
#[cfg(windows)] fn signee(v: &Version) -> bool { let c = cles(); let c: Vec<&str> = c.iter().map(|c| c.as_str()).collect(); w::lit_web(&v.sig, 400, "").and_then(|b| String::from_utf8(b).ok()).is_some_and(|s| crate::signature::verifie(&c, &crate::signature::message(&v.nom, &v.sha), &s)) }
fn nombres(v: &str) -> Option<[u32; 3]> { let v = v.trim_start_matches('v'); let mut i = v.split('.').map(|x| x.parse::<u32>().ok()); let r = [i.next()??, i.next()??, i.next()??]; i.next().is_none().then_some(r) }
/// Reads GitHub's answer; returns the version if it is newer and complete.
pub fn lit(b: &[u8], ici: &str, essai: bool) -> Result<Option<Version>, &'static str> {
    let v: serde_json::Value = serde_json::from_slice(b).map_err(|_| "Réponse de GitHub illisible")?; let nom = v["tag_name"].as_str().unwrap_or("").trim_start_matches('v').to_string();
    let (Some(a), Some(b)) = (nombres(&nom), nombres(ici)) else { return Err("Réponse de GitHub illisible") }; if a <= b || v["draft"] == true || v["prerelease"] == true { return Ok(None) }
    let f = v["assets"].as_array().and_then(|a| a.iter().find(|f| f["name"] == "Installer-Souffle.exe")).ok_or("Cette version n’a pas d’installateur")?;
    let url = f["browser_download_url"].as_str().unwrap_or("").to_string(); if !essai && url != format!("https://github.com/{DEPOT}/releases/download/{}/Installer-Souffle.exe", v["tag_name"].as_str().unwrap_or("")) { return Err("Adresse de téléchargement inattendue") }
    let sig = v["assets"].as_array().and_then(|a| a.iter().find(|f| f["name"] == "Installer-Souffle.exe.sig")).and_then(|f| f["browser_download_url"].as_str()).ok_or(NON_SIGNEE)?.to_string(); if sig != format!("{url}.sig") { return Err(NON_SIGNEE) }
    let sha = f["digest"].as_str().and_then(|d| d.strip_prefix("sha256:")).filter(|d| d.len() == 64 && d.bytes().all(|c| c.is_ascii_hexdigit())).ok_or("GitHub ne donne pas l’empreinte du fichier")?.to_ascii_lowercase();
    let taille = f["size"].as_u64().filter(|t| (100_000..60_000_000).contains(t)).ok_or("Taille de fichier inattendue")?; Ok(Some(Version { nom, url, sha, taille, sig }))
}
#[cfg(windows)] pub use w::*;
#[cfg(windows)] mod w {
    use super::*; use windows::{core::{PCWSTR, HSTRING, w}, Win32::{Foundation::*, Networking::WinHttp::*, Security::Cryptography::*, UI::WindowsAndMessaging::PostMessageW}}; use std::{ffi::c_void, sync::Mutex};
    static BOITE: Mutex<Vec<Reponse>> = Mutex::new(vec![]);
    pub fn reponses() -> Vec<Reponse> { BOITE.lock().map(|mut b| std::mem::take(&mut *b)).unwrap_or_default() }
    struct H(*mut c_void); impl Drop for H { fn drop(&mut self) { if !self.0.is_null() { unsafe { let _ = WinHttpCloseHandle(self.0); } } } }
    /// Bounded HTTPS read, through the Windows library.
    pub fn lit_web(url: &str, max: usize, en: &str) -> Option<Vec<u8>> { lit_(url, max, en, false, None) }
    /// Same, but the server may send elsewhere, even without encryption: only for files whose signature is checked afterwards.
    pub fn lit_web_libre(url: &str, max: usize) -> Option<Vec<u8>> { lit_(url, max, "", true, None) }
    /// `marque`: what the server gave last time to recognize its answer. If it is still valid, the answer is empty.
    fn lit_(url: &str, max: usize, en: &str, libre: bool, marque: Option<&mut String>) -> Option<Vec<u8>> { unsafe {
        let u = url::Url::parse(url).ok()?; let sur = u.scheme() == "https"; if !sur && !cfg!(feature = "essai") { return None }
        let s = H(WinHttpOpen(&HSTRING::from(concat!("Souffle/", env!("CARGO_PKG_VERSION"))), WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY, PCWSTR::null(), PCWSTR::null(), 0)); if s.0.is_null() { return None } let _ = WinHttpSetTimeouts(s.0, 10_000, 10_000, 15_000, 30_000);
        let c = H(WinHttpConnect(s.0, &HSTRING::from(u.host_str()?), u.port_or_known_default()?, 0)); if c.0.is_null() { return None } let ch = match u.query() { Some(q) => format!("{}?{q}", u.path()), None => u.path().into() };
        let r = H(WinHttpOpenRequest(c.0, w!("GET"), &HSTRING::from(ch), PCWSTR::null(), PCWSTR::null(), std::ptr::null(), if sur { WINHTTP_FLAG_SECURE } else { WINHTTP_OPEN_REQUEST_FLAGS(0) })); if r.0.is_null() { return None }
        if libre { WinHttpSetOption(Some(r.0), WINHTTP_OPTION_REDIRECT_POLICY, Some(&WINHTTP_OPTION_REDIRECT_POLICY_ALWAYS.to_le_bytes())).ok()?; }
        let e: Vec<u16> = en.encode_utf16().collect(); WinHttpSendRequest(r.0, (!e.is_empty()).then_some(&e[..]), None, 0, 0, 0).ok()?; WinHttpReceiveResponse(r.0, std::ptr::null_mut()).ok()?;
        let (mut code, mut n) = (0u32, 4u32); WinHttpQueryHeaders(r.0, WINHTTP_QUERY_STATUS_CODE | WINHTTP_QUERY_FLAG_NUMBER, PCWSTR::null(), Some(&mut code as *mut _ as _), &mut n, std::ptr::null_mut()).ok()?; if code == 304 && marque.is_some() { return Some(vec![]) } if code != 200 { return None }
        if let Some(m) = marque { let mut b = [0u16; 200]; let mut n = 400u32; if WinHttpQueryHeaders(r.0, WINHTTP_QUERY_ETAG, PCWSTR::null(), Some(b.as_mut_ptr() as _), &mut n, std::ptr::null_mut()).is_ok() { *m = String::from_utf16_lossy(&b[..(n as usize / 2).min(200)]).chars().filter(|c| c.is_ascii_graphic()).collect() } }
        let mut v = vec![]; let mut b = vec![0u8; 65536]; loop { let mut n = 0u32; WinHttpReadData(r.0, b.as_mut_ptr() as _, b.len() as u32, &mut n).ok()?; if n == 0 { return Some(v) } v.extend_from_slice(&b[..n as usize]); if v.len() > max { return None } }
    } }
    pub fn empreinte(b: &[u8]) -> String { let mut h = [0u8; 32]; if unsafe { BCryptHash(BCRYPT_SHA256_ALG_HANDLE, None, b, &mut h) }.is_err() { return String::new() } h.iter().map(|x| format!("{x:02x}")).collect() }
    fn rend(h: isize, m: u32, r: Reponse) { if let Ok(mut b) = BOITE.lock() { b.push(r) } unsafe { let _ = PostMessageW(Some(HWND(h as _)), m, WPARAM(0), LPARAM(0)); } }
    fn adresse() -> (String, bool) { if cfg!(feature = "essai") { if let Ok(u) = std::env::var("SOUFFLE_MAJ") { return (u, true) } } (format!("https://api.github.com/repos/{DEPOT}/releases/latest"), false) }
    static MARQUE: Mutex<String> = Mutex::new(String::new());
    /// `tout`: asks for a full answer even if nothing changed.
    pub fn cherche(h: isize, m: u32, tout: bool) { std::thread::spawn(move || { let (u, e) = adresse(); let mut k = if tout { String::new() } else { MARQUE.lock().map(|k| k.clone()).unwrap_or_default() }; let vu = if k.is_empty() { String::new() } else { format!("If-None-Match: {k}\r\n") };
        let r = lit_(&u, 400_000, &format!("Accept: application/vnd.github+json\r\nX-GitHub-Api-Version: 2022-11-28\r\n{vu}"), false, Some(&mut k)); if r.as_ref().is_some_and(|b| b.is_empty()) { return rend(h, m, Reponse::Pareil) } if let Ok(mut q) = MARQUE.lock() { *q = if r.is_some() { k } else { String::new() } } let r = r.ok_or("GitHub ne répond pas, ou aucune version n’est publiée").and_then(|b| lit(&b, env!("CARGO_PKG_VERSION"), e)).and_then(|v| match v { Some(v) if !signee(&v) => Err(NON_SIGNEE), v => Ok(v) }); if r.is_err() && let Ok(mut q) = MARQUE.lock() { q.clear() } rend(h, m, Reponse::Cherche(r)) }); }
    pub fn recoit(h: isize, m: u32, v: Version, d: std::path::PathBuf) { std::thread::spawn(move || { let r = (|| { if !signee(&v) { return Err(NON_SIGNEE) } let b = lit_web(&v.url, v.taille as usize, "").ok_or("Le téléchargement a échoué")?; if b.len() as u64 != v.taille || empreinte(&b) != v.sha { return Err("Le fichier reçu ne correspond pas à l’empreinte : rien n’a été installé") } std::fs::create_dir_all(&d).map_err(|_| "Le fichier n’a pas pu être écrit")?; let f = d.join("Installer-Souffle.exe"); std::fs::write(&f, b).map_err(|_| "Le fichier n’a pas pu être écrit")?; Ok(f) })(); rend(h, m, Reponse::Recu(r)) }); }
    /// Reads the file again right before running it: it must not have changed in between.
    pub fn lance(f: &std::path::Path, v: &Version) -> bool {
        if !std::fs::read(f).is_ok_and(|b| empreinte(&b) == v.sha) { return false } let Some(d) = std::env::current_exe().ok().and_then(|p| Some(p.parent()?.to_path_buf())) else { return false };
        use std::os::windows::process::CommandExt; std::process::Command::new(f).raw_arg(format!("/S /MAJ /D={}", d.display())).spawn().is_ok()
    }
}
#[cfg(test)] mod tests { use super::*;
    fn j(tag: &str, url: &str, dig: &str) -> Vec<u8> { format!(r#"{{"tag_name":"{tag}","draft":false,"prerelease":false,"assets":[{{"name":"Installer-Souffle.exe","browser_download_url":"{url}","digest":{dig},"size":1500000}},{{"name":"Installer-Souffle.exe.sig","browser_download_url":"{url}.sig"}}]}}"#).into_bytes() }
    #[test] fn keys() { let l: Vec<&str> = include_str!("signing-keys.txt").lines().collect(); assert!(!l.is_empty() && l.iter().all(|k| k.len() == 128 && k.bytes().all(|c| c.is_ascii_hexdigit()))) }
    #[test] fn unsigned() { let d = format!("\"sha256:{}\"", "ab".repeat(32)); let b = String::from_utf8(j("v0.12.0", "https://github.com/Quageel-source/souffle/releases/download/v0.12.0/Installer-Souffle.exe", &d)).unwrap(); assert!(lit(b.as_bytes(), "0.11.0", false).is_ok()); assert_eq!(lit(b.replace("Souffle.exe.sig\",", "autre\",").as_bytes(), "0.11.0", false), Err(NON_SIGNEE)); assert_eq!(lit(b.replace("exe.sig\"}", "exe.faux\"}").as_bytes(), "0.11.0", false), Err(NON_SIGNEE)) }
    #[test] fn versions() {
        let d = format!("\"sha256:{}\"", "ab".repeat(32)); let u = "https://github.com/Quageel-source/souffle/releases/download/v0.12.0/Installer-Souffle.exe";
        assert_eq!(lit(&j("v0.12.0", u, &d), "0.11.0", false).unwrap().unwrap().nom, "0.12.0"); assert_eq!(lit(&j("v0.12.0", u, &d), "0.12.0", false), Ok(None)); assert_eq!(lit(&j("v0.9.0", u, &d), "0.11.0", false), Ok(None)); assert_eq!(lit(&j("v0.10.0", u, &d), "0.9.9", false).is_err(), true);
        assert!(lit(&j("v0.12.0", "https://exemple.fr/Installer-Souffle.exe", &d), "0.11.0", false).is_err()); assert!(lit(&j("v0.12.0", u, "null"), "0.11.0", false).is_err()); assert!(lit(b"<html>", "0.11.0", false).is_err()); assert!(lit(&j("n'importe", u, &d), "0.11.0", false).is_err())
    }
}
