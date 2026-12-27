#!/bin/sh
# Construit Souffle et son installateur depuis Linux. Demande : rust, la cible x86_64-pc-windows-gnu, mingw-w64, nsis, python3.
set -e
cd "$(dirname "$0")/.."
V=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1); D=${CARGO_TARGET_DIR:-target}/livraison; C=x86_64-pc-windows-gnu
cargo test --locked && cargo build --release --locked --target $C
rm -rf $D; mkdir -p $D/Souffle; cp ${CARGO_TARGET_DIR:-target}/$C/release/souffle.exe $D/Souffle/Souffle.exe
cp "$(find "${CARGO_HOME:-$HOME/.cargo}/registry/src" -path '*webview2-com-sys-0.39*/x64/WebView2Loader.dll' | head -1)" $D/Souffle/
python3 outils/licences.py > $D/Souffle/LICENCES-TIERS.txt
cp LICENSE $D/Souffle/LICENCE.txt
makensis -V2 -DVERSION="$V" -DSOURCE="$(realpath $D)/Souffle" -DSORTIE="$(realpath $D)/Installer-Souffle.exe" outils/installateur.nsi
ls -l $D
