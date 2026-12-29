//! Neumorphic drawing on the CPU: shapes, reliefs, strokes and images, by bands, keeping nothing in memory.
use std::rc::Rc;

pub type Rect = [f32; 4]; // x, y, width, height
#[derive(Clone, Copy, PartialEq)] pub enum Police { Petit, Texte, Fort, Champ, Section, Titre, Chiffre, Mini, Code }
#[derive(Clone, Copy, PartialEq)] pub enum Cote { G, C, Dr }
pub struct Image { pub w: usize, pub h: usize, pub px: Vec<u8> }
/// One item to draw, in logical units.
#[derive(Clone)] pub enum D {
    Fond(Rect, u32), Rond(Rect, f32, u32), Relief { r: Rect, ray: f32, creux: bool, f: f32 }, /// Floating shape: rounded like a pebble, with its shadow and its light laid on whatever is behind.
    Galbe { r: Rect, ray: f32, f: f32 }, /// Size of the texts that follow.
    Echelle(f32),
    Trait { p: Vec<(f32, f32)>, l: f32, c: u32, flou: f32 }, Anneau { x: f32, y: f32, ray: f32, l: f32, part: f32, c: u32 },
    Texte { r: Rect, s: String, f: Police, c: u32, a: Cote, lignes: bool }, Img { r: Rect, i: Rc<Image>, op: f32 }, Coupe(Option<Rect>), /// Fades into this color: from the left, the right, the top or the bottom.
    Brume(Rect, u32, u8), Decor { r: Rect, i: Rc<crate::paysage::Decor> },
}
#[derive(Clone, Copy)] pub struct Teinte { pub bg: u32, pub lo: u32, pub hi: u32, pub tx: u32, pub mu: u32, pub ac: u32, pub a2: u32, pub ic: u32 }

impl D {
    /// Room it takes, shadows included.
    pub fn etendue(&self) -> Option<Rect> { Some(match self { D::Galbe { r, f, .. } => { let e = f * 3.4 + 2.0; [r[0] - e, r[1] - e, r[2] + 2.0 * e, r[3] + 2.0 * e] } D::Relief { r, creux, f, .. } => { let e = if *creux { 1.0 } else { f * 3.7 + 2.0 }; [r[0] - e, r[1] - e, r[2] + 2.0 * e, r[3] + 2.0 * e] }
        D::Fond(r, _) | D::Rond(r, ..) | D::Img { r, .. } | D::Decor { r, .. } => *r, D::Anneau { x, y, ray, l, .. } => { let e = ray + l; [x - e, y - e, 2.0 * e, 2.0 * e] } _ => return None }) }
    /// All it can touch, text and strokes included; unknown when its limits depend on what is written.
    pub fn boite(&self) -> Option<Rect> { let m = |r: Rect, e: f32| [r[0] - e, r[1] - e, r[2] + 2.0 * e, r[3] + 2.0 * e]; match self {
        D::Trait { p, l, flou, .. } => { let f = |i: fn(f32, f32) -> f32, d: f32| p.iter().fold((d, d), |a, q| (i(a.0, q.0), i(a.1, q.1))); let (a, b) = (f(f32::min, f32::MAX), f(f32::max, f32::MIN)); (!p.is_empty()).then(|| m([a.0, a.1, b.0 - a.0, b.1 - a.1], l / 2.0 + flou + 2.0)) }
        D::Texte { r, a, lignes, .. } => (!lignes && !matches!(a, Cote::Dr)).then(|| m(*r, 1.0)), D::Brume(r, ..) => Some(m(*r, 1.0)), d => d.etendue().map(|r| m(r, 2.0)) } }
    /// What it shows, wherever it is: two elements with the same mark have the same image.
    pub fn empreinte(&self, h: &mut impl std::hash::Hasher, o: (f32, f32)) {
        let q = |h: &mut dyn std::hash::Hasher, v: f32| h.write_i32((v * 32.0).round() as i32); fn place(h: &mut dyn std::hash::Hasher, r: &Rect, o: (f32, f32)) { for v in [r[0] - o.0, r[1] - o.1, r[2], r[3]] { h.write_i32((v * 32.0).round() as i32) } }
        match self { D::Fond(r, c) => { h.write_u8(1); place(h, r, o); h.write_u32(*c) } D::Rond(r, a, c) => { h.write_u8(2); place(h, r, o); q(h, *a); h.write_u32(*c) } D::Relief { r, ray, creux, f } => { h.write_u8(3 + *creux as u8); place(h, r, o); q(h, *ray); q(h, *f) } D::Galbe { r, ray, f } => { h.write_u8(5); place(h, r, o); q(h, *ray); q(h, *f) }
            D::Trait { p, l, c, flou } => { h.write_u8(6); for p in p { q(h, p.0 - o.0); q(h, p.1 - o.1) } q(h, *l); h.write_u32(*c); q(h, *flou) } D::Anneau { x, y, ray, l, part, c } => { h.write_u8(7); for v in [x - o.0, y - o.1, *ray, *l, part * 40.0] { q(h, v) } h.write_u32(*c) }
            D::Texte { r, s, f, c, .. } => { h.write_u8(8); place(h, r, o); h.write(s.as_bytes()); h.write_u8(*f as u8); h.write_u32(*c) } D::Img { r, i, op } => { h.write_u8(9); place(h, r, o); h.write_usize(Rc::as_ptr(i) as usize); q(h, *op) } D::Coupe(r) => { h.write_u8(10); if let Some(r) = r { place(h, r, o) } } D::Brume(r, c, n) => { h.write_u8(11); place(h, r, o); h.write_u32(*c); h.write_u8(*n) } D::Decor { r, .. } => { h.write_u8(12); place(h, r, o) } D::Echelle(v) => { h.write_u8(13); q(h, *v) } }
    }
    /// Moves and scales a drawing: `f` gives the new place of a rectangle, `s` is the scale.
    pub fn place(&mut self, f: &dyn Fn(Rect) -> Rect, s: f32) { match self {
        D::Fond(r, _) | D::Coupe(Some(r)) | D::Brume(r, ..) | D::Img { r, .. } | D::Texte { r, .. } | D::Decor { r, .. } => *r = f(*r),
        D::Rond(r, ray, _) => { *r = f(*r); *ray *= s } D::Relief { r, ray, f: g, .. } | D::Galbe { r, ray, f: g } => { *r = f(*r); *ray *= s; *g *= s }
        D::Trait { p, l, .. } => { for q in p.iter_mut() { let r = f([q.0, q.1, 0.0, 0.0]); *q = (r[0], r[1]) } *l *= s } D::Anneau { x, y, ray, l, .. } => { let r = f([*x, *y, 0.0, 0.0]); (*x, *y) = (r[0], r[1]); *ray *= s; *l *= s }
        D::Coupe(None) | D::Echelle(_) => {} } }
}
fn mel(a: u32, b: u32, t: f32) -> u32 { if t <= 0.0 { return a } let t = (t.min(1.0) * 256.0) as u32; let u = 256 - t; ((a & 0xff00ff) * u + (b & 0xff00ff) * t >> 8 & 0xff00ff) | ((a >> 8 & 0xff) * u + (b >> 8 & 0xff) * t >> 8 & 0xff) << 8 }
/// Signed distance to a rounded rectangle.
fn sd(px: f32, py: f32, c: (f32, f32), d: (f32, f32), ray: f32) -> f32 { let (qx, qy) = ((px - c.0).abs() - d.0 + ray, (py - c.1).abs() - d.1 + ray); (qx.max(0.0).powi(2) + qy.max(0.0).powi(2)).sqrt() + qx.max(qy).min(0.0) - ray }
/// Soft edge: 1 inside, 0 outside.
fn fondu(d: f32, b: f32) -> f32 { let x = (0.5 - d / (2.0 * b)).clamp(0.0, 1.0); x * x * (3.0 - 2.0 * x) }

/// One band of the final image. `x`,`y`: its position in the window, in pixels.
pub struct Bande<'a> { pub px: &'a mut [u32], pub w: i32, pub h: i32, pub x: i32, pub y: i32, pub k: f32, coupe: [i32; 4], masque: Vec<u8> }
impl<'a> Bande<'a> {
    pub fn new(px: &'a mut [u32], w: i32, h: i32, x: i32, y: i32, k: f32) -> Self { Bande { px, w, h, x, y, k, coupe: [x, y, x + w, y + h], masque: vec![] } }
    pub fn boite(&self, x: f32, y: f32, l: f32, h: f32) -> Option<[i32; 4]> { let b = [(x.floor() as i32).max(self.coupe[0]), (y.floor() as i32).max(self.coupe[1]), ((x + l).ceil() as i32).min(self.coupe[2]), ((y + h).ceil() as i32).min(self.coupe[3])]; (b[0] < b[2] && b[1] < b[3]).then_some(b) }
    pub fn ligne(&mut self, y: i32, a: i32, b: i32) -> &mut [u32] { let i = ((y - self.y) * self.w) as usize; &mut self.px[i + (a - self.x) as usize..i + (b - self.x) as usize] }
    pub fn coupe(&self) -> [i32; 4] { self.coupe }
    pub fn dessine(&mut self, d: &D, t: &Teinte) { let k = self.k; match d {
        D::Coupe(r) => { self.coupe = [self.x, self.y, self.x + self.w, self.y + self.h]; if let Some(r) = r { let c = [(r[0] * k) as i32, (r[1] * k) as i32, ((r[0] + r[2]) * k) as i32, ((r[1] + r[3]) * k) as i32]; self.coupe = [self.coupe[0].max(c[0]), self.coupe[1].max(c[1]), self.coupe[2].min(c[2]).max(self.coupe[0]), self.coupe[3].min(c[3]).max(self.coupe[1])] } }
        D::Brume(r, c, s) => if let Some(b) = self.boite(r[0] * k, r[1] * k, r[2] * k, r[3] * k) { let (l, h) = ((r[2] * k).max(1.0), (r[3] * k).max(1.0)); let f = |v: f32| { let v = v.clamp(0.0, 1.0); v * v * (3.0 - 2.0 * v) }; for y in b[1]..b[3] { let v = (y as f32 + 0.5 - r[1] * k) / h; for (i, q) in self.ligne(y, b[0], b[2]).iter_mut().enumerate() { let u = ((b[0] + i as i32) as f32 + 0.5 - r[0] * k) / l; *q = mel(*q, *c, f(match s { 0 => 1.0 - u, 1 => u, 2 => 1.0 - v, _ => v })) } } }
        D::Fond(r, c) => if let Some(b) = self.boite(r[0] * k, r[1] * k, r[2] * k, r[3] * k) { for y in b[1]..b[3] { self.ligne(y, b[0], b[2]).fill(*c) } }
        D::Rond(r, ray, c) => self.rond(r, *ray, *c, 1.0),
        D::Relief { r, ray, creux, f } => self.relief(r, *ray, *creux, *f, t),
        D::Galbe { r, ray, f } => self.galbe(r, *ray, *f, t),
        D::Decor { r, i } => i.dessine(self, r),
        D::Trait { p, l, c, flou } => self.trait_(p, *l, *c, *flou),
        D::Anneau { x, y, ray, l, part, c } => { let (cx, cy, ra, li) = (x * k, y * k, ray * k, l * k / 2.0); let e = ra + li + 2.0; if let Some(b) = self.boite(cx - e, cy - e, e * 2.0, e * 2.0) { let fin = part.clamp(0.0, 1.0) * std::f32::consts::TAU;
            for y in b[1]..b[3] { let py = y as f32 + 0.5 - cy; for (i, q) in self.ligne(y, b[0], b[2]).iter_mut().enumerate() { let px = (b[0] + i as i32) as f32 + 0.5 - cx; let ds = (px * px + py * py).sqrt(); let mut an = px.atan2(-py); if an < 0.0 { an += std::f32::consts::TAU }
                // Rounded ends at start and finish
                let bout = |a: f32| { let (s, c) = a.sin_cos(); ((px - s * ra).powi(2) + (py + c * ra).powi(2)).sqrt() - li }; let d = if an <= fin { (ds - ra).abs() - li } else { bout(0.0).min(bout(fin)) }; let a = (0.5 - d).clamp(0.0, 1.0); if a > 0.0 { *q = mel(*q, *c, a) } } } } }
        D::Img { r, i, op } => self.image(r, i, *op),
        D::Texte { .. } | D::Echelle(_) => {}
    } }
    fn rond(&mut self, r: &Rect, ray: f32, c: u32, op: f32) {
        let k = self.k; let (x, y, l, h) = (r[0] * k, r[1] * k, r[2] * k, r[3] * k); let (ce, de) = ((x + l / 2.0, y + h / 2.0), (l / 2.0, h / 2.0)); let ra = (ray * k).min(l / 2.0).min(h / 2.0); let Some(b) = self.boite(x - 1.0, y - 1.0, l + 2.0, h + 2.0) else { return };
        for y in b[1]..b[3] { let py = y as f32 + 0.5; for (i, q) in self.ligne(y, b[0], b[2]).iter_mut().enumerate() { let a = (0.5 - sd((b[0] + i as i32) as f32 + 0.5, py, ce, de, ra)).clamp(0.0, 1.0) * op; if a > 0.0 { *q = if a >= 1.0 { c } else { mel(*q, c, a) } } } }
    }
    fn relief(&mut self, r: &Rect, ray: f32, creux: bool, f: f32, t: &Teinte) {
        let k = self.k; let (x, y, l, h) = (r[0] * k, r[1] * k, r[2] * k, r[3] * k); let (ce, de) = ((x + l / 2.0, y + h / 2.0), (l / 2.0, h / 2.0)); let ra = (ray * k).min(l / 2.0).min(h / 2.0); // Like light through mist: a short offset, a long fade, and light that falls more than it slants
        let (o, fl) = (f * k * if creux { 0.62 } else { 0.72 }, f * k * if creux { 2.3 } else { 2.7 }); let (ox, oy) = (o * 0.7, o * 1.2); let e = if creux { 1.0 } else { oy + fl + 1.0 };
        let Some(b) = self.boite(x - e, y - e, l + 2.0 * e, h + 2.0 * e) else { return }; let (lo, hi, bg) = (t.lo, t.hi, t.bg); let prof = oy + fl + 1.0;
        for yy in b[1]..b[3] { let py = yy as f32 + 0.5; let coeur = (py - ce.1).abs() < de.1 - ra.max(prof); let (ga, dr) = ((x + ra.max(prof)) as i32 + 1, (x + l - ra.max(prof)) as i32 - 1); let li = self.ligne(yy, b[0], b[2]); let mut i = 0usize;
            while i < li.len() { let xx = b[0] + i as i32; if coeur && xx >= ga && xx < dr { let n = ((dr - xx) as usize).min(li.len() - i); li[i..i + n].fill(bg); i += n; continue }
                let px = xx as f32 + 0.5; let d = sd(px, py, ce, de, ra); let q = &mut li[i]; i += 1;
                if creux { let a = (0.5 - d).clamp(0.0, 1.0); if a <= 0.0 { continue } let mut c = bg; if d > -prof { c = mel(c, hi, (1.0 - fondu(sd(px + ox, py + oy, ce, de, ra), fl)) * 0.8); c = mel(c, lo, (1.0 - fondu(sd(px - ox, py - oy, ce, de, ra), fl)) * 0.72) } *q = mel(*q, c, a) }
                else { if d > -1.0 { let mut c = *q; c = mel(c, hi, fondu(sd(px + ox, py + oy, ce, de, ra), fl) * 0.95); c = mel(c, lo, fondu(sd(px - ox, py - oy, ce, de, ra), fl) * 0.74); *q = c } let a = (0.5 - d).clamp(0.0, 1.0); if a > 0.0 { *q = mel(*q, bg, a) } } } }
    }
    fn galbe(&mut self, r: &Rect, ray: f32, f: f32, t: &Teinte) {
        let k = self.k; let (x, y, l, h) = (r[0] * k, r[1] * k, r[2] * k, r[3] * k); let (ce, de) = ((x + l / 2.0, y + h / 2.0), (l / 2.0, h / 2.0)); let ra = (ray * k).min(l / 2.0).min(h / 2.0); let (o, fl) = (f * k * 0.75, f * k * 2.3); let (ox, oy) = (o * 0.7, o * 1.2); let e = oy + fl + 1.0; let (io, ifl) = (1.5 * k, 3.4 * k); let prof = io + ifl + 1.0;
        let Some(b) = self.boite(x - e, y - e, l + 2.0 * e, h + 2.0 * e) else { return }; let sombre = t.bg >> 8 & 255 < 128; let (lum, omb) = if sombre { (0.75, 0.9) } else { (1.0, 0.62) }; let (hi, lo) = (mel(t.hi, 0xffffff, if sombre { 0.12 } else { 0.0 }), mel(t.lo, 0, if sombre { 0.25 } else { 0.0 }));
        for yy in b[1]..b[3] { let py = yy as f32 + 0.5; let coeur = (py - ce.1).abs() < de.1 - ra.max(prof); let (ga, dr) = ((x + ra.max(prof)) as i32 + 1, (x + l - ra.max(prof)) as i32 - 1); let li = self.ligne(yy, b[0], b[2]); let mut i = 0usize;
            while i < li.len() { let xx = b[0] + i as i32; if coeur && xx >= ga && xx < dr { let n = ((dr - xx) as usize).min(li.len() - i); li[i..i + n].fill(t.bg); i += n; continue }
                let px = xx as f32 + 0.5; let d = sd(px, py, ce, de, ra); let q = &mut li[i]; i += 1;
                // Around: the light and the shadow depend on what they fall on
                if d > -1.0 { let v = ((*q >> 16 & 255) * 3 + (*q >> 8 & 255) * 6 + (*q & 255)) as f32 / 2550.0; let mut c = mel(*q, 0xffffff, fondu(sd(px + ox, py + oy, ce, de, ra), fl) * (0.10 + 0.55 * v * v)); c = mel(c, mel(0, *q, 0.28), fondu(sd(px - ox, py - oy, ce, de, ra), fl) * (0.62 - 0.30 * v)); *q = c }
                // On it: lit from the top left, in shadow at the bottom right
                let a = (0.5 - d).clamp(0.0, 1.0); if a > 0.0 { let mut c = t.bg; if d > -prof { c = mel(c, lo, (1.0 - fondu(sd(px + io * 0.7, py + io * 1.2, ce, de, ra), ifl)) * omb * 0.72); c = mel(c, hi, (1.0 - fondu(sd(px - io * 0.7, py - io * 1.2, ce, de, ra), ifl)) * lum); } *q = mel(*q, c, a) } } }
    }
    /// Continuous stroke; `flou` softens its edges. A mask avoids double strokes at the joints.
    fn trait_(&mut self, p: &[(f32, f32)], l: f32, c: u32, flou: f32) {
        let k = self.k; let (li, fl) = (l * k / 2.0, (flou * k).max(0.5)); let e = li + fl + 1.0; let (mut x0, mut y0, mut x1, mut y1) = (f32::MAX, f32::MAX, f32::MIN, f32::MIN); for &(x, y) in p { x0 = x0.min(x * k); y0 = y0.min(y * k); x1 = x1.max(x * k); y1 = y1.max(y * k) }
        let Some(b) = self.boite(x0 - e, y0 - e, x1 - x0 + 2.0 * e, y1 - y0 + 2.0 * e) else { return }; let (w, h) = ((b[2] - b[0]) as usize, (b[3] - b[1]) as usize); let mut m = std::mem::take(&mut self.masque); m.clear(); m.resize(w * h, 0);
        for s in p.windows(2) { let (ax, ay, bx, by) = (s[0].0 * k, s[0].1 * k, s[1].0 * k, s[1].1 * k); let Some(z) = self.boite(ax.min(bx) - e, ay.min(by) - e, (ax - bx).abs() + 2.0 * e, (ay - by).abs() + 2.0 * e) else { continue }; let (dx, dy) = (bx - ax, by - ay); let n = (dx * dx + dy * dy).max(1e-6);
            for y in z[1]..z[3] { let py = y as f32 + 0.5 - ay; let o = (y - b[1]) as usize * w; // Only the span of this row the stroke can reach
                let (g, d) = if dy.abs() < 1e-3 { (z[0], z[2]) } else { let m = e * (n.sqrt() / dy.abs()); let c = ax + py * dx / dy; ((c - m).floor().max(z[0] as f32) as i32, (c + m).ceil().min(z[2] as f32) as i32) }; for x in g..d { let px = x as f32 + 0.5 - ax; let t = ((px * dx + py * dy) / n).clamp(0.0, 1.0); let (ex, ey) = (px - dx * t, py - dy * t); let d2 = ex * ex + ey * ey; if d2 > e * e { continue } let d = d2.sqrt() - li; let a = if flou > 0.0 { fondu(d, fl) } else { (0.5 - d).clamp(0.0, 1.0) }; let v = (a * 255.0) as u8; let q = &mut m[o + (x - b[0]) as usize]; if v > *q { *q = v } } } }
        let op = (c >> 24) as f32 / 255.0; let op = if op == 0.0 { 1.0 } else { op }; let c = c & 0xffffff;
        for y in 0..h { let li = self.ligne(b[1] + y as i32, b[0], b[2]); for (q, &a) in li.iter_mut().zip(&m[y * w..]) { if a > 0 { *q = mel(*q, c, a as f32 / 255.0 * op) } } } self.masque = m;
    }
    /// Image reduced by area averaging, or enlarged with smoothing.
    fn image(&mut self, r: &Rect, i: &Image, op: f32) {
        let k = self.k; let (x, y, l, h) = ((r[0] * k).round(), (r[1] * k).round(), (r[2] * k).round().max(1.0), (r[3] * k).round().max(1.0)); let Some(b) = self.boite(x, y, l, h) else { return }; let (ex, ey) = (i.w as f32 / l, i.h as f32 / h);
        // When enlarged, the image is smoothed: otherwise each pixel becomes a square
        if ex < 1.0 || ey < 1.0 { let lu = |x: i32, y: i32| { let c = &i.px[(y.clamp(0, i.h as i32 - 1) as usize * i.w + x.clamp(0, i.w as i32 - 1) as usize) * 4..][..4]; let a = c[3] as f32; [c[0] as f32 * a, c[1] as f32 * a, c[2] as f32 * a, a] };
            for yy in b[1]..b[3] { let v = (yy as f32 + 0.5 - y) * ey - 0.5; let (v0, fv) = (v.floor(), v - v.floor()); let li = self.ligne(yy, b[0], b[2]); for (n, q) in li.iter_mut().enumerate() { let u = ((b[0] + n as i32) as f32 + 0.5 - x) * ex - 0.5; let (u0, fu) = (u.floor(), u - u.floor()); let mut s = [0f32; 4]; for (dx, dy, w) in [(0, 0, (1.0 - fu) * (1.0 - fv)), (1, 0, fu * (1.0 - fv)), (0, 1, (1.0 - fu) * fv), (1, 1, fu * fv)] { let c = lu(u0 as i32 + dx, v0 as i32 + dy); for j in 0..4 { s[j] += c[j] * w } } if s[3] > 0.5 { *q = mel(*q, ((s[0] / s[3]) as u32).min(255) << 16 | ((s[1] / s[3]) as u32).min(255) << 8 | ((s[2] / s[3]) as u32).min(255), s[3] / 255.0 * op) } } } return }
        for yy in b[1]..b[3] { let v0 = (yy as f32 - y) * ey; let (a0, a1) = (v0 as usize, ((v0 + ey).ceil() as usize).min(i.h).max(v0 as usize + 1)); let li = self.ligne(yy, b[0], b[2]);
            for (n, q) in li.iter_mut().enumerate() { let u0 = ((b[0] + n as i32) as f32 - x) * ex; let (b0, b1) = (u0 as usize, ((u0 + ex).ceil() as usize).min(i.w).max(u0 as usize + 1)); let (mut s, mut p) = ([0f32; 4], 0f32);
                for yy in a0..a1.min(i.h) { let wy = ((v0 + ey).min(yy as f32 + 1.0) - v0.max(yy as f32)).max(0.001); for xx in b0..b1.min(i.w) { let w = wy * ((u0 + ex).min(xx as f32 + 1.0) - u0.max(xx as f32)).max(0.001); let c = &i.px[(yy * i.w + xx) * 4..][..4]; let a = c[3] as f32 * w; s[0] += c[0] as f32 * a; s[1] += c[1] as f32 * a; s[2] += c[2] as f32 * a; s[3] += a; p += w } }
                if s[3] > 0.0 { let c = ((s[0] / s[3]) as u32) << 16 | ((s[1] / s[3]) as u32) << 8 | (s[2] / s[3]) as u32; *q = mel(*q, c, s[3] / p / 255.0 * op) } } }
    }
}
/// Slow, soft noise, bent by itself so that no grid shows through, shared by everything made of mist. Computed on a coarse grid, then smoothed: cheap enough to redraw at every frame.
struct Nappe { x: f32, y: f32, l: usize, v: Vec<f32> }
const MAILLE: f32 = 5.0;
fn lisse(x: f32) -> f32 { let x = x.clamp(0.0, 1.0); x * x * (3.0 - 2.0 * x) }
impl Nappe {
    fn new(x: f32, y: f32, w: f32, h: f32, vent: f32) -> Nappe {
        let val = |x: f32, y: f32, g: u32| { let p = |i: i32, j: i32| { let mut n = (i as u32).wrapping_mul(0x9e37_79b1) ^ (j as u32).wrapping_mul(0x85eb_ca77) ^ g; n = (n ^ n >> 15).wrapping_mul(0x2c1b_3c6d); n = (n ^ n >> 12).wrapping_mul(0x297a_2d39); ((n ^ n >> 15) & 0xffff) as f32 / 65535.0 }; let (i, j) = (x.floor(), y.floor()); let (u, v) = (lisse(x - i), lisse(y - j)); let (i, j) = (i as i32, j as i32); let a = p(i, j) + (p(i + 1, j) - p(i, j)) * u; let b = p(i, j + 1) + (p(i + 1, j + 1) - p(i, j + 1)) * u; a + (b - a) * v };
        let (l, n) = ((w / MAILLE) as usize + 3, (h / MAILLE) as usize + 3); let mut v = Vec::with_capacity(l * n); for j in 0..n { for i in 0..l { let (a, b) = (x + i as f32 * MAILLE - vent, y + j as f32 * MAILLE + vent * 0.3); let (a, b) = (a + 34.0 * val(b / 31.0, a / 58.0, 23), b + 22.0 * val(a / 47.0, b / 37.0, 57)); v.push(lisse(val(a / 42.0, b / 24.0, 7) * 0.62 + val(a / 17.0, b / 12.0, 91) * 0.38)) } } Nappe { x, y, l, v }
    }
    fn en(&self, x: f32, y: f32) -> f32 { let (x, y) = ((x - self.x).max(0.0) / MAILLE, (y - self.y).max(0.0) / MAILLE); let (i, j) = (x as usize, y as usize); let (u, v) = (x - i as f32, y - j as f32); let q = &self.v; let k = (j * self.l + i).min(q.len() - self.l - 2); let a = q[k] + (q[k + 1] - q[k]) * u; let b = q[k + self.l] + (q[k + self.l + 1] - q[k + self.l]) * u; a + (b - a) * v }
}
fn clair(c: u32) -> bool { (c >> 8 & 255) > 128 }
/// Density of the mist at a point of noise `n`, from nothing (`a` = 0) to full (`a` = 1): it gathers patch after patch.
fn densite(a: f32, n: f32) -> f32 { lisse(a * 1.6 - n * 0.6) }
/// Turns the image of a floating window into a bank of mist in relief: diffuse light above, soft shadow below, edges that fray.
/// `f` is the image with its text, `m` the margin around it in pixels, `a` how much of it has gathered (0 to 1), `leger` for a tooltip or a message.
pub fn brume(f: &[u32], px: &mut [u32], w: i32, h: i32, m: f32, k: f32, a: f32, leger: bool, t: &Teinte) {
    let a = a.clamp(0.0, 1.0); let (l, ht) = ((w as f32 - 2.0 * m) / k, (h as f32 - 2.0 * m) / k); let mg = m / k; let bruit = Nappe::new(-mg, -mg, l + 2.0 * mg, ht + 2.0 * mg, (1.0 - a) * 30.0);
    let (bord, effile, ray) = if leger { (7.0, 13.0, (ht / 2.0).min(26.0)) } else { (3.5, 5.0, 26.0) }; let effile = effile + 16.0 * (1.0 - a); let (ce, de) = ((l / 2.0, ht / 2.0), (l / 2.0 + 3.0, ht / 2.0 + 1.0)); let texte = lisse((a - 0.3) / 0.6); let coeur = bord + effile + 14.0; let ombre = mel(t.lo, t.tx, if clair(t.bg) { 0.3 } else { 0.0 }); let (o1, o2) = if leger { (3.5, 6.5) } else { (4.0, 7.0) };
    // Shared between a few threads that live for one image: a large panel on a 4K screen stays fluid
    let part = ((h + 3) / 4).max(1); std::thread::scope(|s| for (n, px) in px[..(w * h) as usize].chunks_mut((part * w) as usize).enumerate() { let bruit = &bruit; let mut bande = move || { let y0 = n as i32 * part; for y in y0..(y0 + part).min(h) { let fy = (y as f32 + 0.5 - m) / k; for x in 0..w { let (i, j) = ((y * w + x) as usize, ((y - y0) * w + x) as usize); let fx = (x as f32 + 0.5 - m) / k;
        // The heart of a large panel needs neither edge nor shadow
        if fy > ray.max(coeur) && ht - fy > ray.max(coeur) && fx > coeur && l - fx > coeur { let c = f[i] & 0xff_ffff; px[j] = if a >= 1.0 { 0xff00_0000 | c } else { let v = densite(a, bruit.en(fx, fy)); let q = mel(t.bg, c, texte); let p = |s: u32| ((q >> s & 255) as f32 * v) as u32; ((v * 255.0) as u32) << 24 | p(16) << 16 | p(8) << 8 | p(0) }; continue }
        let d = sd(fx, fy, ce, de, ray);
        // Well inside, once settled: the image as it is
        if a >= 1.0 && d < -14.0 { px[j] = 0xff00_0000 | f[i] & 0xff_ffff; continue }
        let n = bruit.en(fx, fy); let v = densite(a, n); if v <= 0.0 { px[j] = 0; continue } let (mut r, mut g, mut b, mut al) = (0.0f32, 0.0f32, 0.0f32, 0.0f32); let mut sur = |c: u32, q: f32| { let r1 = 1.0 - q; r = r * r1 + (c >> 16 & 255) as f32 * q; g = g * r1 + (c >> 8 & 255) as f32 * q; b = b * r1 + (c & 255) as f32 * q; al = al * r1 + q };
        let corps = if d < -bord - effile { 1.0 } else { fondu(d + (n - 0.42) * effile, bord) }; if corps < 1.0 { sur(ombre, fondu(sd(fx - o1, fy - o2, ce, de, ray), 15.0) * (0.34 + 0.24 * (1.0 - n))); sur(t.hi, fondu(sd(fx + o1, fy + o2, ce, de, ray), 12.0) * 0.5); sur(t.bg, fondu(d - 6.0, 15.0) * (1.0 - n) * 0.85) }
        if corps > 0.0 { let dedans = fx >= 0.0 && fy >= 0.0 && fx < l && fy < ht; let mut q = if dedans { mel(t.bg, f[i] & 0xff_ffff, texte) } else { t.bg }; if d > -13.0 { let pente = (sd(fx + 3.0, fy + 4.0, ce, de, ray) - sd(fx - 3.0, fy - 4.0, ce, de, ray)) / 10.0; let e = lisse(1.0 + d / 13.0); q = mel(q, t.hi, (-pente * e * 0.85).max(0.0)); q = mel(q, t.lo, (pente * e * 0.42).max(0.0)) } sur(q, corps) }
        let c = |x: f32| (x * v).min(255.0 * al * v) as u32; px[j] = ((al * v * 255.0) as u32) << 24 | c(r) << 16 | c(g) << 8 | c(b) } } }; if h * w < 60_000 { bande() } else { s.spawn(bande); } });
}
/// Veil laid over a page as it changes: uneven mist, drawn once; Windows then fades it.
pub fn voile(px: &mut [u32], w: i32, h: i32, k: f32, bg: u32) { let n = Nappe::new(0.0, 0.0, w as f32 / k / 3.0, h as f32 / k / 3.0, 0.0); let mut li = vec![0u32; w as usize]; for y in 0..h { if y % 3 == 0 { let fy = y as f32 / k / 3.0; for x in (0..w as usize).step_by(3) { let a = 0.25 + 0.65 * n.en(x as f32 / k / 3.0, fy); let v = |s: u32| ((bg >> s & 255) as f32 * a) as u32; let q = ((a * 255.0) as u32) << 24 | v(16) << 16 | v(8) << 8 | v(0); for c in &mut li[x..(x + 3).min(w as usize)] { *c = q } } } let i = (y * w) as usize; px[i..i + w as usize].copy_from_slice(&li) } }
pub fn png(b: &[u8]) -> Option<Image> {
    let mut d = png::Decoder::new(std::io::Cursor::new(b)); d.set_transformations(png::Transformations::normalize_to_color8() | png::Transformations::ALPHA); let mut r = d.read_info().ok()?; let mut v = vec![0; r.output_buffer_size()?]; let i = r.next_frame(&mut v).ok()?; let (w, h) = (i.width as usize, i.height as usize); if w * h > 1 << 20 { return None }
    let px = match i.color_type { png::ColorType::Rgba => { v.truncate(w * h * 4); v } png::ColorType::GrayscaleAlpha => v.chunks_exact(2).take(w * h).flat_map(|c| [c[0], c[0], c[0], c[1]]).collect(), _ => return None }; Some(Image { w, h, px })
}
/// Reduces an image to `n` pixels wide, to keep only what is useful.
pub fn reduit(i: &Image, n: usize) -> Image { if i.w <= n { return Image { w: i.w, h: i.h, px: i.px.clone() } } let h = (i.h * n / i.w).max(1); let mut px = vec![0u8; n * h * 4];
    for y in 0..h { for x in 0..n { let (x0, x1, y0, y1) = (x * i.w / n, ((x + 1) * i.w).div_ceil(n), y * i.h / h, ((y + 1) * i.h).div_ceil(h)); let (mut s, mut p) = ([0u32; 4], 0u32); for v in y0..y1.min(i.h) { for u in x0..x1.min(i.w) { let c = &i.px[(v * i.w + u) * 4..][..4]; let a = c[3] as u32; for j in 0..3 { s[j] += c[j] as u32 * a } s[3] += a; p += 1 } } let q = &mut px[(y * n + x) * 4..][..4]; if s[3] > 0 { for j in 0..3 { q[j] = (s[j] / s[3]) as u8 } q[3] = (s[3] / p.max(1)) as u8 } } } Image { w: n, h, px } }

/// True if the icon blends into the background (black on dark, white on light).
pub fn se_perd(i: &Image, fond: u32) -> bool { let l = |r: u32, g: u32, b: u32| (r * 3 + g * 6 + b) as i32 / 10; let f = l(fond >> 16 & 255, fond >> 8 & 255, fond & 255); let (mut n, mut vu) = (0, 0); for c in i.px.chunks_exact(4).filter(|c| c[3] > 120) { n += 1; if (l(c[0] as u32, c[1] as u32, c[2] as u32) - f).abs() > 62 { vu += 1 } } n > 0 && vu * 12 < n }

/// Turns a simple SVG path (M L H V C A Z) into polylines.
pub fn chemin(s: &str) -> Vec<Vec<(f32, f32)>> {
    let mut n: Vec<f32> = vec![]; let mut out: Vec<Vec<(f32, f32)>> = vec![]; let mut c = ' '; let (mut x, mut y, mut sx, mut sy) = (0f32, 0f32, 0f32, 0f32); let b: Vec<char> = s.chars().chain([' ', '\0']).collect(); let mut i = 0;
    let mut fait = |c: char, n: &mut Vec<f32>, out: &mut Vec<Vec<(f32, f32)>>, x: &mut f32, y: &mut f32| { let rel = c.is_ascii_lowercase(); let (ox, oy) = if rel { (*x, *y) } else { (0.0, 0.0) };
        let besoin = match c.to_ascii_uppercase() { 'M' | 'L' => 2, 'H' | 'V' => 1, 'C' => 6, 'A' => 7, _ => return }; if n.len() < besoin { return }
        match c.to_ascii_uppercase() { 'M' => { *x = ox + n[0]; *y = oy + n[1]; sx = *x; sy = *y; out.push(vec![(*x, *y)]) } 'L' => { *x = ox + n[0]; *y = oy + n[1] } 'H' => *x = ox + n[0], 'V' => *y = oy + n[0],
            'C' => { let p = [(*x, *y), (ox + n[0], oy + n[1]), (ox + n[2], oy + n[3]), (ox + n[4], oy + n[5])]; for j in 1..14 { let t = j as f32 / 14.0; let u = 1.0 - t; let f = |a: f32, b: f32, c: f32, d: f32| u * u * u * a + 3.0 * u * u * t * b + 3.0 * u * t * t * c + t * t * t * d; if let Some(l) = out.last_mut() { l.push((f(p[0].0, p[1].0, p[2].0, p[3].0), f(p[0].1, p[1].1, p[2].1, p[3].1))) } } *x = p[3].0; *y = p[3].1 }
            _ => { let (mut r, grand, sens, ex, ey) = (n[0], n[3] != 0.0, n[4] != 0.0, ox + n[5], oy + n[6]); let (dx, dy) = (ex - *x, ey - *y); let d = (dx * dx + dy * dy).sqrt(); r = r.max(d / 2.0); let h = (r * r - d * d / 4.0).max(0.0).sqrt() * if grand == sens { -1.0 } else { 1.0 }; if d > 0.0 { let (cx, cy) = ((*x + ex) / 2.0 - dy / d * h * -1.0 * -1.0, (*y + ey) / 2.0 + dx / d * h); let a0 = (*y - cy).atan2(*x - cx); let mut a1 = (ey - cy).atan2(ex - cx); if sens && a1 < a0 { a1 += std::f32::consts::TAU } if !sens && a1 > a0 { a1 -= std::f32::consts::TAU } for j in 1..20 { let a = a0 + (a1 - a0) * j as f32 / 20.0; if let Some(l) = out.last_mut() { l.push((cx + r * a.cos(), cy + r * a.sin())) } } } *x = ex; *y = ey } }
        if c.to_ascii_uppercase() != 'M' { if let Some(l) = out.last_mut() { l.push((*x, *y)) } } n.clear() };
    while i < b.len() { let ch = b[i]; if ch.is_ascii_alphabetic() || ch == '\0' { if ch == 'z' || ch == 'Z' { if let Some(l) = out.last_mut() { let p = l[0]; l.push(p); x = p.0; y = p.1 } c = ' '; i += 1; continue } n.clear(); c = ch; i += 1; continue }
        if ch.is_ascii_digit() || ch == '-' || ch == '.' { let d = i; i += 1; let mut pt = ch == '.'; while i < b.len() && (b[i].is_ascii_digit() || b[i] == '.' && !pt) { pt |= b[i] == '.'; i += 1 } n.push(b[d..i].iter().collect::<String>().parse().unwrap_or(0.0)); let l = match c.to_ascii_uppercase() { 'M' | 'L' => 2, 'H' | 'V' => 1, 'C' => 6, 'A' => 7, _ => 99 }; if n.len() == l { fait(c, &mut n, &mut out, &mut x, &mut y); if c == 'M' { c = 'L' } else if c == 'm' { c = 'l' } } continue } i += 1 }
    let _ = (sx, sy); out
}
pub fn icone(k: &str) -> &'static str { match k {
    "back" => "M15 5l-7 7 7 7", "fwd" => "M9 5l7 7-7 7", "reload" => "M19 12a7 7 0 1 1-2.2-5.1M19 3v5h-5", "stop" => "M6 6l12 12M18 6L6 18", "star" => "M12 3.500l2.600 5.300 5.900.9-4.200 4.100 1 5.800-5.300-2.800-5.300 2.800 1-5.800-4.200-4.100 5.900-.9z", "read" => "M5 6h14M5 10h14M5 14h14M5 18h8",
    "shield" => "M12 3l7 3v5c0 5-3 8-7 10-4-2-7-5-7-10V6z", "menu" => "M5 7h14M5 12h14M5 17h14", "plus" => "M12 5v14M5 12h14", "minus" => "M5 12h14", "clock" => "M12 4a8 8 0 1 1 0 16a8 8 0 1 1 0-16M12 8v4l3 2", "down" => "M12 4v11M7 11l5 5 5-5M5 20h14", "gear" => "M12 9a3 3 0 1 1 0 6a3 3 0 1 1 0-6M12 4v2M12 18v2M4 12h2M18 12h2M6.300 6.300l1.500 1.500M16.200 16.200l1.500 1.500M6.300 17.700l1.500-1.500M16.200 7.800l1.500-1.500",
    "home" => "M4 11l8-7 8 7M6 10v9h12v-9", "min" => "M6 13h12", "max" => "M7 7h10v10H7z", "rest" => "M7 9h8v8H7zM10 6h7v8", "eye" => "M3 12c3-5 6-6 9-6s6 1 9 6", "prive" => "M3 12C6 7 9 6 12 6C15 6 18 7 21 12C18 17 15 18 12 18C9 18 6 17 3 12M12 9.500a2.500 2.500 0 1 1 0 5a2.500 2.500 0 1 1 0-5",
    "loupe" => "M11 5a6 6 0 1 1 0 12a6 6 0 1 1 0-12M15.500 15.500L20 20", "lock" => "M7 11h10v8H7zM9 11V8a3 3 0 0 1 6 0v3", "ouvert" => "M7 11h10v8H7zM9 11V8a3 3 0 0 1 5.800-1", "globe" => "M12 4a8 8 0 1 1 0 16a8 8 0 1 1 0-16M4 12h16M12 4C9 8 9 16 12 20M12 4C15 8 15 16 12 20", "print" => "M7 9V4h10v5M7 17H4v-8h16v8h-3M7 14h10v6H7z", "photo" => "M4 8h4l2-3h4l2 3h4v11H4zM12 10.500a2.800 2.800 0 1 1 0 5.600a2.800 2.800 0 1 1 0-5.600", "save" => "M5 5h11l3 3v11H5zM8 5v5h7V5M8 19v-5h8v5",
    "lien" => "M10 14l4-4M11 7l2-2a3.500 3.500 0 0 1 5 5l-2 2M13 17l-2 2a3.500 3.500 0 0 1-5-5l2-2", "video" => "M4 5.500h16v13H4zM12 12.500h5v3.500h-5z", "carres" => "M5 5h5v5H5zM14 5h5v5h-5zM5 14h5v5H5zM14 14h5v5h-5z", "dup" => "M9 9h10v10H9zM5 15V5h10", "full" => "M5 9V5h4M15 5h4v4M19 15v4h-4M9 19H5v-4", "mobile" => "M7 3.500h10v17H7zM10.500 17.500h3", "cible" => "M12 6a6 6 0 1 1 0 12a6 6 0 1 1 0-12M12 3v5M12 16v5M3 12h5M16 12h5", "code" => "M8 7l-5 5 5 5M16 7l5 5-5 5", "moon" => "M19 14.500A8 8 0 1 1 9.500 5A6.500 6.500 0 0 0 19 14.500z", "coupe" => "M12 4v8M7.500 7a7 7 0 1 0 9 0", "pin" => "M9 4h6l-1 6 3 3H7l3-3zM12 13v7", "son" => "M5 10v4h3l4 4V6L8 10zM15 9.500a3.500 3.500 0 0 1 0 5M17.500 7a7 7 0 0 1 0 10", "muet" => "M5 10v4h3l4 4V6L8 10zM15 10l5 5M20 10l-5 5", "ram" => "M6 7h12v10H6zM9 4v3M12 4v3M15 4v3M9 17v3M12 17v3M15 17v3", "rouvre" => "M5 5v5h5M5.500 10a7 7 0 1 1-.5 4", "side" => "M4 5h16v14H4zM10 5v14", "poubelle" => "M5 7h14M9 7V4h6v3M7 7l1 13h8l1-13", "sortie" => "M12 4H6v16h6M10 12h10M16 8l4 4-4 4", "cle" => "M8 9a4 4 0 1 1 0 8a4 4 0 1 1 0-8M11 10.500L19 4.500M16 7l2.500 3.200", "crayon" => "M5 19l1-4L16 5l3 3L9 18zM14 7l3 3", "import" => "M12 3v11M8 10l4 4 4-4M4 15v5h16v-5", "feuille" => "M7 3h7l4 4v14H7zM14 3v4h4", "veille" => "M6 6h6l-6 7h6M14 12h5l-5 6h5", "langue" => "M4 6h9M8.500 4v2M11 6C10 10 7.500 12.500 4.500 14M6 8.500C7 11 9 13 11.500 14M12 20l4-10 4 10M13.500 17h5", "deux" => "M4 5h16v14H4zM12 5v14", "des" => "M5 5h14v14H5zM9 9h.1M15 9h.1M12 12h.1M9 15h.1M15 15h.1", "coffret" => "M4 8h16v11H4zM4 8l2-3h12l2 3M9 13h6", "cloche" => "M6 16v-5a6 6 0 0 1 12 0v5l1.500 2h-15zM10 20.500h4", "dossier" => "M4 6h6l2 2.500h8V19H4z", "piece" => "M5 9h4V7.500a2 2 0 0 1 4 0V9h4v4h1.500a2 2 0 0 1 0 4H17v3H5z", _ => "M12 12h.1" } }

#[cfg(test)]
mod essais { use super::*;
    #[test] fn chemins() { for k in ["reload", "clock", "gear", "lock", "globe", "moon", "shield", "home", "star", "prive"] { let c = chemin(icone(k)); assert!(!c.is_empty(), "{k}"); for (x, y) in c.iter().flatten() { assert!((1.0..=23.0).contains(x) && (1.0..=23.0).contains(y), "{k} {x} {y}") } } }
    #[test] fn mist() { // Contact sheets: /tmp/brume*.png. The text stays on solid ground, the window border fades to nothing, and nothing shows before the mist gathers
        let clair = Teinte { bg: 0xeaf1f7, lo: 0xb9c8d9, hi: 0xffffff, tx: 0x22304c, mu: 0x4f5f7c, ac: 0x3e547d, a2: 0x8cb2d4, ic: 0x3e547d }; let nuit = Teinte { bg: 0x232c3f, lo: 0x151b29, hi: 0x33405c, tx: 0xe8eff7, mu: 0xa3b4cb, ac: 0x8cb2d4, a2: 0xbfdceb, ic: 0xc3d3e6 };
        for (n, (l, ht, k, a, leger, t)) in [(150.0, 46.0, 2.0, 1.0, true, clair), (300.0, 62.0, 2.0, 1.0, true, clair), (300.0, 62.0, 2.0, 0.55, true, clair), (300.0, 62.0, 2.0, 0.3, true, clair), (150.0, 46.0, 2.0, 1.0, true, nuit), (300.0, 200.0, 2.0, 1.0, false, clair), (300.0, 200.0, 2.0, 0.5, false, clair), (150.0, 46.0, 2.0, 0.0, true, clair)].into_iter().enumerate() {
            let m = if leger { 40.0 } else { 30.0 } * k; let (w, h) = ((l * k + 2.0 * m) as i32, (ht * k + 2.0 * m) as i32); let mut f = vec![t.bg; (w * h) as usize]; for y in 0..h { for x in 0..w { let (u, v) = ((x as f32 - m) / k, (y as f32 - m) / k); if u > 24.0 && u < l - 24.0 && (v - 23.0).abs() < 5.0 && (u as i32 / 5) % 7 != 0 { f[(y * w + x) as usize] = t.tx } } } let mut p = vec![0; f.len()]; let t0 = std::time::Instant::now(); brume(&f, &mut p, w, h, m, k, a, leger, &t); println!("{n} {:?}", t0.elapsed());
            let al = |x: f32, y: f32| p[((y * k + m) as i32 * w + (x * k + m) as i32) as usize] >> 24; if a == 1.0 { for x in [20.0, l / 2.0, l - 22.0] { for y in [ht / 2.0 - 12.0, ht / 2.0 + 12.0] { assert!(al(x, y) > 250, "{n} {x} {y} {}", al(x, y)) } } } if a == 0.0 { assert!(p.iter().all(|q| *q == 0)) }
            for x in 0..w { assert!(p[x as usize] >> 24 < 8 && p[((h - 1) * w + x) as usize] >> 24 < 8, "{n} bord {}", p[((h - 1) * w + x) as usize] >> 24) } for y in 0..h { assert!(p[(y * w) as usize] >> 24 < 8 && p[(y * w + w - 1) as usize] >> 24 < 8, "{n}") } for q in &p { let a = q >> 24; assert!((q >> 16 & 255) <= a + 1 && (q & 255) <= a + 1) }
            let f = std::fs::File::create(format!("/tmp/brume{n}.png")).unwrap(); let mut e = png::Encoder::new(f, w as u32, h as u32); e.set_color(png::ColorType::Rgba); e.write_header().unwrap().write_image_data(&p.iter().flat_map(|q| { let a = q >> 24; let u = |s: u32| if a == 0 { 0 } else { ((q >> s & 255) * 255 / a).min(255) as u8 }; [u(16), u(8), u(0), a as u8] }).collect::<Vec<_>>()).unwrap(); } }
    #[test] fn galerie() { // Contact sheet: cargo test galerie, then /tmp/galerie.png
        let t = Teinte { bg: 0x232c3f, lo: 0x151b29, hi: 0x33405c, tx: 0xe8eff7, mu: 0x9fb1c9, ac: 0x8cb2d4, a2: 0xbfdceb, ic: 0xc3d3e6 }; let (w, h) = (900, 420); let mut px = vec![t.bg; (w * h) as usize]; let mut b = Bande::new(&mut px, w, h, 0, 0, 1.5);
        let noms = ["back", "fwd", "reload", "stop", "star", "read", "shield", "menu", "plus", "clock", "down", "gear", "home", "min", "max", "rest", "prive", "loupe", "lock", "ouvert", "globe", "print", "photo", "save", "dup", "full", "code", "moon", "coupe", "pin", "son", "muet", "ram", "rouvre", "side", "poubelle", "sortie", "veille"];
        for (i, n) in noms.iter().enumerate() { let (x, y) = (14.0 + (i % 13) as f32 * 45.0, 14.0 + (i / 13) as f32 * 48.0); b.dessine(&D::Relief { r: [x, y, 34.0, 34.0], ray: 12.0, creux: i % 5 == 4, f: 3.0 }, &t); for l in chemin(icone(n)) { b.dessine(&D::Trait { p: l.iter().map(|p| (x + 8.0 + p.0 * 0.75, y + 8.0 + p.1 * 0.75)).collect(), l: 1.6, c: t.ic, flou: 0.0 }, &t) } }
        b.dessine(&D::Relief { r: [20.0, 175.0, 70.0, 70.0], ray: 35.0, creux: false, f: 5.0 }, &t); b.dessine(&D::Anneau { x: 55.0, y: 210.0, ray: 26.0, l: 5.0, part: 0.7, c: t.ac }, &t); b.dessine(&D::Relief { r: [120.0, 185.0, 420.0, 44.0], ray: 22.0, creux: true, f: 4.0 }, &t);
        let f = std::fs::File::create("/tmp/galerie.png").unwrap(); let mut e = png::Encoder::new(f, w as u32, h as u32); e.set_color(png::ColorType::Rgb); e.write_header().unwrap().write_image_data(&px.iter().flat_map(|c| [(c >> 16) as u8, (c >> 8) as u8, *c as u8]).collect::<Vec<_>>()).unwrap(); }
}
