//! Elements of the interface laid over the page. Each one is a small transparent window: its edges are smooth, its shadow fades into the page, and moving it costs nothing, since nothing is drawn again.
//! The image is given to Windows and forgotten at once; it is only made again when what it shows has changed.
use super::*; use super::ui::{teinte, Bloc}; use std::hash::Hasher;
/// Mark of a drawing and the room it takes in its element, in pixels; no room when it cannot be told.
type Trace = (u64, Option<[i32; 4]>);
/// What changed between two images of the same element: nothing, a rectangle, or an error when all of it has to be drawn again.
fn change(a: &[Trace], b: &[Trace]) -> std::result::Result<Option<[i32; 4]>, ()> {
    let n = a.iter().zip(b).take_while(|(x, y)| x == y).count(); let m = a[n..].iter().rev().zip(b[n..].iter().rev()).take_while(|(x, y)| x == y).count(); let (a, b) = (&a[n..a.len() - m], &b[n..b.len() - m]); let mut z: Option<[i32; 4]> = None;
    let mut voit = |t: &Trace| { let r = t.1.ok_or(())?; z = Some(z.map_or(r, |q| [q[0].min(r[0]), q[1].min(r[1]), q[2].max(r[2]), q[3].max(r[3])])); std::result::Result::<(), ()>::Ok(()) };
    if a.len() == b.len() { for (x, y) in a.iter().zip(b).filter(|(x, y)| x != y) { voit(x)?; voit(y)? } } else { for x in a.iter().chain(b) { voit(x)? } } Ok(z)
}
pub struct Calque { h: HWND, sig: u64, traces: Vec<Trace>, r: [i32; 4], vu: bool, op: u8 }
/// Messages of these windows: the main one answers, as if it had been touched itself.
pub unsafe extern "system" fn calque_proc(h: HWND, m: u32, wp: WPARAM, lp: LPARAM) -> LRESULT { unsafe {
    let Ok(maitre) = GetWindow(h, GW_OWNER) else { return DefWindowProcW(h, m, wp, lp) }; match m {
        WM_MOUSEACTIVATE => LRESULT(3), WM_MOUSEWHEEL | WM_MOUSEHWHEEL | WM_SETCURSOR => SendMessageW(maitre, m, Some(wp), Some(lp)),
        WM_MOUSEMOVE | WM_LBUTTONDOWN | WM_LBUTTONUP | WM_RBUTTONUP | WM_MBUTTONUP | WM_MOUSELEAVE => {
            let mut p = [POINT { x: (lp.0 & 0xffff) as i16 as i32, y: (lp.0 >> 16 & 0xffff) as i16 as i32 }]; MapWindowPoints(Some(h), Some(maitre), &mut p);
            let s = match m { WM_MOUSEMOVE => { let mut t = TRACKMOUSEEVENT { cbSize: size_of::<TRACKMOUSEEVENT>() as u32, dwFlags: TME_LEAVE, hwndTrack: h, dwHoverTime: 0 }; let _ = TrackMouseEvent(&mut t); Sou::Bouge } WM_LBUTTONDOWN => { if GetForegroundWindow() != maitre { let _ = SetForegroundWindow(maitre); } Sou::Bas } WM_LBUTTONUP => Sou::Haut, WM_RBUTTONUP => Sou::Droite, WM_MBUTTONUP => Sou::Milieu, _ => Sou::Sort };
            envoie(Msg::Souris(s, p[0].x, p[0].y)); LRESULT(0) }
        _ => DefWindowProcW(h, m, wp, lp) }
} }
impl App {
    /// Room taken by an element on the window, in pixels, its shadow included.
    pub fn calque_place(&self, b: &Bloc) -> Option<[i32; 4]> { let k = self.k(); let c = self.client(); let e = b.etendue; let (x, y) = (((e[0] * k).floor() as i32).max(0), ((e[1] * k).floor() as i32).max(0)); let (x2, y2) = ((((e[0] + e[2]) * k).ceil() as i32), (((e[1] + e[3]) * k).ceil() as i32)); // Rounded outwards: a button that rises does not change the size of its window at every frame
        let (x, y, x2, y2) = (x & !15, y & !15, (x2 + 15 & !15).min(c.right), (y2 + 15 & !15).min(c.bottom)); (x2 > x && y2 > y).then_some([x, y, x2 - x, y2 - y]) }
    /// Field being typed in: the element opens there to let it show.
    fn trou_champ(&self, nom: &str) -> Option<[i32; 4]> { (nom == "adresse" && self.edite != Edite::Non && self.champ_dedans()).then(|| self.champ_px()) }
    /// Its image, transparent. Drawn twice, on black then on white: what changes between the two is what lets the page through.
    pub fn calque_image(&self, b: &Bloc, r: [i32; 4]) -> Option<Vec<u32>> { unsafe {
        let (l, h) = (r[2], r[3]); let n = (l * h) as usize; let (dc, bm, ob, bits) = toile(l, h)?; let _ = SetViewportOrgEx(dc, -r[0], -r[1], None); let t = teinte(&self.st.set); let k = self.k(); let z = RECT { left: r[0], top: r[1], right: r[0] + l, bottom: r[1] + h };
        let fait = |c: u32| { rend_sur(&b.d, &t, dc, z, k, true, Some(c)); let _ = GdiFlush(); std::slice::from_raw_parts(bits, n) }; let noir = fait(0).to_vec(); let blanc = fait(0xffffff); let mut v: Vec<u32> = noir.iter().zip(blanc).map(|(n, b)| { let a = 255 - ((b >> 8 & 255).saturating_sub(n >> 8 & 255)).min(255); let c = |d: u32| (n >> d & 255).min(a) << d; if a == 0 { 0 } else { a << 24 | c(16) | c(8) | c(0) } }).collect();
        SelectObject(dc, ob); let _ = DeleteObject(bm.into()); let _ = DeleteDC(dc);
        // Ends of a list that goes on: they fade away
        if let Some((z, couche, da, db)) = b.estompe { for y in 0..h { for x in 0..l { let q = &mut v[(y * l + x) as usize]; if *q == 0 { continue } let p = if couche { (x + r[0]) as f32 / k - z[0] } else { (y + r[1]) as f32 / k - z[1] }; let fin = if couche { z[2] } else { z[3] }; let f = |d: f32, n: f32| if n < 1.0 { 1.0 } else { let v = (d / n).clamp(0.0, 1.0); v * v * (3.0 - 2.0 * v) }; let o = f(p, da) * f(fin - p, db); if o < 1.0 { let g = (o * 256.0) as u32; *q = ((*q >> 24) * g >> 8) << 24 | ((*q >> 16 & 255) * g >> 8) << 16 | ((*q >> 8 & 255) * g >> 8) << 8 | (*q & 255) * g >> 8 } } } }
        if let Some(c) = self.trou_champ(&b.nom) { for y in c[1].max(r[1])..(c[1] + c[3]).min(r[1] + h) { for x in c[0].max(r[0])..(c[0] + c[2]).min(r[0] + l) { v[((y - r[1]) * l + x - r[0]) as usize] = 0 } } } Some(v)
    } }
    /// Brings the elements on screen in line with the scene.
    pub fn calques_pose(&self) { unsafe {
        let mut m = self.calques.borrow_mut(); let voit = self.scene.vole && !self.plein; for c in m.values_mut() { c.vu = false }
        if voit { let k = self.k(); let mut o = POINT::default(); let _ = ClientToScreen(self.h, &mut o); let t = teinte(&self.st.set); for b in &self.scene.blocs { let Some(r) = self.calque_place(b) else { continue };
            if !m.contains_key(&b.nom) { let Ok(h) = CreateWindowExW(WS_EX_LAYERED | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE, w!("SouffleCalque"), None, WS_POPUP, 0, 0, 1, 1, Some(self.h), None, None, None) else { continue }; m.insert(b.nom.clone(), Calque { h, sig: 0, traces: vec![], r: [i32::MIN; 4], vu: false, op: 0 }); }
            let c = m.get_mut(&b.nom).unwrap(); c.vu = true; let op = (b.op * 255.0).round() as u8; if op == 0 { let _ = ShowWindow(c.h, SW_HIDE); c.op = 0; continue } let mut s = std::collections::hash_map::DefaultHasher::new(); let q = (r[0] as f32 / k, r[1] as f32 / k); for v in [t.bg, t.lo, t.hi, r[2] as u32, r[3] as u32, k.to_bits()] { s.write_u32(v) } if let Some((z, _, a, d)) = b.estompe { for v in [z[0] - q.0, z[1] - q.1, z[2], z[3], a, d] { s.write_i32((v * 16.0).round() as i32) } } if let Some(z) = self.trou_champ(&b.nom) { for (i, v) in z.iter().enumerate() { s.write_i32(v - if i < 2 { r[i] } else { 0 }) } }
            let sig = s.finish() | 1; let traces: Vec<Trace> = b.d.iter().map(|d| { let mut s = std::collections::hash_map::DefaultHasher::new(); d.empreinte(&mut s, q); (s.finish(), d.boite().map(|z| [((z[0] * k).floor() as i32 - r[0]).max(0), ((z[1] * k).floor() as i32 - r[1]).max(0), ((z[0] + z[2]) * k).ceil() as i32 - r[0], ((z[1] + z[3]) * k).ceil() as i32 - r[1]].map(|v| v.min(1 << 20)))) }).collect();
            // Only the part that changed is drawn again: a button under the mouse, not the whole bar
            let zone = if sig != c.sig { Some([0, 0, r[2], r[3]]) } else { match change(&c.traces, &traces) { Err(()) => Some([0, 0, r[2], r[3]]), Ok(z) => z.map(|z| [z[0], z[1], z[2].min(r[2]), z[3].min(r[3])]).filter(|z| z[2] > z[0] && z[3] > z[1]) } }; let p = POINT { x: o.x + r[0], y: o.y + r[1] };
            if let Some(z) = zone { let (zl, zh) = (z[2] - z[0], z[3] - z[1]); if let Some(px) = self.calque_image(b, [r[0] + z[0], r[1] + z[1], zl, zh]) { if let Some((dc, bm, ob, bits)) = toile(r[2], r[3]) {
                for y in 0..zh as usize { std::ptr::copy_nonoverlapping(px.as_ptr().add(y * zl as usize), bits.add((z[1] as usize + y) * r[2] as usize + z[0] as usize), zl as usize) }
                let (t, src, mel, sale) = (SIZE { cx: r[2], cy: r[3] }, POINT::default(), BLENDFUNCTION { BlendOp: 0, BlendFlags: 0, SourceConstantAlpha: op, AlphaFormat: 1 }, RECT { left: z[0], top: z[1], right: z[2], bottom: z[3] }); let i = UPDATELAYEREDWINDOWINFO { cbSize: size_of::<UPDATELAYEREDWINDOWINFO>() as u32, pptDst: &p, psize: &t, hdcSrc: dc, pptSrc: &src, pblend: &mel, dwFlags: ULW_ALPHA, prcDirty: if (zl, zh) == (r[2], r[3]) { std::ptr::null() } else { &sale }, ..Default::default() };
                let ok = UpdateLayeredWindowIndirect(c.h, &i).as_bool(); SelectObject(dc, ob); let _ = DeleteObject(bm.into()); let _ = DeleteDC(dc); if ok { c.sig = sig; c.traces = traces } else { c.sig = 0 } } } }
            else { let mut a = RECT::default(); let _ = GetWindowRect(c.h, &mut a); if (a.left, a.top) != (p.x, p.y) { let _ = SetWindowPos(c.h, None, p.x, p.y, 0, 0, SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE); } if op != c.op { let _ = UpdateLayeredWindow(c.h, None, None, None, None, None, COLORREF(0), Some(&BLENDFUNCTION { BlendOp: 0, BlendFlags: 0, SourceConstantAlpha: op, AlphaFormat: 1 }), ULW_ALPHA); } }
            c.op = op;
            c.r = r; if !IsWindowVisible(c.h).as_bool() { let _ = ShowWindow(c.h, SW_SHOWNOACTIVATE); }
        } }
        m.retain(|_, c| { if c.vu { return true } if voit { let _ = DestroyWindow(c.h); return false } let _ = ShowWindow(c.h, SW_HIDE); true })
    } }
    /// Above the veil that covers a page change, below the panels.
    pub fn calques_dessus(&self) { unsafe { for c in self.calques.borrow().values().filter(|c| c.vu) { let _ = SetWindowPos(c.h, Some(HWND_TOP), 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE); } } }
}
#[cfg(test)] mod tests { use super::change;
    #[test] fn parties() { let t = |n: u64, x: i32| (n, Some([x, 0, x + 10, 10])); let a = [t(1, 0), t(2, 20), t(3, 40)];
        assert_eq!(change(&a, &a), Ok(None)); assert_eq!(change(&a, &[t(1, 0), t(9, 22), t(3, 40)]), Ok(Some([20, 0, 32, 10]))); // One button: only its place, before and after
        assert_eq!(change(&a, &[t(1, 0), t(2, 20), t(7, 60), t(3, 40)]), Ok(Some([60, 0, 70, 10]))); assert_eq!(change(&a, &[t(1, 0), (5, None), t(3, 40)]), Err(())); assert_eq!(change(&[], &a), Ok(Some([0, 0, 50, 10]))) }
}
