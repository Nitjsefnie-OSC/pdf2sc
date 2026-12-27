#!/bin/sh
# Builds the rules of the plugin as WebAssembly for the page (#152): plugin/page, which needs Rust with the target
# wasm32-unknown-unknown and nothing else.
# Usage: sh web/rules.sh <file to write>   (run from anywhere). Original script.
set -eu
out=${1:?usage: rules.sh <file to write>}
mkdir -p "$(dirname "$out")"
out=$(cd "$(dirname "$out")" && pwd)/$(basename "$out")
root=$(cd "$(dirname "$0")/.." && pwd)
cd "$root/plugin"
# As in plugin/package.sh: no folder of the person who builds stands in the file. Rust's own sources are in one when its
# component rust-src is installed.
flags=$(printf -- '--remap-path-prefix=%s=/crates\037--remap-path-prefix=%s=/pdf2sc\037--remap-path-prefix=%s=/rust' \
  "${CARGO_HOME:-$HOME/.cargo}/registry/src" "$root" "$(rustc --print sysroot)")
CARGO_ENCODED_RUSTFLAGS=$flags cargo build --locked --package pdf2sc-page --lib --release --target wasm32-unknown-unknown
cp "${CARGO_TARGET_DIR:-target}/wasm32-unknown-unknown/release/pdf2sc_page.wasm" "$out"
