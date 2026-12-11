//! First-call latency in a fresh process versus steady state.
//!
//! `coldstart <backend> <s2l|l2s>` performs, in a brand-new process:
//! 1. one timed call on MSIME's input (today's date) — the cold call: the
//!    backend's code and tables have never been touched in this process;
//! 2. one more timed call on the same input — the second call;
//! 3. 20 000 calls on the same input timed as a batch — steady state.
//!
//! It prints `backend,op,cold_ns,second_ns,steady_ns`. `scripts/run_coldstart.sh`
//! runs this hundreds of times per backend, interleaving backends, and keeps
//! every row. Timer: `Instant` (mach_absolute_time, ~41.7 ns resolution).
use std::hint::black_box;
use std::time::Instant;

use lunar_lite_version_bench as h;

fn main() {
    let mut args = std::env::args().skip(1);
    let e = h::find(&args.next().expect("backend")).expect("unknown backend");
    let op = args.next().expect("s2l|l2s");
    // Computed without touching any backend, so the first backend call stays cold.
    let rs = h::REPEATED_SOLAR;
    let rl = h::Lunar { year: 2026, month: 11, day: 3, leap: false };
    let call = |n: u32| {
        let t = Instant::now();
        for _ in 0..n {
            if op == "s2l" {
                black_box((e.s2l)(black_box(rs)));
            } else {
                black_box((e.l2s)(black_box(rl)));
            }
        }
        t.elapsed().as_nanos() as f64 / n as f64
    };
    let cold = call(1);
    let second = call(1);
    let steady = call(20_000);
    println!("{},{op},{cold:.0},{second:.0},{steady:.2}", e.name);
}
