#!/bin/sh
# What the WebAssembly steps of the CI cost on this computer (#328): each is run cold (its build folder is new), seconds printed.
#   sh tools/measure/wasm_steps.sh <empty folder>
# Needs the Rust target wasm32-unknown-unknown, wasm-tools and node on the PATH. The folder gets the importer's package
# (pdf2sc-open), the plugin's package (pdf2sc) and the page (page). Original script.
set -eu
root=$(cd "$(dirname "$0")/../.." && pwd)
out=${1:?usage: wasm_steps.sh <empty folder>}
mkdir -p "$out"
out=$(cd "$out" && pwd)
export RUSTUP_TOOLCHAIN=1.99.1

n=0
timed() { # <name> <command...>
  name=$1
  shift
  n=$((n + 1))
  start=$(date +%s.%N)
  "$@" > "$out/step-$n.log" 2>&1 || echo "$name ended with $? (see step-$n.log)"
  echo "$name $(echo "$(date +%s.%N) - $start" | bc) s"
}

cd "$root"
# The job `open`: the importer, in the workspace above.
export CARGO_TARGET_DIR="$out/target-above"
timed "open: package.sh (importer as wasm)" sh plugin/importer/package.sh "$out/pdf2sc-open"
# The job `pack`: the plugin, and the rules and the reader for the page.
export CARGO_TARGET_DIR="$out/target-plugin"
cd "$root/plugin"
timed "pack: package.sh (plugin as wasm)" sh package.sh "$out/pdf2sc"
timed "pack: rules.sh (rules for the page as wasm)" sh ../web/rules.sh "$out/rules.bin"
timed "pack: reader.sh (reader for the page as wasm)" sh ../web/reader.sh "$out/reader.bin"
cd "$root"
# The jobs `compare` and `charts` build the page themselves, reader and rules too; `plugin` takes those of `pack`.
export CARGO_TARGET_DIR="$out/target-page"
timed "compare, charts: web/build.sh (page, builds reader and rules again)" sh web/build.sh "$out/page"
timed "plugin: web/build.sh with the reader and rules of pack" env PDF2SC_READER="$out/reader.bin" PDF2SC_RULES="$out/rules.bin" sh web/build.sh "$out/page2"
