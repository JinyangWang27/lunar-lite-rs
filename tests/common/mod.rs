//! Shared helpers for integration tests.
//!
//! The historical corrections live in `data/lunar_table/corrections.txt`, the
//! same file the lunar-year table is generated from, so tests and data cannot
//! drift apart.

#![allow(dead_code)]

use lunar_lite::{LunarDate, SolarDate, leap_month};

/// One documented correction: lunar month `(year, month, is_leap)` starts on
/// `first_day` (Hong Kong Observatory), one day away from tyme4rs 1.5.0.
#[derive(Debug, Clone, Copy)]
pub struct Correction {
    pub year: i32,
    pub month: u8,
    pub is_leap_month: bool,
    pub first_day: SolarDate,
    pub tyme_first_day: SolarDate,
}

fn parse_date(text: &str) -> SolarDate {
    let parts: Vec<i32> = text.split('-').map(|p| p.parse().unwrap()).collect();
    SolarDate {
        year: parts[0],
        month: parts[1] as u8,
        day: parts[2] as u8,
    }
}

pub fn corrections() -> Vec<Correction> {
    include_str!("../../data/lunar_table/corrections.txt")
        .lines()
        .filter_map(|line| {
            let (data, comment) = line.split_once('#').unwrap_or((line, ""));
            let fields: Vec<&str> = data.split_whitespace().collect();
            if fields.is_empty() {
                return None;
            }
            Some(Correction {
                year: fields[0].parse().unwrap(),
                month: fields[1].parse().unwrap(),
                is_leap_month: fields[2] == "1",
                first_day: parse_date(fields[3]),
                tyme_first_day: parse_date(comment.trim()),
            })
        })
        .collect()
}

/// The lunar month before a regular month `(year, month)`.
fn previous_month(year: i32, month: u8) -> (i32, u8, bool) {
    if month == 1 {
        let leap = leap_month(year - 1).unwrap();
        (year - 1, 12, leap == Some(12))
    } else {
        let leap = leap_month(year).unwrap();
        (year, month - 1, leap == Some(month - 1))
    }
}

/// Whether a lunar month's length or start differs from tyme4rs because of a
/// documented correction: the corrected month itself and the month before it.
pub fn month_differs_from_tyme(year: i32, month: u8, is_leap_month: bool) -> bool {
    corrections().iter().any(|c| {
        (c.year, c.month, c.is_leap_month) == (year, month, is_leap_month)
            || (!c.is_leap_month && previous_month(c.year, c.month) == (year, month, is_leap_month))
    })
}

pub fn date_differs_from_tyme(date: LunarDate) -> bool {
    month_differs_from_tyme(date.year, date.month, date.is_leap_month)
}
