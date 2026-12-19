# 资料来源

历史月份取自 [sanmiao](https://github.com/PotatoSinology/sanmiao)（MIT 许可，© 2025 Daniel Patrick Morgan），仅保留初一与月序都与[廖育栋的中国历法网站](https://ytliu0.github.io/ChineseCalendar/)相同的月份。改正朔的年份（新 9–23、景初 237–239、武周 690–700 及 762 年），廖育栋按建寅重新编排月序，故只比初一。1–1644 年两者都源自张培瑜《三千五百年历日天象》；廖育栋据已公开的约 40 处勘误作了订正。廖育栋的数据采用 GPL-3.0 许可，因此这里没有复制其中任何内容。

## 勘误

sanmiao 仍保留张培瑜表中的这些错误；核对时采用的是更正后的日期。

| 农历月 | 初一 | 出处 |
|---|---|---|
{{ errata_rows }}

## 各来源有分歧的月份

有 {{ disputed }} 个月 sanmiao 与廖育栋的初一或月序不同，故未核对。其中 {{ disputed_agree }} 个月 lunar-lite 与 sanmiao 一致。两类分歧都已在 [issue #4](https://github.com/PotatoSinology/sanmiao/issues/4) 中报告给 sanmiao；在证明某一方正确之前，lunar-lite 保持 2.2 版天文模型的结果。

其中 {{ resolved }} 个月另有证据可以定下初一，lunar-lite 已照此改正；天文模型把它们都算早了一天。这些是逐月改正的，没有套用规则：

| 农历月 | 初一 | 依据（Liu 即廖育栋） |
|---|---|---|
{{ resolved_rows }}

其中 3 个月的证据较弱，正史中没有找到当月初一的记录。809 年闰三月和 1033 年十二月是间接证据：正史对邻近月份的记录与 sanmiao 不合，中研院的历日转换结果与廖育栋一致。1233 年五月的依据只是 sanmiao 与廖育栋的初一相同。

改正之后，农历 1–1911 年每个月的初一和月序都与廖育栋的历表（commit [`2900a97`](https://github.com/ytliu0/ChineseCalendar/tree/2900a9782910b15532440c293e748c7ba10e21cb)）相同。这不是独立的验证：核对用的月份是拿他的历表筛选的，1644 年以前两者又都源自张培瑜的历表。这里有分歧的月份取自 2.2 版天文模型和上面列出的依据，并非取自他的数据。

??? note "这 {{ disputed }} 个月"

    | 初一（sanmiao） | 农历月（sanmiao） | 分歧 | lunar-lite 当日 | lunar-lite 是否与 sanmiao 一致 |
    |---|---|---|---|---|
    {{ disputed_rows }}
