#!/bin/sh
# Builds the importer's package folder (#166), which `solidcraft-cli plugin check|test` take:
#   <out>/plugin.json, <out>/pdf2sc-open.wasm, <out>/LICENSE, <out>/THIRD-PARTY.txt, <out>/tests/
# Needs the Rust target wasm32-unknown-unknown, wasm-tools and python3 on PATH (../ci/install-tools.sh).
# Usage: sh plugin/importer/package.sh <out folder, named pdf2sc-open>
# Provenance: original script, after ../package.sh.
set -eu

here=$(cd "$(dirname "$0")" && pwd)
root=$(cd "$here/../.." && pwd)
out=${1:?usage: package.sh <out folder>}
case $(basename "$out") in
  pdf2sc-open) ;;
  *) echo "the folder must have the name of the plugin, pdf2sc-open: $out" >&2; exit 2 ;;
esac
mkdir -p "$out"
out=$(cd "$out" && pwd)

cd "$root"
# Rust writes the paths of the sources into the file: here without the folders of the person who builds. \037 is what
# Cargo takes between two flags, so a folder may have a space in its name.
flags=$(printf -- '--remap-path-prefix=%s=/crates\037--remap-path-prefix=%s=/pdf2sc\037--remap-path-prefix=%s=/rust' \
  "${CARGO_HOME:-$HOME/.cargo}/registry/src" "$root" "$(rustc --print sysroot)")
CARGO_ENCODED_RUSTFLAGS=$flags cargo build --locked --package pdf2sc-importer --lib --release --target wasm32-unknown-unknown
rm -rf "$out/plugin.json" "$out/pdf2sc-open.wasm" "$out/tests" "$out/LICENSE" "$out/THIRD-PARTY.txt"
cp LICENSE "$here/THIRD-PARTY.txt" "$here/plugin.json" "$out/"
target=${CARGO_TARGET_DIR:-target}
wasm-tools component new "$target/wasm32-unknown-unknown/release/pdf2sc_importer.wasm" -o "$out/pdf2sc-open.wasm"
wasm-tools validate "$out/pdf2sc-open.wasm"
if grep -qaF -e "$HOME" "$out/pdf2sc-open.wasm"; then
  echo "a path of this machine is in pdf2sc-open.wasm" >&2
  exit 1
fi
python3 -I "$here/cases.py" "$out/tests"
echo "built $out"
