# lunar-lite

[![Crates.io Version](https://img.shields.io/crates/v/lunar-lite.svg)](https://crates.io/crates/lunar-lite)
[![Crates.io Downloads](https://img.shields.io/crates/d/lunar-lite.svg)](https://crates.io/crates/lunar-lite)
[![Docs.rs](https://img.shields.io/docsrs/lunar-lite.svg)](https://docs.rs/lunar-lite)
[![CI](https://github.com/JinyangWang27/lunar-lite-rs/actions/workflows/ci.yml/badge.svg)](https://github.com/JinyangWang27/lunar-lite-rs/actions/workflows/ci.yml)
[![codecov](https://codecov.io/gh/JinyangWang27/lunar-lite-rs/branch/main/graph/badge.svg)](https://codecov.io/gh/JinyangWang27/lunar-lite-rs)
[![License](https://img.shields.io/crates/l/lunar-lite.svg)](https://crates.io/crates/lunar-lite)

A compact Rust library for Chinese lunisolar (农历) date conversion and stem-branch (干支) calculation.

## What it does

`lunar-lite` converts between Gregorian solar dates and Chinese lunisolar dates, including leap-month handling, traditional twelve-branch time index (时辰, shíchen) calculation, sexagenary (干支, ganzhi) stem-branch cycle positions, and four-pillar (四柱 / 八字 BaZi) year/month/day/hour stem-branch calculation.

**Supported conversion range:** solar years `1..=9999` with the default
features; lunar years `1850..=2150` in a table-only build (see
[Features](#features)). Lunar-month facts
(`leap_month`, `lunar_month_days`) accept lunar years `-1..=9999`; full
lunar-to-solar conversion additionally requires the resulting solar date to fall
in `1..=9999`, so the earliest lunar years (around `-1`) report
`SolarYearOutOfRange`. Dates before `1582-10-15` use Julian-calendar semantics, and
the Gregorian reform gap `1582-10-05..=1582-10-14` is invalid, matching tyme4rs.

## What it does not do

See [Non-goals](#non-goals).

## Design

`lunar-lite` aims to be small, deterministic, and idiomatic Rust. It has two calendar backends:

- **A compact lunar-year table for lunar years `1850..=2150`.** About 1 KiB of data (one packed `u32` per year: month lengths, leap month, New Year's Day), generated from the astronomical backend and verified against it in CI. It is always compiled in, answers every date it covers with integer-only lookups, and never allocates.
- **A small astronomical backend** (`astronomical` feature, on by default) for new-moon and solar-term calculation, with tyme4rs-compatible calendar behaviour. It answers dates outside the table and powers solar terms, the four pillars and `li_chun_datetime`. Portions of the kernel are adapted from MIT-licensed `6tail/tyme4rs`; see [`THIRD_PARTY_LICENSES.md`](THIRD_PARTY_LICENSES.md).

Results inside `1850..=2150` are identical whichever backend is compiled in.

- **Historical corrections.** Eleven lunar months between 1906 and 1957 start on the date published by the [Hong Kong Observatory](https://www.hko.gov.hk/en/gts/time/conversion.htm), where the tyme4rs-compatible model starts them one day off (for example, it puts the 1954 Spring Festival on 4 February instead of 3 February). The list and its sources are in [`data/lunar_table/corrections.txt`](data/lunar_table/corrections.txt). Over 1901–2100 lunar-lite now matches the Observatory's tables on every day except one 2057 month, where the new moon falls within moments of midnight and published calendars themselves differ.
- **Stem-branch exact month mode computes Jie boundaries astronomically.** In `Exact` mode, the month branch is determined by the most recent Jie boundary, while the month Heavenly Stem is derived from the relevant sui/year stem using 五虎遁.
- **Runtime stays pure Rust and lightweight.** Runtime users do not need Node.js, `lunar-typescript`, or `tyme4rs`.

## Installation

```sh
cargo add lunar-lite
```

### Features

| Feature | Default | What it adds |
|---|---|---|
| `astronomical` | yes | Conversion for solar years `1..=9999` (outside the table), the four-pillar API and `li_chun_datetime`. |
| `serde` | no | `Serialize`/`Deserialize` for the public date and stem-branch types. |

For the smallest and fastest build, when you only need conversion and
lunar-month facts for lunar years `1850..=2150` (for example, an input method
showing today's lunar date), turn the astronomical backend off:

```toml
[dependencies]
lunar-lite = { version = "1.4", default-features = false }
```

Dates outside the table then return `SolarYearOutOfRange` /
`LunarYearOutOfRange`.

## Usage

### Solar → lunar

```rust
use lunar_lite::{SolarDate, solar_to_lunar};

let solar = SolarDate { year: 2023, month: 1, day: 22 };
let lunar = solar_to_lunar(solar).unwrap();
// LunarDate { year: 2023, month: 1, day: 1, is_leap_month: false }
```

### Lunar → solar

```rust
use lunar_lite::{LunarDate, lunar_to_solar};

let lunar = LunarDate { year: 2023, month: 2, day: 1, is_leap_month: true };
let solar = lunar_to_solar(lunar).unwrap();
// SolarDate { year: 2023, month: 3, day: 22 }
```

### Leap-month normalization

```rust
use lunar_lite::{LunarDate, normalize_lunar_date};

// 2024 has no leap month 1 — the flag is silently dropped.
let date = LunarDate { year: 2024, month: 1, day: 1, is_leap_month: true };
let normalized = normalize_lunar_date(date).unwrap();
// LunarDate { year: 2024, month: 1, day: 1, is_leap_month: false }
```

### Time index (时辰)

```rust
use lunar_lite::time_index;

assert_eq!(time_index(0, 30).unwrap(), 0);   // early Zi  00:00–00:59
assert_eq!(time_index(1, 0).unwrap(), 1);    // Chou      01:00–02:59
assert_eq!(time_index(23, 0).unwrap(), 12);  // late Zi   23:00–23:59
```

Index mapping:

| Index | Branch        | Hours       |
| ----- | ------------- | ----------- |
| 0     | 子 (early Zi) | 00:00–00:59 |
| 1     | 丑 Chou       | 01:00–02:59 |
| 2     | 寅 Yin        | 03:00–04:59 |
| 3     | 卯 Mao        | 05:00–06:59 |
| 4     | 辰 Chen       | 07:00–08:59 |
| 5     | 巳 Si         | 09:00–10:59 |
| 6     | 午 Wu         | 11:00–12:59 |
| 7     | 未 Wei        | 13:00–14:59 |
| 8     | 申 Shen       | 15:00–16:59 |
| 9     | 酉 You        | 17:00–18:59 |
| 10    | 戌 Xu         | 19:00–20:59 |
| 11    | 亥 Hai        | 21:00–22:59 |
| 12    | 子 (late Zi)  | 23:00–23:59 |

Zi hour is split: the early half (0) begins the current day, the late half (12) closes it.

When you only need the hour branch (时支) rather than the full hour pillar, use the
index helpers. Both 子 halves resolve to the same branch, and the predicates return
`Result<bool, _>` so an invalid index is never silently treated as `false`:

```rust
use lunar_lite::{is_early_zi, is_late_zi, time_index_to_branch, EarthlyBranch};

assert_eq!(time_index_to_branch(0).unwrap(), EarthlyBranch::Zi);  // early 子
assert_eq!(time_index_to_branch(12).unwrap(), EarthlyBranch::Zi); // late 子
assert_eq!(time_index_to_branch(1).unwrap(), EarthlyBranch::Chou);

assert!(is_early_zi(0).unwrap());
assert!(is_late_zi(12).unwrap());
assert!(time_index_to_branch(13).is_err()); // LunarError::InvalidTimeIndex
```

### Sexagenary cycle (干支)

The sexagenary cycle pairs the ten Heavenly Stems (天干) with the twelve Earthly
Branches (地支) into sixty positions (六十甲子). The conventional anchor `1984 = 甲子`
(JiaZi) is used for year pillars.

```rust
use lunar_lite::{EarthlyBranch, HeavenlyStem, StemBranch};

// Year pillar from a lunar year.
let pillar = StemBranch::from_lunar_year(2024);
assert_eq!(pillar.stem(), HeavenlyStem::Jia);    // 甲
assert_eq!(pillar.branch(), EarthlyBranch::Chen); // 辰  -> 甲辰

// Position within the sixty-step cycle (0 = JiaZi, 59 = GuiHai).
assert_eq!(pillar.cycle_index(), 40);
assert_eq!(StemBranch::from_cycle_index(0).stem(), HeavenlyStem::Jia);

// Validated construction: only the sixty parity-matched pairs are accepted.
assert!(StemBranch::try_new(HeavenlyStem::Jia, EarthlyBranch::Zi).is_ok());
assert!(StemBranch::try_new(HeavenlyStem::Jia, EarthlyBranch::Chou).is_err());
```

`HeavenlyStem` and `EarthlyBranch` each expose `index`, `from_index`, and a
wrapping `offset`; the `HEAVENLY_STEMS` and `EARTHLY_BRANCHES` constants give the
canonical cyclic ordering.

When a domain rule needs the lunar **birth-year** stem/branch (生年干/生年支) — as
opposed to the four-pillar `yearly` pillar, which may use the 立春 (LiChun) boundary
under `YearDivide::Exact` — use the lunar-year helpers, which read directly from the
lunar year:

```rust
use lunar_lite::{lunar_year_branch, lunar_year_stem, lunar_year_stem_branch};
use lunar_lite::{EarthlyBranch, HeavenlyStem, StemBranch};

assert_eq!(lunar_year_stem_branch(2024), StemBranch::from_lunar_year(2024));
assert_eq!(lunar_year_stem(2024), HeavenlyStem::Jia);    // 生年干 甲
assert_eq!(lunar_year_branch(2024), EarthlyBranch::Chen); // 生年支 辰
```

### Four pillars (四柱 / 八字)

The four-pillar stem-branch API computes the year, month, day, and hour pillars
(`FourPillars`) for a Gregorian date and a 时辰 index. It is a faithful port of the
TypeScript [`lunar-lite`](https://github.com/SylarLong/lunar-lite) function
`getHeavenlyStemAndEarthlyBranchBySolarDate` and is validated against its output.

The entry points are `four_pillars_from_solar_date` (default options) and
`four_pillars_from_solar_date_with_options`.

```rust
use lunar_lite::{
    four_pillars_from_solar_date, four_pillars_from_solar_date_with_options,
    EarthlyBranch, FourPillars, HeavenlyStem, MonthDivide, SolarDate, StemBranchOptions,
    YearDivide,
};

let solar = SolarDate { year: 2000, month: 8, day: 16 };

// Simplest call: default options (Exact, Exact, matching the TypeScript reference).
// time_index 2 == 寅时 (03:00–04:59).
let pillars: FourPillars = four_pillars_from_solar_date(solar, 2).unwrap();

assert_eq!(pillars.yearly.stem(), HeavenlyStem::Geng);  // 庚辰
assert_eq!(pillars.monthly.branch(), EarthlyBranch::Shen); // 甲申

// Choose boundary conventions explicitly:
let options = StemBranchOptions { year: YearDivide::Exact, month: MonthDivide::Exact };
let _ = four_pillars_from_solar_date_with_options(solar, 2, options);
```

The wall-clock time is synthesized from `time_index` (`hour = max(time_index * 2 -
1, 0), minute = 30`), matching the reference. `time_index` is `0..=12`, where both
`0` (early 子) and `12` (late 子) map to the 子 branch; `12` additionally rolls the
day pillar forward to the next day (晚子时).

**Year pillar — `YearDivide`:**

- `Normal`: uses the lunar year, so the pillar changes at Chinese New Year.
- `Exact`: uses the 立春 (LiChun) boundary, compared at **date** granularity — on or
  after the 立春 calendar date counts as the new year.

**Month pillar — `MonthDivide`:**

- `Normal`: derived from the **lunar month** via 五虎遁 (not solar terms).
- `Exact`: derived from the 12 Jie (节) **solar-term** boundaries, switching at the
  **exact second** of each term.

> The month pillar uses solar terms, **not** the lunar month, in `Exact` mode. The
> two modes are intentionally asymmetric: `year:Exact` resolves at date granularity
> while `month:Exact` resolves at second granularity, reproducing the reference.

**Supported range:** four-pillar calculation follows the conversion solar range:
years `1..=9999`, excluding `1582-10-05..=1582-10-14`.

## Leap months

The Chinese lunisolar calendar inserts an intercalary (leap) month roughly every three years. `LunarDate` carries an `is_leap_month: bool` field to distinguish the leap copy of a month from the regular one.

### Lunar month helpers

`lunar-lite` exposes helpers for leap-month lookup, lunar month length, and strict lunar date validation:

- `leap_month(year)`
- `has_leap_month(year)`
- `lunar_month_days(year, month, is_leap_month)`
- `validate_lunar_date(date)`

These APIs report calendar facts only. They do not encode downstream chart-placement policies such as whether a leap month should count as the previous month or split at mid-month. Invalid month or leap-month selections return `LunarError::InvalidLunarDate`.

`normalize_lunar_date` is the safe entry point for externally-supplied dates:

- If `is_leap_month = true` **and** the year actually has a leap month at that position, the date is kept as-is.
- If `is_leap_month = true` **but** the year has no leap month at that position, the flag is cleared and the date is treated as the regular month.
- After normalization the actual day count is validated; an out-of-range day returns `LunarError::InvalidLunarDate`.

`lunar_to_solar` calls `normalize_lunar_date` internally, so passing a fake leap flag is safe.

## Error handling

Date/time conversion functions return `Result<_, LunarError>`.
Stem-branch validation returns `Result<_, StemBranchError>`.

| Variant                                  | Meaning                                                        |
| ---------------------------------------- | -------------------------------------------------------------- |
| `LunarError::InvalidSolarDate`           | Solar date is not a valid calendar date                        |
| `LunarError::InvalidLunarDate`           | Lunar date is structurally invalid or the day exceeds the month length |
| `LunarError::InvalidLunarMonth`          | Month is outside `1..=12`, or a leap instance was requested for a month with none that year |
| `LunarError::SolarYearOutOfRange`        | Solar year is outside `1..=9999` (also for a lunar→solar result outside that range) |
| `LunarError::LunarYearOutOfRange`        | Lunar year is outside `-1..=9999`                              |
| `LunarError::InvalidTime`                | Hour > 23 or minute > 59                                       |
| `LunarError::InvalidTimeIndex`           | 时辰 index is outside 0..=12                                   |
| `StemBranchError::InvalidStemBranchPair` | The stem and branch do not form a valid sexagenary pair        |

Both `LunarError` and `StemBranchError` are `#[non_exhaustive]`; match on them with a wildcard arm.

## Reference fixtures

Four-pillar compatibility fixtures are produced by the Node.js script under
`tools/lunar-lite-reference/scripts/`:

| Script                               | Generates                                                               |
| ------------------------------------ | ----------------------------------------------------------------------- |
| `generate-four-pillars-fixtures.mjs` | `tests/fixtures/four_pillars.json` (four-pillar compatibility cases)    |

The four-pillar fixtures use [`lunar-lite`](https://github.com/SylarLong/lunar-lite). Conversion tests use stable literals checked against [`tyme4rs`](https://github.com/6tail/tyme4rs).

**Runtime users do not need Node.js, `lunar-typescript`, or `tyme4rs`.**

To regenerate:

```sh
cd tools/lunar-lite-reference
npm install
npm run generate-four-pillars-fixtures
```

## Compatibility with tyme4rs

Conversion results are intended to match tyme4rs calendar policy over the supported range, with one deliberate exception: the eleven historical corrections listed in [`data/lunar_table/corrections.txt`](data/lunar_table/corrections.txt), where lunar-lite follows the Hong Kong Observatory's published calendar instead. The oracle test suite asserts that these are the only differences. Portions of the internal astronomical kernel are adapted from MIT-licensed `6tail/tyme4rs`; see [`THIRD_PARTY_LICENSES.md`](THIRD_PARTY_LICENSES.md). This is an independent adaptation and does not imply any endorsement by, or affiliation with, `6tail` or the `tyme4rs` project.

### Exact LiChun datetime

`lunar-lite` exposes the exact astronomical datetime of 立春 (LiChun, Start of
Spring) as a stable public primitive:

```rust
use lunar_lite::{li_chun_datetime, LunarError};

let dt = li_chun_datetime(2000).unwrap();
assert_eq!((dt.date.year, dt.date.month, dt.date.day), (2000, 2, 4));
assert_eq!((dt.hour, dt.minute, dt.second), (20, 40, 24));

// Out-of-range years return LunarError::SolarYearOutOfRange.
assert_eq!(
    li_chun_datetime(0).unwrap_err(),
    LunarError::SolarYearOutOfRange { year: 0 },
);
```

This does **not** change [`YearDivide::Exact`] semantics in the four-pillar
API, which remains date-level for backwards compatibility. `li_chun_datetime`
is a separate public primitive for downstream crates that need second-level
LiChun precision.

## Non-goals

- **Full solar terms (节气) API** — only `li_chun_datetime` is exposed; the remaining Jie boundaries back the four-pillar month pillar but are not individually exposed.
- **True solar time correction** — time zone offsets based on longitude are not applied; the four-pillar time is synthesized from `time_index`.
- **Zi Wei Dou Shu (紫微斗数) charting** — out of scope.
- **Runtime JavaScript dependency** — the crate is pure Rust at runtime.

## Release process

Releases are managed by [release-plz](https://release-plz.dev/).

After changes are merged into `main`, release-plz opens or updates a Release PR.
Review the version bump and changelog in that PR. When the Release PR is merged,
the workflow publishes the crate to crates.io and creates the GitHub release/tag.

Required repository secret:

- `CARGO_REGISTRY_TOKEN`: crates.io API token with permission to publish `lunar-lite`.

## License

MIT — see [LICENSE](LICENSE).
