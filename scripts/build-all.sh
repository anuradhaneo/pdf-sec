#!/usr/bin/env bash
# Cross-compile pdf-sec for macOS, Linux and Windows from a macOS host.
# Prereqs: rustup, and for Windows: `brew install mingw-w64`.
# Output: dist/pdf-sec-v<version>-<target>[.exe], version read from Cargo.toml
set -euo pipefail
cd "$(dirname "$0")/.."

TARGETS=(
  aarch64-apple-darwin
  x86_64-apple-darwin
  x86_64-unknown-linux-musl
  aarch64-unknown-linux-musl
  x86_64-pc-windows-gnu
)

# App version from Cargo.toml ([package] version), e.g. "0.1.0"
VERSION="$(cargo pkgid | sed 's/.*[#@]//')"
echo "Building pdf-sec v$VERSION"

rustup target add "${TARGETS[@]}"
rm -rf dist && mkdir -p dist
for t in "${TARGETS[@]}"; do
  echo "==> $t"
  cargo build --release --target "$t"
  ext=""; [[ "$t" == *windows* ]] && ext=".exe"
  cp "target/$t/release/pdf-sec$ext" "dist/pdf-sec-v$VERSION-$t$ext"
done

# Universal macOS binary (Apple Silicon + Intel)
lipo -create -output "dist/pdf-sec-v$VERSION-universal-apple-darwin" \
  target/aarch64-apple-darwin/release/pdf-sec \
  target/x86_64-apple-darwin/release/pdf-sec

ls -lh dist
