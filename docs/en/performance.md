<!-- The same numbers are in README.md and python/README.md: update all three
     together when the benchmarks are rerun. -->

# Speed and size

## Rust

Average time per conversion over 4,096 random dates between 1850 and 2150, on
an Apple M6:

| | lunar-lite 2.0 | lunar-lite 1.3 | tyme4rs 1.5 |
|---|---:|---:|---:|
| Solar → lunar | 7.4 ns | 5,365 ns | 39,984 ns |
| Lunar → solar | 7.9 ns | 4,726 ns | 23,294 ns |

Between 1850 and 2150 a conversion is a table lookup, with no heap allocation.
Dates outside that range use the astronomical model and take microseconds.
tyme4rs is a much broader calendar library, so this compares only the
conversion. To run it yourself, see
[`bench/versions`](https://github.com/JinyangWang27/lunar-lite-rs/tree/main/bench/versions).

## Python

Time for one solar-to-lunar conversion, on an Apple M6 with Python 3.15:

| Package | Version | Random dates | Consecutive days |
|---|---|---:|---:|
| lunar-lite | 0.1.0 | 0.19 µs | 0.18 µs |
| lunardate | 0.3.1 | 2.21 µs | 2.63 µs |
| zhdate | 0.1 | 4.27 µs | 4.09 µs |
| sxtwl | 2.0.7 | 80.34 µs | 0.35 µs |
| lunar_python | 1.5.0 | 1,197.91 µs | 284.56 µs |

Random dates are 1,000 days between 1901 and 2099; consecutive days are the
1,000 from 1 January 2024. `sxtwl` and `lunar_python` are much faster on
consecutive days because they reuse work from the previous date. Both, like
lunar-lite, do more than convert dates, so this compares only the conversion.
To run it yourself, from `python/` in the repository:

```sh
uv run --group bench bench/bench_solar_to_lunar.py
```

## Size

If you only convert dates in lunar years 1850–2150 (solar dates 1850-02-12 to
2151-02-15), as an input method or a calendar widget does, turn off the default
features to use only the table:

```toml
[dependencies]
lunar-lite = { version = "2", default-features = false }
```

| | Default | Table-only |
|---|---|---|
| Date conversion | solar years 1–9999 | lunar years 1850–2150 (1850-02-12 to 2151-02-15) |
| Leap months, stem-branch years, 时辰 | ✓ | ✓ |
| Four pillars, solar terms | ✓ | – |
| Added to a native binary¹ | 100 KB | 2.4 KB |
| Added to WebAssembly¹ | 131 KB | 17 KB |

¹ For a minimal program that only calls `solar_to_lunar`, built for size.
