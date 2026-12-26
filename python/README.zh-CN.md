# lunar-lite（Python 版）

[English](https://github.com/JinyangWang27/lunar-lite-rs/blob/main/python/README.md) | **简体中文**

[![PyPI Version](https://img.shields.io/pypi/v/lunar-lite.svg)](https://pypi.org/project/lunar-lite/)
[![PyPI Downloads](https://img.shields.io/pepy/dt/lunar-lite.svg?label=pypi%20downloads)](https://pepy.tech/projects/lunar-lite)

公历与农历互转，并能查询闰月、节气，推算干支纪年和四柱（八字）。本包封装了 Rust 库 [`lunar-lite`](https://github.com/JinyangWang27/lunar-lite-rs/blob/main/README.zh-CN.md)，历法计算全部由它完成。

## 安装

```sh
pip install lunar-lite
```

需要 Python 3.9 或更高版本，没有其他依赖。Linux（x86-64 和 ARM64；musl 仅 x86-64）、macOS 和 64 位 Windows 有预编译的 wheel；在其他平台上，pip 会从源码构建，需要先装好 Rust。

## 用法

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

闰月、节气和四柱：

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

日期不存在或超出范围时抛出 `LunarError`，它是 `ValueError` 的子类：

```python
LunarDate(2024, 2, 1, is_leap_month=True)
# LunarError: Invalid lunar date: 2024-02-01, is_leap_month=true
```

本包带有类型标注；每个函数的说明可用 `help(lunar_lite)` 查看（英文）。

## 使用须知

- **早期日期用儒略历。** 1582 年 10 月 15 日以前，`SolarDate` 是儒略历日期，而 `datetime.date` 始终是格里历日期。两者互转时年、月、日原样照搬，所以同样的数字指的不是同一天。
- **农历日期按字段排序：** 依次比较年、月、日，最后比较是否闰月。遇到有闰月的年份，想按时间先后排序，请用 `sorted(dates, key=lunar_to_solar)`。
- **时间为北京时间**（UTC+8），不做经度修正。
- **这里的农历是中国农历。** 日本和韩国按 UTC+9 计日，有些月份晚一天开始。Rust 库有对应的函数，本包暂时没有。

## 范围

| 时期 | 结果从哪里来 |
|---|---|
| 1901–2100 年 | 与香港天文台的对照表逐日核对。只有 2057 年 9 月的一个月不同，那次朔非常接近午夜。 |
| 1–1911 年 | 历史历日：凡所用的两个来源一致之处，每个月的初一都与当时的历书相同。两个来源有 185 个月不一致。 |
| 1912–2150 年的其余年份 | 同一张内置的表，未与公布的历书核对。 |
| 1–9999 年的其余年份 | 天文模型。离现在越远，结果越接近推算。 |

预编译的 wheel 支持以上全部范围。[不带天文模型的构建](#只用查表的构建)只支持农历 1–2150 年。详情见[主 README](https://github.com/JinyangWang27/lunar-lite-rs/blob/main/README.zh-CN.md#准确性与范围)。

## 性能

在 Apple M6、Python 3.15 上，一次公历转农历的耗时：

| 包 | 版本 | 随机日期 | 连续日期 |
|---|---|---:|---:|
| lunar-lite | 0.1.0 | 0.19 µs | 0.18 µs |
| lunardate | 0.3.1 | 2.21 µs | 2.63 µs |
| zhdate | 0.1 | 4.27 µs | 4.09 µs |
| sxtwl | 2.0.7 | 80.34 µs | 0.35 µs |
| lunar_python | 1.5.0 | 1,197.91 µs | 284.56 µs |

随机日期是 1901–2099 年间的 1000 天；连续日期是从 2024 年 1 月 1 日起的 1000 天。`sxtwl` 和 `lunar_python` 在连续日期上快得多，因为它们会复用上一个日期的计算结果。这两个库和 `lunar-lite` 一样不只做日期转换，这里只比较转换。`sxtwl` 是从它的仓库构建的，因为 PyPI 上没有适用于这台机器的 wheel。

想自己跑一遍，在仓库的 `python/` 目录下运行：

```sh
uv run --group bench bench/bench_solar_to_lunar.py
```

## 从源码构建

装好 Rust 和 [uv](https://docs.astral.sh/uv/)，在仓库的 `python/` 目录下运行：

```sh
uv sync                                     # 把模块构建到 .venv
uv run maturin develop                      # 改动后重新构建
uv run pytest
uv run ruff check && uv run ruff format --check && uv run mypy
uv run python -m mypy.stubtest lunar_lite --allowlist stubtest-allowlist.txt
```

### 只用查表的构建

wheel 里包含天文模型，而 Rust 库对表内的日期本来就只查表，所以多数人不需要另行构建。如果想去掉天文模型，构建时关闭 Cargo 特性 `astronomical`：

```sh
pip install lunar-lite --no-binary lunar-lite --config-settings=build-args="--no-default-features"
```

这样构建的包支持农历 1–2150 年，没有节气和四柱。类型存根始终描述完整的包，所以类型检查器不会报告缺少这些名称；导入它们时会抛出 `ImportError`。

### 类型存根

`lunar_lite.pyi` 是手写的，其中的文档字符串必须与 `src/` 里的一致，测试会检查这一点。

## 许可证

[MIT](https://github.com/JinyangWang27/lunar-lite-rs/blob/main/LICENSE)。天文模型的部分内容改编自同为 MIT 许可的 [`6tail/tyme4rs`](https://github.com/6tail/tyme4rs)。
