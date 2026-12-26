//! Compact lunar-year table for lunar years `1..=2150`.
//!
//! One packed `u32` per lunar year (see `build.rs::lunar_table` for the bit
//! layout), generated at build time from `data/lunar_table/`:
//! `historical_years.txt` (lunar years `1..=1911`) is the historical calendar,
//! and `lunar_years.txt` (`1912..=2150`) is the astronomical backend's output
//! with the documented corrections in `corrections.txt` applied; the test
//! below re-derives the latter and fails if the two ever drift apart.
//!
//! The same calendar on Tokyo time (`src/utc9.rs`) uses this table too:
//! `utc9_years.txt` has only the lunar years that differ. Nothing in the
//! Chinese calendar's code refers to them, so a program that never asks for
//! that calendar carries none of it.
//!
//! Lookups here are integer-only and allocation-free. Dates before 1582-10-15
//! are Julian, as everywhere in lunar-lite.

use crate::{LunarDate, SolarDate};

include!(concat!(env!("OUT_DIR"), "/lunar_table.rs"));

/// One lunar year of a table, Chinese ([`Self::get`]) or on Tokyo time
/// ([`Self::get_utc9`]).
#[derive(Debug, Clone, Copy)]
pub(crate) struct LunarYear {
    year: i32,
    word: u32,
}

impl LunarYear {
    /// The table entry for `year`, or `None` outside `1..=2150`.
    pub(crate) fn get(year: i32) -> Option<Self> {
        if !(TABLE_FIRST_YEAR..=TABLE_LAST_YEAR).contains(&year) {
            return None;
        }
        Some(Self {
            year,
            word: LUNAR_YEARS[(year - TABLE_FIRST_YEAR) as usize],
        })
    }

    /// The entry for `year` in the UTC+9 calendar, or `None` outside
    /// `1912..=2100`. It is the Chinese year unless `utc9_years.txt` has its
    /// own.
    pub(crate) fn get_utc9(year: i32) -> Option<Self> {
        if !(UTC9_FIRST_YEAR..=UTC9_LAST_YEAR).contains(&year) {
            return None;
        }
        match UTC9_OWN_YEARS.binary_search(&((year - UTC9_FIRST_YEAR) as u8)) {
            Ok(index) => Some(Self {
                year,
                word: UTC9_OWN_WORDS[index],
            }),
            Err(_) => Self::get(year),
        }
    }

    pub(crate) fn leap_month(self) -> Option<u8> {
        let month = ((self.word >> 13) & 0xF) as u8;
        (month != 0).then_some(month)
    }

    fn month_count(self) -> u8 {
        if self.leap_month().is_some() { 13 } else { 12 }
    }

    /// Length of the `index`-th month of the year, in calendar order.
    fn days_at(self, index: u8) -> u8 {
        let short = index == self.month_count() - 1 && self.has_short_last_month();
        29 + ((self.word >> index) & 1) as u8 - short as u8
    }

    /// Whether the last month has 28 days (lunar year 236; see `build.rs`).
    fn has_short_last_month(self) -> bool {
        self.word & (1 << 23) != 0
    }

    /// Day number (days since 1970-01-01) of lunar New Year's Day.
    fn new_year(self) -> i32 {
        days_from_civil(self.year, 1, 1) + ((self.word >> 17) & 0x3F) as i32
    }

    fn total_days(self) -> i32 {
        let mask = (1u32 << self.month_count()) - 1;
        29 * self.month_count() as i32 + (self.word & mask).count_ones() as i32
            - self.has_short_last_month() as i32
    }

    /// Calendar-order index of a month, or `None` if that (leap) month does
    /// not exist this year.
    fn index_of(self, month: u8, is_leap_month: bool) -> Option<u8> {
        if !(1..=12).contains(&month) {
            return None;
        }
        match (self.leap_month(), is_leap_month) {
            (Some(leap), true) if leap == month => Some(month),
            (_, true) => None,
            (Some(leap), false) if month > leap => Some(month),
            _ => Some(month - 1),
        }
    }

    /// Length of a regular or leap month, or `None` if it does not exist.
    pub(crate) fn month_days(self, month: u8, is_leap_month: bool) -> Option<u8> {
        self.index_of(month, is_leap_month)
            .map(|index| self.days_at(index))
    }

    /// The solar date of a lunar date of this year whose day is in range, or
    /// `None` if that (leap) month does not exist this year.
    pub(crate) fn solar_date(self, date: LunarDate) -> Option<SolarDate> {
        let index = self.index_of(date.month, date.is_leap_month)?;
        let before: i32 = (0..index).map(|i| self.days_at(i) as i32).sum();
        Some(civil_from_days(
            self.new_year() + before + date.day as i32 - 1,
        ))
    }
}

/// Converts a validated solar date, or returns `None` if it falls outside the
/// lunar years the table covers.
pub(crate) fn solar_to_lunar(date: SolarDate) -> Option<LunarDate> {
    solar_to_lunar_in(date, TABLE_FIRST_YEAR, TABLE_LAST_YEAR, LunarYear::get)
}

/// [`solar_to_lunar`] in the UTC+9 calendar.
pub(crate) fn solar_to_lunar_utc9(date: SolarDate) -> Option<LunarDate> {
    solar_to_lunar_in(date, UTC9_FIRST_YEAR, UTC9_LAST_YEAR, LunarYear::get_utc9)
}

/// Converts a validated solar date with the lunar years `first..=last` that
/// `get` returns.
#[inline(always)]
fn solar_to_lunar_in(
    date: SolarDate,
    first: i32,
    last: i32,
    get: impl Fn(i32) -> Option<LunarYear>,
) -> Option<LunarDate> {
    if date.year < first || date.year > last + 1 {
        return None;
    }
    let day = days_from_civil(date.year, date.month, date.day);
    // Lunar New Year falls in Jan/Feb, so the lunar year is the solar year or
    // the one before. The solar year after the last can only belong to the
    // last lunar year.
    let mut year = get(date.year.min(last))?;
    if day < year.new_year() {
        year = get(year.year - 1)?;
    }
    let mut offset = day - year.new_year();
    if offset >= year.total_days() {
        return None;
    }

    let leap = year.leap_month();
    for index in 0..year.month_count() {
        let length = year.days_at(index) as i32;
        if offset < length {
            let (month, is_leap_month) = match leap {
                Some(leap) if index == leap => (leap, true),
                Some(leap) if index > leap => (index, false),
                _ => (index + 1, false),
            };
            return Some(LunarDate {
                year: year.year,
                month,
                day: (offset + 1) as u8,
                is_leap_month,
            });
        }
        offset -= length;
    }
    unreachable!("offset is below the year's total length")
}

/// Converts a lunar date that `normalize_lunar_date` has already validated
/// against this table, or returns `None` if its year is outside the table.
pub(crate) fn lunar_to_solar(date: LunarDate) -> Option<SolarDate> {
    LunarYear::get(date.year)?.solar_date(date)
}

/// Day number of 1582-10-15, the first Gregorian date.
const GREGORIAN_REFORM: i32 = -141_427;

/// Days since 1970-01-01: Julian calendar before 1582-10-15, Gregorian from
/// then on (Hinnant's algorithms, for years from 1 CE). Must match
/// `days_from_civil` in `build.rs`.
fn days_from_civil(year: i32, month: u8, day: u8) -> i32 {
    let (month, day) = (month as i32, day as i32);
    let y = if month <= 2 { year - 1 } else { year };
    let mp = (month + 9) % 12;
    let doy = (153 * mp + 2) / 5 + day - 1;
    if (year, month, day) < (1582, 10, 15) {
        return 365 * y + y / 4 + doy - 719_470;
    }
    let era = y / 400;
    let yoe = y - era * 400;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

/// Inverse of [`days_from_civil`].
pub(crate) fn civil_from_days(days: i32) -> SolarDate {
    let (year, doy) = if days < GREGORIAN_REFORM {
        let z = days + 719_470;
        let y = (4 * z + 3) / 1_461;
        (y, z - 365 * y - y / 4)
    } else {
        let z = days + 719_468;
        let era = z / 146_097;
        let doe = z - era * 146_097;
        let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
        (yoe + era * 400, doe - (365 * yoe + yoe / 4 - yoe / 100))
    };
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = year + if month <= 2 { 1 } else { 0 };
    SolarDate {
        year,
        month: month as u8,
        day: day as u8,
    }
}

/// Parses `corrections.txt` or `utc9_corrections.txt`: `(year, month, leap)` to
/// the corrected first day and the astronomical backend's, which is in the
/// comment.
#[cfg(all(test, feature = "astronomical"))]
pub(crate) fn month_corrections(
    text: &str,
) -> std::collections::BTreeMap<(i32, u8, bool), (i32, i32)> {
    let days = |date: &str| {
        let d: Vec<i32> = date.split('-').map(|x| x.parse().unwrap()).collect();
        days_from_civil(d[0], d[1] as u8, d[2] as u8)
    };
    text.lines()
        .filter(|line| !line.starts_with('#') && !line.trim().is_empty())
        .map(|line| {
            let (row, model) = line.split_once('#').expect("the backend's date");
            let f: Vec<&str> = row.split_whitespace().collect();
            let key = (f[0].parse().unwrap(), f[1].parse().unwrap(), f[2] == "1");
            (key, (days(f[3]), days(model.trim())))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn civil_day_arithmetic_round_trips() {
        for days in days_from_civil(1, 1, 1)..=days_from_civil(2152, 12, 31) {
            let date = civil_from_days(days);
            assert_eq!(days_from_civil(date.year, date.month, date.day), days);
        }
        assert_eq!(days_from_civil(1970, 1, 1), 0);
        assert_eq!(days_from_civil(2000, 3, 1), 11_017);
        assert_eq!(days_from_civil(1582, 10, 15), GREGORIAN_REFORM);
        assert_eq!(days_from_civil(1582, 10, 4) + 1, GREGORIAN_REFORM);
        // Julian leap years include 1500; Gregorian ones exclude 1700.
        assert_eq!(
            days_from_civil(1500, 3, 1) - days_from_civil(1500, 2, 28),
            2
        );
        assert_eq!(
            days_from_civil(1700, 3, 1) - days_from_civil(1700, 2, 28),
            1
        );
    }

    #[test]
    fn table_edges() {
        let first = LunarYear::get(TABLE_FIRST_YEAR).unwrap();
        assert_eq!(
            civil_from_days(first.new_year()),
            SolarDate {
                year: 1,
                month: 2,
                day: 12
            }
        );
        assert!(LunarYear::get(TABLE_FIRST_YEAR - 1).is_none());
        assert!(LunarYear::get(TABLE_LAST_YEAR + 1).is_none());

        let last = LunarYear::get(TABLE_LAST_YEAR).unwrap();
        let last_day = civil_from_days(last.new_year() + last.total_days() - 1);
        let after = civil_from_days(last.new_year() + last.total_days());
        assert_eq!(last_day.year, 2151);
        assert!(solar_to_lunar(last_day).is_some());
        assert!(solar_to_lunar(after).is_none());
        assert!(
            solar_to_lunar(SolarDate {
                year: 1,
                month: 2,
                day: 11
            })
            .is_none()
        );
    }

    /// The first lunar year of `data/lunar_table/lunar_years.txt`; earlier
    /// years are the historical calendar (`historical_years.txt`).
    #[cfg(feature = "astronomical")]
    const MODEL_FIRST_YEAR: i32 = 1912;

    /// The canonical generator for `data/lunar_table/lunar_years.txt`.
    ///
    /// Re-derives every row from the astronomical backend, applies
    /// `data/lunar_table/corrections.txt`, and requires the committed file to
    /// match exactly. With `LUNAR_LITE_REGENERATE_TABLE=1` it rewrites the file
    /// instead (then rerun without it so `build.rs` picks the new data up).
    #[cfg(feature = "astronomical")]
    #[test]
    fn table_matches_astronomical_backend_plus_corrections() {
        use crate::astronomical::lunar_month::LunarMonth;
        use std::fmt::Write as _;

        let corrections = month_corrections(include_str!("../data/lunar_table/corrections.txt"));

        // Month starts in calendar order for lunar years 1912..=2151.
        let mut starts: Vec<((i32, u8, bool), i32)> = Vec::new();
        for year in MODEL_FIRST_YEAR..=TABLE_LAST_YEAR + 1 {
            let leap = crate::astronomical::lunar_year::leap_month(year).unwrap();
            for month in 1..=12u8 {
                let mut variants = vec![false];
                if leap == Some(month) {
                    variants.push(true);
                }
                for is_leap in variants {
                    let code = if is_leap { -(month as i8) } else { month as i8 };
                    let first = LunarMonth::from_ym(year, code)
                        .unwrap()
                        .first_solar_date()
                        .unwrap();
                    let mut start = days_from_civil(first.year, first.month, first.day);
                    if let Some(&(fixed, model)) = corrections.get(&(year, month, is_leap)) {
                        assert_eq!(
                            start, model,
                            "corrections.txt records the backend's date for {year}-{month}"
                        );
                        assert_eq!(
                            (fixed - start).abs(),
                            1,
                            "corrections move a month by one day"
                        );
                        start = fixed;
                    }
                    starts.push(((year, month, is_leap), start));
                }
            }
        }
        let applied = starts
            .iter()
            .filter(|(key, _)| corrections.contains_key(key))
            .count();
        assert_eq!(
            applied,
            corrections.len(),
            "every correction must name an existing month"
        );

        let header: String = include_str!("../data/lunar_table/lunar_years.txt")
            .lines()
            .take_while(|line| line.starts_with('#') || line.is_empty())
            .map(|line| format!("{line}\n"))
            .collect();
        let mut expected = header;
        let mut i = 0;
        for year in MODEL_FIRST_YEAR..=TABLE_LAST_YEAR {
            let new_year = civil_from_days(starts[i].1);
            let leap = crate::astronomical::lunar_year::leap_month(year)
                .unwrap()
                .unwrap_or(0);
            write!(
                expected,
                "{year} {:02}-{:02} {leap:>2}",
                new_year.month, new_year.day
            )
            .unwrap();
            while starts[i].0.0 == year {
                let length = starts[i + 1].1 - starts[i].1;
                // Validate before anything is written: a bad correction could
                // otherwise regenerate a table that build.rs then refuses.
                assert!(
                    length == 29 || length == 30,
                    "lunar month {:?} would be {length} days long; check corrections.txt",
                    starts[i].0
                );
                write!(expected, " {length}").unwrap();
                i += 1;
            }
            expected.push('\n');
        }

        let path = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/data/lunar_table/lunar_years.txt"
        );
        if std::env::var("LUNAR_LITE_REGENERATE_TABLE").as_deref() == Ok("1") {
            std::fs::write(path, &expected).unwrap();
            return;
        }
        assert!(
            // Compare line by line so a CRLF checkout (core.autocrlf) is not "stale".
            std::fs::read_to_string(path)
                .unwrap()
                .lines()
                .eq(expected.lines()),
            "data/lunar_table/lunar_years.txt is stale; regenerate it with \
             LUNAR_LITE_REGENERATE_TABLE=1 cargo test --lib table::tests"
        );
    }
}
