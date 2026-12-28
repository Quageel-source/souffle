//! Creates the signing key of Souffle, keeps it, and signs the versions with it.
//! The key is encrypted for the Windows account that created it. Its backup is encrypted with a passphrase: without it, the file is useless.
#![cfg_attr(not(windows), allow(dead_code))]
#[cfg(windows)] #[path = "../../../src/security.rs"] #[allow(dead_code)] mod sec;
#[cfg(windows)] #[path = "../../../src/signature.rs"] mod signature;
#[cfg(not(windows))] fn main() { eprintln!("Windows only") }
#[cfg(windows)] fn main() { if let Err(e) = w::fait() { eprintln!("\n{e}"); std::process::exit(1) } }
#[cfg(windows)] mod w {
    use super::{sec, signature::*}; use std::{io::{Read, Write}, path::{Path, PathBuf}}; use windows::Win32::{Security::Cryptography::*, System::Console::*};
    type R<T> = Result<T, String>;
    const PRIVE: usize = 104;
    fn ici() -> PathBuf { let d = std::env::var_os("LOCALAPPDATA").map(PathBuf::from).unwrap_or_default().join("Souffle-signature"); let _ = std::fs::create_dir_all(&d); d.join("cle.bin") }
    /// Asks for a line without showing it.
    fn demande(q: &str) -> String { print!("{q} "); let _ = std::io::stdout().flush(); unsafe {
        let mut m = CONSOLE_MODE::default(); let h = GetStdHandle(STD_INPUT_HANDLE).unwrap_or_default(); let mut v = vec![0u16; 400];
        let s = if GetConsoleMode(h, &mut m).is_ok() { let _ = SetConsoleMode(h, (m | ENABLE_LINE_INPUT | ENABLE_PROCESSED_INPUT) & !ENABLE_ECHO_INPUT); let mut n = 0; let _ = ReadConsoleW(h, v.as_mut_ptr() as _, 400, &mut n, None); let _ = SetConsoleMode(h, m); println!(); String::from_utf16_lossy(&v[..n as usize]) } else { let mut s = vec![]; let mut c = [0u8]; while std::io::stdin().read(&mut c).is_ok_and(|n| n == 1) && c[0] != b'\n' { s.push(c[0]) } println!(); String::from_utf8_lossy(&s).into_owned() };
        s.trim_end_matches(['\r', '\n']).to_string()
    } }
    fn ecrit(f: &Path, b: &[u8]) -> R<()> { std::fs::write(f, b).map_err(|e| format!("Impossible d'écrire {} : {e}", f.display())) }
    fn publique(p: &[u8]) -> String { hex(&p[8..72]) }
    fn signe(p: &[u8], m: &str) -> R<String> { unsafe {
        let mut k = BCRYPT_KEY_HANDLE::default(); BCryptImportKeyPair(BCRYPT_ECDSA_P256_ALG_HANDLE, None, BCRYPT_ECCPRIVATE_BLOB, &mut k, p, 0).ok().map_err(|_| "Clé illisible")?; let h = empreinte(m.as_bytes()).ok_or("Empreinte impossible")?; let mut s = [0u8; 64]; let mut n = 0;
        let r = BCryptSignHash(k, None, &h, Some(&mut s), &mut n, BCRYPT_FLAGS(0)); let _ = BCryptDestroyKey(k); r.ok().map_err(|_| "Signature impossible")?; let s = hex(&s); if n == 64 && verifie(&[&publique(p)], m, &s) { Ok(s) } else { Err("La signature produite n'est pas valable".into()) }
    } }
    fn cle() -> R<Vec<u8>> { let b = std::fs::read(ici()).map_err(|_| "Aucune clé de signature sur ce PC. Lance d'abord « Creer la cle.cmd ».")?; sec::open(b).filter(|p| p.len() == PRIVE).ok_or("La clé n'a pas pu être ouverte : elle n'est lisible que par le compte Windows qui l'a créée. Restaure sa sauvegarde.".into()) }
    fn garde(p: &[u8], d: &Path) -> R<()> { let b = sec::seal(p.to_vec()); if !b.starts_with(b"SFL1") { return Err("Windows n'a pas pu chiffrer la clé : rien n'a été enregistré".into()) } ecrit(&ici(), &b)?; if cle()? != p { return Err("La clé enregistrée ne se relit pas".into()) } ecrit(&d.join("cle-publique.txt"), format!("{}\n", publique(p)).as_bytes()) }
    fn cree(d: &Path) -> R<()> {
        if ici().exists() { return Err(format!("Une clé existe déjà sur ce PC : rien n'a été changé.\nClé publique : {}", publique(&cle()?))) }
        println!("Création de la clé qui signera les versions de Souffle.\n\nChoisis une phrase secrète pour sa sauvegarde : au moins 16 caractères, par exemple cinq mots au hasard.\nNe la mets PAS dans Google Drive, et ne la donne à personne, pas même à Claude. Elle ne s'affiche pas quand tu l'écris.\n");
        let a = loop { let a = demande("Phrase secrète :"); if a.is_empty() { return Err("Rien n'a été créé.".into()) } if a.chars().count() < 16 { println!("Trop courte : 16 caractères au moins.\n"); continue } if demande("Encore une fois :") != a { println!("Les deux ne sont pas identiques.\n"); continue } break a };
        let p = unsafe { let mut k = BCRYPT_KEY_HANDLE::default(); BCryptGenerateKeyPair(BCRYPT_ECDSA_P256_ALG_HANDLE, &mut k, 256, 0).ok().map_err(|_| "Windows n'a pas pu créer la clé")?; let r = BCryptFinalizeKeyPair(k, 0); let mut b = vec![0u8; PRIVE]; let mut n = 0; let e = BCryptExportKey(k, None, BCRYPT_ECCPRIVATE_BLOB, Some(&mut b), &mut n, 0); let _ = BCryptDestroyKey(k); if r.is_err() || e.is_err() || n as usize != PRIVE { return Err("Windows n'a pas pu créer la clé".into()) } b };
        // The backup first, read back before anything relies on the key
        println!("\nChiffrement…"); let f = d.join("Sauvegarde-cle-Souffle.dat"); if f.exists() { return Err(format!("Une sauvegarde existe déjà : {}. Déplace-la d'abord.", f.display())) } ecrit(&f, &sec::sauve(&p, &a).ok_or("La sauvegarde n'a pas pu être chiffrée")?)?;
        if std::fs::read(&f).ok().and_then(|b| sec::rouvre(&b, &a)) != Some(p.clone()) { let _ = std::fs::remove_file(&f); return Err("La sauvegarde ne se relit pas : rien n'a été gardé".into()) } garde(&p, d)?;
        println!("\nC'est fait.\n\n  Sauvegarde-cle-Souffle.dat   à copier dans Google Drive (chiffré, inutile sans ta phrase)\n  cle-publique.txt             à laisser ici : Claude la mettra dans Souffle\n\nSans la sauvegarde ET la phrase, une clé perdue ne se retrouve pas."); Ok(())
    }
    fn restaure(f: &Path, d: &Path) -> R<()> { let b = std::fs::read(f).map_err(|_| "Sauvegarde introuvable")?; let a = demande("Phrase secrète :"); let p = sec::rouvre(&b, &a).filter(|p| p.len() == PRIVE).ok_or("Phrase incorrecte, ou fichier abîmé")?; if let Ok(q) = cle() { if q != p { return Err("Une autre clé est déjà en place sur ce PC : rien n'a été changé".into()) } } garde(&p, d)?; println!("Clé restaurée. Clé publique : {}", publique(&p)); Ok(()) }
    pub fn fait() -> R<()> {
        unsafe { let _ = SetConsoleOutputCP(65001); } let a: Vec<String> = std::env::args().skip(1).collect(); let d = std::env::current_exe().ok().and_then(|p| Some(p.parent()?.to_path_buf())).unwrap_or_default();
        match a.iter().map(|s| s.as_str()).collect::<Vec<_>>()[..] {
            ["creer"] => cree(&d), ["restaurer", f] => restaure(Path::new(f), &d), ["publique"] => { println!("{}", publique(&cle()?)); Ok(()) }
            ["signer", version, f] => { let b = std::fs::read(f).map_err(|_| "Fichier à signer introuvable")?; let s = signe(&cle()?, &message(version, &hex(&empreinte(&b).ok_or("Empreinte impossible")?)))?; ecrit(Path::new(&format!("{f}.sig")), format!("{s}\n").as_bytes())?; println!("Signé : version {version}"); Ok(()) }
            ["verifier", version, f, c] => { let b = std::fs::read(f).map_err(|_| "Fichier introuvable")?; let s = std::fs::read_to_string(format!("{f}.sig")).map_err(|_| "Signature introuvable")?; if verifie(&[c], &message(version, &hex(&empreinte(&b).ok_or("Empreinte impossible")?)), &s) { println!("Signature valable"); Ok(()) } else { Err("SIGNATURE NON VALABLE".into()) } }
            _ => Err("Usage : creer | restaurer <sauvegarde> | signer <version> <fichier> | verifier <version> <fichier> <clé publique> | publique".into())
        }
    }
}
