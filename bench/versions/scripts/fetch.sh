#!/usr/bin/env bash
# Materialise every published lunar-lite release under vendor/<version>/.
#
# Source of truth: the repository's git tags (`git archive vX.Y.Z`). Versions
# without a tag (0.1.0) fall back to the crates.io release archive. Every
# version's crates.io .crate is also downloaded into crates/ so that (a) the
# published package size can be measured and (b) the tagged src/ tree can be
# checked against what consumers actually download.
#
# Each vendored copy gets its package renamed to `lunar-lite-vX_Y_Z`, because
# Cargo refuses two semver-compatible versions of one crate in one graph. Only
# the package name in Cargo.toml changes; no source file is touched.
set -euo pipefail
HERE="$(cd "$(dirname "$0")/.." && pwd)"
REPO="$(git -C "$HERE" rev-parse --show-toplevel)"
VERSIONS=(0.1.0 0.2.0 0.3.0 0.3.1 0.3.2 0.3.3 1.0.0 1.1.0 1.2.0 1.2.1 1.3.0)
mkdir -p "$HERE/vendor" "$HERE/crates" "$HERE/results"
# Written only after every release is vendored; run_all.sh refetches without it.
rm -f "$HERE/vendor/.complete"
: > "$HERE/results/provenance.csv"
echo "version,source,crate_bytes,src_matches_crates_io" > "$HERE/results/provenance.csv"

for v in "${VERSIONS[@]}"; do
  crate="$HERE/crates/lunar-lite-$v.crate"
  [[ -f "$crate" ]] || curl -sfL -A "lunar-lite-version-bench" -o "$crate" \
    "https://static.crates.io/crates/lunar-lite/lunar-lite-$v.crate"
  pub="$(mktemp -d)"; tar xzf "$crate" -C "$pub"; pub="$pub/lunar-lite-$v"

  dest="$HERE/vendor/$v"; rm -rf "$dest"; mkdir -p "$dest"
  if git -C "$REPO" rev-parse -q --verify "refs/tags/v$v" >/dev/null; then
    git -C "$REPO" archive "v$v" Cargo.toml src $( [[ -d "$pub/data" ]] && echo data ) $( [[ -f "$pub/build.rs" ]] && echo build.rs ) | tar x -C "$dest"
    source="git-tag v$v"
  else
    cp -R "$pub/src" "$dest/"; cp "$pub/Cargo.toml.orig" "$dest/Cargo.toml"
    [[ -d "$pub/data" ]] && cp -R "$pub/data" "$dest/"
    [[ -f "$pub/build.rs" ]] && cp "$pub/build.rs" "$dest/"
    source="crates.io"
  fi
  match=yes
  diff -rq "$dest/src" "$pub/src" >/dev/null || match=no
  [[ -d "$pub/data" ]] && { diff -rq "$dest/data" "$pub/data" >/dev/null || match=no; }

  # Rename the package; drop dev-dependencies (tyme4rs pin etc.) so they do not leak into the graph.
  tag="v${v//./_}"
  python3 -I - "$dest/Cargo.toml" "lunar-lite-$tag" <<'PY'
import re, sys
path, name = sys.argv[1], sys.argv[2]
text = open(path).read()
text = re.sub(r'(?m)^name = "lunar-lite"$', f'name = "{name}"', text, count=1)
text = re.sub(r'(?ms)^\[dev-dependencies\].*?(?=^\[|\Z)', '', text)
open(path, "w").write(text)
PY
  echo "$v,$source,$(stat -f %z "$crate"),$match" >> "$HERE/results/provenance.csv"
  echo "fetched $v ($source, src matches crates.io: $match)"
done
touch "$HERE/vendor/.complete"
