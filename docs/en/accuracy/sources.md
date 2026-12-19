# Sources

The historical months come from [sanmiao](https://github.com/PotatoSinology/sanmiao) (MIT, © 2025 Daniel Patrick Morgan), kept only where [Yuk Tung Liu's Chinese calendar](https://ytliu0.github.io/ChineseCalendar/) has the same first day and the same month number. In the years when the calendar changed which month starts the year (新 9–23, 景初 237–239, 武周 690–700 and 762), Liu numbers the months from the usual first month, so there only the first day is compared. For 1–1644 both derive from 张培瑜's 《三千五百年历日天象》; Liu applies about 40 published errata to it. Liu's data is GPL-3.0, so none of it is copied here.

## Errata

sanmiao still has these errors of 张培瑜's tables; the checked months use the corrected date.

| Lunar month | First day | Source |
|---|---|---|
{{ errata_rows }}

## Months the sources disagree on

In {{ disputed }} months sanmiao and Liu disagree, on the first day or on the month's number, so they are not checked. lunar-lite agrees with sanmiao in {{ disputed_agree }} of them. Both kinds are reported to sanmiao in [issue #4](https://github.com/PotatoSinology/sanmiao/issues/4); lunar-lite keeps the answer its astronomical model gave (version 2.2) until one side is shown to be right.

In {{ resolved }} of these months other evidence settles the first day, and lunar-lite follows it. The model started each of them a day early. They are corrected one by one, not by a rule:

| Lunar month | First day | Evidence |
|---|---|---|
{{ resolved_rows }}

The evidence is weaker for three of them, whose first day was not found in the official histories. For 809/闰3 and 1033/12 it is indirect: the histories contradict sanmiao on months near them, and Academia Sinica's converter agrees with Liu. For 1233/5 it is only that sanmiao and Liu have the same first day.

With these corrections, every month of lunar years 1–1911 has the same first day and number as in Liu's tables (commit [`2900a97`](https://github.com/ytliu0/ChineseCalendar/tree/2900a9782910b15532440c293e748c7ba10e21cb)). This is not an independent check: his tables were used to choose the checked months, and before 1645 both go back to 张培瑜. The disputed months here come from the version 2.2 model and the evidence above, not from his data.

??? note "The {{ disputed }} months"

    | First day (sanmiao) | Lunar month (sanmiao) | Disagreement | lunar-lite on that day | lunar-lite agrees with sanmiao |
    |---|---|---|---|---|
    {{ disputed_rows }}
