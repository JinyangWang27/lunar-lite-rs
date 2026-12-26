# lunar-lite

[English](https://github.com/JinyangWang27/lunar-lite-rs/blob/main/README.md) | **简体中文**

[![Crates.io Version](https://img.shields.io/crates/v/lunar-lite.svg)](https://crates.io/crates/lunar-lite)
[![PyPI Version](https://img.shields.io/pypi/v/lunar-lite.svg)](https://pypi.org/project/lunar-lite/)
[![Docs.rs](https://img.shields.io/docsrs/lunar-lite.svg)](https://docs.rs/lunar-lite)
[![CI](https://github.com/JinyangWang27/lunar-lite-rs/actions/workflows/ci.yml/badge.svg)](https://github.com/JinyangWang27/lunar-lite-rs/actions/workflows/ci.yml)
[![codecov](https://codecov.io/gh/JinyangWang27/lunar-lite-rs/branch/main/graph/badge.svg)](https://codecov.io/gh/JinyangWang27/lunar-lite-rs)
[![MSRV](https://img.shields.io/crates/msrv/lunar-lite.svg)](https://github.com/JinyangWang27/lunar-lite-rs/blob/main/Cargo.toml)
[![Crates.io Downloads](https://img.shields.io/crates/d/lunar-lite.svg?label=crates.io%20downloads)](https://crates.io/crates/lunar-lite)
[![PyPI Downloads](https://img.shields.io/pepy/dt/lunar-lite.svg?label=pypi%20downloads)](https://pepy.tech/projects/lunar-lite)
[![License](https://img.shields.io/crates/l/lunar-lite.svg)](LICENSE)

又小又快的 Rust 农历库：公历与农历互转，正确处理闰月，并能推算干支纪年和四柱（八字）。

```rust
use lunar_lite::{LunarDate, SolarDate, lunar_to_solar, solar_to_lunar};

// 2024 年 2 月 10 日是春节。
let solar = SolarDate { year: 2024, month: 2, day: 10 };
let lunar = solar_to_lunar(solar).unwrap();
assert_eq!(lunar, LunarDate { year: 2024, month: 1, day: 1, is_leap_month: false });

assert_eq!(lunar_to_solar(lunar).unwrap(), solar);
```

## 特点

- **与公布的历书核对过。** 1901–2100 年逐日对照[香港天文台的公历农历对照表](https://www.hko.gov.hk/tc/gts/time/conversion.htm)，只有 2057 年的一个月不同。公元 1 年至 1911 年，每个月的初一都与当时的历书相同（见[准确性与范围](#准确性与范围)）。
- **快。** 公元 1 年至 2150 年之间的转换直接查表，每次约 7–8 纳秒，不分配堆内存。
- **小。** 只用查表时，原生程序约增加 9.9 KB，WebAssembly 约增加 25 KB。
- **需要时范围也够大。** 默认构建支持公元 1–9999 年。

## 安装

```sh
cargo add lunar-lite
```

如果只需要转换农历 1–2150 年（公历 0001-02-12 至 2151-02-15）的日期，例如用在输入法或日历组件里，可以关闭默认特性，只用查表：

```toml
[dependencies]
lunar-lite = { version = "2", default-features = false }
```

| | 默认 | 只用查表 |
|---|---|---|
| 日期转换 | 公历 1–9999 年 | 农历 1–2150 年（公历 0001-02-12 至 2151-02-15） |
| 闰月、干支纪年、时辰 | ✓ | ✓ |
| 四柱、精确立春时刻 | ✓ | – |
| 原生程序增加的体积¹ | 108 KB | 9.9 KB |
| WebAssembly 增加的体积¹ | 138 KB | 25 KB |

¹ 在只调用 `solar_to_lunar` 的最小程序里，按体积优化编译测得。

| 特性 | 默认 | 作用 |
|---|---|---|
| `astronomical` | 开 | 提供上表中查表构建没有的全部功能。 |
| `serde` | 关 | 为日期和干支类型实现 `Serialize` / `Deserialize`。 |

最低支持 Rust 1.85。

## 用法

### 输出中文日期

```rust
use lunar_lite::{SolarDate, solar_to_lunar};

let lunar = solar_to_lunar(SolarDate { year: 2023, month: 3, day: 22 }).unwrap();
assert_eq!(lunar.to_chinese_string(), "癸卯年闰二月初一");
assert_eq!(lunar.chinese_month_name(), "闰二月");
assert_eq!(lunar.chinese_day_name(), "初一");
```

月名、日名与香港天文台对照表和 tyme4rs 一致：正月至十二月，初一至三十。`StemBranch` 输出为 `甲子`；天干、地支和生肖都有 `chinese_name`（生肖用 `chinese_zodiac`）。

### 解析中文日期

```rust
use lunar_lite::{LunarDate, ParsedLunarDate};

// 带数字年份时，文字即对应唯一日期。
let date: LunarDate = "2025年闰六月初一".parse().unwrap();
assert_eq!(date, LunarDate { year: 2025, month: 6, day: 1, is_leap_month: true });

// 没有年份或使用干支纪年时，需给出参考年份。
let parsed: ParsedLunarDate = "腊月廿三".parse().unwrap();
assert_eq!(parsed.resolve(2024).unwrap().day, 23);
let parsed: ParsedLunarDate = "甲辰年正月初一".parse().unwrap();
assert_eq!(parsed.resolve(2030).unwrap().year, 2024);
```

可读回任意有效日期的 `to_chinese_string` 输出，也接受常见写法：汉字或阿拉伯数字（`二〇二五年`、`8月15`）、`冬月` 与 `腊月`、`廿三` 或 `二十三`，以及可选的 `农历` 前缀。干支年取离参考年份最近的同名年份：参考年份之前 30 年至之后 29 年。

### 二十四节气

```rust
use lunar_lite::{SolarDate, SolarTerm, current_solar_term, solar_term_datetime, solar_term_on};

let qing_ming = solar_term_datetime(2025, SolarTerm::QingMing).unwrap();
assert_eq!(qing_ming.date, SolarDate { year: 2025, month: 4, day: 4 });

let winter = SolarDate { year: 2024, month: 12, day: 21 };
assert_eq!(solar_term_on(winter).unwrap(), Some(SolarTerm::DongZhi));

let (term, _starts) = current_solar_term(SolarDate { year: 2025, month: 1, day: 3 }).unwrap();
assert_eq!(term.chinese_name(), "冬至");
```

时间为北京时间（UTC+8），精确到秒。节气需要默认开启的 `astronomical` 特性。

### 闰月

闰月与前一个月的月份数字相同，所以 `LunarDate` 用 `is_leap_month` 区分：

```rust
use lunar_lite::{LunarDate, SolarDate, leap_month, lunar_month_days, lunar_to_solar};

assert_eq!(leap_month(2023).unwrap(), Some(2)); // 闰二月
assert_eq!(leap_month(2024).unwrap(), None);
assert_eq!(lunar_month_days(2023, 2, true).unwrap(), 29);

let first_day = LunarDate { year: 2023, month: 2, day: 1, is_leap_month: true };
assert_eq!(lunar_to_solar(first_day).unwrap(), SolarDate { year: 2023, month: 3, day: 22 });
```

如果那一年没有这个闰月，`lunar_to_solar` 会忽略闰月标志，按平月转换。想让这种日期报错，请先调用 `validate_lunar_date`。

### 日本与韩国（UTC+9）

以上都是中国农历，按北京时间（UTC+8）计算。日本旧历（旧暦）和现代韩历规则相同，但按 UTC+9 计日，所以有些月份晚一天开始，个别闰月也不同。以 `_utc9` 结尾的函数使用这部历法，支持农历 1912–2100 年：

```rust
use lunar_lite::{LunarDate, SolarDate, leap_month_utc9, lunar_to_solar, lunar_to_solar_utc9};

let new_year = LunarDate { year: 2027, month: 1, day: 1, is_leap_month: false };
assert_eq!(lunar_to_solar(new_year).unwrap(), SolarDate { year: 2027, month: 2, day: 6 });
assert_eq!(lunar_to_solar_utc9(new_year).unwrap(), SolarDate { year: 2027, month: 2, day: 7 });

assert_eq!(leap_month_utc9(2017).unwrap(), Some(5)); // 中国是闰六月
```

共四个函数：`solar_to_lunar_utc9`、`lunar_to_solar_utc9`、`leap_month_utc9` 和 `lunar_month_days_utc9`，两种构建都有；程序不调用它们，就不会带上它们的数据。日本旧历早已废止，没有机构再作裁定，按其规则定不出 2033 年闰哪个月；lunar-lite 与中国、韩国一样取闰十一月（[详见文档](https://docs.rs/lunar-lite/latest/lunar_lite/fn.leap_month_utc9.html)，英文）。

### 四柱（八字）

传入公历日期和时辰索引，索引由 `time_index` 得到：

```rust
use lunar_lite::{EarthlyBranch, HeavenlyStem, SolarDate, four_pillars_from_solar_date, time_index};

let birth = SolarDate { year: 2000, month: 8, day: 16 };
let hour = time_index(3, 30).unwrap(); // 寅时
let pillars = four_pillars_from_solar_date(birth, hour).unwrap();

assert_eq!(pillars.yearly.stem(), HeavenlyStem::Geng); // 庚辰年
assert_eq!(pillars.yearly.branch(), EarthlyBranch::Chen);
assert_eq!(pillars.monthly.stem(), HeavenlyStem::Jia); // 甲申月
assert_eq!(pillars.monthly.branch(), EarthlyBranch::Shen);
```

默认情况下，年柱在立春当天更换，月柱在交节的那一秒更换。如果想按春节换年、按农历月换月，请调用 `four_pillars_from_solar_date_with_options`，并传入 `YearDivide::Normal` 和 `MonthDivide::Normal`。

默认规则与 TypeScript 版 [`lunar-lite`](https://github.com/SylarLong/lunar-lite) 一致，测试会与它的输出对照。

### 更多接口

| 想做什么 | 用哪个 |
|---|---|
| 查农历年的干支 | `lunar_year_stem_branch`、`lunar_year_stem`、`lunar_year_branch` |
| 推算六十甲子 | `StemBranch`、`HeavenlyStem`、`EarthlyBranch` |
| 由钟表时间得到时辰 | `time_index`、`time_index_to_branch`、`is_early_zi`、`is_late_zi` |
| 查立春的精确时刻 | `li_chun_datetime` |
| 查任一节气及其名称 | `SolarTerm`、`solar_term_datetime`、`solar_term_on`、`current_solar_term` |
| 用日本或韩国的历法 | `solar_to_lunar_utc9`、`lunar_to_solar_utc9`、`leap_month_utc9`、`lunar_month_days_utc9` |
| 校验或规整农历日期 | `validate_lunar_date`、`normalize_lunar_date` |
| 解析中文农历日期 | `str::parse::<LunarDate>`、`ParsedLunarDate` |

完整接口和各种错误的说明见 [docs.rs](https://docs.rs/lunar-lite)（英文）。

## Python

[Python 包](https://github.com/JinyangWang27/lunar-lite-rs/blob/main/python/README.zh-CN.md)封装了本库，可直接传入 `datetime.date`，支持公元 1–9999 年。

```sh
pip install lunar-lite
```

```python
import datetime
from lunar_lite import solar_to_lunar

solar_to_lunar(datetime.date(2024, 2, 10)).to_chinese_string()  # '甲辰年正月初一'
```

## 使用须知

- **子时分早晚。** `time_index` 对 00:00–00:59 返回 `0`，丑时（01:00–02:59）返回 `1`，依此类推，23:00–23:59 返回 `12`。索引为 `12`（晚子时）时，四柱的日柱按第二天算。
- **“年柱”有两种。** `lunar_year_stem_branch` 在春节换年；四柱里的 `yearly` 默认在立春换年。出生在春节与立春之间的人，两者的结果不同。
- **时间按钟表时间算。** 不做经度或真太阳时修正。
- **早期日期用儒略历。** 1582 年 10 月 15 日以前按儒略历解释；历法改革跳过的 10 天（1582 年 10 月 5–14 日）视为无效日期。

## 准确性与范围

[准确性页面](https://jinyangwang27.github.io/lunar-lite-rs/zh/accuracy/)列出 lunar-lite 与公开历书不一致的每一个月及其可能原因，以及各来源之间、各政权历法之间的分歧。

| 时期 | 结果从哪里来 |
|---|---|
| 1901–2100 年 | 与香港天文台的对照表逐日核对。只有一个月不同：2057 年 9 月的朔非常接近午夜，各家历书对它的记载也不一致。 |
| 1912–2150 年 | 一张表，由天文模型生成，并加上下面的更正。 |
| 节气，1901–2100 年 | 与香港天文台对照表核对：4800 个日期中 4794 个一致。其余 6 个节气都在午夜前后 15 分钟内，天文台的历表把它们算到了相邻的一天。tyme4rs 按日计算的结果与天文台有 9 处不同。 |
| 1–1911 年的历史历日 | 一张历史历日表：取 [sanmiao](https://github.com/PotatoSinology/sanmiao) 的历表中初一和月序都与[廖育栋](https://ytliu0.github.io/ChineseCalendar/index_chinese.html)的历表一致的月份，共 23451 个月，lunar-lite 每个月的初一都与之相同。两家不一致的 185 个月，沿用 lunar-lite 2.2 天文模型的结果，只有另有证据可定的 9 个月除外。改正朔的年份（9–23、237–239、690–700 和 762 年）当时的月序与平常不同，lunar-lite 和廖育栋一样，仍以建寅为正月编月序。 |
| 1–1911 年，与正史核对 | 从 23 部正史（汉书至清史稿）本纪中抽出 4160 条「某月某干支朔」，在测试中逐条核对：3923 条（94.3%）与 lunar-lite 相同。其余 237 条各附原因列出，如其他政权的历法或疑似史文讹误。见[准确性页面](https://jinyangwang27.github.io/lunar-lite-rs/zh/accuracy/historical/)。 |
| 1912–2100 年，UTC+9 | 同一天文模型，按 UTC+9 计日。与[日本国立天文台](https://eco.mtk.nao.ac.jp/koyomi/)核对的 347 个朔（2004–2027 年的历要项，以及其计算器给出的 2033、2057、2074 和 2097 年）都在同一天，其中 2074 年的一个经过更正。到 2050 年底的 1718 个月，都与 [`korean-lunar-calendar`](https://pypi.org/project/korean-lunar-calendar/) 里的韩历相同。 |
| 1–9999 年的其余年份 | 由天文模型实时计算。离现在越远，结果越接近推算，不宜当作史料。 |

天文模型改编自 [`tyme4rs`](https://github.com/6tail/tyme4rs)。公布的历书证明模型有误时，本库以历书为准：目前是 1916–1957 年间的 8 个月，模型与香港天文台的对照表差一天。例如 1954 年春节是 2 月 3 日，不是 2 月 4 日。这些月份和出处列在 [`corrections.txt`](https://github.com/JinyangWang27/lunar-lite-rs/blob/main/data/lunar_table/corrections.txt) 里。

## 性能

在 Apple M6 上，对 1850–2150 年间的 4096 个随机日期测得的平均单次耗时：

| | lunar-lite 2.0 | lunar-lite 1.3 | tyme4rs 1.5 |
|---|---:|---:|---:|
| 公历 → 农历 | 7.4 ns | 5,365 ns | 39,984 ns |
| 农历 → 公历 | 7.9 ns | 4,726 ns | 23,294 ns |

公元 1–2150 年以外的日期由天文模型计算，和 1.3 一样需要几微秒。tyme4rs 的功能比本库多得多，这里只比较日期转换。想自己跑一遍，见 [`bench/versions`](https://github.com/JinyangWang27/lunar-lite-rs/tree/main/bench/versions)。

## 不包含的功能

- **真太阳时：** 如有需要，请先修正时间再传入。
- **排盘：** 不提供紫微斗数等排盘功能。

## 参与贡献

欢迎提交 issue 和 PR，中文英文都可以。如果发现某个日期不对，请附上能说明正确日期的历书或官方资料。测试、数据文件和发布流程见 [CONTRIBUTING.md](https://github.com/JinyangWang27/lunar-lite-rs/blob/main/CONTRIBUTING.md)（英文）。

## 许可证

[MIT](LICENSE)。天文模型的部分内容改编自同为 MIT 许可的 [`6tail/tyme4rs`](https://github.com/6tail/tyme4rs)，声明见 [LICENSE-THIRD-PARTY.md](LICENSE-THIRD-PARTY.md)。本项目与 tyme4rs 没有隶属关系，也未获其背书。
