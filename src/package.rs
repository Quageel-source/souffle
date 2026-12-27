//! Extensions provided as .zip or .crx: careful reading of the archive and its manifest.
use std::path::Path;
const MAX: usize = 200 << 20;
/// File name without surprises: no absolute path, no parent folder, no hidden Windows stream.
fn sain(n: &str) -> bool { !n.is_empty() && n.len() < 240 && !n.starts_with('/') && !n.contains(['\\', ':', '\0', '*', '?', '"', '<', '>', '|']) && n.trim_end_matches('/').split('/').all(|p| !p.is_empty() && p != "." && p != ".." && !p.ends_with([' ', '.'])) }
pub fn zip(b: &[u8]) -> Option<Vec<(String, Vec<u8>)>> {
    let u2 = |b: &[u8], i: usize| Some(u16::from_le_bytes(b.get(i..i + 2)?.try_into().ok()?) as usize); let u4 = |b: &[u8], i: usize| Some(u32::from_le_bytes(b.get(i..i + 4)?.try_into().ok()?) as usize);
    // A .crx is a .zip preceded by a signature
    let b = if b.starts_with(b"Cr24") { match u4(b, 4)? { 3 => b.get(12usize.checked_add(u4(b, 8)?)?..)?, 2 => b.get(16usize.checked_add(u4(b, 8)?)?.checked_add(u4(b, 12)?)?..)?, _ => return None } } else { b };
    let f = (b.len().saturating_sub(65_557)..=b.len().checked_sub(22)?).rev().find(|i| b[*i..].starts_with(b"PK\x05\x06"))?; let (n, mut i) = (u2(b, f + 10)?, u4(b, f + 16)?); if n > 8000 { return None } let mut v = vec![]; let mut tot = 0;
    for _ in 0..n { let e = b.get(i..)?; if !e.starts_with(b"PK\x01\x02") { return None } let (mode, serre, large, ln, lx, lc, o) = (u2(e, 10)?, u4(e, 20)?, u4(e, 24)?, u2(e, 28)?, u2(e, 30)?, u2(e, 32)?, u4(e, 42)?); let nom = std::str::from_utf8(e.get(46..46 + ln)?).ok()?.to_string(); i += 46 + ln + lx + lc;
        if !sain(&nom) { return None } if nom.ends_with('/') { continue } tot += large; if tot > MAX { return None } let l = b.get(o..)?; if !l.starts_with(b"PK\x03\x04") { return None } let d = 30 + u2(l, 26)? + u2(l, 28)?; let c = l.get(d..d.checked_add(serre)?)?;
        let t = match mode { 0 => c.to_vec(), 8 => { use std::io::Read; let mut t = vec![]; flate2::read::DeflateDecoder::new(c).take(large as u64 + 1).read_to_end(&mut t).ok()?; t } _ => return None }; if t.len() != large { return None } v.push((nom, t)) }
    // Some archives put everything in a single folder
    if !v.iter().any(|f| f.0 == "manifest.json") { let p = v.iter().find(|f| f.0.ends_with("/manifest.json") && f.0.matches('/').count() == 1)?.0.trim_end_matches("manifest.json").to_string(); v = v.into_iter().filter_map(|(n, c)| Some((n.strip_prefix(&p)?.to_string(), c))).collect() } Some(v)
}
pub fn dossier(d: &Path) -> Option<Vec<(String, Vec<u8>)>> {
    fn va(d: &Path, p: &str, v: &mut Vec<(String, Vec<u8>)>, tot: &mut usize) -> Option<()> { for e in std::fs::read_dir(d).ok()?.flatten() { let n = e.file_name().into_string().ok()?; if n.starts_with(".git") { continue } let t = e.file_type().ok()?; let r = format!("{p}{n}"); if t.is_dir() { va(&e.path(), &format!("{r}/"), v, tot)? } else if t.is_file() { *tot += e.metadata().ok()?.len() as usize; if *tot > MAX || v.len() > 8000 || !sain(&r) { return None } v.push((r, std::fs::read(e.path()).ok()?)) } } Some(()) }
    let mut v = vec![]; va(d, "", &mut v, &mut 0)?; v.iter().any(|f| f.0 == "manifest.json").then_some(v)
}
pub fn ecrit(d: &Path, v: &[(String, Vec<u8>)]) -> bool { v.iter().all(|(n, c)| { let p = d.join(n); p.parent().is_some_and(|p| std::fs::create_dir_all(p).is_ok()) && std::fs::write(p, c).is_ok() }) }
pub struct Manifeste { pub nom: String, pub version: String, pub droits: Vec<String>, pub page: String, pub popup: String, pub options: String, pub icone: String, pub theme: bool }
/// Prepares a package from a store: the engine refuses the store's own folder, and the public key keeps the identifier the extension has everywhere else.
pub fn prepare(mut v: Vec<(String, Vec<u8>)>, cle: &str) -> Option<Vec<(String, Vec<u8>)>> {
    v.retain(|f| !f.0.starts_with("_metadata/")); let f = v.iter_mut().find(|f| f.0 == "manifest.json")?; let mut m: serde_json::Value = serde_json::from_slice(f.1.strip_prefix(b"\xef\xbb\xbf").unwrap_or(&f.1)).ok()?; let o = m.as_object_mut()?; o.insert("key".into(), cle.into()); o.remove("update_url"); f.1 = serde_json::to_vec_pretty(&m).ok()?; Some(v)
}
pub fn manifeste(v: &[(String, Vec<u8>)]) -> Option<Manifeste> {
    let lit = |n: &str| v.iter().find(|f| f.0 == n).and_then(|f| serde_json::from_slice::<serde_json::Value>(f.1.strip_prefix(b"\xef\xbb\xbf").unwrap_or(&f.1)).ok()); let m = lit("manifest.json")?; let mut nom = m["name"].as_str()?.to_string();
    if let Some(k) = nom.strip_prefix("__MSG_").and_then(|n| n.strip_suffix("__")) { let k = k.to_lowercase(); if let Some(t) = m["default_locale"].as_str().and_then(|l| lit(&format!("_locales/{l}/messages.json"))).and_then(|j| j.as_object()?.iter().find(|x| x.0.to_lowercase() == k)?.1["message"].as_str().map(String::from)) { nom = t } }
    let mut d: Vec<String> = vec![]; for k in ["permissions", "host_permissions"] { d.extend(m[k].as_array().into_iter().flatten().filter_map(|x| x.as_str().map(String::from))) } for c in m["content_scripts"].as_array().into_iter().flatten() { d.extend(c["matches"].as_array().into_iter().flatten().filter_map(|x| x.as_str().map(String::from))) } d.sort(); d.dedup();
    let page = |l: &[&str]| { let p = l.iter().find_map(|p| m.pointer(p)?.as_str()).unwrap_or("").trim_start_matches('/').to_string(); if sain(p.split(['?', '#']).next().unwrap_or("")) { p } else { String::new() } };
    let options = page(&["/options_ui/page", "/options_page"]); let popup = page(&["/action/default_popup", "/browser_action/default_popup", "/page_action/default_popup"]); let page = if options.is_empty() { popup.clone() } else { options.clone() };
    // Icon: the smallest one that is sharp enough
    let mut ic: Vec<(u32, &str)> = m["icons"].as_object().into_iter().flatten().filter_map(|(k, v)| Some((k.parse().ok()?, v.as_str()?))).filter(|i| i.1.to_lowercase().ends_with(".png")).collect(); ic.sort(); let icone = ic.iter().find(|i| i.0 >= 48).or(ic.last()).map(|i| i.1.trim_start_matches("./").trim_start_matches('/').to_string()).filter(|i| sain(i)).unwrap_or_default();
    Some(Manifeste { nom: nom.chars().filter(|c| !c.is_control()).take(80).collect(), version: m["version"].as_str().unwrap_or("").chars().take(20).collect(), droits: d, page, popup, options, icone, theme: m["theme"].is_object() })
}
#[cfg(test)] mod essais { use super::*;
    fn fais(l: &[(&str, &str)]) -> Vec<u8> { let (mut o, mut c) = (vec![], vec![]); for (n, t) in l { let d = o.len() as u32; let m = |sig: &[u8], tete: &[u8]| { let mut e = sig.to_vec(); e.extend(tete); e.extend([20, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]); e.extend((t.len() as u32).to_le_bytes()); e.extend((t.len() as u32).to_le_bytes()); e.extend((n.len() as u16).to_le_bytes()); e.extend([0, 0]); e }; o.extend(m(b"PK\x03\x04", &[])); o.extend(n.as_bytes()); o.extend(t.as_bytes()); c.extend(m(b"PK\x01\x02", &[20, 0])); c.extend([0u8; 10]); c.extend(d.to_le_bytes()); c.extend(n.as_bytes()) } let (d, n) = (o.len() as u32, l.len() as u16); let t = c.len() as u32; o.extend(c); o.extend(b"PK\x05\x06\0\0\0\0"); o.extend(n.to_le_bytes()); o.extend(n.to_le_bytes()); o.extend(t.to_le_bytes()); o.extend(d.to_le_bytes()); o.extend([0, 0]); o }
    #[test] fn archives() { let m = r#"{"name":"__MSG_nom__","default_locale":"fr","version":"1.2","permissions":["storage"],"host_permissions":["<all_urls>"],"options_page":"o.html"}"#; let z = fais(&[("ext/manifest.json", m), ("ext/_locales/fr/messages.json", r#"{"Nom":{"message":"Essai"}}"#)]); let v = zip(&z).unwrap(); let r = manifeste(&v).unwrap(); assert_eq!((r.nom.as_str(), r.page.as_str(), r.popup.as_str(), r.droits.len()), ("Essai", "o.html", "", 2)); let mut w = v.clone(); w.push(("_metadata/verified_contents.json".into(), vec![])); let w = prepare(w, "QUJD").unwrap(); assert_eq!(w.len(), v.len()); assert!(String::from_utf8_lossy(&w[0].1).contains("\"key\": \"QUJD\""));
        let mut crx = b"Cr24\x03\0\0\0\x04\0\0\0abcd".to_vec(); crx.extend(&z); assert!(zip(&crx).is_some()); for n in ["../a", "/a", "a:b", "a\\b", "a/../b", "con. "] { assert!(zip(&fais(&[("manifest.json", "{}"), (n, "x")])).is_none(), "{n}") } assert!(zip(b"PK").is_none()) }
}
