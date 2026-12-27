//! Page translation on this PC: Bergamot engine and Firefox models, fetched from their publishers on first use.
//! The text of pages never leaves the computer; only the models are downloaded, once.
use std::path::Path;
pub const MOTEUR: &str = "https://registry.npmjs.org/@browsermt/bergamot-translator/-/bergamot-translator-0.4.9.tgz";
/// Digest of this exact version of the engine: any other file is refused.
const MOTEUR_SHA: &str = "9011be93222d839d7448ffdf00549d53ce8f541fd782ffc79779d1756397c41f";
pub const MODELES: &str = "https://storage.googleapis.com/moz-fx-translations-data--303e-prod-translations-data/db/models.json";
const BASE: &str = "https://storage.googleapis.com/moz-fx-translations-data--303e-prod-translations-data/";
pub const LANGUES: [(&str, &str); 33] = [("en", "Anglais"), ("fr", "Français"), ("de", "Allemand"), ("es", "Espagnol"), ("it", "Italien"), ("pt", "Portugais"), ("nl", "Néerlandais"), ("pl", "Polonais"), ("ru", "Russe"), ("uk", "Ukrainien"), ("ja", "Japonais"), ("zh", "Chinois"), ("ko", "Coréen"), ("ar", "Arabe"), ("tr", "Turc"), ("sv", "Suédois"), ("da", "Danois"), ("fi", "Finnois"), ("cs", "Tchèque"), ("hu", "Hongrois"), ("ro", "Roumain"), ("el", "Grec"), ("bg", "Bulgare"), ("he", "Hébreu"), ("id", "Indonésien"), ("ca", "Catalan"), ("sk", "Slovaque"), ("sl", "Slovène"), ("fa", "Persan"), ("hi", "Hindi"), ("th", "Thaï"), ("vi", "Vietnamien"), ("et", "Estonien")];
pub fn nom(c: &str) -> Option<&'static str> { LANGUES.iter().find(|l| l.0 == c).map(|l| l.1) }
/// Pairs to load: everything goes through English when it is neither the source nor the target.
pub fn paires(de: &str, vers: &str) -> Vec<String> { if de == "en" || vers == "en" { vec![format!("{de}-{vers}")] } else { vec![format!("{de}-en"), format!("en-{vers}")] } }
pub fn presente(d: &Path, p: &str) -> bool { d.join(p).join("vocabs.json").is_file() }
pub fn moteur_la(d: &Path) -> bool { d.join("worker").join("bergamot-translator-worker.wasm").is_file() && d.join("translator.js").is_file() }
pub fn installees(d: &Path) -> Vec<String> { let mut v: Vec<String> = std::fs::read_dir(d).into_iter().flatten().flatten().filter_map(|e| e.file_name().into_string().ok()).filter(|n| n.contains('-') && presente(d, n)).collect(); v.sort(); v }
pub fn poids(d: &Path) -> u64 { std::fs::read_dir(d).into_iter().flatten().flatten().map(|e| match e.metadata() { Ok(m) if m.is_dir() => poids(&e.path()), Ok(m) => m.len(), _ => 0 }).sum() }

pub struct Fichier { pub nom: String, pub url: String, pub sha: Option<String>, pub taille: Option<usize> }
/// Files of a pair in Mozilla's registry. The names come from outside: they are checked.
pub fn modele(j: &[u8], p: &str) -> Option<Vec<Fichier>> {
    let j: serde_json::Value = serde_json::from_slice(j).ok()?; let l = j["models"][p].as_array()?; let m = l.iter().find(|m| m["releaseStatus"] == "Release").or_else(|| l.iter().find(|m| m["releaseStatus"] == "Release Desktop"))?; let mut v = vec![];
    for (n, f) in m["files"].as_object()? { if !matches!(n.as_str(), "model" | "lexicalShortlist" | "vocab" | "srcVocab" | "trgVocab") { continue } let c = f["path"].as_str()?; if !c.starts_with("models/") || c.contains("..") || !c.ends_with(".gz") { return None } v.push(Fichier { nom: n.clone(), url: format!("{BASE}{c}"), sha: f["uncompressedHash"].as_str().map(String::from), taille: f["uncompressedSize"].as_u64().map(|t| t as usize) }) }
    (v.iter().any(|f| f.nom == "model") && v.iter().any(|f| f.nom == "lexicalShortlist") && v.iter().any(|f| f.nom == "vocab" || f.nom == "trgVocab")).then_some(v)
}
pub fn degonfle(b: &[u8], max: usize) -> Option<Vec<u8>> { use std::io::Read; let mut v = vec![]; flate2::read::GzDecoder::new(b).take(max as u64 + 1).read_to_end(&mut v).ok()?; (v.len() <= max).then_some(v) }
/// The four useful files of an npm archive.
pub fn archive(b: &[u8]) -> Option<Vec<(&'static str, Vec<u8>)>> {
    let t = degonfle(b, 30 << 20)?; let mut v = vec![]; let mut i = 0; while i + 512 <= t.len() { let e = &t[i..i + 512]; if e[0] == 0 { break } let n = std::str::from_utf8(&e[..100]).ok()?.trim_end_matches('\0'); let l = usize::from_str_radix(std::str::from_utf8(&e[124..136]).ok()?.trim_matches(|c: char| c == '\0' || c == ' '), 8).ok()?; let c = t.get(i + 512..i + 512 + l)?;
        for f in ["translator.js", "worker/translator-worker.js", "worker/bergamot-translator-worker.js", "worker/bergamot-translator-worker.wasm"] { if n.strip_prefix("package/") == Some(f) { v.push((f, c.to_vec())) } } i += 512 + l.div_ceil(512) * 512 } (v.len() == 4).then_some(v)
}
pub fn prepare(d: &Path) { let _ = std::fs::write(d.join("traducteur.html"), include_str!("translation/translator.html")); let _ = std::fs::write(d.join("modeles.json"), serde_json::to_vec(&installees(d)).unwrap_or_default()); }

/// Downloads what is missing, then notifies `h` with `m`: 0 failure, 1 ready, 2 language unavailable.
#[cfg(windows)] pub fn recupere(h: isize, m: u32, d: std::path::PathBuf, p: Vec<String>) { use crate::maj::{empreinte, lit_web}; std::thread::spawn(move || {
    let r = (|| { std::fs::create_dir_all(d.join("worker")).ok()?;
        if !moteur_la(&d) { let b = lit_web(MOTEUR, 8 << 20, "")?; if empreinte(&b) != MOTEUR_SHA { return None } for (n, c) in archive(&b)? { std::fs::write(d.join(n), c).ok()? } }
        let manque: Vec<&String> = p.iter().filter(|p| !presente(&d, p)).collect(); if manque.is_empty() { return Some(1) } let j = lit_web(MODELES, 4 << 20, "")?;
        for p in manque { let Some(f) = modele(&j, p) else { return Some(2) }; let t = d.join(format!("{p}.tmp")); let _ = std::fs::remove_dir_all(&t); std::fs::create_dir_all(&t).ok()?;
            for f in &f { let b = lit_web(&f.url, 90 << 20, "")?; if let Some(s) = &f.sha { if empreinte(&degonfle(&b, f.taille.unwrap_or(200 << 20).min(200 << 20))?) != *s { return None } } std::fs::write(t.join(format!("{}.gz", f.nom)), b).ok()? }
            let v: Vec<&str> = ["vocab", "srcVocab", "trgVocab"].into_iter().filter(|n| f.iter().any(|f| f.nom == *n)).collect(); std::fs::write(t.join("vocabs.json"), serde_json::to_vec(&v).ok()?).ok()?; let _ = std::fs::remove_dir_all(d.join(p)); std::fs::rename(&t, d.join(p)).ok()? } Some(1) })().unwrap_or(0);
    unsafe { use windows::Win32::{Foundation::*, UI::WindowsAndMessaging::PostMessageW}; let _ = PostMessageW(Some(HWND(h as _)), m, WPARAM(r), LPARAM(0)); } }); }

#[cfg(test)] mod essais { use super::*;
    #[test] fn chemins() { assert_eq!(paires("de", "fr"), ["de-en", "en-fr"]); assert_eq!(paires("en", "fr"), ["en-fr"]); assert_eq!(paires("ja", "en"), ["ja-en"]) }
    #[test] fn registre() { let j = |c: &str| format!(r#"{{"models":{{"en-fr":[{{"releaseStatus":null,"files":{{}}}},{{"releaseStatus":"Release","files":{{"model":{{"path":"{c}","uncompressedHash":"ab","uncompressedSize":5}},"lexicalShortlist":{{"path":"models/l.gz"}},"vocab":{{"path":"models/v.gz"}},"autre":{{"path":"x"}}}}}}]}}}}"#); let v = modele(j("models/m.gz").as_bytes(), "en-fr").unwrap(); assert_eq!(v.len(), 3); assert!(v.iter().any(|f| f.nom == "model" && f.sha.as_deref() == Some("ab"))); assert!(modele(j("models/../m.gz").as_bytes(), "en-fr").is_none()); assert!(modele(j("models/m.gz").as_bytes(), "en-de").is_none()) }
    #[test] fn vrais_fichiers() { if let Ok(j) = std::fs::read("/tmp/dl_models.json") { for l in LANGUES { if l.0 != "en" { assert!(modele(&j, &format!("{}-en", l.0)).is_some(), "{}", l.0) } } for l in &crate::langue::LANGUES { if l.0 != "en" { assert!(modele(&j, &format!("en-{}", l.0)).is_some(), "{}", l.0) } } } if let Ok(b) = std::fs::read("/tmp/bg/browsermt-bergamot-translator-0.4.9.tgz") { assert_eq!(archive(&b).unwrap().len(), 4) } }
}
