# lunar-lite

**English** | [简体中文](https://github.com/JinyangWang27/lunar-lite-rs/blob/main/README.zh-CN.md)

又小又快的农历库，支持 Rust 与 Python：公历与农历互转，正确处理闰月，并能推算节气、干支纪年和四柱（八字）。[查看中文说明](https://github.com/JinyangWang27/lunar-lite-rs/blob/main/README.zh-CN.md)。

[![Crates.io Version](https://img.shields.io/crates/v/lunar-lite.svg)](https://crates.io/crates/lunar-lite)
[![PyPI Version](https://img.shields.io/pypi/v/lunar-lite.svg)](https://pypi.org/project/lunar-lite/)
[![Docs.rs](https://img.shields.io/docsrs/lunar-lite.svg)](https://docs.rs/lunar-lite)
[![CI](https://github.com/JinyangWang27/lunar-lite-rs/actions/workflows/ci.yml/badge.svg)](https://github.com/JinyangWang27/lunar-lite-rs/actions/workflows/ci.yml)
[![codecov](https://codecov.io/gh/JinyangWang27/lunar-lite-rs/branch/main/graph/badge.svg)](https://codecov.io/gh/JinyangWang27/lunar-lite-rs)
[![MSRV](https://img.shields.io/crates/msrv/lunar-lite.svg)](https://github.com/JinyangWang27/lunar-lite-rs/blob/main/Cargo.toml)
[![Crates.io Downloads](https://img.shields.io/crates/d/lunar-lite.svg?label=crates.io%20downloads)](https://crates.io/crates/lunar-lite)
[![PyPI Downloads](https://img.shields.io/pepy/dt/lunar-lite.svg?label=pypi%20downloads)](https://pepy.tech/projects/lunar-lite)
[![License](https://img.shields.io/crates/l/lunar-lite.svg)](LICENSE)

A small, fast Rust library for the Chinese lunar calendar (农历): convert dates
in both directions, handle leap months, and compute stem-branch (干支) years and
the four pillars (四柱 / 八字).

```rust
use lunar_lite::{LunarDate, SolarDate, lunar_to_solar, solar_to_lunar};

// 10 February 2024 was Chinese New Year.
let solar = SolarDate { year: 2024, month: 2, day: 10 };
let lunar = solar_to_lunar(solar).unwrap();
assert_eq!(lunar, LunarDate { year: 2024, month: 1, day: 1, is_leap_month: false });

assert_eq!(lunar_to_solar(lunar).unwrap(), solar);
```

## Why lunar-lite

- **Checked against published calendars.** For 1901–2100, every day matches the
  [Hong Kong Observatory's tables](https://www.hko.gov.hk/en/gts/time/conversion.htm),
  except for one month in 2057. From 1 CE to 1911, every month starts on the day
  the calendar of the time gave ([details](#accuracy-and-range)).
- **Fast.** A conversion between 1 CE and 2150 is a table lookup: about 7–8 ns,
  with no heap allocation.
- **Small.** The table-only build adds about 9.9 KB to a native binary, or 25 KB
  to WebAssembly.
- **Wide range when you need it.** The default build covers the years 1 to 9999.

## Install

```sh
cargo add lunar-lite
```

If you only convert dates in lunar years 1–2150 (solar dates 0001-02-12 to
2151-02-15), as an input method or a calendar widget does, use the table-only
build:

```toml
[dependencies]
lunar-lite = { version = "2", default-features = false }
```

| | Default | Table-only |
|---|---|---|
| Date conversion | solar years 1–9999 | lunar years 1–2150 (0001-02-12 to 2151-02-15) |
| Leap months, stem-branch years, 时辰 | ✓ | ✓ |
| Four pillars, exact 立春 time | ✓ | – |
| Added to a native binary¹ | 108 KB | 9.9 KB |
| Added to WebAssembly¹ | 138 KB | 25 KB |

¹ For a minimal program that only calls `solar_to_lunar`, built for size.

| Feature | Default | What it does |
|---|---|---|
| `astronomical` | on | Everything the table-only build leaves out. |
| `serde` | off | `Serialize` / `Deserialize` for the date and stem-branch types. |

The minimum supported Rust version is 1.85.

## Usage

### Print a date in Chinese

```rust
use lunar_lite::{SolarDate, solar_to_lunar};

let lunar = solar_to_lunar(SolarDate { year: 2023, month: 3, day: 22 }).unwrap();
assert_eq!(lunar.to_chinese_string(), "癸卯年闰二月初一");
assert_eq!(lunar.chinese_month_name(), "闰二月");
assert_eq!(lunar.chinese_day_name(), "初一");
```

The names follow the Hong Kong Observatory's tables and tyme4rs: 正月 to
十二月, 初一 to 三十. `StemBranch` prints as `甲子`, and stems, branches and
zodiac animals have a `chinese_name` (`chinese_zodiac` for the animal).

### Read a date written in Chinese

```rust
use lunar_lite::{LunarDate, ParsedLunarDate};

// With a numbered year, the text names one date.
let date: LunarDate = "2025年闰六月初一".parse().unwrap();
assert_eq!(date, LunarDate { year: 2025, month: 6, day: 1, is_leap_month: true });

// Without one, or with a stem-branch year, give a year to settle it.
let parsed: ParsedLunarDate = "腊月廿三".parse().unwrap();
assert_eq!(parsed.resolve(2024).unwrap().day, 23);
let parsed: ParsedLunarDate = "甲辰年正月初一".parse().unwrap();
assert_eq!(parsed.resolve(2030).unwrap().year, 2024);
```

It reads what `to_chinese_string` prints for any valid date, and common
variants: Chinese or
Arabic digits (`二〇二五年`, `8月15`), `冬月` and `腊月`, `廿三` or `二十三`, and
an optional `农历` prefix. A stem-branch year resolves to the nearest year
with that name, from 30 years before the given year to 29 after.

### Solar terms (节气)

```rust
use lunar_lite::{SolarDate, SolarTerm, current_solar_term, solar_term_datetime, solar_term_on};

let qing_ming = solar_term_datetime(2025, SolarTerm::QingMing).unwrap();
assert_eq!(qing_ming.date, SolarDate { year: 2025, month: 4, day: 4 });

let winter = SolarDate { year: 2024, month: 12, day: 21 };
assert_eq!(solar_term_on(winter).unwrap(), Some(SolarTerm::DongZhi));

let (term, _starts) = current_solar_term(SolarDate { year: 2025, month: 1, day: 3 }).unwrap();
assert_eq!(term.chinese_name(), "冬至");
```

Times are China Standard Time (UTC+8), to the second. Solar terms need the
default `astronomical` feature.

### Leap months

A leap month repeats the number of the month before it, so `LunarDate` has an
`is_leap_month` flag:

```rust
use lunar_lite::{LunarDate, SolarDate, leap_month, lunar_month_days, lunar_to_solar};

assert_eq!(leap_month(2023).unwrap(), Some(2)); // 闰二月
assert_eq!(leap_month(2024).unwrap(), None);
assert_eq!(lunar_month_days(2023, 2, true).unwrap(), 29);

let first_day = LunarDate { year: 2023, month: 2, day: 1, is_leap_month: true };
assert_eq!(lunar_to_solar(first_day).unwrap(), SolarDate { year: 2023, month: 3, day: 22 });
```

`lunar_to_solar` ignores the flag when that year has no such leap month. To
reject these dates instead, call `validate_lunar_date` first.

### Japan and Korea (UTC+9)

Everything above is the Chinese calendar, on China time (UTC+8). Japan's old
calendar (旧暦) and the modern Korean calendar follow the same rules at UTC+9,
so some months start a day later there and a few leap months differ. The
functions ending in `_utc9` answer in that calendar, for lunar years 1912–2100:

```rust
use lunar_lite::{LunarDate, SolarDate, leap_month_utc9, lunar_to_solar, lunar_to_solar_utc9};

let new_year = LunarDate { year: 2027, month: 1, day: 1, is_leap_month: false };
assert_eq!(lunar_to_solar(new_year).unwrap(), SolarDate { year: 2027, month: 2, day: 6 });
assert_eq!(lunar_to_solar_utc9(new_year).unwrap(), SolarDate { year: 2027, month: 2, day: 7 });

assert_eq!(leap_month_utc9(2017).unwrap(), Some(5)); // 6 in China
```

They are `solar_to_lunar_utc9`, `lunar_to_solar_utc9`, `leap_month_utc9` and
`lunar_month_days_utc9`, in every build. A program that doesn't call them
carries none of their data. No one decides Japan's old calendar any more, and
its rule leaves the leap month of 2033 open: lunar-lite gives 閏11月, as in
China and Korea ([details](https://docs.rs/lunar-lite/latest/lunar_lite/fn.leap_month_utc9.html)).

### Four pillars (四柱 / 八字)

Pass a solar date and a 时辰 index from `time_index`:

```rust
use lunar_lite::{EarthlyBranch, HeavenlyStem, SolarDate, four_pillars_from_solar_date, time_index};

let birth = SolarDate { year: 2000, month: 8, day: 16 };
let hour = time_index(3, 30).unwrap(); // 寅时
let pillars = four_pillars_from_solar_date(birth, hour).unwrap();

assert_eq!(pillars.yearly.stem(), HeavenlyStem::Geng); // 庚辰 year
assert_eq!(pillars.yearly.branch(), EarthlyBranch::Chen);
assert_eq!(pillars.monthly.stem(), HeavenlyStem::Jia); // 甲申 month
assert_eq!(pillars.monthly.branch(), EarthlyBranch::Shen);
```

By default, the year changes on the date of 立春 and the month at the exact
second of each solar term (节). To use Chinese New Year and lunar months instead,
call `four_pillars_from_solar_date_with_options` with `YearDivide::Normal` and
`MonthDivide::Normal`.

The default options follow the TypeScript
[`lunar-lite`](https://github.com/SylarLong/lunar-lite), and the tests compare
against its output.

### More

| You want | Use |
|---|---|
| The stem-branch year of a lunar year | `lunar_year_stem_branch`, `lunar_year_stem`, `lunar_year_branch` |
| To work with the sixty-step cycle | `StemBranch`, `HeavenlyStem`, `EarthlyBranch` |
| The 时辰 for a clock time | `time_index`, `time_index_to_branch`, `is_early_zi`, `is_late_zi` |
| The exact time of 立春 (Start of Spring) | `li_chun_datetime` |
| Every solar term, with its Chinese name | `SolarTerm`, `solar_term_datetime`, `solar_term_on`, `current_solar_term` |
| The calendar of Japan or Korea | `solar_to_lunar_utc9`, `lunar_to_solar_utc9`, `leap_month_utc9`, `lunar_month_days_utc9` |
| To check or clean up a lunar date | `validate_lunar_date`, `normalize_lunar_date` |
| To read a lunar date written in Chinese | `str::parse::<LunarDate>`, `ParsedLunarDate` |

The full API, with every error case, is on [docs.rs](https://docs.rs/lunar-lite).

## Python

The [Python package](https://github.com/JinyangWang27/lunar-lite-rs/blob/main/python/README.md)
wraps this crate. It accepts `datetime.date` and covers years 1–9999.

```sh
pip install lunar-lite
```

```python
import datetime
from lunar_lite import solar_to_lunar

solar_to_lunar(datetime.date(2024, 2, 10)).to_chinese_string()  # '甲辰年正月初一'
```

## Good to know

- **子时 is split in two.** `time_index` returns `0` for 00:00–00:59, `1` for
  丑时 (01:00–02:59), and so on up to `12` for 23:00–23:59. With index `12`, the
  four-pillar day moves to the next day (晚子时).
- **There are two "year" pillars.** `lunar_year_stem_branch` changes at Chinese
  New Year. The four-pillar `yearly` changes at 立春 by default. They differ for
  dates between the two.
- **Times are clock times.** There is no correction for longitude or true solar
  time.
- **Old dates use the Julian calendar.** This applies before 15 October 1582.
  The ten days skipped by the Gregorian reform (5–14 October 1582) are invalid.

## Accuracy and range

The [accuracy pages](https://jinyangwang27.github.io/lunar-lite-rs/accuracy/) list every
month where lunar-lite differs from a published calendar, with the likely
reason, and where the sources and the calendars of rival regimes disagree.

| Period | Where results come from |
|---|---|
| 1901–2100 | Compared day by day with the Hong Kong Observatory's tables. One month differs: the new moon of September 2057 falls very close to midnight, and published calendars disagree about it. |
| 1912–2150 | One table, generated from the astronomical model with the corrections below. |
| Solar terms, 1901–2100 | Compared with the Hong Kong Observatory's tables: 4,794 of the 4,800 dates match. The other six terms fall within 15 minutes of midnight, where the Observatory's ephemeris puts them on the neighbouring day. tyme4rs's calendar day differs from the Observatory in nine. |
| 1–1911, historical calendar | A table of the historical calendar: [sanmiao](https://github.com/PotatoSinology/sanmiao)'s tables, where [Yuk Tung Liu's](https://ytliu0.github.io/ChineseCalendar/) agree on the first day and the month number (23,451 months). Every one of those months starts on the same day in lunar-lite. Where the two sources disagree (185 months), lunar-lite keeps the answer of its 2.2 model, except in nine months that other evidence settles. In the years when the first month was moved (改正朔: 9–23, 237–239, 690–700 and 762), lunar-lite numbers the months as usual, counting from the 寅 month, like Liu; the calendar of the time numbered them differently. |
| 1–1911, official histories | 4,160 records of the form 某月某干支朔 from the 本纪 of 23 official histories, from 汉书 to 清史稿, are checked in a test: 3,923 (94.3%) match lunar-lite. Each of the other 237 is listed with a reason, such as another regime's calendar or a likely error in the text. See [the accuracy page](https://jinyangwang27.github.io/lunar-lite-rs/accuracy/historical/#checked-against-the-official-histories). |
| 1912–2100, UTC+9 | The same model at UTC+9. All 347 new moons compared with the [National Astronomical Observatory of Japan](https://eco.mtk.nao.ac.jp/koyomi/) (its almanacs for 2004–2027, its calculator for 2033, 2057, 2074 and 2097) fall on the same day, one of them, in 2074, after a correction. All 1,718 months to the end of 2050 match the Korean calendar in [`korean-lunar-calendar`](https://pypi.org/project/korean-lunar-calendar/). |
| Other years, 1–9999 | The astronomical model, computed on the fly. The further from today, the more it is an extrapolation and the less it is a historical record. |

The model is adapted from [`tyme4rs`](https://github.com/6tail/tyme4rs).
Where a published calendar shows the model is wrong, lunar-lite follows the
calendar: so far in eight months between 1916 and 1957, where the
Observatory's tables disagree with the model by one day. For example, the 1954
Spring Festival was on 3 February, not 4 February. The months and their sources
are in
[`corrections.txt`](https://github.com/JinyangWang27/lunar-lite-rs/blob/main/data/lunar_table/corrections.txt).

## Performance

Average time per conversion over 4,096 random dates between 1850 and 2150, on an
Apple M6:

| | lunar-lite 2.0 | lunar-lite 1.3 | tyme4rs 1.5 |
|---|---:|---:|---:|
| Solar → lunar | 7.4 ns | 5,365 ns | 39,984 ns |
| Lunar → solar | 7.9 ns | 4,726 ns | 23,294 ns |

Dates outside 1–2150 use the astronomical model and take microseconds, as in
1.3. tyme4rs is a much broader calendar library, so this compares only the
conversion. To run it yourself, see
[`bench/versions`](https://github.com/JinyangWang27/lunar-lite-rs/tree/main/bench/versions).

## What it doesn't do

- **True solar time:** apply any correction before calling the library.
- **Charts:** Zi Wei Dou Shu (紫微斗数) and other charting is out of scope.

## Contributing

Bug reports and pull requests are welcome. If you find a date that looks wrong,
please include a published calendar that shows the right one.
[CONTRIBUTING.md](https://github.com/JinyangWang27/lunar-lite-rs/blob/main/CONTRIBUTING.md)
covers the tests, the data files and releases.

## License

[MIT](LICENSE). Parts of the astronomical model are adapted from the MIT-licensed
[`6tail/tyme4rs`](https://github.com/6tail/tyme4rs); see
[LICENSE-THIRD-PARTY.md](LICENSE-THIRD-PARTY.md). This project is not affiliated
with or endorsed by tyme4rs.
