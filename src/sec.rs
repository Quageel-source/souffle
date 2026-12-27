//! Durcissement du processus et chiffrement des données au repos, avec les services du système.
#[cfg(windows)]
mod w {
    #[repr(C)] pub struct Blob { pub n: u32, pub p: *mut u8 }
    #[link(name = "crypt32")] unsafe extern "system" {
        pub fn CryptProtectData(i: *const Blob, d: *const u16, e: *const Blob, r: *const u8, p: *const u8, f: u32, o: *mut Blob) -> i32;
        pub fn CryptUnprotectData(i: *const Blob, d: *mut *mut u16, e: *const Blob, r: *const u8, p: *const u8, f: u32, o: *mut Blob) -> i32;
    }
    #[link(name = "kernel32")] unsafe extern "system" { pub fn LocalFree(p: *mut u8) -> *mut u8; pub fn SetProcessMitigationPolicy(k: i32, p: *const u32, n: usize) -> i32; pub fn SetDefaultDllDirectories(f: u32) -> i32; }
    pub fn run(b: &[u8], enc: bool) -> Option<Vec<u8>> {
        let i = Blob { n: b.len() as u32, p: b.as_ptr() as *mut u8 }; let mut o = Blob { n: 0, p: std::ptr::null_mut() }; let z = std::ptr::null();
        unsafe {
            let ok = if enc { CryptProtectData(&i, std::ptr::null(), std::ptr::null(), z, z, 1, &mut o) } else { CryptUnprotectData(&i, std::ptr::null_mut(), std::ptr::null(), z, z, 1, &mut o) };
            if ok == 0 || o.p.is_null() { return None }
            let v = std::slice::from_raw_parts(o.p, o.n as usize).to_vec(); std::ptr::write_bytes(o.p, 0, o.n as usize); LocalFree(o.p); Some(v)
        }
    }
}
#[cfg(windows)]
pub fn harden() { unsafe {
    w::SetDefaultDllDirectories(0x1000); // DLL : dossiers du système et du programme seulement
    for (k, v) in [(6, 1u32), (10, 0b111u32)] { w::SetProcessMitigationPolicy(k, &v, 4); } // points d'extension ; images distantes
} }
#[cfg(target_os = "linux")]
pub fn harden() { unsafe {
    unsafe extern "C" { fn prctl(o: i32, a: usize, b: usize, c: usize, d: usize) -> i32; fn umask(m: u32) -> u32; }
    prctl(38, 1, 0, 0, 0); // aucun nouveau privilège
    prctl(4, 0, 0, 0, 0); // ni vidage mémoire, ni espionnage par un autre programme
    umask(0o077);
} }
const TAG: &[u8] = b"SFL1";
/// Chiffre avec la clé du compte Windows (DPAPI). Sous Linux : fichier lisible par toi seul.
pub fn seal(b: Vec<u8>) -> Vec<u8> { #[cfg(windows)] { if let Some(e) = w::run(&b, true) { return [TAG, &e].concat() } } b }
pub fn open(b: Vec<u8>) -> Option<Vec<u8>> { #[cfg(windows)] { if b.starts_with(TAG) { return w::run(&b[4..], false) } } if b.starts_with(TAG) { None } else { Some(b) } }
