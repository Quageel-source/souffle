//! Icon and version sheet of the Windows program.
fn main() {
    println!("cargo:rerun-if-changed=assets/souffle.ico"); println!("cargo:rerun-if-changed=souffle.manifest");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") { return }
    let out = std::env::var("OUT_DIR").unwrap(); let v = std::env::var("CARGO_PKG_VERSION").unwrap();
    let rc = format!("1 24 \"souffle.manifest\"\n1 ICON \"assets/souffle.ico\"\n1 VERSIONINFO\nFILEVERSION {n},0\nPRODUCTVERSION {n},0\nBEGIN\nBLOCK \"StringFileInfo\"\nBEGIN\nBLOCK \"040C04B0\"\nBEGIN\nVALUE \"FileDescription\", \"Souffle\"\nVALUE \"ProductName\", \"Souffle\"\nVALUE \"FileVersion\", \"{v}\"\nVALUE \"ProductVersion\", \"{v}\"\nEND\nEND\nBLOCK \"VarFileInfo\"\nBEGIN\nVALUE \"Translation\", 0x40C, 1200\nEND\nEND\n", n = v.replace('.', ","));
    std::fs::write(format!("{out}/i.rc"), rc).unwrap();
    let ok = std::process::Command::new("x86_64-w64-mingw32-windres").args([&format!("{out}/i.rc"), "-O", "coff", "-o", &format!("{out}/i.o")]).status().is_ok_and(|s| s.success());
    if ok { println!("cargo:rustc-link-arg-bins={out}/i.o") } else { println!("cargo:warning=windres missing: program built without an icon") }
}
