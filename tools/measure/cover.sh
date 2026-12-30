#!/bin/sh
# Which lines of the Rust code run (#328), in stages that add up. Each stage builds with `-C instrument-coverage` into the
# usual target folders, so start from a clean tree (`rm -rf target plugin/target`) and clean it again afterwards: what is
# built here is slow and must not be packaged.
#
#   sh tools/measure/cover.sh tests                    cargo test, both workspaces, as the jobs `rust` and `pack` run them
#   sh tools/measure/cover.sh natives [page folder]    what the jobs `charts` and `compare` run through the native programs
#                                                      read, sizes and the probes; with the built page also the signs and
#                                                      the comparisons with the page
#   sh tools/measure/cover.sh files <name> <folder>... each PDF under the folders through the importer as a native program
#                                                      (tools/measure/open, with solidcraft-cli on the PATH), and through
#                                                      read and sizes
#   sh tools/measure/cover.sh report <name> <stage>... target/cover/<name>.lcov from the stages named, for cover_report.py
#
# Branches are counted when BRANCHES=1: that is `-Z coverage-options=branch`, which a stable toolchain takes only with
# RUSTC_BOOTSTRAP=1. Needs the component llvm-tools of the toolchain. Original script.
set -eu

root=$(cd "$(dirname "$0")/../.." && pwd)
cd "$root"
toolchain=1.99.1 # the one of ci.yml
out=$root/target/cover
stage=${1:?usage: cover.sh tests|natives|files|report ...}
shift
bin=$(rustc +$toolchain --print sysroot)/lib/rustlib/$(rustc +$toolchain -vV | sed -n 's/^host: //p')/bin

export RUSTUP_TOOLCHAIN=$toolchain
export RUSTFLAGS="-C instrument-coverage"
if [ "${BRANCHES:-0}" = 1 ]; then
  export RUSTC_BOOTSTRAP=1
  export RUSTFLAGS="$RUSTFLAGS -Z coverage-options=branch"
fi

raw() { # <stage>: where its counts go; four files for each program, written to by all of its runs
  mkdir -p "$out/raw/$1"
  export LLVM_PROFILE_FILE="$out/raw/$1/%4m.profraw"
}

try() { # a step that may be red: what counts here is that it ran
  echo "+ $*"
  "$@" > "$out/last.log" 2>&1 || echo "  ended with $? (see the end of target/cover/last.log)"
}

case $stage in
  tests)
    raw tests
    cargo test --locked --workspace --all-features
    (cd plugin && cargo test --locked --workspace)
    ;;
  natives)
    raw natives
    page=${1:-}
    cargo build --locked --release --package pdf2sc-reader --example read --example sizes
    cargo build --locked --release --manifest-path tests/charts/tolerances/probe/Cargo.toml --target-dir target/charts-probe
    try python3 -I tests/charts/run.py
    try python3 -I tests/charts/run_cases.py
    try python3 -I tests/charts/tolerances/run.py --probe target/charts-probe/release/tolerance-probe
    try python3 tests/charts/units/run.py --small
    made=$out/made
    rm -rf "$made"
    mkdir -p "$made/styles" "$made/doubts" "$made/doubt-styles"
    python3 -I tests/drawings/make.py "$made/styles" --styles > /dev/null
    python3 -I tests/doubts/make.py "$made/doubts" > /dev/null
    python3 -I tests/doubts/make.py "$made/doubt-styles" --styles > /dev/null
    # The page's tests need Node 22. Without it, or without the page, the same drawings go to read and sizes directly,
    # and the signs (tests/signs) are left out.
    if [ -n "$page" ] && [ "$(node -p 'process.versions.node.split(".")[0] >= 22' 2> /dev/null)" = true ]; then
      try python3 tests/signs/run.py "$page" target/release/examples/sizes
      try node web/tests/readers.mjs "$page" target/release/examples/read tests "$page/example.pdf"
      try node web/tests/sizes.mjs "$page" target/release/examples/sizes --list reader/tests/differences.json tests "$page/example.pdf"
      try node web/tests/sizes.mjs "$page" target/release/examples/sizes "$made/styles" "$made/doubts" "$made/doubt-styles"
    else
      echo "no page or no Node 22: read and sizes on the drawings of tests/ and on the styles and doubts, no signs"
      find tests "$made" -name '*.pdf' -print0 | xargs -0 -n 20 target/release/examples/read > /dev/null 2>&1 || true
      find tests "$made" -name '*.pdf' -print0 | xargs -0 -n 20 target/release/examples/sizes > /dev/null 2>&1 || true
    fi
    ;;
  files)
    name=${1:?a name for the stage}
    shift
    raw "$name"
    cargo build --locked --release --package pdf2sc-reader --example read --example sizes
    cargo build --locked --manifest-path tools/measure/open/Cargo.toml --target-dir target/cover/open
    for folder in "$@"; do
      find "$folder" -name '*.pdf' -print0 | xargs -0 -n 1 -P 4 target/cover/open/debug/measure-open --host cli >> "$out/$name.jsonl"
      find "$folder" -name '*.pdf' -print0 | xargs -0 -n 20 target/release/examples/read > /dev/null 2>&1 || true
      find "$folder" -name '*.pdf' -print0 | xargs -0 -n 20 target/release/examples/sizes > /dev/null 2>&1 || true
    done
    ;;
  report)
    name=${1:?a name for the report}
    shift
    files=""
    for s in "$@"; do files="$files $(find "$out/raw/$s" -name '*.profraw' | tr '\n' ' ')"; done
    # shellcheck disable=SC2086
    "$bin/llvm-profdata" merge -sparse $files -o "$out/$name.profdata"
    objects=""
    for f in $(find target/debug/deps target/release/examples target/charts-probe/release target/unit-probe target/cover/open/debug \
                 plugin/target/debug/deps -maxdepth 2 -type f -perm -u+x ! -name '*.so' ! -name '*.d' ! -name '*.rlib' 2> /dev/null); do
      if grep -qa __llvm_covfun "$f"; then objects="$objects -object $f"; fi
    done
    # shellcheck disable=SC2086
    "$bin/llvm-cov" export -format=lcov -instr-profile "$out/$name.profdata" $objects \
      -ignore-filename-regex='/\.cargo/|/rustc/|/rustlib/|/target/' > "$out/$name.lcov"
    echo "wrote target/cover/$name.lcov"
    ;;
  *)
    echo "unknown stage: $stage" >&2
    exit 2
    ;;
esac
