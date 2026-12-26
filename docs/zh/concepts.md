# 概念

农历的运作方式，以及各部分在 lunar-lite 的 API 里对应什么。

## 农历月

农历月从朔（新月）那天开始，到下一个朔的前一天结束。两次新月相隔约 29.53 天，所以一个月有 29 天或 30 天。（历史上有一个月例外：公元 236 年十二月只有 28 天，当时正换用景初历。）`lunar_month_days(year, month, is_leap_month)` 返回具体天数。

`LunarDate` 由年、`1..=12` 的月、`1..=30` 的日和 `is_leap_month` 标志组成。日期写作正月初一到十二月三十：`to_chinese_string()` 输出这种写法，`"2025年闰六月初一".parse::<LunarDate>()` 则读取它。

月份跟着月亮走，年份跟着太阳走，历法需要一条规则把两者对齐。接下来两节说明这条规则。

## 农历年与春节

农历年从第一个月的第一天（正月初一）开始，也就是春节。春节落在 1 月 21 日到 2 月 20 日之间，多数年份是冬至后的第二个朔日。一年有 12 个月，有闰月时是 13 个月。

`LunarDate` 里的年份是农历年，所以春节之前的日子属于上一年：2025 年 1 月 28 日是甲辰年十二月廿九，1 月 29 日是乙巳年正月初一。

```rust
use lunar_lite::{LunarDate, SolarDate, solar_to_lunar};

let lunar = solar_to_lunar(SolarDate { year: 2025, month: 1, day: 28 }).unwrap();
assert_eq!(lunar, LunarDate { year: 2024, month: 12, day: 29, is_leap_month: false });
```

## 闰月

12 个月、每月 29 或 30 天，比一个太阳年约少 11 天。大约每三年，历法会加上第 13 个月，即闰月，它沿用前一个月的序号：闰二月跟在二月之后。

2017 年起的规则是国家标准 GB/T 33661-2017：

1. 冬至落在十一月。
2. 从一个含冬至的月到下一个含冬至的月（不含）之间若有 13 个月，其中第一个没有中气（见下文）的月就是闰月。

2023 年的闰月是闰二月，从 3 月 22 日到 4 月 19 日。3 月 21 日的春分落在平二月的最后一天，下一个中气谷雨在 4 月 20 日，已在三月。

| 你想要 | 用 |
|---|---|
| 某年的闰月（如果有） | `leap_month(year)`、`has_leap_month(year)` |
| 一个日期是否在闰月 | `LunarDate::is_leap_month` |
| 闰月的天数 | `lunar_month_days(year, month, true)` |
| 拒绝该年没有的闰月标志 | `validate_lunar_date` |

该年没有这个闰月时，`lunar_to_solar` 会忽略标志；`validate_lunar_date` 则把它当作错误。

## 日本与韩国

日本旧历（旧暦）和现代韩历规则相同，但按 UTC+9 计日，比中国早一小时。中国 23:00 到午夜之间的朔，在那里已是第二天，这个月就晚一天开始：2027 年春节是 2 月 6 日，韩国的설날和日本的旧正月则是 2 月 7 日。闰月也可能因此不同：2017 年中国是闰六月，按 UTC+9 是闰五月。

本页其余内容都是中国农历。要用另一部历法，在农历 1912 至 2100 年内可调用 `solar_to_lunar_utc9`、`lunar_to_solar_utc9`、`leap_month_utc9` 和 `lunar_month_days_utc9`。`validate_lunar_date` 和 `normalize_lunar_date` 只按中国农历检查。

日本旧历已经废止，没有公共机构再作裁定。按其传统规则定不出 2033 年闰哪个月，国立天文台[列出三种解法](https://eco.mtk.nao.ac.jp/koyomi/wiki/C2C0B1A2C2C0CDDBCEF12F2033C7AFCCE4C2EA.html)。lunar-lite 取第一种，即闰十一月，与中国和韩国相同。

## 二十四节气

节气把太阳的运行路径分成 24 段，每段约 15 天，与四季对应。它们按节和中气交替出现：节（*jie*）开启一个节气月，中气（*zhongqi*）是月中的大节气。闰月只看中气，冬至是十一月的中气。

| 节气月 | 节 | 中气 |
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

`SolarTerm` 包含全部 24 个，按它们在公历年里出现的顺序排列（`SolarTerm::ALL`，从小寒开始），`is_jie()` 区分节与中气。`solar_term_datetime(year, term)` 返回精确到秒的交节时刻，用北京时间（UTC+8）；`solar_term_on(date)` 返回当天开始的节气，`current_solar_term(date)` 返回当天正在生效的节气。这三个函数需要默认开启的 `astronomical` 特性。

## 干支纪年与六十甲子

十天干（甲乙丙丁戊己庚辛壬癸）和十二地支（子丑寅卯辰巳午未申酉戌亥）依次相配：甲子、乙丑、丙寅，以此类推。只有天干与地支序号同为奇数或同为偶数的组合才会出现，所以一个周期是 60 步（六十甲子）而不是 120 步，60 年后回到甲子。同一个周期也用来纪日，十二地支还对应十二生肖。

lunar-lite 以 1984 年为甲子，所以 2024 年是甲辰。

- `StemBranch` 表示一个合法的干支；`StemBranch::try_new` 会拒绝不匹配的组合，`from_cycle_index` 接受 `0..60`。
- `lunar_year_stem_branch(lunar_year)`、`lunar_year_stem` 和 `lunar_year_branch` 给出农历年的干支。它们按农历年算，所以在春节换年；四柱的年柱则在立春换年（见下文）。

## 时辰

一天分为十二个两小时的时辰，各以一个地支命名。子时跨过午夜，所以 lunar-lite 把它分成两半，时辰序号为 `0..=12`：`time_index(hour, minute)` 返回序号。

| 序号 | 时辰 | 钟点 |
|---|---|---|
| 0 | 子（早子时） | 00:00–00:59 |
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
| 12 | 子（晚子时） | 23:00–23:59 |

`time_index_to_branch` 给出地支（0 和 12 都是子），`is_early_zi` 和 `is_late_zi` 区分两半子时。钟点按原样使用：lunar-lite 不做经度或真太阳时的修正。

## 四柱

四柱（也叫八字）是某一时刻的年、月、日、时辰的干支。`four_pillars_from_solar_date(date, time_index)` 返回 `FourPillars`，含 `yearly`、`monthly`、`daily` 和 `hourly`。

- **年柱：** 在立春换年，不是春节。lunar-lite 比较的是立春的日期，不是时刻：2024 年 2 月 4 日立春在 16:27，但这一整天都已是甲辰年。
- **月柱：** 在每个节换月，精确到秒，与农历月无关。钟点由时辰推出（丑时取 01:30），所以 2024 年 2 月 4 日的月柱在丑时是乙丑，在亥时是丙寅。
- **日柱：** 由儒略日数推出，在六十甲子里循环。晚子时（序号 12）算作次日的日柱，所以 2024 年 12 月 31 日 23:30 和 2025 年 1 月 1 日 00:30 的日柱相同，时柱也相同。
- **时柱：** 地支取自时辰，天干由当天的日干推出。

若想改用春节和农历月来划分，调用 `four_pillars_from_solar_date_with_options`，传入 `YearDivide::Normal` 和 `MonthDivide::Normal`。`li_chun_datetime(year)` 返回立春的精确时刻。

## 1582-10-15 以前的儒略历日期

1582 年 10 月 15 日（启用格里高利历）以前的日期是儒略历日期。1582 年 10 月 5 日到 14 日这十天从未存在，会返回 `InvalidSolarDate` 错误：1582 年 10 月 4 日是九月十八，次日 10 月 15 日是九月十九。

支持的公历年份为 1 至 9999 年。

## 1912 年以前：历史历书

1912 年起历法依上述规则，lunar-lite 对照香港天文台核对。在此之前，正确答案是当时历书所载，而这些历书用各自的表格和规则推算朔日，可能使某月的初一与现代天文推算相差一天。因此，农历 1 至 1911 年 lunar-lite 直接使用历史历书的月表，核对过的每个月，初一都与当时历书相同。几个来源说法不一的月份，沿用它原来的答案。改正朔的年份里，lunar-lite 仍按建寅给月份编号，所以有 259 个月的序号与当时历书不同。[历史历书](accuracy/historical.md)一页逐一列出。
