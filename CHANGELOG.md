# Changelog

All notable changes to this project are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [2.4.0](https://github.com/JinyangWang27/lunar-lite-rs/compare/v2.3.1...v2.4.0) - 2026-12-26

### Commits

- add the calendar at UTC+9 for Japan and Korea ([#61](https://github.com/JinyangWang27/lunar-lite-rs/pull/61))
- fill the gaps in the Chinese READMEs ([#59](https://github.com/JinyangWang27/lunar-lite-rs/pull/59))

### Added

- The calendar at UTC+9, for Japan's old calendar (旧暦) and the modern Korean
  calendar, in lunar years 1912–2100: `solar_to_lunar_utc9`,
  `lunar_to_solar_utc9`, `leap_month_utc9` and `lunar_month_days_utc9`, with or
  without the `astronomical` feature. 88 months start a day later than in
  China, and the leap month differs in 2012, 2017 and 2099. Results are
  checked against the National Astronomical Observatory of Japan and the
  Korean calendar. The existing functions are still the Chinese calendar on
  China time, and their results are unchanged.

## [2.3.1](https://github.com/JinyangWang27/lunar-lite-rs/compare/v2.3.0...v2.3.1) - 2026-12-24

### Commits

- fix a clippy lint new in Rust 1.101 ([#58](https://github.com/JinyangWang27/lunar-lite-rs/pull/58))
- bump the python group in /python with 2 updates ([#57](https://github.com/JinyangWang27/lunar-lite-rs/pull/57))
- publish the Python package with each lunar-lite release ([#55](https://github.com/JinyangWang27/lunar-lite-rs/pull/55))

## [2.3.0](https://github.com/JinyangWang27/lunar-lite-rs/compare/v2.2.0...v2.3.0) - 2026-12-19

### Commits

- make release-plz use its config, and correct stale docs ([#54](https://github.com/JinyangWang27/lunar-lite-rs/pull/54))
- correct the first day of nine disputed months ([#53](https://github.com/JinyangWang27/lunar-lite-rs/pull/53))
- check first days of months against the official histories ([#52](https://github.com/JinyangWang27/lunar-lite-rs/pull/52))
- tidy .gitignore and ignore .DS_Store and _site ([#51](https://github.com/JinyangWang27/lunar-lite-rs/pull/51))
- follow the historical calendar for lunar years 1-1911 ([#49](https://github.com/JinyangWang27/lunar-lite-rs/pull/49))
- add a Concepts page, in English and Chinese ([#48](https://github.com/JinyangWang27/lunar-lite-rs/pull/48))
- make the Pages site the project's site ([#47](https://github.com/JinyangWang27/lunar-lite-rs/pull/47))
- publish accuracy pages to GitHub Pages ([#46](https://github.com/JinyangWang27/lunar-lite-rs/pull/46))
- test against published calendars ([#45](https://github.com/JinyangWang27/lunar-lite-rs/pull/45))
- Improve discoverability: PyPI badges, package metadata, Dependabot ([#42](https://github.com/JinyangWang27/lunar-lite-rs/pull/42))
- add Python bindings ([#40](https://github.com/JinyangWang27/lunar-lite-rs/pull/40))

### Added

- A test that checks lunar-lite against the official histories: 4,160
  records of the form 某月某干支朔 from the 本纪 of 23 histories, from 汉书
  to 清史稿. 3,923 match; each of the other 237 is listed with a reason. See
  the accuracy page.

### Changed

- Lunar years 1–1911 follow the historical calendar: the built-in table now
  covers lunar years 1–2150, and every month before 1912 starts on the day the
  calendar of the time gave, where sanmiao's and Yuk Tung Liu's tables agree.
  The astronomical model differed from that calendar in 2,008 months, most of
  them Tang to Song months (619–1280) that it started a day early. Now the
  only differences are the numbers of 259 months in the years when the first
  month was moved (改正朔: 9–23, 237–239, 690–700, 762), which lunar-lite still
  numbers from the 寅 month. Where the two sources disagree (185 months), the
  answer is unchanged, except in nine months that other evidence settles:
  785/11, 809/闰3, 810/11, 824/6, 1033/12, 1232/闰9, 1232/11, 1233/2 and 1233/5
  now start a day later. The evidence for each is in
  `tools/historical-fixtures/data/resolved.csv`.
- The table-only build (`default-features = false`) now covers lunar years
  1–2150 (solar dates 0001-02-12 to 2151-02-15) instead of 1850–2150. It adds
  about 9.9 KB to a native binary instead of 2.4 KB.
- `lunar_month_days(236, 12, false)` is 28: 景初's calendar reform made that
  month 28 days long.
- The tests no longer compare with tyme4rs: being right matters more than
  matching it. They check the first day of every lunar month against the Hong
  Kong Observatory (1901–2100) and against the historical calendar in sanmiao's
  tables (1–1911); the README's accuracy table gives the results. Snapshots of
  lunar-lite's own results for every year catch any other change.

### Fixed

- `solar_to_lunar` no longer returns days that don't exist, such as the 31st
  of a month, for 100 dates in 10–21 CE, when 新朝's calendar started the year
  a month early.

## [2.2.0](https://github.com/JinyangWang27/lunar-lite-rs/compare/v2.1.0...v2.2.0) - 2026-12-14

### Added

- parse Chinese lunar dates ([#37](https://github.com/JinyangWang27/lunar-lite-rs/pull/37))
- Parse Chinese lunar dates: `FromStr` for `LunarDate` (`"2025年闰六月初一"`),
  and `ParsedLunarDate` for text without a numbered year (`"腊月廿三"`,
  `"甲辰年正月初一"`), whose `resolve` settles the year from a reference
  year. It reads `to_chinese_string`'s output for every valid date, Chinese
  or Arabic digits, `冬月`/`腊月`, `廿`/`二十` days and an optional `农历`
  prefix. With the `serde` feature, the new types serialize. New
  error type `ParseLunarDateError`. Works in the table-only build.

## [2.1.0](https://github.com/JinyangWang27/lunar-lite-rs/compare/v2.0.1...v2.1.0) - 2026-12-12

### Added

- add the 24 solar terms and Chinese names ([#36](https://github.com/JinyangWang27/lunar-lite-rs/pull/36))
- The 24 solar terms (二十四节气): a `SolarTerm` enum with Chinese names, and,
  with the `astronomical` feature, `solar_term_datetime` (a term's exact
  China Standard Time datetime in a year), `solar_term_on` (the term that
  starts on a day) and `current_solar_term` (the term in effect on a day).
  Over 1901–2100, 4,794 of the 4,800 term dates match the Hong Kong
  Observatory's tables; the other six fall within 15 minutes of midnight.
  The exact times match tyme4rs 1.5.0 to the second. The day is the date of
  that exact time, which differs from tyme4rs's `SolarTerm::get_solar_day` in
  a few years (for example 寒露 1912 is on 9 October, as the Observatory
  publishes, not 8 October).
- Chinese names: `LunarDate::to_chinese_string` (`甲辰年正月初一`),
  `chinese_month_name` and `chinese_day_name`; `chinese_name` on
  `HeavenlyStem` and `EarthlyBranch`; `EarthlyBranch::chinese_zodiac`; and
  `Display` for `StemBranch` (`甲子`). They work in the table-only build.

### Other

- Update funding information in FUNDING.yml
- rewrite the READMEs, and extend CI ([#33](https://github.com/JinyangWang27/lunar-lite-rs/pull/33))

### Fixed

- `StemBranch::from_lunar_year` and `lunar_year_stem_branch` (and so
  `lunar_year_stem` and `lunar_year_branch`) no longer overflow for years
  near `i32::MIN`; debug builds panicked there.

## [2.0.1](https://github.com/JinyangWang27/lunar-lite-rs/compare/v2.0.0...v2.0.1) - 2026-12-12

### Fixed

- rename the third-party licence notice so licence collectors find it

## [2.0.0](https://github.com/JinyangWang27/lunar-lite-rs/compare/v1.3.0...v2.0.0) - 2026-12-12

This release changes what `default-features = false` means, so it is a major
version. If you use the default features, your code compiles unchanged; only
the conversion results under "Fixed" differ. If you set
`default-features = false`, see the first breaking change below.

### Added

- A compact lunar-year table for lunar years `1850..=2150` (about 1.2 KiB,
  one packed `u32` per year), always compiled in. Conversions and
  lunar-month facts inside that range are integer-only table lookups that
  never allocate.
- An `astronomical` cargo feature, on by default, holding the astronomical
  backend. A table-only build (`default-features = false`) supports lunar
  years `1850..=2150`. In a binary that only converts dates, it adds about
  2.4 KB of native code and 17 KB of WASM, against about 100 KB and 130 KB
  with the astronomical backend (and 14 KB / 29 KB for 0.1.0).

### Fixed

- Eleven lunar months between 1906 and 1957 now start on the date published
  by the Hong Kong Observatory's Gregorian-Lunar Calendar Conversion Tables.
  The tyme4rs-compatible astronomical model introduced in 1.1.0 started them
  one day off; for example, it put the 1954 Spring Festival on 4 February
  instead of 3 February. The affected months are listed, with sources, in
  `data/lunar_table/corrections.txt`. Over 1901–2100, conversions now match
  the Observatory's tables on every day except one 2057 month, where every
  earlier release also differed.

### Changed

- **Breaking:** the four-pillar API (`four_pillars_from_solar_date*`,
  `FourPillars`, `StemBranchOptions`, `YearDivide`, `MonthDivide`),
  `li_chun_datetime` and `SolarTermDateTime` are now behind the default
  `astronomical` feature. Before 2.0 there were no default features, so
  `default-features = false` had no effect; it now removes these items and
  the out-of-table range. To keep them, add `features = ["astronomical"]`.
- **Breaking:** without the `astronomical` feature, dates outside lunar years
  `1850..=2150` (solar `1850-02-12..=2151-02-15`) return
  `SolarYearOutOfRange` or `LunarYearOutOfRange`.
- Conversion results change for the 330 days in the corrected months above.
  These are now the only intended differences from tyme4rs 1.5.0; the oracle
  tests assert this.

### Performance

- Inside `1850..=2150`, conversion is a table lookup again: about 7–8 ns per
  call (Apple M6) instead of 1–5 µs in 1.1.0–1.3.0, in both builds.

## [1.3.0](https://github.com/JinyangWang27/lunar-lite-rs/compare/v1.2.1...v1.3.0) - 2026-07-03

### Added

- enhance date validation and normalization functions

### Other

- Refactor error taxonomy ([#27](https://github.com/JinyangWang27/lunar-lite-rs/pull/27))
- clarify lunar date ordering behavior in comments
- add self-standing invariant tests for lunar-lite functionality
- update comments and clarify behavior

## [1.2.1](https://github.com/JinyangWang27/lunar-lite-rs/compare/v1.2.0...v1.2.1) - 2026-06-29

### Other

- remove tests from crate inclusion ([#23](https://github.com/JinyangWang27/lunar-lite-rs/pull/23))

## [1.2.0](https://github.com/JinyangWang27/lunar-lite-rs/compare/v1.1.0...v1.2.0) - 2026-06-29

### Added

- expose exact LiChun datetime ([#21](https://github.com/JinyangWang27/lunar-lite-rs/pull/21))

## [1.1.0](https://github.com/JinyangWang27/lunar-lite-rs/compare/v1.0.0...v1.1.0) - 2026-06-28

### Added

- use tyme-compatible astronomical conversion ([#19](https://github.com/JinyangWang27/lunar-lite-rs/pull/19))
- add lunar month helpers ([#14](https://github.com/JinyangWang27/lunar-lite-rs/pull/14))
- `THIRD_PARTY_LICENSES.md` reproducing the upstream MIT notice for the adapted
  astronomical kernel, included in crate packaging.

### Other

- add broad tyme4rs oracle compatibility suite ([#20](https://github.com/JinyangWang27/lunar-lite-rs/pull/20))

### Breaking

- Replaced the generated lunar-year and solar-term conversion tables with a
  tyme-compatible astronomical backend. Conversion results may differ from the
  previous `lunar-typescript` table-derived backend.
- Solar date validation now follows tyme-compatible Julian/Gregorian reform
  semantics: solar years `1..=9999`, Julian-calendar semantics before
  `1582-10-15`, and the invalid Gregorian reform gap
  `1582-10-05..=1582-10-14`.
- Full lunar-to-solar conversion now requires the resulting solar date to fall
  within solar years `1..=9999`. Lunar-month fact APIs still accept lunar years
  `-1..=9999`.

### Changed

- Replaced generated lunar-year and solar-term conversion tables with a small
  internal astronomical backend for new-moon and solar-term calculation, with
  tyme4rs-compatible calendar behaviour. Portions of the kernel are adapted from
  MIT-licensed `6tail/tyme4rs`; see `THIRD_PARTY_LICENSES.md`.
- Conversion support now follows tyme-compatible policy: solar years `1..=9999`,
  Julian-calendar semantics before `1582-10-15`, and the invalid Gregorian
  reform gap `1582-10-05..=1582-10-14`.
- The astronomical kernel's raw data now lives as reviewable source files under
  `data/astronomical/` and is compiled into typed constants by `build.rs` at
  build time. No runtime file I/O or parsing is added, public API and numerical
  behaviour are unchanged, and the data files are shipped in the crate package so
  the build works from crates.io.

### Fixed

- Four-pillar exact-mode instants are built on the Julian Day so user dates and
  Jie solar-term boundaries share one Julian/Gregorian calendar policy; pre-reform
  Julian leap days (e.g. `1500-02-29`) no longer collapse onto the next day.
- Lunar-month facts (`leap_month`, `lunar_month_days`) now resolve for the
  lowest supported lunar year `-1` instead of failing on an out-of-range
  previous-year lookup. Full lunar-to-solar conversion still requires the
  resulting solar date to fall in `1..=9999`.

## [1.0.0](https://github.com/JinyangWang27/lunar-lite-rs/compare/v0.3.2...v1.0.0) - 2026-06-12

### Other

- expand design overview

## [0.3.2](https://github.com/JinyangWang27/lunar-lite-rs/compare/v0.3.1...v0.3.2) - 2026-06-12

### Fixed

- add missing badges for Crates.io version and downloads in README.md ([#10](https://github.com/JinyangWang27/lunar-lite-rs/pull/10))

## [0.3.1](https://github.com/JinyangWang27/lunar-lite-rs/compare/v0.3.0...v0.3.1) - 2026-06-12

### Fixed

- correct crates.io badge URL for downloads ([#9](https://github.com/JinyangWang27/lunar-lite-rs/pull/9))
