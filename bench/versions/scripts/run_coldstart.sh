#!/usr/bin/env bash
# Cold-start samples: ROUNDS fresh processes per backend and direction,
# interleaved round-robin so drift (thermal, background load) hits all equally.
set -euo pipefail
HERE="$(cd "$(dirname "$0")/.." && pwd)"
ROUNDS="${ROUNDS:-300}"
BIN="$HERE/target/release/coldstart"
cargo build -q --release --manifest-path "$HERE/Cargo.toml" -p lunar-lite-version-bench --bin coldstart
OUT="$HERE/results/coldstart_raw.csv"
BACKENDS=(0.1.0 0.2.0 0.3.0 0.3.1 0.3.2 0.3.3 1.0.0 1.1.0 1.2.0 1.2.1 1.3.0 1.4.0 1.4.0-table tyme)
echo "backend,op,cold_ns,second_ns,steady_ns" > "$OUT"
for ((r = 0; r < ROUNDS; r++)); do
  for b in "${BACKENDS[@]}"; do
    for op in s2l l2s; do "$BIN" "$b" "$op" >> "$OUT"; done
  done
done
echo "wrote $OUT ($(($(wc -l < "$OUT") - 1)) rows)"
