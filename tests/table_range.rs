//! Exhaustive checks over the lunar-year table range (lunar years
//! `1..=2150`), plus the edges of that range. Runs with and without the
//! `astronomical` feature.

mod common;

use common::{from_jdn, jdn};
use lunar_lite::{
    LunarDate, SolarDate, leap_month, lunar_month_days, lunar_to_solar, solar_to_lunar,
};

const FIRST: SolarDate = SolarDate {
    year: 1,
    month: 2,
    day: 12,
};
/// Last day of lunar year 2150 (which has a leap sixth month).
const LAST: SolarDate = SolarDate {
    year: 2151,
    month: 2,
    day: 15,
};

/// The next day, across the 1582 Gregorian reform.
fn next_day(d: SolarDate) -> SolarDate {
    from_jdn(jdn(d) + 1)
}

/// Walks every day of the range: each conversion round-trips, consecutive days
/// advance by exactly one lunar day, and every month is 29 or 30 days long
/// (except lunar year 236's last month, see below) and agrees with
/// `lunar_month_days` / `leap_month`.
#[test]
fn every_day_in_the_table_range_is_consistent() {
    let mut date = FIRST;
    let mut previous: Option<LunarDate> = None;
    let mut days = 0;
    loop {
        let lunar = solar_to_lunar(date).unwrap();
        assert_eq!(lunar_to_solar(lunar).unwrap(), date, "{lunar:?}");
        if let Some(p) = previous {
            if lunar.day == 1 {
                assert_eq!(
                    lunar_month_days(p.year, p.month, p.is_leap_month).unwrap(),
                    p.day,
                    "{p:?}"
                );
                // 景初's calendar reform made 青龙四年十二月 28 days long.
                let short = (p.year, p.month, p.is_leap_month) == (236, 12, false);
                assert!(
                    p.day == 29 || p.day == 30 || (short && p.day == 28),
                    "{p:?}"
                );
                // A regular month is followed by its leap instance, if the year
                // has one; otherwise month 12 rolls over to the next New Year.
                let expected = if !p.is_leap_month && leap_month(p.year).unwrap() == Some(p.month) {
                    (p.year, p.month, true)
                } else if p.month == 12 {
                    (p.year + 1, 1, false)
                } else {
                    (p.year, p.month + 1, false)
                };
                assert_eq!(
                    (lunar.year, lunar.month, lunar.is_leap_month),
                    expected,
                    "after {p:?}"
                );
            } else {
                assert_eq!(
                    (lunar.year, lunar.month, lunar.is_leap_month, lunar.day),
                    (p.year, p.month, p.is_leap_month, p.day + 1)
                );
            }
        } else {
            assert_eq!(
                (lunar.year, lunar.month, lunar.day, lunar.is_leap_month),
                (1, 1, 1, false)
            );
        }
        days += 1;
        if date == LAST {
            assert_eq!((lunar.year, lunar.month), (2150, 12));
            break;
        }
        previous = Some(lunar);
        date = next_day(date);
    }
    assert_eq!(days, jdn(LAST) - jdn(FIRST) + 1);
    assert_eq!(days, 785_277);
}

/// Spot values that every version of lunar-lite (and MSIME's tests) agree on.
#[test]
fn known_dates() {
    let cases = [
        ((2023, 1, 22), (2023, 1, 1, false)),
        ((2023, 3, 22), (2023, 2, 1, true)),
        ((2033, 12, 22), (2033, 11, 1, true)),
        ((2024, 2, 10), (2024, 1, 1, false)),
        ((2026, 12, 11), (2026, 11, 3, false)),
    ];
    for ((y, m, d), (ly, lm, ld, leap)) in cases {
        let lunar = LunarDate {
            year: ly,
            month: lm,
            day: ld,
            is_leap_month: leap,
        };
        assert_eq!(
            solar_to_lunar(SolarDate {
                year: y,
                month: m,
                day: d
            })
            .unwrap(),
            lunar
        );
    }
}

#[cfg(not(feature = "astronomical"))]
#[test]
fn table_only_build_rejects_dates_outside_the_table() {
    use lunar_lite::LunarError;

    let before = SolarDate {
        year: 1,
        month: 2,
        day: 11,
    };
    let after = next_day(LAST);
    assert_eq!(
        solar_to_lunar(before).unwrap_err(),
        LunarError::SolarYearOutOfRange { year: 1 }
    );
    assert_eq!(
        solar_to_lunar(after).unwrap_err(),
        LunarError::SolarYearOutOfRange { year: 2151 }
    );
    assert_eq!(
        solar_to_lunar(SolarDate {
            year: 2200,
            month: 6,
            day: 15
        })
        .unwrap_err(),
        LunarError::SolarYearOutOfRange { year: 2200 }
    );
    // Invalid dates are still reported as invalid, not as out of range.
    assert_eq!(
        solar_to_lunar(SolarDate {
            year: 2023,
            month: 2,
            day: 30
        })
        .unwrap_err(),
        LunarError::InvalidSolarDate {
            year: 2023,
            month: 2,
            day: 30
        }
    );
    for year in [0, 2151] {
        assert_eq!(
            leap_month(year).unwrap_err(),
            LunarError::LunarYearOutOfRange { year }
        );
        assert_eq!(
            lunar_month_days(year, 1, false).unwrap_err(),
            LunarError::LunarYearOutOfRange { year }
        );
        let date = LunarDate {
            year,
            month: 1,
            day: 1,
            is_leap_month: false,
        };
        assert_eq!(
            lunar_to_solar(date).unwrap_err(),
            LunarError::LunarYearOutOfRange { year }
        );
    }
    // Errors keep their validation order: a bad month is reported before the year.
    assert_eq!(
        lunar_month_days(0, 13, false).unwrap_err(),
        LunarError::InvalidLunarMonth {
            year: 0,
            month: 13,
            is_leap_month: false
        }
    );
}

/// In the default (hybrid) build, the astronomical backend takes over at both
/// edges of the table without a gap or a jump: days keep advancing by one
/// lunar day across the hand-over.
#[cfg(feature = "astronomical")]
#[test]
fn hybrid_build_is_continuous_across_the_table_edges() {
    for (start, days) in [
        (
            SolarDate {
                year: 1,
                month: 1,
                day: 1,
            },
            800,
        ),
        (
            SolarDate {
                year: 2150,
                month: 1,
                day: 1,
            },
            800,
        ),
    ] {
        let mut date = start;
        let mut previous = solar_to_lunar(date).unwrap();
        for _ in 0..days {
            date = next_day(date);
            let lunar = solar_to_lunar(date).unwrap();
            assert_eq!(lunar_to_solar(lunar).unwrap(), date);
            if lunar.day != 1 {
                assert_eq!(lunar.day, previous.day + 1, "{date:?}");
            } else {
                assert!(previous.day == 29 || previous.day == 30, "{date:?}");
                assert_eq!(
                    lunar_month_days(previous.year, previous.month, previous.is_leap_month)
                        .unwrap(),
                    previous.day
                );
            }
            previous = lunar;
        }
    }
}
