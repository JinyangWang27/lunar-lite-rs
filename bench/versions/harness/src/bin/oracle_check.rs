//! Compares every backend against an external day-by-day reference CSV
//! (`solar,lunar_year,lunar_month,lunar_day,leap`), e.g. the Hong Kong
//! Observatory tables parsed by `scripts/hko_parse.py`.
//!
//! `oracle_check <reference.csv> <out.csv>` prints a per-backend summary and
//! writes every run of consecutive disagreeing days to `<out.csv>`.
use std::fmt::Write as _;
use std::fs;

use lunar_lite_version_bench::{ENTRIES, Lunar, Solar};

fn main() {
    let mut args = std::env::args().skip(1);
    let (src, out) = (args.next().expect("reference csv"), args.next().expect("out csv"));
    let text = fs::read_to_string(src).unwrap();
    let rows: Vec<(Solar, Lunar)> = text
        .lines()
        .skip(1)
        .map(|line| {
            let f: Vec<&str> = line.split(',').collect();
            let s: Vec<i32> = f[0].split('-').map(|x| x.parse().unwrap()).collect();
            (
                Solar { year: s[0], month: s[1] as u8, day: s[2] as u8 },
                Lunar { year: f[1].parse().unwrap(), month: f[2].parse().unwrap(), day: f[3].parse().unwrap(), leap: f[4] == "1" },
            )
        })
        .collect();
    println!("backend,days,mismatching_days,mismatch_runs,l2s_mismatches");
    let mut csv = String::from("backend,first_solar,last_solar,days,backend_at_first,reference_at_first\n");
    for e in ENTRIES {
        let (mut bad, mut l2s_bad, mut nruns) = (0, 0, 0);
        let mut run: Option<(usize, usize)> = None;
        let flush = |run: &mut Option<(usize, usize)>, csv: &mut String, n: &mut usize| {
            if let Some((a, b)) = run.take() {
                let got = (e.s2l_detail)(rows[a].0).map_or_else(|_| "Err".into(), |l| l.to_string());
                writeln!(csv, "{},{},{},{},{},{}", e.name, rows[a].0, rows[b].0, b - a + 1, got, rows[a].1).unwrap();
                *n += 1;
            }
        };
        for (i, &(s, l)) in rows.iter().enumerate() {
            if (e.l2s_detail)(l).ok() != Some(s) {
                l2s_bad += 1;
            }
            if (e.s2l_detail)(s).ok() != Some(l) {
                bad += 1;
                run = match run {
                    Some((a, b)) if b + 1 == i => Some((a, i)),
                    other => {
                        let mut other = other;
                        flush(&mut other, &mut csv, &mut nruns);
                        Some((i, i))
                    }
                };
            }
        }
        flush(&mut run, &mut csv, &mut nruns);
        println!("{},{},{bad},{nruns},{l2s_bad}", e.name, rows.len());
    }
    fs::write(out, csv).unwrap();
}
