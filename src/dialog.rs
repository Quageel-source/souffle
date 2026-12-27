//! Questions Souffle asks before acting, in its own style: the window behind is lost in the mist, the question stands out in relief.
use super::*; use super::ui::{question_dite, teinte, Zone}; use std::cell::Cell;
enum Ev { Souris(f32, f32), Sort, Bas, Haut, Touche(u16), Tic }
thread_local! { static EVS: RefCell<Vec<Ev>> = const { RefCell::new(vec![]) }; static MAIN: Cell<bool> = const { Cell::new(false) }; static FOND: Cell<u32> = const { Cell::new(0) }; }
unsafe extern "system" fn proc_d(h: HWND, m: u32, a: WPARAM, b: LPARAM) -> LRESULT { unsafe {
    let dit = |e| EVS.with(|v| v.borrow_mut().push(e)); let (x, y) = ((b.0 & 0xffff) as i16 as f32, (b.0 >> 16 & 0xffff) as i16 as f32);
    match m { WM_MOUSEMOVE => { let mut t = TRACKMOUSEEVENT { cbSize: size_of::<TRACKMOUSEEVENT>() as u32, dwFlags: TME_LEAVE, hwndTrack: h, dwHoverTime: 0 }; let _ = TrackMouseEvent(&mut t); dit(Ev::Souris(x, y)) } WM_MOUSELEAVE => dit(Ev::Sort), WM_LBUTTONDOWN => { dit(Ev::Souris(x, y)); dit(Ev::Bas) } WM_LBUTTONUP => { dit(Ev::Souris(x, y)); dit(Ev::Haut) } WM_KEYDOWN => dit(Ev::Touche(a.0 as u16)), WM_CLOSE => dit(Ev::Touche(VK_ESCAPE.0)), WM_TIMER => dit(Ev::Tic),
        WM_SETCURSOR => { if let Ok(c) = LoadCursorW(None, if MAIN.get() { IDC_HAND } else { IDC_ARROW }) { SetCursor(Some(c)); } return LRESULT(1) }
        // The veil over the main window: a plain color, no image to keep
        WM_ERASEBKGND => { let c = FOND.get(); let q = CreateSolidBrush(COLORREF((c & 255) << 16 | c & 0xff00 | c >> 16 & 255)); let mut r = RECT::default(); let _ = GetClientRect(h, &mut r); FillRect(HDC(a.0 as _), &r, q); let _ = DeleteObject(q.into()); return LRESULT(1) } _ => return DefWindowProcW(h, m, a, b) } LRESULT(0)
} }
pub fn classe(hi: HINSTANCE) { unsafe { RegisterClassExW(&WNDCLASSEXW { cbSize: size_of::<WNDCLASSEXW>() as u32, lpfnWndProc: Some(proc_d), hInstance: hi, hCursor: LoadCursorW(None, IDC_ARROW).unwrap_or_default(), lpszClassName: w!("SouffleDemande"), ..Default::default() }); } }
/// What the first button says, its icon, whether it destroys something, and what the other button says.
fn sens(t: &str) -> (&'static str, &'static str, bool, &'static str) {
    const V: [(&str, &str, &str, bool, &str); 12] = [("Ajouter", "Ajouter", "piece", false, "Annuler"), ("Autoriser", "Autoriser", "piece", false, "Annuler"), ("Mettre à jour", "Mettre à jour", "piece", false, "Pas maintenant"), ("Relancer", "Relancer", "reload", false, "Pas maintenant"), ("Installer", "Installer", "down", false, "Pas maintenant"), ("Traduire", "Traduire", "langue", false, "Annuler"), ("Restaurer", "Restaurer", "import", false, "Annuler"), ("Continuer", "Continuer", "cle", false, "Annuler"), ("Retirer l", "Retirer", "cle", true, "Annuler"), ("Retirer", "Retirer", "poubelle", true, "Annuler"), ("Supprimer", "Supprimer", "poubelle", true, "Annuler"), ("Le supprimer", "Supprimer", "poubelle", true, "Garder")];
    t.split("\n\n").filter(|p| p.contains('?')).find_map(|p| V.iter().find(|v| p.starts_with(v.0))).map_or(("Oui", "loupe", false, "Non"), |v| (v.1, v.2, v.3, v.4))
}
impl App {
    /// Asks a yes-or-no question and waits for the answer. The first paragraph is the question, the others explain it. Enter accepts, Escape refuses.
    pub fn confirme(&self, texte: &str) -> bool { unsafe {
        let hi: HINSTANCE = GetModuleHandleW(None).unwrap_or_default().into(); let t = teinte(&self.st.set); let k = self.k(); let (w_, h_) = self.taille(); let (oui, ic, danger, non) = sens(texte); FOND.set(t.bg); MAIN.set(false); EVS.with(|v| v.borrow_mut().clear());
        let Ok(h) = CreateWindowExW(WS_EX_LAYERED | WS_EX_TOOLWINDOW, w!("SouffleDemande"), w!("Souffle"), WS_POPUP, 0, 0, 1, 1, Some(self.h), None, Some(hi), None) else { return oui_non_simple(self.h, texte) };
        let mut o = POINT::default(); let _ = ClientToScreen(self.h, &mut o); let voile = CreateWindowExW(WS_EX_LAYERED | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE | WS_EX_TRANSPARENT, w!("SouffleDemande"), None, WS_POPUP, o.x, o.y, (w_ * k).ceil() as i32, (h_ * k).ceil() as i32, Some(self.h), None, Some(hi), None).unwrap_or_default();
        let anime = self.ani.borrow().on; let force = |a: f32| if !voile.is_invalid() { let _ = SetLayeredWindowAttributes(voile, COLORREF(0), (a.clamp(0.0, 1.0) * 150.0) as u8, LWA_ALPHA); }; force(if anime { 0.0 } else { 1.0 }); if !voile.is_invalid() { let _ = ShowWindow(voile, SW_SHOWNOACTIVATE); }
        let m = |s: &str, f| mesure(s, f, k); let (mut sur, mut appui, mut foyer, mut clavier) = (String::new(), String::new(), "oui", false); let mut v = Vol::neuf(h); let l = 440.0f32.min(w_.max(360.0) - 20.0);
        let montre = |v: &mut Vol, sur: &str, appui: &str, foyer: &str, clavier: bool| -> (Vec<Zone>, f32, f32) { let (s, l, ht) = question_dite(t, k, &m, sur, appui, if clavier { foyer } else { "" }, l, texte, ic, danger, oui, non); let (x, y) = ((w_ - l) / 2.0, ((h_ - ht) * 0.42).max(8.0)); self.flotte(v, &s.d, x, y, l, ht, Air::Panneau); (s.z, x, y) };
        let (mut z, _, _) = montre(&mut v, &sur, &appui, foyer, clavier); let _ = EnableWindow(self.h, false); let _ = SetForegroundWindow(h); let _ = SetFocus(Some(h)); SetTimer(Some(h), 1, 15, None); let mut avant = Instant::now(); let mut rep = None; let mut msg = MSG::default();
        while rep.is_none() { if !GetMessageW(&mut msg, None, 0, 0).as_bool() { PostQuitMessage(msg.wParam.0 as i32); rep = Some(false); break } let _ = TranslateMessage(&msg); DispatchMessageW(&msg); let evs = EVS.with(|v| std::mem::take(&mut *v.borrow_mut())); let mut change = false;
            for e in evs { match e {
                Ev::Souris(x, y) => { let (x, y) = v.dedans(x, y, k); let a = App::touche_zone(&z, x, y).map(|z| z.a.clone()).unwrap_or_default(); MAIN.set(!a.is_empty()); if a != sur { sur = a; change = true } } Ev::Sort => if !sur.is_empty() { sur.clear(); change = true }, Ev::Bas => { appui = sur.clone(); change = true }
                Ev::Haut => { let a = std::mem::take(&mut appui); change = true; if !a.is_empty() && a == sur { rep = Some(a == "oui") } }
                Ev::Touche(c) => match VIRTUAL_KEY(c) { VK_ESCAPE => rep = Some(false), VK_RETURN | VK_SPACE => rep = Some(foyer == "oui"), VK_TAB | VK_LEFT | VK_RIGHT => { if clavier || foyer != "oui" || VIRTUAL_KEY(c) != VK_TAB { foyer = if foyer == "oui" { "non" } else { "oui" } } else { foyer = "non" } clavier = true; change = true } _ => {} },
                Ev::Tic => { let n = Instant::now(); let dt = (n - avant).as_secs_f32().min(0.035); avant = n; if v.avance(dt, k) { force(v.dense()) } else { force(1.0); let _ = KillTimer(Some(h), 1); } } } }
            if change && rep.is_none() { z = montre(&mut v, &sur, &appui, foyer, clavier).0 } }
        // The main window wakes up before the question goes, so that Windows gives it back the keyboard
        let _ = EnableWindow(self.h, true); let _ = SetForegroundWindow(self.h); if anime && !IsIconic(self.h).as_bool() { v.part_(); let mut avant = Instant::now(); loop { std::thread::sleep(Duration::from_millis(10)); let n = Instant::now(); let dt = (n - avant).as_secs_f32().min(0.035); avant = n; let suite = v.avance(dt, k); force(v.dense()); if !suite { break } } }
        let _ = DestroyWindow(h); if !voile.is_invalid() { let _ = DestroyWindow(voile); } rep.unwrap_or(false)
    } }
}
#[cfg(test)] mod essais { use super::*; #[test] fn verbes() { assert_eq!(sens("Retirer l’identifiant de x ?").1, "cle"); assert_eq!(sens("Ajouter « x » 1 ?\n\nElle pourra :").0, "Ajouter"); assert_eq!(sens("3 mots\n\nLe supprimer maintenant ?").3, "Garder"); assert_eq!(sens("Windows Hello n’est pas configuré\n\nContinuer ?").0, "Continuer"); assert_eq!(sens("Autre ?").0, "Oui"); assert!(sens("Supprimer tous les mots de passe du coffre ? Cette action est définitive.").2) } }
