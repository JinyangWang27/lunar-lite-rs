# 1–1911: the historical calendar

For lunar years 1–1911, lunar-lite answers from a table of the historical calendar ([`historical_years.txt`](https://github.com/JinyangWang27/lunar-lite-rs/blob/main/data/lunar_table/historical_years.txt)), made from the {{ checked }} checked months: every one of them starts on the same day in lunar-lite. Where the sources disagree, lunar-lite keeps the answer of the astronomical model it used before, in version 2.2 (see [Sources](sources.md)).

## Months numbered differently

Some rulers moved the first month of the year (改正朔): 新 (9–23) and 魏 景初 (237–239) started the year a month early, at the 丑 month, and 武周 (690–700) and 唐肃宗 (762) two months early, at the 子 month, so 武周 numbered its months 正月, 腊月, 一月, 二月 and so on. lunar-lite numbers these months as usual, counting from the 寅 month, as Yuk Tung Liu does. The first days are the same.

??? note "The {{ renumbered }} months"

    | First day | Historical month | lunar-lite on that day |
    |---|---|---|
    {{ renumbered_rows }}

## Checked against the official histories

The 本纪 of the official histories often date an event by the first day of a month: 夏五月丁巳朔 means that the first day of the fifth month was a 丁巳 day. These records check the table against the text of the histories themselves. A test checks 4,160 of them from 23 histories, from 汉书 to 清史稿, read from the dataset [chinese-official-histories](https://huggingface.co/datasets/JinyangWang27/chinese-official-histories) (revision `8ef7898`, the parquet version of [26-histories](https://github.com/JinyangWang27/26-histories)) by [`tools/histories-shuo`](https://github.com/JinyangWang27/lunar-lite-rs/blob/main/tools/histories-shuo/generate.py), which CI runs before the test. 3,917 (94.2%) give the same first day as lunar-lite. The other 243 are listed with a reason in [`histories_shuo_exceptions.csv`](https://github.com/JinyangWang27/lunar-lite-rs/blob/main/tests/fixtures/histories_shuo_exceptions.csv), and the test fails if one of them starts to match or if any other record stops matching.

| Why the record differs | Records |
|---|---|
| Another regime's calendar (北魏, 北周, 隋 and others), and sanmiao's table for that regime agrees with the history | 22 |
| 辽 or 金, which issued their own calendars, and sanmiao's table for them doesn't agree either | 33 |
| A month the sources disagree on (see [Sources](sources.md)) | 3 |
| One day off, cause unknown | 35 |
| One character off from the first day (乙/己, 辰/申 and so on): probably an error in the text | 49 |
| The first day of the month before or after: probably the wrong month, in the text or in the parse | 14 |
| The same month of a nearby year: probably a misread year | 31 |
| Other disagreements, probably errors in the text | 56 |

Some records are left out: 412 whose year or month couldn't be read (an era missing from sanmiao's era table, or a gap in the text), 21 in the 改正朔 years or outside lunar years 1–1911, and 179 in runs of records that all fit the same shifted year, which means the year was misread. 新元史 is left out because it was compiled in the 20th century from 元史 and other sources, so its dates are not a separate witness.
