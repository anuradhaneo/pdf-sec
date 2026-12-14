#!/usr/bin/env bash
# Smoke-test a pdf-sec binary against the sample PDFs (password "test").
# Usage: scripts/smoke-test.sh <path-to-pdf-sec-binary>
set -euo pipefail
bin="${1:?usage: $0 <path-to-pdf-sec-binary>}"
cd "$(dirname "$0")/.."
tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT

# add: unprotected -> protected
"$bin" add test sample_pdf/sample_unprotected.pdf -o "$tmp/protected.pdf"
grep -q /Encrypt "$tmp/protected.pdf"

# a wrong password must be rejected
if "$bin" remove wrong "$tmp/protected.pdf" -o "$tmp/bad.pdf" 2>/dev/null; then
  echo "error: wrong password was accepted" >&2; exit 1
fi

# remove: round trip back to unprotected
"$bin" remove test "$tmp/protected.pdf" -o "$tmp/roundtrip.pdf"
test -s "$tmp/roundtrip.pdf"
! grep -q /Encrypt "$tmp/roundtrip.pdf"

# remove: the protected sample
"$bin" remove test sample_pdf/sample_protected.pdf -o "$tmp/unlocked.pdf"
! grep -q /Encrypt "$tmp/unlocked.pdf"

echo "smoke test passed: $bin"
