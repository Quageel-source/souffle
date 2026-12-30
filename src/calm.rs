//! Less work for the graphics card: lighter video on YouTube, and a page that stops moving while another program is in front.
//! Both can be turned off in the settings; the page always comes back as it was.
use super::*; use super::plus::cdp; use serde_json::json;
const LEGERE: &str = include_str!("light-video.js"); const CODEC: &str = include_str!("easy-codec.js");
/// A small processor: four threads or fewer.
pub fn petit() -> bool { std::thread::available_parallelism().is_ok_and(|n| n.get() <= 4) }
const PAUSE: &str = include_str!("pause.js");
const BORDS: &str = include_str!("edges.js");
/// Every window above ours, from the closest: does one of them hide it whole? Windows that may let something through do not count.
fn cachee(h: HWND) -> bool { unsafe {
    let cadre = |h: HWND| { let mut r = RECT::default(); DwmGetWindowAttribute(h, DWMWA_EXTENDED_FRAME_BOUNDS, &mut r as *mut _ as _, size_of::<RECT>() as u32).is_ok().then_some(r) }; let Some(a) = cadre(h) else { return false }; let mut n = h;
    for _ in 0..400 { let Ok(x) = GetWindow(n, GW_HWNDPREV) else { return false }; n = x; if !IsWindowVisible(n).as_bool() || IsIconic(n).as_bool() || GetWindowLongPtrW(n, GWL_EXSTYLE) as u32 & (WS_EX_LAYERED | WS_EX_TRANSPARENT).0 != 0 { continue } let mut p = 0; GetWindowThreadProcessId(n, Some(&mut p)); if p == GetCurrentProcessId() { continue }
        let mut c = 0u32; let _ = DwmGetWindowAttribute(n, DWMWA_CLOAKED, &mut c as *mut _ as _, 4); if c != 0 { continue } if cadre(n).is_some_and(|b| couvre(&b, &a)) { return true } } false
} }
fn couvre(b: &RECT, a: &RECT) -> bool { b.left <= a.left && b.top <= a.top && b.right >= a.right && b.bottom >= a.bottom && a.right > a.left }
impl App {
    pub fn couverte(&self) -> bool { self.st.set.pause && cachee(self.h) }
    /// The page fills the window, under the buttons.
    pub fn dessous(&self) -> bool { !self.app() && !self.classique() && (self.libre() || !matches!(self.st.set.vides.as_str(), "couleur" | "teinte")) && !self.plein && self.imp.is_none() && self.insp_la().is_none() && self.paire().is_none() && !interne(&self.cur_ref().url) }
    /// Colors around the page (left, top, right, bottom), when the frame takes them.
    pub fn bords(&self) -> Option<[u32; 4]> { if self.app() || self.classique() || self.st.set.vides == "teinte" || self.imp.is_some() || self.insp_la().is_some() || self.paire().is_some() || interne(&self.cur_ref().url) { return None } self.x.bords.get(&self.act).copied() }
    /// Asks the visible page for the color of its sides.
    pub fn bords_lit(&mut self) { if self.app() || self.classique() || self.st.set.vides == "teinte" || interne(&self.cur().url) { return } let i = self.act; let u = self.cur().url.clone(); self.x.bords_vus = Some((i, u)); let Some(web) = self.web_de(i) else { return }; plus::isole(&web, "souffle-bords", Box::new(move |web, c| if let Some(c) = c { plus::calcule(&web, c, format!("{BORDS};souffleBords()"), Box::new(move |v| envoie(Msg::Plus(plus::Ev::Bords(i, v.and_then(|v| serde_json::from_value(v).ok())))))) })) }
    /// Once a second, only while someone is there: pages change color as they scroll.
    pub fn bords_tic(&mut self) { if self.x.absence > 0 || self.x.leger > 0 { return } let doute = self.x.bords_doute.is_some_and(|d| d.0 == self.act); if self.dessous() { if doute { self.bords_lit() } return } // The page fills the window: nothing around it to color, and asking makes it lay itself out again
        let neuve = self.x.bords_vus.as_ref().is_none_or(|b| b.0 != self.act || b.1 != self.cur_ref().url); let la = unsafe { let mut i = LASTINPUTINFO { cbSize: size_of::<LASTINPUTINFO>() as u32, dwTime: 0 }; let _ = GetLastInputInfo(&mut i); windows::Win32::System::SystemInformation::GetTickCount().wrapping_sub(i.dwTime) < 2500 }; if neuve || la || doute || self.x.bords_fin.is_some_and(|t| t.elapsed().as_secs() < 12) { self.bords_lit() } }
    /// An empty page answers white: such an answer is only kept when it lasts three seconds.
    pub fn bords_dit(&mut self, i: u64, l: Option<Vec<i64>>) {
        let l = l.filter(|l| l.len() == 4); let sur = l.as_ref().is_some_and(|l| l.iter().all(|c| c >> 24 == 0)); let n = self.x.bords_doute.filter(|d| d.0 == i).map_or(0, |d| d.1); let Some(l) = l.filter(|_| sur || n >= 3) else { self.x.bords_doute = Some((i, n + 1)); return }; self.x.bords_doute = None;
        let c = [0, 1, 2, 3].map(|k| (l[k] as u32) & 0xffffff); if let Some((u, false)) = self.ong.iter().find(|t| t.id == i).map(|t| (hote(&t.url), t.prive)) { if self.x.bords_sites.len() > 300 { self.x.bords_sites.clear() } self.x.bords_sites.insert(u, c); } if self.x.bords.insert(i, c) != Some(c) && i == self.act { self.sale = true }
    }
    /// Behind a page not drawn yet, the engine shows white: it gets the color of the site instead, then white again for pages that have none.
    fn dessus(&self, i: u64, c: u32) { if let Some(v) = self.ong.iter().find(|t| t.id == i).and_then(|t| t.vue.as_ref()).and_then(|v| v.ctl.cast::<ICoreWebView2Controller2>().ok()) { unsafe { let _ = v.SetDefaultBackgroundColor(COREWEBVIEW2_COLOR { A: 255, R: (c >> 16) as u8, G: (c >> 8) as u8, B: c as u8 }); } } }
    pub fn bords_fini(&mut self, i: u64) { if i == self.act { self.x.bords_fin = Some(Instant::now()) } self.dessus(i, 0xffffff) }
    /// A page starts loading: the color last seen on that site is there before it.
    pub fn bords_debut(&mut self, i: u64, u: &str) { self.x.bords_doute = None; self.x.bords_vus = None; if let Some(c) = self.x.bords_sites.get(&hote(u)).copied() { self.dessus(i, c[1]); if self.x.bords.insert(i, c) != Some(c) && i == self.act { self.sale = true } } }
    /// Lighter video: told to the pages already open; the others learn it when they are created.
    pub fn video_legere(&mut self) { let on = self.st.set.video_legere; let l: Vec<u64> = self.ong.iter().filter(|t| t.vue.is_some()).map(|t| t.id).collect(); for i in l { let Some(web) = self.web_de(i) else { continue }; self.legere_pose(i, &web); cdp(&web, "Runtime.evaluate", json!({ "expression": format!("{}window[Symbol.for('souffle.video')]?.({on})", if on { LEGERE } else { "" }) }), Box::new(|_| {})) } }
    /// What the pages to come are told about video: formats this computer decodes well, and a lower quality when asked for.
    fn video_dit_js(&self) -> String { let l = self.st.set.video_legere; format!("{}{}", if l || petit() { CODEC } else { "" }, if l { LEGERE } else { "" }) }
    /// Adds the script to the pages to come in this tab, or takes it away.
    pub fn legere_pose(&mut self, id: u64, web: &ICoreWebView2) { unsafe {
        if let Some(n) = self.x.legeres.remove(&id) { let _ = web.RemoveScriptToExecuteOnDocumentCreated(&w(&n)); } let js = self.video_dit_js(); if js.is_empty() { return }
        let _ = web.AddScriptToExecuteOnDocumentCreated(&w(&js), &AddScriptToExecuteOnDocumentCreatedCompletedHandler::create(Box::new(move |_, n| { envoie(Msg::Plus(plus::Ev::Legere(id, n))); Ok(()) })));
    } }
    pub fn legere_notee(&mut self, id: u64, n: String) { if let Some(web) = self.web_de(id) { if !self.video_dit_js().is_empty() { self.x.legeres.insert(id, n); } else { unsafe { let _ = web.RemoveScriptToExecuteOnDocumentCreated(&w(&n)); } } } }
    /// Another program is in front: what moves without end in the visible pages stops.
    pub fn fige(&mut self) {
        if !self.st.set.pause || self.x.insp.is_some() || self.x.fige { return } self.x.fige = true; let l: Vec<u64> = self.ong.iter().filter(|t| self.montree(t.id) && !t.ch && !interne(&t.url)).map(|t| t.id).collect();
        for i in l { if let Some(web) = self.web_de(i) { plus::isole(&web, "souffle-pause", Box::new(move |_, c| if let Some(c) = c { envoie(Msg::Plus(plus::Ev::Fige(i, c))) })) } }
    }
    pub fn figee(&mut self, id: u64, c: i64) { if !self.x.fige { return } let Some(web) = self.web_de(id) else { return }; self.x.figees.push((id, c)); #[cfg(feature = "essai")] self.note(&format!("figee {id}")); plus::calcule(&web, c, format!("{PAUSE};soufflePause(true)"), Box::new(|v| { let _ = v; #[cfg(feature = "essai")] envoie(Msg::Plus(plus::Ev::Compte(v.and_then(|v| v.as_i64()).unwrap_or(-1)))) })) }
    pub fn defige(&mut self) { if !std::mem::take(&mut self.x.fige) { return } for (i, c) in std::mem::take(&mut self.x.figees) { if let Some(web) = self.web_de(i) { plus::calcule(&web, c, "globalThis.soufflePause?.(false)".into(), Box::new(|_| {})) } } self.note("repart") }
}
#[cfg(test)] mod tests { use super::*; #[test] fn cache() { let r = |a, b, c, d| RECT { left: a, top: b, right: c, bottom: d }; assert!(couvre(&r(0, 0, 100, 100), &r(0, 0, 100, 100)) && couvre(&r(-5, 0, 100, 100), &r(10, 10, 50, 50))); assert!(!couvre(&r(0, 0, 99, 100), &r(0, 0, 100, 100)) && !couvre(&r(0, 0, 9, 9), &r(0, 0, 0, 0))) } }
