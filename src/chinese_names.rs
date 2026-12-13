//! Simplified-Chinese names for lunar dates, stems, branches and zodiac animals.
//!
//! The names match the spelling used by published Chinese calendars and by
//! tyme4rs: 正月 … 十二月, 初一 … 三十, and 闰 for a leap month.

use std::fmt;

use crate::{EarthlyBranch, HeavenlyStem, LunarDate, StemBranch, lunar_year_stem_branch};

pub(crate) const STEM_NAMES: [&str; 10] =
    ["甲", "乙", "丙", "丁", "戊", "己", "庚", "辛", "壬", "癸"];

pub(crate) const BRANCH_NAMES: [&str; 12] = [
    "子", "丑", "寅", "卯", "辰", "巳", "午", "未", "申", "酉", "戌", "亥",
];

pub(crate) const ZODIAC_NAMES: [&str; 12] = [
    "鼠", "牛", "虎", "兔", "龙", "蛇", "马", "羊", "猴", "鸡", "狗", "猪",
];

const MONTH_NAMES: [&str; 12] = [
    "正月",
    "二月",
    "三月",
    "四月",
    "五月",
    "六月",
    "七月",
    "八月",
    "九月",
    "十月",
    "十一月",
    "十二月",
];

const LEAP_MONTH_NAMES: [&str; 12] = [
    "闰正月",
    "闰二月",
    "闰三月",
    "闰四月",
    "闰五月",
    "闰六月",
    "闰七月",
    "闰八月",
    "闰九月",
    "闰十月",
    "闰十一月",
    "闰十二月",
];

pub(crate) const DAY_NAMES: [&str; 30] = [
    "初一", "初二", "初三", "初四", "初五", "初六", "初七", "初八", "初九", "初十", "十一", "十二",
    "十三", "十四", "十五", "十六", "十七", "十八", "十九", "二十", "廿一", "廿二", "廿三", "廿四",
    "廿五", "廿六", "廿七", "廿八", "廿九", "三十",
];

impl HeavenlyStem {
    /// The stem's Chinese character, such as `"甲"`.
    pub const fn chinese_name(self) -> &'static str {
        STEM_NAMES[self.index()]
    }
}

impl EarthlyBranch {
    /// The branch's Chinese character, such as `"子"`.
    pub const fn chinese_name(self) -> &'static str {
        BRANCH_NAMES[self.index()]
    }

    /// The zodiac animal (生肖) of this branch, such as `"鼠"` for 子.
    ///
    /// ```
    /// use lunar_lite::lunar_year_branch;
    ///
    /// assert_eq!(lunar_year_branch(2024).chinese_zodiac(), "龙");
    /// ```
    pub const fn chinese_zodiac(self) -> &'static str {
        ZODIAC_NAMES[self.index()]
    }
}

/// Formats the pair as its two Chinese characters, such as `甲子`.
///
/// ```
/// use lunar_lite::lunar_year_stem_branch;
///
/// assert_eq!(lunar_year_stem_branch(2024).to_string(), "甲辰");
/// ```
impl fmt::Display for StemBranch {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.stem().chinese_name())?;
        f.write_str(self.branch().chinese_name())
    }
}

impl LunarDate {
    /// The month's Chinese name, such as `"正月"`, or `"闰四月"` for a leap
    /// month.
    ///
    /// The date is not validated; a month outside `1..=12` returns `"?"`.
    ///
    /// ```
    /// use lunar_lite::LunarDate;
    ///
    /// let date = LunarDate { year: 2020, month: 4, day: 1, is_leap_month: true };
    /// assert_eq!(date.chinese_month_name(), "闰四月");
    /// ```
    pub fn chinese_month_name(&self) -> &'static str {
        let names = if self.is_leap_month {
            &LEAP_MONTH_NAMES
        } else {
            &MONTH_NAMES
        };
        usize::from(self.month)
            .checked_sub(1)
            .and_then(|index| names.get(index))
            .copied()
            .unwrap_or("?")
    }

    /// The day's Chinese name, such as `"初一"`, `"十五"` or `"廿九"`.
    ///
    /// The date is not validated; a day outside `1..=30` returns `"?"`.
    ///
    /// ```
    /// use lunar_lite::LunarDate;
    ///
    /// let date = LunarDate { year: 2024, month: 8, day: 15, is_leap_month: false };
    /// assert_eq!(date.chinese_day_name(), "十五");
    /// ```
    pub fn chinese_day_name(&self) -> &'static str {
        usize::from(self.day)
            .checked_sub(1)
            .and_then(|index| DAY_NAMES.get(index))
            .copied()
            .unwrap_or("?")
    }

    /// The full Chinese date: stem-branch year, month and day, such as
    /// `"甲辰年正月初一"`.
    ///
    /// tyme4rs's `LunarDay` prints the same text after a `农历` prefix.
    ///
    /// ```
    /// use lunar_lite::{SolarDate, solar_to_lunar};
    ///
    /// let lunar = solar_to_lunar(SolarDate { year: 2024, month: 2, day: 10 }).unwrap();
    /// assert_eq!(lunar.to_chinese_string(), "甲辰年正月初一");
    /// ```
    pub fn to_chinese_string(&self) -> String {
        format!(
            "{}年{}{}",
            lunar_year_stem_branch(self.year),
            self.chinese_month_name(),
            self.chinese_day_name()
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{EARTHLY_BRANCHES, HEAVENLY_STEMS};

    fn date(month: u8, day: u8, is_leap_month: bool) -> LunarDate {
        LunarDate {
            year: 2024,
            month,
            day,
            is_leap_month,
        }
    }

    #[test]
    fn names_follow_enum_order() {
        assert_eq!(HEAVENLY_STEMS[9].chinese_name(), "癸");
        assert_eq!(EARTHLY_BRANCHES[11].chinese_name(), "亥");
        assert_eq!(EARTHLY_BRANCHES[11].chinese_zodiac(), "猪");
    }

    #[test]
    fn month_and_day_names() {
        assert_eq!(date(1, 1, false).chinese_month_name(), "正月");
        assert_eq!(date(12, 30, false).chinese_month_name(), "十二月");
        assert_eq!(date(11, 1, true).chinese_month_name(), "闰十一月");
        assert_eq!(date(1, 10, false).chinese_day_name(), "初十");
        assert_eq!(date(1, 20, false).chinese_day_name(), "二十");
        assert_eq!(date(1, 21, false).chinese_day_name(), "廿一");
        assert_eq!(date(1, 30, false).chinese_day_name(), "三十");
    }

    #[test]
    fn out_of_range_fields_do_not_panic() {
        assert_eq!(date(0, 0, false).chinese_month_name(), "?");
        assert_eq!(date(13, 31, true).chinese_month_name(), "?");
        assert_eq!(date(0, 0, false).chinese_day_name(), "?");
        assert_eq!(date(1, 31, false).chinese_day_name(), "?");
    }

    #[test]
    fn extreme_years_do_not_overflow() {
        for year in [i32::MIN, i32::MAX] {
            let date = LunarDate {
                year,
                month: 1,
                day: 1,
                is_leap_month: false,
            };
            let expected =
                StemBranch::from_cycle_index((i64::from(year) - 1984).rem_euclid(60) as usize);
            assert_eq!(date.to_chinese_string(), format!("{expected}年正月初一"));
        }
    }
}
