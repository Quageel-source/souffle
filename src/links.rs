//! Souffle as the Windows browser: registration, and links handed over by other programs.
use url::Url;
/// Files Souffle accepts to open.
pub const FICHIERS: [&str; 5] = [".htm", ".html", ".xhtml", ".svg", ".pdf"];
/// What another program may ask to open: a web address, or a document on this PC. Nothing else.
pub fn recu(s: &str) -> Option<String> {
    let s = s.trim().trim_matches('"'); if s.is_empty() || s.len() > 8000 || s.starts_with("--") { return None }
    if let Ok(u) = Url::parse(s) { if matches!(u.scheme(), "http" | "https") { return u.host_str().is_some().then(|| u.to_string()) } if u.scheme() == "file" { return document(&u.to_file_path().ok()?) } }
    document(std::path::Path::new(s))
}
/// What Souffle is asked to do from outside: come forward, open a link, a window, or a site as an app.
#[derive(Clone, PartialEq, Debug)] pub enum Commande { Devant, Lien(String), Fenetre(Option<String>), App(String) }
/// `--app=address`, `--new-window [address]`, or a plain address. An app is always a website: never a file.
pub fn commande(a: &[String]) -> Commande {
    let web = |s: &str| { let s = s.trim().trim_matches('"'); let nu = !s.contains([':', '\\', ' ']) && s.split('/').next().is_some_and(|h| h.contains('.') && !h.starts_with('.')); recu(&if nu { format!("https://{s}") } else { s.to_string() }).filter(|u| u.starts_with("http")) };
    for (i, s) in a.iter().enumerate() { if let Some(u) = s.strip_prefix("--app=") { return web(u).map_or(Commande::Devant, Commande::App) } if s == "--app" { return a.get(i + 1).and_then(|u| web(u)).map_or(Commande::Devant, Commande::App) } if s == "--new-window" { return Commande::Fenetre(a.iter().find(|x| !x.starts_with("--")).and_then(|u| recu(u).or_else(|| web(u)))) } }
    a.first().and_then(|u| recu(u)).map_or(Commande::Devant, Commande::Lien)
}
/// A network share would ask for the Windows credentials: it is refused.
fn document(p: &std::path::Path) -> Option<String> { let t = p.to_string_lossy().to_lowercase(); if t.starts_with("\\\\") || t.starts_with("//") || !FICHIERS.iter().any(|f| t.ends_with(f)) || !p.is_absolute() || !p.is_file() { return None } Url::from_file_path(p).ok().map(|u| u.to_string()) }

#[cfg(windows)] pub use w::*;
#[cfg(windows)] mod w {
    use super::*; use windows::{core::*, Win32::{Foundation::*, System::{DataExchange::COPYDATASTRUCT, Registry::*}, UI::{Shell::*, WindowsAndMessaging::*}}};
    pub const MARQUE: usize = 0x534f_5546; const CLIENT: &str = r"Software\Clients\StartMenuInternet\Souffle"; const CLASSE: &str = r"Software\Classes\SouffleHTML"; const LISTE: &str = r"Software\RegisteredApplications";
    fn pose(cle: &str, nom: &str, v: &str) -> bool { unsafe { let d: Vec<u16> = v.encode_utf16().chain([0]).collect(); let n = HSTRING::from(nom); RegSetKeyValueW(HKEY_CURRENT_USER, &HSTRING::from(cle), if nom.is_empty() { PCWSTR::null() } else { PCWSTR(n.as_ptr()) }, REG_SZ.0, Some(d.as_ptr() as _), d.len() as u32 * 2).is_ok() } }
    fn annonce() { unsafe { SHChangeNotify(SHCNE_ASSOCCHANGED, SHCNF_IDLIST, None, None) } }
    /// Declares Souffle to Windows, for this account only. The choice stays with the user, in the Windows settings.
    pub fn enregistre() -> bool {
        let Ok(e) = std::env::current_exe() else { return false }; let e = e.to_string_lossy().into_owned(); let (ouvre, ic, cap) = (format!("\"{e}\" \"%1\""), format!("{e},0"), format!(r"{CLIENT}\Capabilities"));
        let mut ok = true; for (c, n, v) in [(CLIENT.into(), "", "Souffle"), (format!(r"{CLIENT}\DefaultIcon"), "", &*ic), (format!(r"{CLIENT}\shell\open\command"), "", &format!("\"{e}\"")), (cap.clone(), "ApplicationName", "Souffle"), (cap.clone(), "ApplicationDescription", "Navigateur web léger"), (cap.clone(), "ApplicationIcon", &ic), (format!(r"{cap}\StartMenu"), "StartMenuInternet", "Souffle"), (CLASSE.into(), "", "Document Souffle"), (format!(r"{CLASSE}\DefaultIcon"), "", &ic), (format!(r"{CLASSE}\shell\open\command"), "", &ouvre), (format!(r"{CLASSE}\Application"), "ApplicationName", "Souffle"), (LISTE.into(), "Souffle", &cap)] { ok &= pose(&c, n, v) }
        for p in ["http", "https"] { ok &= pose(&format!(r"{cap}\URLAssociations"), p, "SouffleHTML") } for f in FICHIERS { ok &= pose(&format!(r"{cap}\FileAssociations"), f, "SouffleHTML") } annonce(); ok
    }
    pub fn oublie() { unsafe { for c in [CLIENT, CLASSE] { let _ = RegDeleteTreeW(HKEY_CURRENT_USER, &HSTRING::from(c)); } let _ = RegDeleteKeyValueW(HKEY_CURRENT_USER, &HSTRING::from(LISTE), w!("Souffle")); } annonce() }
    /// Does Souffle already open links from Windows?
    pub fn choisi() -> bool { unsafe { let mut b = [0u16; 128]; let mut n = 256u32; RegGetValueW(HKEY_CURRENT_USER, w!(r"Software\Microsoft\Windows\Shell\Associations\UrlAssociations\https\UserChoice"), w!("ProgId"), RRF_RT_REG_SZ, None, Some(b.as_mut_ptr() as _), Some(&mut n)).is_ok() && String::from_utf16_lossy(&b[..(n as usize / 2).saturating_sub(1).min(128)]) == "SouffleHTML" } }
    /// Hands a request to the Souffle already running.
    pub fn passe(h: HWND, c: &Commande) { let (n, u) = match c { Commande::Lien(u) => (0, u.as_str()), Commande::Fenetre(u) => (1, u.as_deref().unwrap_or("")), Commande::App(u) => (2, u.as_str()), Commande::Devant => (3, "") }; let d: Vec<u16> = u.encode_utf16().collect(); let c = COPYDATASTRUCT { dwData: MARQUE + n, cbData: d.len() as u32 * 2, lpData: d.as_ptr() as _ }; unsafe { SendMessageTimeoutW(h, WM_COPYDATA, WPARAM(0), LPARAM(&c as *const _ as isize), SMTO_ABORTIFHUNG, 5000, None); } }
    /// Reads a request handed over; its sender is not taken at their word.
    pub unsafe fn lit(l: LPARAM) -> Option<Commande> { let c = unsafe { (l.0 as *const COPYDATASTRUCT).as_ref()? }; let n = c.cbData as usize; let q = c.dwData.checked_sub(MARQUE).filter(|q| *q < 4)?; if n > 16_000 { return None } if n == 0 || c.lpData.is_null() { return match q { 1 => Some(Commande::Fenetre(None)), 3 => Some(Commande::Devant), _ => None } } let b = unsafe { std::slice::from_raw_parts(c.lpData as *const u8, n) }; let v: Vec<u16> = b.chunks_exact(2).map(|x| u16::from_le_bytes([x[0], x[1]])).collect(); let u = recu(&String::from_utf16_lossy(&v)); match q { 0 => u.map(Commande::Lien), 1 => Some(Commande::Fenetre(u)), 2 => u.filter(|u| u.starts_with("http")).map(Commande::App), _ => Some(Commande::Devant) } }
}
#[cfg(test)] mod essais { use super::*; #[test] fn commandes() {
    use Commande::*; let c = |a: &[&str]| commande(&a.iter().map(|s| s.to_string()).collect::<Vec<_>>()); let app = |u: &str| App(u.into());
    assert_eq!(c(&[]), Devant); assert_eq!(c(&["https://exemple.fr"]), Lien("https://exemple.fr/".into())); assert_eq!(c(&["--new-window"]), Fenetre(None)); assert_eq!(c(&["--new-window", "https://exemple.fr/a"]), Fenetre(Some("https://exemple.fr/a".into())));
    assert_eq!(c(&["--app=https://exemple.fr/x?a=1"]), app("https://exemple.fr/x?a=1")); assert_eq!(c(&["--app", "exemple.fr"]), app("https://exemple.fr/")); assert_eq!(c(&["--app=exemple.fr/mail"]), app("https://exemple.fr/mail"));
    for s in ["javascript:alert(1)", "file:///C:/a.html", "neo://reglages", "C:\\a.html", "\\\\serveur\\a.html", "", "data:text/html,x"] { assert_eq!(c(&[&format!("--app={s}")]), Devant, "{s}") } } #[test] fn liens() {
    assert_eq!(recu("https://exemple.fr/a b").as_deref(), Some("https://exemple.fr/a%20b")); assert_eq!(recu("\"http://exemple.fr\"").as_deref(), Some("http://exemple.fr/")); for s in ["javascript:alert(1)", "neo://reglages", "--enregistre", "data:text/html,x", "ms-settings:x", "", "\\\\serveur\\a.html", "//serveur/a.html", "file://serveur/a.html", "/etc/passwd", "a.html"] { assert!(recu(s).is_none(), "{s}") }
    let f = std::env::temp_dir().join("souffle essai.html"); std::fs::write(&f, "x").unwrap(); assert!(recu(&f.to_string_lossy()).unwrap().ends_with("/souffle%20essai.html")); assert!(recu("/tmp/nexiste-pas.html").is_none()) } }
