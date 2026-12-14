//! Parsing Chinese lunar dates such as `甲辰年正月初一`, `2025年闰六月初一` or
//! `腊月廿三`.

use std::str::FromStr;

use crate::chinese_names::{BRANCH_NAMES, DAY_NAMES, STEM_NAMES, ZODIAC_NAMES};
use crate::{
    EARTHLY_BRANCHES, HEAVENLY_STEMS, LunarDate, LunarError, ParseLunarDateError, StemBranch,
    validate_lunar_date,
};

/// The year of a [`ParsedLunarDate`], as the text wrote it.
///
/// This enum is `#[non_exhaustive]`: other ways of writing a year may be
/// accepted in future releases.
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "snake_case"))]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum ParsedLunarYear {
    /// A numbered year, such as `2025年` or `二〇二五年`: the lunar year that
    /// begins in that Gregorian year. It is taken literally, so `25年` is the
    /// year 25, not 2025.
    Number(i32),
    /// A stem-branch year, such as `乙巳年`. It repeats every 60 years, so
    /// [`ParsedLunarDate::resolve`] picks the one nearest a reference year.
    StemBranch(StemBranch),
}

/// A Chinese lunar date read from text, before its year is settled.
///
/// The year is optional and may be a stem-branch name, so the text alone may
/// not name one lunar date. [`resolve`](Self::resolve) settles the year and
/// checks the date against the calendar. To require a numbered year, parse a
/// [`LunarDate`] directly.
///
/// # Accepted text
///
/// An optional `农历` or `阴历` prefix, then an optional year, then the month
/// and the day. The prefix may also come after the year (`2024年农历八月十五`).
/// Whitespace is allowed between any two parts.
///
/// - **Year**: Arabic or Chinese digits followed by `年` (`2025年`,
///   `二〇二五年`, `二零二五年`), or a stem-branch followed by `年` (`乙巳年`),
///   optionally with its zodiac animal (`乙巳蛇年`). Digits are read one by
///   one; `二千零二十五年` is not accepted, nor are negative years.
/// - **Month**: `正月`, `一月` … `十二月`, `冬月` (11), `腊月` (12), or Arabic
///   digits and `月` (`8月`), with an optional `闰` before it for a leap month.
/// - **Day**: `初一` … `初十`, `十一` … `十九`, `二十` or `廿`, `廿一` …
///   `廿九` (or `二十一` … `二十九`), `三十` or `卅`, or Arabic digits (`15`),
///   optionally followed by `日`, `号` or `號`. `一日` … `十日` need the `日`.
///
/// Arabic digits may be full-width (`２０２５`). The traditional characters
/// `農曆`, `陰曆`, `閏`, `臘`, `號` and the zodiac animals `龍`, `馬`, `雞`
/// and `豬` are accepted too. Day and month names are not
/// checked against each other here: `二月三十` parses, and
/// [`resolve`](Self::resolve) rejects it if that month has 29 days.
///
/// ```
/// use lunar_lite::{LunarDate, ParsedLunarDate, ParsedLunarYear};
///
/// let parsed: ParsedLunarDate = "农历腊月廿三".parse().unwrap();
/// assert_eq!(parsed.year, None);
/// assert_eq!((parsed.month, parsed.day, parsed.is_leap_month), (12, 23, false));
///
/// // `to_chinese_string` output reads back, given a year near the date.
/// let date = "甲辰年正月初一".parse::<ParsedLunarDate>().unwrap().resolve(2030).unwrap();
/// assert_eq!(date, LunarDate { year: 2024, month: 1, day: 1, is_leap_month: false });
/// ```
///
/// The struct is `#[non_exhaustive]`: read its fields, and get one from
/// [`parse`](Self::parse). Fields may be added in future releases.
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub struct ParsedLunarDate {
    /// The year, if the text gave one.
    pub year: Option<ParsedLunarYear>,
    /// Lunar month, `1..=12`.
    pub month: u8,
    /// Day of the lunar month, `1..=30`.
    pub day: u8,
    /// Whether the text named a leap month (`闰`).
    pub is_leap_month: bool,
}

impl ParsedLunarDate {
    /// Parses a Chinese lunar date; see the [type docs](Self) for the format.
    /// The same as `text.parse()`.
    ///
    /// # Errors
    ///
    /// Returns [`ParseLunarDateError::Syntax`] if the text is not in that
    /// format, or names a month or day outside `1..=12` or `1..=30`.
    pub fn parse(text: &str) -> Result<Self, ParseLunarDateError> {
        Parser { text, pos: 0 }.parse()
    }

    /// Settles the year and checks the date against the calendar.
    ///
    /// `reference_year` is a lunar year. A date without a year takes it, and a
    /// stem-branch year becomes the year with that stem-branch nearest to it:
    /// from 30 years before to 29 years after. A numbered year ignores it.
    ///
    /// ```
    /// use lunar_lite::ParsedLunarDate;
    ///
    /// let parsed: ParsedLunarDate = "庚子年闰四月初一".parse().unwrap();
    /// assert_eq!(parsed.resolve(2000).unwrap().year, 2020);
    /// // The 庚子 year nearest 1970 is 1960, which has no leap fourth month.
    /// assert!(parsed.resolve(1970).is_err());
    /// ```
    ///
    /// # Errors
    ///
    /// Returns the [`LunarError`] from [`validate_lunar_date`]: the date
    /// does not exist in that year (such as a leap month the year does not
    /// have), or the year is outside the supported range.
    pub fn resolve(self, reference_year: i32) -> Result<LunarDate, LunarError> {
        let year = match self.year {
            None => reference_year,
            Some(ParsedLunarYear::Number(year)) => year,
            Some(ParsedLunarYear::StemBranch(stem_branch)) => {
                let reference = StemBranch::from_lunar_year(reference_year).cycle_index();
                let mut offset =
                    (stem_branch.cycle_index() as i64 - reference as i64).rem_euclid(60);
                if offset >= 30 {
                    offset -= 60;
                }
                // Past either end of i32 the year is out of range anyway; the
                // clamped value makes `validate_lunar_date` say so.
                (i64::from(reference_year) + offset).clamp(i64::from(i32::MIN), i64::from(i32::MAX))
                    as i32
            }
        };
        let date = LunarDate {
            year,
            month: self.month,
            day: self.day,
            is_leap_month: self.is_leap_month,
        };
        validate_lunar_date(date)?;
        Ok(date)
    }
}

impl FromStr for ParsedLunarDate {
    type Err = ParseLunarDateError;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        Self::parse(text)
    }
}

/// Parses a Chinese lunar date with a numbered year, such as
/// `2025年闰六月初一` or `二〇二四年八月十五`, and checks it against the
/// calendar.
///
/// The format is the one [`ParsedLunarDate`] reads. For text without a year
/// or with a stem-branch year, use [`ParsedLunarDate::resolve`].
///
/// ```
/// use lunar_lite::LunarDate;
///
/// let date: LunarDate = "农历2025年闰六月初一".parse().unwrap();
/// assert_eq!(date, LunarDate { year: 2025, month: 6, day: 1, is_leap_month: true });
/// ```
///
/// # Errors
///
/// Returns [`ParseLunarDateError::Syntax`] for text in another format
/// (including a month outside `1..=12` or a day outside `1..=30`),
/// [`ParseLunarDateError::NoNumberedYear`] when the year is missing or a
/// stem-branch, and [`ParseLunarDateError::Invalid`] when the date does not
/// exist in that year (such as `腊月三十` in a year whose twelfth month has
/// 29 days) or the year is out of range.
impl FromStr for LunarDate {
    type Err = ParseLunarDateError;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let parsed = ParsedLunarDate::parse(text)?;
        match parsed.year {
            Some(ParsedLunarYear::Number(year)) => Ok(parsed.resolve(year)?),
            _ => Err(ParseLunarDateError::NoNumberedYear),
        }
    }
}

/// Days `一` … `十`, accepted only before `日`.
const BARE_DAYS: [(&str, u8); 10] = [
    ("一", 1),
    ("二", 2),
    ("三", 3),
    ("四", 4),
    ("五", 5),
    ("六", 6),
    ("七", 7),
    ("八", 8),
    ("九", 9),
    ("十", 10),
];

/// Traditional zodiac animals, with the index of their branch.
const TRADITIONAL_ZODIAC: [(&str, usize); 4] = [("龍", 4), ("馬", 6), ("雞", 9), ("豬", 11)];

const PREFIXES: [&str; 4] = ["农历", "阴历", "農曆", "陰曆"];

/// Month names without `月`, longest first so `十一` wins over `十`.
const MONTHS: [(&str, u8); 16] = [
    ("十一", 11),
    ("十二", 12),
    ("正", 1),
    ("一", 1),
    ("二", 2),
    ("三", 3),
    ("四", 4),
    ("五", 5),
    ("六", 6),
    ("七", 7),
    ("八", 8),
    ("九", 9),
    ("十", 10),
    ("冬", 11),
    ("腊", 12),
    ("臘", 12),
];

/// Day forms besides the [`DAY_NAMES`] ones.
const OTHER_DAYS: [(&str, u8); 11] = [
    ("廿", 20),
    ("卅", 30),
    ("二十一", 21),
    ("二十二", 22),
    ("二十三", 23),
    ("二十四", 24),
    ("二十五", 25),
    ("二十六", 26),
    ("二十七", 27),
    ("二十八", 28),
    ("二十九", 29),
];

struct Parser<'a> {
    text: &'a str,
    pos: usize,
}

impl Parser<'_> {
    fn parse(mut self) -> Result<ParsedLunarDate, ParseLunarDateError> {
        self.skip_whitespace();
        self.prefix();
        let year = self.year()?;
        self.skip_whitespace();
        if year.is_some() {
            self.prefix();
        }
        let is_leap_month = self.eat("闰") || self.eat("閏");
        self.skip_whitespace();
        let month = self.month()?;
        self.skip_whitespace();
        let day = self.day()?;
        self.skip_whitespace();
        if self.pos != self.text.len() {
            return Err(self.error("the end of the text"));
        }
        Ok(ParsedLunarDate {
            year,
            month,
            day,
            is_leap_month,
        })
    }

    fn prefix(&mut self) {
        if PREFIXES.iter().any(|prefix| self.eat(prefix)) {
            self.skip_whitespace();
        }
    }

    fn rest(&self) -> &str {
        &self.text[self.pos..]
    }

    fn peek(&self) -> Option<char> {
        self.rest().chars().next()
    }

    fn eat(&mut self, token: &str) -> bool {
        if self.rest().starts_with(token) {
            self.pos += token.len();
            true
        } else {
            false
        }
    }

    fn skip_whitespace(&mut self) {
        let rest = self.rest();
        self.pos += rest.len() - rest.trim_start().len();
    }

    fn error(&self, expected: &'static str) -> ParseLunarDateError {
        ParseLunarDateError::Syntax {
            position: self.pos,
            expected,
        }
    }

    /// The index in `names` of the character at the cursor, consuming it.
    fn eat_name(&mut self, names: &[&str]) -> Option<usize> {
        let index = names
            .iter()
            .position(|name| self.rest().starts_with(name))?;
        self.pos += names[index].len();
        Some(index)
    }

    /// The value of the longest name in `table` at the cursor, consuming it.
    fn eat_longest(&mut self, table: impl IntoIterator<Item = (&'static str, u8)>) -> Option<u8> {
        let (name, value) = table
            .into_iter()
            .filter(|(name, _)| self.rest().starts_with(name))
            .max_by_key(|(name, _)| name.len())?;
        self.pos += name.len();
        Some(value)
    }

    /// One or two Arabic digits, as a month or day number.
    fn arabic_number(&mut self) -> Option<u8> {
        let mut value = None::<u8>;
        for _ in 0..2 {
            let Some(digit) = self.peek().and_then(arabic_digit) else {
                break;
            };
            value = Some(value.unwrap_or(0) * 10 + digit as u8);
            self.pos += self.peek().map_or(0, char::len_utf8);
        }
        value
    }

    fn year(&mut self) -> Result<Option<ParsedLunarYear>, ParseLunarDateError> {
        let start = self.pos;

        // A digit year needs its `年`; `二月` and `8月` are months.
        let mut year: Option<i64> = None;
        while let Some(digit) = self
            .peek()
            .and_then(|c| arabic_digit(c).or_else(|| chinese_digit(c)))
        {
            year = Some(
                year.unwrap_or(0)
                    .saturating_mul(10)
                    .saturating_add(i64::from(digit)),
            );
            self.pos += self.peek().map_or(0, char::len_utf8);
        }
        if let Some(year) = year {
            self.skip_whitespace();
            if self.eat("年") {
                return i32::try_from(year)
                    .map(|year| Some(ParsedLunarYear::Number(year)))
                    .map_err(|_| ParseLunarDateError::Syntax {
                        position: start,
                        expected: "a year that fits in an i32",
                    });
            }
            self.pos = start;
            return Ok(None);
        }

        let Some(stem) = self.eat_name(&STEM_NAMES) else {
            return Ok(None);
        };
        let Some(branch) = self.eat_name(&BRANCH_NAMES) else {
            return Err(self.error("an earthly branch after the heavenly stem"));
        };
        let stem_branch = StemBranch::try_new(HEAVENLY_STEMS[stem], EARTHLY_BRANCHES[branch])
            .map_err(|_| ParseLunarDateError::Syntax {
                position: start,
                expected: "a stem-branch pair from the sexagenary cycle",
            })?;
        self.skip_whitespace();
        let zodiac_start = self.pos;
        let zodiac = self.eat_name(&ZODIAC_NAMES).or_else(|| {
            let (name, branch) = TRADITIONAL_ZODIAC
                .into_iter()
                .find(|(name, _)| self.rest().starts_with(name))?;
            self.pos += name.len();
            Some(branch)
        });
        if zodiac.is_some_and(|zodiac| zodiac != branch) {
            return Err(ParseLunarDateError::Syntax {
                position: zodiac_start,
                expected: "the zodiac animal of the year's branch",
            });
        }
        self.skip_whitespace();
        if !self.eat("年") {
            return Err(self.error("年 after the year"));
        }
        Ok(Some(ParsedLunarYear::StemBranch(stem_branch)))
    }

    fn month(&mut self) -> Result<u8, ParseLunarDateError> {
        let start = self.pos;
        let month = match self.arabic_number() {
            Some(month) => month,
            None => self
                .eat_longest(MONTHS)
                .ok_or_else(|| self.error("a month"))?,
        };
        if !(1..=12).contains(&month) {
            return Err(ParseLunarDateError::Syntax {
                position: start,
                expected: "a month from 1 to 12",
            });
        }
        self.skip_whitespace();
        if !self.eat("月") {
            return Err(self.error("月 after the month"));
        }
        Ok(month)
    }

    fn day(&mut self) -> Result<u8, ParseLunarDateError> {
        let start = self.pos;
        let day = match self.arabic_number() {
            Some(day) => day,
            None => {
                let names = DAY_NAMES.iter().zip(1..).map(|(name, day)| (*name, day));
                match self.eat_longest(names.chain(OTHER_DAYS)) {
                    Some(day) => day,
                    None => {
                        let day = self
                            .eat_longest(BARE_DAYS)
                            .ok_or_else(|| self.error("a day"))?;
                        self.skip_whitespace();
                        if !self.eat("日") {
                            return Err(self.error("日 after the day"));
                        }
                        return Ok(day);
                    }
                }
            }
        };
        if !(1..=30).contains(&day) {
            return Err(ParseLunarDateError::Syntax {
                position: start,
                expected: "a day from 1 to 30",
            });
        }
        let end = self.pos;
        self.skip_whitespace();
        if !(self.eat("日") || self.eat("号") || self.eat("號")) {
            self.pos = end;
        }
        Ok(day)
    }
}

fn arabic_digit(c: char) -> Option<u32> {
    match c {
        '0'..='9' => c.to_digit(10),
        '０'..='９' => Some(c as u32 - '０' as u32),
        _ => None,
    }
}

fn chinese_digit(c: char) -> Option<u32> {
    let digit = match c {
        '〇' | '零' | '○' => 0,
        '一' => 1,
        '二' => 2,
        '三' => 3,
        '四' => 4,
        '五' => 5,
        '六' => 6,
        '七' => 7,
        '八' => 8,
        '九' => 9,
        _ => return None,
    };
    Some(digit)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parsed(
        year: Option<ParsedLunarYear>,
        month: u8,
        day: u8,
        is_leap_month: bool,
    ) -> ParsedLunarDate {
        ParsedLunarDate {
            year,
            month,
            day,
            is_leap_month,
        }
    }

    fn syntax_at(text: &str) -> usize {
        match ParsedLunarDate::parse(text) {
            Err(ParseLunarDateError::Syntax { position, .. }) => position,
            other => panic!("{text:?} parsed as {other:?}"),
        }
    }

    #[test]
    fn year_forms() {
        let n = |year| Some(ParsedLunarYear::Number(year));
        assert_eq!(
            ParsedLunarDate::parse("2025年正月初一"),
            Ok(parsed(n(2025), 1, 1, false))
        );
        assert_eq!(
            ParsedLunarDate::parse("二〇二五年正月初一"),
            Ok(parsed(n(2025), 1, 1, false))
        );
        assert_eq!(
            ParsedLunarDate::parse("二零二五年正月初一"),
            Ok(parsed(n(2025), 1, 1, false))
        );
        assert_eq!(
            ParsedLunarDate::parse("２０２５年正月初一"),
            Ok(parsed(n(2025), 1, 1, false))
        );
        let yisi = Some(ParsedLunarYear::StemBranch(StemBranch::from_lunar_year(
            2025,
        )));
        assert_eq!(
            ParsedLunarDate::parse("乙巳年正月初一"),
            Ok(parsed(yisi, 1, 1, false))
        );
        assert_eq!(
            ParsedLunarDate::parse("乙巳蛇年正月初一"),
            Ok(parsed(yisi, 1, 1, false))
        );
        assert_eq!(
            ParsedLunarDate::parse("正月初一"),
            Ok(parsed(None, 1, 1, false))
        );
    }

    #[test]
    fn digit_runs_without_nian_are_months() {
        assert_eq!(
            ParsedLunarDate::parse("二月初二"),
            Ok(parsed(None, 2, 2, false))
        );
        assert_eq!(
            ParsedLunarDate::parse("8月15"),
            Ok(parsed(None, 8, 15, false))
        );
        assert_eq!(
            ParsedLunarDate::parse("十二月三十"),
            Ok(parsed(None, 12, 30, false))
        );
    }

    #[test]
    fn month_and_day_forms() {
        assert_eq!(
            ParsedLunarDate::parse("冬月初十"),
            Ok(parsed(None, 11, 10, false))
        );
        assert_eq!(
            ParsedLunarDate::parse("十一月十一"),
            Ok(parsed(None, 11, 11, false))
        );
        assert_eq!(
            ParsedLunarDate::parse("臘月二十三"),
            Ok(parsed(None, 12, 23, false))
        );
        assert_eq!(
            ParsedLunarDate::parse("闰十月廿九日"),
            Ok(parsed(None, 10, 29, true))
        );
        assert_eq!(
            ParsedLunarDate::parse("閏6月1号"),
            Ok(parsed(None, 6, 1, true))
        );
        assert_eq!(
            ParsedLunarDate::parse("十月二十"),
            Ok(parsed(None, 10, 20, false))
        );
        assert_eq!(
            ParsedLunarDate::parse(" 农历 2024年 八月 十五 "),
            Ok(parsed(Some(ParsedLunarYear::Number(2024)), 8, 15, false))
        );
    }

    #[test]
    fn variant_forms() {
        let n = |year| Some(ParsedLunarYear::Number(year));
        let jiachen = Some(ParsedLunarYear::StemBranch(StemBranch::from_lunar_year(
            2024,
        )));
        for (text, expected) in [
            (
                "一二三四五六七八九〇年正月初一",
                parsed(n(1_234_567_890), 1, 1, false),
            ),
            ("腊月廿", parsed(None, 12, 20, false)),
            ("腊月卅", parsed(None, 12, 30, false)),
            ("八月一日", parsed(None, 8, 1, false)),
            ("正月十日", parsed(None, 1, 10, false)),
            ("八月十五号", parsed(None, 8, 15, false)),
            ("八月15號", parsed(None, 8, 15, false)),
            ("０８月１５日", parsed(None, 8, 15, false)),
            ("2025 年 闰 6 月 1 日", parsed(n(2025), 6, 1, true)),
            ("2024年农历八月十五", parsed(n(2024), 8, 15, false)),
            ("甲辰 龙 年八月十五", parsed(jiachen, 8, 15, false)),
            ("農曆甲辰龍年正月初一", parsed(jiachen, 1, 1, false)),
        ] {
            assert_eq!(ParsedLunarDate::parse(text), Ok(expected), "{text}");
        }
    }

    #[test]
    fn syntax_errors_point_at_the_problem() {
        assert_eq!(syntax_at(""), 0);
        assert_eq!(syntax_at("八月"), "八月".len());
        assert_eq!(syntax_at("八十五"), "八".len());
        assert_eq!(syntax_at("13月初一"), 0);
        assert_eq!(syntax_at("八月31"), "八月".len());
        assert_eq!(syntax_at("八月十五 晚"), "八月十五 ".len());
        assert_eq!(syntax_at("甲丑年正月初一"), 0);
        assert_eq!(syntax_at("甲辰蛇年正月初一"), "甲辰".len());
        assert_eq!(syntax_at("甲年正月初一"), "甲".len());
        assert_eq!(syntax_at("甲辰正月初一"), "甲辰".len());
        assert_eq!(syntax_at("99999999999年正月初一"), 0);
        assert_eq!(syntax_at("八月一"), "八月一".len());
        assert_eq!(syntax_at("八月十五日日"), "八月十五日".len());
        assert_eq!(syntax_at("甲辰龍蛇年正月初一"), "甲辰龍".len());
        assert_eq!(syntax_at("甲子龍年正月初一"), "甲子".len());
    }

    #[test]
    fn stem_branch_years_resolve_to_the_nearest() {
        let jiazi = parsed(
            Some(ParsedLunarYear::StemBranch(StemBranch::from_cycle_index(0))),
            1,
            1,
            false,
        );
        assert_eq!(jiazi.resolve(1984).unwrap().year, 1984);
        assert_eq!(jiazi.resolve(2013).unwrap().year, 2013 - 29);
        assert_eq!(jiazi.resolve(2014).unwrap().year, 1984);
        assert_eq!(jiazi.resolve(2015).unwrap().year, 2044);
        assert_eq!(jiazi.resolve(1955).unwrap().year, 1984);
        assert_eq!(jiazi.resolve(1954).unwrap().year, 1924);
    }

    #[test]
    fn resolve_reports_out_of_range_years() {
        let guihai = parsed(
            Some(ParsedLunarYear::StemBranch(StemBranch::from_cycle_index(
                59,
            ))),
            1,
            1,
            false,
        );
        assert!(matches!(
            guihai.resolve(i32::MAX),
            Err(LunarError::LunarYearOutOfRange { .. })
        ));
        assert!(matches!(
            guihai.resolve(i32::MIN),
            Err(LunarError::LunarYearOutOfRange { .. })
        ));
    }
}
