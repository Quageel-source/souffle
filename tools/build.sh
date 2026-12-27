#!/bin/sh
# Builds Souffle for x64 and ARM64, and the installer that holds both, from Linux.
# Needs: rust with the x86_64-pc-windows-gnu and aarch64-pc-windows-gnullvm targets, mingw-w64, llvm, nsis, python3,
# and for ARM64: pip install ziglang cargo-zigbuild
set -e
cd "$(dirname "$0")/.."
V=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1); D=${CARGO_TARGET_DIR:-target}/livraison; C=x86_64-pc-windows-gnu; A=aarch64-pc-windows-gnullvm
cargo test --locked && cargo build --release --locked --target $C && cargo zigbuild --release --locked --target $A
rm -rf $D; mkdir -p $D/Souffle; cp ${CARGO_TARGET_DIR:-target}/$C/release/souffle.exe $D/Souffle/Souffle.exe
mkdir -p $D/Souffle-arm64; cp ${CARGO_TARGET_DIR:-target}/$A/release/souffle.exe $D/Souffle-arm64/Souffle.exe
dll() { find "${CARGO_HOME:-$HOME/.cargo}/registry/src" -path "*webview2-com-sys-0.39*/$1/WebView2Loader.dll" | head -1; }
cp "$(dll x64)" $D/Souffle/; cp "$(dll arm64)" $D/Souffle-arm64/
python3 tools/licenses.py > $D/Souffle/LICENCES-TIERS.txt
cp LICENSE $D/Souffle/LICENCE.txt; cp $D/Souffle/*.txt $D/Souffle-arm64/
makensis -V2 -DVERSION="$V" -DSOURCE="$(realpath $D)/Souffle" -DARM="$(realpath $D)/Souffle-arm64" $NSIS -DSORTIE="$(realpath $D)/Installer-Souffle.exe" tools/installer.nsi
ls -l $D
