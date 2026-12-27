//! Small computations without Windows: pages to print, kinship between vault sites.
pub type Pages = std::collections::BTreeSet<u32>;
/// Reads "1-3, 5", "2 à 4", "4-", "-3"; ignores what is not in the document.
pub fn lit_pages(s: &str, n: u32) -> Pages {
    let mut t = s.to_lowercase(); for a in ["à", "–", "—", "a", ".."] { t = t.replace(a, "-") } let t: Vec<char> = t.chars().map(|c| if c.is_ascii_digit() || c == '-' || c == ' ' { c } else { ',' }).collect();
    // A space separates two numbers, except around a dash
    let mut o = String::new(); for (i, c) in t.iter().enumerate() { if *c != ' ' { o.push(*c); continue } let av = o.chars().last(); let ap = t[i..].iter().find(|c| **c != ' '); if av != Some('-') && ap != Some(&'-') { o.push(',') } }
    let mut v = Pages::new(); for m in o.split(',').filter(|m| !m.is_empty()) { let (a, b) = match m.split_once('-') { None => (m.parse().ok(), m.parse().ok()), Some((a, b)) => { if a.is_empty() && b.is_empty() { continue } (if a.is_empty() { Some(1) } else { a.parse::<u32>().ok() }, if b.is_empty() { Some(n) } else { b.parse::<u32>().ok() }) } }; let (Some(a), Some(b)) = (a, b) else { continue }; for p in a.min(b).max(1)..=a.max(b).min(n) { v.insert(p); } } v
}
pub fn ecrit_pages(v: &Pages) -> String { let mut o: Vec<(u32, u32)> = vec![]; for p in v { match o.last_mut() { Some(d) if d.1 + 1 == *p => d.1 = *p, _ => o.push((*p, *p)) } } o.iter().map(|(a, b)| if a == b { a.to_string() } else { format!("{a}-{b}") }).collect::<Vec<_>>().join(", ") }
/// Page count of a PDF produced by the engine: the largest /Count value.
pub fn compte_pages(b: &[u8]) -> Option<u32> { let k = b"/Count "; b.windows(k.len()).enumerate().filter(|(_, w)| w == k).filter_map(|(i, _)| { let d: String = b[i + k.len()..].iter().take_while(|c| c.is_ascii_digit()).map(|c| *c as char).collect(); d.parse().ok() }).max() }
/// Same host, or one a direct subdomain of the other: never two sibling subdomains, which may belong to different people.
pub fn parents(a: &str, b: &str) -> bool { let sous = |x: &str, y: &str| x.strip_suffix(y).is_some_and(|r| r.ends_with('.')) && y.contains('.'); !a.is_empty() && (a == b || sous(a, b) || sous(b, a)) }
/// Random password: `alea` gives random bytes. Easily confused characters are left out, and each kind is present.
pub fn mot_de_passe(n: usize, alea: &mut dyn FnMut() -> u8) -> String {
    const G: [&[u8]; 4] = [b"abcdefghijkmnopqrstuvwxyz", b"ABCDEFGHJKLMNPQRSTUVWXYZ", b"23456789", b"-_.!*+=?"]; let n = n.clamp(8, 64); let tous: Vec<u8> = G.concat();
    // Bytes that would favor the first characters are thrown away
    let mut tire = |l: &[u8]| loop { let x = alea() as usize; if x < 256 / l.len() * l.len() { return l[x % l.len()] } }; loop { let v: Vec<u8> = (0..n).map(|_| tire(&tous)).collect(); if G.iter().all(|g| v.iter().any(|c| g.contains(c))) { return String::from_utf8(v).unwrap_or_default() } }
}
/// Too easy to guess: short, poor, made of a common sequence, or of the user name.
pub fn faible(mdp: &str, nom: &str) -> bool {
    let m = mdp.to_lowercase(); let divers: std::collections::HashSet<char> = m.chars().collect(); let n = mdp.chars().count(); let nom = nom.split('@').next().unwrap_or("").to_lowercase();
    n < 10 || divers.len() < 6 || m.chars().all(|c| c.is_ascii_digit()) || nom.len() > 3 && m.contains(&nom) && n < nom.len() + 8 || n < 16 && ["1234", "azerty", "qwerty", "password", "motdepasse", "passw0rd", "soleil", "bonjour", "admin", "abcd", "iloveyou", "doudou"].iter().any(|x| m.contains(x))
}

#[cfg(test)] mod tests { use super::*; #[test] fn choix_des_pages() { let f = |s: &str| ecrit_pages(&lit_pages(s, 6)); assert_eq!(f("1-3, 5"), "1-3, 5"); assert_eq!(f("2 à 4"), "2-4"); assert_eq!(f("1 3 5"), "1, 3, 5"); assert_eq!(f("4-"), "4-6"); assert_eq!(f("-2"), "1-2"); assert_eq!(f("5-3;1"), "1, 3-5"); assert_eq!(f("2 - 3"), "2-3"); assert_eq!(f("9"), ""); assert_eq!(f("5-99999999"), "5-6"); assert_eq!(f("-"), ""); assert_eq!(f("99999999999"), ""); assert_eq!(compte_pages(b"/Count 8\n x /Count 23\n"), Some(23)) } #[test] fn hotes_du_coffre() { assert!(parents("exemple.fr", "exemple.fr")); assert!(parents("exemple.fr", "compte.exemple.fr")); assert!(!parents("a.boutique.com", "b.boutique.com")); assert!(!parents("exemple.fr", "faux-exemple.fr")); assert!(!parents("", "a.fr")); assert!(!parents("fr", "exemple.fr")) }     #[test] fn passwords() { let mut g = 7u32; let mut a = || { g = g.wrapping_mul(1664525).wrapping_add(1013904223); (g >> 24) as u8 }; let mut vus = std::collections::HashSet::new(); for _ in 0..200 { let m = mot_de_passe(20, &mut a); assert!(m.len() == 20 && !faible(&m, "moi") && !m.contains(['0', 'O', 'l', 'I', '1']), "{m}"); assert!(vus.insert(m)) } assert_eq!(mot_de_passe(3, &mut a).len(), 8);
        for (m, n) in [("azerty12345", ""), ("court", ""), ("19841212", ""), ("aaaaaaaaaaaa", ""), ("aurelien2024", "aurelien@x.fr")] { assert!(faible(m, n), "{m}") } for m in ["cheval-pile-agrafe-juste", "kX7vPq9rTz2w"] { assert!(!faible(m, "aurelien"), "{m}") } }
}
