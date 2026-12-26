//! `lunar-lite` is a small library for Chinese lunisolar date conversion.
//!
//! It converts between the Gregorian (solar) calendar and the Chinese lunar
//! calendar, and exposes the sexagenary cycle (六十甲子) of Heavenly Stems and
//! Earthly Branches.
//!
//! # Examples
//!
//! ```
//! use lunar_lite::{solar_to_lunar, lunar_to_solar, SolarDate, LunarDate};
//!
//! let solar = SolarDate { year: 2024, month: 2, day: 10 };
//! let lunar = solar_to_lunar(solar).unwrap();
//! assert_eq!(lunar, LunarDate { year: 2024, month: 1, day: 1, is_leap_month: false });
//!
//! // Round-trips back to the original solar date.
//! assert_eq!(lunar_to_solar(lunar).unwrap(), solar);
//! ```
//!
//! # Backends and supported range
//!
//! `lunar-lite` has two calendar backends:
//!
//! - A compact **lunar-year table** for lunar years `1..=2150` (about 8.4 KiB
//!   of data, integer-only lookups). It is always compiled in and answers
//!   every date it covers.
//! - A small **astronomical backend** (`astronomical` feature, on by default)
//!   for new-moon and solar-term calculation, with tyme4rs-compatible calendar
//!   behaviour. It answers dates outside the table and powers the solar-term,
//!   four-pillar and LiChun APIs. Portions of its kernel are adapted from
//!   MIT-licensed `6tail/tyme4rs`; see `LICENSE-THIRD-PARTY.md`.
//!
//! For lunar years `1..=1911` the table is the historical calendar: every
//! month starts on the day the calendar of the time gave, as far as the two
//! sources used for it agree; they differ on 185 months. In the years when
//! the first month was moved (改正朔: 9-23, 237-239, 690-700 and 762), months
//! are numbered as usual, from the 寅 month, not as they were numbered then.
//! See `data/lunar_table/historical_years.txt`.
//!
//! For `1912..=2150` the table is generated from the astronomical backend,
//! with one documented exception: eight lunar months between 1916 and 1957
//! start on the date published by the Hong Kong Observatory rather than one
//! day off, where the tyme4rs-compatible model disagrees with the published
//! calendar (for example, it put the 1954 Spring Festival on February 4
//! instead of February 3). The list, with sources, is in
//! `data/lunar_table/corrections.txt`.
//!
//! With the default features:
//!
//! - Solar conversion supports Gregorian years `1..=9999`.
//! - Lunar-month facts ([`leap_month`], [`lunar_month_days`]) accept lunar years
//!   `-1..=9999`.
//! - Full lunar-to-solar conversion additionally requires the resulting solar
//!   date to fall in solar years `1..=9999`. Every lunar year `-1` date lands
//!   before solar year 1, so [`lunar_to_solar`] reports
//!   [`LunarError::SolarYearOutOfRange`] there.
//! - Dates before `1582-10-15` use Julian-calendar semantics; the historical
//!   Gregorian reform gap `1582-10-05..=1582-10-14` is invalid.
//!
//! Solar years outside `1..=9999` return [`LunarError::SolarYearOutOfRange`];
//! lunar years outside `-1..=9999` return [`LunarError::LunarYearOutOfRange`].
//!
//! Support across the full `1..=9999` range means this crate returns a
//! deterministic result for every date in that range, not that every result is
//! historically or astronomically authoritative. Outside lunar years
//! `1..=2150`, and for solar terms in every year, the result is what the
//! astronomical model computes. Its ΔT and calibration tables are most accurate
//! near the modern era and extrapolate for years far from it. The README's
//! accuracy section has the details.
//!
//! Without the `astronomical` feature (`default-features = false`), every
//! conversion and lunar-month API covers lunar years `1..=2150` (solar dates
//! `0001-02-12..=2151-02-15`). Dates outside
//! it return [`LunarError::SolarYearOutOfRange`] or
//! [`LunarError::LunarYearOutOfRange`]. Results inside the range are identical
//! with or without the feature.
//!
//! # Japan and Korea: the calendar at UTC+9
//!
//! Everything above is the Chinese calendar, on China time (UTC+8). Japan's
//! old calendar (旧暦) and the modern Korean calendar follow the same rules on
//! their own clock, UTC+9. A new moon between 23:00 and midnight in China
//! falls on the next day there, so some months start a day later and a few
//! leap months move. [`solar_to_lunar_utc9`], [`lunar_to_solar_utc9`],
//! [`leap_month_utc9`] and [`lunar_month_days_utc9`] answer in that calendar
//! for lunar years `1912..=2100`, with or without the `astronomical` feature.
//!
//! Other functions that check or look up a lunar date, such as
//! [`validate_lunar_date`] and [`normalize_lunar_date`], use the Chinese
//! calendar.
//!
//! Japan abolished its old calendar, so no public body rules on it, and its
//! traditional rule does not settle the leap month of 2033: see
//! [`leap_month_utc9`].
//!
//! # Lunar month helpers
//!
//! `leap_month`, `has_leap_month`, `lunar_month_days`, and
//! `validate_lunar_date` expose calendar facts only. They do not encode
//! downstream chart-placement policy for how consumers should interpret leap
//! months. Invalid month and leap-month selections return
//! [`LunarError::InvalidLunarMonth`] from [`lunar_month_days`], while
//! [`validate_lunar_date`] reports full-date failures as
//! [`LunarError::InvalidLunarDate`].
//!
//! # Exact LiChun datetime
//!
//! [`li_chun_datetime`] returns the exact astronomical datetime of 立春
//! (LiChun, Start of Spring) for a given Gregorian year. This is a public
//! primitive for downstream crates that need second-level LiChun precision.
//!
//! Note: this does **not** change [`YearDivide::Exact`] semantics in the
//! four-pillar API, which remains date-level for compatibility.
//!
//! Requires the `astronomical` feature (on by default).
//!
//! # Solar terms and Chinese names
//!
//! [`SolarTerm`] names the 24 solar terms (节气). [`solar_term_datetime`],
//! [`solar_term_on`] and [`current_solar_term`] locate them; they need the
//! `astronomical` feature. [`LunarDate::to_chinese_string`] and the
//! `chinese_name` methods give simplified-Chinese text such as `甲辰年正月初一`.
//! [`ParsedLunarDate`] reads such text back (given a reference year, since a
//! stem-branch year repeats every 60 years), as well as forms like `腊月廿三`.
//! [`LunarDate`]'s `FromStr` reads text with a numbered year, such as
//! `2025年闰六月初一`.
//!
//! ```
//! # #[cfg(feature = "astronomical")] {
//! use lunar_lite::li_chun_datetime;
//!
//! let dt = li_chun_datetime(2000).unwrap();
//! assert_eq!((dt.date.year, dt.date.month, dt.date.day), (2000, 2, 4));
//! assert_eq!((dt.hour, dt.minute, dt.second), (20, 40, 24));
//! # }
//! ```
//!
//! # Features
//!
//! - `astronomical` (default): the astronomical backend. Extends conversion to
//!   solar years `1..=9999` and enables [`four_pillars_from_solar_date`],
//!   [`four_pillars_from_solar_date_with_options`], [`li_chun_datetime`] and
//!   the solar-term functions [`solar_term_datetime`], [`solar_term_on`] and
//!   [`current_solar_term`].
//!   Without it, the crate is table-only: a fraction of the code size, and
//!   conversions cost a few nanoseconds instead of about a microsecond.
//! - `serde`: derive `Serialize`/`Deserialize` for the public date,
//!   stem-branch and solar-term types, including [`ParsedLunarDate`].

#![cfg_attr(docsrs, feature(doc_cfg))]
// The crate docs link to items that only exist with the `astronomical`
// feature (docs.rs builds with all features); don't fail table-only doc builds.
#![cfg_attr(not(feature = "astronomical"), allow(rustdoc::broken_intra_doc_links))]

// Compile and run the README examples as doctests. They use the four-pillar
// API, so they need the default features.
#[cfg(all(doctest, feature = "astronomical"))]
#[doc = include_str!("../README.md")]
struct ReadmeDoctests;
#[cfg(all(doctest, feature = "astronomical"))]
#[doc = include_str!("../README.zh-CN.md")]
struct ReadmeZhDoctests;

#[cfg(feature = "astronomical")]
mod astronomical;
mod calendar;
mod chinese_names;
mod convert;
mod date;
mod error;
#[cfg(feature = "astronomical")]
mod four_pillars;
mod jieqi;
mod julian_day;
mod lunar_month;
mod normalize;
mod parse;
mod sexagenary;
#[cfg(feature = "astronomical")]
mod solar_term_datetime;
#[cfg(feature = "astronomical")]
mod solar_terms;
mod stem_branch;
mod table;
mod time_index;
mod utc9;

pub use convert::{lunar_to_solar, solar_to_lunar};
pub use date::{LunarDate, SolarDate};
pub use error::{LunarError, ParseLunarDateError, StemBranchError};
#[cfg(feature = "astronomical")]
#[cfg_attr(docsrs, doc(cfg(feature = "astronomical")))]
pub use four_pillars::{
    FourPillars, MonthDivide, StemBranchOptions, YearDivide, four_pillars_from_solar_date,
    four_pillars_from_solar_date_with_options,
};
pub use jieqi::SolarTerm;
#[cfg(feature = "astronomical")]
#[cfg_attr(docsrs, doc(cfg(feature = "astronomical")))]
pub use jieqi::{current_solar_term, solar_term_datetime, solar_term_on};
pub use lunar_month::{has_leap_month, leap_month, lunar_month_days, validate_lunar_date};
pub use normalize::normalize_lunar_date;
pub use parse::{ParsedLunarDate, ParsedLunarYear};
pub use sexagenary::{StemBranch, lunar_year_branch, lunar_year_stem, lunar_year_stem_branch};
#[cfg(feature = "astronomical")]
#[cfg_attr(docsrs, doc(cfg(feature = "astronomical")))]
pub use solar_term_datetime::{SolarTermDateTime, li_chun_datetime};
pub use stem_branch::{EARTHLY_BRANCHES, EarthlyBranch, HEAVENLY_STEMS, HeavenlyStem};
pub use time_index::{is_early_zi, is_late_zi, time_index, time_index_to_branch};
pub use utc9::{leap_month_utc9, lunar_month_days_utc9, lunar_to_solar_utc9, solar_to_lunar_utc9};
