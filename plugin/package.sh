#!/bin/sh
# Builds the plugin's package folder (#7), which `solidcraft-cli plugin check|test` take:
#   <out>/plugin.json, <out>/pdf2sc.wasm, <out>/icons/, <out>/tests/ (left out of a release)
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
cargo build --locked --lib --release --target wasm32-unknown-unknown
rm -rf "$out/plugin.json" "$out/pdf2sc.wasm" "$out/icons" "$out/tests"
mkdir -p "$out/icons" "$out/tests"
cp icons/pdf2sc.svg "$out/icons/"
target=${CARGO_TARGET_DIR:-target}
wasm-tools component new "$target/wasm32-unknown-unknown/release/pdf2sc_plugin.wasm" -o "$out/pdf2sc.wasm"
wasm-tools validate "$out/pdf2sc.wasm"
cargo run --locked --quiet --bin pdf2sc-plugin-manifest > "$out/plugin.json"
python3 -I ci/cases.py ci/cases.json "$out/tests"
echo "built $out"
