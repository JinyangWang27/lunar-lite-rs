//! The calendar at UTC+9 (Japan, Korea): `solar_to_lunar_utc9` and its
//! companions, against the National Astronomical Observatory of Japan and the
//! Korean calendar. Runs with and without the `astronomical` feature.

mod common;

use common::{data_lines, days, from_jdn, jdn, parse_date};
use lunar_lite::{
    LunarDate, LunarError, SolarDate, leap_month, leap_month_utc9, lunar_month_days_utc9,
    lunar_to_solar, lunar_to_solar_utc9, solar_to_lunar, solar_to_lunar_utc9,
};

const FIRST: SolarDate = solar(1912, 2, 18);
/// Last day of lunar year 2100.
const LAST: SolarDate = solar(2101, 1, 28);

const fn solar(year: i32, month: u8, day: u8) -> SolarDate {
    SolarDate { year, month, day }
}

const fn lunar(year: i32, month: u8, day: u8, is_leap_month: bool) -> LunarDate {
    LunarDate {
        year,
        month,
        day,
        is_leap_month,
    }
}

/// Months start on exactly the days NAOJ gives a new moon for.
#[test]
fn months_start_on_naoj_new_moons() {
    let new_moons: Vec<SolarDate> = data_lines(include_str!("fixtures/naoj_new_moons.csv"))
        .map(|line| parse_date(line.split(',').next().unwrap()))
        .collect();
    assert_eq!(new_moons.len(), 347);
    let mut years: Vec<i32> = new_moons.iter().map(|day| day.year).collect();
    years.dedup();
    assert_eq!(years.len(), 28);
    let starts: Vec<SolarDate> = years
        .iter()
        .flat_map(|&year| days(solar(year, 1, 1), solar(year, 12, 31)))
        .filter(|&day| solar_to_lunar_utc9(day).unwrap().day == 1)
        .collect();
    assert_eq!(starts, new_moons);
}

/// Every month of the Korean calendar to the end of KASI's data, with its
/// number and leap flag.
#[test]
fn months_match_the_korean_calendar() {
    let mut months = 0;
    for line in data_lines(include_str!("fixtures/kasi_lunar_months.csv")) {
        let f: Vec<&str> = line.split(',').collect();
        let first = parse_date(f[0]);
        let expected = lunar(f[1].parse().unwrap(), f[2].parse().unwrap(), 1, f[3] == "1");
        assert_eq!(solar_to_lunar_utc9(first).unwrap(), expected, "{first:?}");
        assert_eq!(lunar_to_solar_utc9(expected).unwrap(), first);
        months += 1;
    }
    assert_eq!(months, 1718);
}

/// Walks every day of the range: each conversion round-trips, consecutive days
/// advance by one lunar day, and months agree with the two month functions.
#[test]
fn every_day_in_the_range_is_consistent() {
    let mut previous: Option<LunarDate> = None;
    for date in days(FIRST, LAST) {
        let l = solar_to_lunar_utc9(date).unwrap();
        assert_eq!(lunar_to_solar_utc9(l).unwrap(), date, "{l:?}");
        let expected = match previous {
            None => lunar(1912, 1, 1, false),
            Some(p) if p.day < lunar_month_days_utc9(p.year, p.month, p.is_leap_month).unwrap() => {
                LunarDate {
                    day: p.day + 1,
                    ..p
                }
            }
            Some(p) if !p.is_leap_month && leap_month_utc9(p.year).unwrap() == Some(p.month) => {
                lunar(p.year, p.month, 1, true)
            }
            Some(p) if p.month == 12 => lunar(p.year + 1, 1, 1, false),
            Some(p) => lunar(p.year, p.month + 1, 1, false),
        };
        assert_eq!(l, expected, "{date:?}");
        previous = Some(l);
    }
    assert_eq!(previous.unwrap(), lunar(2100, 12, 29, false));
}

/// The clock in Tokyo is an hour ahead of China's, so a month starts there on
/// the same day as in China or on the next one.
#[test]
fn differences_from_the_chinese_calendar() {
    let mut later = 0;
    for date in days(FIRST, LAST) {
        if solar_to_lunar_utc9(date).unwrap().day == 1 {
            let chinese_day = solar_to_lunar(date).unwrap().day;
            assert!(chinese_day <= 2, "{date:?}");
            later += (chinese_day == 2) as i32;
        }
    }
    assert_eq!(later, 88);

    let new_years: Vec<i32> = (1912..=2100)
        .filter(|&year| {
            let day = lunar(year, 1, 1, false);
            lunar_to_solar_utc9(day).unwrap() != lunar_to_solar(day).unwrap()
        })
        .collect();
    assert_eq!(
        new_years,
        [
            1916, 1944, 1954, 1958, 1966, 1988, 1997, 2027, 2028, 2061, 2089, 2092
        ]
    );

    let leap_months: Vec<_> = (1912..=2100)
        .map(|year| {
            (
                year,
                leap_month_utc9(year).unwrap(),
                leap_month(year).unwrap(),
            )
        })
        .filter(|(_, utc9, chinese)| utc9 != chinese)
        .collect();
    assert_eq!(
        leap_months,
        [
            (2012, Some(3), Some(4)),
            (2017, Some(5), Some(6)),
            (2099, Some(3), Some(2)),
        ]
    );
}

/// The choices that sources leave open: see `leap_month_utc9` and
/// `data/lunar_table/utc9_corrections.txt`.
#[test]
fn documented_choices() {
    assert_eq!(leap_month_utc9(2033).unwrap(), Some(11));
    assert_eq!(leap_month_utc9(2034).unwrap(), None);
    // NAOJ puts this new moon at 00:00 on the 23rd.
    assert_eq!(
        lunar_to_solar_utc9(lunar(2074, 7, 1, false)).unwrap(),
        solar(2074, 8, 23)
    );
}

#[test]
fn leap_flag_is_ignored_without_a_leap_month() {
    // 2017 has a leap 5th month at UTC+9, and a leap 6th month in China.
    let first = solar(2017, 6, 24);
    assert_eq!(lunar_to_solar_utc9(lunar(2017, 5, 1, true)).unwrap(), first);
    assert_eq!(
        lunar_to_solar_utc9(lunar(2017, 6, 1, true)).unwrap(),
        lunar_to_solar_utc9(lunar(2017, 6, 1, false)).unwrap()
    );
}

#[test]
fn errors() {
    for (date, year) in [
        (from_jdn(jdn(FIRST) - 1), 1912),
        (from_jdn(jdn(LAST) + 1), 2101),
        (solar(1582, 10, 15), 1582),
        (solar(2150, 6, 1), 2150),
        (solar(0, 1, 1), 0),
    ] {
        assert_eq!(
            solar_to_lunar_utc9(date).unwrap_err(),
            LunarError::SolarYearOutOfRange { year }
        );
    }
    assert_eq!(
        solar_to_lunar_utc9(solar(2023, 2, 30)).unwrap_err(),
        LunarError::InvalidSolarDate {
            year: 2023,
            month: 2,
            day: 30
        }
    );

    for year in [i32::MIN, 1911, 2101, i32::MAX] {
        let error = LunarError::LunarYearOutOfRange { year };
        assert_eq!(leap_month_utc9(year).unwrap_err(), error);
        assert_eq!(lunar_month_days_utc9(year, 1, false).unwrap_err(), error);
        assert_eq!(
            lunar_to_solar_utc9(lunar(year, 1, 1, false)).unwrap_err(),
            error
        );
    }

    for (month, is_leap_month) in [(0, false), (13, false), (6, true)] {
        assert_eq!(
            lunar_month_days_utc9(2017, month, is_leap_month).unwrap_err(),
            LunarError::InvalidLunarMonth {
                year: 2017,
                month,
                is_leap_month
            }
        );
    }
    // 2027's 1st month has 30 days in China and 29 at UTC+9.
    assert!(lunar_to_solar(lunar(2027, 1, 30, false)).is_ok());
    for date in [
        lunar(2017, 0, 1, false),
        lunar(2017, 13, 1, false),
        lunar(2017, 1, 0, false),
        lunar(2017, 1, 31, false),
        lunar(2027, 1, 30, false),
    ] {
        assert_eq!(
            lunar_to_solar_utc9(date).unwrap_err(),
            LunarError::InvalidLunarDate {
                year: date.year,
                month: date.month,
                day: date.day,
                is_leap_month: date.is_leap_month
            }
        );
    }
}
