#!/bin/sh
# Runs batches or cases of the second hunt (#301) and keeps what was printed.
# Usage: sh target/hunt2/run.sh <name of the result> <case or @a to @c> ...   (from the root of the repository)
# Needs target/pdf2sc-open (plugin/importer/package.sh) and solidcraft-cli 0.76.0 in target/tools (plugin/ci/install-tools.sh).
set -u
name=$1
shift
cli=$(find target/tools -type f -name solidcraft-cli | head -n 1)
scratch=$(mktemp -d target/scratch.XXXXXX)
python3 -I target/hunt2/hunt.py target/pdf2sc-open "$scratch" "$cli" "$@" > "target/hunt2/result-$name.txt" 2>&1
echo "exit $?"
rm -rf "$scratch"
grep -E "^==|RESULT|^[0-9]+ " "target/hunt2/result-$name.txt" | cut -c1-160
