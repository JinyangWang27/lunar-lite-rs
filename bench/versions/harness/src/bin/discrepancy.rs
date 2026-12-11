//! Conversion discrepancies across versions.
//!
//! Writes CSVs into the directory given as the first argument (default
//! `results/`):
//! - `s2l_classes.csv`: versions grouped by byte-identical solar→lunar output
//!   over the whole common range.
//! - `s2l_runs.csv`: every run of consecutive days where a backend disagrees
//!   with tyme4rs (the reference) or with 0.1.0 (what MSIME ships).
//! - `l2s_grid.csv`: per backend, over the full lunar grid (years in range,
//!   months 1..=12, leap and non-leap, days 1..=30): accepted/rejected counts
//!   and disagreements with tyme4rs.
//! - `roundtrip.csv`: per backend, `l2s(s2l(d)) != d` failures.
//! - `probes.csv`: raw results for policy-edge inputs outside the common range.
use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::fs;
use std::path::PathBuf;

use lunar_lite_version_bench::{self as h, ENTRIES, Entry, Lunar, Solar};

fn runs(days: &[Solar], differs: impl Fn(usize) -> bool) -> Vec<(usize, usize)> {
    let mut out: Vec<(usize, usize)> = Vec::new();
    for i in 0..days.len() {
        if differs(i) {
            match out.last_mut() {
                Some((_, end)) if *end + 1 == i => *end = i,
                _ => out.push((i, i)),
            }
        }
    }
    out
}

fn show<T: std::fmt::Display>(r: &Option<T>) -> String {
    r.as_ref().map_or("Err".into(), |v| v.to_string())
}

fn main() {
    let dir = PathBuf::from(std::env::args().nth(1).unwrap_or_else(|| "results".into()));
    fs::create_dir_all(&dir).unwrap();
    let days = h::common_solar_days();
    let (lo, hi) = h::common_solar_range();
    eprintln!("common range {lo}..={hi}: {} days", days.len());

    // ---- solar → lunar over the full common range
    let table: Vec<Vec<Option<Lunar>>> = ENTRIES.iter().map(|e| days.iter().map(|&d| (e.s2l)(d)).collect()).collect();
    let tyme = ENTRIES.len() - 1;
    let v010 = 0;

    let mut classes: BTreeMap<usize, Vec<&str>> = BTreeMap::new();
    'outer: for (i, e) in ENTRIES.iter().enumerate() {
        for (&rep, members) in classes.iter_mut() {
            if table[rep] == table[i] {
                members.push(e.name);
                continue 'outer;
            }
        }
        classes.insert(i, vec![e.name]);
    }
    let mut csv = String::from("class,members,days_differing_from_tyme,days_differing_from_0.1.0\n");
    for (n, (&rep, members)) in classes.iter().enumerate() {
        let vs = |r: usize| (0..days.len()).filter(|&k| table[rep][k] != table[r][k]).count();
        writeln!(csv, "{},{},{},{}", n + 1, members.join(" "), vs(tyme), vs(v010)).unwrap();
    }
    fs::write(dir.join("s2l_classes.csv"), &csv).unwrap();
    print!("{csv}");

    let mut csv = String::from("backend,reference,first_solar,last_solar,days,backend_at_first,reference_at_first,in_msime_window\n");
    let msime = (Solar { year: 1900, month: 1, day: 31 }, Solar { year: 2101, month: 1, day: 28 });
    for (i, e) in ENTRIES.iter().enumerate() {
        for (r, rname) in [(tyme, "tyme4rs-1.5.0"), (v010, "0.1.0")] {
            if r == i {
                continue;
            }
            for (a, b) in runs(&days, |k| table[i][k] != table[r][k]) {
                let inside = days[a] >= msime.0 && days[b] <= msime.1;
                writeln!(
                    csv,
                    "{},{},{},{},{},{},{},{}",
                    e.name, rname, days[a], days[b], b - a + 1, show(&table[i][a]), show(&table[r][a]), inside
                )
                .unwrap();
            }
        }
    }
    fs::write(dir.join("s2l_runs.csv"), &csv).unwrap();

    // ---- round trip on each backend's own output
    let mut csv = String::from("backend,checked,failures,first_failure\n");
    for (i, e) in ENTRIES.iter().enumerate() {
        let mut fails = 0;
        let mut first = String::new();
        for (k, &d) in days.iter().enumerate() {
            let back = table[i][k].and_then(|l| (e.l2s)(l));
            if back != Some(d) {
                if fails == 0 {
                    first = format!("{d} -> {} -> {}", show(&table[i][k]), show(&back));
                }
                fails += 1;
            }
        }
        writeln!(csv, "{},{},{},{}", e.name, days.len(), fails, first).unwrap();
    }
    fs::write(dir.join("roundtrip.csv"), &csv).unwrap();
    print!("{csv}");

    // ---- lunar → solar over the full lunar grid of the common lunar years
    // First full lunar year in range: the range may start exactly on New Year's Day.
    let start = table[tyme][0].unwrap();
    let first_year = if (start.month, start.day, start.leap) == (1, 1, false) { start.year } else { start.year + 1 };
    let last_year = table[tyme].last().unwrap().unwrap().year - 1;
    let mut grid = Vec::new();
    for year in first_year..=last_year {
        for month in 1..=12u8 {
            for leap in [false, true] {
                for day in 1..=30u8 {
                    grid.push(Lunar { year, month, day, leap });
                }
            }
        }
    }
    let results: Vec<Vec<Result<Solar, String>>> =
        ENTRIES.iter().map(|e| grid.iter().map(|&l| (e.l2s_detail)(l)).collect()).collect();
    // Index of the same lunar date without the leap flag (grid order: day fastest, then leap).
    let unleap = |k: usize| k - 30;
    let mut csv = String::from(
        "backend,lunar_years,grid_size,accepted,rejected,leap_flag_normalised_where_tyme_panics,\
         accepted_where_tyme_rejects_other,rejected_where_tyme_accepts,value_disagreements_vs_tyme,example\n",
    );
    let mut detail = String::from("backend,category,lunar,backend_result,tyme_result\n");
    for (i, e) in ENTRIES.iter().enumerate() {
        let ok = results[i].iter().filter(|r| r.is_ok()).count();
        let (mut normalised, mut extra_ok, mut extra_err, mut value) = (0, 0, 0, 0);
        let mut example = String::new();
        for (k, l) in grid.iter().enumerate() {
            let (a, b) = (&results[i][k], &results[tyme][k]);
            let category = match (a, b) {
                (Ok(x), Ok(y)) if x != y => {
                    value += 1;
                    "value"
                }
                // Normalisation: the backend maps a fake leap flag onto its own regular month.
                (Ok(x), Err(_)) if l.leap && results[i][unleap(k)].as_ref().ok() == Some(x) => {
                    normalised += 1;
                    continue; // documented normalisation policy, not worth listing row by row
                }
                (Ok(_), Err(_)) => {
                    extra_ok += 1;
                    "accepted_where_tyme_rejects"
                }
                (Err(_), Ok(_)) => {
                    extra_err += 1;
                    "rejected_where_tyme_accepts"
                }
                _ => continue,
            };
            {
                let fmt = |r: &Result<Solar, String>| match r {
                    Ok(s) => s.to_string(),
                    Err(m) => format!("Err({})", m.split(['{', '(']).next().unwrap_or("").trim()),
                };
                if example.is_empty() {
                    example = format!("{l}: {} vs {}", fmt(a), fmt(b)).replace(',', ";");
                }
                writeln!(detail, "{},{category},{},{},{}", e.name, l, fmt(a), fmt(b)).unwrap();
            }
        }
        writeln!(
            csv,
            "{},{first_year}..={last_year},{},{ok},{},{normalised},{extra_ok},{extra_err},{value},{example}",
            e.name,
            grid.len(),
            grid.len() - ok
        )
        .unwrap();
    }
    fs::write(dir.join("l2s_grid.csv"), &csv).unwrap();
    fs::write(dir.join("l2s_grid_disagreements.csv"), &detail).unwrap();
    print!("{csv}");

    // ---- policy-edge probes outside the common range
    let s = |year, month, day| Solar { year, month, day };
    let l = |year, month, day, leap| Lunar { year, month, day, leap };
    let solar_probes = [
        ("before table range", s(1800, 1, 1)),
        ("first common day - 1", s(1850, 2, 11)),
        ("after 0.x table range", s(2151, 1, 1)),
        ("after 1.4 table range", s(2151, 2, 16)),
        ("MSIME far-future test", s(2200, 6, 15)),
        ("year 1", s(1, 1, 1)),
        ("year 9999", s(9999, 12, 31)),
        ("year 0", s(0, 6, 1)),
        ("Gregorian reform gap", s(1582, 10, 10)),
        ("last Julian day", s(1582, 10, 4)),
        ("Julian-only leap day", s(1500, 2, 29)),
        ("not a leap day", s(1900, 2, 29)),
        ("impossible date", s(2023, 2, 30)),
        ("zero clock", s(0, 0, 0)),
    ];
    let lunar_probes = [
        ("before table range", l(1800, 1, 1, false)),
        ("after table range", l(2200, 1, 1, false)),
        ("leap flag on non-leap month", l(2024, 4, 1, true)),
        ("day 30 of 29-day month", l(2023, 1, 30, false)),
        ("leap month 2023-闰02", l(2023, 2, 1, true)),
        ("2033 leap month (闰11)", l(2033, 11, 1, true)),
        ("2033 leap month (old 闰07)", l(2033, 7, 1, true)),
        ("lunar year -1", l(-1, 11, 1, true)),
        ("lunar year 9999 month 12", l(9999, 12, 1, false)),
    ];
    let mut csv = String::from("kind,label,input,");
    csv += &ENTRIES.iter().map(|e| e.name).collect::<Vec<_>>().join(",");
    csv.push('\n');
    let cell = |r: String| r.replace(',', ";").replace('"', "");
    for (label, p) in solar_probes {
        let row: Vec<String> = ENTRIES
            .iter()
            .map(|e: &Entry| cell((e.s2l_detail)(p).map_or_else(|m| err_name(&m), |v| v.to_string())))
            .collect();
        writeln!(csv, "s2l,{label},{p},{}", row.join(",")).unwrap();
    }
    for (label, p) in lunar_probes {
        let row: Vec<String> = ENTRIES
            .iter()
            .map(|e: &Entry| cell((e.l2s_detail)(p).map_or_else(|m| err_name(&m), |v| v.to_string())))
            .collect();
        writeln!(csv, "l2s,{label},{p},{}", row.join(",")).unwrap();
    }
    fs::write(dir.join("probes.csv"), &csv).unwrap();
    print!("{csv}");
}

fn err_name(m: &str) -> String {
    if let Some(rest) = m.strip_prefix("panic: ") {
        return format!("panic({})", rest.chars().take(40).collect::<String>());
    }
    format!("Err({})", m.split([' ', '{', '(']).next().unwrap_or(m))
}
