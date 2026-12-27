#!/bin/sh
# Builds the plugin's package folder (#7), which `solidcraft-cli plugin check|test` take:
#   <out>/plugin.json, <out>/pdf2sc.wasm, <out>/icons/, <out>/LICENSE, <out>/THIRD-PARTY.txt, <out>/tests/ (left out of
#   the file that SolidCraft installs, which ci/release.py packs)
# Needs the Rust target wasm32-unknown-unknown, wasm-tools and python3 on PATH (ci/install-tools.sh).
# Usage: sh plugin/package.sh <out folder, named pdf2sc>
# Provenance: original script; the steps are those of SolidCraft's plugin guide (docs/book/src/dev/plugins.md).
set -eu

here=$(cd "$(dirname "$0")" && pwd)
out=${1:?usage: package.sh <out folder>}
case $(basename "$out") in
  pdf2sc) ;;
  *) echo "the folder must have the name of the plugin, pdf2sc: $out" >&2; exit 2 ;;
esac
mkdir -p "$out"
out=$(cd "$out" && pwd)

cd "$here"
# Rust writes the paths of the sources into the file: here without the folders of the person who builds. \037 is what
# Cargo takes between two flags, so a folder may have a space in its name.
flags=$(printf -- '--remap-path-prefix=%s=/crates\037--remap-path-prefix=%s=/pdf2sc' \
  "${CARGO_HOME:-$HOME/.cargo}/registry/src" "$(dirname "$here")")
CARGO_ENCODED_RUSTFLAGS=$flags cargo build --locked --lib --release --target wasm32-unknown-unknown
rm -rf "$out/plugin.json" "$out/pdf2sc.wasm" "$out/icons" "$out/tests" "$out/LICENSE" "$out/THIRD-PARTY.txt"
mkdir -p "$out/icons" "$out/tests"
cp icons/pdf2sc.svg "$out/icons/"
cp ../LICENSE THIRD-PARTY.txt "$out/"
target=${CARGO_TARGET_DIR:-target}
wasm-tools component new "$target/wasm32-unknown-unknown/release/pdf2sc_plugin.wasm" -o "$out/pdf2sc.wasm"
wasm-tools validate "$out/pdf2sc.wasm"
cargo run --locked --quiet --bin pdf2sc-plugin-manifest > "$out/plugin.json"
python3 -I ci/cases.py ci/cases.json "$out/tests"
echo "built $out"
