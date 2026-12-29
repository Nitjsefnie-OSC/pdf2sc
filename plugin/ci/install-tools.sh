#!/bin/sh
# Installs solidcraft-cli and wasm-tools for Linux x86_64 into a folder, each checked by the SHA-256 that
# GitHub lists for its release file. In GitHub Actions it adds them to PATH. For a newer version change the
# version and take its sum from `gh release view <tag> -R <repository> --json assets`.
# Usage: sh install-tools.sh <folder>. Original script.
set -eu

dest=${1:?usage: install-tools.sh <folder>}
download=$(cd "$(dirname "$0")/../.." && pwd)/scripts/download.py # tries again when a server fails

fetch() { # <program> <address> <sha256>
  mkdir -p "$dest/$1"
  python3 -I "$download" "$2" "$dest/$1.tar.gz"
  echo "$3  $dest/$1.tar.gz" | sha256sum -c -
  tar -xzf "$dest/$1.tar.gz" -C "$dest/$1"
  rm "$dest/$1.tar.gz"
  bin=$(find "$dest/$1" -type f -name "$1" | head -n 1)
  [ -n "$bin" ] || { echo "no $1 in $2" >&2; exit 1; }
  chmod +x "$bin"
  if [ -n "${GITHUB_PATH:-}" ]; then dirname "$bin" >> "$GITHUB_PATH"; fi
}

fetch solidcraft-cli \
  https://github.com/tangency-labs/solidcraft/releases/download/v0.76.0/solidcraft-cli-0.76.0-linux-x86_64.tar.gz \
  223e920db124747d6df5f3317d051c2f8ee2fe21f37e1873889454be6d26019b
fetch wasm-tools \
  https://github.com/bytecodealliance/wasm-tools/releases/download/v1.243.0/wasm-tools-1.243.0-x86_64-linux.tar.gz \
  f261622f8015d38ebe9c3345cc2f7bb5de055d3a66ab44efdf78f11068ed9d9f
