//! Process hardening and encryption of data at rest, with the services of the system.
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
    w::SetDefaultDllDirectories(0x1000); // DLLs: system and program folders only
    for (k, v) in [(6, 1u32), (10, 0b111u32)] { w::SetProcessMitigationPolicy(k, &v, 4); } // extension points; remote images
} }
#[cfg(target_os = "linux")]
pub fn harden() { unsafe {
    unsafe extern "C" { fn prctl(o: i32, a: usize, b: usize, c: usize, d: usize) -> i32; fn umask(m: u32) -> u32; }
    prctl(38, 1, 0, 0, 0); // no new privilege
    prctl(4, 0, 0, 0, 0); // no memory dump, no spying by another program
    umask(0o077);
} }
const TAG: &[u8] = b"SFL1";
/// Encrypts with the key of the Windows account (DPAPI). On Linux: a file only you can read.
pub fn seal(b: Vec<u8>) -> Vec<u8> { #[cfg(windows)] { if let Some(e) = w::run(&b, true) { return [TAG, &e].concat() } } b }
pub fn open(b: Vec<u8>) -> Option<Vec<u8>> { #[cfg(windows)] { if b.starts_with(TAG) { return w::run(&b[4..], false) } } if b.starts_with(TAG) { None } else { Some(b) } }

/// Random bytes from Windows.
#[cfg(windows)] pub fn alea(b: &mut [u8]) -> bool { use windows::Win32::Security::Cryptography::*; unsafe { BCryptGenRandom(None, b, BCRYPT_USE_SYSTEM_PREFERRED_RNG) }.is_ok() }
#[cfg(windows)] const SAUVE: &[u8; 8] = b"SFSAVE1\0"; #[cfg(windows)] const TOURS: u32 = 600_000;
/// AES-256-GCM, with a key drawn from the passphrase by PBKDF2-SHA-256. Header: mark, rounds, salt, nonce, tag.
#[cfg(windows)] fn gcm(phrase: &str, tours: u32, sel: &[u8], nonce: &[u8], tete: &[u8], sceau: &mut [u8; 16], b: &[u8], chiffre: bool) -> Option<Vec<u8>> { use windows::Win32::Security::Cryptography::*; unsafe {
    let mut cle = [0u8; 32]; BCryptDeriveKeyPBKDF2(BCRYPT_HMAC_SHA256_ALG_HANDLE, Some(phrase.as_bytes()), Some(sel), tours as u64, &mut cle, 0).ok().ok()?; let mut k = BCRYPT_KEY_HANDLE::default(); let r = BCryptGenerateSymmetricKey(BCRYPT_AES_GCM_ALG_HANDLE, &mut k, None, &cle, 0); for c in &mut cle { std::ptr::write_volatile(c, 0) } r.ok().ok()?;
    let mut n = nonce.to_vec(); let i = BCRYPT_AUTHENTICATED_CIPHER_MODE_INFO { cbSize: size_of::<BCRYPT_AUTHENTICATED_CIPHER_MODE_INFO>() as u32, dwInfoVersion: 1, pbNonce: n.as_mut_ptr(), cbNonce: n.len() as u32, pbAuthData: tete.as_ptr() as _, cbAuthData: tete.len() as u32, pbTag: sceau.as_mut_ptr(), cbTag: 16, ..Default::default() }; let mut o = vec![0u8; b.len()]; let mut l = 0u32; let p = Some(&i as *const _ as *const std::ffi::c_void);
    let r = if chiffre { BCryptEncrypt(k, Some(b), p, None, Some(&mut o), &mut l, BCRYPT_FLAGS(0)) } else { BCryptDecrypt(k, Some(b), p, None, Some(&mut o), &mut l, BCRYPT_FLAGS(0)) }; let _ = BCryptDestroyKey(k); (r.is_ok() && l as usize == b.len()).then_some(o)
} }
#[cfg(windows)] pub fn sauve(b: &[u8], phrase: &str) -> Option<Vec<u8>> { let mut o = SAUVE.to_vec(); o.extend(TOURS.to_le_bytes()); let mut h = [0u8; 28]; if !alea(&mut h) { return None } o.extend(h); let mut s = [0u8; 16]; let c = gcm(phrase, TOURS, &h[..16], &h[16..], &o, &mut s, b, true)?; o.extend(s); o.extend(c); Some(o) }
/// None if the passphrase is wrong or the file was altered.
#[cfg(windows)] pub fn rouvre(f: &[u8], phrase: &str) -> Option<Vec<u8>> { if f.len() < 57 || &f[..8] != SAUVE { return None } let t = u32::from_le_bytes(f[8..12].try_into().ok()?); if !(100_000..=5_000_000).contains(&t) { return None } let mut s: [u8; 16] = f[40..56].try_into().ok()?; gcm(phrase, t, &f[12..28], &f[28..40], &f[..40], &mut s, &f[56..], false) }
#[cfg(all(test, windows))] mod tests { use super::*;
    #[test] fn backup() { let t = "réglages et secrets ".repeat(500); let a = sauve(t.as_bytes(), "cheval pile agrafe").unwrap(); let b = sauve(t.as_bytes(), "cheval pile agrafe").unwrap(); assert_ne!(a, b); assert!(!a.windows(8).any(|w| w == b"secrets ")); assert_eq!(rouvre(&a, "cheval pile agrafe").unwrap(), t.as_bytes()); assert!(rouvre(&a, "cheval pile agrafes").is_none());
        for i in [9, 14, 30, 45, 60, a.len() - 1] { let mut c = a.clone(); c[i] ^= 1; assert!(rouvre(&c, "cheval pile agrafe").is_none(), "{i}") } assert!(rouvre(&a[..50], "x").is_none()); let mut h = [0u8; 32]; assert!(alea(&mut h) && h != [0; 32]) }
    #[test] fn at_rest() { let s = seal(b"secret".to_vec()); assert!(s.starts_with(TAG)); assert_eq!(open(s).unwrap(), b"secret") }
}
