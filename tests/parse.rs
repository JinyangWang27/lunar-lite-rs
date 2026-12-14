//! Chinese lunar dates read back from the crate's own Chinese output.

use lunar_lite::{
    LunarDate, LunarError, ParseLunarDateError, ParsedLunarDate, SolarDate, lunar_to_solar,
    solar_to_lunar,
};

/// Every lunar date of lunar years 1901..=2100, in order.
fn lunar_dates() -> impl Iterator<Item = LunarDate> {
    let first = lunar_to_solar(LunarDate {
        year: 1901,
        month: 1,
        day: 1,
        is_leap_month: false,
    })
    .unwrap();
    let mut solar = first;
    std::iter::from_fn(move || {
        let lunar = solar_to_lunar(solar).unwrap();
        if lunar.year > 2100 {
            return None;
        }
        solar = next_day(solar);
        Some(lunar)
    })
}

fn next_day(date: SolarDate) -> SolarDate {
    let tomorrow = SolarDate {
        day: date.day + 1,
        ..date
    };
    if solar_to_lunar(tomorrow).is_ok() {
        return tomorrow;
    }
    let next_month = SolarDate {
        month: date.month + 1,
        day: 1,
        ..date
    };
    if date.month < 12 {
        next_month
    } else {
        SolarDate {
            year: date.year + 1,
            month: 1,
            day: 1,
        }
    }
}

#[test]
fn chinese_strings_round_trip() {
    let mut count = 0;
    for date in lunar_dates() {
        // A stem-branch year: the reference year may be up to 29 years before
        // the date and 30 after.
        let text = date.to_chinese_string();
        let parsed: ParsedLunarDate = text.parse().unwrap();
        assert_eq!(parsed.resolve(date.year + 30), Ok(date), "{text}");
        assert_eq!(parsed.resolve(date.year - 29), Ok(date), "{text}");

        // A numbered year names the date by itself.
        let text = format!(
            "农历{}年{}{}",
            date.year,
            date.chinese_month_name(),
            date.chinese_day_name()
        );
        assert_eq!(text.parse::<LunarDate>(), Ok(date), "{text}");
        count += 1;
    }
    assert!(count > 73_000, "{count}");
}

#[test]
fn year_less_text_needs_resolve() {
    assert_eq!(
        "八月十五".parse::<LunarDate>(),
        Err(ParseLunarDateError::NoNumberedYear)
    );
    assert_eq!(
        "甲辰年八月十五".parse::<LunarDate>(),
        Err(ParseLunarDateError::NoNumberedYear)
    );
    let mid_autumn: ParsedLunarDate = "八月十五".parse().unwrap();
    assert_eq!(
        mid_autumn.resolve(2024),
        Ok(LunarDate {
            year: 2024,
            month: 8,
            day: 15,
            is_leap_month: false
        })
    );
}

#[test]
fn dates_missing_from_the_calendar_are_rejected() {
    // 2024 has no leap month; its twelfth month has 29 days.
    assert!(matches!(
        "2024年闰四月初一".parse::<LunarDate>(),
        Err(ParseLunarDateError::Invalid(
            LunarError::InvalidLunarDate { .. }
        ))
    ));
    assert!(matches!(
        "2024年腊月三十".parse::<LunarDate>(),
        Err(ParseLunarDateError::Invalid(
            LunarError::InvalidLunarDate { .. }
        ))
    ));
    assert_eq!(
        "2024年腊月廿九".parse::<LunarDate>().map(|date| date.day),
        Ok(29)
    );
}

#[test]
fn years_outside_the_range_are_rejected() {
    assert!(matches!(
        "10000年正月初一".parse::<LunarDate>(),
        Err(ParseLunarDateError::Invalid(
            LunarError::LunarYearOutOfRange { year: 10000 }
        ))
    ));
}
