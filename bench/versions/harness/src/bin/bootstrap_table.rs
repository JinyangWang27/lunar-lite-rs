//! One-off bootstrap for `data/lunar_table/lunar_years.txt`: month starts from
//! lunar-lite 1.3.0 (the pure astronomical backend) plus the HKO corrections in
//! `data/lunar_table/corrections.txt`. The crate's own
//! `table::tests::table_matches_astronomical_backend_plus_corrections` test is
//! the canonical generator and re-derives the same file independently.
//!
//! `bootstrap_table <corrections.txt> <out lunar_years.txt>`
use std::collections::BTreeMap;
use std::fmt::Write as _;

use lunar_lite_version_bench::{Backend, Lunar, Solar, V1_3_0, civil_from_days, days_from_civil};

fn main() {
    let mut args = std::env::args().skip(1);
    let (corrections, out) = (args.next().unwrap(), args.next().unwrap());
    let mut overrides = BTreeMap::new();
    for line in std::fs::read_to_string(corrections).unwrap().lines() {
        let line = line.split('#').next().unwrap().trim();
        if line.is_empty() {
            continue;
        }
        let f: Vec<&str> = line.split_whitespace().collect();
        let d: Vec<i32> = f[3].split('-').map(|x| x.parse().unwrap()).collect();
        let key = (f[0].parse::<i32>().unwrap(), f[1].parse::<u8>().unwrap(), f[2] == "1");
        overrides.insert(key, days_from_civil(Solar { year: d[0], month: d[1] as u8, day: d[2] as u8 }));
    }
    // Month starts, in order, for lunar years 1850..=2151.
    let mut starts: Vec<((i32, u8, bool), i64)> = Vec::new();
    let lo = days_from_civil(Solar { year: 1850, month: 1, day: 1 });
    let hi = days_from_civil(Solar { year: 2152, month: 3, day: 1 });
    for d in lo..=hi {
        let l: Lunar = V1_3_0::s2l(civil_from_days(d)).unwrap();
        if l.day == 1 && (1850..=2151).contains(&l.year) {
            starts.push(((l.year, l.month, l.leap), d));
        }
    }
    let mut used = 0;
    for (key, start) in starts.iter_mut() {
        if let Some(&fixed) = overrides.get(key) {
            assert_eq!((fixed - *start).abs(), 1, "{key:?}: corrections move a month by exactly one day");
            *start = fixed;
            used += 1;
        }
    }
    assert_eq!(used, overrides.len(), "every correction must match a month");
    let mut text = String::from(HEADER);
    for year in 1850..=2150 {
        let months: Vec<usize> = (0..starts.len()).filter(|&i| starts[i].0.0 == year).collect();
        let next = months.last().unwrap() + 1;
        let new_year = civil_from_days(starts[months[0]].1);
        let leap = months.iter().find(|&&i| starts[i].0.2).map_or(0, |&i| starts[i].0.1);
        write!(text, "{year} {:02}-{:02} {leap:>2}", new_year.month, new_year.day).unwrap();
        for &i in &months {
            let end = if i + 1 < next { starts[i + 1].1 } else { starts[next].1 };
            write!(text, " {}", end - starts[i].1).unwrap();
        }
        text.push('\n');
    }
    std::fs::write(out, text).unwrap();
}

const HEADER: &str = "\
# Lunar years 1850..=2150, one row per year. Generated; do not edit by hand.
#
# Source: lunar-lite's astronomical backend (tyme4rs-compatible) with the
# historical corrections in corrections.txt applied. Regenerate with
#   LUNAR_LITE_REGENERATE_TABLE=1 cargo test --lib table::tests
# which also verifies this file against the astronomical backend.
#
# Columns: lunar year, Gregorian date of lunar New Year (MM-DD, same year),
# leap month (0 = none), then the length in days of every month in calendar
# order, the leap month directly after its regular month.
#
";
