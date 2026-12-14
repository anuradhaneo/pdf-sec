#!/usr/bin/env bash
# Print the CHANGELOG.md section for a version (the lines under "## [<version>]" up to the
# next "## " heading). Exits 1 if the section is missing or has no content.
# Usage: scripts/changelog-section.sh <version> [changelog-file]
set -euo pipefail
version="${1:?usage: $0 <version> [changelog-file]}"
file="${2:-CHANGELOG.md}"
[[ -f "$file" ]] || { echo "error: $file not found" >&2; exit 1; }

section="$(awk -v v="$version" '
  /^## / {
    if (found) exit
    h = $2; gsub(/[][]/, "", h)          # "## [1.2.0] - date" or "## 1.2.0"
    if (h == v) { found = 1; next }
  }
  found { print }
' "$file" | sed -e '/./,$!d' | sed -e ':a' -e '/^\n*$/{$d;N;ba' -e '}')"

if ! grep -q '[^[:space:]]' <<<"$section"; then
  echo "error: $file has no section with notes for version $version (expected a '## [$version]' heading)" >&2
  exit 1
fi
printf '%s\n' "$section"
