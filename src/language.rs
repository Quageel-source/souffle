//! Interface languages. Strings in the code are in French; `languages/xx.txt` holds their translation,
//! one per line: "French<tab>translation". `{}` stands for any text, `{#}` for a number.
//! Translation happens when measuring and drawing: a single place, a single language in memory.
use std::{borrow::Cow, cell::RefCell, collections::HashMap};
pub const LANGUES: [(&str, &str, &str); 6] = [("fr", "Français", ""), ("en", "English", include_str!("../languages/en.txt")), ("es", "Español", include_str!("../languages/es.txt")), ("de", "Deutsch", include_str!("../languages/de.txt")), ("it", "Italiano", include_str!("../languages/it.txt")), ("pt", "Português", include_str!("../languages/pt.txt"))];
struct Motif { parts: Vec<&'static str>, num: Vec<bool>, sortie: &'static str }
#[derive(Default)] struct Table { code: &'static str, mots: HashMap<&'static str, &'static str>, motifs: Vec<Motif> }
thread_local! { static T: RefCell<Table> = RefCell::new(Table { code: "fr", ..Default::default() }); }
/// Marks a text that does not come from Souffle (page title, file name): it is never translated.
const BRUT: char = '\u{2060}';
pub fn brut(s: &str) -> String { format!("{BRUT}{s}") }

fn lit(code: &str) -> Table {
    let l = LANGUES.iter().find(|l| l.0 == code).unwrap_or(&LANGUES[1]); let mut t = Table { code: l.0, ..Default::default() };
    for (k, v) in l.2.lines().filter_map(|l| l.split_once('\t')) { if !k.contains('{') { t.mots.insert(k, v); continue }
        let (mut parts, mut num, mut r) = (vec![], vec![], k); while let Some(i) = r.find('{') { parts.push(&r[..i]); let n = r[i..].starts_with("{#}"); num.push(n); r = &r[i + if n { 3 } else { 2 }..] } parts.push(r); t.motifs.push(Motif { parts, num, sortie: v }) } t
}
/// `reglage`: "auto" for the Windows language, or a code.
pub fn choisit(reglage: &str) { let c = if reglage == "auto" || !LANGUES.iter().any(|l| l.0 == reglage) { systeme() } else { reglage.to_string() }; T.with(|t| if t.borrow().code != c { *t.borrow_mut() = lit(&c) }) }
#[cfg(windows)] fn systeme() -> String { let l = unsafe { windows::Win32::Globalization::GetUserDefaultUILanguage() }; match l & 0x3ff { 0x0c => "fr", 0x0a => "es", 0x07 => "de", 0x10 => "it", 0x16 => "pt", _ => "en" }.into() }
#[cfg(not(windows))] fn systeme() -> String { "fr".into() }
pub fn code() -> &'static str { T.with(|t| t.borrow().code) }
/// Language announced to the engine, hence to sites.
pub fn du_moteur() -> &'static str { match code() { "pt" => "pt-BR", c => c } }

impl Motif { fn prend<'a>(&self, s: &'a str) -> Option<Vec<&'a str>> {
    let mut r = s.strip_prefix(self.parts[0])?; let mut v = vec![]; let n = self.num.len();
    for (i, num) in self.num.iter().enumerate() { let suite = self.parts[i + 1]; let fin = if i + 1 == n { r.len().checked_sub(suite.len()).filter(|f| r.is_char_boundary(*f) && r.ends_with(suite))? } else if suite.is_empty() { return None } else { r.find(suite)? };
        let c = &r[..fin]; if c.is_empty() || (*num && !c.chars().all(|c| c.is_ascii_digit() || matches!(c, '.' | ',' | ' ' | '\u{a0}'))) { return None } v.push(c); r = &r[fin + suite.len()..] } Some(v)
} }
pub fn tr(s: &str) -> Cow<'_, str> {
    if let Some(r) = s.strip_prefix(BRUT) { return Cow::Borrowed(r) } T.with(|t| { let t = t.borrow(); if t.code == "fr" { return Cow::Borrowed(s) } if let Some(v) = t.mots.get(s) { return Cow::Borrowed(*v) }
        for m in &t.motifs { if let Some(v) = m.prend(s) { let (mut o, mut r) = (String::new(), m.sortie); for (i, c) in v.iter().enumerate() { let Some(j) = r.find("{}") else { break }; o += &r[..j]; if m.num[i] && matches!(t.code, "en") { o += &c.replace(',', ".") } else { o += c } r = &r[j + 2..] } o += r; return Cow::Owned(o) } } Cow::Borrowed(s) })
}
/// Message made of several paragraphs, translated one by one.
pub fn trp(s: &str) -> String { s.split("\n\n").map(tr).collect::<Vec<_>>().join("\n\n") }

#[cfg(test)] mod tests { use super::*;
    fn cles(c: &str) -> Vec<(&'static str, &'static str)> { LANGUES.iter().find(|l| l.0 == c).unwrap().2.lines().map(|l| l.split_once('\t').expect(l)).collect() }
    #[test] fn langues_completes() { let en: Vec<_> = cles("en").iter().map(|k| k.0).collect(); for l in &LANGUES[2..] { let v = cles(l.0); for k in &en { assert!(v.iter().any(|x| x.0 == *k), "{} : il manque « {k} »", l.0) } } for l in &LANGUES[1..] { for (k, v) in cles(l.0) { assert_eq!(k.matches('{').count(), v.matches("{}").count(), "{} : {k}", l.0); assert!(!v.trim().is_empty()) } } }
    #[test] fn traduit() { choisit("en"); assert_eq!(tr("Réglages"), "Settings"); assert_eq!(tr("1,5 Go"), "1.5 GB"); assert_eq!(tr("2 pages sur 6"), "2 pages of 6"); assert_eq!(tr("Ctrl+Maj+N"), "Ctrl+Shift+N"); assert_eq!(tr("27 décembre"), "December 27"); assert_eq!(tr(&brut("Réglages")), "Réglages"); assert_eq!(tr("Qwant"), "Qwant"); assert_eq!(tr("clubic.com, gelée"), "clubic.com, frozen"); assert_eq!(trp("Continuer ?\n\nFermer"), "Continue?\n\nClose"); choisit("de"); assert_eq!(tr("Ctrl+T"), "Strg+T"); choisit("fr"); assert_eq!(tr("Réglages"), "Réglages") }
}
