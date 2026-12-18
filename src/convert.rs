#[cfg(feature = "astronomical")]
use crate::astronomical::lunar_month::LunarMonth;
#[cfg(feature = "astronomical")]
use crate::calendar::days_between;
use crate::calendar::validate_solar_date;
#[cfg(feature = "astronomical")]
use crate::julian_day::to_solar_date;
use crate::normalize::normalize_lunar_date;
use crate::table;
use crate::{LunarDate, LunarError, SolarDate};

/// Converts a Gregorian (solar) date to its Chinese lunar date.
///
/// Dates in lunar years `1850..=2150` are answered from the built-in lunar-year
/// table; other dates use the astronomical backend (`astronomical` feature,
/// on by default).
///
/// # Errors
///
/// Returns [`LunarError::InvalidSolarDate`] if `date` is not a real calendar
/// date, or [`LunarError::SolarYearOutOfRange`] if it falls outside solar years
/// `1..=9999` (or, without the `astronomical` feature, outside the table's
/// lunar years `1850..=2150`).
pub fn solar_to_lunar(date: SolarDate) -> Result<LunarDate, LunarError> {
    validate_solar_date(date)?;
    match table::solar_to_lunar(date) {
        Some(lunar) => Ok(lunar),
        None => solar_to_lunar_beyond_table(date),
    }
}

#[cfg(feature = "astronomical")]
fn solar_to_lunar_beyond_table(date: SolarDate) -> Result<LunarDate, LunarError> {
    let mut month = LunarMonth::from_ym(date.year, date.month as i8)?;
    let mut offset = days_between(month.first_solar_date()?, date)?;

    while offset < 0 {
        month = month.next(-1)?;
        offset += month.day_count()? as i32;
    }
    // Under 新朝's 建丑 calendar (9-23 CE) lunar months run ahead of the solar
    // month numbers, so the date can also fall after the month ends. No month
    // is shorter than 29 days, so most dates skip the length calculation.
    while offset >= 29 {
        let days = month.day_count()? as i32;
        if offset < days {
            break;
        }
        offset -= days;
        month = month.next(1)?;
    }

    Ok(LunarDate {
        year: month.year(),
        month: month.month(),
        day: (offset + 1) as u8,
        is_leap_month: month.is_leap(),
    })
}

#[cfg(not(feature = "astronomical"))]
fn solar_to_lunar_beyond_table(date: SolarDate) -> Result<LunarDate, LunarError> {
    Err(LunarError::SolarYearOutOfRange { year: date.year })
}

/// Converts a Chinese lunar date to its Gregorian (solar) date.
///
/// The input is first normalized: an `is_leap_month` flag on a month that has
/// no leap instance in that year is dropped (see [`normalize_lunar_date`]).
///
/// # Errors
///
/// Returns [`LunarError::InvalidLunarDate`] if the date does not exist,
/// [`LunarError::LunarYearOutOfRange`] if the lunar year is outside `-1..=9999`
/// (without the `astronomical` feature: outside `1850..=2150`), or
/// [`LunarError::SolarYearOutOfRange`] if the resulting solar date is outside
/// solar years `1..=9999`.
pub fn lunar_to_solar(date: LunarDate) -> Result<SolarDate, LunarError> {
    let date = normalize_lunar_date(date)?;
    match table::lunar_to_solar(date) {
        Some(solar) => Ok(solar),
        None => lunar_to_solar_beyond_table(date),
    }
}

#[cfg(feature = "astronomical")]
fn lunar_to_solar_beyond_table(date: LunarDate) -> Result<SolarDate, LunarError> {
    let month_with_leap = if date.is_leap_month {
        -(date.month as i8)
    } else {
        date.month as i8
    };
    let month = LunarMonth::from_ym(date.year, month_with_leap)?;

    // `normalize_lunar_date` above already validates that `date.day` does not
    // exceed this same month's day count, so no further day-bound check is
    // needed here.
    let solar = to_solar_date(month.first_julian_day()? + date.day as f64 - 1.0);
    validate_solar_date(solar)?;
    Ok(solar)
}

#[cfg(not(feature = "astronomical"))]
fn lunar_to_solar_beyond_table(date: LunarDate) -> Result<SolarDate, LunarError> {
    // Unreachable in practice: `normalize_lunar_date` already rejects lunar
    // years outside the table when the astronomical backend is absent.
    Err(LunarError::LunarYearOutOfRange { year: date.year })
}
