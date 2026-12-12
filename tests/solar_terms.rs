#![cfg(feature = "astronomical")]

//! The 24-solar-term API, checked against the Hong Kong Observatory's
//! published dates and against tyme4rs 1.5.0's exact times.

use std::collections::HashMap;

use lunar_lite::{
    LunarError, SolarDate, SolarTerm, SolarTermDateTime, current_solar_term, li_chun_datetime,
    solar_term_datetime, solar_term_on,
};
use tyme4rs::tyme::Tyme;
use tyme4rs::tyme::solar::SolarDay;

/// Terms whose exact time lies within minutes of midnight, where the
/// Observatory's ephemeris puts the term on the neighbouring day.
const HKO_NEAR_MIDNIGHT: [(i32, SolarTerm); 6] = [
    (1912, SolarTerm::XiaoXue),
    (1913, SolarTerm::QiuFen),
    (1917, SolarTerm::DaXue),
    (1927, SolarTerm::BaiLu),
    (1928, SolarTerm::XiaZhi),
    (1979, SolarTerm::DaHan),
];

fn date(year: i32, month: u8, day: u8) -> SolarDate {
    SolarDate { year, month, day }
}

/// `(year, term) -> date` from `tests/fixtures/hko_solar_terms.csv`.
fn hko_terms() -> HashMap<(i32, SolarTerm), SolarDate> {
    include_str!("fixtures/hko_solar_terms.csv")
        .lines()
        .filter(|line| !line.starts_with('#'))
        .map(|line| {
            let v: Vec<i32> = line.split(',').map(|x| x.parse().unwrap()).collect();
            let term = SolarTerm::from_index(v[1] as usize);
            ((v[0], term), date(v[0], v[2] as u8, v[3] as u8))
        })
        .collect()
}

fn tyme_term_datetime(year: i32, term: SolarTerm) -> SolarTermDateTime {
    // tyme counts from the previous year's 冬至 (index 0); 小寒 is index 1.
    let time =
        tyme4rs::tyme::solar::SolarTerm::from_index(year as isize, term.index() as isize + 1)
            .get_julian_day()
            .get_solar_time();
    SolarTermDateTime {
        date: date(
            time.get_year() as i32,
            time.get_month() as u8,
            time.get_day() as u8,
        ),
        hour: time.get_hour() as u8,
        minute: time.get_minute() as u8,
        second: time.get_second() as u8,
    }
}

#[test]
fn every_term_matches_tyme_exact_time_to_the_second() {
    for year in (1..=9999).step_by(37).chain(1850..=2150).chain([9999]) {
        for term in SolarTerm::ALL {
            assert_eq!(
                solar_term_datetime(year, term).unwrap(),
                tyme_term_datetime(year, term),
                "{year} {}",
                term.chinese_name()
            );
        }
    }
}

#[test]
fn dates_match_hong_kong_observatory_1901_to_2100() {
    let hko = hko_terms();
    assert_eq!(hko.len(), 200 * 24);
    for ((year, term), expected) in hko {
        let lite = solar_term_datetime(year, term).unwrap();
        if HKO_NEAR_MIDNIGHT.contains(&(year, term)) {
            assert_ne!(
                lite.date,
                expected,
                "{year} {} now matches",
                term.chinese_name()
            );
            assert!(
                lite.hour == 23 && lite.minute >= 45 || lite.hour == 0 && lite.minute < 15,
                "{year} {}: {lite:?}",
                term.chinese_name()
            );
        } else {
            assert_eq!(lite.date, expected, "{year} {}", term.chinese_name());
        }
    }
}

#[test]
fn every_day_from_1901_to_2100_matches_hong_kong_observatory() {
    let hko: HashMap<SolarDate, SolarTerm> = hko_terms()
        .into_iter()
        .map(|((_, term), day)| (day, term))
        .collect();
    let skipped: Vec<SolarDate> = HKO_NEAR_MIDNIGHT
        .iter()
        .flat_map(|&(year, term)| {
            let day = solar_term_datetime(year, term).unwrap().date;
            [day, hko_terms()[&(year, term)]]
        })
        .collect();

    let mut day = SolarDay::from_ymd(1901, 1, 1);
    let end = SolarDay::from_ymd(2100, 12, 31);
    let mut in_effect = None;
    while day.get_julian_day().get_day() <= end.get_julian_day().get_day() {
        let solar = date(
            day.get_year() as i32,
            day.get_month() as u8,
            day.get_day() as u8,
        );
        let (term, starts) = current_solar_term(solar).unwrap();
        if !skipped.contains(&solar) {
            assert_eq!(
                solar_term_on(solar).unwrap(),
                hko.get(&solar).copied(),
                "{solar:?}"
            );
        }
        if let Some(&starting) = hko.get(&solar) {
            in_effect = Some(starting);
        }
        if let Some(expected) = in_effect {
            if !skipped.contains(&solar) {
                assert_eq!(term, expected, "{solar:?}");
            }
        }
        assert!(starts.date <= solar);
        day = day.next(1);
    }
}

#[test]
fn terms_fall_in_their_year_in_order() {
    for year in 1..=9999 {
        let times: Vec<_> = SolarTerm::ALL
            .into_iter()
            .map(|term| solar_term_datetime(year, term).unwrap())
            .collect();
        assert!(times.windows(2).all(|pair| pair[0] < pair[1]), "{year}");
        assert!(
            times[1..].iter().all(|time| time.date.year == year),
            "{year}"
        );
        let xiao_han = times[0].date;
        assert!(
            xiao_han.year == year || (xiao_han.year == year - 1 && xiao_han.month == 12),
            "{year}: {xiao_han:?}"
        );
    }
}

#[test]
fn far_future_xiao_han_can_fall_on_the_previous_new_years_eve() {
    // The Gregorian year is slightly longer than the tropical year, so by
    // the end of the range 小寒 has drifted back to 31 December.
    let time = solar_term_datetime(9999, SolarTerm::XiaoHan).unwrap();
    assert_eq!(time.date, date(9998, 12, 31));
}

#[test]
fn julian_era_xiao_han_can_fall_in_the_previous_december() {
    let time = solar_term_datetime(1582, SolarTerm::XiaoHan).unwrap();
    assert_eq!(time.date, date(1581, 12, 26));
    // Its day still counts as 小寒 for the day it starts.
    assert_eq!(
        solar_term_on(date(1581, 12, 26)).unwrap(),
        Some(SolarTerm::XiaoHan)
    );
    let (term, _) = current_solar_term(date(1581, 12, 31)).unwrap();
    assert_eq!(term, SolarTerm::XiaoHan);
}

#[test]
fn li_chun_agrees_with_li_chun_datetime() {
    for year in [1, 2000, 2024, 9999] {
        assert_eq!(
            solar_term_datetime(year, SolarTerm::LiChun).unwrap(),
            li_chun_datetime(year).unwrap()
        );
    }
}

#[test]
fn current_term_crosses_the_year_boundary() {
    let (term, starts) = current_solar_term(date(2025, 1, 4)).unwrap();
    assert_eq!(term, SolarTerm::DongZhi);
    assert_eq!(starts.date, date(2024, 12, 21));
    assert_eq!(
        solar_term_on(date(2025, 1, 5)).unwrap(),
        Some(SolarTerm::XiaoHan)
    );
}

#[test]
fn invalid_input_errors() {
    assert_eq!(
        solar_term_datetime(0, SolarTerm::LiChun).unwrap_err(),
        LunarError::SolarYearOutOfRange { year: 0 }
    );
    assert_eq!(
        solar_term_datetime(10_000, SolarTerm::LiChun).unwrap_err(),
        LunarError::SolarYearOutOfRange { year: 10_000 }
    );
    assert_eq!(
        current_solar_term(date(2024, 2, 30)).unwrap_err(),
        LunarError::InvalidSolarDate {
            year: 2024,
            month: 2,
            day: 30
        }
    );
    // Before 小寒 of year 1 the term in effect is in year 0, out of range.
    assert_eq!(
        current_solar_term(date(1, 1, 1)).unwrap_err(),
        LunarError::SolarYearOutOfRange { year: 0 }
    );
    // 小寒 of year 10000 falls on the last supported day.
    let last_day = date(9999, 12, 31);
    let (term, starts) = current_solar_term(last_day).unwrap();
    assert_eq!((term, starts.date), (SolarTerm::XiaoHan, last_day));
    assert_eq!(solar_term_on(last_day).unwrap(), Some(SolarTerm::XiaoHan));
    let (term, _) = current_solar_term(date(9999, 12, 30)).unwrap();
    assert_eq!(term, SolarTerm::DongZhi);
    assert_eq!(
        solar_term_on(date(0, 12, 31)).unwrap_err(),
        LunarError::SolarYearOutOfRange { year: 0 }
    );
}

#[test]
fn solar_term_on_works_before_the_first_supported_term() {
    // The term in effect on 1 January of year 1 is in year 0, but whether a
    // term starts on the day is still answerable.
    assert_eq!(solar_term_on(date(1, 1, 1)).unwrap(), None);
    let xiao_han = solar_term_datetime(1, SolarTerm::XiaoHan).unwrap().date;
    assert_eq!(solar_term_on(xiao_han).unwrap(), Some(SolarTerm::XiaoHan));
}
