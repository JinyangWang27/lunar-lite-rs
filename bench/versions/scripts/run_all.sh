#!/usr/bin/env bash
# Full pipeline. Run on an otherwise idle machine, on AC power.
#   scripts/run_all.sh            # everything
#   SKIP_CRITERION=1 scripts/...  # skip the ~6 min criterion run
set -euo pipefail
HERE="$(cd "$(dirname "$0")/.." && pwd)"
cd "$HERE"
[[ -d vendor/1.3.0 ]] || ./scripts/fetch.sh
./scripts/vendor_local.sh
mkdir -p results
{
  echo "date: $(date -u +%Y-%m-%dT%H:%M:%SZ)"
  echo "cpu: $(sysctl -n machdep.cpu.brand_string) ($(sysctl -n hw.perflevel0.physicalcpu) P + $(sysctl -n hw.perflevel1.physicalcpu 2>/dev/null || echo 0) E cores)"
  echo "memory: $(( $(sysctl -n hw.memsize) / 1073741824 )) GiB"
  echo "os: $(sw_vers -productName) $(sw_vers -productVersion) ($(uname -r))"
  echo "rustc: $(rustc -V)"
  echo "cargo: $(cargo -V)"
  echo "load before run: $(sysctl -n vm.loadavg)"
} > results/environment.txt

cargo build -q --release -p lunar-lite-version-bench --bins
./target/release/workloads > results/workloads.csv
./target/release/discrepancy results > /dev/null
[[ -s hko/hko.csv ]] || ./scripts/fetch_hko.sh
./target/release/oracle_check hko/hko.csv results/hko_runs.csv > results/hko_summary.csv

echo "kind,backend,workload,calls,allocs,bytes,peak_live_bytes,allocs_per_call,bytes_per_call" > results/alloc.csv
echo "kind,backend,maxrss_before_bytes,maxrss_after_bytes" > results/rss.csv
for b in none 0.1.0 0.2.0 0.3.0 0.3.1 0.3.2 0.3.3 1.0.0 1.1.0 1.2.0 1.2.1 1.3.0 1.4.0 1.4.0-table tyme; do
  ./target/release/alloc "$b" | tee >(grep '^alloc' >> results/alloc.csv) | grep '^rss' >> results/rss.csv
done

./scripts/measure_size.sh > /dev/null

if [[ -z "${SKIP_CRITERION:-}" ]]; then
  cargo bench -q -p lunar-lite-version-bench --bench convert -- --noplot 2>&1 | tee results/criterion_log.txt
fi
./scripts/run_coldstart.sh
echo "load after run: $(sysctl -n vm.loadavg)" >> results/environment.txt
python3 -I scripts/collect.py "$HERE"
