//! Backgrounds of the home page: landscapes in the mist, drawn from a few curves. Nothing is stored but those curves, a few tens of kilobytes,
//! and only while the page is on screen. Every color comes from the theme, and stays close enough to it for text to remain readable.
use crate::peint::{Bande, Image, Rect, Teinte, D}; use std::f32::consts::TAU;
/// Internal name and label of each background.
pub const FONDS: [(&str, &str); 11] = [("vagues", "Vagues"), ("saison", "Saison"), ("montagnes", "Montagnes"), ("coteaux", "Coteaux"), ("dunes", "Dunes"), ("aurore", "Aurore"), ("galaxie", "Galaxie"), ("constellations", "Constellations"), ("brume", "Brume"), ("reliefs", "Reliefs"), ("uni", "Uni")];
/// Season in the northern hemisphere, from the month and day: spring, summer, autumn, winter.
pub fn saison(mois: u16, jour: u16) -> usize { match mois * 100 + jour { 320..=620 => 0, 621..=921 => 1, 922..=1220 => 2, _ => 3 } }
/// One layer of the landscape: its ridge, one height every two units of width, and its colors from the ridge down.
struct Plan { crete: Vec<f32>, tons: [[i32; 3]; 64], prof: f32 }
/// Cloud of a second color, on a coarse grid.
struct Nuee { l: usize, h: usize, pas: f32, a: Vec<u8>, c: [i32; 3] }
pub struct Decor { ciel: [[i32; 3]; 2], astre: Option<(f32, f32, f32, f32, [i32; 3], [i32; 3])>, nuee: Vec<Nuee>, plans: Vec<Plan>, feuilles: Vec<Feuille>, h: f32 }
/// Petal or leaf: center, direction, half length, half width, color, strength, softness of the edge, vein.
struct Feuille { x: f32, y: f32, c: f32, s: f32, l: f32, w: f32, t: [i32; 3], a: f32, flou: f32, nervure: bool }
fn t3(c: u32) -> [i32; 3] { [(c >> 16 & 255) as i32 * 256, (c >> 8 & 255) as i32 * 256, (c & 255) as i32 * 256] }
/// `t` from 0 to 256.
fn m3(a: [i32; 3], b: [i32; 3], t: i32) -> [i32; 3] { [a[0] + ((b[0] - a[0]) * t >> 8), a[1] + ((b[1] - a[1]) * t >> 8), a[2] + ((b[2] - a[2]) * t >> 8)] }
fn m(a: u32, b: u32, t: f32) -> u32 { let v = m3(t3(a), t3(b), (t * 256.0) as i32); ((v[0] >> 8) << 16 | (v[1] >> 8) << 8 | v[2] >> 8) as u32 }
fn hasard(i: i32, j: i32, g: u32) -> f32 { let mut n = (i as u32).wrapping_mul(0x9e37_79b1) ^ (j as u32).wrapping_mul(0x85eb_ca77) ^ g.wrapping_mul(0x27d4_eb2f); n = (n ^ n >> 15).wrapping_mul(0x2c1b_3c6d); n = (n ^ n >> 12).wrapping_mul(0x297a_2d39); ((n ^ n >> 15) & 0xffff) as f32 / 65535.0 }
fn bruit(x: f32, y: f32, g: u32) -> f32 { let (i, j) = (x.floor(), y.floor()); let l = |t: f32| t * t * (3.0 - 2.0 * t); let (u, v) = (l(x - i), l(y - j)); let (i, j) = (i as i32, j as i32); let a = hasard(i, j, g) + (hasard(i + 1, j, g) - hasard(i, j, g)) * u; let b = hasard(i, j + 1, g) + (hasard(i + 1, j + 1, g) - hasard(i, j + 1, g)) * u; a + (b - a) * v }
fn fractal(x: f32, y: f32, g: u32, n: u32) -> f32 { let (mut s, mut a, mut f, mut t) = (0.0, 0.5, 1.0, 0.0); for i in 0..n { s += a * bruit(x * f, y * f, g + i * 17); t += a; a *= 0.5; f *= 2.03 } s / t }
/// Jagged ridge, like a mountain against the sky.
fn arete(x: f32, g: u32) -> f32 { let (mut s, mut a, mut f, mut p, mut t) = (0.0, 0.5, 1.0, 1.0, 0.0); for i in 0..5 { let n = 1.0 - (2.0 * bruit(x * f, 0.0, g + i * 31) - 1.0).abs(); let n = n * n * p; s += a * n; t += a; p = (n * 1.6).min(1.0); a *= 0.5; f *= 2.1 } s / t }
fn doux(x: f32) -> f32 { let x = x.clamp(0.0, 1.0); x * x * (3.0 - 2.0 * x) }

/// Builds background `genre` for an area of `l` by `h`. `saison`: 0 to 3.
pub fn peins(genre: &str, saison: usize, l: f32, h: f32, t: &Teinte) -> Decor {
    let sombre = (t.bg >> 8 & 255) < 128; // By day, a deep accent becomes a pastel: otherwise the sky would weigh on the text
    let pastel = |c: u32| { let v = ((c >> 16 & 255) + (c >> 8 & 255) * 2 + (c & 255)) as f32 / 1020.0; if sombre { c } else { m(c, 0xffffff, ((0.68 - v) * 1.15).clamp(0.0, 0.6)) } }; let t = &Teinte { a2: pastel(t.a2), ac: pastel(t.ac), ..*t }; let k = (h / 760.0).clamp(0.08, 1.5); let v = l / k; // `v`: width in the measure of the drawing, so that a thumbnail shows the same landscape
    let teinte = if sombre { m(t.hi, t.a2, 0.22) } else { m(t.lo, t.a2, 0.45) };
    // Far layers melt into the sky; near ones take more color, or more night
    let couleur = |q: f32| if sombre { m(m(t.bg, teinte, 0.55), m(t.bg, t.lo, 0.8), q) } else { m(m(t.bg, teinte, 0.1), m(t.bg, teinte, 0.62), q) };
    let plan = |q: f32, prof: f32, lum: f32, f: &dyn Fn(f32) -> f32| -> Plan { let n = (l / 2.0) as usize + 3; let c = couleur(q); let fin = if sombre { m(c, t.bg, 0.72) } else { m(c, t.bg, 0.86) }; let (hc, hf) = (t3(if sombre { m(c, m(t.hi, t.a2, 0.24), 0.7) } else { t.hi }), t3(fin)); let c = t3(c);
        let mut tons = [[0; 3]; 64]; for (i, o) in tons.iter_mut().enumerate() { let d = i as f32 / 63.0; let b = m3(c, hf, (doux(d) * 256.0) as i32); let e = (1.0 - d * prof / 16.0).clamp(0.0, 1.0); *o = m3(b, hc, (e * e * lum * 256.0) as i32) } Plan { crete: (0..n).map(|i| f(i as f32 * 2.0 / k) * k).collect(), tons, prof: prof * k } };
    let nuee = |pas: f32, c: u32, f: &dyn Fn(f32, f32) -> f32| -> Nuee { let pas = pas * k; let (nl, nh) = ((l / pas) as usize + 3, (h / pas) as usize + 3); let mut a = Vec::with_capacity(nl * nh); for j in 0..nh { for i in 0..nl { a.push((f(i as f32 * pas / k, j as f32 * pas / k).clamp(0.0, 1.0) * 255.0) as u8) } } Nuee { l: nl, h: nh, pas, a, c: t3(c) } };
    let z = 760.0f32.max(h / k); let bas = |f: f32| z * f; let lueur = m(t.bg, t.a2, if sombre { 0.32 } else { 0.5 }); let astre = |x: f32, y: f32, r: f32, halo: f32| Some((x * l, y * z * k, r * k, halo * k, t3(lueur), t3(if sombre { m(lueur, t.tx, 0.22) } else { t.hi })));
    let mut d = Decor { ciel: [t3(t.bg), t3(if sombre { m(t.bg, teinte, 0.3) } else { m(t.bg, t.hi, 0.45) })], astre: None, nuee: vec![], plans: vec![], feuilles: vec![], h };
    let collines = |d: &mut Decor, g: u32, haut: f32| for i in 0..5 { let f = i as f32; d.plans.push(plan(f / 4.0, 210.0, 0.55, &|x| bas(haut + f * 0.085) - (fractal(x / (520.0 - f * 40.0) + f * 7.3, 0.0, g + i, 3) - 0.5) * (190.0 - f * 14.0))) };
    let monts = |d: &mut Decor, g: u32| for i in 0..5 { let f = i as f32; d.plans.push(plan(f / 4.0, 260.0, 0.5, &|x| bas(0.70 + f * 0.075) - (arete(x / (620.0 - f * 70.0) + f * 3.1, g + i * 5) - 0.32) * (330.0 - f * 46.0))) };
    let flots = |d: &mut Decor, haut: f32, n: u32| for i in 0..n { let f = i as f32; let q = f / (n - 1) as f32; d.plans.push(plan(q, 90.0 + q * 90.0, 0.85, &|x| { let a = 11.0 + q * 27.0; bas(haut) + q * z * (0.93 - haut) - ((x / (150.0 + q * 120.0) + f * 1.9).sin() * a + (x / (71.0 + q * 47.0) + f * 2.7).sin() * a * 0.32 + (fractal(x / 700.0, f, 5, 2) - 0.5) * a * 2.2) })) };
    match genre {
        "montagnes" => { d.astre = astre(0.74, 0.34, 34.0, 420.0); monts(&mut d, 11) }
        "coteaux" => { d.astre = astre(0.3, 0.5, 0.0, 560.0); collines(&mut d, 41, 0.6) }
        // A dune climbs slowly with the wind, then falls
        "dunes" => { d.astre = astre(0.68, 0.42, 46.0, 520.0); for i in 0..5 { let f = i as f32; d.plans.push(plan(f / 4.0, 170.0, 0.8, &|x| { let u = x / (720.0 - f * 60.0) + f * 0.37 + fractal(x / 900.0, f, 77, 2) * 0.35; let e = u.fract(); let s = if e < 0.7 { doux(e / 0.7).powf(0.85) } else { 1.0 - doux((e - 0.7) / 0.3) }; bas(0.71 + f * 0.07) - s * (92.0 - f * 6.0) * (0.55 + 0.9 * hasard(u.floor() as i32, i, 9)) })) } }
        "aurore" => { let f = |g: u32, y0: f32, a: f32, pli: f32| nuee(6.0, if g % 2 == 0 { t.a2 } else { t.ac }, &move |x: f32, y: f32| { let c = z * y0 + (fractal(x / 560.0, 0.0, g, 3) - 0.5) * 330.0 + (x / v - 0.5) * -90.0; let e = c - y; let rais = 0.45 + 0.55 * fractal(x / pli + e * 0.0006, e / 900.0, g + 3, 3); let q = if e < 0.0 { (1.0 + e / 26.0).max(0.0) } else { (-e / 150.0).exp() }; doux(q) * rais * a });
            let a = if sombre { 0.22 } else { 0.27 }; d.nuee.push(f(20, 0.56, a, 46.0)); d.nuee.push(f(31, 0.44, a * 0.7, 60.0)); d.nuee.push(f(44, 0.66, a * 0.6, 38.0)); for i in 0..3 { let f = i as f32; d.plans.push(plan(0.4 + f * 0.3, 190.0, 0.4, &|x| bas(0.84 + f * 0.055) - (arete(x / (520.0 - f * 80.0) + f, 90 + i) - 0.3) * (130.0 - f * 26.0))) } }
        // Two arms wound around a core, like the logo
        "galaxie" => { let (cx, cy) = (v * 0.7, z * 0.58); let r0 = (z * 0.66).min(v * 0.46); let f = |ph: f32, a: f32, g: u32| move |x: f32, y: f32| { let (dx, dy) = ((x - cx) / r0, (y - cy) / r0 * 1.75); let (dx, dy) = (dx * 0.95 + dy * 0.28, dy * 0.95 - dx * 0.2); let r = (dx * dx + dy * dy).sqrt(); if r > 1.5 { return 0.0 } let an = dy.atan2(dx) - (r + 0.06).ln() * 2.5 + ph; let bras = ((an * 2.0).cos() * 0.5 + 0.5).powf(2.4); let grain = 0.5 + 0.9 * fractal(x / 74.0, y / 74.0, g, 4); let bord = doux((1.42 - r) / 0.9); ((bras * grain * bord) * 0.75 + (-r * r * 26.0).exp() * if sombre { 0.7 } else { 0.95 } + bord * 0.1) * a };
            let a = if sombre { 0.25 } else { 0.33 }; d.nuee.push(nuee(5.0, t.a2, &f(0.0, a, 3))); d.nuee.push(nuee(5.0, m(t.ac, t.a2, if sombre { 0.3 } else { 0.6 }), &f(1.15, a * 0.5, 8))) }
        "constellations" => d.nuee.push(nuee(9.0, t.a2, &|x, y| { let e = ((x / v - y / z) * 0.9 + 0.15 + (fractal(x / 420.0, y / 420.0, 6, 3) - 0.5) * 0.5).abs(); (1.0 - e * 2.6).max(0.0) * fractal(x / 150.0, y / 150.0, 2, 4) * if sombre { 0.32 } else { 0.5 } })),
        "brume" => { for (g, a) in [(5u32, 0.44), (19, 0.3)] { d.nuee.push(nuee(9.0, if g == 5 { teinte } else { t.a2 }, &|x, y| { let (u, w) = (x / 520.0 + 1.6 * fractal(x / 700.0, y / 330.0, g, 3), y / 210.0 + 1.2 * fractal(x / 610.0 + 9.0, y / 280.0, g + 1, 3)); doux((fractal(u, w, g + 2, 4) - 0.36) * 2.6) * a * (0.25 + 0.95 * doux(y / z)) * if sombre { 0.6 } else { 1.0 } })) } }
        "saison" => match saison { 0 => { d.astre = astre(0.34, 0.46, 0.0, 620.0); collines(&mut d, 63, 0.63) } 1 => { d.astre = astre(0.7, 0.5, 62.0, 620.0); flots(&mut d, 0.66, 6) } 2 => { d.astre = astre(0.6, 0.52, 40.0, 560.0); collines(&mut d, 87, 0.58) } _ => { d.astre = astre(0.63, 0.2, 30.0, 400.0); monts(&mut d, 57) } },
        "vagues" => { d.astre = astre(0.72, 0.6, 0.0, 640.0); flots(&mut d, 0.6, 7) } _ => {} }
    if genre == "saison" && matches!(saison, 0 | 2) { let n = (if saison == 0 { 46.0 } else { 34.0 } * (v / 1500.0).clamp(0.3, 2.0)) as i32; for i in 0..n { let q = hasard(i, 3, 17); let a = hasard(i, 4, 17) * TAU; let pres = q * q; let (l_, w, c) = if saison == 0 { (5.0 + pres * 9.0, 0.52, if i % 3 == 0 { t.ac } else { t.a2 }) } else { (9.0 + pres * 13.0, 0.38, if i % 2 == 0 { t.ac } else { m(t.ac, t.a2, 0.6) }) };
        d.feuilles.push(Feuille { x: hasard(i, 1, 91 + saison as u32) * l, y: hasard(i, 2, 91 + saison as u32) * h, c: a.cos(), s: a.sin(), l: l_ * k, w: l_ * w * k, t: t3(c), a: if sombre { 0.42 } else { 0.4 } * (1.0 - pres * 0.45), flou: (0.6 + pres * 2.6) * k, nervure: saison == 2 }) } } d
}
/// What floats in front of the landscape: stars, petals, leaves, snow. `r`: the area.
pub fn poussieres(genre: &str, saison: usize, r: Rect, t: &Teinte, v: &mut Vec<D>) {
    let (l, h) = (r[2], r[3]); let k = (h / 760.0).clamp(0.08, 1.5); let sombre = (t.bg >> 8 & 255) < 128; let place = |i: i32, g: u32| (r[0] + hasard(i, 1, g) * l, r[1] + hasard(i, 2, g) * h); let voile = |c: u32, a: f32| ((a * 255.0) as u32) << 24 | c;
    let etoiles = |v: &mut Vec<D>, n: i32, haut: f32, g: u32| { let n = (n as f32 * (l / k / 1500.0).clamp(0.3, 2.2)) as i32; for i in 0..n { let (x, y) = place(i, g); let y = r[1] + (y - r[1]) * haut; let q = hasard(i, 3, g); let e = (0.7 + q * q * q * 1.9) * k; let a = (0.18 + 0.6 * q * q) * if sombre { 1.0 } else { 0.9 }; let c = if sombre { t.tx } else { t.ic }; v.push(D::Trait { p: vec![(x, y), (x + 0.01, y)], l: e, c: voile(c, a), flou: 0.5 * k }) } };
    match genre {
        "galaxie" => etoiles(v, 150, 1.0, 71), "aurore" => etoiles(v, 90, 0.72, 23),
        "montagnes" => if sombre { etoiles(v, 70, 0.5, 5) },
        "constellations" => { etoiles(v, 130, 1.0, 37); // Figures: a few stars joined to their nearest neighbors
            for f in 0..5 { let (cx, cy) = (r[0] + l * (0.12 + 0.19 * f as f32 + 0.05 * hasard(f, 8, 4)), r[1] + h * (0.2 + 0.6 * hasard(f, 9, 4))); let n = 5 + (hasard(f, 7, 4) * 3.0) as i32; let mut p: Vec<(f32, f32)> = (0..n).map(|i| { let a = i as f32 / n as f32 * TAU * 0.8 + hasard(f, i, 12) * 1.1; let d = (46.0 + 92.0 * hasard(f * 9 + i, 5, 12)) * k; (cx + d * a.cos() * 1.35, cy + d * a.sin()) }).collect(); p.sort_by(|a, b| a.0.total_cmp(&b.0)); let c = if sombre { t.a2 } else { t.ic }; v.push(D::Trait { p: p.clone(), l: 1.1 * k.max(0.4), c: voile(c, 0.3), flou: 0.6 }); for (i, q) in p.iter().enumerate() { let e = (3.0 + 2.2 * hasard(f, i as i32, 40)) * k; v.push(D::Trait { p: vec![*q, (q.0 + 0.01, q.1)], l: e * 2.6, c: voile(c, 0.16), flou: e * 2.0 }); v.push(D::Trait { p: vec![*q, (q.0 + 0.01, q.1)], l: e, c: voile(c, 0.75), flou: 0.5 }) } } }
        "saison" if saison == 3 => { let n = (110.0 * (l / k / 1500.0).clamp(0.3, 2.0)) as i32; for i in 0..n { let (x, y) = place(i, 94); let q = hasard(i, 3, 17); let e = (1.6 + q * 4.2) * k; v.push(D::Trait { p: vec![(x, y), (x + 0.01, y)], l: e, c: voile(if sombre { t.tx } else { t.hi }, if sombre { 0.16 + 0.34 * (1.0 - q) } else { 0.85 }), flou: (0.6 + q * 2.6) * k }); if !sombre { v.push(D::Trait { p: vec![(x + 0.8 * k, y + 1.3 * k), (x + 0.81 * k, y + 1.3 * k)], l: e * 0.8, c: voile(t.lo, 0.3), flou: 2.2 * k }) } } }
        _ => {} }
}
/// Small preview of a background, with rounded corners. `avant`: what the caller draws itself.
pub fn vignette(genre: &str, saison: usize, l: f32, h: f32, k: f32, t: &Teinte, avant: Vec<D>) -> Image {
    let (w, ht) = ((l * k).round() as i32, (h * k).round() as i32); let mut px = vec![t.bg; (w * ht) as usize]; let mut b = Bande::new(&mut px, w, ht, 0, 0, k); let r = [0.0, 0.0, l, h]; let mut v = avant;
    if v.is_empty() && genre != "uni" { peins(genre, saison, l, h, t).dessine(&mut b, &r); poussieres(genre, saison, r, t, &mut v) } for d in &v { b.dessine(d, t) }
    arrondi(px, w, ht, 13.0 * k)
}
/// Turns pixels into an image whose corners are cut.
pub fn arrondi(px: Vec<u32>, w: i32, h: i32, ray: f32) -> Image {
    let (cx, cy) = (w as f32 / 2.0, h as f32 / 2.0); let mut o = Vec::with_capacity(px.len() * 4); for (i, c) in px.iter().enumerate() { let (x, y) = ((i as i32 % w) as f32 + 0.5, (i as i32 / w) as f32 + 0.5); let (qx, qy) = (((x - cx).abs() - cx + ray).max(0.0), ((y - cy).abs() - cy + ray).max(0.0)); let a = (0.5 - ((qx * qx + qy * qy).sqrt() - ray)).clamp(0.0, 1.0); o.extend([(c >> 16) as u8, (c >> 8) as u8, *c as u8, (a * 255.0) as u8]) }
    Image { w: w as usize, h: h as usize, px: o }
}
impl Decor {
    /// Draws the part of the landscape, placed at `r`, that falls in the tile.
    pub fn dessine(&self, b: &mut Bande, r: &Rect) {
        let k = b.k; let Some(z) = b.boite(r[0] * k, r[1] * k, r[2] * k, r[3] * k) else { return }; let (x0, y0) = (r[0] * k, r[1] * k); let n = (z[2] - z[0]) as usize; let np = self.plans.len();
        let mut cr = vec![0i32; n * np]; for (q, p) in self.plans.iter().enumerate() { for i in 0..n { let u = ((z[0] + i as i32) as f32 + 0.5 - x0) / k / 2.0; let j = (u.max(0.0) as usize).min(p.crete.len() - 2); let c = p.crete[j] + (p.crete[j + 1] - p.crete[j]) * (u - j as f32).clamp(0.0, 1.0); cr[q * n + i] = ((c * k + y0) * 256.0) as i32 } }
        let prof: Vec<i32> = self.plans.iter().map(|p| ((63 * 256) as f32 / (p.prof * k).max(1.0)) as i32).collect(); const TRAME: [i32; 16] = [0, 128, 32, 160, 192, 64, 224, 96, 48, 176, 16, 144, 240, 112, 208, 80];
        for y in z[1]..z[3] { let yl = (y as f32 + 0.5 - y0) / k; let ciel = m3(self.ciel[0], self.ciel[1], (doux(yl / self.h) * 256.0) as i32); let li = b.ligne(y, z[0], z[2]); let y8 = y * 256 + 128; let astre = self.astre.map(|a| { let dy = yl - a.1; (a.0, dy * dy, a.2, 1.0 / (a.3 * a.3), a.4, a.5) }).filter(|a| a.1 * a.3 < 1.0);
            // Rows of the coarse clouds, once per line
            let rangs: Vec<_> = self.nuee.iter().map(|q| { let v = (yl / q.pas).clamp(0.0, (q.h - 2) as f32); let j = v as usize; (&q.a[j * q.l..(j + 1) * q.l], &q.a[(j + 1) * q.l..(j + 2) * q.l], ((v - j as f32) * 256.0) as i32, q) }).collect();
            for (i, o) in li.iter_mut().enumerate() { let x = z[0] + i as i32; let mut av = np; while av > 0 && y8 < cr[(av - 1) * n + i] { av -= 1 }
                let fond = || { let mut c = ciel; if astre.is_some() || !rangs.is_empty() { let xl = (x as f32 + 0.5 - x0) / k; if let Some(a) = astre { let dx = xl - a.0; let d2 = dx * dx + a.1; let e = 1.0 - d2 * a.3; if e > 0.0 { c = m3(c, a.4, (e * e * e * 150.0) as i32); if a.2 > 0.0 { let e = a.2 - d2.sqrt(); if e > -1.0 { c = m3(c, a.5, ((e + 1.0).min(1.0) * 190.0) as i32) } } } }
                    for (h, b, v, q) in &rangs { let u = (xl / q.pas).clamp(0.0, (q.l - 2) as f32); let j = u as usize; let f = ((u - j as f32) * 256.0) as i32; let g = |r: &[u8]| r[j] as i32 * (256 - f) + r[j + 1] as i32 * f; let a = (g(h) >> 4) * (256 - v) + (g(b) >> 4) * v; c = m3(c, q.c, a >> 12) } } c };
                let sur = |q: usize| { let d = y8 - cr[q * n + i]; let e = ((d >> 8) * prof[q]).clamp(0, 63 * 256 - 1); let j = (e >> 8) as usize; m3(self.plans[q].tons[j], self.plans[q].tons[j + 1], e & 255) };
                let c = if av == 0 { fond() } else { let c = sur(av - 1); let d = y8 - cr[(av - 1) * n + i]; if d < 256 { m3(if av == 1 { fond() } else { sur(av - 2) }, c, d) } else { c } };
                let q = TRAME[((y & 3) * 4 + (x & 3)) as usize]; *o = (((c[0] + q) >> 8).min(255) << 16 | ((c[1] + q) >> 8).min(255) << 8 | ((c[2] + q) >> 8).min(255)) as u32 } }
        for f in &self.feuilles { let e = (f.l + f.flou + 1.0) * k; let (cx, cy) = (x0 + f.x * k, y0 + f.y * k); let Some(q) = b.boite((cx - e).max(z[0] as f32), (cy - e).max(z[1] as f32), (cx + e).min(z[2] as f32) - (cx - e).max(z[0] as f32), (cy + e).min(z[3] as f32) - (cy - e).max(z[1] as f32)) else { continue }; let (lo, la, fl) = (f.l * k, f.w * k, (f.flou * k).max(0.7));
            for y in q[1]..q[3] { for (i, o) in b.ligne(y, q[0], q[2]).iter_mut().enumerate() { let (dx, dy) = ((q[0] + i as i32) as f32 + 0.5 - cx, y as f32 + 0.5 - cy); let (u, v) = ((dx * f.c + dy * f.s) / lo, dy * f.c - dx * f.s); let bord = la * (1.0 - u * u) * (1.0 - 0.35 * u) - v.abs(); if bord < -fl { continue } let a = doux((bord + fl) / (2.0 * fl)) * f.a; let a = if f.nervure && v.abs() < 0.6 * k && u.abs() < 0.8 { a * 0.45 } else { a }; let c = m3(t3(*o), f.t, (a * 256.0) as i32); *o = ((c[0] >> 8) << 16 | (c[1] >> 8) << 8 | c[2] >> 8) as u32 } } }
    }
    #[cfg(test)] fn poids(&self) -> usize { self.plans.iter().map(|p| p.crete.len() * 4 + 768).sum::<usize>() + self.nuee.iter().map(|n| n.a.len()).sum::<usize>() }
}
#[cfg(test)] mod tests { use super::*; use crate::colors;
    fn teinte(ton: &str, ac: &str, s: bool) -> Teinte { let f = colors::fond(ton, s); let ac = colors::accent(ac, f.bg, s); Teinte { bg: f.bg, lo: f.lo, hi: f.hi, tx: f.tx, mu: f.mu, ac, a2: if s { 0xbfdceb } else { 0x8cb2d4 }, ic: f.ic } }
    #[test] fn seasons() { assert_eq!([saison(3, 20), saison(6, 20), saison(6, 21), saison(9, 22), saison(12, 21), saison(1, 5), saison(3, 19)], [0, 0, 1, 2, 3, 3, 3]) }
    #[test] fn backgrounds() { // Contact sheets /tmp/fonds-*.png; text must stay readable on every pixel, and the drawing must stay light
        let mut faible: Vec<String> = vec![]; for sombre in [false, true] { let t = teinte("brume", "#3e547d", sombre); let (l, h) = (900.0f32, 560.0f32); let (w, ht) = (l as i32, h as i32); let mut v: Vec<(String, &str, usize)> = FONDS.iter().filter(|f| f.0 != "saison" && f.0 != "uni" && f.0 != "reliefs").map(|f| (f.0.to_string(), f.0, 0)).collect(); for s in 0..4 { v.push((format!("saison{s}"), "saison", s)) }
            for (nom, g, s) in v { let t0 = std::time::Instant::now(); let d = peins(g, s, l, h, &t); let tp = t0.elapsed(); assert!(d.poids() < 260_000, "{nom} {}", d.poids()); let mut px = vec![0u32; (w * ht) as usize]; let mut b = Bande::new(&mut px, w, ht, 0, 0, 1.0); let t0 = std::time::Instant::now(); d.dessine(&mut b, &[0.0, 0.0, l, h]); let td = t0.elapsed(); println!("{nom} {sombre} : {} o, prepare {tp:?}, dessine {td:?}", d.poids());
                let (pire, pm): (f32, f32) = { let q = |e: u32| { let mut v: Vec<f32> = b.px.iter().step_by(7).map(|c| colors::contraste(e, *c)).collect(); v.sort_by(f32::total_cmp); v[v.len() / 50] }; (q(t.tx), q(t.mu)) }; let mut q = vec![]; poussieres(g, s, [0.0, 0.0, l, h], &t, &mut q); for i in &q { b.dessine(i, &t) } let f = std::fs::File::create(format!("/tmp/fonds-{}-{nom}.png", if sombre { "nuit" } else { "jour" })).unwrap(); let mut e = png::Encoder::new(f, w as u32, ht as u32); e.set_color(png::ColorType::Rgb); e.write_header().unwrap().write_image_data(&px.iter().flat_map(|c| [(c >> 16) as u8, (c >> 8) as u8, *c as u8]).collect::<Vec<_>>()).unwrap(); if pire < 5.4 || pm < 3.0 { faible.push(format!("{nom} {sombre} {pire:.2} {pm:.2}")) } } }
        assert!(faible.is_empty(), "{faible:?}")
    }
}
