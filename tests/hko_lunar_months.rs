//! The first day of every lunar month from 1901 to 2100, against the Hong
//! Kong Observatory's Gregorian-Lunar Calendar Conversion Tables
//! (`tests/fixtures/hko_lunar_months.csv`). lunar-lite follows the
//! Observatory in every month but one, including the eleven corrected months.
//! Runs with and without the `astronomical` feature.

mod common;

use common::{data_lines, from_jdn, jdn, parse_date};
use lunar_lite::{LunarDate, SolarDate, lunar_month_days, lunar_to_solar, solar_to_lunar};

/// The Observatory starts 2057's ninth month on 28 September; lunar-lite
/// starts it a day later. The new moon falls within moments of midnight, and
/// published calendars disagree (see `data/lunar_table/corrections.txt`).
const SEPTEMBER_2057: SolarDate = SolarDate {
    year: 2057,
    month: 9,
    day: 28,
};

#[test]
fn every_month_starts_on_the_observatory_date() {
    let months: Vec<_> = data_lines(include_str!("fixtures/hko_lunar_months.csv"))
        .map(|line| {
            let f: Vec<&str> = line.split(',').collect();
            let lunar = LunarDate {
                year: f[1].parse().unwrap(),
                month: f[2].parse().unwrap(),
                day: 1,
                is_leap_month: f[3] == "1",
            };
            let day = parse_date(f[0]);
            // lunar-lite's start for this month, so it gets every check below.
            let day = if day == SEPTEMBER_2057 {
                from_jdn(jdn(day) + 1)
            } else {
                day
            };
            (day, lunar)
        })
        .collect();
    assert_eq!(months.len(), 2474);
    let late = solar_to_lunar(SEPTEMBER_2057).unwrap();
    assert_eq!((late.year, late.month, late.day), (2057, 8, 30));
    for (day, lunar) in &months {
        assert_eq!(solar_to_lunar(*day).unwrap(), *lunar, "{day:?}");
        assert_eq!(lunar_to_solar(*lunar).unwrap(), *day, "{lunar:?}");
    }
    // Consecutive rows also pin every month's length.
    for pair in months.windows(2) {
        let ((first, m), (next, _)) = (pair[0], pair[1]);
        let days = lunar_month_days(m.year, m.month, m.is_leap_month).unwrap();
        assert_eq!(from_jdn(jdn(first) + days as i64), next, "{m:?}");
    }
}
