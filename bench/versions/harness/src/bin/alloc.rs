//! Heap allocations and peak RSS per backend.
//!
//! `alloc <backend>` runs every workload (repeated ×10 000, random, boundary,
//! both directions) for one backend under a counting global allocator and
//! prints one CSV row per workload. Inputs are generated *before* counting
//! starts. Run once per backend in a fresh process so `ru_maxrss` (printed
//! last, process-wide) reflects only that backend; `alloc none` gives the
//! harness's own baseline RSS.
use std::alloc::{GlobalAlloc, Layout, System};
use std::hint::black_box;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering::Relaxed};

use lunar_lite_version_bench as h;

struct Counting;
static ON: AtomicBool = AtomicBool::new(false);
static COUNT: AtomicUsize = AtomicUsize::new(0);
static BYTES: AtomicUsize = AtomicUsize::new(0);
static LIVE: AtomicUsize = AtomicUsize::new(0);
static PEAK: AtomicUsize = AtomicUsize::new(0);

unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 {
        if ON.load(Relaxed) {
            COUNT.fetch_add(1, Relaxed);
            BYTES.fetch_add(l.size(), Relaxed);
            let live = LIVE.fetch_add(l.size(), Relaxed) + l.size();
            PEAK.fetch_max(live, Relaxed);
        }
        unsafe { System.alloc(l) }
    }
    unsafe fn dealloc(&self, p: *mut u8, l: Layout) {
        if ON.load(Relaxed) {
            LIVE.fetch_sub(l.size().min(LIVE.load(Relaxed)), Relaxed);
        }
        unsafe { System.dealloc(p, l) }
    }
}
#[global_allocator]
static A: Counting = Counting;

fn measure(f: impl FnOnce()) -> (usize, usize, usize) {
    for a in [&COUNT, &BYTES, &LIVE, &PEAK] {
        a.store(0, Relaxed);
    }
    ON.store(true, Relaxed);
    f();
    ON.store(false, Relaxed);
    (COUNT.load(Relaxed), BYTES.load(Relaxed), PEAK.load(Relaxed))
}

fn maxrss_bytes() -> i64 {
    let mut ru: libc_rusage = unsafe { std::mem::zeroed() };
    unsafe { getrusage(0, &mut ru) };
    ru.ru_maxrss // bytes on macOS
}
#[repr(C)]
struct libc_rusage {
    ru_utime: [i64; 2],
    ru_stime: [i64; 2],
    ru_maxrss: i64,
    rest: [i64; 13],
}
unsafe extern "C" {
    fn getrusage(who: i32, usage: *mut libc_rusage) -> i32;
}

fn main() {
    let name = std::env::args().nth(1).expect("usage: alloc <backend>|none");
    let rs = h::REPEATED_SOLAR;
    let rl = h::repeated_lunar();
    let (random_s, random_l) = (h::random_solar(), h::random_lunar());
    let (bound_s, bound_l) = (h::boundary_solar(), h::boundary_lunar());
    let rss_before = maxrss_bytes();
    if name != "none" {
        let e = h::find(&name).expect("unknown backend");
        let rows: [(&str, usize, Box<dyn Fn()>); 6] = [
            ("s2l/repeated", 10_000, Box::new(|| for _ in 0..10_000 { black_box((e.s2l)(black_box(rs))); })),
            ("l2s/repeated", 10_000, Box::new(|| for _ in 0..10_000 { black_box((e.l2s)(black_box(rl))); })),
            ("s2l/random", random_s.len(), Box::new(|| for &d in &random_s { black_box((e.s2l)(black_box(d))); })),
            ("l2s/random", random_l.len(), Box::new(|| for &d in &random_l { black_box((e.l2s)(black_box(d))); })),
            ("s2l/boundary", bound_s.len(), Box::new(|| for &d in &bound_s { black_box((e.s2l)(black_box(d))); })),
            ("l2s/boundary", bound_l.len(), Box::new(|| for &d in &bound_l { black_box((e.l2s)(black_box(d))); })),
        ];
        for (w, n, f) in &rows {
            let (count, bytes, peak) = measure(f);
            println!("alloc,{},{w},{n},{count},{bytes},{peak},{:.3},{:.1}", e.name, count as f64 / *n as f64, bytes as f64 / *n as f64);
        }
    }
    println!("rss,{name},{},{}", rss_before, maxrss_bytes());
}
