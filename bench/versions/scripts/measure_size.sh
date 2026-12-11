#!/usr/bin/env bash
# Footprint of the minimal consumer, one build per backend, two profiles,
# native (aarch64-apple-darwin) and wasm32-unknown-unknown.
#
# results/size.csv columns:
#   target,profile,variant,file_bytes,section_bytes,text_bytes,const_bytes,max_rss_bytes
# - file_bytes: stripped artifact on disk (Mach-O is padded to 16 KiB pages,
#   so section_bytes is the precise figure for deltas).
# - section_bytes: sum of all section sizes (Mach-O, via `size -m`); for wasm
#   it equals file_bytes.
# - text_bytes / const_bytes: __TEXT,__text and __TEXT,__const (Mach-O only).
# - max_rss_bytes: peak RSS of one native run (`/usr/bin/time -l`).
# Incremental size = row − the `none` row of the same target/profile.
#
# results/rlib.csv: compiled .rlib size of each lunar-lite version (size-std
# profile, i.e. no LTO, so the rlib holds object code + metadata).
set -euo pipefail
HERE="$(cd "$(dirname "$0")/.." && pwd)"
cd "$HERE"
VARIANTS=(none v0_1_0 v0_2_0 v0_3_0 v0_3_1 v0_3_2 v0_3_3 v1_0_0 v1_1_0 v1_2_0 v1_2_1 v1_3_0 v1_4_0 v1_4_0_table tyme)
OUT="$HERE/results/size.csv"
echo "target,profile,variant,file_bytes,section_bytes,text_bytes,const_bytes,max_rss_bytes" > "$OUT"

macho_sections() { # prints: total text const
  size -m "$1" | awk '
    /^Segment __TEXT/ {seg="__TEXT"} /^Segment __DATA/ {seg="__DATA"} /^Segment __LINKEDIT/ {seg=""}
    /Section/ && seg != "" { n=$NF; total+=n; if ($2=="__text:") t=n; if ($2=="__const:" && seg=="__TEXT") c=n }
    END {print total+0, t+0, c+0}'
}

for profile in size-std size-min; do
  for v in "${VARIANTS[@]}"; do
    cargo build -q -p consumer --profile "$profile" --no-default-features --features "$v"
    bin="target/$profile/consumer"
    read -r total text const <<<"$(macho_sections "$bin")"
    rss=$( { /usr/bin/time -l "$bin" 2026 12 11 >/dev/null; } 2>&1 | awk '/maximum resident set size/ {print $1}')
    echo "aarch64-apple-darwin,$profile,$v,$(stat -f %z "$bin"),$total,$text,$const,$rss" >> "$OUT"

    cargo build -q -p consumer-wasm --target wasm32-unknown-unknown --profile "$profile" --no-default-features --features "$v"
    wasm="target/wasm32-unknown-unknown/$profile/consumer_wasm.wasm"
    w=$(stat -f %z "$wasm")
    echo "wasm32-unknown-unknown,$profile,$v,$w,$w,,," >> "$OUT"
    echo "built $profile $v"
  done
done

echo "version,rlib_bytes" > "$HERE/results/rlib.csv"
find target/size-std -name "liblunar_lite_v*.rlib" | while read -r f; do
  v=$(basename "$f" | sed -E 's/liblunar_lite_v([0-9]+)_([0-9]+)_([0-9]+)(_table)?-.*/\1.\2.\3\4/; s/_table/-table/')
  echo "$v,$(stat -f %z "$f")"
done | sort -t, -k1,1V >> "$HERE/results/rlib.csv"
column -s, -t "$OUT"; column -s, -t "$HERE/results/rlib.csv"
