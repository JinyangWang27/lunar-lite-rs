#!/usr/bin/env bash
# Vendors the current working tree of lunar-lite as two extra "versions":
#   vendor/2.0.0        -> package lunar-lite-v2_0_0        (default features: hybrid)
#   vendor/2.0.0-table  -> package lunar-lite-v2_0_0_table  (used with default-features = false)
# Two package names keep Cargo from unifying their features.
set -euo pipefail
HERE="$(cd "$(dirname "$0")/.." && pwd)"
REPO="$(git -C "$HERE" rev-parse --show-toplevel)"
for label in 2.0.0 2.0.0-table; do
  dest="$HERE/vendor/$label"; rm -rf "$dest"; mkdir -p "$dest"
  cp -R "$REPO/src" "$REPO/data" "$REPO/build.rs" "$REPO/Cargo.toml" "$dest/"
  name="lunar-lite-v$(echo "$label" | tr '.-' '__')"
  python3 -I - "$dest/Cargo.toml" "$name" <<'PY'
import re, sys
path, name = sys.argv[1], sys.argv[2]
text = open(path).read()
text = re.sub(r'(?m)^name = "lunar-lite"$', f'name = "{name}"', text, count=1)
# Sections that only make sense at the repository root.
for section in ('dev-dependencies', 'workspace', 'profile.wheel'):
    text = re.sub(rf'(?ms)^\[{re.escape(section)}\].*?(?=^\[|\Z)', '', text)
open(path, "w").write(text)
PY
  echo "vendored working tree as $label ($name)"
done
