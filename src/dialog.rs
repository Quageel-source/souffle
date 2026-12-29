//! Questions Souffle asks before acting, in its own style: the window behind is lost in the mist, the question stands out in relief.
use super::*; use super::ui::{haute, palette_dite, question_dite, Palette, Scene, Zone}; use std::cell::Cell;
enum Ev { Souris(f32, f32), Sort, Bas, Haut, Touche(u16), Lettre(char), Tic }
thread_local! { static EVS: RefCell<Vec<Ev>> = const { RefCell::new(vec![]) }; static MAIN: Cell<bool> = const { Cell::new(false) }; static FOND: Cell<u32> = const { Cell::new(0) }; }
unsafe extern "system" fn proc_d(h: HWND, m: u32, a: WPARAM, b: LPARAM) -> LRESULT { unsafe {
    let dit = |e| EVS.with(|v| v.borrow_mut().push(e)); let (x, y) = ((b.0 & 0xffff) as i16 as f32, (b.0 >> 16 & 0xffff) as i16 as f32);
    match m { WM_MOUSEMOVE => { let mut t = TRACKMOUSEEVENT { cbSize: size_of::<TRACKMOUSEEVENT>() as u32, dwFlags: TME_LEAVE, hwndTrack: h, dwHoverTime: 0 }; let _ = TrackMouseEvent(&mut t); dit(Ev::Souris(x, y)) } WM_MOUSELEAVE => dit(Ev::Sort), WM_LBUTTONDOWN => { SetCapture(h); dit(Ev::Souris(x, y)); dit(Ev::Bas) } WM_LBUTTONUP => { let _ = ReleaseCapture(); dit(Ev::Souris(x, y)); dit(Ev::Haut) } WM_KEYDOWN => dit(Ev::Touche(a.0 as u16)), WM_CHAR => if let Some(c) = char::from_u32(a.0 as u32) { dit(Ev::Lettre(c)) }, WM_CLOSE => dit(Ev::Touche(VK_ESCAPE.0)), WM_TIMER => dit(Ev::Tic),
        WM_SETCURSOR => { if let Ok(c) = LoadCursorW(None, if MAIN.get() { IDC_HAND } else { IDC_ARROW }) { SetCursor(Some(c)); } return LRESULT(1) }
        // The veil over the main window: a plain color, no image to keep
        WM_ERASEBKGND => { let c = FOND.get(); let q = CreateSolidBrush(COLORREF((c & 255) << 16 | c & 0xff00 | c >> 16 & 255)); let mut r = RECT::default(); let _ = GetClientRect(h, &mut r); FillRect(HDC(a.0 as _), &r, q); let _ = DeleteObject(q.into()); return LRESULT(1) } _ => return DefWindowProcW(h, m, a, b) } LRESULT(0)
} }
pub fn classe(hi: HINSTANCE) { unsafe { RegisterClassExW(&WNDCLASSEXW { cbSize: size_of::<WNDCLASSEXW>() as u32, lpfnWndProc: Some(proc_d), hInstance: hi, hCursor: LoadCursorW(None, IDC_ARROW).unwrap_or_default(), lpszClassName: w!("SouffleDemande"), ..Default::default() }); } }
/// What the first button says, its icon, whether it destroys something, and what the other button says.
fn sens(t: &str) -> (&'static str, &'static str, bool, &'static str) {
    const V: [(&str, &str, &str, bool, &str); 14] = [("Effacer", "Effacer", "poubelle", true, "Annuler"), ("Fermer", "Fermer", "stop", false, "Annuler"), ("Ajouter", "Ajouter", "piece", false, "Annuler"), ("Autoriser", "Autoriser", "piece", false, "Annuler"), ("Mettre à jour", "Mettre à jour", "piece", false, "Pas maintenant"), ("Relancer", "Relancer", "reload", false, "Pas maintenant"), ("Installer", "Installer", "down", false, "Pas maintenant"), ("Traduire", "Traduire", "langue", false, "Annuler"), ("Restaurer", "Restaurer", "import", false, "Annuler"), ("Continuer", "Continuer", "cle", false, "Annuler"), ("Retirer l", "Retirer", "cle", true, "Annuler"), ("Retirer", "Retirer", "poubelle", true, "Annuler"), ("Supprimer", "Supprimer", "poubelle", true, "Annuler"), ("Le supprimer", "Supprimer", "poubelle", true, "Garder")];
    t.split("\n\n").filter(|p| p.contains('?')).find_map(|p| V.iter().find(|v| p.starts_with(v.0))).map_or(("Oui", "loupe", false, "Non"), |v| (v.1, v.2, v.3, v.4))
}
/// What the pointer and the keyboard are on.
#[derive(Default)] pub struct Etat { pub sur: String, pub appui: String, pub foyer: &'static str, pub clavier: bool }
enum Geste { Clic(String), Tient(String, f32, f32), Touche(VIRTUAL_KEY), Lettre(char) }
/// Content of a floating question. `agit`: Some(true) accepts, Some(false) gives up.
trait Boite { fn peint(&mut self, app: &App, e: &Etat, l: f32) -> (Scene, f32, f32); fn agit(&mut self, g: Geste, e: &Etat) -> Option<bool>; fn large(&self) -> f32 { 440.0 } }
struct Question<'a> { texte: &'a str, ic: &'static str, danger: bool, oui: &'static str, non: &'static str }
impl Boite for Question<'_> {
    fn peint(&mut self, a: &App, e: &Etat, l: f32) -> (Scene, f32, f32) { let k = a.k(); question_dite(haute(&a.st.set), k, &|s, f| mesure(s, f, k), &e.sur, &e.appui, if e.clavier { e.foyer } else { "" }, l, self.texte, self.ic, self.danger, self.oui, self.non) }
    fn agit(&mut self, g: Geste, e: &Etat) -> Option<bool> { match g { Geste::Clic(a) => Some(a == "oui"), Geste::Touche(VK_SPACE) => Some(e.foyer == "oui"), _ => None } }
}
impl Boite for Palette {
    fn large(&self) -> f32 { 436.0 }
    fn peint(&mut self, a: &App, e: &Etat, l: f32) -> (Scene, f32, f32) { let k = a.k(); palette_dite(self, &a.st.set, k, &|s, f| mesure(s, f, k), e, l) }
    fn agit(&mut self, g: Geste, _: &Etat) -> Option<bool> { match g {
        Geste::Clic(a) => match a.as_str() { "oui" => return Some(true), "non" => return Some(false), a => if let Some(c) = a.strip_prefix("prend\t").and_then(crate::colors::lit) { self.pose(c) } },
        Geste::Tient(a, x, y) => match a.as_str() { "carre" => { let r = self.carre; self.s = ((x - r[0]) / r[2]).clamp(0.0, 1.0); self.v = 1.0 - ((y - r[1]) / r[3]).clamp(0.0, 1.0); self.code() } "arc" => { let r = self.arc; self.h = ((x - r[0]) / r[2]).clamp(0.0, 0.9999) * 360.0; self.code() } _ => {} },
        Geste::Touche(t) => { let p = 0.02; match t { VK_LEFT => self.s = (self.s - p).max(0.0), VK_RIGHT => self.s = (self.s + p).min(1.0), VK_UP => self.v = (self.v + p).min(1.0), VK_DOWN => self.v = (self.v - p).max(0.0), VK_PRIOR => self.h = (self.h + 354.0) % 360.0, VK_NEXT => self.h = (self.h + 6.0) % 360.0, _ => return None } self.code() }
        // The code is typed directly: the first letter replaces the old one. Ctrl+V pastes it
        Geste::Lettre(c) => match c { '\u{16}' => { let t = colle(); let t = t.trim().trim_start_matches('#'); if t.len() == 6 && let Some(c) = crate::colors::lit(&format!("#{t}")) { self.pose(c) } } '\u{8}' => { self.neuf = false; self.texte.pop(); } c if c.is_ascii_hexdigit() => { if self.neuf || self.texte.len() >= 6 { self.texte.clear(); self.neuf = false } self.texte.push(c.to_ascii_lowercase()); if let Some(c) = crate::colors::lit(&format!("#{}", self.texte)) { let t = std::mem::take(&mut self.texte); self.pose(c); self.texte = t } } _ => {} } } None }
}
/// Text held by the clipboard, if it is short.
fn colle() -> String { unsafe { let mut s = String::new(); if OpenClipboard(None).is_ok() { if let Ok(m) = GetClipboardData(13) { let g = HGLOBAL(m.0); let p = GlobalLock(g) as *const u16; if !p.is_null() { let n = (GlobalSize(g) / 2).min(64); let v = std::slice::from_raw_parts(p, n); s = String::from_utf16_lossy(&v[..v.iter().position(|c| *c == 0).unwrap_or(n)]); let _ = GlobalUnlock(g); } } let _ = CloseClipboard(); } s } }
impl App {
    /// Asks a yes-or-no question and waits for the answer. The first paragraph is the question, the others explain it. Enter accepts, Escape refuses.
    pub fn confirme(&self, texte: &str) -> bool { let (oui, ic, danger, non) = sens(texte); self.modale(&mut Question { texte, ic, danger, oui, non }).unwrap_or_else(|| oui_non_simple(self.h, texte)) }
    /// Lets you pick any color, for the accent or for the tint of the interface.
    pub fn palette(&self, ton: bool) -> Option<String> { let mut p = Palette::neuve(&self.st.set, ton); (self.modale(&mut p) == Some(true)).then(|| p.choix()) }
    /// Shows a floating question over the veiled window and waits. None: Windows refused to open it.
    fn modale(&self, b: &mut dyn Boite) -> Option<bool> { unsafe {
        let hi: HINSTANCE = GetModuleHandleW(None).unwrap_or_default().into(); let k = self.k(); let (w_, h_) = self.taille(); FOND.set(ui::teinte(&self.st.set).bg); MAIN.set(false); EVS.with(|v| v.borrow_mut().clear());
        let Ok(h) = CreateWindowExW(WS_EX_LAYERED | WS_EX_TOOLWINDOW, w!("SouffleDemande"), w!("Souffle"), WS_POPUP, 0, 0, 1, 1, Some(self.h), None, Some(hi), None) else { return None };
        let mut o = POINT::default(); let _ = ClientToScreen(self.h, &mut o); let voile = CreateWindowExW(WS_EX_LAYERED | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE | WS_EX_TRANSPARENT, w!("SouffleDemande"), None, WS_POPUP, o.x, o.y, (w_ * k).ceil() as i32, (h_ * k).ceil() as i32, Some(self.h), None, Some(hi), None).unwrap_or_default();
        let anime = self.ani.borrow().on; let force = |a: f32| if !voile.is_invalid() { let _ = SetLayeredWindowAttributes(voile, COLORREF(0), (a.clamp(0.0, 1.0) * 150.0) as u8, LWA_ALPHA); }; force(if anime { 0.0 } else { 1.0 }); if !voile.is_invalid() { let _ = ShowWindow(voile, SW_SHOWNOACTIVATE); }
        let mut e = Etat { foyer: "oui", ..Default::default() }; let mut v = Vol::neuf(h); let l = b.large().min(w_.max(360.0) - 20.0); let (mut tenu, mut ou) = (false, (0.0, 0.0));
        let montre = |b: &mut dyn Boite, v: &mut Vol, e: &Etat| -> Vec<Zone> { let (s, l, ht) = b.peint(self, e, l); let (x, y) = ((w_ - l) / 2.0, ((h_ - ht) * 0.42).max(8.0)); self.flotte(v, &s.d, x, y, l, ht, Air::Panneau); s.z };
        let mut z = montre(b, &mut v, &e); let _ = EnableWindow(self.h, false); let _ = SetForegroundWindow(h); let _ = SetFocus(Some(h)); SetTimer(Some(h), 1, 15, None); let mut avant = Instant::now(); let mut rep = None; let mut msg = MSG::default();
        while rep.is_none() { if !GetMessageW(&mut msg, None, 0, 0).as_bool() { PostQuitMessage(msg.wParam.0 as i32); rep = Some(false); break } let _ = TranslateMessage(&msg); DispatchMessageW(&msg); let evs = EVS.with(|v| std::mem::take(&mut *v.borrow_mut())); let mut change = false;
            for ev in evs { if rep.is_some() { break } match ev {
                Ev::Souris(x, y) => { ou = v.dedans(x, y, k); if tenu { rep = b.agit(Geste::Tient(e.appui.clone(), ou.0, ou.1), &e); change = true; continue } let a = App::touche_zone(&z, ou.0, ou.1).map(|z| z.a.clone()).unwrap_or_default(); MAIN.set(!a.is_empty()); if a != e.sur { e.sur = a; change = true } } Ev::Sort => if !tenu && !e.sur.is_empty() { e.sur.clear(); change = true },
                Ev::Bas => { e.appui = e.sur.clone(); tenu = !e.appui.is_empty(); if tenu { rep = b.agit(Geste::Tient(e.appui.clone(), ou.0, ou.1), &e) } change = true }
                Ev::Haut => { tenu = false; let a = std::mem::take(&mut e.appui); change = true; if !a.is_empty() && App::touche_zone(&z, ou.0, ou.1).is_some_and(|z| z.a == a) { rep = b.agit(Geste::Clic(a), &e) } }
                Ev::Touche(c) => match VIRTUAL_KEY(c) { VK_ESCAPE => rep = Some(false), VK_RETURN => rep = Some(e.foyer == "oui"), VK_TAB => { e.foyer = if e.foyer == "oui" { "non" } else { "oui" }; e.clavier = true; change = true } t => { rep = b.agit(Geste::Touche(t), &e); change = true } }, Ev::Lettre(c) => { rep = b.agit(Geste::Lettre(c), &e); change = true }
                Ev::Tic => { let n = Instant::now(); let dt = (n - avant).as_secs_f32().min(0.035); avant = n; if v.avance(dt, k) { force(v.dense()) } else { force(1.0); let _ = KillTimer(Some(h), 1); } } } }
            // Several moves waiting: only the last one is drawn
            let mut suit = MSG::default(); if change && rep.is_none() && !(tenu && PeekMessageW(&mut suit, Some(h), WM_MOUSEMOVE, WM_MOUSEMOVE, PM_NOREMOVE).as_bool()) { z = montre(b, &mut v, &e) } }
        // The main window wakes up before the question goes, so that Windows gives it back the keyboard
        let _ = EnableWindow(self.h, true); let _ = SetForegroundWindow(self.h); if anime && !IsIconic(self.h).as_bool() { v.part_(); let mut avant = Instant::now(); loop { std::thread::sleep(Duration::from_millis(10)); let n = Instant::now(); let dt = (n - avant).as_secs_f32().min(0.035); avant = n; let suite = v.avance(dt, k); force(v.dense()); if !suite { break } } }
        let _ = DestroyWindow(h); if !voile.is_invalid() { let _ = DestroyWindow(voile); } rep
    } }
}
#[cfg(test)] mod essais { use super::*; #[test] fn verbes() { assert_eq!(sens("Retirer l’identifiant de x ?").1, "cle"); assert_eq!(sens("Ajouter « x » 1 ?\n\nElle pourra :").0, "Ajouter"); assert_eq!(sens("3 mots\n\nLe supprimer maintenant ?").3, "Garder"); assert_eq!(sens("Windows Hello n’est pas configuré\n\nContinuer ?").0, "Continuer"); assert_eq!(sens("Autre ?").0, "Oui"); assert!(sens("Supprimer tous les mots de passe du coffre ? Cette action est définitive.").2) } }
