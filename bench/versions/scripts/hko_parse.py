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
from pathlib import Path

LINE = re.compile(r"^(\d{4})/(\d{1,2})/(\d{1,2})\s+(?:(\d{1,2})(?:st|nd|rd|th) Lunar Month|(\d{1,2}))\s", re.IGNORECASE)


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
    out.write_text("solar,lunar_year,lunar_month,lunar_day,leap\n" + "\n".join(rows) + "\n")
    print(f"{len(rows)} days, {rows[0].split(',')[0]}..{rows[-1].split(',')[0]}")


if __name__ == "__main__":
    main(Path(sys.argv[1]), Path(sys.argv[2]))
