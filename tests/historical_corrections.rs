//! The documented historical corrections (`data/lunar_table/corrections.txt`).
//!
//! Eleven lunar months between 1906 and 1957 start on the date published by
//! the Hong Kong Observatory's Gregorian-Lunar Calendar Conversion Tables,
//! where the astronomical model starts them one day off. These tests pin that
//! lunar-lite follows the published calendar; `table::tests` in `src/table.rs`
//! checks that the model is one day away, as `corrections.txt` records. They
//! run with and without the `astronomical` feature; the table answers both.

mod common;

use common::{from_jdn, jdn};
use lunar_lite::{LunarDate, SolarDate, lunar_to_solar, solar_to_lunar};

fn day_before(date: SolarDate) -> SolarDate {
    from_jdn(jdn(date) - 1)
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
