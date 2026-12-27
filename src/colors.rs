//! Interface colors: every tint is derived from one hue, and accents are adjusted until they stay readable.
/// Accents offered: key, on light, on dark.
pub const ACCENTS: [(&str, u32, u32); 16] = [("#3e547d", 0x3e547d, 0x8cb2d4), ("#2b5fa8", 0x2b5fa8, 0x86b4f5), ("#1f6f8b", 0x1f6f8b, 0x74c4e0), ("#1c7a74", 0x1c7a74, 0x6fd0c8), ("#2f6f5e", 0x2f6f5e, 0x74c9b0), ("#3f7a34", 0x3f7a34, 0x93d183), ("#66701f", 0x66701f, 0xc3cf70), ("#7a6a2c", 0x74642a, 0xd8c46c), ("#9a6200", 0x8f5b00, 0xf0b84e), ("#c2571a", 0xb64f15, 0xf0935a), ("#b83a3a", 0xb83a3a, 0xf58f8f), ("#8a1f3d", 0x8a1f3d, 0xec7f9f), ("#b0357f", 0xb0357f, 0xf08fc8), ("#83408f", 0x83408f, 0xd79be2), ("#6a4bb0", 0x6a4bb0, 0xb9a0f5), ("#4c5666", 0x4c5666, 0xb4c0d0)];
/// Interface tints: name, hue in degrees, strength (1 = that of the original mist), color of the swatch.
pub const TONS: [(&str, f32, f32, u32); 9] = [("brume", 214.0, 1.0, 0x9db8d6), ("neige", 214.0, 0.0, 0xb4b7bb), ("menthe", 172.0, 0.8, 0x8cc9bf), ("sauge", 132.0, 0.6, 0x9fc2a4), ("sable", 40.0, 1.0, 0xd9c08e), ("argile", 18.0, 1.0, 0xdba78d), ("rose", 342.0, 1.0, 0xdf9db3), ("lilas", 292.0, 0.8, 0xc9a2d1), ("lavande", 256.0, 1.0, 0xada0dc)];
/// Ready-made moods: name, label, interface tint, accent. The first four are the seasons, in the order of `paysage::saison`.
pub const AMBIANCES: [(&str, &str, &str, &str); 12] = [("printemps", "Printemps", "sauge", "#b0357f"), ("ete", "Été", "sable", "#1c7a74"), ("automne", "Automne", "argile", "#9a4a12"), ("hiver", "Hiver", "#a8c6ea", "#2b5fa8"), ("ocean", "Océan", "#5fb3cf", "#1f6f8b"), ("foret", "Forêt", "#7fae8a", "#3f7a34"), ("lavande", "Lavande", "lavande", "#6a4bb0"), ("crepuscule", "Crépuscule", "lilas", "#c2571a"), ("boreale", "Aurore", "menthe", "#83408f"), ("braise", "Braise", "#c9a08e", "#b83a3a"), ("fetes", "Fêtes", "#8fbf9b", "#b3262e"), ("origine", "Souffle", "brume", "#3e547d")];
/// Colors offered for tab groups.
pub const GROUPES: [(&str, u32); 8] = [("Bleu", 0x3b7ddd), ("Turquoise", 0x1a9aa0), ("Vert", 0x3f9a4a), ("Jaune", 0xc79a12), ("Orange", 0xd9722a), ("Rouge", 0xcf4040), ("Rose", 0xd0528f), ("Violet", 0x8458cf)];
/// Color number `n` of a group, readable on `bg`. 0: none.
pub fn groupe(n: u8, bg: u32, sombre: bool) -> Option<u32> { GROUPES.get((n as usize).checked_sub(1)?).map(|g| lisible(g.1, bg, sombre)) }
#[derive(Clone, Copy, PartialEq, Debug)] pub struct Fond { pub bg: u32, pub lo: u32, pub hi: u32, pub tx: u32, pub mu: u32, pub ic: u32 }

/// Hue in degrees, saturation and brightness from 0 to 1, as on the color picker.
pub fn tsv(h: f32, s: f32, v: f32) -> u32 { let f = |n: f32| { let k = (n + h.rem_euclid(360.0) / 60.0) % 6.0; ((v - v * s * k.min(4.0 - k).clamp(0.0, 1.0)) * 255.0).round() as u32 }; f(5.0) << 16 | f(3.0) << 8 | f(1.0) }
pub fn vers_tsv(c: u32) -> (f32, f32, f32) { let (h, _, _) = vers_hsl(c); let [r, g, b] = [16, 8, 0].map(|d| (c >> d & 255) as f32 / 255.0); let (x, n) = (r.max(g).max(b), r.min(g).min(b)); (h, if x > 0.0 { (x - n) / x } else { 0.0 }, x) }
pub fn lit(s: &str) -> Option<u32> { let h = s.strip_prefix('#')?; (h.len() == 6 && h.bytes().all(|b| b.is_ascii_hexdigit())).then(|| u32::from_str_radix(h, 16).ok()).flatten() }
fn hsl(h: f32, s: f32, l: f32) -> u32 { let a = s.clamp(0.0, 1.0) * l.min(1.0 - l); let f = |n: f32| { let k = (n + h.rem_euclid(360.0) / 30.0) % 12.0; ((l - a * (k - 3.0).min(9.0 - k).clamp(-1.0, 1.0)) * 255.0).round() as u32 }; f(0.0) << 16 | f(8.0) << 8 | f(4.0) }
fn vers_hsl(c: u32) -> (f32, f32, f32) { let [r, g, b] = [16, 8, 0].map(|d| (c >> d & 255) as f32 / 255.0); let (x, n) = (r.max(g).max(b), r.min(g).min(b)); let (d, l) = (x - n, (x + n) / 2.0); if d < 0.001 { return (0.0, 0.0, l) } let h = if x == r { ((g - b) / d).rem_euclid(6.0) } else if x == g { (b - r) / d + 2.0 } else { (r - g) / d + 4.0 }; (h * 60.0, d / (1.0 - (2.0 * l - 1.0).abs()), l) }
/// Contrast ratio of the WCAG, from 1 to 21.
pub fn contraste(a: u32, b: u32) -> f32 { let y = |c: u32| { let f = |d: u32| { let v = (c >> d & 255) as f32 / 255.0; if v <= 0.04045 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) } }; 0.2126 * f(16) + 0.7152 * f(8) + 0.0722 * f(0) }; let (a, b) = (y(a), y(b)); (a.max(b) + 0.05) / (a.min(b) + 0.05) }
/// Same hue, darkened or lightened until it can be read on `bg`.
pub fn lisible(c: u32, bg: u32, sombre: bool) -> u32 { let (h, s, mut l) = vers_hsl(c); let mut r = c; for _ in 0..100 { if contraste(r, bg) >= 4.5 { break } l = (l + if sombre { 0.01 } else { -0.01 }).clamp(0.0, 1.0); r = hsl(h, s, l) } r }
/// `ton`: a name from `TONS`, or any "#rrggbb" color.
pub fn fond(ton: &str, sombre: bool) -> Fond {
    let (h, k) = match TONS.iter().find(|t| t.0 == ton) { Some(t) if t.0 != "brume" => (t.1, t.2), None => match lit(ton).map(vers_hsl) { Some((h, s, _)) => (h, (s * 1.8).min(1.15)), None => return fond("brume", sombre) },
        _ => return if sombre { Fond { bg: 0x232c3f, lo: 0x121724, hi: 0x3b4a69, tx: 0xe8eff7, mu: 0xa3b4cb, ic: 0xc3d3e6 } } else { Fond { bg: 0xeaf1f7, lo: 0xb9c8d9, hi: 0xffffff, tx: 0x22304c, mu: 0x4f5f7c, ic: 0x3e547d } } };
    let c = |s: f32, l: f32| hsl(h, s * k, l); let mut f = if sombre { Fond { bg: c(0.24, 0.18), lo: c(0.27, 0.096), hi: c(0.25, 0.305), tx: c(0.42, 0.94), mu: c(0.24, 0.74), ic: c(0.36, 0.84) } } else { Fond { bg: c(0.42, 0.942), lo: c(0.27, 0.785), hi: 0xffffff, tx: c(0.36, 0.2), mu: c(0.22, 0.37), ic: c(0.32, 0.34) } }; f.mu = lisible(f.mu, f.bg, sombre); f.ic = lisible(f.ic, f.bg, sombre); f
}
/// Accent on this background, dark or light: one from the list, or any color.
pub fn accent(a: &str, bg: u32, sombre: bool) -> u32 { let c = match ACCENTS.iter().find(|x| x.0 == a) { Some(x) => if sombre { x.2 } else { x.1 }, None => lit(a).unwrap_or(if sombre { ACCENTS[0].2 } else { ACCENTS[0].1 }) }; lisible(c, bg, sombre) }

#[cfg(test)] mod tests { use super::*;
    #[test] fn readable() { let mut t: Vec<String> = TONS.iter().map(|t| t.0.into()).collect(); t.extend(AMBIANCES.iter().map(|a| a.2.to_string())); t.extend(["#ff0000", "#00ff00", "#0000ff", "#ffff00", "#000000", "#ffffff", "?"].map(String::from)); let mut a: Vec<String> = ACCENTS.iter().map(|a| a.0.into()).collect(); a.extend(AMBIANCES.iter().map(|a| a.3.to_string())); a.extend(["#ffff00", "#000000", "#ffffff", "#808080", "x"].map(String::from));
        for t in &t { for s in [false, true] { let f = fond(t, s); assert!(contraste(f.tx, f.bg) > 8.0, "{t} {s}"); assert!(contraste(f.mu, f.bg) >= 4.5, "{t} {s} mu {}", contraste(f.mu, f.bg)); assert!(contraste(f.ic, f.bg) >= 4.5); for a in &a { let c = accent(a, f.bg, s); assert!(contraste(c, f.bg) >= 4.45, "{t} {a} {s} {c:06x}") } } } }
    #[test] fn conversions() { for c in [0x3e547d, 0xb64f15, 0x808080, 0xffffff, 0, 0x00ff80] { let (h, s, l) = vers_hsl(c); let d = hsl(h, s, l); for k in [0, 8, 16] { assert!(((c >> k & 255) as i32 - (d >> k & 255) as i32).abs() <= 1, "{c:06x} {d:06x}") } } for c in [0x3e547du32, 0xb64f15, 0x808080, 0xffffff, 0, 0x00ff80, 0xff00ff] { let (h, s, v) = vers_tsv(c); assert_eq!(tsv(h, s, v), c, "{c:06x}") } assert!(lit("#12345").is_none() && lit("#12é45").is_none()); assert_eq!(fond("brume", false).bg, 0xeaf1f7) }
}
