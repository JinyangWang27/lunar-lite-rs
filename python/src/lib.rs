//! Python bindings for `lunar-lite`.
//!
//! This crate only converts types and errors. Every calendar rule, including
//! validation and ordering, lives in the core crate. The `///` comments on
//! exposed items become Python docstrings, so they are written for Python
//! readers; keep them and `lunar_lite.pyi` in step.

use std::fmt::Display;

use lunar_core as core;
use pyo3::create_exception;
use pyo3::exceptions::{PyOverflowError, PyTypeError, PyValueError};
use pyo3::prelude::*;
use pyo3::types::PyDate;

#[cfg(feature = "astronomical")]
mod astronomical;

create_exception!(
    lunar_lite,
    LunarError,
    PyValueError,
    "A date, time or year that does not exist or is outside the supported range."
);

/// Converts a core error into the Python exception, keeping its message.
fn to_py_err(error: impl Display) -> PyErr {
    LunarError::new_err(error.to_string())
}

/// An integer argument. One that does not fit the core crate's type raises
/// `LunarError`, like any other out-of-range value, instead of `OverflowError`.
struct Int<T>(T);

impl<'a, 'py, T> FromPyObject<'a, 'py> for Int<T>
where
    T: FromPyObject<'a, 'py, Error = PyErr>,
{
    type Error = PyErr;

    fn extract(value: Borrowed<'a, 'py, PyAny>) -> PyResult<Self> {
        value.extract::<T>().map(Self).map_err(|error| {
            if error.is_instance_of::<PyOverflowError>(value.py()) {
                to_py_err(format_args!("Value {} is out of range", value.as_any()))
            } else {
                error
            }
        })
    }
}

/// Copies the year, month and day of a `datetime.date`.
fn solar_from_date(date: &Bound<'_, PyDate>) -> PyResult<core::SolarDate> {
    Ok(core::SolarDate {
        year: date.getattr("year")?.extract()?,
        month: date.getattr("month")?.extract()?,
        day: date.getattr("day")?.extract()?,
    })
}

/// A solar-date argument: a `SolarDate` or a `datetime.date`.
struct SolarArg(core::SolarDate);

impl<'a, 'py> FromPyObject<'a, 'py> for SolarArg {
    type Error = PyErr;

    fn extract(value: Borrowed<'a, 'py, PyAny>) -> PyResult<Self> {
        if let Ok(date) = value.cast::<SolarDate>() {
            Ok(Self(date.get().0))
        } else if let Ok(date) = value.cast::<PyDate>() {
            solar_from_date(&date).map(Self)
        } else {
            Err(PyTypeError::new_err(format!(
                "expected datetime.date or SolarDate, not {}",
                value.get_type().name()?
            )))
        }
    }
}

/// A date in the solar calendar, from year 1 to 9999.
///
/// Dates before 15 October 1582 are in the Julian calendar, and 5 to 14 October
/// 1582 do not exist. Raises LunarError if the date is not a real one.
#[pyclass(frozen, eq, ord, hash, module = "lunar_lite")]
#[derive(PartialEq, Eq, PartialOrd, Ord, Hash)]
struct SolarDate(core::SolarDate);

#[pymethods]
impl SolarDate {
    #[new]
    fn new(year: Int<i32>, month: Int<u8>, day: Int<u8>) -> PyResult<Self> {
        Self::checked(core::SolarDate {
            year: year.0,
            month: month.0,
            day: day.0,
        })
    }

    /// Return the SolarDate with the same year, month and day as a datetime.date.
    ///
    /// The fields are copied as they are. Before 15 October 1582 the same fields
    /// name a different day: datetime.date extends the Gregorian calendar
    /// backwards, while SolarDate uses the Julian calendar. The time of a
    /// datetime.datetime is ignored.
    #[staticmethod]
    fn from_date(date: &Bound<'_, PyDate>) -> PyResult<Self> {
        Self::checked(solar_from_date(date)?)
    }

    /// Return the datetime.date with the same year, month and day.
    ///
    /// The fields are copied as they are; see from_date() for dates before 15
    /// October 1582. Raises LunarError for a Julian leap day that datetime.date
    /// does not have, such as 29 February 1500.
    fn to_date<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyDate>> {
        PyDate::new(py, self.0.year, self.0.month, self.0.day).map_err(|_| {
            to_py_err(format_args!(
                "datetime.date cannot represent {}",
                self.__repr__()
            ))
        })
    }

    /// The year, 1 to 9999.
    #[getter]
    fn year(&self) -> i32 {
        self.0.year
    }

    /// The month, 1 to 12.
    #[getter]
    fn month(&self) -> u8 {
        self.0.month
    }

    /// The day of the month, 1 to 31.
    #[getter]
    fn day(&self) -> u8 {
        self.0.day
    }

    fn __repr__(&self) -> String {
        let core::SolarDate { year, month, day } = self.0;
        format!("SolarDate(year={year}, month={month}, day={day})")
    }

    fn __getnewargs__(&self) -> (i32, u8, u8) {
        (self.0.year, self.0.month, self.0.day)
    }
}

impl SolarDate {
    /// The core crate has no public solar-date validator, but conversion
    /// validates first and succeeds for every valid date in range.
    fn checked(date: core::SolarDate) -> PyResult<Self> {
        core::solar_to_lunar(date).map_err(to_py_err)?;
        Ok(Self(date))
    }
}

/// A date in the Chinese lunar calendar.
///
/// is_leap_month marks the second of two months with the same number. Raises
/// LunarError if the date does not exist, for example in a leap month that the
/// year does not have.
///
/// Dates order by year, month, day and then is_leap_month. In a year with a leap
/// month that is not always the order in time; sort with key=lunar_to_solar for
/// that.
#[pyclass(frozen, eq, ord, hash, module = "lunar_lite")]
#[derive(PartialEq, Eq, PartialOrd, Ord, Hash)]
struct LunarDate(core::LunarDate);

#[pymethods]
impl LunarDate {
    #[new]
    #[pyo3(signature = (year, month, day, is_leap_month = false))]
    fn new(year: Int<i32>, month: Int<u8>, day: Int<u8>, is_leap_month: bool) -> PyResult<Self> {
        let date = core::LunarDate {
            year: year.0,
            month: month.0,
            day: day.0,
            is_leap_month,
        };
        core::validate_lunar_date(date).map_err(to_py_err)?;
        Ok(Self(date))
    }

    /// The lunar year: the solar year in which it begins.
    #[getter]
    fn year(&self) -> i32 {
        self.0.year
    }

    /// The month, 1 to 12.
    #[getter]
    fn month(&self) -> u8 {
        self.0.month
    }

    /// The day of the month, 1 to 30.
    #[getter]
    fn day(&self) -> u8 {
        self.0.day
    }

    /// Whether this is the leap month with this number.
    #[getter]
    fn is_leap_month(&self) -> bool {
        self.0.is_leap_month
    }

    /// Return the date in Chinese, such as '甲辰年正月初一'.
    fn to_chinese_string(&self) -> String {
        self.0.to_chinese_string()
    }

    /// Return the month's Chinese name, such as '正月' or '闰二月'.
    fn chinese_month_name(&self) -> &'static str {
        self.0.chinese_month_name()
    }

    /// Return the day's Chinese name, such as '初一' or '廿九'.
    fn chinese_day_name(&self) -> &'static str {
        self.0.chinese_day_name()
    }

    fn __repr__(&self) -> String {
        let core::LunarDate {
            year,
            month,
            day,
            is_leap_month,
        } = self.0;
        let is_leap_month = if is_leap_month { "True" } else { "False" };
        format!("LunarDate(year={year}, month={month}, day={day}, is_leap_month={is_leap_month})")
    }

    fn __getnewargs__(&self) -> (i32, u8, u8, bool) {
        (self.0.year, self.0.month, self.0.day, self.0.is_leap_month)
    }
}

/// One of the sixty stem-branch (干支) pairs, such as 甲子.
///
/// str() gives the two characters. Instances come from lunar_year_stem_branch()
/// and FourPillars.
#[pyclass(frozen, eq, hash, module = "lunar_lite")]
#[derive(PartialEq, Eq, Hash)]
struct StemBranch(core::StemBranch);

#[pymethods]
impl StemBranch {
    /// The Heavenly Stem (天干), such as '甲'.
    #[getter]
    fn stem(&self) -> &'static str {
        self.0.stem().chinese_name()
    }

    /// The Earthly Branch (地支), such as '子'.
    #[getter]
    fn branch(&self) -> &'static str {
        self.0.branch().chinese_name()
    }

    /// The zodiac animal (生肖) of the branch, such as '鼠'.
    #[getter]
    fn zodiac(&self) -> &'static str {
        self.0.branch().chinese_zodiac()
    }

    /// The position in the sixty-step cycle, from 0 (甲子) to 59 (癸亥).
    #[getter]
    fn cycle_index(&self) -> usize {
        self.0.cycle_index()
    }

    fn __str__(&self) -> String {
        self.0.to_string()
    }

    fn __repr__(&self) -> String {
        format!("<StemBranch {}>", self.0)
    }
}

/// Convert a solar date to a lunar date.
///
/// Accepts a SolarDate or a datetime.date, whose fields are read as in
/// SolarDate.from_date().
#[pyfunction]
fn solar_to_lunar(date: SolarArg) -> PyResult<LunarDate> {
    core::solar_to_lunar(date.0)
        .map(LunarDate)
        .map_err(to_py_err)
}

/// Convert a lunar date to a solar date.
///
/// Raises LunarError if the solar date falls outside years 1 to 9999.
#[pyfunction]
fn lunar_to_solar(date: &Bound<'_, LunarDate>) -> PyResult<SolarDate> {
    core::lunar_to_solar(date.get().0)
        .map(SolarDate)
        .map_err(to_py_err)
}

/// Return the number of the month that a lunar year repeats, or None.
#[pyfunction]
fn leap_month(year: Int<i32>) -> PyResult<Option<u8>> {
    core::leap_month(year.0).map_err(to_py_err)
}

/// Return whether a lunar year has a leap month.
#[pyfunction]
fn has_leap_month(year: Int<i32>) -> PyResult<bool> {
    core::has_leap_month(year.0).map_err(to_py_err)
}

/// Return the number of days in a lunar month, 29 or 30 (28 for the
/// twelfth month of lunar year 236).
///
/// Raises LunarError if the year has no such month or leap month.
#[pyfunction]
#[pyo3(signature = (year, month, is_leap_month = false))]
fn lunar_month_days(year: Int<i32>, month: Int<u8>, is_leap_month: bool) -> PyResult<u8> {
    core::lunar_month_days(year.0, month.0, is_leap_month).map_err(to_py_err)
}

/// Return the stem-branch of a lunar year, which begins at Chinese New Year.
///
/// The year pillar of four_pillars_from_solar_date() begins at 立春 instead,
/// unless told otherwise.
#[pyfunction]
fn lunar_year_stem_branch(lunar_year: Int<i32>) -> StemBranch {
    StemBranch(core::lunar_year_stem_branch(lunar_year.0))
}

/// Return the 时辰 index of a clock time, from 0 to 12.
///
/// 子时 is split in two: 0 is 00:00 to 00:59 and 12 is 23:00 to 23:59. Each index
/// between covers two hours, so 1 is 01:00 to 02:59.
#[pyfunction]
fn time_index(hour: Int<u8>, minute: Int<u8>) -> PyResult<u8> {
    core::time_index(hour.0, minute.0).map_err(to_py_err)
}

/// Chinese lunar calendar conversion, solar terms and four pillars.
#[pymodule]
mod lunar_lite {
    #[pymodule_export]
    use super::{
        LunarDate, LunarError, SolarDate, StemBranch, has_leap_month, leap_month, lunar_month_days,
        lunar_to_solar, lunar_year_stem_branch, solar_to_lunar, time_index,
    };

    #[cfg(feature = "astronomical")]
    #[pymodule_export]
    use super::astronomical::{
        FourPillars, SolarTerm, SolarTermDateTime, current_solar_term,
        four_pillars_from_solar_date, solar_term_datetime, solar_term_on,
    };

    #[pymodule_export]
    #[allow(non_upper_case_globals)]
    const __version__: &str = env!("CARGO_PKG_VERSION");
}
