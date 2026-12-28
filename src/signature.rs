//! Signature of the versions: ECDSA on the P-256 curve, over SHA-256, with the services of Windows.
//! The private key stays on the PC of the author. Souffle only holds the public half, and refuses any update that it does not vouch for.
use windows::Win32::Security::Cryptography::*;
#[allow(dead_code)] pub fn hex(b: &[u8]) -> String { b.iter().map(|x| format!("{x:02x}")).collect() }
pub fn de_hex<const N: usize>(s: &str) -> Option<[u8; N]> { let s = s.trim(); if s.len() != N * 2 || !s.is_ascii() { return None } let mut o = [0u8; N]; for (i, x) in o.iter_mut().enumerate() { *x = u8::from_str_radix(&s[i * 2..i * 2 + 2], 16).ok()? } Some(o) }
pub fn empreinte(b: &[u8]) -> Option<[u8; 32]> { let mut h = [0u8; 32]; unsafe { BCryptHash(BCRYPT_SHA256_ALG_HANDLE, None, b, &mut h) }.is_ok().then_some(h) }
/// What is signed: the version and the digest of its installer, so that neither can be swapped for another.
pub fn message(version: &str, sha: &str) -> String { format!("Souffle\n{version}\n{}\n", sha.to_ascii_lowercase()) }
/// Does one of these public keys vouch for this message?
pub fn verifie(cles: &[&str], message: &str, signature: &str) -> bool {
    let (Some(h), Some(s)) = (empreinte(message.as_bytes()), de_hex::<64>(signature)) else { return false };
    cles.iter().filter_map(|c| de_hex::<64>(c)).any(|c| unsafe {
        let mut b = Vec::from(BCRYPT_ECDSA_PUBLIC_P256_MAGIC.to_le_bytes()); b.extend(32u32.to_le_bytes()); b.extend(c); let mut k = BCRYPT_KEY_HANDLE::default();
        if BCryptImportKeyPair(BCRYPT_ECDSA_P256_ALG_HANDLE, None, BCRYPT_ECCPUBLIC_BLOB, &mut k, &b, 0).is_err() { return false } let r = BCryptVerifySignature(k, None, &h, &s, BCRYPT_FLAGS(0)); let _ = BCryptDestroyKey(k); r.is_ok()
    })
}
#[cfg(test)] mod essais { use super::*;
    // Made with OpenSSL, on the very message Souffle checks
    const C: &str = include_str!("../tools/signer/test/cle.txt"); const S: &str = include_str!("../tools/signer/test/signature.txt"); const SHA: &str = "abababababababababababababababababababababababababababababababab";
    #[test] fn signature() {
        let m = message("1.2.3", SHA); assert!(verifie(&[C], &m, S)); assert!(verifie(&["00", C], &m, S)); assert!(!verifie(&[], &m, S)); assert!(!verifie(&[C], &message("1.2.4", SHA), S)); assert!(!verifie(&[C], &message("1.2.3", &SHA.replacen("ab", "aa", 1)), S));
        for i in [0, 40, 100, 127] { let mut f = S.trim().to_string().into_bytes(); f[i] = if f[i] == b'0' { b'1' } else { b'0' }; assert!(!verifie(&[C], &m, &String::from_utf8(f).unwrap())) } for f in ["", "zz", &"00".repeat(64), &S.trim()[2..]] { assert!(!verifie(&[C], &m, f)) }
    }
}
