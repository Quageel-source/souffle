//! Less work for the graphics card: lighter video on YouTube, and a page that stops moving while another program is in front.
//! Both can be turned off in the settings; the page always comes back as it was.
use super::*; use super::plus::cdp; use serde_json::json;
const LEGERE: &str = include_str!("light-video.js");
const PAUSE: &str = include_str!("pause.js");
/// Every window above ours, from the closest: does one of them hide it whole? Windows that may let something through do not count.
fn cachee(h: HWND) -> bool { unsafe {
    let cadre = |h: HWND| { let mut r = RECT::default(); DwmGetWindowAttribute(h, DWMWA_EXTENDED_FRAME_BOUNDS, &mut r as *mut _ as _, size_of::<RECT>() as u32).is_ok().then_some(r) }; let Some(a) = cadre(h) else { return false }; let mut n = h;
    for _ in 0..400 { let Ok(x) = GetWindow(n, GW_HWNDPREV) else { return false }; n = x; if !IsWindowVisible(n).as_bool() || IsIconic(n).as_bool() || GetWindowLongPtrW(n, GWL_EXSTYLE) as u32 & (WS_EX_LAYERED | WS_EX_TRANSPARENT).0 != 0 { continue } let mut p = 0; GetWindowThreadProcessId(n, Some(&mut p)); if p == GetCurrentProcessId() { continue }
        let mut c = 0u32; let _ = DwmGetWindowAttribute(n, DWMWA_CLOAKED, &mut c as *mut _ as _, 4); if c != 0 { continue } if cadre(n).is_some_and(|b| couvre(&b, &a)) { return true } } false
} }
fn couvre(b: &RECT, a: &RECT) -> bool { b.left <= a.left && b.top <= a.top && b.right >= a.right && b.bottom >= a.bottom && a.right > a.left }
impl App {
    pub fn couverte(&self) -> bool { self.st.set.pause && cachee(self.h) }
    /// Lighter video: told to the pages already open; the others learn it when they are created.
    pub fn video_legere(&mut self) { let on = self.st.set.video_legere; let l: Vec<u64> = self.ong.iter().filter(|t| t.vue.is_some()).map(|t| t.id).collect(); for i in l { let Some(web) = self.web_de(i) else { continue }; self.legere_pose(i, &web); cdp(&web, "Runtime.evaluate", json!({ "expression": format!("{}window[Symbol.for('souffle.video')]?.({on})", if on { LEGERE } else { "" }) }), Box::new(|_| {})) } }
    /// Adds the script to the pages to come in this tab, or takes it away.
    pub fn legere_pose(&mut self, id: u64, web: &ICoreWebView2) { unsafe {
        if let Some(n) = self.x.legeres.remove(&id) { let _ = web.RemoveScriptToExecuteOnDocumentCreated(&w(&n)); } if !self.st.set.video_legere { return }
        let _ = web.AddScriptToExecuteOnDocumentCreated(&w(LEGERE), &AddScriptToExecuteOnDocumentCreatedCompletedHandler::create(Box::new(move |_, n| { envoie(Msg::Plus(plus::Ev::Legere(id, n))); Ok(()) })));
    } }
    pub fn legere_notee(&mut self, id: u64, n: String) { if let Some(web) = self.web_de(id) { if self.st.set.video_legere { self.x.legeres.insert(id, n); } else { unsafe { let _ = web.RemoveScriptToExecuteOnDocumentCreated(&w(&n)); } } } }
    /// Another program is in front: what moves without end in the visible pages stops.
    pub fn fige(&mut self) {
        if !self.st.set.pause || self.x.insp.is_some() || self.x.fige { return } self.x.fige = true; let l: Vec<u64> = self.ong.iter().filter(|t| self.montree(t.id) && !t.ch && !interne(&t.url)).map(|t| t.id).collect();
        for i in l { if let Some(web) = self.web_de(i) { plus::isole(&web, "souffle-pause", Box::new(move |_, c| if let Some(c) = c { envoie(Msg::Plus(plus::Ev::Fige(i, c))) })) } }
    }
    pub fn figee(&mut self, id: u64, c: i64) { if !self.x.fige { return } let Some(web) = self.web_de(id) else { return }; self.x.figees.push((id, c)); #[cfg(feature = "essai")] self.note(&format!("figee {id}")); plus::calcule(&web, c, format!("{PAUSE};soufflePause(true)"), Box::new(|v| { let _ = v; #[cfg(feature = "essai")] envoie(Msg::Plus(plus::Ev::Compte(v.and_then(|v| v.as_i64()).unwrap_or(-1)))) })) }
    pub fn defige(&mut self) { if !std::mem::take(&mut self.x.fige) { return } for (i, c) in std::mem::take(&mut self.x.figees) { if let Some(web) = self.web_de(i) { plus::calcule(&web, c, "globalThis.soufflePause?.(false)".into(), Box::new(|_| {})) } } self.note("repart") }
}
#[cfg(test)] mod tests { use super::*; #[test] fn cache() { let r = |a, b, c, d| RECT { left: a, top: b, right: c, bottom: d }; assert!(couvre(&r(0, 0, 100, 100), &r(0, 0, 100, 100)) && couvre(&r(-5, 0, 100, 100), &r(10, 10, 50, 50))); assert!(!couvre(&r(0, 0, 99, 100), &r(0, 0, 100, 100)) && !couvre(&r(0, 0, 9, 9), &r(0, 0, 0, 0))) } }
