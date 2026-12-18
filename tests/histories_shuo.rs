//! The first days of lunar months (朔) that the official histories record,
//! against lunar-lite.
//!
//! `tools/histories-shuo/generate.py` reads every "某月某干支朔" in the 本纪 of
//! 23 of the histories whose date could be read, in lunar years 1-1911, from
//! a pinned revision of the Hugging Face dataset
//! JinyangWang27/chinese-official-histories, and writes them to
//! `target/histories_shuo.csv` (or `$HISTORIES_SHUO_CSV`); they are not
//! committed. `tests/fixtures/histories_shuo_exceptions.csv` lists the records lunar-lite
//! disagrees with, each with a reason: another regime's calendar, a month the
//! sources dispute, a likely error in the text, and so on. Every other record
//! must give the first day's 干支, and every listed one must still differ, so
//! the list cannot go stale.
//!
//! These years are in the built-in table, so the test runs in the table-only
//! build too. Without the generated file the record tests are skipped, unless
//! `HISTORIES_SHUO_REQUIRED` is set, as in CI's "Official histories" job,
//! which runs the generator first.

mod common;

use std::collections::{BTreeMap, HashSet};

use common::{data_lines, jdn};
use lunar_lite::{LunarDate, SolarDate, StemBranch, lunar_to_solar};

/// `book,juan,year,month,leap,stem_branch`: the fields that identify a record.
type Key<'a> = [&'a str; 6];

struct Record<'a> {
    key: Key<'a>,
    date: LunarDate,
    text: &'a str,
}

/// The records written by the generator, or `None` (with a note) if it has
/// not been run.
fn records() -> Option<Vec<Record<'static>>> {
    let path = std::env::var("HISTORIES_SHUO_CSV").unwrap_or_else(|_| {
        concat!(env!("CARGO_MANIFEST_DIR"), "/target/histories_shuo.csv").into()
    });
    let text = match std::fs::read_to_string(&path) {
        Ok(text) => text,
        Err(e) if std::env::var_os("HISTORIES_SHUO_REQUIRED").is_some() => panic!("{path}: {e}"),
        Err(_) => {
            eprintln!(
                "skipped: no {path}; run `uv run tools/histories-shuo/generate.py CACHE_DIR` first"
            );
            return None;
        }
    };
    let text: &'static str = Box::leak(text.into_boxed_str());
    let records = data_lines(text)
        .map(|line| {
            let f: Vec<&str> = line.splitn(7, ',').collect();
            let key = [f[0], f[1], f[2], f[3], f[4], f[5]];
            let date = LunarDate {
                year: f[2].parse().unwrap(),
                month: f[3].parse().unwrap(),
                day: 1,
                is_leap_month: f[4] == "1",
            };
            Record {
                key,
                date,
                text: f[6],
            }
        })
        .collect();
    Some(records)
}

/// Exceptions by key, with their reasons.
fn exceptions() -> BTreeMap<Key<'static>, &'static str> {
    data_lines(include_str!("fixtures/histories_shuo_exceptions.csv"))
        .map(|line| {
            let f: Vec<&str> = line.split(',').collect();
            ([f[0], f[1], f[2], f[3], f[4], f[5]], f[6])
        })
        .collect()
}

/// The 干支 index of a day, with 甲子 = 0.
fn day_cycle_index(day: SolarDate) -> usize {
    // JDN 11 was a 甲子 day.
    ((jdn(day) + 49) % 60) as usize
}

/// The 干支 of the first day of a lunar month in lunar-lite, or `None` if the
/// month does not exist there (such as a leap month in a year without one).
fn first_day_stem_branch(date: LunarDate) -> Option<String> {
    let day = lunar_to_solar(date).ok()?;
    Some(StemBranch::from_cycle_index(day_cycle_index(day)).to_string())
}

#[test]
fn day_cycle_index_of_a_known_day() {
    // 2000-01-01 was a 戊午 day.
    let day = SolarDate {
        year: 2000,
        month: 1,
        day: 1,
    };
    assert_eq!(
        StemBranch::from_cycle_index(day_cycle_index(day)).to_string(),
        "戊午"
    );
}

#[cfg(feature = "astronomical")]
#[test]
fn day_cycle_index_matches_the_day_pillar() {
    use common::days;
    use lunar_lite::four_pillars_from_solar_date;
    let first = SolarDate {
        year: 1,
        month: 2,
        day: 12,
    };
    let last = SolarDate {
        year: 1911,
        month: 12,
        day: 31,
    };
    for day in days(first, last).step_by(97) {
        let pillar = four_pillars_from_solar_date(day, 6).unwrap().daily;
        assert_eq!(pillar.cycle_index(), day_cycle_index(day), "{day:?}");
    }
}

#[test]
fn every_record_matches_or_is_an_exception() {
    let Some(records) = records() else { return };
    let exceptions = exceptions();
    let mut unexpected = Vec::new();
    let mut matched_exceptions = HashSet::new();
    for record in &records {
        let lite = first_day_stem_branch(record.date);
        let matches = lite.as_deref() == Some(record.key[5]);
        match (matches, exceptions.contains_key(&record.key)) {
            (true, false) => {}
            (false, true) => {
                matched_exceptions.insert(record.key);
            }
            (true, true) => panic!("{:?} is listed as an exception but matches", record.key),
            (false, false) => unexpected.push(format!(
                "{} {} {}: lunar-lite {}",
                record.key.join(","),
                record.text,
                record.key[5],
                lite.as_deref().unwrap_or("has no such month"),
            )),
        }
    }
    assert!(
        unexpected.is_empty(),
        "{} records differ:\n{}",
        unexpected.len(),
        unexpected.join("\n")
    );
    let stale: Vec<_> = exceptions
        .keys()
        .filter(|k| !matched_exceptions.contains(*k))
        .collect();
    assert!(stale.is_empty(), "exceptions without a record: {stale:?}");
}

#[test]
fn counts() {
    let Some(records) = records() else { return };
    let exceptions = exceptions();
    let excepted = records
        .iter()
        .filter(|r| exceptions.contains_key(&r.key))
        .count();
    assert_eq!(records.len(), 4160);
    assert_eq!(excepted, 243);
    assert_eq!(records.len() - excepted, 3917);
    let mut by_reason = BTreeMap::new();
    for reason in exceptions.values() {
        *by_reason.entry(*reason).or_insert(0) += 1;
    }
    for reason in by_reason.keys() {
        assert!(
            [
                "regime", "liao-jin", "disputed", "one-day", "char", "month", "year", "text"
            ]
            .contains(reason),
            "unknown reason {reason}"
        );
    }
}
