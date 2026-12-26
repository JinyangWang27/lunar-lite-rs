//! The lunisolar calendar on Tokyo and Seoul time (UTC+9).
//!
//! Same rules as the Chinese calendar, with the day of each new moon and solar
//! term taken at UTC+9. Kept apart from the Chinese functions, rather than
//! behind a parameter of theirs, so that programs which only need the Chinese
//! calendar don't carry its data. See `data/lunar_table/README.md`.

use crate::calendar::validate_solar_date;
use crate::lunar_month::{invalid_lunar_date, invalid_lunar_month_error};
use crate::normalize::validate_lunar_basic_shape;
use crate::table::{self, LunarYear};
use crate::{LunarDate, LunarError, SolarDate};

/// Converts a solar date to its lunar date in the calendar at UTC+9: Japan's
/// old calendar (旧暦) and the modern Korean calendar.
///
/// Supports lunar years `1912..=2100` (solar dates `1912-02-18..=2101-01-28`).
/// For the Chinese calendar, use [`solar_to_lunar`](crate::solar_to_lunar).
///
/// ```
/// use lunar_lite::{LunarDate, SolarDate, solar_to_lunar, solar_to_lunar_utc9};
///
/// // The new moon of February 2027 is at 23:56 on the 6th in Beijing, and at
/// // 00:56 on the 7th in Tokyo and Seoul.
/// let date = SolarDate { year: 2027, month: 2, day: 7 };
/// let new_year = LunarDate { year: 2027, month: 1, day: 1, is_leap_month: false };
/// assert_eq!(solar_to_lunar_utc9(date).unwrap(), new_year);
/// assert_eq!(solar_to_lunar(date).unwrap(), LunarDate { day: 2, ..new_year });
/// ```
///
/// # Errors
///
/// Returns [`LunarError::InvalidSolarDate`] if `date` is not a real calendar
/// date, or [`LunarError::SolarYearOutOfRange`] if it is outside the range
/// above.
pub fn solar_to_lunar_utc9(date: SolarDate) -> Result<LunarDate, LunarError> {
    validate_solar_date(date)?;
    table::solar_to_lunar_utc9(date).ok_or(LunarError::SolarYearOutOfRange { year: date.year })
}

/// Converts a lunar date in the calendar at UTC+9 (see [`solar_to_lunar_utc9`])
/// to its solar date.
///
/// Like [`lunar_to_solar`](crate::lunar_to_solar), it ignores `is_leap_month`
/// on a month that has no leap month in that year.
///
/// # Errors
///
/// Returns [`LunarError::InvalidLunarDate`] if the date does not exist in this
/// calendar, or [`LunarError::LunarYearOutOfRange`] if the lunar year is
/// outside `1912..=2100`.
pub fn lunar_to_solar_utc9(date: LunarDate) -> Result<SolarDate, LunarError> {
    validate_lunar_basic_shape(date)?;
    let year = lunar_year(date.year)?;
    let date = LunarDate {
        is_leap_month: date.is_leap_month && year.leap_month() == Some(date.month),
        ..date
    };
    match year.month_days(date.month, date.is_leap_month) {
        Some(days) if date.day <= days => year
            .solar_date(date)
            .ok_or_else(|| invalid_lunar_date(date)),
        _ => Err(invalid_lunar_date(date)),
    }
}

/// Returns the leap month number of a lunar year in the calendar at UTC+9 (see
/// [`solar_to_lunar_utc9`]), if that year has one.
///
/// It can differ from the Chinese [`leap_month`](crate::leap_month): in 2017
/// it is 5, and 6 in China.
///
/// # 2033 in Japan
///
/// This function gives 11 for 2033, as in China and Korea: when a leap month
/// is needed between two winter solstices, it is the first month without a
/// major solar term (中気). Japan's traditional rule (天保暦) also wants the
/// autumn equinox in the 8th month, which is impossible in 2033, and no
/// public body decides. The National Astronomical Observatory of Japan
/// [describes three solutions][naoj]: a leap 11th month, a leap 7th month, or
/// a leap 1st month in 2034. A Japanese calendar that picks another one
/// numbers the months between 25 August 2033 and 19 March 2034 differently;
/// the days on which months start are the same.
///
/// [naoj]: https://eco.mtk.nao.ac.jp/koyomi/wiki/C2C0B1A2C2C0CDDBCEF12F2033C7AFCCE4C2EA.html
///
/// # Errors
///
/// Returns [`LunarError::LunarYearOutOfRange`] if `year` is outside
/// `1912..=2100`.
pub fn leap_month_utc9(year: i32) -> Result<Option<u8>, LunarError> {
    Ok(lunar_year(year)?.leap_month())
}

/// Returns the number of days in a regular or leap lunar month of the calendar
/// at UTC+9 (see [`solar_to_lunar_utc9`]).
///
/// # Errors
///
/// Returns [`LunarError::InvalidLunarMonth`] if the month is outside `1..=12`
/// or the requested leap month does not exist in that year, or
/// [`LunarError::LunarYearOutOfRange`] if `year` is outside `1912..=2100`.
pub fn lunar_month_days_utc9(year: i32, month: u8, is_leap_month: bool) -> Result<u8, LunarError> {
    if !(1..=12).contains(&month) {
        return Err(invalid_lunar_month_error(year, month, is_leap_month));
    }
    lunar_year(year)?
        .month_days(month, is_leap_month)
        .ok_or_else(|| invalid_lunar_month_error(year, month, is_leap_month))
}

fn lunar_year(year: i32) -> Result<LunarYear, LunarError> {
    LunarYear::get_utc9(year).ok_or(LunarError::LunarYearOutOfRange { year })
}

#[cfg(all(test, feature = "astronomical"))]
mod tests {
    use crate::astronomical::kernel::AstronomicalKernel;
    use crate::table::{UTC9_FIRST_YEAR, UTC9_LAST_YEAR, civil_from_days, month_corrections};
    use std::collections::BTreeMap;
    use std::fmt::Write as _;

    const UTC9: f64 = 9.0 / 24.0;
    /// 2000-01-01, in days since 1970-01-01. The kernel counts from its noon.
    const J2000_DAY: i32 = 10_957;

    /// Civil day of a kernel time, which is a day offset from J2000.
    fn civil_day(time: f64) -> i32 {
        J2000_DAY + (time + 0.5).floor() as i32
    }

    /// One lunar month: number, leap flag and first day.
    #[derive(Debug, Clone, Copy, PartialEq)]
    struct Month {
        year: i32,
        month: u8,
        is_leap: bool,
        start: i32,
    }

    /// The major solar terms (中气) of 1911-2101 as `(day, month)`, where
    /// `month` is the lunar month each belongs to by the traditional rule.
    fn mid_terms() -> Vec<(i32, u8)> {
        // Number 12 is the March equinox of 2000, the 中气 of the 2nd month.
        (12 - 12 * 90..12 + 12 * 102)
            .map(|n| {
                let day = civil_day(AstronomicalKernel::mid_term_offset_at(n, UTC9));
                (day, (n - 12 + 1).rem_euclid(12) as u8 + 1)
            })
            .collect()
    }

    /// Lunar months at UTC+9 by the rule of GB/T 33661-2017, from the
    /// astronomical backend and `utc9_corrections.txt`.
    fn months() -> Vec<Month> {
        let mut starts: Vec<i32> = (-1115..1265)
            .map(|n| civil_day(AstronomicalKernel::new_moon_offset_at(n, UTC9)))
            .collect();
        let corrections =
            month_corrections(include_str!("../data/lunar_table/utc9_corrections.txt"));
        for &(fixed, model) in corrections.values() {
            let start = starts
                .iter_mut()
                .find(|start| **start == model)
                .expect("utc9_corrections.txt records the backend's date");
            assert_eq!(
                (fixed - model).abs(),
                1,
                "a correction moves a month by one day"
            );
            *start = fixed;
        }

        // Indexes of the months that hold a winter solstice, and whether each
        // month holds any major solar term.
        let month_of = |day: i32| starts.partition_point(|&start| start <= day) - 1;
        let mut has_term = vec![false; starts.len()];
        let mut solstices = Vec::new();
        for (day, month) in mid_terms() {
            let index = month_of(day);
            has_term[index] = true;
            if month == 11 {
                solstices.push(index);
            }
        }

        let mut months = Vec::new();
        for pair in solstices.windows(2) {
            let mut needs_leap = pair[1] - pair[0] == 13;
            let mut month = 11;
            let mut year = civil_from_days(starts[pair[0]]).year;
            for index in pair[0]..pair[1] {
                let is_leap = index > pair[0] && needs_leap && !has_term[index];
                if is_leap {
                    needs_leap = false;
                } else if index > pair[0] {
                    month = month % 12 + 1;
                    year += (month == 1) as i32;
                }
                months.push(Month {
                    year,
                    month,
                    is_leap,
                    start: starts[index],
                });
            }
        }
        for (&(year, month, is_leap), &(start, _)) in &corrections {
            assert!(
                months.contains(&Month {
                    year,
                    month,
                    is_leap,
                    start
                }),
                "utc9_corrections.txt names the month it moves"
            );
        }
        months
    }

    /// The canonical generator for `data/lunar_table/utc9_years.txt`; see
    /// `table::tests::table_matches_astronomical_backend_plus_corrections`.
    #[test]
    fn years_match_astronomical_backend_plus_corrections() {
        let mut rows: BTreeMap<i32, String> = BTreeMap::new();
        for pair in months().windows(2) {
            let (month, next) = (pair[0], pair[1]);
            let row = rows.entry(month.year).or_default();
            if (month.month, month.is_leap) == (1, false) {
                let date = civil_from_days(month.start);
                write!(row, "{} {:02}-{:02} LL", month.year, date.month, date.day).unwrap();
            }
            if month.is_leap {
                *row = row.replace("LL", &format!("{:>2}", month.month));
            }
            write!(row, " {}", next.start - month.start).unwrap();
        }

        let header = |file: &'static str| {
            file.lines()
                .take_while(|line| line.starts_with('#') || line.is_empty())
        };
        let file = include_str!("../data/lunar_table/utc9_years.txt");
        let chinese: Vec<&str> = include_str!("../data/lunar_table/lunar_years.txt")
            .lines()
            .collect();
        let expected: Vec<String> = header(file)
            .map(String::from)
            .chain(
                (UTC9_FIRST_YEAR..=UTC9_LAST_YEAR)
                    .map(|year| rows[&year].replace("LL", " 0"))
                    .filter(|row| !chinese.contains(&row.as_str())),
            )
            .collect();

        if std::env::var("LUNAR_LITE_REGENERATE_TABLE").as_deref() == Ok("1") {
            let path = concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/data/lunar_table/utc9_years.txt"
            );
            std::fs::write(path, expected.join("\n") + "\n").unwrap();
            return;
        }
        assert!(
            file.lines().eq(&expected),
            "data/lunar_table/utc9_years.txt is stale; regenerate it with \
             LUNAR_LITE_REGENERATE_TABLE=1 cargo test --lib utc9::tests"
        );
    }

    /// Japan's traditional rule (天保暦) also puts the equinoxes and solstices
    /// in the 2nd, 5th, 8th and 11th months. The rule used here agrees with it
    /// in every year but 2033, so one table serves Japan and Korea.
    #[test]
    fn only_2033_breaks_the_japanese_rule() {
        let months = months();
        let broken: Vec<_> = mid_terms()
            .into_iter()
            .filter(|(_, month)| month % 3 == 2)
            .filter_map(|(day, wanted)| {
                let found = months[months.partition_point(|m| m.start <= day).checked_sub(1)?];
                let in_range = (UTC9_FIRST_YEAR..=UTC9_LAST_YEAR).contains(&found.year);
                (in_range && (found.month, found.is_leap) != (wanted, false)).then_some((
                    found.year,
                    wanted,
                    found.month,
                ))
            })
            .collect();
        assert_eq!(broken, [(2033, 8, 9)]);
    }
}
