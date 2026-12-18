# 1–1911：历史历书

农历 1–1911 年，lunar-lite 查的是一张历史历书表（[`historical_years.txt`](https://github.com/JinyangWang27/lunar-lite-rs/blob/main/data/lunar_table/historical_years.txt)），由核对过的 {{ checked }} 个月生成：这些月份在 lunar-lite 里的初一全都相同。各来源有分歧的月份，lunar-lite 沿用 2.2 版天文模型的结果（见[资料来源](sources.md)）。

## 月序不同的月份

有些君主改过岁首（改正朔）：新（9–23）和魏景初（237–239）提前一个月，以建丑之月为正月；武周（690–700）和唐肃宗（762）提前两个月，以建子之月为正月，所以武周的月序是正月、腊月、一月、二月等等。lunar-lite 和廖育栋一样，仍以建寅之月为正月编月序。初一都相同。

??? note "这 {{ renumbered }} 个月"

    | 初一 | 历书月份 | lunar-lite 当日 |
    |---|---|---|
    {{ renumbered_rows }}

## 与正史核对

正史本纪常以朔日记事：「夏五月丁巳朔」即五月初一是丁巳日。这些记载可以直接用史书原文来核对历表。测试核对 23 部正史（汉书至清史稿）本纪中的 4160 条，由 [`tools/histories-shuo`](https://github.com/JinyangWang27/lunar-lite-rs/blob/main/tools/histories-shuo/generate.py) 从 Hugging Face 数据集 [chinese-official-histories](https://huggingface.co/datasets/JinyangWang27/chinese-official-histories)（revision `8ef7898`，即 [26-histories](https://github.com/JinyangWang27/26-histories) 的 parquet 版）的正文中抽取，CI 在跑测试前现场生成。3917 条（94.2%）与 lunar-lite 的初一干支相同。其余 243 条连同原因列在 [`histories_shuo_exceptions.csv`](https://github.com/JinyangWang27/lunar-lite-rs/blob/main/tests/fixtures/histories_shuo_exceptions.csv) 里；例外表里的某条变得相合，或者其他任何一条不再相合，测试都会失败。

| 不合的原因 | 条数 |
|---|---|
| 其他政权的历法（北魏、北周、隋等），sanmiao 的该政权历表与史书相合 | 22 |
| 辽、金自行颁历，sanmiao 的辽金历表也与此条不合 | 33 |
| 各来源有分歧的月份（见[资料来源](sources.md)） | 3 |
| 差一日，原因未明 | 35 |
| 与该月朔日只差一字（乙/己、辰/申等），疑史文讹误 | 49 |
| 是相邻月份的朔日：史文或解析错了月份 | 14 |
| 是相邻年份同月的朔日：疑纪年读错 | 31 |
| 其他不合，疑史文讹误 | 56 |

未收的记载：412 条读不出年或月（年号不在 sanmiao 的年号表里，或正文有缺字），21 条在改正朔的年份或农历 1–1911 年之外，179 条属于整串都差同样年数的记载，说明年份读错了。新元史没有收：它是 20 世纪据元史等书重修的，日期不是独立的史源。
