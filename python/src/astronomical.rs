//! Solar terms and the four pillars, which need the core crate's
//! `astronomical` feature.

use lunar_core as core;
use pyo3::prelude::*;
use pyo3::types::{PyDateTime, PyDelta, PyTzInfo};

use crate::{Int, LunarError, SolarArg, SolarDate, StemBranch, to_py_err};

/// One of the 24 solar terms (节气), in the order they fall in a solar year.
///
/// The first is XIAO_HAN (小寒) in early January and the last is DONG_ZHI (冬至)
/// in late December.
#[pyclass(frozen, eq, ord, hash, module = "lunar_lite")]
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum SolarTerm {
    #[pyo3(name = "XIAO_HAN")]
    XiaoHan,
    #[pyo3(name = "DA_HAN")]
    DaHan,
    #[pyo3(name = "LI_CHUN")]
    LiChun,
    #[pyo3(name = "YU_SHUI")]
    YuShui,
    #[pyo3(name = "JING_ZHE")]
    JingZhe,
    #[pyo3(name = "CHUN_FEN")]
    ChunFen,
    #[pyo3(name = "QING_MING")]
    QingMing,
    #[pyo3(name = "GU_YU")]
    GuYu,
    #[pyo3(name = "LI_XIA")]
    LiXia,
    #[pyo3(name = "XIAO_MAN")]
    XiaoMan,
    #[pyo3(name = "MANG_ZHONG")]
    MangZhong,
    #[pyo3(name = "XIA_ZHI")]
    XiaZhi,
    #[pyo3(name = "XIAO_SHU")]
    XiaoShu,
    #[pyo3(name = "DA_SHU")]
    DaShu,
    #[pyo3(name = "LI_QIU")]
    LiQiu,
    #[pyo3(name = "CHU_SHU")]
    ChuShu,
    #[pyo3(name = "BAI_LU")]
    BaiLu,
    #[pyo3(name = "QIU_FEN")]
    QiuFen,
    #[pyo3(name = "HAN_LU")]
    HanLu,
    #[pyo3(name = "SHUANG_JIANG")]
    ShuangJiang,
    #[pyo3(name = "LI_DONG")]
    LiDong,
    #[pyo3(name = "XIAO_XUE")]
    XiaoXue,
    #[pyo3(name = "DA_XUE")]
    DaXue,
    #[pyo3(name = "DONG_ZHI")]
    DongZhi,
}

impl From<core::SolarTerm> for SolarTerm {
    fn from(term: core::SolarTerm) -> Self {
        match term {
            core::SolarTerm::XiaoHan => Self::XiaoHan,
            core::SolarTerm::DaHan => Self::DaHan,
            core::SolarTerm::LiChun => Self::LiChun,
            core::SolarTerm::YuShui => Self::YuShui,
            core::SolarTerm::JingZhe => Self::JingZhe,
            core::SolarTerm::ChunFen => Self::ChunFen,
            core::SolarTerm::QingMing => Self::QingMing,
            core::SolarTerm::GuYu => Self::GuYu,
            core::SolarTerm::LiXia => Self::LiXia,
            core::SolarTerm::XiaoMan => Self::XiaoMan,
            core::SolarTerm::MangZhong => Self::MangZhong,
            core::SolarTerm::XiaZhi => Self::XiaZhi,
            core::SolarTerm::XiaoShu => Self::XiaoShu,
            core::SolarTerm::DaShu => Self::DaShu,
            core::SolarTerm::LiQiu => Self::LiQiu,
            core::SolarTerm::ChuShu => Self::ChuShu,
            core::SolarTerm::BaiLu => Self::BaiLu,
            core::SolarTerm::QiuFen => Self::QiuFen,
            core::SolarTerm::HanLu => Self::HanLu,
            core::SolarTerm::ShuangJiang => Self::ShuangJiang,
            core::SolarTerm::LiDong => Self::LiDong,
            core::SolarTerm::XiaoXue => Self::XiaoXue,
            core::SolarTerm::DaXue => Self::DaXue,
            core::SolarTerm::DongZhi => Self::DongZhi,
        }
    }
}

impl SolarTerm {
    /// The variants are in the core crate's order.
    fn to_core(self) -> core::SolarTerm {
        core::SolarTerm::from_index(self as usize)
    }
}

#[pymethods]
impl SolarTerm {
    /// Return all 24 terms in order, 小寒 first.
    #[staticmethod]
    fn all() -> Vec<Self> {
        core::SolarTerm::ALL.into_iter().map(Self::from).collect()
    }

    /// Return the term with a simplified-Chinese name such as '清明', or None.
    #[staticmethod]
    fn from_chinese_name(name: &str) -> Option<Self> {
        core::SolarTerm::from_chinese_name(name).map(Self::from)
    }

    /// The position in the solar year, from 0 (小寒) to 23 (冬至).
    #[getter]
    fn index(&self) -> usize {
        self.to_core().index()
    }

    /// The name in simplified Chinese, such as '清明'.
    #[getter]
    fn chinese_name(&self) -> &'static str {
        self.to_core().chinese_name()
    }

    /// Whether this is one of the twelve 节, which start a solar month.
    #[getter]
    fn is_jie(&self) -> bool {
        self.to_core().is_jie()
    }
}

/// The moment a solar term begins, in China Standard Time (UTC+8).
#[pyclass(frozen, eq, ord, hash, module = "lunar_lite")]
#[derive(PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct SolarTermDateTime(core::SolarTermDateTime);

#[pymethods]
impl SolarTermDateTime {
    /// The solar date.
    #[getter]
    fn date(&self) -> SolarDate {
        SolarDate(self.0.date)
    }

    /// The hour, 0 to 23.
    #[getter]
    fn hour(&self) -> u8 {
        self.0.hour
    }

    /// The minute, 0 to 59.
    #[getter]
    fn minute(&self) -> u8 {
        self.0.minute
    }

    /// The second, 0 to 59.
    #[getter]
    fn second(&self) -> u8 {
        self.0.second
    }

    /// Return a datetime.datetime with the same fields and a UTC+8 time zone.
    ///
    /// The date is copied as in SolarDate.to_date(), with the same limits before
    /// 15 October 1582.
    fn to_datetime<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyDateTime>> {
        let core::SolarTermDateTime {
            date,
            hour,
            minute,
            second,
        } = self.0;
        let utc_plus_8 = PyTzInfo::fixed_offset(py, PyDelta::new(py, 0, 8 * 3600, 0, false)?)?;
        // Gives the error for a date that Python cannot represent.
        SolarDate(date).to_date(py)?;
        PyDateTime::new(
            py,
            date.year,
            date.month,
            date.day,
            hour,
            minute,
            second,
            0,
            Some(&utc_plus_8),
        )
    }

    fn __repr__(&self) -> String {
        let core::SolarTermDateTime {
            date,
            hour,
            minute,
            second,
        } = self.0;
        format!(
            "<SolarTermDateTime {:04}-{:02}-{:02} {hour:02}:{minute:02}:{second:02}>",
            date.year, date.month, date.day
        )
    }
}

/// The four pillars (四柱) of a date and time.
///
/// str() gives the year, month, day and hour pillars separated by spaces.
#[pyclass(frozen, eq, hash, module = "lunar_lite")]
#[derive(PartialEq, Eq, Hash)]
pub struct FourPillars(core::FourPillars);

#[pymethods]
impl FourPillars {
    /// The year pillar (年柱).
    #[getter]
    fn yearly(&self) -> StemBranch {
        StemBranch(self.0.yearly)
    }

    /// The month pillar (月柱).
    #[getter]
    fn monthly(&self) -> StemBranch {
        StemBranch(self.0.monthly)
    }

    /// The day pillar (日柱).
    #[getter]
    fn daily(&self) -> StemBranch {
        StemBranch(self.0.daily)
    }

    /// The hour pillar (时柱).
    #[getter]
    fn hourly(&self) -> StemBranch {
        StemBranch(self.0.hourly)
    }

    fn __str__(&self) -> String {
        let core::FourPillars {
            yearly,
            monthly,
            daily,
            hourly,
        } = self.0;
        format!("{yearly} {monthly} {daily} {hourly}")
    }

    fn __repr__(&self) -> String {
        format!("<FourPillars {}>", self.__str__())
    }
}

/// Return the solar term that begins on a date, or None.
///
/// Days are China Standard Time (UTC+8). Accepts a SolarDate or a datetime.date.
#[pyfunction]
pub fn solar_term_on(date: SolarArg) -> PyResult<Option<SolarTerm>> {
    let term = core::solar_term_on(date.0).map_err(to_py_err)?;
    Ok(term.map(SolarTerm::from))
}

/// Return the solar term in effect on a date and when it began.
///
/// A term that begins during the day counts for the whole day. Accepts a
/// SolarDate or a datetime.date. Raises LunarError for 1 to 4 January of year 1,
/// before the first supported term.
#[pyfunction]
pub fn current_solar_term(date: SolarArg) -> PyResult<(SolarTerm, SolarTermDateTime)> {
    let (term, starts) = core::current_solar_term(date.0).map_err(to_py_err)?;
    Ok((term.into(), SolarTermDateTime(starts)))
}

/// Return when a solar term begins in a solar year from 1 to 9999.
///
/// In some years before 1582 and after 9244, 小寒 falls in late December of the
/// year before.
#[pyfunction]
pub fn solar_term_datetime(
    year: Int<i32>,
    term: &Bound<'_, SolarTerm>,
) -> PyResult<SolarTermDateTime> {
    core::solar_term_datetime(year.0, term.get().to_core())
        .map(SolarTermDateTime)
        .map_err(to_py_err)
}

/// Return the four pillars of a solar date and a 时辰 index from time_index().
///
/// year_divide is when the year pillar changes: 'exact' for the date of 立春, or
/// 'normal' for Chinese New Year. month_divide is when the month pillar changes:
/// 'exact' for the second each 节 begins, or 'normal' for lunar months. Index 12
/// (23:00 to 23:59) counts as the next day. Accepts a SolarDate or a
/// datetime.date.
#[pyfunction]
#[pyo3(signature = (date, time_index, *, year_divide = "exact", month_divide = "exact"))]
pub fn four_pillars_from_solar_date(
    date: SolarArg,
    time_index: Int<u8>,
    year_divide: &str,
    month_divide: &str,
) -> PyResult<FourPillars> {
    let options = core::StemBranchOptions {
        year: match year_divide {
            "exact" => core::YearDivide::Exact,
            "normal" => core::YearDivide::Normal,
            other => return Err(invalid_divide("year_divide", other)),
        },
        month: match month_divide {
            "exact" => core::MonthDivide::Exact,
            "normal" => core::MonthDivide::Normal,
            other => return Err(invalid_divide("month_divide", other)),
        },
    };
    core::four_pillars_from_solar_date_with_options(date.0, time_index.0, options)
        .map(FourPillars)
        .map_err(to_py_err)
}

fn invalid_divide(name: &str, value: &str) -> PyErr {
    LunarError::new_err(format!("{name} must be 'exact' or 'normal', not '{value}'"))
}
