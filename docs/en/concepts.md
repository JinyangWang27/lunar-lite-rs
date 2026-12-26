# Concepts

How the Chinese lunar calendar (农历) works, and where each part is in lunar-lite's API.

## Lunar months

A lunar month begins on the day of the new moon (朔) and lasts until the day before the next one. The moon takes about 29.53 days between new moons, so a month has 29 or 30 days. (One historical month is shorter: 236 CE's twelfth month had 28 days, at the switch to the 景初 calendar.) `lunar_month_days(year, month, is_leap_month)` returns which.

A `LunarDate` is a year, a month `1..=12`, a day `1..=30` and an `is_leap_month` flag. Dates are written 正月初一 to 十二月三十: `to_chinese_string()` prints them, and `"2025年闰六月初一".parse::<LunarDate>()` reads them.

Months follow the moon and years follow the sun, so the calendar needs a rule to keep the two together. The next two sections give it.

## The lunar year and Chinese New Year

A lunar year starts on the first day of the first month (正月初一), Chinese New Year (春节). It falls between 21 January and 20 February, on the second new moon after the winter solstice in most years. A year has 12 months, or 13 with a leap month.

The year number in a `LunarDate` is the lunar year, so the days before New Year belong to the year before: 28 January 2025 is 甲辰年十二月廿九, and 29 January 2025 is 乙巳年正月初一.

```rust
use lunar_lite::{LunarDate, SolarDate, solar_to_lunar};

let lunar = solar_to_lunar(SolarDate { year: 2025, month: 1, day: 28 }).unwrap();
assert_eq!(lunar, LunarDate { year: 2024, month: 12, day: 29, is_leap_month: false });
```

## Leap months

Twelve months of 29 or 30 days are about 11 days shorter than a solar year. About every three years the calendar adds a 13th month, the leap month (闰月), which repeats the number of the month before it. 闰二月 follows 二月.

Since 2017 the rule is the national standard GB/T 33661-2017:

1. The winter solstice (冬至) falls in the 11th month.
2. When there are 13 months from one winter-solstice month up to, but not including, the next, the first of them with no major solar term (中气, see below) is the leap month.

In 2023 the leap month is 闰二月, from 22 March to 19 April. The 春分 of 21 March falls at the end of the regular 二月, and the next major solar term, 谷雨, falls on 20 April, in 三月.

| You want | Use |
|---|---|
| The leap month of a year, if any | `leap_month(year)`, `has_leap_month(year)` |
| Whether a date is in a leap month | `LunarDate::is_leap_month` |
| The length of a leap month | `lunar_month_days(year, month, true)` |
| To reject a leap flag the year doesn't have | `validate_lunar_date` |

`lunar_to_solar` ignores the flag when the year has no such leap month; `validate_lunar_date` reports it as an error.

## Japan and Korea

Japan's old calendar (旧暦) and the modern Korean calendar follow the same rules, but count days at UTC+9, an hour ahead of China. A new moon between 23:00 and midnight in China falls on the next day there, so the month starts a day later: Chinese New Year 2027 is 6 February, and the Korean New Year (설날) and Japan's 旧正月 are 7 February. That can also move a leap month: 2017 has 闰六月 in China and a leap fifth month at UTC+9.

Everything else on this page is the Chinese calendar. For the other one, in lunar years 1912 to 2100, use `solar_to_lunar_utc9`, `lunar_to_solar_utc9`, `leap_month_utc9` and `lunar_month_days_utc9`. `validate_lunar_date` and `normalize_lunar_date` check dates in the Chinese calendar only.

Japan abolished its old calendar, and no public body rules on it. Its traditional rule cannot settle the leap month of 2033, for which the National Astronomical Observatory of Japan [describes three solutions](https://eco.mtk.nao.ac.jp/koyomi/wiki/C2C0B1A2C2C0CDDBCEF12F2033C7AFCCE4C2EA.html). lunar-lite follows the first, 閏11月, which is also the answer in China and Korea.

## The 24 solar terms

The solar terms (节气) divide the sun's path into 24 steps of about 15 days, which follow the seasons. They alternate between 节 (*jie*), which start a solar month, and 中气 (*zhongqi*), the major terms in its middle. Only the 中气 matter for leap months, and the 冬至 is the 中气 of the 11th month.

| Solar month | 节 | 中气 |
|---|---|---|
| 1 | 立春 Start of Spring | 雨水 Rain Water |
| 2 | 惊蛰 Awakening of Insects | 春分 Spring Equinox |
| 3 | 清明 Pure Brightness | 谷雨 Grain Rain |
| 4 | 立夏 Start of Summer | 小满 Grain Buds |
| 5 | 芒种 Grain in Ear | 夏至 Summer Solstice |
| 6 | 小暑 Minor Heat | 大暑 Major Heat |
| 7 | 立秋 Start of Autumn | 处暑 End of Heat |
| 8 | 白露 White Dew | 秋分 Autumn Equinox |
| 9 | 寒露 Cold Dew | 霜降 Frost's Descent |
| 10 | 立冬 Start of Winter | 小雪 Minor Snow |
| 11 | 大雪 Major Snow | 冬至 Winter Solstice |
| 12 | 小寒 Minor Cold | 大寒 Major Cold |

`SolarTerm` has all 24, in the order they fall in a Gregorian year (`SolarTerm::ALL`, from 小寒), and `is_jie()` tells the two kinds apart. `solar_term_datetime(year, term)` gives the moment to the second in China Standard Time (UTC+8), `solar_term_on(date)` the term that starts on a day, and `current_solar_term(date)` the one in effect. These three need the default `astronomical` feature.

## Stem-branch years and the 60-step cycle

The 10 heavenly stems (天干: 甲乙丙丁戊己庚辛壬癸) and the 12 earthly branches (地支: 子丑寅卯辰巳午未申酉戌亥) are paired in order: 甲子, 乙丑, 丙寅, and so on. Only pairs whose stem and branch are both odd-numbered or both even-numbered occur, so the cycle has 60 steps (六十甲子), not 120, and returns to 甲子 after 60 years. The same cycle numbers days, and the 12 branches give the zodiac animals.

lunar-lite anchors it at 1984 = 甲子, so 2024 is 甲辰.

- `StemBranch` is one valid pair; `StemBranch::try_new` rejects a mismatched one, and `from_cycle_index` takes `0..60`.
- `lunar_year_stem_branch(lunar_year)`, `lunar_year_stem` and `lunar_year_branch` name a lunar year. They go by the lunar year, so they change at Chinese New Year. The year pillar of the four pillars changes at 立春 instead (see below).

## 时辰

The day is split into twelve two-hour periods (时辰), each named for a branch. 子时 straddles midnight, so lunar-lite splits it in two and numbers the 时辰 `0..=12`: `time_index(hour, minute)` returns the number.

| Index | 时辰 | Clock time |
|---|---|---|
| 0 | 子 (early) | 00:00–00:59 |
| 1 | 丑 | 01:00–02:59 |
| 2 | 寅 | 03:00–04:59 |
| 3 | 卯 | 05:00–06:59 |
| 4 | 辰 | 07:00–08:59 |
| 5 | 巳 | 09:00–10:59 |
| 6 | 午 | 11:00–12:59 |
| 7 | 未 | 13:00–14:59 |
| 8 | 申 | 15:00–16:59 |
| 9 | 酉 | 17:00–18:59 |
| 10 | 戌 | 19:00–20:59 |
| 11 | 亥 | 21:00–22:59 |
| 12 | 子 (late) | 23:00–23:59 |

`time_index_to_branch` gives the branch (both 0 and 12 give 子), and `is_early_zi` and `is_late_zi` tell the halves apart. The clock time is taken as it is: lunar-lite applies no correction for longitude or true solar time.

## The four pillars

The four pillars (四柱, also called 八字) are the stem-branch of the year, month, day and 时辰 of a moment. `four_pillars_from_solar_date(date, time_index)` returns a `FourPillars` with `yearly`, `monthly`, `daily` and `hourly`.

- **Year:** changes at 立春, not at Chinese New Year. lunar-lite compares the date of 立春, not the time: on 4 February 2024, when 立春 was at 16:27, the whole day is already 甲辰.
- **Month:** changes at each 节, to the exact second, and is not the lunar month. The clock time is made from the 时辰 (for 丑时 it is 01:30), so on 4 February 2024 the month is 乙丑 in 丑时 and 丙寅 in 亥时.
- **Day:** counted from the Julian day number, cycling through the 60 steps. 晚子时 (index 12) belongs to the next day's pillar, so 23:30 on 31 December 2024 and 00:30 on 1 January 2025 have the same day pillar and the same hour pillar.
- **Hour:** the branch of the 时辰, with the stem derived from the day's stem.

To divide by Chinese New Year and lunar months instead, call `four_pillars_from_solar_date_with_options` with `YearDivide::Normal` and `MonthDivide::Normal`. `li_chun_datetime(year)` returns the exact time of 立春.

## Julian dates before 1582-10-15

Dates before 15 October 1582, when the Gregorian calendar was introduced, are Julian dates. The ten days 5 to 14 October 1582 never existed and are an `InvalidSolarDate` error: 4 October 1582 is 九月十八 and the next day, 15 October, is 九月十九.

Supported solar years are 1 to 9999.

## Before 1912: the historical calendar

From 1912 on the calendar follows the rule above, and lunar-lite is checked against the Hong Kong Observatory. Before that, the right answer is what the calendar of the time said, and those calendars computed new moons with their own tables and rules, which can put a month's first day a day away from modern astronomy. For lunar years 1 to 1911 lunar-lite therefore uses a table of the historical calendar's months, so every month checked starts on the day the calendar of the time gave. Where the sources disagree, it keeps its earlier answer. In the years a dynasty moved the start of the year (改正朔), lunar-lite still numbers the months as if the year began with 寅 month, so 259 months carry a different number than the calendar of the time gave them. [The historical calendar](accuracy/historical.md) page lists every one.
