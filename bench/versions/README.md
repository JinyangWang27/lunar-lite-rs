# Cross-version benchmark harness

Benchmarks every published `lunar-lite` release against the others, with
`tyme4rs` 1.5.0 as an external baseline. It is a standalone Cargo workspace:
it is not part of the published crate, and it never touches `src/`.

`scripts/run_all.sh` writes raw measurements to `results/`, and the write-up goes in `REPORT.md`. Both are git-ignored: they are tied to one machine and one run, so regenerate them locally.

## Layout

| Path | What |
|---|---|
| `scripts/fetch.sh` | Puts each release in `vendor/<version>/`: from its git tag (`git archive`), or from the crates.io archive if there is no tag (0.1.0). Checks each tag's `src/` and `data/` against the published `.crate`. Renames each package to `lunar-lite-vX_Y_Z` so that Cargo can link all of them together. |
| `harness/src/lib.rs` | One `Backend` trait for every version, plus deterministic workloads (repeated, random, boundary). |
| `harness/benches/convert.rs` | Criterion: steady-state latency and throughput for each direction × workload × backend. |
| `harness/src/bin/coldstart.rs` | Timing of the first call in a fresh process, the second call, and steady state. |
| `harness/src/bin/alloc.rs` | Heap allocations through a counting global allocator. Peak RSS comes from the consumer runs in `measure_size.sh`. |
| `harness/src/bin/discrepancy.rs` | Compares outputs across the whole common range and the full lunar grid, plus policy-edge probes. |
| `consumer/`, `consumer-wasm/` | Minimal consumer that does what MSIME does: one `solar_to_lunar` on a runtime date. One feature per version. `none` is the baseline. |
| `scripts/measure_size.sh` | Native and wasm footprint in two profiles, plus `.rlib` sizes. |
| `scripts/run_coldstart.sh` | Runs the cold-start probe in interleaved fresh processes. |
| `scripts/collect.py` | Summarises the Criterion and cold-start raw data as CSV. |
| `scripts/run_all.sh` | The whole pipeline. |

## Running

```sh
cd bench/versions
./scripts/fetch.sh          # once; needs network for crates.io
./scripts/vendor_local.sh   # vendors this working tree as 2.0.0 / 2.0.0-table (re-run after edits)
./scripts/run_all.sh        # ~10 min; run on an idle machine on AC power
# or individual steps:
cargo bench -p lunar-lite-version-bench --bench convert -- 's2l/repeated'
cargo run --release -p lunar-lite-version-bench --bin discrepancy -- results
ROUNDS=100 ./scripts/run_coldstart.sh
```

`rustup target add wasm32-unknown-unknown` is needed for the wasm sizes.

## Fairness rules

- All versions are built in one workspace with one profile per measurement:
  `release` = opt-level 3, fat LTO, 1 codegen unit. They use the same rustc and run on the same machine, and the backends alternate within each run.
- Every backend gets identical inputs through an identical call shape (`fn(Solar) -> Option<Lunar>`).
  Inputs and results go through `std::hint::black_box`.
- Workloads only use inputs that **every** backend accepts, so no backend is timed on an error path:
  - **repeated**: one input, called over and over: today's date, which is what MSIME converts.
  - **random**: 4096 dates drawn uniformly from the common range (1850-02-12..=2150-12-31) with a fixed seed.
  - **boundary**: about 2.5k dates on the first and last days of leap months and their neighbouring months, lunar New Year's Eve and Day, and solar Dec 31, Jan 1, Feb 28/29 and Mar 1.
- Footprint profiles:
  - `size-std` is cargo's default release, stripped.
  - `size-min` is the same as MSIME's `wasm-release` profile: `opt-level="z"`, fat LTO, 1 codegen unit, `panic=abort`, stripped.

## Adding a version

Add it to `VERSIONS` in `fetch.sh`, to the `lunar_lite_backends!`, `ENTRIES` and
`for_each_backend!` lists in `harness/src/lib.rs`, to both consumer manifests and
`consumer/src/convert.rs`, and to the backend lists in the scripts.
