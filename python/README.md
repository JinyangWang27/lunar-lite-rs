# lunar-lite for Python

**English** | [简体中文](https://github.com/JinyangWang27/lunar-lite-rs/blob/main/python/README.zh-CN.md)

[![PyPI Version](https://img.shields.io/pypi/v/lunar-lite.svg)](https://pypi.org/project/lunar-lite/)
[![PyPI Downloads](https://img.shields.io/pepy/dt/lunar-lite.svg?label=pypi%20downloads)](https://pepy.tech/projects/lunar-lite)

Convert between solar dates and the Chinese lunar calendar (农历), and find leap
months, solar terms (节气), stem-branch (干支) years and the four pillars (四柱 /
八字). This package wraps the Rust crate
[`lunar-lite`](https://github.com/JinyangWang27/lunar-lite-rs), which does all
the calendar work.

## Install

```sh
pip install lunar-lite
```

It needs Python 3.9 or later and has no dependencies. There are wheels for Linux
(x86-64 and ARM64; musl on x86-64 only), macOS and 64-bit Windows. Elsewhere, pip
builds it from source, which needs Rust.

## Usage

```python
import datetime

from lunar_lite import LunarDate, lunar_to_solar, solar_to_lunar

lunar = solar_to_lunar(datetime.date(2023, 3, 22))
print(lunar)  # LunarDate(year=2023, month=2, day=1, is_leap_month=True)
print(lunar.to_chinese_string())  # 癸卯年闰二月初一
print(lunar.chinese_month_name())  # 闰二月

new_year = lunar_to_solar(LunarDate(2024, 1, 1))
print(new_year)  # SolarDate(year=2024, month=2, day=10)
print(new_year.to_date())  # 2024-02-10
```

Leap months, solar terms and the four pillars:

```python
from lunar_lite import (
    SolarTerm,
    four_pillars_from_solar_date,
    leap_month,
    lunar_year_stem_branch,
    solar_term_datetime,
    solar_term_on,
    time_index,
)

print(leap_month(2023), leap_month(2024))  # 2 None
print(lunar_year_stem_branch(2024))  # 甲辰
print(solar_term_on(datetime.date(2024, 12, 21)).chinese_name)  # 冬至
print(solar_term_datetime(2025, SolarTerm.QING_MING).to_datetime())  # 2025-04-04 20:48:36+08:00
print(four_pillars_from_solar_date(datetime.date(2000, 8, 16), time_index(3, 30)))  # 庚辰 甲申 丙午 庚寅
```

A date that does not exist or is out of range raises `LunarError`, a
`ValueError`:

```python
LunarDate(2024, 2, 1, is_leap_month=True)
# LunarError: Invalid lunar date: 2024-02-01, is_leap_month=true
```

The package is typed, and `help(lunar_lite)` documents every function.

## Good to know

- **Old dates use the Julian calendar.** Before 15 October 1582, `SolarDate` is a
  Julian date, but `datetime.date` is always Gregorian. Conversion between them
  copies the year, month and day as they are, so the same numbers then name a
  different day.
- **Lunar dates sort by field:** year, month, day, then leap month. In a year with
  a leap month, use `sorted(dates, key=lunar_to_solar)` for the order in time.
- **Times are China Standard Time** (UTC+8), with no correction for longitude.
- **The calendar is China's.** Japan and Korea count days at UTC+9, so some of
  their months start a day later. The Rust crate has functions for that
  calendar; this package does not have them yet.

## Range

| Period | Where results come from |
|---|---|
| 1901–2100 | Checked day by day against the Hong Kong Observatory's tables. One month differs, in September 2057, when the new moon is very close to midnight. |
| 1–1911 | The historical calendar: every month starts on the day the calendar of the time gave, as far as the two sources used for it agree. They differ on 185 months. |
| Rest of 1912–2150 | The same built-in table, not checked against a published calendar. |
| Other years, 1–9999 | An astronomical model. The further from today, the more it is an extrapolation. |

The wheels cover all of these. A
[build without the model](#table-only-build) covers lunar years 1–2150
only. The
[main README](https://github.com/JinyangWang27/lunar-lite-rs#accuracy-and-range)
has the details.

## Performance

Time for one solar-to-lunar conversion, on an Apple M6 with Python 3.15:

| Package | Version | Random dates | Consecutive days |
|---|---|---:|---:|
| lunar-lite | 0.1.0 | 0.19 µs | 0.18 µs |
| lunardate | 0.3.1 | 2.21 µs | 2.63 µs |
| zhdate | 0.1 | 4.27 µs | 4.09 µs |
| sxtwl | 2.0.7 | 80.34 µs | 0.35 µs |
| lunar_python | 1.5.0 | 1,197.91 µs | 284.56 µs |

Random dates are 1,000 days between 1901 and 2099; consecutive days are the 1,000
from 1 January 2024. `sxtwl` and `lunar_python` are much faster on consecutive
days because they reuse work from the previous date. Both, like `lunar-lite`, do
more than convert dates, so this compares only the conversion. `sxtwl` was built
from its repository, because PyPI has no wheel for this machine.

To run it yourself, from `python/` in the repository:

```sh
uv run --group bench bench/bench_solar_to_lunar.py
```

## Building from source

From `python/` in the repository, with Rust and [uv](https://docs.astral.sh/uv/):

```sh
uv sync                                     # build the module into .venv
uv run maturin develop                      # rebuild it after a change
uv run pytest
uv run ruff check && uv run ruff format --check && uv run mypy
uv run python -m mypy.stubtest lunar_lite --allowlist stubtest-allowlist.txt
```

### Table-only build

The wheels include the astronomical model, and the Rust crate uses the built-in
table by itself for the dates it covers, so most people need nothing else. To
leave the model out, build without the Cargo feature `astronomical`:

```sh
pip install lunar-lite --no-binary lunar-lite --config-settings=build-args="--no-default-features"
```

That build covers lunar years 1–2150 and has no solar terms or four pillars.
The type stub always describes the full package, so a type checker does not
report those missing names; importing them raises `ImportError`.

### Type stub

`lunar_lite.pyi` is written by hand. Its docstrings must match the ones in
`src/`, and the tests check that.

## License

[MIT](https://github.com/JinyangWang27/lunar-lite-rs/blob/main/LICENSE). Parts of
the astronomical model are adapted from the MIT-licensed
[`6tail/tyme4rs`](https://github.com/6tail/tyme4rs).
