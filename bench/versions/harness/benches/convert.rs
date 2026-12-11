//! Steady-state latency and throughput of every backend on identical workloads.
//!
//! Groups (`<op>/<workload>`, one benchmark per backend in each):
//! - `*/repeated`: one call on the same input (MSIME's real pattern: today's date).
//! - `*/random`: 4096 uniformly random dates in the common supported range.
//! - `*/boundary`: leap-month edges, lunar New Year, solar year/Feb edges.
//!
//! Every input and every result goes through `black_box`.
use std::hint::black_box;
use std::time::Duration;

use criterion::{BenchmarkGroup, Criterion, Throughput, criterion_group, criterion_main, measurement::WallTime};
use lunar_lite_version_bench::{self as h, Backend, Lunar, Solar};

fn s2l_one<B: Backend>(g: &mut BenchmarkGroup<'_, WallTime>, input: Solar) {
    g.bench_function(B::NAME, |b| b.iter(|| B::s2l(black_box(input))));
}
fn l2s_one<B: Backend>(g: &mut BenchmarkGroup<'_, WallTime>, input: Lunar) {
    g.bench_function(B::NAME, |b| b.iter(|| B::l2s(black_box(input))));
}
fn s2l_many<B: Backend>(g: &mut BenchmarkGroup<'_, WallTime>, inputs: &[Solar]) {
    g.bench_function(B::NAME, |b| {
        b.iter(|| {
            for &d in inputs {
                black_box(B::s2l(black_box(d)));
            }
        })
    });
}
fn l2s_many<B: Backend>(g: &mut BenchmarkGroup<'_, WallTime>, inputs: &[Lunar]) {
    g.bench_function(B::NAME, |b| {
        b.iter(|| {
            for &d in inputs {
                black_box(B::l2s(black_box(d)));
            }
        })
    });
}

fn configure<'a>(c: &'a mut Criterion, name: &str, elements: usize) -> BenchmarkGroup<'a, WallTime> {
    let mut g = c.benchmark_group(name);
    g.throughput(Throughput::Elements(elements as u64));
    g.warm_up_time(Duration::from_secs(1));
    g.measurement_time(Duration::from_secs(3));
    g.sample_size(100);
    g
}

fn benches(c: &mut Criterion) {
    let rs = h::REPEATED_SOLAR;
    let rl = h::repeated_lunar();
    let (random_s, random_l) = (h::random_solar(), h::random_lunar());
    let (bound_s, bound_l) = (h::boundary_solar(), h::boundary_lunar());

    let mut g = configure(c, "s2l/repeated", 1);
    macro_rules! go { ($b:ty) => { s2l_one::<$b>(&mut g, rs) }; }
    h::for_each_backend!(go);
    g.finish();

    let mut g = configure(c, "l2s/repeated", 1);
    macro_rules! go { ($b:ty) => { l2s_one::<$b>(&mut g, rl) }; }
    h::for_each_backend!(go);
    g.finish();

    let mut g = configure(c, "s2l/random", random_s.len());
    macro_rules! go { ($b:ty) => { s2l_many::<$b>(&mut g, &random_s) }; }
    h::for_each_backend!(go);
    g.finish();

    let mut g = configure(c, "l2s/random", random_l.len());
    macro_rules! go { ($b:ty) => { l2s_many::<$b>(&mut g, &random_l) }; }
    h::for_each_backend!(go);
    g.finish();

    let mut g = configure(c, "s2l/boundary", bound_s.len());
    macro_rules! go { ($b:ty) => { s2l_many::<$b>(&mut g, &bound_s) }; }
    h::for_each_backend!(go);
    g.finish();

    let mut g = configure(c, "l2s/boundary", bound_l.len());
    macro_rules! go { ($b:ty) => { l2s_many::<$b>(&mut g, &bound_l) }; }
    h::for_each_backend!(go);
    g.finish();
}

criterion_group!(convert, benches);
criterion_main!(convert);
