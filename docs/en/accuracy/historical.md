# 1–1911: the historical calendar

For lunar years 1–1911, lunar-lite answers from a table of the historical calendar ([`historical_years.txt`](https://github.com/JinyangWang27/lunar-lite-rs/blob/main/data/lunar_table/historical_years.txt)), made from the {{ checked }} checked months: every one of them starts on the same day in lunar-lite. Where the sources disagree, lunar-lite keeps the answer of the astronomical model it used before, in version 2.2 (see [Sources](sources.md)).

## Months numbered differently

Some rulers moved the first month of the year (改正朔): 新 (9–23) and 魏 景初 (237–239) started the year a month early, at the 丑 month, and 武周 (690–700) and 唐肃宗 (762) two months early, at the 子 month, so 武周 numbered its months 正月, 腊月, 一月, 二月 and so on. lunar-lite numbers these months as usual, counting from the 寅 month, as Yuk Tung Liu does. The first days are the same.

??? note "The {{ renumbered }} months"

    | First day | Historical month | lunar-lite on that day |
    |---|---|---|
    {{ renumbered_rows }}
