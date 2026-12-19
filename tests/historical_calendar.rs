#![cfg(feature = "astronomical")]

//! The first day of every lunar month from 1 CE to 1911, against the
//! historical calendar in `tests/fixtures/historical_months.csv` (sanmiao's
//! lunar table, kept where Yuk Tung Liu's ChineseCalendar agrees; see
//! `tools/historical-fixtures/generate.py`).
//!
//! lunar-lite's table for lunar years 1-1911 is made from this calendar
//! (`data/lunar_table/historical_years.txt`), so every month starts on the
//! same day. The months also have the same numbers, except in the 改正朔
//! years, where lunar-lite numbers months as 建寅 months.

mod common;

use common::{data_lines, from_jdn, jdn, parse_date};
use lunar_lite::{LunarDate, SolarDate, solar_to_lunar};

/// `(first_day, expected lunar date of that day)` for every fixture row.
fn historical_months() -> Vec<(SolarDate, LunarDate)> {
    data_lines(include_str!("fixtures/historical_months.csv"))
        .map(|line| {
            let f: Vec<&str> = line.split(',').collect();
            let lunar = LunarDate {
                year: f[1].parse().unwrap(),
                month: f[2].parse().unwrap(),
                day: 1,
                is_leap_month: f[3] == "1",
            };
            (parse_date(f[0]), lunar)
        })
        .collect()
}

fn show(d: LunarDate) -> String {
    let leap = if d.is_leap_month { "闰" } else { "" };
    format!("{}/{leap}{}/{}", d.year, d.month, d.day)
}

#[test]
fn fixture_is_sorted_and_covers_1_to_1911() {
    let months = historical_months();
    assert_eq!(months.len(), 23_451);
    assert!(months.windows(2).all(|w| jdn(w[0].0) < jdn(w[1].0)));
    assert_eq!(months[0].0.year, 1);
    assert_eq!(months.last().unwrap().0.year, 1911);
}

/// Years numbered otherwise at the time (改正朔): 新 (9-23), 魏 景初
/// (237-239), 武周 (690-700) and 唐肃宗 (762).
fn renumbered(year: i32) -> bool {
    matches!(year, 9..=23 | 237..=239 | 690..=700 | 762)
}

#[test]
fn every_month_starts_on_the_historical_first_day() {
    let mut renumbered_months = 0;
    for (day, expected) in historical_months() {
        let lite = solar_to_lunar(day).unwrap();
        let previous = solar_to_lunar(from_jdn(jdn(day) - 1)).unwrap();
        assert!(
            lite.day == 1 && previous.day >= 28,
            "{day:?}: {}",
            show(lite)
        );
        if renumbered(expected.year) {
            renumbered_months += (lite != expected) as u32;
        } else {
            assert_eq!(lite, expected, "{day:?}: {}", show(lite));
        }
    }
    assert_eq!(renumbered_months, 259);
}

/// Months where sanmiao and Liu disagree but the evidence settles the first
/// day (each row of the file gives it).
#[test]
fn resolved_months_start_on_the_settled_day() {
    let rows: Vec<_> = data_lines(include_str!(
        "../tools/historical-fixtures/data/resolved.csv"
    ))
    .collect();
    assert_eq!(rows.len(), 9);
    for line in rows {
        let f: Vec<&str> = line.split(',').collect();
        let first = LunarDate {
            year: f[1].parse().unwrap(),
            month: f[2].parse().unwrap(),
            day: 1,
            is_leap_month: f[3] == "1",
        };
        assert_eq!(solar_to_lunar(parse_date(f[0])).unwrap(), first, "{line}");
    }
}

#[test]
fn jdn_round_trips_across_the_supported_range() {
    let first = SolarDate {
        year: 1,
        month: 1,
        day: 1,
    };
    assert_eq!(jdn(first), 1_721_424);
    let y2k = SolarDate {
        year: 2000,
        month: 1,
        day: 1,
    };
    assert_eq!(jdn(y2k), 2_451_545);
    // The Gregorian reform: 1582-10-04 is followed by 1582-10-15.
    let reform = SolarDate {
        year: 1582,
        month: 10,
        day: 4,
    };
    let next = SolarDate {
        year: 1582,
        month: 10,
        day: 15,
    };
    assert_eq!(from_jdn(jdn(reform) + 1), next);
    for j in (jdn(first)..5_373_484).step_by(997) {
        assert_eq!(jdn(from_jdn(j)), j);
    }
}
