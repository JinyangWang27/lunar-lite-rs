"""Parses Hong Kong Observatory Gregorian-Lunar conversion tables into a CSV.

Usage: python3 -I scripts/hko_parse.py <dir with T<year>e.txt files> <out.csv>

The tables (https://www.hko.gov.hk/en/gts/time/conversion.htm, one file per year,
1901-2100) list every Gregorian day with the lunar day number, and the month name
("8th Lunar Month") on the first day of each lunar month. A leap month repeats the
previous month's number. Days before the first month marker of 1901 are skipped,
because their lunar month cannot be known from the files alone.
Output columns: solar (YYYY-MM-DD), lunar_year, lunar_month, lunar_day, leap (0/1).
"""

import re
import sys
from datetime import date, timedelta
from pathlib import Path

LINE = re.compile(r"^(\d{4})/(\d{1,2})/(\d{1,2})\s+(?:(\d{1,2})(?:st|nd|rd|th) Lunar Month|(\d{1,2}))\s", re.IGNORECASE)


def check_complete(rows: list[str]) -> None:
    """Refuses to write a partial reference: the days must run without gaps
    from the first parsed 1901 date to 2100-12-31, and the lunar day must
    advance by one or restart at 1."""
    dates = [date.fromisoformat(r.split(",")[0]) for r in rows]
    if not dates or dates[0].year != 1901 or dates[-1] != date(2100, 12, 31):
        raise SystemExit(f"incomplete HKO data: {dates[:1]}..{dates[-1:]}")
    for i in range(1, len(rows)):
        ra, rb = rows[i - 1], rows[i]
        a, b = date.fromisoformat(ra.split(",")[0]), date.fromisoformat(rb.split(",")[0])
        if b - a != timedelta(days=1):
            raise SystemExit(f"gap in HKO data between {a} and {b}")
        day_a, day_b = int(ra.split(",")[3]), int(rb.split(",")[3])
        if day_b != 1 and day_b != day_a + 1:
            raise SystemExit(f"lunar day does not advance at {b}: {ra} -> {rb}")


def main(src: Path, out: Path) -> None:
    rows: list[str] = []
    lunar_year: int | None = None
    month: int | None = None
    leap = False
    for year in range(1901, 2101):
        text = (src / f"T{year}e.txt").read_bytes().decode("latin-1")
        for line in text.splitlines():
            m = LINE.match(line.strip())
            if not m:
                continue
            y, mo, d, month_start, day = m.groups()
            if month_start:
                new_month = int(month_start)
                leap = month is not None and new_month == month
                if new_month == 1 and not leap:
                    lunar_year = int(y)
                elif lunar_year is None:
                    lunar_year = int(y) - 1 if new_month > 6 else int(y)
                month = new_month
                lunar_day = 1
            else:
                lunar_day = int(day)
            if month is None or lunar_year is None:
                continue
            rows.append(f"{int(y):04}-{int(mo):02}-{int(d):02},{lunar_year},{month},{lunar_day},{int(leap)}")
    check_complete(rows)
    out.write_text("solar,lunar_year,lunar_month,lunar_day,leap\n" + "\n".join(rows) + "\n")
    print(f"{len(rows)} days, {rows[0].split(',')[0]}..{rows[-1].split(',')[0]}")


if __name__ == "__main__":
    main(Path(sys.argv[1]), Path(sys.argv[2]))
