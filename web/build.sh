#!/bin/sh
# Builds the static page (#2) into <out> (default: target/web-page). Needs Python 3; downloads pdf.js
# once from the npm registry and checks it (web/vendor.py).
# Usage: web/build.sh [out-dir]   (run from anywhere)
set -eu
root=$(cd "$(dirname "$0")/.." && pwd)
cd "$root"
out=${1:-target/web-page}
# The page shows the commit that it was built from.
commit=${PDF2SC_COMMIT:-$(git rev-parse --short=12 HEAD)}
rm -rf "$out"
mkdir -p "$out"
cp web/page/* format/check.js "$out/"
{
  echo "// The schemas of format/ as a module, by their version. Made by web/build.sh."
  printf 'export default { 1: '
  cat format/pdf2sc-1.schema.json
  printf ', 2: '
  cat format/pdf2sc-2.schema.json
  echo '};'
} > "$out/schema.js"
python3 -I web/vendor.py target/vendor "$out"
python3 -I web/example.py "$out/example.pdf"
python3 -I web/stamp.py "$out" "$commit"
cp format/pdf2sc-1.schema.json format/pdf2sc-2.schema.json "$out/"
if grep -rlaF -e "$HOME" "$out"; then
  echo "a path of this machine is in the files above" >&2
  exit 1
fi
wc -c "$out"/*
