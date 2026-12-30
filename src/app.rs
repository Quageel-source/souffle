//! Window, tabs and dialogue with WebView2. Events go through a queue: nothing ever re-enters the state.
use crate::{colors, paysage, parefeu::{self, PareFeu}, sec, store::{self, *}};
use std::{cell::RefCell, collections::{HashMap, VecDeque}, rc::Rc, time::{Duration, Instant}};
use url::Url;
use webview2_com::{Microsoft::Web::WebView2::Win32::*, *};
use windows::{core::*, Win32::{Foundation::*, Graphics::{Dwm::*, Gdi::*}, System::{Com::*, DataExchange::*, LibraryLoader::GetModuleHandleW, Memory::*, ProcessStatus::*, Threading::*}, UI::{Controls::WM_MOUSELEAVE, HiDpi::*, Input::KeyboardAndMouse::*, Shell::*, WindowsAndMessaging::*}}};

#[path = "ui.rs"] mod ui; #[path = "window.rs"] mod fenetre; #[path = "extras.rs"] mod extras; use extras::*; use crate::langue::{self, brut, tr, trp}; use fenetre::*; use ui::Pan; use crate::peint::Image;
type R<T> = windows::core::Result<T>;
const VERSION: &str = env!("CARGO_PKG_VERSION");
const FILE: u32 = WM_APP + 1; const VERIF: u32 = WM_APP + 2; const MAJ: u32 = WM_APP + 3; const LISTES: u32 = WM_APP + 4; const TRAD: u32 = WM_APP + 5; const MAGASIN: u32 = WM_APP + 6; const COURRIER: u32 = WM_APP + 7;

enum Msg {
    Souris(Sou, i32, i32), Vol(Sou, i32, i32), Saisi, FinSaisie, Clavier(u16), Minuterie(usize), Pose, Moteur(ICoreWebView2Environment), Cree(u64, u64, ICoreWebView2Controller), Rate(u64, String),
    Debut(u64, String), Adresse(u64), Titre(u64), Fini(u64, bool, i32), Hist(u64), Icone(u64), IconeLue(u64, Vec<u8>), Son(u64), Plein(u64), Mort(u64), Ferme(u64),
    Nouvelle(u64, ICoreWebView2NewWindowRequestedEventArgs, ICoreWebView2Deferral, bool), Touche(&'static str), Chiffre(u64, String), Quitte(u64, String), Charge(ICoreWebView2DownloadOperation), Trouve(u64), Taille, Fin, Verifie(usize), Maj, Apercu(u32, bool), Dire(String), Plus(plus::Ev), Courrier, Commande(crate::lien::Commande), Ia(crate::mcp::Demande, std::result::Result<String, String>),
}
thread_local! { static FILE_MSG: RefCell<VecDeque<Msg>> = const { RefCell::new(VecDeque::new()) }; static APP: RefCell<Option<App>> = const { RefCell::new(None) }; static HWND_P: std::cell::Cell<isize> = const { std::cell::Cell::new(0) }; }
fn envoie(m: Msg) { FILE_MSG.with(|f| f.borrow_mut().push_back(m)); let h = HWND(HWND_P.get() as _); if !h.is_invalid() { unsafe { let _ = PostMessageW(Some(h), FILE, WPARAM(0), LPARAM(0)); } } }

/// Reads a string returned by WebView2.
macro_rules! lis { ($e:expr) => {{ let mut p = PWSTR::null(); if $e(&mut p).is_ok() { take_pwstr(p) } else { String::new() } }}; }
macro_rules! oui { ($e:expr) => {{ let mut b = BOOL(0); let _ = $e(&mut b); b.as_bool() }}; }
#[path = "features.rs"] mod plus; #[path = "extensions.rs"] mod ext; #[path = "dialog.rs"] mod demande; #[path = "spaces.rs"] mod espaces; #[path = "video.rs"] mod video; #[path = "tabs.rs"] mod rangement; #[path = "copies.rs"] mod copies; #[path = "inspector.rs"] mod inspecteur; #[path = "calm.rs"] mod calme; #[path = "layout.rs"] mod agencement; #[path = "presets.rs"] mod dispositions; #[path = "overlay.rs"] mod calque; #[path = "windows.rs"] mod fenetres; use fenetres::{Genre, Mot}; #[path = "assistant.rs"] mod ia; #[path = "ribbon.rs"] mod ruban; #[path = "classic.rs"] mod classique;
fn w(s: &str) -> HSTRING { HSTRING::from(s) }

struct Vue { ctl: ICoreWebView2Controller, web: ICoreWebView2, h: HWND }
impl Drop for Vue { fn drop(&mut self) { unsafe { let _ = self.ctl.Close(); let _ = DestroyWindow(self.h); } } }
struct Onglet {
    /// Address asked for, not reached yet: never shown as the current one.
    vers: String,
    /// Last time it was on screen, in seconds: kept from one session to the next.
    date: u64,
    /// Space the page belongs to.
    esp: u32,
    id: u64, fil: u64, gen_: u64, url: String, titre: String, ico: Option<Rc<Image>>, veut: bool, ep: bool, prive: bool, garde: bool, ch: bool, bk: bool, fw: bool, son: u8, zoom: u32,
    vue: Option<Vue>, nait: Option<HWND>, vu: Instant, gele: bool, saisi: bool, haut: f64, rend: Option<(ICoreWebView2NewWindowRequestedEventArgs, ICoreWebView2Deferral)>,
}
struct Dl { op: ICoreWebView2DownloadOperation, nom: String, chemin: String }
impl Dl { fn etat(&self) -> (&'static str, i64, i64) { unsafe { let (mut r, mut t) = (0i64, 0i64); let mut e = COREWEBVIEW2_DOWNLOAD_STATE::default(); let _ = self.op.BytesReceived(&mut r); let _ = self.op.TotalBytesToReceive(&mut t); let _ = self.op.State(&mut e); (match e { COREWEBVIEW2_DOWNLOAD_STATE_IN_PROGRESS => "En cours", COREWEBVIEW2_DOWNLOAD_STATE_COMPLETED => "Terminé", _ => "Interrompu" }, r, t) } } }
struct App {
    /// What kind of window this is; for an app, the site it is made of.
    genre: Genre, app_site: String,
    h: HWND, st: Store, pf: Rc<RefCell<PareFeu>>, env: Option<ICoreWebView2Environment>, demarre: bool, repos: u32, edit: HWND, edite: Edite, muet: bool, scene: ui::Scene, sur: String, appui: String, vise: u64, tire: Option<(u64, f32, f32, bool)>, tire_ou: u8, centre: bool, montre_act: bool, decor: RefCell<Option<(String, Rc<paysage::Decor>)>>, vignettes: RefCell<Vec<(String, Rc<Image>)>>, groupes: HashMap<u64, Groupe>, /// Section of the settings just asked for: it stays marked until you scroll.
    ancree: Option<usize>,
    /// Page whose video floats.
    pip: Option<u64>, coches: std::collections::HashSet<u64>, oubliees: Vec<Oubliee>, copies: Vec<(u64, usize)>, copie_vue: u64, esps: Vec<Espace>, esp: u32, glisse: bool, tire_xy: (f32, f32), prise: Option<(f32, f32)>, agence: bool, bloc_tire: Option<agencement::Prise>, bloc_choisi: String, guides: [Option<f32>; 2], eveil: Vec<(String, i32)>, calques: RefCell<HashMap<String, calque::Calque>>, defile: f32, pdef: f32, combien: usize, pan: Option<Pan>, ancre: (f32, f32), choisi: i32, vol: Vol, mot: Vol, bulle: Vol, brume: Vol, cadre: Vol, trouve: (i32, i32), tour: u32, anime: bool, inv: Inv, perso: bool, maj: crate::maj::Etat, maj_cours: bool, maj_lue: String, maj_dite: bool, etape: usize, ani: RefCell<crate::anime::Anime>, volet_x: std::cell::Cell<f32>, tire_o: Option<(usize, f32, f32, bool)>, tire_t: Option<(usize, f32, f32, bool)>, sources: Vec<crate::import::Source>, cles: std::collections::HashSet<String>, secrets: Vec<(String, String, u8)>, a_changer: bool, filtre: String, apres: String, presse: u32, imp: Option<Imp>, x: plus::Plus,
    images: RefCell<std::collections::HashMap<u32, Rc<Image>>>, icos: RefCell<std::collections::HashMap<String, Option<Rc<Image>>>>,
    ong: Vec<Onglet>, act: u64, suivant: u64, fermes: Vec<SavedTab>, dls: Vec<Dl>, volet: bool, plein: bool, avant: WINDOWPLACEMENT, mo: u64, mem: Vec<(String, u32, u64)>, engage: u64, sale: bool, moteur: String, sauve: Instant, cherche: bool, bas: i32,
    #[cfg(feature = "essai")] essai: Option<std::path::PathBuf>,
}

const ORDRES: &[(&str, &str, &str)] = &[
    ("new", "Nouveau fil", "Ctrl+T"), ("private", "Page privée", "Ctrl+Maj+N"), ("fenetre", "Nouvelle fenêtre", "Ctrl+N"), ("app", "Ouvrir ce site comme une application", ""), ("close-tab", "Fermer la page", "Ctrl+W"), ("reopen", "Rouvrir la page fermée", "Ctrl+Maj+T"),
    ("sleep-all", "Décharger toutes les autres pages", ""), ("close-others", "Fermer les autres pages", ""), ("dup", "Dupliquer la page", ""), ("pin", "Épingler ou détacher la page", ""), ("keep", "Ne jamais décharger cette page", ""),
    ("find-open", "Rechercher dans la page", "Ctrl+F"), ("reader", "Mode lecture", "F8"), ("print", "Imprimer", "Ctrl+P"), ("shot", "Capture d’écran de la page", ""), ("save", "Enregistrer la page", "Ctrl+S"), ("dev", "Outils de développement", "F12"),
    ("zoom+", "Zoom avant", "Ctrl++"), ("zoom-", "Zoom arrière", "Ctrl+-"), ("zoom0", "Zoom normal", "Ctrl+0"), ("fullscreen", "Plein écran", "F11"), ("side", "Afficher ou masquer le volet", "F9"),
    ("bookmarks", "Favoris", "Ctrl+Maj+O"), ("history", "Historique", "Ctrl+H"), ("downloads", "Téléchargements", "Ctrl+J"), ("importer", "Importer depuis un autre navigateur", ""), ("motsdepasse", "Mots de passe", ""), ("mdp-generer", "Générer un mot de passe", ""), ("cote", "Côte à côte, ou séparer les pages", "Ctrl+Maj+E"), ("sauver", "Sauvegarder Souffle dans un fichier chiffré", ""), ("traduire", "Traduire la page, ou revenir à l’original", ""), ("droits", "Autorisations des sites", ""), ("extensions", "Extensions", ""), ("perso", "Personnaliser l’accueil", ""), ("espaces", "Espaces", "Ctrl+Alt+→"), ("espace-neuf", "Nouvel espace", ""), ("video", "Vidéo flottante", "Ctrl+Maj+Y"), ("boutons", "Boutons du volet", ""), ("agencer", "Déplacer et redimensionner l’interface", ""), ("maj", "Chercher une mise à jour", ""), ("memoire", "Mémoire", ""), ("shield", "Pare-feu", ""), ("cut", "Couper ou rétablir le réseau", ""), ("dark", "Thème clair ou sombre", ""), ("js-site", "JavaScript pour ce site", ""), ("set-home", "Utiliser cette page comme accueil", ""), ("copy-url", "Copier l’adresse", ""), ("settings", "Réglages", ""), ("quit", "Quitter", ""),
];

/// Hour, minute, weekday (0 = Sunday), day, month, and the instant of midnight in local time.
fn heure() -> (u16, u16, u16, u16, u16, u64) { let t = unsafe { windows::Win32::System::SystemInformation::GetLocalTime() }; let j = t.wHour as u64 * 3600 + t.wMinute as u64 * 60 + t.wSecond as u64; (t.wHour, t.wMinute, t.wDayOfWeek, t.wDay, t.wMonth, store::now().saturating_sub(j)) }
/// The Windows "Animation effects" setting.
fn anime_permis() -> bool { let mut b = BOOL(1); unsafe { let _ = SystemParametersInfoW(SPI_GETCLIENTAREAANIMATION, 0, Some(&mut b as *mut _ as _), SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0)); } b.as_bool() }
fn hote(u: &str) -> String { Url::parse(u).map(|u| parefeu::hote(&u).trim_start_matches("www.").to_string()).unwrap_or_default() }
fn interne(u: &str) -> bool { u.starts_with("neo://") }
fn adresse(s: &str) -> Option<String> {
    let s = s.trim(); if s.is_empty() || s.contains(char::is_whitespace) { return None }
    if ["http://", "https://", "file://", "neo://"].iter().any(|p| s.starts_with(p)) { return Url::parse(s).ok().filter(|u| u.host_str().is_some() || u.scheme() == "file").map(|u| u.to_string()) }
    if s.contains("://") { return None }
    let h = s.split(['/', '?', '#']).next()?; let nom = h.split(':').next()?; let loc = nom == "localhost" || nom.parse::<std::net::Ipv4Addr>().is_ok();
    let tld = nom.rsplit('.').next()?; if !loc && !(nom.contains('.') && tld.len() >= 2 && tld.chars().all(|c| c.is_alphabetic()) && !nom.starts_with('.')) { return None }
    Url::parse(&format!("{}://{s}", if loc { "http" } else { "https" })).ok().map(|u| u.to_string())
}
fn boite() -> std::path::PathBuf { std::env::var_os("SOUFFLE_PROFIL").or_else(|| std::env::var_os("LOCALAPPDATA").map(|p| std::path::PathBuf::from(p).join("Souffle").into())).map(Into::into).unwrap_or_else(store::home_dir) }

pub fn lance() {
    sec::harden();
    #[cfg(feature = "essai")] if std::env::var_os("SOUFFLE_ATTEND").is_some() { std::thread::sleep(Duration::from_secs(5)) }
    // The installer registers Souffle with Windows, or removes that registration
    let arg = std::env::args().nth(1).unwrap_or_default(); match arg.as_str() { "--mcp" => return ia::sert(), "--enregistre" => { crate::lien::enregistre(); return } "--oublie" => return crate::lien::oublie(),
        // The installer asks whether this build runs on this PC, before keeping it
        "--controle" => { let mut v = PWSTR::null(); unsafe { let _ = GetAvailableCoreWebView2BrowserVersionString(PCWSTR::null(), &mut v); } std::process::exit(0) } _ => {} } let quoi = crate::lien::commande(&std::env::args().skip(1).collect::<Vec<_>>());
    // Souffle restarting itself: the previous window and its engine leave first
    if arg == "--relance" { for _ in 0..100 { if unsafe { FindWindowW(w!("Souffle"), None) }.is_err() { break } std::thread::sleep(Duration::from_millis(100)) } std::thread::sleep(Duration::from_millis(1500)) }
    // Single program: the one already running does what is asked, and comes to the front
    unsafe { if let Ok(h) = FindWindowW(w!("Souffle"), None) { let _ = AllowSetForegroundWindow(ASFW_ANY); return crate::lien::passe(h, &quoi) } }
    let _ = store::ECHO.set((fenetres::ecrit, fenetres::visite)); unsafe { let _ = SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2); } use crate::lien::Commande as Co;
    { let _p = fenetres::Presence::neuve(); match quoi { Co::App(u) => vit(Genre::App, Some(u), vec![]), Co::Lien(u) | Co::Fenetre(Some(u)) => vit(Genre::Premiere, None, vec![Mot::Lien(u)]), _ => vit(Genre::Premiere, None, vec![]) } } fenetres::attend()
}
/// One window, from its creation to its end, on the thread that calls this.
fn vit(genre: Genre, lien: Option<String>, mots: Vec<Mot>) {
    unsafe {
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        let hi: HINSTANCE = GetModuleHandleW(None).unwrap_or_default().into(); let ico = LoadIconW(Some(hi), PCWSTR(1 as _)).unwrap_or_default();
        let st = if ia::ici() { ia::store() } else { Store::open() }; langue::choisit(&st.set.langue); let fond = CreateSolidBrush({ let c = crate::colors::fond(&st.set.ton, st.set.dark).bg; COLORREF((c & 255) << 16 | c & 0xff00 | c >> 16) });
        static CLASSES: std::sync::Once = std::sync::Once::new(); let classe = if ia::ici() { w!("SouffleIA") } else { w!("Souffle") }; CLASSES.call_once(|| { ext::classe(hi, fond); demande::classe(hi); for (n, p, i) in [(classe, proc_ as WNDPROC_, ico), (w!("SouffleVue"), vue_proc as WNDPROC_, HICON::default()), (w!("SouffleVol"), vol_proc as WNDPROC_, HICON::default()), (w!("SouffleCalque"), calque::calque_proc as WNDPROC_, HICON::default())] { RegisterClassExW(&WNDCLASSEXW { cbSize: size_of::<WNDCLASSEXW>() as u32, lpfnWndProc: Some(p), hInstance: hi, hIcon: i, hIconSm: i, hCursor: LoadCursorW(None, IDC_ARROW).unwrap_or_default(), hbrBackground: fond, lpszClassName: n, ..Default::default() }); } });
        let h = CreateWindowExW(WINDOW_EX_STYLE(0), classe, w!("Souffle"), WS_OVERLAPPEDWINDOW | WS_CLIPCHILDREN, CW_USEDEFAULT, CW_USEDEFAULT, 1280, 820, None, None, Some(hi), None).expect("fenêtre");
        HWND_P.set(h.0 as isize); let k = GetDpiForWindow(h) as f32 / 96.0; let _ = SetWindowPos(h, None, 0, 0, (1280.0 * k) as i32, (820.0 * k) as i32, SWP_NOMOVE | SWP_NOZORDER | SWP_FRAMECHANGED);
        let sombre = BOOL::from(st.set.dark); let _ = DwmSetWindowAttribute(h, DWMWA_USE_IMMERSIVE_DARK_MODE, &sombre as *const _ as _, 4);
        let mut pf = PareFeu::default(); pf.regle(&st.set); pf.ia = ia::ici(); for (s, w, d) in fenetres::quarantaine() { pf.isole(&s, w, &d) }
        let app_site = lien.as_deref().filter(|_| genre == Genre::App).and_then(|u| Url::parse(u).ok()).map(|u| parefeu::site(&u)).unwrap_or_default(); let premier = fenetres::seule(h, false); let rendu = fenetres::entre(h, genre, mots);
        let mut a = App { genre, app_site, h, st, pf: Rc::new(RefCell::new(pf)), env: None, demarre: false, repos: 0, edit: HWND::default(), edite: Edite::Non, muet: false, scene: Default::default(), sur: String::new(), appui: String::new(), vise: 0, tire: None, glisse: false, tire_xy: (0.0, 0.0), prise: None, agence: false, bloc_tire: None, bloc_choisi: String::new(), guides: [None; 2], eveil: ["logo", "fenetre", "espaces", "onglets", "cadran", "outils", "nav", "actions", "adresse"].map(|n| (n.to_string(), -15)).into(), calques: Default::default(), defile: 0.0, pdef: 0.0, combien: 150, pan: None, ancre: (0.0, 0.0), choisi: -1, vol: Default::default(), mot: Default::default(), bulle: Default::default(), brume: Default::default(), cadre: Default::default(), trouve: (0, 0), tour: 0, anime: false, inv: Inv::default(), tire_ou: 0, centre: false, montre_act: true, decor: Default::default(), vignettes: Default::default(), groupes: Default::default(), ancree: None, pip: None, coches: Default::default(), oubliees: vec![], copies: vec![], copie_vue: 0, esps: vec![], esp: 0, perso: false, maj: Default::default(), maj_cours: false, maj_lue: String::new(), maj_dite: false, etape: 0, ani: Default::default(), volet_x: std::cell::Cell::new(236.0), tire_o: None, tire_t: None, sources: vec![], cles: Default::default(), secrets: vec![], a_changer: false, filtre: String::new(), apres: String::new(), presse: 0, imp: None, x: Default::default(), images: Default::default(), icos: Default::default(), ong: vec![], act: 0, suivant: 1, fermes: vec![], dls: vec![], volet: true, plein: false, avant: Default::default(), mo: 0, mem: vec![], engage: 0, sale: true, moteur: String::new(), sauve: Instant::now(), cherche: false, bas: 0,
            #[cfg(feature = "essai")] essai: std::env::current_exe().ok().and_then(|p| Some(p.parent()?.join("essai"))).filter(|p| p.is_dir()) };
        let place = a.place_lue(); if premier && !ia::ici() { a.menage(); let _ = std::fs::remove_dir_all(boite().join("maj")); } a.cles = a.st.read::<Vec<String>>("cles.json").unwrap_or_default().into_iter().collect(); a.ani.borrow_mut().on = a.st.set.anim && anime_permis(); a.plus_ouvre(premier); a.session(lien, rendu); a.edit = CreateWindowExW(WINDOW_EX_STYLE(0), w!("EDIT"), None, WS_CHILD | WINDOW_STYLE(0x80), 0, 0, 10, 10, Some(h), None, Some(hi), None).unwrap_or_default(); let edit = a.edit; APP.with(|x| *x.borrow_mut() = Some(a)); if let Some([x, y, l, g, z]) = place { let r = RECT { left: x, top: y, right: x + l, bottom: y + g }; if l > 400 && g > 300 && !MonitorFromRect(&r, MONITOR_DEFAULTTONULL).is_invalid() { let p = WINDOWPLACEMENT { length: size_of::<WINDOWPLACEMENT>() as u32, showCmd: if z == 1 { SW_SHOWMAXIMIZED.0 as u32 } else { SW_SHOWNORMAL.0 as u32 }, rcNormalPosition: r, ..Default::default() }; let _ = SetWindowPlacement(h, &p); } }
        let _ = ShowWindow(h, if place.is_some_and(|p| p[4] == 1) { SW_SHOWMAXIMIZED } else { SW_SHOW }); SetTimer(Some(h), 1, 1000, None);
        envoie(Msg::Taille); if APP.with(|a| a.borrow().as_ref().is_some_and(|a| !interne(&a.ong[a.i(a.act).unwrap_or(0)].url))) { envoie(Msg::Touche("activer")) } envoie(Msg::Courrier); if !premier { let _ = SetForegroundWindow(h); }
        let mut m = MSG::default(); while GetMessageW(&mut m, None, 0, 0).as_bool() {
            if matches!(m.message, WM_KEYDOWN | WM_SYSKEYDOWN) && (m.hwnd == h || m.hwnd == edit) { let v = m.wParam.0 as u16; if m.hwnd == edit && matches!(v, 0x0D | 0x1B | 0x26 | 0x28) { envoie(Msg::Clavier(v)); continue } if let Some(o) = raccourci(v as u32) { envoie(Msg::Touche(o)); continue } }
            let _ = TranslateMessage(&m); DispatchMessageW(&m); }
        APP.with(|x| { let a = x.borrow_mut().take(); if a.as_ref().is_some_and(|a| a.env.is_some()) { fenetres::moteur(false) } drop(a) }); FILE_MSG.with(|f| f.borrow_mut().clear());
    }
}
#[allow(non_camel_case_types)] type WNDPROC_ = unsafe extern "system" fn(HWND, u32, WPARAM, LPARAM) -> LRESULT;
fn sans_moteur(h: HWND, e: &str) { unsafe {
    let t = w(&trp(&format!("Souffle utilise le moteur WebView2 de Windows, qui n’a pas démarré.\n\n{e}\n\nOuvrir la page de Microsoft pour l’installer ?")));
    if MessageBoxW(Some(h), &t, w!("Souffle"), MB_YESNO | MB_ICONWARNING) == IDYES { ShellExecuteW(None, w!("open"), w!("https://developer.microsoft.com/microsoft-edge/webview2/consumer/"), None, None, SW_SHOWNORMAL); }
    let _ = PostMessageW(Some(h), WM_CLOSE, WPARAM(0), LPARAM(0));
} }
/// Prepares Chromium: sandbox and site isolation kept, background work reduced.
fn moteur(h: HWND, ext: bool) -> R<()> { unsafe {
    let o = CoreWebView2EnvironmentOptions::default();
    // Measured on a 4K YouTube video: no preloading, no pages kept in the background. Drawing stays on the graphics card, the only way to hold 120 frames per second in 4K
    let mut args = String::from("--process-per-site --disable-background-networking --disable-domain-reliability --no-pings --disable-features=msWebOOUI,msPdfOOUI,Translate,OptimizationHints,MediaRouter,SpareRendererForSitePerProcess,BackForwardCache,Prerender2 --mse-video-buffer-size-limit-mb=40 --mse-audio-buffer-size-limit-mb=4");
    // Driven by an AI: sites are told, by the standard signal, and the page goes on living behind other windows
    if ia::ici() { args += " --enable-blink-features=AutomationControlled --disable-renderer-backgrounding --disable-background-timer-throttling --disable-backgrounding-occluded-windows" }
    #[cfg(feature = "essai")] if let Some(x) = std::env::current_exe().ok().and_then(|p| std::fs::read_to_string(p.parent()?.join("essai").join("reglages-moteur.txt")).ok()).filter(|x| !x.trim().is_empty()) { args = x.trim().into() }
    if let Some(x) = cfg!(feature = "essai").then(|| std::env::var("SOUFFLE_ARGS").ok()).flatten() { args += " "; args += &x }
    o.set_additional_browser_arguments(args); let (ext, langue) = fenetres::reglage(ext, &langue::du_moteur()); o.set_language(langue); o.set_enable_tracking_prevention(true); o.set_scroll_bar_style(COREWEBVIEW2_SCROLLBAR_STYLE_FLUENT_OVERLAY);
    o.set_are_browser_extensions_enabled(ext); let d = boite().join(if ia::ici() { "Moteur IA" } else { "Moteur" }); let _ = std::fs::create_dir_all(&d); let o: ICoreWebView2EnvironmentOptions = o.into();
    CreateCoreWebView2EnvironmentWithOptions(PCWSTR::null(), &w(&d.to_string_lossy()), &o, &CreateCoreWebView2EnvironmentCompletedHandler::create(Box::new(move |r, e| { match (r, e) { (Ok(()), Some(e)) => envoie(Msg::Moteur(e)), (r, _) => sans_moteur(h, &r.err().map(|e| e.to_string()).unwrap_or_default()) } Ok(()) })))
} }

unsafe extern "system" fn vue_proc(h: HWND, m: u32, a: WPARAM, b: LPARAM) -> LRESULT { unsafe { DefWindowProcW(h, m, a, b) } }
unsafe extern "system" fn proc_(h: HWND, m: u32, wp: WPARAM, lp: LPARAM) -> LRESULT { unsafe { match m {
    MAJ => { envoie(Msg::Maj); LRESULT(0) } LISTES => { envoie(Msg::Plus(plus::Ev::Listes(wp.0 == 1))); LRESULT(0) } TRAD => { envoie(Msg::Plus(plus::Ev::Modeles(wp.0))); LRESULT(0) } MAGASIN => { envoie(Msg::Plus(plus::Ev::Magasin)); LRESULT(0) }
    WM_COPYDATA => match crate::lien::lit(lp) { Some(c) => { envoie(Msg::Commande(c)); LRESULT(1) } None => LRESULT(0) }, COURRIER => { envoie(Msg::Courrier); LRESULT(0) }
    VERIF => { envoie(Msg::Verifie(wp.0)); LRESULT(0) }
    WM_PAINT => { let fait = APP.with(|a| a.try_borrow().ok().and_then(|a| a.as_ref().map(|a| a.peint(h))).is_some()); if !fait { let _ = ValidateRect(Some(h), None); envoie(Msg::Pose) } LRESULT(0) }
    WM_ERASEBKGND => LRESULT(1), WM_NCACTIVATE => DefWindowProcW(h, m, wp, LPARAM(-1)),
    WM_NCHITTEST => { let mut p = POINT { x: (lp.0 & 0xffff) as i16 as i32, y: (lp.0 >> 16 & 0xffff) as i16 as i32 }; let _ = ScreenToClient(h, &mut p); LRESULT(APP.with(|a| a.try_borrow().ok().and_then(|a| a.as_ref().map(|a| a.touche(p))).unwrap_or(HTCLIENT)) as isize) }
    WM_SETCURSOR if (lp.0 & 0xffff) as u32 == HTCLIENT => { let mut p = POINT::default(); let _ = GetCursorPos(&mut p); let _ = ScreenToClient(h, &mut p); let c = APP.with(|a| a.try_borrow().ok().and_then(|a| a.as_ref().map(|a| a.curseur(p)))).unwrap_or(IDC_ARROW); if let Ok(c) = LoadCursorW(None, c) { SetCursor(Some(c)); } LRESULT(1) }
    WM_MOUSEMOVE | WM_LBUTTONDOWN | WM_LBUTTONUP | WM_RBUTTONUP | WM_MBUTTONUP | WM_MOUSELEAVE => { let s = match m { WM_MOUSEMOVE => { let mut t = TRACKMOUSEEVENT { cbSize: size_of::<TRACKMOUSEEVENT>() as u32, dwFlags: TME_LEAVE, hwndTrack: h, dwHoverTime: 0 }; let _ = TrackMouseEvent(&mut t); Sou::Bouge } WM_LBUTTONDOWN => Sou::Bas, WM_LBUTTONUP => Sou::Haut, WM_RBUTTONUP => Sou::Droite, WM_MBUTTONUP => Sou::Milieu, _ => Sou::Sort }; envoie(Msg::Souris(s, (lp.0 & 0xffff) as i16 as i32, (lp.0 >> 16 & 0xffff) as i16 as i32)); LRESULT(0) }
    // Left to the system, a right press on an empty part would never tell of its release
    WM_NCRBUTTONDOWN => LRESULT(0),
    WM_NCRBUTTONUP | WM_MOUSEWHEEL => { let mut p = POINT { x: (lp.0 & 0xffff) as i16 as i32, y: (lp.0 >> 16 & 0xffff) as i16 as i32 }; let _ = ScreenToClient(h, &mut p); envoie(Msg::Souris(if m == WM_MOUSEWHEEL { Sou::Roue((wp.0 >> 16) as u16 as i16 as i32) } else { Sou::Droite }, p.x, p.y)); LRESULT(0) }
    WM_NCLBUTTONDOWN => { envoie(Msg::Touche("ui:ferme")); DefWindowProcW(h, m, wp, lp) }
    WM_ACTIVATE if wp.0 & 0xffff != 0 && wp.0 >> 16 == 0 => { envoie(Msg::Touche("revient")); DefWindowProcW(h, m, wp, lp) }
    WM_ACTIVATE if wp.0 & 0xffff == 0 => { envoie(Msg::Touche("ui:ferme")); DefWindowProcW(h, m, wp, lp) }
    WM_COMMAND => { match (wp.0 >> 16) as u32 { 0x300 => envoie(Msg::Saisi), 0x200 => envoie(Msg::FinSaisie), _ => {} } LRESULT(0) }
    WM_CTLCOLOREDIT => { let (t, b, q) = FOND.get(); let d = HDC(wp.0 as _); let c = |c: u32| COLORREF((c & 255) << 16 | c & 0xff00 | c >> 16 & 255); SetTextColor(d, c(t)); SetBkColor(d, c(b)); LRESULT(q) }
    FILE => { vide(); LRESULT(0) }
    // Full screen: the whole screen, even if the window was maximized. Otherwise the resize borders move outside, invisible, and the page touches the edge
    WM_NCCALCSIZE if wp.0 != 0 => { if GetWindowLongPtrW(h, GWL_STYLE) as u32 & WS_CAPTION.0 != WS_CAPTION.0 { return LRESULT(0) } if !IsZoomed(h).as_bool() { let p = &mut *(lp.0 as *mut NCCALCSIZE_PARAMS); let m = cadre(h); p.rgrc[0].left += m; p.rgrc[0].right -= m; p.rgrc[0].bottom -= m } else { let p = &mut *(lp.0 as *mut NCCALCSIZE_PARAMS); let mut i = MONITORINFO { cbSize: size_of::<MONITORINFO>() as u32, ..Default::default() }; if GetMonitorInfoW(MonitorFromWindow(h, MONITOR_DEFAULTTONEAREST), &mut i).as_bool() { p.rgrc[0] = i.rcWork; p.rgrc[0].bottom -= barre(&i) } } LRESULT(0) }
    WM_SIZE => { envoie(Msg::Taille); LRESULT(0) }
    WM_MOVE => { APP.with(|a| if let Ok(a) = a.try_borrow() { if let Some(a) = a.as_ref() { a.bouge() } }); LRESULT(0) }
    WM_SETFOCUS => { envoie(Msg::Touche("page")); LRESULT(0) }
    WM_GETMINMAXINFO => { let i = &mut *(lp.0 as *mut MINMAXINFO); let k = GetDpiForWindow(h).max(96) as f32 / 96.0; i.ptMinTrackSize = POINT { x: (500.0 * k) as i32, y: (420.0 * k) as i32 }; LRESULT(0) }
    WM_DPICHANGED => { let r = &*(lp.0 as *const RECT); let _ = SetWindowPos(h, None, r.left, r.top, r.right - r.left, r.bottom - r.top, SWP_NOZORDER | SWP_NOACTIVATE); LRESULT(0) }
    WM_MOUSEHWHEEL => { let mut p = POINT { x: (lp.0 & 0xffff) as i16 as i32, y: (lp.0 >> 16 & 0xffff) as i16 as i32 }; let _ = ScreenToClient(h, &mut p); envoie(Msg::Souris(Sou::RoueH((wp.0 >> 16) as u16 as i16 as i32), p.x, p.y)); LRESULT(0) }
    WM_TIMER => { envoie(Msg::Minuterie(wp.0)); LRESULT(0) }
    WM_CLOSE => { envoie(Msg::Fin); LRESULT(0) }
    // Windows is closing: everything is saved before answering, since the program may be stopped right after. If the shutdown was cancelled, nothing happens
    WM_ENDSESSION => { if wp.0 != 0 { fenetres::quitte_tout(); envoie(Msg::Fin); vide() } LRESULT(0) }
    WM_DESTROY => { PostQuitMessage(0); LRESULT(0) }
    _ => DefWindowProcW(h, m, wp, lp),
} } }
/// Thickness of the invisible Windows border, outside the visible part of the window.
fn cadre(h: HWND) -> i32 { unsafe { let d = GetDpiForWindow(h).max(96); GetSystemMetricsForDpi(SM_CXFRAME, d) + GetSystemMetricsForDpi(SM_CXPADDEDBORDER, d) } }
/// Space taken at the bottom by a taskbar that floats without reserving its room; 2 px if it hides, so that it can come back.
fn barre(i: &MONITORINFO) -> i32 { unsafe {
    let mut d = APPBARDATA { cbSize: size_of::<APPBARDATA>() as u32, ..Default::default() }; let masque = SHAppBarMessage(ABM_GETSTATE, &mut d) as u32 & ABS_AUTOHIDE != 0;
    let Ok(t) = FindWindowW(w!("Shell_TrayWnd"), None) else { return 0 }; let mut r = RECT::default(); if GetWindowRect(t, &mut r).is_err() { return 0 } let e = i.rcWork;
    if r.left < e.left - 40 || r.right > e.right + 40 || r.right - r.left < 200 { return 0 } if masque { return if e.bottom == i.rcMonitor.bottom { 2 } else { 0 } }
    let n = e.bottom - r.top; if IsWindowVisible(t).as_bool() && (9..200).contains(&n) && r.bottom >= e.bottom - 40 { n } else { 0 }
} }
/// Processes the queue. A nested call does nothing: the first one will finish the work.
fn vide() { APP.with(|a| { let Ok(mut a) = a.try_borrow_mut() else { return }; let Some(a) = a.as_mut() else { return };
    while let Some(m) = FILE_MSG.with(|f| f.borrow_mut().pop_front()) { a.msg(m) }
    if a.x.e.bulle.is_none() && a.cadre_la() { a.cadre_pose(None) }
    if a.pan.is_none() || a.x.e.clic.as_ref().is_some_and(|c| !c.frais) { a.x.e.clic = None }
    if a.sale { a.sale = false; a.montre() }
}) }

const LIT: &str = "(()=>{let t=0,s=0;try{for(const e of document.querySelectorAll('input,textarea,[contenteditable=\"\"],[contenteditable=true]')){if(e.isContentEditable?e.textContent.trim():!/^(hidden|submit|button|checkbox|radio|search)$/.test(e.type)&&e.value&&e.value!==e.defaultValue){t=1;break}}s=scrollY}catch(e){}return t+' '+s})()";
const LECTURE: &str = include_str!("reader.js");

impl App {
    fn i(&self, id: u64) -> Option<usize> { self.ong.iter().position(|t| t.id == id) }
    fn t(&mut self, id: u64) -> Option<&mut Onglet> { self.ong.iter_mut().find(|t| t.id == id) }
    fn cur(&mut self) -> &mut Onglet { let a = self.act; let i = self.i(a).unwrap_or(0); &mut self.ong[i] }
    fn ajoute(&mut self, url: &str, fil: Option<u64>, prive: bool) -> u64 {
        let id = self.suivant; self.suivant += 1;
        let ico = self.icone(&hote(url));
        let esp = fil.and_then(|f| self.ong.iter().find(|t| t.fil == f)).map_or(self.esp, |t| t.esp); let t = Onglet { vers: String::new(), date: store::now(), esp, id, fil: fil.unwrap_or(id), gen_: 0, url: url.into(), titre: titre_interne(url), ico, veut: false, ep: false, prive, garde: false, ch: false, bk: false, fw: false, son: 0, zoom: 100, vue: None, nait: None, vu: Instant::now(), gele: false, saisi: false, haut: 0.0, rend: None };
        let k = fil.and_then(|f| self.ong.iter().rposition(|t| t.fil == f)).map_or(self.ong.len(), |k| k + 1); self.ong.insert(k, t); self.sale = true; id
    }
    fn session(&mut self, lien: Option<String>, rendu: Option<(Vec<SavedTab>, HashMap<u64, Groupe>)>) {
        if self.genre != Genre::Premiere { self.oubliees = self.st.read("oubliees.json").unwrap_or_default(); self.volet = self.genre == Genre::Autre; let u = lien.unwrap_or_else(|| self.st.set.accueil()); if self.app() && !ia::ici() { self.app_barre(&u) } let id = self.ajoute(&u, None, ia::ici()); self.act = id; return }
        self.esp_lit(); self.oubliees = self.st.read("oubliees.json").unwrap_or_default();
        let v = match rendu { Some((v, g)) => { self.groupes = g; v } None if self.st.set.restore => self.copie_ouvre(), None => vec![] }; if !v.is_empty() { for s in v.into_iter().take(500) { let e = self.esp_valide(s.espace); let id = self.ajoute(&s.url, None, false); self.suivant = self.suivant.max(s.thread + 1); let t = self.t(id).unwrap(); t.fil = s.thread; t.ep = s.pinned; t.esp = e; if s.vu > 0 { t.date = s.vu } if !s.title.is_empty() { t.titre = s.title } } if self.groupes.is_empty() { self.groupes = self.st.read::<HashMap<u64, Groupe>>("groupes.json").unwrap_or_default() } self.groupes.retain(|f, _| self.ong.iter().any(|t| t.fil == *f)) }
        // Threads read back must keep numbers distinct from new pages
        let m = self.ong.iter().map(|t| t.fil.max(t.id)).max().unwrap_or(0); self.suivant = self.suivant.max(m + 1);
        let u = if self.st.set.accueilli { self.st.set.accueil() } else { "neo://bienvenue".into() }; let id = self.ajoute(&u, None, false); self.act = id;
    }
    fn garde_session(&mut self) { let v: Vec<SavedTab> = self.ong.iter().filter(|t| !t.prive && t.url != "neo://accueil" && t.url != "neo://bienvenue" && t.url != "neo://imprimer" && !["about:", "data:", "blob:"].iter().any(|p| t.url.starts_with(p)) && (t.ep || !self.st.set.est_accueil(&t.url))).map(|t| SavedTab { url: t.url.clone(), title: t.titre.clone(), thread: t.fil, pinned: t.ep, espace: t.esp, vu: t.date }).collect(); let g: HashMap<u64, Groupe> = self.groupes.iter().filter(|g| v.iter().any(|t| t.thread == *g.0)).map(|(f, g)| (*f, g.clone())).collect(); self.sauve = Instant::now(); if self.app() { return self.st.flush() } self.seance_ecrit(v, g) }
    /// Writes the session: the pages given here, and those of the other windows.
    fn seance_ecrit(&mut self, v: Vec<SavedTab>, g: HashMap<u64, Groupe>) { let (v, g) = fenetres::seance(self.h, v, g); self.st.write("session.json", &v); self.st.write("groupes.json", &g); if !self.esps.is_empty() && self.genre == Genre::Premiere { self.esp_garde() } self.copie_garde(v, g, false); self.st.flush() }

    fn dire(&mut self, m: &str) { self.note(&format!("message {m}")); self.annonce(m) }
    fn montre(&mut self) {
        let i = self.i(self.act).unwrap_or(0); let t = w(&if self.app() { self.ong[i].titre.clone() } else { format!("{} — Souffle", self.ong[i].titre) }); unsafe { let _ = SetWindowTextW(self.h, &t); } if self.ong[i].ch && !self.anime { self.anime = true; unsafe { SetTimer(Some(self.h), 3, 90, None); } } self.vues(); self.refait(None); self.voile_page(); self.question_montre(); self.maj_montre();
    }
    fn touche(&self, p: POINT) -> u32 { unsafe {
        let r = self.client(); let k = self.k(); let m = (6.0 * k) as i32; if !self.plein && !IsZoomed(self.h).as_bool() { let (g, d, h, b) = (p.x < m, p.x >= r.right - m, p.y < m, p.y >= r.bottom - m); match (h, b, g, d) { (true, _, true, _) => return HTTOPLEFT, (true, _, _, true) => return HTTOPRIGHT, (_, true, true, _) => return HTBOTTOMLEFT, (_, true, _, true) => return HTBOTTOMRIGHT, (true, ..) => return HTTOP, (_, true, ..) => return HTBOTTOM, (_, _, true, _) => return HTLEFT, (.., true) => return HTRIGHT, _ => {} } }
        let (x, y) = (p.x as f32 / k, p.y as f32 / k); let t = self.scene.trou; let i = self.scene.insp; if x >= t[0] && x < t[0] + t[2] && y >= t[1] && y < t[1] + t[3] || i[2] > 0.0 && x >= i[0] && x < i[0] + i[2] && y >= i[1] && y < i[1] + i[3] || App::touche_zone(&self.scene.z, x, y).is_some() || self.bord_volet(x, y) { HTCLIENT } else { HTCAPTION }
    } }
    fn curseur(&self, p: POINT) -> PCWSTR { let k = self.k(); let (x, y) = (p.x as f32 / k, p.y as f32 / k); if self.x.couture || App::touche_zone(&self.scene.z, x, y).is_some_and(|z| z.a == "ui:couture") { return IDC_SIZEWE } if self.glisse || self.bord_volet(x, y) { return if matches!(self.st.set.volet.as_str(), "haut" | "bas") { IDC_SIZENS } else { IDC_SIZEWE } } match App::touche_zone(&self.scene.z, x, y) { Some(z) if z.a == "ui:adresse" => IDC_IBEAM, Some(z) if z.a == "ui:rien" => IDC_ARROW, Some(z) if z.a == "insp\tsaisir" => IDC_IBEAM, Some(z) if z.a == "ui:insp-tire" => if self.scene.insp[1] > self.scene.trou[1] + 1.0 { IDC_SIZENS } else { IDC_SIZEWE }, Some(_) => IDC_HAND, None => IDC_ARROW } }

    // --- Geometry
    fn bouge(&self) { self.calques_pose(); unsafe { for v in self.ong.iter().filter(|t| self.montree(t.id)).filter_map(|t| t.vue.as_ref()) { let _ = v.ctl.NotifyParentWindowPositionChanged(); } } }
    fn client(&self) -> RECT { let mut r = RECT::default(); unsafe { let _ = GetClientRect(self.h, &mut r); } r }
    fn place(&self) {
        if self.plein { if let Some(v) = self.ong.iter().find(|t| t.id == self.act).and_then(|t| t.vue.as_ref()) { let r = self.client(); self.pose(v, [0, 0, r.right, r.bottom], None) } return } let t = self.scene.trou; let k = self.k(); if t[2] <= 0.0 { return }
        // The page takes the whole window, and is cut out around the buttons
        if self.dessous() { if let Some(v) = self.ong.iter().find(|t| t.id == self.act).and_then(|t| t.vue.as_ref()) { let r = self.client(); self.pose(v, [0, 0, r.right, r.bottom], Some((true, true, true))) } return } let px = |r: [f32; 4]| [(r[0] * k).round() as i32, (r[1] * k).round() as i32, (r[2] * k).round() as i32, (r[3] * k).round() as i32]; let (g, u, d) = self.libres();
        if let Some((e, _)) = self.insp_ecran() { self.insp_cale(); if let Some(v) = self.ong.iter().find(|t| t.id == self.act).and_then(|t| t.vue.as_ref()) { self.pose(v, px(e), Some((false, false, false))) } return }
        if let Some((a, b)) = self.paire() { let (ra, rb) = self.moities(t); for (i, r, bord) in [(a, ra, (g, u, false)), (b, rb, (false, u, d))] { if let Some(v) = self.ong.iter().find(|t| t.id == i).and_then(|t| t.vue.as_ref()) { self.pose(v, px(r), Some(bord)) } } return }
        let Some(v) = self.ong.iter().find(|t| t.id == self.act).and_then(|t| t.vue.as_ref()) else { return }; let mut r = px(t); if self.classique() && self.imp.is_none() { return self.pose(v, r, None) } let mut g = g; if self.imp.as_ref().is_some_and(|i| i.tab == self.act) { let d = (imp_l(t[2]) * k) as i32; r[0] += d; r[2] = (r[2] - d).max(40); g = false } self.pose(v, r, Some((g, u, d)))
    }
    /// Puts a page at `r`, in pixels. Its corners are rounded, except on the sides that touch the edge of the window; no corner at all in full screen.
    fn pose(&self, v: &Vue, r: [i32; 4], libre: Option<(bool, bool, bool)>) { unsafe {
        let (l, h) = (r[2].max(1), r[3].max(1)); let _ = SetWindowPos(v.h, Some(HWND_TOP), r[0], r[1], l, h, SWP_NOACTIVATE | SWP_SHOWWINDOW); let _ = v.ctl.SetBounds(RECT { left: 0, top: 0, right: l, bottom: h }); let ray = (24.0 * self.k()) as i32;
        let tout = libre.is_some() && self.dessous(); let g = libre.map(|(g, u, d)| { let z = if tout { CreateRectRgn(0, 0, l, h) } else { CreateRoundRectRgn(if g { -2 * ray } else { 0 }, if u { -2 * ray } else { 0 }, l + 1 + if d { 2 * ray } else { 0 }, h + 1, ray * 2, ray * 2) };
            // Cut out around what spills over the page
            let k = self.k(); for c in &self.scene.creux { let q = |v: f32, o: i32| (v * k).round() as i32 - o; let (x, y, x2, y2) = (q(c[0], r[0]), q(c[1], r[1]), q(c[0] + c[2], r[0]), q(c[1] + c[3], r[1])); if x >= l || y >= h || x2 <= 0 || y2 <= 0 { continue } let e = (y2 - y).min(x2 - x).min((2.0 * c[4] * k) as i32); let n = CreateRoundRectRgn(x, y, x2 + 1, y2 + 1, e, e); let _ = CombineRgn(Some(z), Some(z), Some(n), RGN_DIFF); let _ = DeleteObject(n.into()); } z }); let _ = SetWindowRgn(v.h, g, true);
    } }

    // --- Life of the pages
    fn naitre(&mut self, id: u64) { unsafe {
        let h = self.h; let Some(env) = self.env.clone() else { if let Some(t) = self.t(id) { t.veut = true } if !self.demarre { self.demarre = true; self.note("moteur demande"); let ext = fenetres::reglage(self.st.set.extensions, &langue::du_moteur()).0; self.x.e.moteur = ext; if let Err(e) = moteur(h, ext) { sans_moteur(h, &e.to_string()) } } return }; self.repos = 0; let Some(t) = self.t(id) else { return }; t.veut = false; if t.vue.is_some() || t.nait.is_some() { return }
        let Ok(hv) = CreateWindowExW(WINDOW_EX_STYLE(0), w!("SouffleVue"), None, WS_CHILD | WS_CLIPCHILDREN | WS_CLIPSIBLINGS, 0, 0, 800, 600, Some(h), None, None, None) else { return };
        t.nait = Some(hv); t.gen_ += 1; let g = t.gen_; let prive = t.prive;
        let fin = CreateCoreWebView2ControllerCompletedHandler::create(Box::new(move |r, c| { match (r, c) { (Ok(()), Some(c)) => envoie(Msg::Cree(id, g, c)), (r, _) => envoie(Msg::Rate(id, r.err().map(|e| e.to_string()).unwrap_or_default())) } Ok(()) }));
        let r = (|| { let e: ICoreWebView2Environment10 = env.cast()?; let o = e.CreateCoreWebView2ControllerOptions()?; o.SetProfileName(w!("Souffle"))?; o.SetIsInPrivateModeEnabled(prive)?; e.CreateCoreWebView2ControllerWithOptions(hv, &o, &fin) })();
        if let Err(e) = r { if prive { envoie(Msg::Rate(id, e.to_string())) } else if let Err(e) = env.CreateCoreWebView2Controller(hv, &fin) { envoie(Msg::Rate(id, e.to_string())) } }
    } }
    fn nee(&mut self, id: u64, g: u64, c: ICoreWebView2Controller) { unsafe {
        let (env, pf, set) = (self.env.clone(), self.pf.clone(), self.st.set.clone()); let vis = self.montree(id);
        let Some(t) = self.t(id).filter(|t| t.gen_ == g && t.nait.is_some()) else { let _ = c.Close(); return }; let h = t.nait.take().unwrap();
        let Ok(web) = c.CoreWebView2() else { return };
        t.vue = Some(Vue { ctl: c.clone(), web: web.clone(), h }); t.gele = false;
        if let Err(e) = branche(id, &c, &web, env, pf, &set) { self.note(&format!("branchement incomplet : {e}")) }
        { let p = self.t(id).unwrap().prive; self.plus_nee(id, &web, p) } self.legere_pose(id, &web); self.scripts(id); let zoom = self.zoom_de(id); let t = self.t(id).unwrap(); let _ = c.SetZoomFactor(zoom as f64 / 100.0); let _ = c.SetIsVisible(vis);
        if let Some((a, d)) = t.rend.take() { let _ = a.SetNewWindow(&web); let _ = d.Complete(); } else { let u = t.url.clone(); if !interne(&u) { let _ = web.Navigate(&w(&u)); } else { self.montre_pdf() } }
        if vis { self.place(); let _ = c.MoveFocus(COREWEBVIEW2_MOVE_FOCUS_REASON_PROGRAMMATIC); } self.sale = true;
    } }
    fn scripts(&mut self, id: u64) { let s = self.st.set.clone(); if let Some(t) = self.t(id) { let on = s.scripts && !s.js_off.contains(&hote(if t.vers.is_empty() { &t.url } else { &t.vers })); if let Some(v) = &t.vue { unsafe { if let Ok(x) = v.web.Settings() { let _ = x.SetIsScriptEnabled(on); } } } } }
    fn zoom_de(&mut self, id: u64) -> u32 { let z = self.i(id).and_then(|i| self.st.set.zoom.get(&hote(if self.ong[i].vers.is_empty() { &self.ong[i].url } else { &self.ong[i].vers })).copied()).unwrap_or(1.0); let z = (z * 100.0).round() as u32; if let Some(t) = self.t(id) { t.zoom = z } z }
    /// Opens `u` in page `id`.
    fn va(&mut self, id: u64, u: &str) {
        let u = u.to_string(); if !interne(&u) && !u.starts_with("http") && !u.starts_with("file:") && !u.starts_with("chrome-extension:") { return }
        // The print tab is not an ordinary tab: an address typed here opens next to it, and it closes.
        if self.imp.as_ref().is_some_and(|i| i.tab == id) { let Some((f, p)) = self.t(id).map(|t| (t.fil, t.prive)) else { return }; let n = self.ajoute("neo://accueil", Some(f), p); self.active(n); self.ferme(id); return self.va(n, &u) }
        if let Some(t) = self.imp_ferme(id) { self.ferme(t) } if let Ok(x) = Url::parse(&u) { if !interne(&u) { let e = self.pf.borrow_mut().navigue(&x); if let Err(e) = e { self.dire(&format!("{e} : {}", hote(&u))); return } } }
        let Some(t) = self.t(id) else { return }; t.saisi = false; t.haut = 0.0;
        if interne(&u) { t.url = u; t.titre = titre_interne(&t.url); t.ico = None; t.veut = false; t.ch = false; t.vue = None; t.bk = false; t.fw = false; if let Some(h) = t.nait.take() { unsafe { let _ = DestroyWindow(h); } } self.pf.borrow_mut().oublie(id); self.defile = 0.0; self.combien = 150; self.perso = false; self.filtre.clear(); self.sale = true; return }
        let ic = self.icone(&hote(&u)); let t = self.t(id).unwrap(); t.url = u.clone(); t.titre = hote(&u); t.ico = ic; t.ch = true; self.sale = true;
        if self.i(id).is_some_and(|i| self.ong[i].vue.is_some()) { self.scripts(id); let t = self.t(id).unwrap(); unsafe { let _ = t.vue.as_ref().unwrap().web.Navigate(&w(&u)); } } else { self.naitre(id) }
        if id == self.act { self.focus_page() }
    }
    fn ouvre(&mut self, u: &str, fil: Option<u64>, prive: bool, devant: bool) -> u64 { if self.app() { if ia::ici() { if u.starts_with("http") { let i = self.act; self.va(i, u) } } else if u.starts_with("http") { fenetres::pleine(Mot::Lien(u.into())) } return 0 } let id = self.ajoute(u, fil, prive); if devant { self.active(id) } else if !interne(u) { self.naitre(id) } id }
    fn focus_page(&mut self) { if let Some(v) = &self.cur().vue { unsafe { let _ = v.ctl.MoveFocus(COREWEBVIEW2_MOVE_FOCUS_REASON_PROGRAMMATIC); } } }
    fn active(&mut self, id: u64) {
        let Some(e) = self.i(id).map(|i| self.ong[i].esp) else { return }; if e != self.esp { self.esp_change(e) } if self.plein { self.plein_ecran(false) } let av = self.act; self.act = id; self.montre_act = true; self.sale = true; self.defile = 0.0; self.ancree = None; self.perso = false; self.ferme_pan(); if self.cherche { self.find_stop() } self.ferme_champ();
        if av != id && !self.montree(av) { self.video_part(av); self.quitte(av) } self.video_revient(id);
        self.eveille("onglets", 5); self.eveille("adresse", 5); let t = self.cur(); t.vu = Instant::now(); t.date = store::now(); t.gele = false; let u = t.url.clone();
        if let Some(v) = &t.vue { unsafe { let _ = v.ctl.SetIsVisible(true); if let Ok(x) = v.web.cast::<ICoreWebView2_19>() { let _ = x.SetMemoryUsageTargetLevel(COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_NORMAL); } } self.place(); self.focus_page() } else if !interne(&u) { t.ch = true; self.naitre(id) } else if self.imp.as_ref().is_some_and(|i| i.tab == id) { self.naitre(id) }
    }
    /// Page left: its position and filled fields are noted, then Chromium freezes it.
    fn quitte(&mut self, id: u64) {
        let Some(t) = self.t(id) else { return }; t.vu = Instant::now(); t.date = store::now(); let Some(v) = &t.vue else { return };
        unsafe { let _ = v.web.ExecuteScript(&w(LIT), &ExecuteScriptCompletedHandler::create(Box::new(move |_, r| { envoie(Msg::Quitte(id, r)); Ok(()) }))); let _ = v.ctl.SetIsVisible(false); let _ = ShowWindow(v.h, SW_HIDE); }
    }
    fn gele(&mut self, id: u64) {
        if self.pip == Some(id) || self.montree(id) || self.imp.as_ref().is_some_and(|i| i.src == id) { return } let Some(t) = self.t(id) else { return }; if t.son == 1 || t.ch || t.gele { return } let Some(v) = &t.vue else { return };
        unsafe { if let Ok(x) = v.web.cast::<ICoreWebView2_19>() { let _ = x.SetMemoryUsageTargetLevel(COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_LOW); } if let Ok(x) = v.web.cast::<ICoreWebView2_3>() { let _ = x.TrySuspend(&TrySuspendCompletedHandler::create(Box::new(|_, _| Ok(())))); } } t.gele = true;
    }
    fn decharge(&mut self, id: u64) { if self.pip == Some(id) || self.montree(id) || self.imp.as_ref().is_some_and(|i| i.src == id) { return } self.insp_perd(id); if let Some(t) = self.t(id) { t.vue = None; t.gele = false; t.ch = false; t.bk = false; t.fw = false; t.son = 0; self.sale = true } }
    fn ferme(&mut self, id: u64) {
        let retour = self.imp.as_ref().filter(|i| i.tab == id).map(|i| i.src); if let Some(t) = self.imp_ferme(id) { self.ferme(t) } if let Some(r) = retour { if self.act == id { self.active(r) } }
        let Some(i) = self.i(id) else { return }; let t = self.ong.remove(i); self.plus_perd(id); self.pf.borrow_mut().oublie(id); if let Some(h) = t.nait { unsafe { let _ = DestroyWindow(h); } }
        if !t.prive && !(interne(&t.url)) { self.fermes.push(SavedTab { url: t.url.clone(), title: t.titre.clone(), thread: t.fil, pinned: t.ep, espace: t.esp, vu: t.date }); if self.fermes.len() > 200 { self.fermes.remove(0); } }
        // An app without a page closes; the page that opened a small one comes back
        if self.app() && self.ong.is_empty() { let i = self.ajoute("neo://accueil", None, false); self.act = i; return envoie(Msg::Fin) }
        // The next page is the one beside it in its group, else the nearest, always in the same space
        if self.ong.is_empty() || self.act == id { let meme = |x: &&(usize, &Onglet)| x.1.esp == t.esp; let v: Vec<(usize, &Onglet)> = self.ong.iter().enumerate().collect(); let loin = |k: usize| (k as i64 - i as i64).unsigned_abs() * 2 + (k < i) as u64; let n = v.iter().filter(meme).filter(|x| x.1.fil == t.fil).min_by_key(|x| loin(x.0)).or(v.iter().filter(meme).min_by_key(|x| loin(x.0))).map(|x| x.1.id); let n = match n { Some(n) => n, None => { let u = self.st.set.accueil(); self.ajoute(&u, None, false) } }; self.act = n; self.active(n) }
        self.sale = true;
    }
    /// Real private memory of Souffle and of all engine processes.
    fn pese(&mut self) { unsafe {
        let mut l = vec![(GetCurrentProcessId(), "Souffle".to_string())];
        if let Some(c) = self.env.as_ref().and_then(|e| e.cast::<ICoreWebView2Environment8>().ok()).and_then(|e| e.GetProcessInfos().ok()) { let mut n = 0; let _ = c.Count(&mut n); for i in 0..n { if let Ok(p) = c.GetValueAtIndex(i) { let mut id = 0i32; let mut k = COREWEBVIEW2_PROCESS_KIND::default(); let _ = p.ProcessId(&mut id); let _ = p.Kind(&mut k); l.push((id as u32, match k { COREWEBVIEW2_PROCESS_KIND_BROWSER => "Moteur", COREWEBVIEW2_PROCESS_KIND_RENDERER => "Pages et interface", COREWEBVIEW2_PROCESS_KIND_GPU => "Affichage (GPU)", COREWEBVIEW2_PROCESS_KIND_UTILITY => "Réseau et services", _ => "Autre" }.into())) } } }
        let mut eng = 0u64;
        self.mem = l.into_iter().filter_map(|(id, n)| { let h = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, id).ok()?; let mut c = PROCESS_MEMORY_COUNTERS_EX2::default(); c.cb = size_of::<PROCESS_MEMORY_COUNTERS_EX2>() as u32;
            let mut o = GetProcessMemoryInfo(h, &mut c as *mut _ as _, c.cb).is_ok().then_some(c.PrivateWorkingSetSize as u64); if o.is_none_or(|o| o == 0) { let mut c = PROCESS_MEMORY_COUNTERS_EX::default(); c.cb = size_of::<PROCESS_MEMORY_COUNTERS_EX>() as u32; if GetProcessMemoryInfo(h, &mut c as *mut _ as _, c.cb).is_ok() { o = Some((c.PrivateUsage).min(c.WorkingSetSize) as u64) } }
            { let mut c = PROCESS_MEMORY_COUNTERS_EX::default(); c.cb = size_of::<PROCESS_MEMORY_COUNTERS_EX>() as u32; if GetProcessMemoryInfo(h, &mut c as *mut _ as _, c.cb).is_ok() { eng += c.PrivateUsage as u64 } }
            let _ = CloseHandle(h); Some((n, id, o? >> 20)) }).collect(); self.engage = eng >> 20;
        self.mem.sort_by_key(|x| std::cmp::Reverse(x.2)); self.mo = self.mem.iter().map(|x| x.2).sum();
    } }
    /// No web page open any more: Chromium stops and gives back all its memory.
    fn arret(&mut self) { if self.env.is_none() || self.ong.iter().any(|t| t.vue.is_some() || t.nait.is_some() || t.veut) { self.repos = 0; return } self.repos += 1; if self.repos >= 3 { self.env = None; fenetres::moteur(false); self.repos = 0; self.note("moteur arrete"); self.sale = true } }
    fn barre_bouge(&mut self) { unsafe { if self.plein || !IsZoomed(self.h).as_bool() { return } let mut i = MONITORINFO { cbSize: size_of::<MONITORINFO>() as u32, ..Default::default() }; if !GetMonitorInfoW(MonitorFromWindow(self.h, MONITOR_DEFAULTTONEAREST), &mut i).as_bool() { return } let b = barre(&i); if b != self.bas { self.bas = b; let _ = SetWindowPos(self.h, None, 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE | SWP_FRAMECHANGED); envoie(Msg::Taille) } } }
    fn veille(&mut self) {
        let (lim, max, min) = (self.st.set.ram_limit, self.st.set.live_max as usize, self.st.set.sleep_min.max(1) * 60); let vues: Vec<u64> = self.ong.iter().map(|t| t.id).filter(|i| self.montree(*i)).collect();
        let l: Vec<u64> = self.ong.iter().filter(|t| !vues.contains(&t.id) && t.vue.is_some() && t.vu.elapsed() > Duration::from_secs(2)).map(|t| t.id).collect(); for i in l { self.gele(i) }
        let mut c: Vec<(Instant, u64)> = self.ong.iter().filter(|t| !vues.contains(&t.id) && t.vue.is_some() && !t.garde && !t.saisi && self.pip != Some(t.id) && t.son != 1 && t.rend.is_none() && t.vu.elapsed() > Duration::from_secs(5)).map(|t| (t.vu, t.id)).collect(); c.sort();
        let trop = c.len().saturating_sub(max); for (k, (v, i)) in c.iter().enumerate() { if k < trop || v.elapsed().as_secs() > min * 5 || k == 0 && self.mo > lim { self.decharge(*i) } }
    }

    fn plein_ecran(&mut self, on: bool) { unsafe {
        if on == self.plein { return } self.plein = on; if on { self.ferme_pan(); self.ferme_champ() } let s = GetWindowLongPtrW(self.h, GWL_STYLE) as u32;
        if on { self.avant.length = size_of::<WINDOWPLACEMENT>() as u32; let _ = GetWindowPlacement(self.h, &mut self.avant); let mut i = MONITORINFO { cbSize: size_of::<MONITORINFO>() as u32, ..Default::default() }; let _ = GetMonitorInfoW(MonitorFromWindow(self.h, MONITOR_DEFAULTTONEAREST), &mut i); SetWindowLongPtrW(self.h, GWL_STYLE, (s & !WS_OVERLAPPEDWINDOW.0) as isize); let r = i.rcMonitor; let _ = SetWindowPos(self.h, Some(HWND_TOP), r.left, r.top, r.right - r.left, r.bottom - r.top, SWP_FRAMECHANGED | SWP_NOOWNERZORDER); }
        else { SetWindowLongPtrW(self.h, GWL_STYLE, (s | WS_OVERLAPPEDWINDOW.0) as isize); let _ = SetWindowPlacement(self.h, &self.avant); let _ = SetWindowPos(self.h, None, 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER | SWP_FRAMECHANGED); }
        self.place(); self.calques_pose();
    } }
    fn regle(&mut self) { self.st.save_settings(); self.pf.borrow_mut().regle(&self.st.set); self.teinte(); self.sale = true }
    fn teinte(&self) { unsafe { let d = self.st.set.dark; let b = BOOL::from(d); let _ = DwmSetWindowAttribute(self.h, DWMWA_USE_IMMERSIVE_DARK_MODE, &b as *const _ as _, 4); for t in &self.ong { if let Some(v) = &t.vue { if let Ok(p) = v.web.cast::<ICoreWebView2_13>().and_then(|x| x.Profile()) { let _ = p.SetPreferredColorScheme(if d { COREWEBVIEW2_PREFERRED_COLOR_SCHEME_DARK } else { COREWEBVIEW2_PREFERRED_COLOR_SCHEME_LIGHT }); } } } } }
    fn find(&mut self, q: &str) { unsafe {
        let id = self.act; let Some(env) = self.env.clone() else { return }; let Some(v) = &self.cur().vue else { return }; let r = (|| -> R<()> {
            let f = v.web.cast::<ICoreWebView2_28>()?.Find()?; if q.is_empty() { return f.Stop() } let o = env.cast::<ICoreWebView2Environment15>()?.CreateFindOptions()?; o.SetFindTerm(&w(q))?; o.SetSuppressDefaultFindDialog(true)?; o.SetShouldHighlightAllMatches(true)?;
            f.Start(&o, &FindStartCompletedHandler::create(Box::new(move |_| { envoie(Msg::Trouve(id)); Ok(()) })))
        })(); self.cherche = true; if r.is_err() { let j = serde_json::to_string(q).unwrap_or_default(); let _ = self.cur().vue.as_ref().unwrap().web.ExecuteScript(&w(&format!("window.find({j},false,false,true)")), None); }
    } }
    fn find_pas(&mut self, av: bool) { unsafe { if let Some(f) = self.cur().vue.as_ref().and_then(|v| v.web.cast::<ICoreWebView2_28>().ok()).and_then(|x| x.Find().ok()) { let _ = if av { f.FindNext() } else { f.FindPrevious() }; } } envoie(Msg::Trouve(self.act)) }
    fn find_stop(&mut self) { self.cherche = false; self.trouve = (0, 0); if self.edite == Edite::Cherche { self.ferme_champ() } for t in &self.ong { if let Some(f) = t.vue.as_ref().and_then(|v| v.web.cast::<ICoreWebView2_28>().ok()).and_then(|x| unsafe { x.Find().ok() }) { unsafe { let _ = f.Stop(); } } } self.focus_page() }

    fn suggere(&mut self, q: &str) {
        let q0 = q.trim(); let plat = |s: &str| s.to_lowercase().replace(['é', 'è', 'ê'], "e").replace('à', "a"); let qf = plat(q0); let mots: Vec<&str> = qf.split_whitespace().collect(); let bon = |s: &str| { let s = plat(s); mots.iter().all(|m| s.contains(m)) };
        let url = adresse(q0).is_some(); let e = |a: String, t: &str, m: &str, ic: ui::Ic| ui::Ent { a, t: t.into(), m: m.into(), ic }; let mut v = vec![e(format!("aller\t{q0}"), &brut(q0), if url { "Ouvrir" } else { "Rechercher" }, ui::Ic::N(if url { "globe" } else { "loupe" }))];
        for t in self.ong.iter().filter(|t| t.id != self.act && (bon(&t.titre) || bon(&hote(&t.url)))).take(3) { v.push(e(format!("go\t{}", t.id), &ui::titre_vu(t), if t.vue.is_some() { "Page ouverte" } else { "Page déchargée" }, self.signe_de(t))) }
        if !url { for c in ORDRES.iter().filter(|c| bon(&tr(c.1)) || bon(c.1)).take(3) { v.push(e(c.0.into(), c.1, "Commande", ui::Ic::N("menu"))) } }
        for b in self.st.marks.iter().filter(|b| bon(&b.title) || bon(&b.url)).take(3) { v.push(e(format!("nav\t{}", b.url), &brut(&b.title), "Favori", self.signe_url(&b.url))) }
        for h in self.st.hist.iter().rev().filter(|b| bon(&b.title) || bon(&b.url)).take(4) { if !v.iter().any(|x| x.a.ends_with(&h.url)) { v.push(e(format!("nav\t{}", h.url), &brut(&h.title), &hote(&h.url), self.signe_url(&h.url))) } }
        self.choisi = 0; self.ouvre_pan(Pan::Liste(v), 0.0, 0.0);
    }
    fn page_interne(&mut self, u: &str) { if ia::ici() { return } if self.app() { if u != "neo://telechargements" { return fenetres::pleine(Mot::Interne(u.into())) } let id = match self.ong.iter().find(|t| t.url == u) { Some(t) => t.id, None => self.ajoute(u, None, false) }; return self.active(id) } if let Some(t) = self.ong.iter().find(|t| t.url == u && t.esp == self.esp) { let id = t.id; return self.active(id) } if interne(&self.cur().url) { let id = self.act; self.va(id, u) } else { self.ouvre(u, None, false, true); } }

    /// Order from the interface or a shortcut: "name" or "name\targument".
    fn ordre(&mut self, m: &str) {
        let (o, a) = m.split_once('\t').unwrap_or((m, "")); let id = self.act; let n = a.parse::<u64>().unwrap_or(0); let h = self.h; self.sale = true;
        let web = self.cur().vue.as_ref().map(|v| v.web.clone()); if self.app() { if self.app_refuse(o) { return } if matches!(o, "new" | "private") { return fenetres::pleine(Mot::Ordre(m.into())) } } else if self.genre == Genre::Autre && o.starts_with("espace") { return self.dire("Les espaces sont dans la première fenêtre") }
        match o {
            "fenetre" => fenetres::recoit(crate::lien::Commande::Fenetre(if a.is_empty() { None } else { crate::lien::recu(a) })), "app" => { let u = if a.is_empty() { self.cur().url.clone() } else { a.into() }; match crate::lien::commande(&[format!("--app={u}")]) { c @ crate::lien::Commande::App(_) if !self.cur().prive => fenetres::recoit(c), _ => self.dire("Ouvre d’abord un site web") } } "app-menu" => self.app_menu(), "ia" => self.ia_repond(a), "ia-vu" => self.ia_repond("vu"), "ia-faite" => self.ia_repond("faite"), "ia-config" => self.ia_config(), "souffle" => fenetres::pleine(Mot::Lien(a.into())),
            "activer" => self.active(id), "ui:ferme" => { if !matches!(self.pan, Some(Pan::Question | Pan::Maj)) { self.ferme_pan() } self.sans_info() }
            "aller" | "aller-nouveau" => { let u = adresse(a).unwrap_or_else(|| self.st.set.search_url(a)); if o == "aller" { self.va(id, &u) } else { self.ouvre(&u, None, false, true); } }
            "nav" => self.va(id, a), "ouvrir" => { let f = self.cur().fil; self.ouvre(a, Some(f), false, false); }
            "go" => self.active(n), "fermer" => self.ferme(n), "close-tab" => self.ferme(id), "page" => { self.focus_page() }
            "new" => { let u = self.st.set.accueil(); self.ouvre(&u, None, false, true); if interne(&u) { self.champ() } } "private" => { self.ouvre("neo://accueil", None, true, true); self.champ() }
            "reopen" => if let Some(s) = self.fermes.pop() { self.ouvre(&s.url, Some(s.thread), false, true); }
            "epingle" | "pin" => { let i = if n > 0 { n } else { id }; if let Some(t) = self.t(i) { t.ep = !t.ep } } "garde" | "keep" => { let i = if n > 0 { n } else { id }; if let Some(t) = self.t(i) { t.garde = !t.garde; let m = if t.garde { "Cette page ne sera jamais déchargée" } else { "Cette page peut de nouveau être déchargée" }; self.dire(m) } }
            "double" | "dup" => { let i = if n > 0 { n } else { id }; if let Some(t) = self.t(i) { let (u, f, p) = (t.url.clone(), t.fil, t.prive); self.ouvre(&u, Some(f), p, true); } }
            "decharger" => if n == id { self.dire("La page affichée ne peut pas être déchargée") } else { self.decharge(n) }, "sleep-all" => { let l: Vec<u64> = self.ong.iter().map(|t| t.id).collect(); for i in l { self.decharge(i) } self.dire("Pages déchargées") }
            "autres" | "close-others" => { self.copie_avant(); let g = if n > 0 { n } else { id }; let l: Vec<u64> = self.ong.iter().filter(|t| t.id != g && !t.ep && t.esp == self.esp).map(|t| t.id).collect(); self.active(g); for i in l { self.ferme(i) } } "fil" => if let Some(f) = self.t(n).map(|t| t.fil) { let l: Vec<u64> = self.ong.iter().filter(|t| t.fil == f).map(|t| t.id).collect(); for i in l { self.ferme(i) } }
            "muet" => if let Some(t) = self.t(n) { if let Some(x) = t.vue.as_ref().and_then(|v| v.web.cast::<ICoreWebView2_8>().ok()) { let c = t.son != 2; unsafe { let _ = x.SetIsMuted(c); } t.son = if c { 2 } else { 1 } } }
            "suite" | "avant" => { let v: Vec<u64> = self.ong.iter().filter(|t| t.esp == self.esp).map(|t| t.id).collect(); let l = v.len(); if l > 0 { let i = v.iter().position(|i| *i == id).unwrap_or(0); self.active(v[if o == "suite" { (i + 1) % l } else { (i + l - 1) % l }]) } }
            "home" => { let u = self.st.set.accueil(); self.va(id, &u) } "back" => if let Some(x) = web { unsafe { let _ = x.GoBack(); } }, "fwd" => if let Some(x) = web { unsafe { let _ = x.GoForward(); } }
            "reload" => if let Some(x) = web { unsafe { if self.cur().ch { let _ = x.Stop(); self.cur().ch = false } else { let _ = x.Reload(); } } }
            "address" => self.champ(), "find-open" => if web.is_some() { self.trouve = (0, 0); self.cherche = true; self.ouvre_champ(Edite::Cherche, "") }, "find" => self.find(a), "find-next" => self.find_pas(true), "find-prev" => self.find_pas(false), "find-stop" => self.find_stop(),
            "print" => if web.is_some() { self.imprime_ouvre() } else { self.dire("Ouvre une page web pour l’imprimer") }, "save" => if let Some(x) = web.and_then(|x| x.cast::<ICoreWebView2_25>().ok()) { unsafe { let _ = x.ShowSaveAsUI(None); } }, "dev" => self.insp_bascule(), "dev-vise" => self.insp_ouvre(0, Some(inspecteur::But::Souris)), "insp" => self.insp_ordre(a),
            "reader" => if let Some(x) = web { unsafe { let _ = x.ExecuteScript(&w(&LECTURE.replace("__SOMBRE__", if self.st.set.dark { "true" } else { "false" })), None); } }
            "shot" => if web.is_none() { self.dire("Ouvre une page web pour en faire une capture") } else { let f = store::download_dir().join(format!("Souffle {}.png", store::now())); self.capture(&f); self.dire(&format!("Capture enregistrée : {}", f.display())) }
            "zoom+" | "zoom-" | "zoom0" => { let k = hote(&self.cur().url); let z = self.cur().zoom; const P: [u32; 15] = [25, 33, 50, 67, 75, 80, 90, 100, 110, 125, 150, 175, 200, 300, 400]; let z = match o { "zoom+" => P.iter().copied().find(|p| *p > z).unwrap_or(400), "zoom-" => P.iter().rev().copied().find(|p| *p < z).unwrap_or(25), _ => 100 }; if !k.is_empty() { if z == 100 { self.st.set.zoom.remove(&k); } else { self.st.set.zoom.insert(k, z as f32 / 100.0); } self.st.save_settings() } let t = self.cur(); t.zoom = z; if let Some(v) = &t.vue { unsafe { let _ = v.ctl.SetZoomFactor(z as f64 / 100.0); } } }
            "plier" => { let p = self.plie(n); self.groupes.entry(n).or_default().ouvert = Some(p); self.montre_act = !p || self.montre_act } "groupes" => match a { "plier" | "deplier" => { let l: Vec<u64> = self.ong.iter().filter(|t| t.esp == self.esp).map(|t| t.fil).collect(); for f in l { self.groupes.entry(f).or_default().ouvert = Some(a == "deplier") } self.montre_act = true }
                // One group per site. Pinned pages and groups you named do not move
                _ => { let esp = self.esp; let mut v: HashMap<String, u64> = HashMap::new(); let nommes: Vec<u64> = self.groupes.iter().filter(|g| !g.1.nom.is_empty()).map(|g| *g.0).collect(); for t in self.ong.iter_mut().filter(|t| t.esp == esp && !t.ep && !interne(&t.url) && !nommes.contains(&t.fil)) { let h = hote(&t.url).trim_start_matches("www.").to_string(); if v.values().any(|f| *f == t.fil) && !v.contains_key(&h) { t.fil = self.suivant; self.suivant += 1 } t.fil = *v.entry(h).or_insert(t.fil) } let mut rang: Vec<u64> = vec![]; for t in &self.ong { if !rang.contains(&t.fil) { rang.push(t.fil) } } self.ong.sort_by_key(|t| rang.iter().position(|f| *f == t.fil)); rang.retain(|f| self.ong.iter().any(|t| t.fil == *f && t.esp == esp)); for f in rang { self.groupes.entry(f).or_default().ouvert = Some(false) } self.montre_act = true } },
            "dissocier" => { self.groupes.remove(&n); for t in self.ong.iter_mut().filter(|t| t.fil == n) { t.fil = self.suivant; self.suivant += 1 } } "fermer-groupe" => { self.copie_avant(); let l: Vec<u64> = self.ong.iter().filter(|t| t.fil == n && !t.ep).map(|t| t.id).collect(); for i in l { self.ferme(i) } }
            "groupe-nom" => { let t = self.groupes.get(&n).map(|g| g.nom.clone()).unwrap_or_default(); self.invite(Inv::Groupe(n), &t) }
            "groupe-couleurs" => { let (bg, d) = (ui::haute(&self.st.set).bg, self.st.set.dark); let ici = self.groupes.get(&n).map_or(0, |g| g.teinte); let mut l = vec![ui::ent(&format!("groupe-teinte\t{n}:0"), "Aucune", if ici == 0 { "Choisi" } else { "" }, "stop")]; for (i, c) in colors::GROUPES.iter().enumerate() { let i = i as u8 + 1; let mut e = ui::ent(&format!("groupe-teinte\t{n}:{i}"), c.0, if ici == i { "Choisi" } else { "" }, ""); e.ic = ui::Ic::C(colors::groupe(i, bg, d).unwrap_or(c.1)); l.push(e) } let (x, y) = self.ancre; self.ouvre_pan(Pan::Liste(l), x, y) }
            "groupe-teinte" => if let Some((f, c)) = a.split_once(':') { if let (Ok(f), Ok(c)) = (f.parse::<u64>(), c.parse::<u8>()) { self.groupes.entry(f).or_default().teinte = c } }
            "groupe-veille" => { let l: Vec<u64> = self.ong.iter().filter(|t| t.fil == n && !t.garde).map(|t| t.id).collect(); let av = l.iter().filter(|i| self.ong.iter().any(|t| t.id == **i && t.vue.is_some())).count(); for i in l { self.decharge(i) } let k = av - self.ong.iter().filter(|t| t.fil == n && !t.garde && t.vue.is_some()).count(); self.dire(&match k { 0 => "Ce groupe est déjà en veille".to_string(), 1 => "1 page déchargée".to_string(), k => format!("{k} pages déchargées") }) }
            "espaces" | "espace" | "espace-neuf" | "espace-nom" | "espace-retirer" | "espace-suite" | "espace-avant" | "envoyer" => self.esp_ordre(o, a),
            "ambiance" => self.ambiance(a), "maj" => self.maj_cherche(true), "maj-installer" => self.maj_installe(false), "maj-go" => self.maj_installe(true), "maj-tard" => self.maj_plus_tard(), "maj-neuf" => if let crate::maj::Etat::Dispo(v) = &self.maj { let u = format!("https://github.com/{}/releases/tag/v{}", crate::maj::DEPOT, v.nom); self.ouvre(&u, None, false, true); }, "boutons" => self.page_interne("neo://boutons"), "outil" => { let v = &mut self.st.set.outils; if let Some(i) = v.iter().position(|x| x == a) { v.remove(i); } else if v.len() < 12 { v.push(a.into()) } else { self.dire("Douze boutons au plus") } self.st.save_settings() } "outils-defaut" => { self.st.set.outils = store::outils_defaut(); self.st.save_settings() }
            "etape" => if a == "fin" { self.st.set.accueilli = true; self.st.save_settings(); let u = self.st.set.accueil(); self.va(id, &u) } else { self.etape = (n as usize).min(5); self.defile = 0.0; if self.etape == 4 { self.cherche_sources() } } "bienvenue" => { self.etape = 0; self.page_interne("neo://bienvenue") }
            "perso" => { self.perso = !self.perso; self.sale = true } "tuile-plus" => self.invite(Inv::TuileUrl, ""), "tuile" => { let t = self.st.marks.get(n as usize).map(|m| m.title.clone()).unwrap_or_default(); self.invite(Inv::TuileNom(n as usize), &t) } "titre" => { let t = self.st.set.acc_titre.clone(); self.invite(Inv::Titre, &t) }
            "importer" => { self.cherche_sources(); self.page_interne("neo://importer") } "motsdepasse" => { self.lit_coffre(); self.page_interne("neo://motsdepasse") } "import" => if let Some((q, i)) = a.split_once(':') { self.reprend(q, i.parse().unwrap_or(999)) }, "fav-importer" => self.favoris_fichier(false), "fav-exporter" => self.favoris_fichier(true),
            "mdp-importer" => self.mdp_importe(), "mdp-exporter" => self.verifie("exporte".into()), "mdp-copier" => self.verifie(format!("copie:{n}")), "mdp-retirer" => self.mdp_retire(n as usize), "mdp-vider" => self.mdp_vide(), "mdp-chercher" => { let f = self.filtre.clone(); self.invite(Inv::Filtre, &f) } "remplir" => self.remplit(n as usize),
            "imp" => self.imp_regle(a), "imp-pages" => { let p = self.imp.as_ref().map(|i| i.pages.clone()).unwrap_or_default(); self.invite(Inv::Pages, &p) } "imp-go" => self.imprime(), "imp-systeme" => if let Some(x) = self.source_web() { unsafe { let _ = x.cast::<ICoreWebView2_16>().and_then(|x| x.ShowPrintUI(COREWEBVIEW2_PRINT_DIALOG_KIND_SYSTEM)); } }
            "star" => { let t = self.cur(); let (u, n) = (t.url.clone(), t.titre.clone()); if u.starts_with("http") { if self.st.is_marked(&u) { self.st.marks.retain(|b| b.url != u) } else { self.st.marks.push(Bookmark { url: u, title: n, dossier: String::new() }) } self.st.save_marks() } }
            "js-site" => { let k = hote(&self.cur().url); if !k.is_empty() && self.st.set.scripts { let l = &mut self.st.set.js_off; if l.contains(&k) { l.retain(|x| *x != k) } else { l.push(k.clone()) } let on = !l.contains(&k); self.st.save_settings(); self.scripts(id); if let Some(x) = web { unsafe { let _ = x.Reload(); } } self.dire(&format!("JavaScript {} sur {k}", if on { "autorisé" } else { "bloqué" })) } else if !k.is_empty() { self.dire("JavaScript est coupé partout dans les réglages") } }
            "memoire" => { self.pese(); self.page_interne("neo://memoire") } "shield" => self.page_interne("neo://parefeu"), "settings" => self.page_interne("neo://reglages"), "history" => self.page_interne("neo://historique"), "downloads" => self.page_interne("neo://telechargements"), "bookmarks" => self.page_interne("neo://favoris"),
            "revient" => self.revient(), "side" if self.classique() => { let d = if self.classique_v() { "classique" } else { "classique-v" }; self.dispose_choisit(d) } "side" => self.volet = !self.volet, "fullscreen" => if web.is_some() { let p = !self.plein; self.plein_ecran(p) }, "agencer" if self.classique() => self.dire("Ici la barre est fixe : choisis un autre style de disposition pour déplacer les éléments"), "agencer" => self.agence_bascule(), "blocs-remet" => self.blocs_remet(), "blocs-centre" => self.bloc_centre(a), "blocs-seuls" => self.blocs_seuls(), "echap" => if self.agence { self.agence_bascule() } else if self.plein { self.plein_ecran(false) }
            "taille" => { let mut p = a.split('\t').filter_map(|v| v.parse::<f32>().ok()); if let (Some(l), Some(v)) = (p.next(), p.next()) { self.st.set.volet_l = l.clamp(ui::VOLET, 460.0); self.st.set.volet_h = v.clamp(56.0, 260.0); self.st.save_settings() } }
            "dark" => { self.st.set.dark = !self.st.set.dark; self.regle() } "cut" => { let c = self.st.set.pare_feu != "coupe"; self.st.set.pare_feu = if c { "coupe" } else { "normal" }.into(); self.regle(); self.dire(if c { "Réseau coupé" } else { "Réseau rétabli" }) }
            "set-home" => { let u = self.cur().url.clone(); self.st.set.home = u; self.regle(); self.dire("Page d’accueil enregistrée") } "accueil-autre" => { let u = self.st.set.home.clone(); self.invite(Inv::Accueil, if u.starts_with("http") { &u } else { "" }) } "accueil-defaut" => { self.st.set.home = "neo://accueil".into(); self.regle() }
            "copy-url" => { let u = self.cur().url.clone(); copie(h, &u); self.dire("Adresse copiée") }
            "bascule" => { let s = &mut self.st.set; match a { "sombre" => s.dark ^= true, "reprise" => s.restore ^= true, "ia" => s.ia ^= true, "video" => s.video_auto ^= true, "video-legere" => s.video_legere ^= true, "pause" => s.pause ^= true, "doublons" => s.doublons ^= true, "vue" => s.vue ^= true, "bloqueur" => s.adblock ^= true, "scripts" => s.scripts ^= true, "images" => s.images ^= true, "historique" => s.keep_history ^= true, "effacer" => s.wipe ^= true, "motsdepasse" => s.retenir ^= true, "listes" => s.listes ^= true, "acc-logo" => s.acc_logo ^= true, "acc-favoris" => s.acc_favoris ^= true, "anim" => s.anim ^= true, "maj-auto" => s.maj_auto ^= true, "acc-recherche" => s.acc_recherche ^= true, "acc-cadran" => s.acc_cadran ^= true, "acc-reprendre" => s.acc_reprendre ^= true, "acc-etat" => s.acc_etat ^= true, "acc-recents" => s.acc_recents ^= true, _ => {} } self.regle(); if a == "video-legere" { self.video_legere() } if a == "scripts" { let l: Vec<u64> = self.ong.iter().map(|t| t.id).collect(); for i in l { self.scripts(i) } } }
            "choix" => { let (k, v) = a.split_once(':').unwrap_or((a, "")); let s = &mut self.st.set; match k { "oubli" => s.oubli_jours = v.parse().unwrap_or(0), "disposition" => return self.dispose_choisit(v), "volet" if s.disposition.starts_with("classique") => { let d = if matches!(v, "haut" | "bas") { "classique" } else { "classique-v" }; return self.dispose_choisit(d) } "file" if s.disposition.starts_with("classique") => {} "ong-style" if s.disposition.starts_with("classique") && !v.is_empty() => { let d = if s.volet == "haut" { "bandeau" } else { "colonne" }; return self.dispose_choisit(d) } "volet" => { if !s.disposition.is_empty() { s.disposition.clear(); s.blocs.clear(); s.blocs_seuls = false } for b in ["onglets", "logo", "fenetre", "cadran", "outils", "espaces"] { s.blocs.remove(b); } s.volet = v.into(); self.volet = true; self.pdef = 0.0; self.montre_act = true } "ong-style" => { s.ong_style = v.into(); if !v.is_empty() { s.rangs = false } self.x.dispo_vue.clear(); self.pdef = 0.0; self.montre_act = true } "ong-taille" => { s.ong_taille = v.into(); self.x.dispo_vue.clear(); self.montre_act = true } "ong-titres" => { s.ong_titres = v.into(); self.pdef = 0.0; self.montre_act = true } "ong-large" => { s.ong_large = v.into(); self.montre_act = true } "file" => { s.rangs = v == "rangs"; if s.rangs { s.ong_style.clear() } self.pdef = 0.0; self.montre_act = true } "cadran" => s.cadran = v.into(), "cache" => s.cache = v.into(), "vides" => { s.vides = v.into(); self.x.bords_vus = None } "accent" => { s.accent = v.into(); s.ambiance.clear() } "ton" => { s.ton = v.into(); s.ambiance.clear() } "langue" => { s.langue = v.into(); langue::choisit(v); self.montre_act = true } "fond" => s.acc_fond = v.into(), "tuiles" => s.acc_tuiles = v.into(), "moteur" => s.engine = v.into(), "accueil" => s.home = v.into(), "ram" => s.ram_limit = v.parse().unwrap_or(800), "live" => s.live_max = v.parse().unwrap_or(3), "parefeu" => s.pare_feu = v.into(), _ => {} } self.regle() }
            "oublier" => { self.st.oublie(a); } "vider-historique" => { self.st.clear_history(); let _ = std::fs::remove_dir_all(self.st.dir.join("icones")); self.icos.borrow_mut().clear(); self.dire("Historique effacé") } "vider-donnees" => { self.efface(); self.dire("Cookies, stockage et cache effacés") }
            "q" => self.question_repond(a), "cote" => self.cote(a), "video" => self.video_ordre(), "onglets" | "oubliees" | "doublons" | "copies" | "copie-reprendre" | "vue-tri" | "coche" | "coche-tout" | "coche-rien" | "vue-fermer" | "vue-veille" | "vue-grouper" | "vue-envoyer" | "oubli-rouvrir" | "oubli-retirer" | "oubli-vider" => self.rangement(o, a), "sauver" => self.verifie("sauve".into()), "restaurer" => self.restaure_choisit(), "mdp-generer" => self.mdp_genere(), "mdp-a-changer" => self.a_changer ^= true, "couleur" => self.couleur_libre(a == "ton"), "defaut" => self.defaut_choisit(), "listes" => self.listes_cherche(true), "traduire" => self.traduit(a), "trad-vider" => self.trad_vide(), "droits" => self.page_interne("neo://droits"), "extensions" => self.page_interne("neo://extensions"),
            "droit" => { let mut p = a.splitn(3, ':'); if let (Some(v), Some(q), Some(s)) = (p.next(), p.next(), p.next()) { let (q, s) = (q.to_string(), s.to_string()); self.droit_pose(&s, &q, match v { "oui" => Some(true), "non" => Some(false), _ => None }); self.dire("Pris en compte au prochain chargement de la page") } } "droit-tout" => { let l = &mut self.st.set.droits_non; if l.iter().any(|x| x == a) { l.retain(|x| x != a) } else { l.push(a.into()) } self.st.save_settings() } "mdp-permis" => { self.st.set.mdp_jamais.retain(|x| x != a); self.st.save_settings() }
            "ext-activer" | "ext-ajouter" | "ext-basculer" | "ext-retirer" | "ext-ouvrir" | "ext-clic" | "ext-liste" | "ext-prendre" | "ext-magasin" | "ext-maj" | "ext-accepter" | "ext-epingler" => self.ext_ordre(o, a), "clic" | "clic-inspecte" | "clic-lien" | "clic-cherche" => self.clic_ordre(o, a), "fav-ranger" | "fav-dans" | "fav-neuf" | "fav-trier" | "dos-nom" | "dos-plier" | "dos-retirer" | "monter" => self.fav_ordre(o, a), "retirer" => { if (n as usize) < self.st.marks.len() { self.st.marks.remove(n as usize); self.st.save_marks() } }
            "dossier" => if let Some(d) = self.dls.iter().rev().nth(n as usize) { let a = w(&format!("/select,\"{}\"", d.chemin.replace('"', ""))); unsafe { ShellExecuteW(None, w!("open"), w!("explorer.exe"), &a, None, SW_SHOWNORMAL); } }
            "pf-ok" | "pf-non" | "pf-oubli" => { let k = a.to_string(); let s = &mut self.st.set; s.allow.retain(|x| *x != k); s.block.retain(|x| *x != k); if o == "pf-ok" { s.allow.push(k.clone()) } else if o == "pf-non" { s.block.push(k.clone()) } self.libere(&k); self.regle(); } "pf-vider" => { self.pf.borrow_mut().journal.clear(); }
            "http-ok" => { self.pf.borrow_mut().http_ok.insert(hote(a)); self.va(id, a) }
            "win-min" => unsafe { let _ = ShowWindow(h, SW_MINIMIZE); }, "win-max" => unsafe { let _ = ShowWindow(h, if IsZoomed(h).as_bool() { SW_RESTORE } else { SW_MAXIMIZE }); }, "win-close" => envoie(Msg::Fin), "quit" => { fenetres::quitte_tout(); envoie(Msg::Fin) } _ => {}
        }
    }
    /// Is this group folded right now?
    pub fn plie(&self, f: u64) -> bool { !self.groupes.get(&f).and_then(|g| g.ouvert).unwrap_or_else(|| self.ong.iter().any(|t| t.fil == f && t.id == self.act)) }
    fn ambiance(&mut self, a: &str) { let s = &mut self.st.set; if a == "saisons" { s.ambiance = if s.ambiance == "saisons" { "" } else { "saisons" }.into(); if !self.saisons_suit() { self.regle() } } else if let Some(v) = colors::AMBIANCES.iter().find(|v| v.0 == a) { (s.ton, s.accent) = (v.2.into(), v.3.into()); s.ambiance.clear(); self.regle() } }
    /// Colors follow the time of year when asked to. True if they have just changed.
    fn saisons_suit(&mut self) -> bool { let s = &mut self.st.set; if s.ambiance != "saisons" { return false } let (_, _, _, jo, mo, _) = heure(); let v = &colors::AMBIANCES[paysage::saison(mo, jo)]; if s.ton == v.2 && s.accent == v.3 { return false } (s.ton, s.accent) = (v.2.into(), v.3.into()); self.regle(); true }
    fn champ(&mut self) { if self.app() { return } if self.plein { self.plein_ecran(false) } self.ferme_pan(); let u = self.cur().url.clone(); self.centre = u == "neo://accueil" && self.st.set.acc_recherche && !self.cur().prive && !self.perso; if self.centre { self.defile = 0.0 } self.ouvre_champ(Edite::Adresse, if interne(&u) { "" } else { &u }) }
    fn capture(&mut self, f: &std::path::Path) { if let Some(v) = &self.cur().vue { image(&v.web, f) } }
    fn efface(&mut self) { if self.env.is_none() && fenetres::moteur_la() { return fenetres::dit(self.h, Mot::Efface) } if self.env.is_none() { let _ = std::fs::remove_dir_all(boite().join("Moteur")); return } unsafe { let x = self.ong.iter().filter(|t| !t.prive).find_map(|t| t.vue.as_ref()).map(|v| v.web.clone()); if let Some(p) = x.and_then(|x| x.cast::<ICoreWebView2_13>().ok()).and_then(|x| x.Profile().ok()).and_then(|p| p.cast::<ICoreWebView2Profile2>().ok()) { let _ = p.ClearBrowsingDataAll(&ClearBrowsingDataCompletedHandler::create(Box::new(|_| Ok(())))); } } }

    fn msg(&mut self, m: Msg) { match m {
        Msg::Souris(s, x, y) => { let k = self.k(); self.souris(s, x as f32 / k, y as f32 / k) } Msg::Vol(s, x, y) => self.souris_vol(s, x, y), Msg::Clavier(v) => self.clavier(v), Msg::Minuterie(n) => self.minuterie(n), Msg::Pose => self.sale = true, Msg::Verifie(c) => self.verifiee(c), Msg::Maj => self.maj_reponse(), Msg::Plus(e) => self.plus(e), Msg::Courrier => { self.courrier(); self.ia_tic() } Msg::Ia(d, r) => self.ia_dit(d, r), Msg::Commande(c) => fenetres::recoit(c), Msg::Apercu(n, ok) => self.apercu_pret(n, ok),
        Msg::Debut(i, _) | Msg::Adresse(i) | Msg::Titre(i) | Msg::Hist(i) | Msg::Icone(i) | Msg::Fini(i, ..) if self.imp.as_ref().is_some_and(|x| x.tab == i) => {}
        Msg::Saisi => if !self.muet { let q = self.saisi(); match self.edite { Edite::Cherche => { self.trouve = (0, 0); self.find(&q) } Edite::Adresse => if q.trim().is_empty() || q == self.cur().url { self.ferme_pan() } else { self.suggere(&q) }, _ => {} } }
        Msg::FinSaisie => if self.edite == Edite::Adresse { self.ferme_champ() } else if self.edite == Edite::Invite && self.inv != Inv::TuileUrl && unsafe { GetFocus() } != self.edit { self.quitte_champ() },
        Msg::Touche(k) => self.ordre(k), Msg::Dire(s) => self.dire(&s),
        Msg::Moteur(e) => { self.moteur = unsafe { lis!(|p: &mut PWSTR| e.BrowserVersionString(p)) }; self.note(&format!("moteur {}", self.moteur)); if self.env.replace(e).is_none() { fenetres::moteur(true) } self.demarre = false; self.repos = 0; let l: Vec<u64> = self.ong.iter().filter(|t| t.veut).map(|t| t.id).collect(); for i in l { self.naitre(i) } }
        Msg::Cree(i, g, c) => self.nee(i, g, c), Msg::Rate(i, e) => { if let Some(t) = self.t(i) { t.nait = None; t.ch = false } self.sale = true; self.dire(&format!("La page n’a pas pu s’ouvrir : {e}")) }
        Msg::Debut(i, u) => { if let Some(t) = self.t(i) { t.ch = true; t.vers = u.clone() } self.note(&format!("va {u}")); self.insp_page(i, &u); self.debride(i); self.bords_debut(i, &u); let z = if self.x.insp.as_ref().is_some_and(|x| x.tab == i && x.ecran.is_some()) { 100 } else { self.zoom_de(i) }; self.scripts(i); if let Some(v) = self.t(i).and_then(|t| t.vue.as_ref()) { unsafe { let _ = v.ctl.SetZoomFactor(z as f64 / 100.0); } } self.sale = true }
        // The address shown is always that of the document on screen. A page that starts going elsewhere without arriving keeps its own; an empty document written by another page does not keep the name of a real site
        Msg::Adresse(i) => { let Some(t) = self.t(i) else { return }; let Some(v) = &t.vue else { return }; let u = unsafe { lis!(|p: &mut PWSTR| v.web.Source(p)) }; if u.is_empty() || u == "about:blank" && t.vers != "about:blank" && !t.url.starts_with("about:") { return } if t.vers == u { t.vers.clear() } if t.url == u { return } let ch = hote(&t.url) != hote(&u); t.url = u.clone(); if ch { t.titre = hote(&u) } self.plus_oublie(i, ch); if ch { let ic = self.icone(&hote(&u)); if let Some(t) = self.t(i) { t.ico = ic } envoie(Msg::Titre(i)) } self.sale = true }
        Msg::Titre(i) => { if let Some(t) = self.t(i) { if let Some(v) = &t.vue { let n = unsafe { lis!(|p: &mut PWSTR| v.web.DocumentTitle(p)) }; if !n.is_empty() { t.titre = n.chars().take(300).collect() } } let (u, n, p) = (t.url.clone(), t.titre.clone(), t.prive); if !p { if let Some(h) = self.st.hist.iter_mut().rev().take(20).find(|h| h.url == u) { h.title = n } } } self.sale = true }
        Msg::Hist(i) => { if let Some(t) = self.t(i) { if let Some(v) = &t.vue { t.bk = unsafe { oui!(|b: &mut BOOL| v.web.CanGoBack(b)) }; t.fw = unsafe { oui!(|b: &mut BOOL| v.web.CanGoForward(b)) } } } self.sale = true }
        Msg::Fini(i, ok, e) => { self.note(&format!("fini ok={ok} erreur={e}")); self.a_ranger(i); self.insp_fini(i); self.bords_fini(i); self.bords_lit(); if let Some(t) = self.t(i) { t.ch = false; let vers = std::mem::take(&mut t.vers); let (u, n, p, y) = (if ok || vers.is_empty() { t.url.clone() } else { vers }, t.titre.clone(), t.prive, t.haut);
                if ok && y > 0.0 { t.haut = 0.0; if let Some(v) = &t.vue { unsafe { let _ = v.web.ExecuteScript(&w(&format!("setTimeout(()=>scrollTo(0,{y}),80)")), None); } } } if ok && !p { self.st.visit(&u, &n) }
                // HTTPS tried by default but missing: ask before going unencrypted
                if !ok && matches!(COREWEBVIEW2_WEB_ERROR_STATUS(e), COREWEBVIEW2_WEB_ERROR_STATUS_CANNOT_CONNECT | COREWEBVIEW2_WEB_ERROR_STATUS_TIMEOUT | COREWEBVIEW2_WEB_ERROR_STATUS_CONNECTION_ABORTED | COREWEBVIEW2_WEB_ERROR_STATUS_CONNECTION_RESET) && self.pf.borrow_mut().http_ok.remove(&format!("essai:{}", hote(&u))) { let u = u.replacen("https://", "http://", 1); let q: String = url::form_urlencoded::byte_serialize(u.as_bytes()).collect(); self.va(i, &format!("neo://nonchiffre?u={}", q.replace('+', "%20"))) } } self.sale = true }
        Msg::Icone(i) => if let Some(v) = self.t(i).and_then(|t| t.vue.as_ref()) { if let Ok(x) = v.web.cast::<ICoreWebView2_15>() { unsafe { let _ = x.GetFavicon(COREWEBVIEW2_FAVICON_IMAGE_FORMAT_PNG, &GetFaviconCompletedHandler::create(Box::new(move |_, s| { if let Some(b) = s.and_then(|s| flux(&s, 60_000)).filter(|b| b.starts_with(b"\x89PNG")) { envoie(Msg::IconeLue(i, b)) } Ok(()) }))); } } }
        Msg::IconeLue(i, d) => { if self.app() && self.ong.first().is_some_and(|t| t.id == i) && self.app_ailleurs().is_none() { self.app_icone(&d) } if let Some(m) = crate::peint::png(&d) { let m = Rc::new(crate::peint::reduit(&m, 42)); if let Some(t) = self.t(i) { t.ico = Some(m); let (h, p) = (hote(&t.url), t.prive); if !p { self.garde_icone(&h, &d) } } } self.sale = true }
        Msg::Son(i) => { if let Some(t) = self.t(i) { if let Some(x) = t.vue.as_ref().and_then(|v| v.web.cast::<ICoreWebView2_8>().ok()) { let (j, m) = unsafe { (oui!(|b: &mut BOOL| x.IsDocumentPlayingAudio(b)), oui!(|b: &mut BOOL| x.IsMuted(b))) }; t.son = if !j { 0 } else if m { 2 } else { 1 }; if j { t.gele = false } t.vu = Instant::now() } } self.sale = true }
        Msg::Plein(i) => if self.montree(i) { self.act = i; let p = self.cur().vue.as_ref().is_some_and(|v| unsafe { oui!(|b: &mut BOOL| v.web.ContainsFullScreenElement(b)) }); let av = self.plein; self.plein_ecran(p); if p && !av { let h = hote(&self.cur().url); self.dire(&format!("{h} est en plein écran. Échap pour en sortir")) } }
        Msg::Mort(i) => { self.note("processus de page arrêté"); if self.montree(i) { self.act = i; let u = self.cur().url.clone(); let t = self.cur(); t.vue = None; t.ch = false; t.titre = format!("{} (interrompue)", hote(&u)); self.insp_perd(i); self.dire("Cette page s’est arrêtée. Recharge-la pour la rouvrir."); self.naitre(i) } else { self.decharge(i) } self.sale = true }
        Msg::Ferme(i) => self.ferme(i),
        Msg::Nouvelle(i, a, d, devant) => { let (f, p) = match self.t(i) { Some(t) => (t.fil, t.prive), None => { unsafe { let _ = d.Complete(); } return } }; let u = unsafe { lis!(|p: &mut PWSTR| a.Uri(p)) };
            // From an app: a sign-in window, or the same site, stays here; an ordinary link goes to Souffle
            if self.app() { let petite = unsafe { a.WindowFeatures().is_ok_and(|x| oui!(|b: &mut BOOL| x.HasSize(b)) || oui!(|b: &mut BOOL| x.HasPosition(b))) }; if ia::ici() && !petite && u.starts_with("http") { unsafe { let _ = d.Complete(); } return self.va(i, &u) } let ici = Url::parse(&u).is_ok_and(|x| parefeu::site(&x) == self.app_site); if !petite && !ici && u.starts_with("http") { unsafe { let _ = d.Complete(); } return fenetres::pleine(Mot::Lien(u)) } }
            let id = self.ajoute(&u, Some(f), p); { let t = self.t(id).unwrap(); t.rend = Some((a, d)); t.url = "about:blank".into(); t.titre = hote(&u); t.vers = u } if devant { self.active(id) } else { self.naitre(id) } }
        Msg::Chiffre(i, u) => { self.pf.borrow_mut().http_ok.insert(format!("essai:{}", hote(&u))); self.va(i, &u) }
        Msg::Quitte(i, r) => if let Some(t) = self.t(i) { let r = r.trim_matches('"'); let mut p = r.split(' '); t.saisi = p.next() == Some("1"); t.haut = p.next().and_then(|v| v.parse().ok()).unwrap_or(0.0) },
        Msg::Charge(op) if ia::ici() => { unsafe { let _ = op.Cancel(); } self.dire("Téléchargement refusé : une IA pilote cette fenêtre") }
        Msg::Charge(op) => { let c = unsafe { lis!(|p: &mut PWSTR| op.ResultFilePath(p)) }; let nom = c.rsplit('\\').next().unwrap_or("").to_string(); self.note(&format!("telechargement {nom}")); self.dls.push(Dl { op, nom, chemin: c }); }
        Msg::Trouve(i) => if let Some(f) = self.t(i).and_then(|t| t.vue.as_ref()).and_then(|v| v.web.cast::<ICoreWebView2_28>().ok()).and_then(|x| unsafe { x.Find().ok() }) { let (mut k, mut n) = (0, 0); unsafe { let _ = f.ActiveMatchIndex(&mut k); let _ = f.MatchCount(&mut n); } self.trouve = if n > 0 { (k, n) } else { (-1, 0) }; self.sale = true }
        Msg::Taille => { if self.plein { self.place() } self.montre_act = true; self.ferme_pan(); self.sale = true }
        Msg::Fin => self.fin(),
    } }
    fn tic(&mut self) {
        thread_local! { static N: std::cell::Cell<u32> = const { std::cell::Cell::new(0) }; } let n = N.get() + 1; N.set(n);
        // Shortly after startup, then every five minutes
        if n % if cfg!(feature = "essai") { 20 } else { 300 } == 8 && self.st.set.maj_auto && fenetres::mene(self.h, true) && self.st.set.accueilli && self.st.set.pare_feu != "coupe" { self.maj_cherche(false) }
        if n % 300 == 3 { self.saisons_suit(); }
        if !self.eveil.is_empty() { unsafe { SetTimer(Some(self.h), 10, 200, None); } } self.absence_tic(); self.range_tic(); self.bords_tic(); self.video_tic(n); self.oubli_tic(n); self.plus_tic(n); if n % 2 == 0 { self.barre_bouge() }
        // Home page visible: the clock and blocks follow, once a minute
        thread_local! { static M: std::cell::Cell<u16> = const { std::cell::Cell::new(99) }; } self.ani.borrow_mut().on = self.st.set.anim && anime_permis(); let m = heure().1; if M.replace(m) != m { if self.cur().url == "neo://accueil" { let t = self.scene.trou; self.refait(Some(t)) } if matches!(self.st.set.cadran.as_str(), "heure" | "date") { let r = self.scene.ram; self.refait(Some(r)) } }
        if n % 3 == 0 { let m = self.mo; self.pese(); if m != self.mo { let r = self.scene.ram; self.refait(Some(r)); if self.cur().url == "neo://memoire" { self.sale = true } } self.veille(); self.arret(); if self.cur().url == "neo://telechargements" { self.sale = true } }
        if self.sauve.elapsed() > Duration::from_secs(30) { self.garde_session() }
        #[cfg(feature = "essai")] self.essaie();
    }
    fn fin(&mut self) { if ia::ici() { self.ia_ferme() } let seule = fenetres::seule(self.h, false); self.plus_ferme(); if seule && !ia::ici() { self.menage() } if self.plein { self.plein_ecran(false) } self.place_garde(); if self.st.set.wipe && (seule || fenetres::quitte()) { self.st.clear_history(); self.efface(); self.copies_efface() } // One window among others is closed: its pages can be opened again from the first one. The last one, or all at once: they come back at the next start
        let garde = !self.app() && (self.genre == Genre::Premiere || fenetres::quitte() || fenetres::seule(self.h, true)); if garde || self.app() { self.garde_session() } else { let v = self.ong.iter().filter(|t| !t.prive && t.url.starts_with("http")).map(|t| SavedTab { url: t.url.clone(), title: t.titre.clone(), thread: t.id, pinned: false, espace: 0, vu: t.date }).collect(); fenetres::dit(self.h, Mot::Fermees(v)); self.seance_ecrit(vec![], HashMap::new()) }
        if self.x.listes_pose > 0 { self.x.listes_pose = 0; fenetres::dit(self.h, Mot::Listes) } fenetres::sort(self.h, garde); self.ong.clear(); unsafe { let _ = DestroyWindow(self.h); } let u = "neo://accueil"; self.ajoute(u, None, false); }
    #[cfg(not(feature = "essai"))] fn note(&self, _: &str) {}
    #[cfg(feature = "essai")] fn note(&self, s: &str) { use std::io::Write; if let Some(d) = &self.essai { if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(d.join("journal.txt")) { let _ = writeln!(f, "{} {s}", store::now()); } } }
    /// Trials: "essai/ordres.txt" holds interface orders, a "capture name" or "js code".
    #[cfg(feature = "essai")] fn essaie(&mut self) {
        let Some(d) = self.essai.clone() else { return }; let f = d.join(match fenetres::rang(self.h) { 0 => "ordres.txt".into(), n => format!("ordres{n}.txt") }); let Ok(s) = std::fs::read_to_string(&f) else { return }; if s.trim().is_empty() { return } let _ = std::fs::write(&f, "");
        for l in s.lines().map(str::trim).filter(|l| !l.is_empty()) { self.note(&format!("> {l}")); let (o, a) = l.split_once(' ').unwrap_or((l, "")); let nom: String = a.chars().filter(|c| c.is_alphanumeric()).collect(); match o {
            "capture" => self.capture(&d.join(format!("{nom}.png"))), "ext-vieillit" => self.ext_vieillit(a == "moins"), "bulle-js" => self.bulle_js(a), "bulle" => self.bulle_photo(&d.join(format!("{nom}.png"))), "interface" => self.photo(&d.join(format!("{nom}.png"))),
            "survol" | "clic" => { let v: Vec<f32> = a.split(' ').filter_map(|v| v.parse().ok()).collect(); if v.len() == 2 { self.souris(Sou::Bouge, v[0], v[1]); if o == "clic" { self.souris(Sou::Bas, v[0], v[1]); self.souris(Sou::Haut, v[0], v[1]) } } } "agit" => self.agit(&a.replacen(' ', "\t", 1)), "tape" => { self.champ(); unsafe { let _ = SetWindowTextW(self.edit, &w(a)); } self.suggere(a) }
            // "taille 800 600 panel": logical size of the window, then of the panel
            "taille" => { let v: Vec<f32> = a.split(' ').filter_map(|v| v.parse().ok()).collect(); if v.len() >= 2 { let k = self.k(); if let Some(x) = v.get(2) { if matches!(self.st.set.volet.as_str(), "haut" | "bas") { self.st.set.volet_h = *x } else { self.st.set.volet_l = *x } } unsafe { let _ = SetWindowPos(self.h, None, 0, 0, (v[0] * k) as i32, (v[1] * k) as i32, SWP_NOMOVE | SWP_NOZORDER); } self.refait(None) } }
            "page-clic" => { let v: Vec<f64> = a.split(' ').filter_map(|v| v.parse().ok()).collect(); if let (Some(x), 2) = (self.cur().vue.as_ref(), v.len()) { for t in ["mouseMoved", "mousePressed", "mouseReleased"] { plus::cdp(&x.web, "Input.dispatchMouseEvent", serde_json::json!({ "type": t, "x": v[0], "y": v[1], "button": "left", "clickCount": 1 }), Box::new(|_| {})) } } }
            "point" => { let v: Vec<i32> = a.split(' ').filter_map(|v| v.parse().ok()).collect(); if v.len() == 2 { self.insp_ouvre(0, Some(inspecteur::But::Point(v[0], v[1]))) } }
            "roue" => { let v: Vec<f32> = a.split(' ').filter_map(|v| v.parse().ok()).collect(); if v.len() == 3 { self.souris(Sou::Roue(v[2] as i32), v[0], v[1]) } }
            "glisse" => { let v: Vec<f32> = a.split(' ').filter_map(|v| v.parse().ok()).collect(); if v.len() == 4 { self.souris(Sou::Bas, v[0], v[1]); self.souris(Sou::Bouge, v[2], v[3]); self.souris(Sou::Haut, v[2], v[3]) } }
            "tient" => { let v: Vec<f32> = a.split(' ').filter_map(|v| v.parse().ok()).collect(); if v.len() == 4 { self.souris(Sou::Bas, v[0], v[1]); self.souris(Sou::Bouge, v[2], v[3]); self.souris(Sou::Bouge, v[2], v[3]) } }
            "lache" => { let v: Vec<f32> = a.split(' ').filter_map(|v| v.parse().ok()).collect(); if v.len() == 2 { self.souris(Sou::Bouge, v[0], v[1]); self.souris(Sou::Haut, v[0], v[1]) } }
            "roueh" => { let v: Vec<f32> = a.split(' ').filter_map(|v| v.parse().ok()).collect(); if v.len() == 3 { self.souris(Sou::RoueH(v[2] as i32), v[0], v[1]) } }
            "ecrit" => { unsafe { let _ = SetWindowTextW(self.edit, &w(a)); } self.clavier(0x0D) }
            "geste" => if let Some(v) = self.cur().vue.as_ref() { plus::cdp(&v.web, "Runtime.evaluate", serde_json::json!({ "expression": a, "userGesture": true }), Box::new(|_| {})) },
            "js" => { let x = self.cur().vue.as_ref().map(|v| v.web.clone()); let d = d.clone(); if let Some(x) = x { unsafe { let _ = x.ExecuteScript(&w(a), &ExecuteScriptCompletedHandler::create(Box::new(move |_, r| { use std::io::Write; if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(d.join("journal.txt")) { let _ = writeln!(f, "= {}", r.chars().take(3000).collect::<String>()); } Ok(()) }))); } } }
            "cdp" => if let Some(v) = self.cur().vue.as_ref() { let (m, j) = a.split_once(' ').unwrap_or((a, "{}")); let d = d.clone(); plus::cdp(&v.web, m, serde_json::from_str(j).unwrap_or_default(), Box::new(move |v| { use std::io::Write; if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(d.join("journal.txt")) { let _ = writeln!(f, "= {}", v.map_or("refus".into(), |v| v.to_string()).chars().take(1500).collect::<String>()); } })) }, "creux" => self.note(&format!("creux {:?} {:?}", self.scene.trou, self.scene.creux)), "main" => self.x.main = true, "fige" => { self.x.main = true; self.fige() } "defige" => self.defige(), "couverte" => { let c = self.couverte(); self.note(&format!("couverte {c}")) } "palier" => { let id = self.act; self.palier(id, a.parse().unwrap_or(1)) }
            "cible" => if let Some(x) = self.cur().vue.as_ref().and_then(|v| v.web.cast::<ICoreWebView2_19>().ok()) { unsafe { let _ = x.SetMemoryUsageTargetLevel(if a == "basse" { COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_LOW } else { COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_NORMAL }); } }
            // Restarts this same program, to compare engine settings
            "relance" => { if let Ok(p) = std::env::current_exe() { let _ = std::process::Command::new(p).env("SOUFFLE_ATTEND", "1").spawn(); } envoie(Msg::Fin) }
            "barre" => unsafe { let mut i = MONITORINFO { cbSize: size_of::<MONITORINFO>() as u32, ..Default::default() }; let _ = GetMonitorInfoW(MonitorFromWindow(self.h, MONITOR_DEFAULTTONEAREST), &mut i); let mut r = RECT::default(); if let Ok(t) = FindWindowW(w!("Shell_TrayWnd"), None) { let _ = GetWindowRect(t, &mut r); } let mut d = APPBARDATA { cbSize: size_of::<APPBARDATA>() as u32, ..Default::default() }; let e = SHAppBarMessage(ABM_GETSTATE, &mut d); self.note(&format!("ecran {:?} travail {:?} barre {:?} etat {e} visible {} marge {}", i.rcMonitor, i.rcWork, r, IsWindowVisible(FindWindowW(w!("Shell_TrayWnd"), None).unwrap_or_default()).as_bool(), barre(&i))) },
            "etat" => { self.pese(); let v: Vec<String> = self.ong.iter().map(|t| format!("{}{} son{} {} {:.60}", t.id, if t.id == self.act { "*" } else { "" }, t.son, if t.vue.is_none() { "dechargee" } else if t.gele { "gelee" } else { "vive" }, t.url)).collect(); self.note(&format!("memoire {} Mo, engagee {} Mo {:?}\n  {}", self.mo, self.engage, self.mem, v.join("\n  "))) }
            _ => self.ordre(&l.replacen(' ', "\t", 1)) } }
    }
}

fn titre_interne(u: &str) -> String { match u.trim_start_matches("neo://").split(['?', '/']).next().unwrap_or("") { "accueil" => "Accueil".into(), "bienvenue" => "Bienvenue".into(), "boutons" => "Boutons du volet".into(), "reglages" => "Réglages".into(), "historique" => "Historique".into(), "favoris" => "Favoris".into(), "telechargements" => "Téléchargements".into(), "memoire" => "Mémoire".into(), "parefeu" => "Pare-feu".into(), "importer" => "Reprendre un navigateur".into(), "motsdepasse" => "Mots de passe".into(), "imprimer" => "Imprimer".into(), "nonchiffre" => "Connexion non chiffrée".into(), "droits" => "Autorisations des sites".into(), "extensions" => "Extensions".into(), "onglets" => "Vue d’ensemble".into(), "oubliees" => "Pages rangées".into(), "copies" => "Copies de tes onglets".into(), _ => hote(u) } }
fn copie(h: HWND, s: &str) { unsafe { let v: Vec<u16> = s.encode_utf16().chain([0]).collect(); if OpenClipboard(Some(h)).is_err() { return } let _ = EmptyClipboard(); if let Ok(m) = GlobalAlloc(GMEM_MOVEABLE, v.len() * 2) { let p = GlobalLock(m) as *mut u16; if !p.is_null() { std::ptr::copy_nonoverlapping(v.as_ptr(), p, v.len()); let _ = GlobalUnlock(m); let _ = SetClipboardData(13, Some(HANDLE(m.0))); } } let _ = CloseClipboard(); } }
fn flux(s: &IStream, max: usize) -> Option<Vec<u8>> { let mut v = vec![]; let mut b = [0u8; 8192]; loop { let mut n = 0u32; if unsafe { s.Read(b.as_mut_ptr() as _, b.len() as u32, Some(&mut n)) }.is_err() || n == 0 { break } v.extend_from_slice(&b[..n as usize]); if v.len() > max { return None } } Some(v) }
fn image(x: &ICoreWebView2, f: &std::path::Path) { unsafe { if let Ok(s) = SHCreateStreamOnFileEx(&w(&f.to_string_lossy()), (STGM_CREATE | STGM_WRITE).0, 0x80, true, None) { let g = s.clone(); let _ = x.CapturePreview(COREWEBVIEW2_CAPTURE_PREVIEW_IMAGE_FORMAT_PNG, &s, &CapturePreviewCompletedHandler::create(Box::new(move |_| { let _ = g.Commit(STGC_DEFAULT); Ok(()) }))); } } }

fn raccourci(k: u32) -> Option<&'static str> { let bas = |v: VIRTUAL_KEY| unsafe { GetKeyState(v.0 as i32) } < 0; let (ctrl, maj, alt) = (bas(VK_CONTROL), bas(VK_SHIFT), bas(VK_MENU)); Some(match (ctrl, maj, alt, k) { (true, false, false, 0x54) => "new", (true, true, false, 0x4E) => "private", (true, false, false, 0x4E) => "fenetre", (true, true, false, 0x45) => "cote", (true, false, false, 0x57 | 0x73) => "close-tab", (true, true, false, 0x54) => "reopen", (true, false, false, 9) => "suite", (true, true, false, 9) => "avant", (true, false, false, 0x4C) | (false, false, false, 0x75) => "address", (true, false, false, 0x46) => "find-open", (true, false, false, 0x44) => "star", (true, false, false, 0x48) => "history", (true, false, false, 0x4A) => "downloads", (true, true, false, 0x4F) => "bookmarks", (true, false, false, 0x53) => "save", (true, false, false, 0x50) => "print", (true, _, false, 0xBB | 0x6B) => "zoom+", (true, _, false, 0xBD | 0x6D) => "zoom-", (true, _, false, 0x30 | 0x60) => "zoom0", (false, false, false, 0x74) | (true, false, false, 0x52) => "reload", (false, false, false, 0x77) => "reader", (false, false, false, 0x78) => "side", (false, false, false, 0x7A) => "fullscreen", (false, false, false, 0x7B) | (true, true, false, 0x49) => "dev", (true, true, false, 0x43) => "dev-vise", (true, true, false, 0x59) => "video", (true, true, false, 0x41) => "onglets", (true, false, true, 0x27) => "espace-suite", (true, false, true, 0x25) => "espace-avant", (false, false, true, 0x25) => "back", (false, false, true, 0x27) => "fwd", (false, false, true, 0x24) => "home", (false, false, false, 0x1B) => "echap", _ => return None }) }
/// Shortcuts, wherever the focus is.
fn touches(c: &ICoreWebView2Controller) -> R<()> { unsafe { let mut j = 0i64; c.add_AcceleratorKeyPressed(&AcceleratorKeyPressedEventHandler::create(Box::new(|_, a| {
    let Some(a) = a else { return Ok(()) }; let (mut g, mut k) = (COREWEBVIEW2_KEY_EVENT_KIND::default(), 0u32); a.KeyEventKind(&mut g)?; a.VirtualKey(&mut k)?; if g != COREWEBVIEW2_KEY_EVENT_KIND_KEY_DOWN && g != COREWEBVIEW2_KEY_EVENT_KIND_SYSTEM_KEY_DOWN { return Ok(()) }
    let Some(o) = raccourci(k) else { return Ok(()) }; if o == "echap" { envoie(Msg::Touche(o)); return Ok(()) }
    a.SetHandled(true)?; envoie(Msg::Touche(o)); Ok(())
})), &mut j) } }

fn genre_de(k: COREWEBVIEW2_WEB_RESOURCE_CONTEXT) -> u16 { use crate::listes::genre::*; match k { COREWEBVIEW2_WEB_RESOURCE_CONTEXT_DOCUMENT => CADRE, COREWEBVIEW2_WEB_RESOURCE_CONTEXT_IMAGE => IMAGE, COREWEBVIEW2_WEB_RESOURCE_CONTEXT_STYLESHEET => STYLE, COREWEBVIEW2_WEB_RESOURCE_CONTEXT_SCRIPT => SCRIPT, COREWEBVIEW2_WEB_RESOURCE_CONTEXT_MEDIA => MEDIA, COREWEBVIEW2_WEB_RESOURCE_CONTEXT_FONT => POLICE, COREWEBVIEW2_WEB_RESOURCE_CONTEXT_XML_HTTP_REQUEST | COREWEBVIEW2_WEB_RESOURCE_CONTEXT_FETCH => XHR, COREWEBVIEW2_WEB_RESOURCE_CONTEXT_WEBSOCKET => SOCKET, COREWEBVIEW2_WEB_RESOURCE_CONTEXT_PING => PING, _ => AUTRE } }
/// Connects a new page to the firewall, the security settings and the message queue.
fn branche(id: u64, c: &ICoreWebView2Controller, web: &ICoreWebView2, env: Option<ICoreWebView2Environment>, pf: Rc<RefCell<PareFeu>>, set: &Settings) -> R<()> { unsafe {
    let mut j = 0i64; let s = web.Settings()?;
    // A page never talks to Souffle: no messages, no host objects
    s.SetIsWebMessageEnabled(false)?; s.SetAreHostObjectsAllowed(false)?; s.SetIsStatusBarEnabled(true)?;
    if let Ok(s) = s.cast::<ICoreWebView2Settings4>() { let _ = s.SetIsPasswordAutosaveEnabled(false); let _ = s.SetIsGeneralAutofillEnabled(false); } if let Ok(s) = s.cast::<ICoreWebView2Settings8>() { let _ = s.SetIsReputationCheckingRequired(true); }
    if let Ok(p) = web.cast::<ICoreWebView2_13>().and_then(|x| x.Profile()) { let _ = p.SetPreferredColorScheme(if set.dark { COREWEBVIEW2_PREFERRED_COLOR_SCHEME_DARK } else { COREWEBVIEW2_PREFERRED_COLOR_SCHEME_LIGHT }); if let Ok(p) = p.cast::<ICoreWebView2Profile3>() { let _ = p.SetPreferredTrackingPreventionLevel(COREWEBVIEW2_TRACKING_PREVENTION_LEVEL_BALANCED); } }
    // Firewall: every request, including those of Workers
    let tout = w!("*"); if web.cast::<ICoreWebView2_22>().and_then(|x| x.AddWebResourceRequestedFilterWithRequestSourceKinds(tout, COREWEBVIEW2_WEB_RESOURCE_CONTEXT_ALL, COREWEBVIEW2_WEB_RESOURCE_REQUEST_SOURCE_KINDS_ALL)).is_err() { web.AddWebResourceRequestedFilter(tout, COREWEBVIEW2_WEB_RESOURCE_CONTEXT_ALL)?; }
    let f = pf.clone(); web.add_WebResourceRequested(&WebResourceRequestedEventHandler::create(Box::new(move |_, a| { let Some(a) = a else { return Ok(()) }; let r = a.Request()?; let u = lis!(|p: &mut PWSTR| r.Uri(p)); let mut k = COREWEBVIEW2_WEB_RESOURCE_CONTEXT::default(); let _ = a.ResourceContext(&mut k);
        if f.borrow_mut().demande(id, &u, genre_de(k)).is_err() { if let Some(e) = &env { let r = e.CreateWebResourceResponse(None, 403, w!("Bloque par Souffle"), w!("Access-Control-Allow-Origin: *"))?; a.SetResponse(&r)?; } } Ok(()) })), &mut j)?;
    let f = pf.clone(); web.add_NavigationStarting(&NavigationStartingEventHandler::create(Box::new(move |_, a| { let Some(a) = a else { return Ok(()) }; let u = lis!(|p: &mut PWSTR| a.Uri(p)); let Ok(x) = Url::parse(&u) else { return Ok(()) };
        if x.scheme().starts_with("http") { let mut f = f.borrow_mut(); if let Err(e) = f.navigue(&x) { a.SetCancel(true)?; envoie(Msg::Dire(format!("{e} : {}", parefeu::hote(&x)))); return Ok(()) }
            if x.scheme() == "http" && !parefeu::local(&x) && !f.http_ok.contains(parefeu::hote(&x).trim_start_matches("www.")) { a.SetCancel(true)?; envoie(Msg::Chiffre(id, u.replacen("http://", "https://", 1))); return Ok(()) } f.part(id, &x) }
        envoie(Msg::Debut(id, u)); Ok(()) })), &mut j)?;
    let f = pf.clone(); web.add_ContentLoading(&ContentLoadingEventHandler::create(Box::new(move |v, _| { if let Some(v) = v { let u = lis!(|p: &mut PWSTR| v.Source(p)); if u.starts_with("http") { f.borrow_mut().page(id, &u) } envoie(Msg::Adresse(id)) } Ok(()) })), &mut j)?;
    // A certificate that proves nothing is refused, with no way through, except on the local network and for the sites you allowed in the firewall
    if let Ok(x) = web.cast::<ICoreWebView2_14>() { let f = pf.clone(); let _ = x.add_ServerCertificateErrorDetected(&ServerCertificateErrorDetectedEventHandler::create(Box::new(move |_, a| { if let Some(a) = a { let u = lis!(|p: &mut PWSTR| a.RequestUri(p)); if let Ok(x) = Url::parse(&u) { f.borrow_mut().faux.insert(parefeu::hote(&x)); if !parefeu::local(&x) && !f.borrow().permis.contains(&parefeu::hote(&x)) { a.SetAction(COREWEBVIEW2_SERVER_CERTIFICATE_ERROR_ACTION_CANCEL)?; envoie(Msg::Dire(format!("Certificat invalide, connexion refusée : {}", parefeu::hote(&x)))) } } } Ok(()) })), &mut j); }
    web.add_SourceChanged(&SourceChangedEventHandler::create(Box::new(move |_, _| { envoie(Msg::Adresse(id)); Ok(()) })), &mut j)?;
    web.add_DocumentTitleChanged(&DocumentTitleChangedEventHandler::create(Box::new(move |_, _| { envoie(Msg::Titre(id)); Ok(()) })), &mut j)?;
    web.add_HistoryChanged(&HistoryChangedEventHandler::create(Box::new(move |_, _| { envoie(Msg::Hist(id)); Ok(()) })), &mut j)?;
    web.add_NavigationCompleted(&NavigationCompletedEventHandler::create(Box::new(move |_, a| { if let Some(a) = a { let mut e = COREWEBVIEW2_WEB_ERROR_STATUS::default(); let _ = a.WebErrorStatus(&mut e); let ok = oui!(|b: &mut BOOL| a.IsSuccess(b)); envoie(Msg::Adresse(id)); if e != COREWEBVIEW2_WEB_ERROR_STATUS_OPERATION_CANCELED || ok { envoie(Msg::Fini(id, ok, e.0)) } } Ok(()) })), &mut j)?;
    web.add_ContainsFullScreenElementChanged(&ContainsFullScreenElementChangedEventHandler::create(Box::new(move |_, _| { envoie(Msg::Plein(id)); Ok(()) })), &mut j)?;
    web.add_ProcessFailed(&ProcessFailedEventHandler::create(Box::new(move |_, a| { if let Some(a) = a { let mut k = COREWEBVIEW2_PROCESS_FAILED_KIND::default(); let _ = a.ProcessFailedKind(&mut k); if matches!(k, COREWEBVIEW2_PROCESS_FAILED_KIND_RENDER_PROCESS_EXITED | COREWEBVIEW2_PROCESS_FAILED_KIND_BROWSER_PROCESS_EXITED) { envoie(Msg::Mort(id)) } } Ok(()) })), &mut j)?;
    web.add_WindowCloseRequested(&WindowCloseRequestedEventHandler::create(Box::new(move |_, _| { envoie(Msg::Ferme(id)); Ok(()) })), &mut j)?;
    // Popups: only after a user gesture, and linked to their opener (Google, PayPal sign-ins…)
    web.add_NewWindowRequested(&NewWindowRequestedEventHandler::create(Box::new(move |_, a| { if let Some(a) = a { a.SetHandled(true)?; if oui!(|b: &mut BOOL| a.IsUserInitiated(b)) { let fond = GetKeyState(VK_CONTROL.0 as i32) < 0 || GetKeyState(VK_MBUTTON.0 as i32) < 0; let d = a.GetDeferral()?; envoie(Msg::Nouvelle(id, a, d, !fond)) } else { envoie(Msg::Dire("Fenêtre surgissante bloquée".into())) } } Ok(()) })), &mut j)?;
    if let Ok(x) = web.cast::<ICoreWebView2_15>() { let _ = x.add_FaviconChanged(&FaviconChangedEventHandler::create(Box::new(move |_, _| { envoie(Msg::Icone(id)); Ok(()) })), &mut j); }
    if let Ok(x) = web.cast::<ICoreWebView2_8>() { let _ = x.add_IsDocumentPlayingAudioChanged(&IsDocumentPlayingAudioChangedEventHandler::create(Box::new(move |_, _| { envoie(Msg::Son(id)); Ok(()) })), &mut j); }
    if let Ok(x) = web.cast::<ICoreWebView2_4>() { let _ = x.add_DownloadStarting(&DownloadStartingEventHandler::create(Box::new(move |_, a| { if let Some(o) = a.and_then(|a| a.DownloadOperation().ok()) { envoie(Msg::Charge(o)) } Ok(()) })), &mut j); }
    plus::ecoute_droits(id, web)?;
    if let Ok(x) = web.cast::<ICoreWebView2_11>() { let _ = x.add_ContextMenuRequested(&ContextMenuRequestedEventHandler::create(Box::new(move |_, a| { if let Some(a) = a { let d = a.GetDeferral()?; a.SetHandled(true)?; envoie(Msg::Plus(plus::Ev::Clic(id, a, d))) } Ok(()) })), &mut j); }
    c.add_GotFocus(&FocusChangedEventHandler::create(Box::new(move |_, _| { envoie(Msg::Touche("ui:ferme")); envoie(Msg::Plus(plus::Ev::Foyer(id))); Ok(()) })), &mut j)?;
    web.AddScriptToExecuteOnDocumentCreated(&w(include_str!("lists.js")), None)?;
    if let Ok(c) = c.cast::<ICoreWebView2Controller2>() { let _ = c.SetDefaultBackgroundColor(COREWEBVIEW2_COLOR { A: 255, R: 255, G: 255, B: 255 }); }
    touches(c)
} }
