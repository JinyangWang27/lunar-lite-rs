//! The 24 solar terms (二十四节气).
//!
//! [`SolarTerm`] names a term and is always available. Locating a term in a
//! year needs the `astronomical` feature: see [`solar_term_datetime`],
//! [`solar_term_on`] and [`current_solar_term`].

/// One of the 24 solar terms (节气), in the order they fall in a Gregorian
/// year: [`SolarTerm::XiaoHan`] (小寒) in early January to
/// [`SolarTerm::DongZhi`] (冬至) in late December.
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "snake_case"))]
#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Hash)]
pub enum SolarTerm {
    /// 小寒, Minor Cold (early January).
    XiaoHan,
    /// 大寒, Major Cold.
    DaHan,
    /// 立春, Start of Spring (early February).
    LiChun,
    /// 雨水, Rain Water.
    YuShui,
    /// 惊蛰, Awakening of Insects.
    JingZhe,
    /// 春分, Spring Equinox.
    ChunFen,
    /// 清明, Pure Brightness.
    QingMing,
    /// 谷雨, Grain Rain.
    GuYu,
    /// 立夏, Start of Summer.
    LiXia,
    /// 小满, Grain Buds.
    XiaoMan,
    /// 芒种, Grain in Ear.
    MangZhong,
    /// 夏至, Summer Solstice.
    XiaZhi,
    /// 小暑, Minor Heat.
    XiaoShu,
    /// 大暑, Major Heat.
    DaShu,
    /// 立秋, Start of Autumn.
    LiQiu,
    /// 处暑, End of Heat.
    ChuShu,
    /// 白露, White Dew.
    BaiLu,
    /// 秋分, Autumn Equinox.
    QiuFen,
    /// 寒露, Cold Dew.
    HanLu,
    /// 霜降, Frost's Descent.
    ShuangJiang,
    /// 立冬, Start of Winter.
    LiDong,
    /// 小雪, Minor Snow.
    XiaoXue,
    /// 大雪, Major Snow.
    DaXue,
    /// 冬至, Winter Solstice (late December).
    DongZhi,
}

const SOLAR_TERM_NAMES: [&str; 24] = [
    "小寒", "大寒", "立春", "雨水", "惊蛰", "春分", "清明", "谷雨", "立夏", "小满", "芒种", "夏至",
    "小暑", "大暑", "立秋", "处暑", "白露", "秋分", "寒露", "霜降", "立冬", "小雪", "大雪", "冬至",
];

impl SolarTerm {
    /// All 24 terms in Gregorian-year order, 小寒 first.
    pub const ALL: [SolarTerm; 24] = [
        SolarTerm::XiaoHan,
        SolarTerm::DaHan,
        SolarTerm::LiChun,
        SolarTerm::YuShui,
        SolarTerm::JingZhe,
        SolarTerm::ChunFen,
        SolarTerm::QingMing,
        SolarTerm::GuYu,
        SolarTerm::LiXia,
        SolarTerm::XiaoMan,
        SolarTerm::MangZhong,
        SolarTerm::XiaZhi,
        SolarTerm::XiaoShu,
        SolarTerm::DaShu,
        SolarTerm::LiQiu,
        SolarTerm::ChuShu,
        SolarTerm::BaiLu,
        SolarTerm::QiuFen,
        SolarTerm::HanLu,
        SolarTerm::ShuangJiang,
        SolarTerm::LiDong,
        SolarTerm::XiaoXue,
        SolarTerm::DaXue,
        SolarTerm::DongZhi,
    ];

    /// This term's zero-based position in [`SolarTerm::ALL`] (小寒 = 0,
    /// 冬至 = 23).
    pub const fn index(self) -> usize {
        self as usize
    }

    /// The term at `index` in [`SolarTerm::ALL`], wrapping modulo 24.
    pub const fn from_index(index: usize) -> Self {
        Self::ALL[index % 24]
    }

    /// The term's name in simplified Chinese, such as `"清明"`.
    ///
    /// ```
    /// use lunar_lite::SolarTerm;
    ///
    /// assert_eq!(SolarTerm::QingMing.chinese_name(), "清明");
    /// ```
    pub const fn chinese_name(self) -> &'static str {
        SOLAR_TERM_NAMES[self.index()]
    }

    /// The term with this simplified-Chinese name, if any.
    ///
    /// ```
    /// use lunar_lite::SolarTerm;
    ///
    /// assert_eq!(SolarTerm::from_chinese_name("冬至"), Some(SolarTerm::DongZhi));
    /// assert_eq!(SolarTerm::from_chinese_name("春节"), None);
    /// ```
    pub fn from_chinese_name(name: &str) -> Option<Self> {
        SOLAR_TERM_NAMES
            .iter()
            .position(|candidate| *candidate == name)
            .map(Self::from_index)
    }

    /// Whether this term is a 节 (*jie*), one of the twelve that start a
    /// solar month (立春, 惊蛰, …, 小寒), rather than a 中气 (*zhongqi*).
    pub const fn is_jie(self) -> bool {
        self.index() % 2 == 0
    }

    /// The term after this one, wrapping from 冬至 to 小寒.
    pub const fn next(self) -> Self {
        Self::from_index(self.index() + 1)
    }

    /// The term before this one, wrapping from 小寒 to 冬至.
    pub const fn previous(self) -> Self {
        Self::from_index(self.index() + 23)
    }
}

#[cfg(feature = "astronomical")]
mod locate {
    use super::SolarTerm;
    use crate::SolarDate;
    use crate::astronomical::solar_term;
    use crate::calendar::validate_solar_date;
    use crate::error::LunarError;
    use crate::solar_term_datetime::SolarTermDateTime;
    use crate::solar_terms::{MAX_YEAR, MIN_YEAR};

    /// Returns when `term` falls in the Gregorian year `year`, as a China
    /// Standard Time (UTC+8) wall-clock datetime.
    ///
    /// A year's terms are the 24 that follow 冬至 of the year before, so the
    /// result's `date.year` is `year` for every term but one: 小寒 can fall in
    /// late December of the year before. That happens in some years from 833
    /// to 1582, when the Julian calendar had drifted late against the
    /// seasons, and from 9245 on, as the Gregorian year's small surplus over
    /// the tropical year adds up. The time comes from the same astronomical
    /// backend as [`li_chun_datetime`](crate::li_chun_datetime).
    ///
    /// For 1901–2100 the dates match the Hong Kong Observatory's published
    /// tables except for six terms that fall within minutes of midnight.
    ///
    /// # Errors
    ///
    /// Returns [`LunarError::SolarYearOutOfRange`] when `year` is outside
    /// `1..=9999`.
    ///
    /// # Examples
    ///
    /// ```
    /// use lunar_lite::{SolarDate, SolarTerm, solar_term_datetime};
    ///
    /// let qing_ming = solar_term_datetime(2025, SolarTerm::QingMing).unwrap();
    /// assert_eq!(qing_ming.date, SolarDate { year: 2025, month: 4, day: 4 });
    /// ```
    pub fn solar_term_datetime(
        year: i32,
        term: SolarTerm,
    ) -> Result<SolarTermDateTime, LunarError> {
        if !(MIN_YEAR..=MAX_YEAR).contains(&year) {
            return Err(LunarError::SolarYearOutOfRange { year });
        }
        Ok(term_time(year, term))
    }

    /// `term` of `year` without the range check. The backend extrapolates
    /// smoothly, so this also serves year 10000, whose 小寒 falls on the last
    /// supported day, 31 December 9999.
    fn term_time(year: i32, term: SolarTerm) -> SolarTermDateTime {
        // The backend counts from the previous year's 冬至 (index 0), so 小寒
        // is index 1 and this year's 冬至 is index 24.
        let time = solar_term::term_datetime(year, term.index() as i32 + 1);
        SolarTermDateTime {
            date: time.date,
            hour: time.hour,
            minute: time.minute,
            second: time.second,
        }
    }

    /// Returns the solar term that starts on `date`, if one does.
    ///
    /// Days are China Standard Time (UTC+8), as in published Chinese
    /// calendars.
    ///
    /// # Errors
    ///
    /// Returns [`LunarError::InvalidSolarDate`] or
    /// [`LunarError::SolarYearOutOfRange`] for an invalid date.
    ///
    /// # Examples
    ///
    /// ```
    /// use lunar_lite::{SolarDate, SolarTerm, solar_term_on};
    ///
    /// let date = SolarDate { year: 2024, month: 12, day: 21 };
    /// assert_eq!(solar_term_on(date).unwrap(), Some(SolarTerm::DongZhi));
    ///
    /// let date = SolarDate { year: 2024, month: 12, day: 22 };
    /// assert_eq!(solar_term_on(date).unwrap(), None);
    /// ```
    pub fn solar_term_on(date: SolarDate) -> Result<Option<SolarTerm>, LunarError> {
        validate_solar_date(date)?;
        match current_solar_term(date) {
            Ok((term, time)) => Ok((time.date == date).then_some(term)),
            // Early January of year 1 precedes the first supported term, so
            // no term starts on it.
            Err(LunarError::SolarYearOutOfRange { year }) if year < MIN_YEAR => Ok(None),
            Err(error) => Err(error),
        }
    }

    /// Returns the solar term in effect on `date`: the latest term that
    /// starts on or before that day, with the datetime it starts.
    ///
    /// For 1 to 4 January of year 1, before that year's 小寒, there is no
    /// supported earlier term and this returns
    /// [`LunarError::SolarYearOutOfRange`] for year 0.
    ///
    /// # Errors
    ///
    /// Returns [`LunarError::InvalidSolarDate`] or
    /// [`LunarError::SolarYearOutOfRange`] for an invalid date.
    ///
    /// # Examples
    ///
    /// ```
    /// use lunar_lite::{SolarDate, SolarTerm, current_solar_term};
    ///
    /// let date = SolarDate { year: 2025, month: 1, day: 3 };
    /// let (term, starts) = current_solar_term(date).unwrap();
    /// assert_eq!(term, SolarTerm::DongZhi);
    /// assert_eq!(starts.date, SolarDate { year: 2024, month: 12, day: 21 });
    /// ```
    pub fn current_solar_term(
        date: SolarDate,
    ) -> Result<(SolarTerm, SolarTermDateTime), LunarError> {
        validate_solar_date(date)?;
        // Terms are about 15 days apart, so start from the first term of the
        // next month and step back until one starts on or before the date.
        let next_month_index = usize::from(date.month) * 2;
        let mut term = SolarTerm::from_index(next_month_index);
        let mut year = date.year + i32::from(date.month == 12);
        loop {
            // In December 9999 the first candidate is 小寒 of year 10000, which
            // falls on 31 December 9999, so evaluate it without the range check.
            let time = if year > MAX_YEAR {
                term_time(year, term)
            } else {
                solar_term_datetime(year, term)?
            };
            if time.date <= date {
                return Ok((term, time));
            }
            if term == SolarTerm::XiaoHan {
                year -= 1;
            }
            term = term.previous();
        }
    }
}

#[cfg(feature = "astronomical")]
pub use locate::{current_solar_term, solar_term_datetime, solar_term_on};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn index_round_trips_and_names_are_unique() {
        for (index, term) in SolarTerm::ALL.into_iter().enumerate() {
            assert_eq!(term.index(), index);
            assert_eq!(SolarTerm::from_index(index), term);
            assert_eq!(
                SolarTerm::from_chinese_name(term.chinese_name()),
                Some(term)
            );
        }
    }

    #[test]
    fn next_and_previous_wrap() {
        assert_eq!(SolarTerm::DongZhi.next(), SolarTerm::XiaoHan);
        assert_eq!(SolarTerm::XiaoHan.previous(), SolarTerm::DongZhi);
        for term in SolarTerm::ALL {
            assert_eq!(term.next().previous(), term);
        }
    }

    #[test]
    fn jie_are_the_month_starting_terms() {
        let jie: Vec<_> = SolarTerm::ALL.into_iter().filter(|t| t.is_jie()).collect();
        assert_eq!(jie.len(), 12);
        assert_eq!(jie[0], SolarTerm::XiaoHan);
        assert_eq!(jie[1], SolarTerm::LiChun);
        assert!(!SolarTerm::DongZhi.is_jie());
    }
}
