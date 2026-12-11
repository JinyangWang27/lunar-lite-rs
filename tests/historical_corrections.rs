//! The documented historical corrections (`data/lunar_table/corrections.txt`).
//!
//! Eleven lunar months between 1906 and 1957 start on the date published by
//! the Hong Kong Observatory's Gregorian-Lunar Calendar Conversion Tables,
//! where the tyme4rs-compatible astronomical model starts them one day off.
//! These tests pin both sides: lunar-lite follows the published calendar, and
//! tyme4rs (the oracle used everywhere else) is exactly one day away. They run
//! with and without the `astronomical` feature; the table answers both.

mod common;

use lunar_lite::{LunarDate, SolarDate, lunar_to_solar, solar_to_lunar};
use tyme4rs::tyme::lunar::LunarDay;

/// Days since 1970-01-01, proleptic Gregorian (all dates here are post-1900).
fn day_number(d: SolarDate) -> i64 {
    let (m, day) = (d.month as i64, d.day as i64);
    let y = d.year as i64 - if m <= 2 { 1 } else { 0 };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let doy = (153 * ((m + 9) % 12) + 2) / 5 + day - 1;
    era * 146_097 + yoe * 365 + yoe / 4 - yoe / 100 + doy - 719_468
}

fn day_before(date: SolarDate) -> SolarDate {
    let target = day_number(date) - 1;
    let mut d = SolarDate {
        year: date.year - 1,
        month: 12,
        day: 1,
    };
    while day_number(d) < target {
        d = if d.day < 28 {
            SolarDate {
                day: d.day + 1,
                ..d
            }
        } else {
            // Step through month ends by probing the next calendar day.
            let candidates = [
                SolarDate {
                    day: d.day + 1,
                    ..d
                },
                SolarDate {
                    month: d.month % 12 + 1,
                    day: 1,
                    year: d.year + (d.month / 12) as i32,
                },
            ];
            *candidates
                .iter()
                .find(|c| {
                    day_number(**c) == day_number(d) + 1
                        && c.day <= 31
                        && solar_to_lunar(**c).is_ok()
                })
                .unwrap()
        };
    }
    d
}

#[test]
fn there_are_eleven_corrections_all_before_1958() {
    let corrections = common::corrections();
    assert_eq!(corrections.len(), 11);
    assert!(corrections.iter().all(|c| (1906..=1957).contains(&c.year)));
}

#[test]
fn corrected_months_start_on_the_published_date() {
    for c in common::corrections() {
        let first = LunarDate {
            year: c.year,
            month: c.month,
            day: 1,
            is_leap_month: c.is_leap_month,
        };
        assert_eq!(lunar_to_solar(first).unwrap(), c.first_day, "{c:?}");
        assert_eq!(solar_to_lunar(c.first_day).unwrap(), first, "{c:?}");
        // The day before is the last day of the previous month.
        assert_ne!(
            solar_to_lunar(day_before(c.first_day)).unwrap().day,
            1,
            "{c:?}"
        );
    }
}

#[test]
fn tyme_is_exactly_one_day_off_at_every_correction() {
    for c in common::corrections() {
        let signed = if c.is_leap_month {
            -(c.month as isize)
        } else {
            c.month as isize
        };
        let tyme = LunarDay::from_ymd(c.year as isize, signed, 1).get_solar_day();
        let tyme = SolarDate {
            year: tyme.get_year() as i32,
            month: tyme.get_month() as u8,
            day: tyme.get_day() as u8,
        };
        assert_eq!(
            tyme, c.tyme_first_day,
            "corrections.txt records tyme's date for {c:?}"
        );
        assert_eq!(
            (day_number(tyme) - day_number(c.first_day)).abs(),
            1,
            "{c:?}"
        );
    }
}

#[test]
fn well_known_spring_festival_1954() {
    // Spring Festival (lunar New Year) 1954 was Wednesday, 3 February.
    assert_eq!(
        solar_to_lunar(SolarDate {
            year: 1954,
            month: 2,
            day: 3
        })
        .unwrap(),
        LunarDate {
            year: 1954,
            month: 1,
            day: 1,
            is_leap_month: false
        }
    );
}
