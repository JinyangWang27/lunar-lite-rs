# How accurate is lunar-lite?

[lunar-lite](https://github.com/JinyangWang27/lunar-lite-rs) converts between the Gregorian and Chinese lunar calendars. This section lists every month where it disagrees with a published calendar, and why. Dates before 1582-10-15 are in the Julian calendar. Lunar dates are written year/month/day, with 闰 for a leap month.

## Summary

lunar-lite's first day of every lunar month, compared with published calendars.

| Period | Months checked | Start on another day | Numbered differently |
|---|---|---|---|
| 1–618: 汉 to 隋 | {{ checked:0-618 }} | 0 | {{ renumbered:0-618 }} |
| 619–1280: 唐 to 宋 | {{ checked:619-1280 }} | 0 | {{ renumbered:619-1280 }} |
| 1281–1644: 元 and 明 | {{ checked:1281-1644 }} | 0 | {{ renumbered:1281-1644 }} |
| 1645–1911: 清 | {{ checked:1645-1911 }} | 0 | {{ renumbered:1645-1911 }} |
| 1901–2100: Hong Kong Observatory | {{ hko_checked }} | {{ hko_differ }} | 0 |

From 1912 on, the calendar follows a rule (GB/T 33661-2017: a month begins on the day of the new moon at UTC+8, the winter solstice falls in the eleventh month, and when there are 13 months from one winter-solstice month up to (not including) the next, the first of them without a major solar term is the leap month), checked against the [Hong Kong Observatory's tables](https://www.hko.gov.hk/en/gts/time/conversion.htm). Before 1912 the right answer is what the calendar of the time said, whatever its astronomy: for lunar years 1–1911 lunar-lite's table is that historical calendar, not modern astronomy, and it is checked month by month.

Only months where two datasets have the same first day and the same month number are checked; in years when the calendar changed which month starts the year, only the first day. Before 1645 both derive from the same published tables, so they can share an error; the known errata are corrected. See [Sources](sources.md).
