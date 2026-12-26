# /// script
# requires-python = ">=3.11"
# dependencies = ["korean-lunar-calendar==0.4.0"]
# ///
"""Regenerates tests/fixtures/kasi_lunar_months.csv.

    uv run tools/utc9-fixtures/generate.py

Writes the first day of every lunar month from 1912 to the end of the data in
the MIT-licensed package korean-lunar-calendar, which follows the Korea
Astronomy and Space Science Institute (KASI). KASI's own service needs an API
key: https://www.data.go.kr/data/15012679/openapi.do

tests/fixtures/naoj_new_moons.csv is transcribed by hand; its header says from
where.
"""

import datetime
from pathlib import Path

from korean_lunar_calendar import KoreanLunarCalendar

OUT = Path(__file__).resolve().parents[2] / "tests" / "fixtures" / "kasi_lunar_months.csv"

HEADER = """\
# First days of lunar months in the Korean calendar, 1912-2050, from the Python
# package korean-lunar-calendar 0.4.0 (MIT, (c) 2018-2026 Jinil Lee,
# https://pypi.org/project/korean-lunar-calendar/), which follows the Korea
# Astronomy and Space Science Institute (KASI).
# Regenerate with tools/utc9-fixtures/generate.py.
#
# first_day,lunar_year,month,leap
"""


def main() -> None:
    calendar = KoreanLunarCalendar()
    day = datetime.date(1912, 2, 18)
    rows = []
    while calendar.setSolarDate(day.year, day.month, day.day):
        if calendar.lunarDay == 1:
            rows.append(f"{day},{calendar.lunarYear},{calendar.lunarMonth},{int(calendar.isIntercalation)}\n")
        day += datetime.timedelta(days=1)
    OUT.write_text(HEADER + "".join(rows), encoding="utf-8")
    print(f"{len(rows)} months to {day - datetime.timedelta(days=1)}")


if __name__ == "__main__":
    main()
