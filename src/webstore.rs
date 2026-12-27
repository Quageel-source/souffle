//! Extensions from the Chrome Web Store and Microsoft Edge Add-ons.
//! Souffle asks the store for the package, checks every signature it carries, and checks that the signing key is the one
//! the extension's identifier is made from. The transport does not matter then: a modified package cannot pass.
#[derive(Clone, Copy, PartialEq, Debug)] pub enum Magasin { Chrome, Edge }
impl Magasin {
    pub fn nom(self) -> &'static str { match self { Magasin::Chrome => "chrome", Magasin::Edge => "edge" } }
    pub fn de(n: &str) -> Option<Magasin> { match n { "chrome" => Some(Magasin::Chrome), "edge" => Some(Magasin::Edge), _ => None } }
    pub fn accueil(self) -> &'static str { match self { Magasin::Chrome => "https://chromewebstore.google.com/category/extensions", Magasin::Edge => "https://microsoftedge.microsoft.com/addons/Microsoft-Edge-Extensions-Home" } }
    fn demande(self, reponse: &str, id: &str, version: &str, moteur: &str) -> String {
        let base = match self { Magasin::Chrome => "https://clients2.google.com/service/update2/crx", Magasin::Edge => "https://edge.microsoft.com/extensionwebstorebase/v1/crx" };
        let v = if version.is_empty() { String::new() } else { format!("%26v%3D{version}") }; format!("{base}?response={reponse}&prodversion={moteur}&acceptformat=crx3&x=id%3D{id}{v}%26installsource%3Dondemand%26uc")
    }
}
fn bon_id(s: &str) -> bool { s.len() == 32 && s.bytes().all(|c| (b'a'..=b'p').contains(&c)) }
/// The store and the extension shown by the page at address `u`, if it is an extension's own page.
pub fn fiche(u: &str) -> Option<(Magasin, String)> {
    let u = url::Url::parse(u).ok()?; if u.scheme() != "https" { return None } let p: Vec<&str> = u.path().split('/').filter(|p| !p.is_empty()).collect();
    let (m, p) = match (u.host_str()?, p.as_slice()) { ("chromewebstore.google.com", ["detail", r @ ..]) => (Magasin::Chrome, r), ("chrome.google.com", ["webstore", "detail", r @ ..]) => (Magasin::Chrome, r), ("microsoftedge.microsoft.com", ["addons", "detail", r @ ..]) => (Magasin::Edge, r), _ => return None };
    p.iter().take(2).find(|p| bon_id(p)).map(|p| (m, p.to_string()))
}
/// True if version `a` comes after version `b`.
pub fn apres(a: &str, b: &str) -> bool { let f = |v: &str| { let mut n: Vec<u32> = v.split('.').map(|x| x.parse().unwrap_or(0)).collect(); n.resize(4, 0); n }; f(a) > f(b) }
/// Version announced by the store in its answer.
fn annonce(x: &str) -> Option<String> { let i = x.find("<updatecheck")?; let b = &x[i..i + x[i..].find('>')?]; let v = &b[b.find(" version=\"")? + 10..]; let v = &v[..v.find('"')?]; (v.len() < 24 && v.bytes().all(|c| c.is_ascii_digit() || c == b'.')).then(|| v.to_string()) }

fn nombre(b: &[u8], i: &mut usize) -> Option<usize> { let (mut r, mut s) = (0usize, 0); loop { let c = *b.get(*i)?; *i += 1; r |= ((c & 127) as usize).checked_shl(s)?; if c < 128 { return Some(r) } s += 7; if s > 28 { return None } } }
/// Fields of a message whose values are all byte strings.
fn champs(b: &[u8]) -> Option<Vec<(usize, &[u8])>> { let (mut i, mut v) = (0, vec![]); while i < b.len() { let t = nombre(b, &mut i)?; if t & 7 != 2 { return None } let l = nombre(b, &mut i)?; let f = i.checked_add(l)?; v.push((t >> 3, b.get(i..f)?)); i = f } Some(v) }
pub struct Preuve<'a> { pub courbe: bool, pub cle: &'a [u8], pub sig: &'a [u8] }
pub struct Paquet<'a> { pub id: [u8; 16], pub preuves: Vec<Preuve<'a>>, tete: &'a [u8], pub zip: &'a [u8] }
/// Reads the header of a package. Nothing is verified yet.
pub fn ouvre(b: &[u8]) -> Option<Paquet<'_>> {
    let u4 = |i: usize| Some(u32::from_le_bytes(b.get(i..i + 4)?.try_into().ok()?) as usize); if !b.starts_with(b"Cr24") || u4(4)? != 3 { return None } let f = 12usize.checked_add(u4(8)?)?; let h = champs(b.get(12..f)?)?; let mut p = vec![]; let mut tete = None;
    for (k, v) in h { match k { 2 | 3 => { let c = champs(v)?; let lit = |n| c.iter().find(|c| c.0 == n).map(|c| c.1); p.push(Preuve { courbe: k == 3, cle: lit(1)?, sig: lit(2)? }) } 10000 if tete.is_none() => tete = Some(v), 10000 => return None, _ => {} } }
    let tete = tete?; let id = champs(tete)?.iter().find(|c| c.0 == 1)?.1.try_into().ok()?; if p.is_empty() || p.len() > 8 { return None } Some(Paquet { id, preuves: p, tete, zip: b.get(f..)? })
}
pub fn nom_id(id: &[u8; 16]) -> String { id.iter().flat_map(|c| [(b'a' + (c >> 4)) as char, (b'a' + (c & 15)) as char]).collect() }
impl Paquet<'_> { pub fn signe(&self) -> Vec<u8> { let mut m = b"CRX3 SignedData\0".to_vec(); m.extend((self.tete.len() as u32).to_le_bytes()); m.extend(self.tete); m.extend(self.zip); m } }
/// Element of a DER structure: its type, its content, what follows.
fn der(b: &[u8]) -> Option<(u8, &[u8], &[u8])> { let t = *b.first()?; let n = *b.get(1)? as usize; let (n, d) = match n { 0..=127 => (n, 2), 0x81 => (*b.get(2)? as usize, 3), 0x82 => ((*b.get(2)? as usize) << 8 | *b.get(3)? as usize, 4), _ => return None }; Some((t, b.get(d..d + n)?, b.get(d + n..)?)) }
fn entier(b: &[u8]) -> &[u8] { let i = b.iter().position(|c| *c != 0).unwrap_or(b.len()); &b[i..] }
/// Key bits of a public key file (SubjectPublicKeyInfo).
fn cle_nue(b: &[u8]) -> Option<&[u8]> { let (0x30, s, _) = der(b)? else { return None }; let (0x30, _, r) = der(s)? else { return None }; let (3, k, _) = der(r)? else { return None }; (*k.first()? == 0).then(|| &k[1..]) }
/// Two integers in a sequence: an RSA key (modulus, exponent) or an elliptic curve signature (r, s).
fn deux(b: &[u8]) -> Option<(&[u8], &[u8])> { let (0x30, s, _) = der(b)? else { return None }; let (2, x, r) = der(s)? else { return None }; let (2, y, _) = der(r)? else { return None }; Some((entier(x), entier(y))) }
pub fn b64(b: &[u8]) -> String { const A: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/"; b.chunks(3).flat_map(|c| { let n = (c[0] as u32) << 16 | (*c.get(1).unwrap_or(&0) as u32) << 8 | *c.get(2).unwrap_or(&0) as u32; (0..4).map(move |i| if i > c.len() { '=' } else { A[(n >> (18 - 6 * i) & 63) as usize] as char }) }).collect() }

#[cfg(windows)] pub use w::*;
#[cfg(windows)] mod w {
    use super::*; use windows::Win32::{Foundation::{HWND, LPARAM, WPARAM}, Security::Cryptography::*, UI::WindowsAndMessaging::PostMessageW}; use std::sync::Mutex; use crate::{maj::lit_web_libre, paquet};
    /// Key the Chrome Web Store adds to everything it publishes, recognized by its digest.
    const CHROME: [u8; 32] = [0x61, 0xf7, 0xf2, 0xa6, 0xbf, 0xcf, 0x74, 0xcd, 0x0b, 0xc1, 0xfe, 0x24, 0x97, 0xcc, 0x9b, 0x04, 0x25, 0x4c, 0x65, 0x8f, 0x79, 0xf2, 0x14, 0x53, 0x92, 0x86, 0x7e, 0xa8, 0x36, 0x63, 0x67, 0xcf];
    fn sha(b: &[u8]) -> Option<[u8; 32]> { let mut h = [0u8; 32]; unsafe { BCryptHash(BCRYPT_SHA256_ALG_HANDLE, None, b, &mut h) }.is_ok().then_some(h) }
    fn exacte(p: &Preuve, h: &[u8; 32]) -> Option<bool> { unsafe {
        let nue = cle_nue(p.cle)?; let mut k = BCRYPT_KEY_HANDLE::default(); let mut b = vec![]; let mut sig = p.sig.to_vec();
        let r = if p.courbe { if nue.len() != 65 || nue[0] != 4 { return None } let (r, s) = deux(p.sig)?; if r.len() > 32 || s.len() > 32 { return None } sig = vec![0; 64]; sig[32 - r.len()..32].copy_from_slice(r); sig[64 - s.len()..].copy_from_slice(s); b.extend(BCRYPT_ECDSA_PUBLIC_P256_MAGIC.to_le_bytes()); b.extend(32u32.to_le_bytes()); b.extend(&nue[1..]); BCryptImportKeyPair(BCRYPT_ECDSA_P256_ALG_HANDLE, None, BCRYPT_ECCPUBLIC_BLOB, &mut k, &b, 0) }
        else { let (m, e) = deux(nue)?; if !(128..=1024).contains(&m.len()) || e.is_empty() || e.len() > 8 { return None } b.extend(BCRYPT_RSAPUBLIC_MAGIC.0.to_le_bytes()); for n in [m.len() * 8, e.len(), m.len(), 0, 0] { b.extend((n as u32).to_le_bytes()) } b.extend(e); b.extend(m); BCryptImportKeyPair(BCRYPT_RSA_ALG_HANDLE, None, BCRYPT_RSAPUBLIC_BLOB, &mut k, &b, 0) };
        if r.is_err() { return None } let i = BCRYPT_PKCS1_PADDING_INFO { pszAlgId: BCRYPT_SHA256_ALGORITHM }; let ok = if p.courbe { BCryptVerifySignature(k, None, h, &sig, BCRYPT_FLAGS(0)) } else { BCryptVerifySignature(k, Some(&i as *const _ as _), h, &sig, BCRYPT_PAD_PKCS1) }.is_ok(); let _ = BCryptDestroyKey(k); Some(ok)
    } }
    /// Checks a package received for extension `id`. Returns its public key.
    pub fn verifie(b: &[u8], id: &str, m: Magasin) -> Option<Vec<u8>> {
        let p = ouvre(b)?; if nom_id(&p.id) != id { return None } let h = sha(&p.signe())?; let mut cle = None; let mut magasin = m == Magasin::Edge;
        for q in &p.preuves { if exacte(q, &h) != Some(true) { return None } let s = sha(q.cle)?; if s[..16] == p.id { cle = Some(q.cle.to_vec()) } magasin |= s == CHROME } cle.filter(|_| magasin)
    }
    pub struct Recu { pub m: Magasin, pub id: String, pub fichiers: Vec<(String, Vec<u8>)>, pub man: paquet::Manifeste }
    /// `Pose`: asked from a store page. `Neuve`: newer version of an installed extension. `Vu`: search finished, with the number of failures.
    pub enum Reponse { Pose(Result<Recu, &'static str>), Neuve(Recu), Vu(usize) }
    static BOITE: Mutex<Vec<Reponse>> = Mutex::new(vec![]);
    pub fn reponses() -> Vec<Reponse> { BOITE.lock().map(|mut b| std::mem::take(&mut *b)).unwrap_or_default() }
    fn rend(h: isize, msg: u32, r: Reponse) { if let Ok(mut b) = BOITE.lock() { b.push(r) } unsafe { let _ = PostMessageW(Some(HWND(h as _)), msg, WPARAM(0), LPARAM(0)); } }
    fn recoit(m: Magasin, id: &str, moteur: &str) -> Result<Recu, &'static str> {
        let b = lit_web_libre(&m.demande("redirect", id, "", moteur), 150 << 20).ok_or("Le magasin n’a pas donné cette extension")?; let cle = verifie(&b, id, m).ok_or("Signature incorrecte : rien n’a été installé")?;
        let f = paquet::zip(&b).and_then(|f| paquet::prepare(f, &b64(&cle))).ok_or("Ce fichier ne contient pas une extension lisible")?; let man = paquet::manifeste(&f).ok_or("Ce fichier ne contient pas une extension lisible")?; if man.theme { return Err("Les thèmes ne sont pas pris en charge") } Ok(Recu { m, id: id.into(), fichiers: f, man })
    }
    pub fn demande(h: isize, msg: u32, m: Magasin, id: String, moteur: String) { std::thread::spawn(move || rend(h, msg, Reponse::Pose(recoit(m, &id, &moteur)))); }
    /// Asks each store whether there is a newer version. `l`: store, identifier and version of the installed extensions.
    pub fn cherche(h: isize, msg: u32, l: Vec<(Magasin, String, String)>, moteur: String) { std::thread::spawn(move || { let mut rate = 0; for (m, id, v) in l { match lit_web_libre(&m.demande("updatecheck", &id, &v, &moteur), 200_000).and_then(|b| String::from_utf8(b).ok()) { Some(x) => if annonce(&x).is_some_and(|n| apres(&n, &v)) { match recoit(m, &id, &moteur) { Ok(r) => rend(h, msg, Reponse::Neuve(r)), Err(_) => rate += 1 } }, None => rate += 1 } } rend(h, msg, Reponse::Vu(rate)) }); }
    #[cfg(test)] mod essais { use super::*;
        /// Real packages, if they are at hand: SOUFFLE_CRX="chrome:id:file;edge:id:file"
        #[test] fn paquets() { for x in std::env::var("SOUFFLE_CRX").unwrap_or_default().split(';').filter(|x| !x.is_empty()) { let v: Vec<&str> = x.splitn(3, ':').collect(); let m = Magasin::de(v[0]).unwrap(); let mut b = std::fs::read(v[2]).unwrap(); let c = verifie(&b, v[1], m).expect("signature"); assert_eq!(nom_id(sha(&c).unwrap()[..16].try_into().unwrap()), v[1]); assert!(verifie(&b, "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa", m).is_none()); if m == Magasin::Edge { assert!(verifie(&b, v[1], Magasin::Chrome).is_none()) }
            let n = b.len() / 2; b[n] ^= 1; assert!(verifie(&b, v[1], m).is_none(), "contenu modifie"); b[n] ^= 1; b[400] ^= 1; assert!(verifie(&b, v[1], m).is_none(), "entete modifie"); b[400] ^= 1; let f = crate::paquet::zip(&b).and_then(|f| crate::paquet::prepare(f, &b64(&c))).unwrap(); let q = crate::paquet::manifeste(&f).unwrap(); println!("{} {} {:?} {:?} {:?}", q.nom, q.version, q.droits, q.popup, q.options); assert!(f.iter().all(|f| !f.0.starts_with("_metadata/"))) } }
    }
}
#[cfg(test)] mod tests { use super::*;
    #[test] fn fiches() { let i = "ddkjiahejlhfcafbddmgiahcphecmpfh"; let o = |u: &str| fiche(u).map(|f| (f.0, f.1 == i));
        assert_eq!(o(&format!("https://chromewebstore.google.com/detail/ublock-origin-lite/{i}?hl=fr")), Some((Magasin::Chrome, true))); assert_eq!(o(&format!("https://chromewebstore.google.com/detail/{i}")), Some((Magasin::Chrome, true))); assert_eq!(o(&format!("https://microsoftedge.microsoft.com/addons/detail/x/{i}")), Some((Magasin::Edge, true)));
        for u in [format!("https://exemple.fr/detail/x/{i}"), format!("http://chromewebstore.google.com/detail/x/{i}"), format!("https://chromewebstore.google.com.exemple.fr/detail/{i}"), "https://chromewebstore.google.com/detail/abc".into(), format!("https://chromewebstore.google.com/search/{i}")] { assert_eq!(o(&u), None, "{u}") } }
    #[test] fn versions() { assert!(apres("1.10", "1.9.9")); assert!(!apres("1.0", "1.0.0.0")); assert!(!apres("1.2", "1.3")); assert_eq!(annonce("<a><updatecheck status=\"ok\" codebase=\"x\" version=\"2.0.1\"/></a>").as_deref(), Some("2.0.1")); assert_eq!(annonce("<updatecheck status=\"noupdate\"/>"), None); assert_eq!(annonce("<updatecheck version=\"1;rm\"/>"), None) }
    #[test] fn lecture() { assert_eq!((b64(b"a"), b64(b"ab"), b64(b"abc")), ("YQ==".into(), "YWI=".into(), "YWJj".into())); assert!(ouvre(b"Cr24\x03\0\0\0\xff\xff\xff\xff").is_none()); assert!(ouvre(b"Cr24\x02\0\0\0\0\0\0\0").is_none()); assert_eq!(nom_id(&[0x0f; 16]), "ap".repeat(16)); assert!(champs(&[0x12, 0xff, 0xff, 0xff, 0xff, 0x7f]).is_none()); for i in 0..60 { let v: Vec<u8> = (0..i).map(|x| (x * 37 + i) as u8).collect(); let _ = (champs(&v), der(&v), cle_nue(&v), deux(&v)); } }
}
