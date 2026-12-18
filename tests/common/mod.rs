//! Shared helpers for integration tests.
//!
//! The historical corrections live in `data/lunar_table/corrections.txt`, the
//! same file the lunar-year table is generated from, so tests and data cannot
//! drift apart.

#![allow(dead_code)]

use lunar_lite::SolarDate;

/// One documented correction: lunar month `(year, month, is_leap)` starts on
/// `first_day` (Hong Kong Observatory), one day away from the model.
#[derive(Debug, Clone, Copy)]
pub struct Correction {
    pub year: i32,
    pub month: u8,
    pub is_leap_month: bool,
    pub first_day: SolarDate,
}

/// Parses `YYYY-MM-DD`.
pub fn parse_date(text: &str) -> SolarDate {
    let parts: Vec<i32> = text.split('-').map(|p| p.parse().unwrap()).collect();
    SolarDate {
        year: parts[0],
        month: parts[1] as u8,
        day: parts[2] as u8,
    }
}

/// Julian Day Number of a date, with lunar-lite's calendar: Julian before
/// 1582-10-15, Gregorian from then on.
pub fn jdn(date: SolarDate) -> i64 {
    let (y, m, d) = (date.year as i64, date.month as i64, date.day as i64);
    let a = (14 - m) / 12;
    let (yy, mm) = (y + 4800 - a, m + 12 * a - 3);
    let n = d + (153 * mm + 2) / 5 + 365 * yy + yy / 4;
    if (date.year, date.month, date.day) >= (1582, 10, 15) {
        n - yy / 100 + yy / 400 - 32045
    } else {
        n - 32083
    }
}

/// The inverse of [`jdn`].
pub fn from_jdn(j: i64) -> SolarDate {
    let (b, c) = if j < 2_299_161 {
        (0, j + 32082)
    } else {
        let a = j + 32044;
        let b = (4 * a + 3) / 146_097;
        (b, a - 146_097 * b / 4)
    };
    let d = (4 * c + 3) / 1461;
    let e = c - 1461 * d / 4;
    let m = (5 * e + 2) / 153;
    SolarDate {
        year: (100 * b + d - 4800 + m / 10) as i32,
        month: (m + 3 - 12 * (m / 10)) as u8,
        day: (e - (153 * m + 2) / 5 + 1) as u8,
    }
}

/// Every day from `first` to `last`, inclusive.
pub fn days(first: SolarDate, last: SolarDate) -> impl Iterator<Item = SolarDate> {
    (jdn(first)..=jdn(last)).map(from_jdn)
}

/// Data lines of a fixture: `#` comments and blank lines removed.
pub fn data_lines(text: &str) -> impl Iterator<Item = &str> {
    text.lines()
        .map(|line| line.split('#').next().unwrap().trim())
        .filter(|line| !line.is_empty())
}

pub fn corrections() -> Vec<Correction> {
    include_str!("../../data/lunar_table/corrections.txt")
        .lines()
        .filter_map(|line| {
            let fields: Vec<&str> = line.split('#').next().unwrap().split_whitespace().collect();
            if fields.is_empty() {
                return None;
            }
            Some(Correction {
                year: fields[0].parse().unwrap(),
                month: fields[1].parse().unwrap(),
                is_leap_month: fields[2] == "1",
                first_day: parse_date(fields[3]),
            })
        })
        .collect()
}
