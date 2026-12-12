//! Chinese names, checked against tyme4rs 1.5.0's text output.

mod common;

use common::date_differs_from_tyme;
use lunar_lite::{LunarDate, StemBranch, solar_to_lunar};
use tyme4rs::tyme::lunar::LunarDay;
use tyme4rs::tyme::sixtycycle::SixtyCycle;
use tyme4rs::tyme::solar::SolarDay;
use tyme4rs::tyme::{Culture, Tyme};

#[test]
fn full_dates_match_tyme_text() {
    // Lunar years 1901..=2100. Dates in historically corrected months differ
    // from tyme by design and are skipped.
    let mut day = SolarDay::from_ymd(1901, 2, 19);
    let end = SolarDay::from_ymd(2101, 1, 28);
    while day.get_julian_day().get_day() <= end.get_julian_day().get_day() {
        let solar = lunar_lite::SolarDate {
            year: day.get_year() as i32,
            month: day.get_month() as u8,
            day: day.get_day() as u8,
        };
        let lunar = solar_to_lunar(solar).unwrap();
        if !date_differs_from_tyme(lunar) {
            let tyme: LunarDay = day.get_lunar_day();
            assert_eq!(
                format!("农历{}", lunar.to_chinese_string()),
                tyme.to_string(),
                "{solar:?}"
            );
            assert_eq!(lunar.chinese_day_name(), tyme.get_name());
            assert_eq!(
                lunar.chinese_month_name(),
                tyme.get_lunar_month().get_name()
            );
        }
        day = day.next(1);
    }
}

#[test]
fn stem_branch_display_matches_tyme_sixty_cycle() {
    for index in 0..60 {
        assert_eq!(
            StemBranch::from_cycle_index(index).to_string(),
            SixtyCycle::from_index(index as isize).get_name()
        );
    }
}

#[test]
fn leap_month_name() {
    let date = LunarDate {
        year: 2023,
        month: 2,
        day: 1,
        is_leap_month: true,
    };
    assert_eq!(date.chinese_month_name(), "闰二月");
    assert_eq!(date.to_chinese_string(), "癸卯年闰二月初一");
}
