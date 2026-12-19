# /// script
# requires-python = ">=3.11"
# ///
"""Regenerates the published-calendar test fixtures in tests/fixtures/.

    uv run tools/historical-fixtures/generate.py CACHE_DIR

Downloads into CACHE_DIR (reused on later runs) and writes:

- hko_solar_terms.csv and hko_lunar_months.csv, from the Hong Kong
  Observatory's Gregorian-Lunar Calendar Conversion Tables, 1901-2100.
- historical_months.csv: the first day of every lunar month from 1 CE to 1911,
  from sanmiao's lunar table, keeping only the months that Yuk Tung Liu's
  ChineseCalendar agrees with (first day and number), plus eight months
  corrected from published errata (see ERRATA).
- data/regimes.csv and data/disputed.csv, next to this script, for the
  accuracy pages that pages.py builds.

Liu's data is GPL-3.0, so none of it is written out: it only decides which of
sanmiao's months are kept. The output is deterministic.

Last, it checks that lunar-lite's table for lunar years 1-1911, which table.py
makes from these files, has the same months as Liu's, as the accuracy pages say.
"""

import bisect
import csv
import json
import re
import sys
import urllib.request
from pathlib import Path

FIXTURES = Path(__file__).resolve().parents[2] / "tests" / "fixtures"
SITE_DATA = Path(__file__).resolve().parent / "data"
TABLE = FIXTURES.parents[1] / "data" / "lunar_table" / "historical_years.txt"

HKO_URL = "https://www.hko.gov.hk/en/gts/time/calendar/text/files/T{year}e.txt"
SANMIAO_COMMIT = "656db162fb5766793cb518a1dfacf5524970b171"
SANMIAO_URL = f"https://raw.githubusercontent.com/PotatoSinology/sanmiao/{SANMIAO_COMMIT}/src/sanmiao/data/lunar_table_dump.csv"
LIU_COMMIT = "2900a9782910b15532440c293e748c7ba10e21cb"
LIU_URL = f"https://raw.githubusercontent.com/ytliu0/ChineseCalendar/{LIU_COMMIT}/src/calendarData.js"

# HKO's English names, in lunar_lite::SolarTerm index order (0 = 小寒).
TERMS = [
    "Moderate Cold", "Severe Cold", "Spring Commences", "Spring Showers",
    "Insects Waken", "Vernal Equinox", "Bright & Clear", "Corn Rain",
    "Summer Commences", "Corn Forms", "Corn on Ear", "Summer Solstice",
    "Moderate Heat", "Great Heat", "Autumn Commences", "End of Heat",
    "White Dew", "Autumnal Equinox", "Cold Dew", "Frost",
    "Winter Commences", "Light Snow", "Heavy Snow", "Winter Solstice",
]  # fmt: skip

# Months where sanmiao keeps an error of Zhang Peiyu's 《三千五百年历日天象》.
# (lunar year, month, leap) -> (first day, source). All are listed on Liu's
# errata page, https://ytliu0.github.io/ChineseCalendar/3500Calendars_errors_simp.html
ERRATA = {
    (18, 11, False): ("0018-10-29", "Liu's errata: 新天凤五年十月大, 十一月小"),
    (1462, 11, False): ("1462-11-21", "黄一农, 汉学研究 10 (1992) 279-306"),
    (1581, 10, False): (
        "1581-10-27",
        "万历九年大统历, 国家图书馆藏明代大统历日汇编 3:606",
    ),
    (1588, 3, False): (
        "1588-03-27",
        "万历十六年大统历, 国家图书馆藏明代大统历日汇编 4:135",
    ),
    (1588, 4, False): (
        "1588-04-26",
        "万历十六年大统历, 国家图书馆藏明代大统历日汇编 4:139",
    ),
    (1588, 12, False): (
        "1589-01-16",
        "万历十六年大统历, 国家图书馆藏明代大统历日汇编 4:175",
    ),
    (1600, 1, False): (
        "1600-02-15",
        "万历二十八年大统历, 国家图书馆藏明代大统历日汇编 4:445",
    ),
    (1609, 1, False): (
        "1609-02-05",
        "万历三十七年大统历, 国家图书馆藏明代大统历日汇编 5:67",
    ),
}


def jdn(y: int, m: int, d: int) -> int:
    """Julian Day Number: Julian calendar before 1582-10-15, Gregorian after."""
    a = (14 - m) // 12
    yy, mm = y + 4800 - a, m + 12 * a - 3
    n = d + (153 * mm + 2) // 5 + 365 * yy + yy // 4
    return (
        n - yy // 100 + yy // 400 - 32045 if (y, m, d) >= (1582, 10, 15) else n - 32083
    )


def civil(j: int) -> str:
    """The inverse of jdn(), as YYYY-MM-DD."""
    if j < 2299161:
        c = j + 32082
        b = 0
    else:
        a = j + 32044
        b = (4 * a + 3) // 146097
        c = a - 146097 * b // 4
    d = (4 * c + 3) // 1461
    e = c - 1461 * d // 4
    m = (5 * e + 2) // 153
    return f"{100 * b + d - 4800 + m // 10:04}-{m + 3 - 12 * (m // 10):02}-{e - (153 * m + 2) // 5 + 1:02}"


def parse_date(text: str) -> int:
    return jdn(*map(int, text.split("-")))


assert jdn(2000, 1, 1) == 2451545 and jdn(1582, 10, 4) + 1 == jdn(1582, 10, 15)
assert jdn(-1, 12, 31) + 1 == jdn(0, 1, 1) and jdn(0, 12, 31) + 1 == jdn(1, 1, 1)
assert all(parse_date(civil(j)) == j for j in range(jdn(1, 1, 1), 2500000, 997))


def fetch(url: str, path: Path, encoding: str = "utf-8") -> str:
    if not path.exists():
        req = urllib.request.Request(url, headers={"User-Agent": "fixture-generator"})
        with urllib.request.urlopen(req, timeout=60) as r:
            path.write_bytes(r.read())
    return path.read_text(encoding=encoding)


def hko(cache: Path) -> None:
    terms, months = [], []
    lunar_year, last_month = 1900, None  # 1901 opens in lunar 1900's 11th month
    for year in range(1901, 2101):
        # Titles of some years carry a non-ASCII (Big5) dash; the data is ASCII.
        text = fetch(HKO_URL.format(year=year), cache / f"T{year}e.txt", "latin-1")
        for line in text.splitlines()[2:]:
            # Skip blank lines and footnotes (e.g. on summer time).
            if not re.match(r"\d{4}/", line):
                continue
            fields = re.split(r"\s{2,}", line.strip())
            y, m, d = map(int, fields[0].split("/"))
            assert y == year, line
            if fields[-1] in TERMS:
                terms.append(f"{y},{TERMS.index(fields[-1])},{m},{d}")
            if month := re.fullmatch(
                r"(\d+)(?:st|nd|rd|th) Lunar Month", fields[1], re.IGNORECASE
            ):
                n = int(month.group(1))
                leap = n == last_month
                if n == 1 and not leap:
                    lunar_year += 1
                months.append(f"{y:04}-{m:02}-{d:02},{lunar_year},{n},{int(leap)}")
                last_month = n
            else:
                assert fields[1].isdigit(), line
    assert len(terms) == 200 * 24, len(terms)
    source = (
        "# {what} from the Hong Kong Observatory's Gregorian-Lunar Calendar\n"
        "# Conversion Tables, 1901-2100 (https://www.hko.gov.hk/en/gts/time/conversion.htm,\n"
        "# yearly files T<year>e.txt). Hong Kong Standard Time (UTC+8).\n"
        "# Regenerate with tools/historical-fixtures/generate.py.\n#\n"
    )
    (FIXTURES / "hko_solar_terms.csv").write_text(
        source.format(what="Solar-term dates")
        + "# year,term,month,day  (term: lunar_lite::SolarTerm index, 0 = 小寒 ... 23 = 冬至)\n"
        + "\n".join(terms) + "\n",
        encoding="utf-8",
    )  # fmt: skip
    (FIXTURES / "hko_lunar_months.csv").write_text(
        source.format(what="First days of lunar months")
        + "# first_day,lunar_year,month,leap\n"
        + "\n".join(months) + "\n",
        encoding="utf-8",
    )  # fmt: skip


# Years whose months Liu numbers as 建寅 months although they were numbered
# otherwise at the time (改正朔): 新 (9-23), 魏 景初 (237-239), 武周 (690-700)
# and 唐肃宗 (762). Only first days can be compared there.
LIU_RENUMBERED = {*range(9, 24), *range(237, 240), *range(690, 701), 762}


def liu_months(cache: Path) -> dict[int, set[tuple[int, int, bool]]]:
    """First day -> (lunar year, month, leap) of the months Liu starts on it."""
    text = fetch(LIU_URL, cache / f"calendarData-{LIU_COMMIT[:7]}.js")
    body = text[: text.index("function solarTermMoonPhase_ystart")]
    months: dict[int, set[tuple[int, int, bool]]] = {}
    # [year, 12 month starts as day of year, leap month start, leap month, year length]
    table = re.search(r"return (\[\[.*?\]\]);", body, re.DOTALL)
    assert table, "calendarData.js layout changed"
    for row in json.loads(table.group(1)):
        year = row[0]
        # Lunar year 0's last months fall in 1 CE.
        if 0 <= year <= 1912:
            base = jdn(year - 1, 12, 31)
            for month, offset in enumerate(row[1:13], 1):
                months.setdefault(base + offset, set()).add((year, month, False))
            if row[14]:
                months.setdefault(base + row[13], set()).add((year, row[14], True))
    return months


# Other regimes' calendars, from sanmiao's other Chinese streams:
# (name, cal_stream, first lunar year, last lunar year).
REGIMES = [
    ("吴", 2, 222, 280),
    ("蜀", 3, 221, 263),
    ("北魏、北齐", 2, 386, 577),
    ("西魏、北周", 3, 535, 580),
    # 隋 until the line switches to it in 590.
    ("隋", 3, 581, 590),
    ("辽、金", 1, 907, 1233),
]


def label(v: tuple[int, int, bool], day: int = 1) -> str:
    year, month, leap = v
    return f"{year}/{'闰' if leap else ''}{month}/{day}"


def site_data(
    streams: dict[int, dict[int, tuple[int, int, bool]]],
    line: dict[int, tuple[int, int, bool]],
    disputed: list[int],
    renumbered: list[int],
) -> None:
    """Writes site/data/: the months other regimes start or number differently
    from the line, and the months where sanmiao and Liu disagree."""
    starts = sorted(line)

    def on_line(j: int) -> str:
        start = starts[bisect.bisect_right(starts, j) - 1]
        return label(line[start], j - start + 1)

    rows = ["# regime,first_day,lunar_year,month,leap,line"]
    for name, stream, first, last in REGIMES:
        for j, v in sorted(streams[stream].items()):
            if first <= v[0] <= last and line.get(j) != v:
                rows.append(f"{name},{civil(j)},{v[0]},{v[1]},{int(v[2])},{on_line(j)}")
    head = [
        "# Months that other regimes' calendars start or number differently from",
        "# the one line in tests/fixtures/historical_months.csv, from sanmiao's other",
        "# Chinese streams (MIT, see LICENSE-THIRD-PARTY.md). `line` is the line's",
        "# lunar date on first_day. Regenerate with tools/historical-fixtures/generate.py.",
        "#",
    ]
    SITE_DATA.mkdir(parents=True, exist_ok=True)
    (SITE_DATA / "regimes.csv").write_text(
        "\n".join(head + rows) + "\n", encoding="utf-8"
    )

    kinds = [(j, "first_day") for j in disputed] + [(j, "number") for j in renumbered]
    rows = [
        f"{civil(j)},{line[j][0]},{line[j][1]},{int(line[j][2])},{kind}"
        for j, kind in sorted(kinds)
    ]
    head = [
        "# Months of the line where sanmiao and Yuk Tung Liu's ChineseCalendar disagree,",
        "# so tests/fixtures/historical_months.csv leaves them out. kind is first_day",
        "# (Liu starts no month on sanmiao's first day) or number (Liu numbers the month",
        "# starting that day differently). The month is sanmiao's; Liu's data (GPL-3.0)",
        "# is not copied. Regenerate with tools/historical-fixtures/generate.py.",
        "#",
        "# first_day,lunar_year,month,leap,kind",
    ]
    (SITE_DATA / "disputed.csv").write_text(
        "\n".join(head + rows) + "\n", encoding="utf-8"
    )


def historical(cache: Path) -> None:
    # Cache files are named by commit, so changing a commit downloads afresh.
    dump = cache / f"lunar_table_dump-{SANMIAO_COMMIT[:7]}.csv"
    fetch(SANMIAO_URL, dump)
    streams: dict[int, dict[int, tuple[int, int, bool]]] = {1: {}, 2: {}, 3: {}}
    with open(dump, newline="", encoding="utf-8") as f:
        for r in csv.DictReader(f):
            s = int(r["cal_stream"])
            if s in streams:
                start = int(float(r["nmd_jdn"]) + 0.5)
                streams[s][start] = (
                    int(r["ind_year"]),
                    int(r["month"]),
                    r["intercalary"] == "1",
                )
    # One line: stream 1 (魏, 晋, 南朝) until 陈 falls, then stream 3 (隋 to 清).
    cut = max(j for j in streams[1] if j < jdn(700, 1, 1)) + 1
    line = {j: v for j, v in streams[1].items() if j < cut}
    line |= {j: v for j, v in streams[3].items() if j >= cut}
    liu = liu_months(cache)

    def agrees(j: int, v: tuple[int, int, bool]) -> bool:
        return j in liu and (v in liu[j] or v[0] in LIU_RENUMBERED)

    lo, hi = jdn(1, 1, 1), jdn(1911, 12, 31)
    kept = {j: v for j, v in line.items() if lo <= j <= hi and agrees(j, v)}
    errata_rows, wrong_days = {}, set()
    for (year, month, leap), (day, source) in ERRATA.items():
        wrong = [
            j for j, v in line.items() if v == (year, month, leap) and j not in liu
        ]
        assert len(wrong) == 1, (year, month, wrong)
        right = parse_date(day)
        assert agrees(right, (year, month, leap)), (year, month)
        assert abs(right - wrong[0]) == 1, (year, month)
        kept[right] = (year, month, leap)
        errata_rows[right] = source
        wrong_days.add(wrong[0])
    # Months the two disagree on: the first day, or the month's number.
    disputed = [
        j for j in line if lo <= j <= hi and j not in liu and j not in wrong_days
    ]
    renumbered = [
        j for j in line if lo <= j <= hi and j in liu and not agrees(j, line[j])
    ]
    site_data(streams, line, disputed, renumbered)

    out = [
        "# First days of lunar months, 1 CE to 1911, from sanmiao's lunar table",
        f"# (https://github.com/PotatoSinology/sanmiao, commit {SANMIAO_COMMIT[:7]},",
        "# src/sanmiao/data/lunar_table_dump.csv; MIT, Copyright (c) 2025 Daniel Patrick",
        "# MORGAN, see LICENSE-THIRD-PARTY.md). Regenerate with",
        "# tools/historical-fixtures/generate.py.",
        "#",
        "# One calendar line: cal_stream 1 (曹魏, 晋, 南朝) before 590-06-09, cal_stream 3",
        "# (隋, 唐, 五代, 宋, 元, 明, 清) after. Kept only where Yuk Tung Liu's",
        f"# ChineseCalendar (commit {LIU_COMMIT[:7]}) starts the same month on the same day:",
        f"# {len(disputed)} months where the two have different first days, and",
        f"# {len(renumbered)} where they number the month differently, are left out. Eight",
        "# months carry an erratum of Zhang Peiyu's tables that sanmiao still has; they",
        "# use the corrected date, with the source in a comment.",
        "#",
        "# Dates use the Julian calendar before 1582-10-15. Month numbers are as",
        "# historically labelled. In the 改正朔 years (9-23, 237-239, 690-700, 762) Liu",
        "# numbers months as 建寅 months, so there only the first day is checked.",
        "#",
        "# first_day,lunar_year,month,leap",
    ]
    for j in sorted(kept):
        year, month, leap = kept[j]
        row = f"{civil(j)},{year},{month},{int(leap)}"
        out.append(f"{row}  # {errata_rows[j]}" if j in errata_rows else row)
    (FIXTURES / "historical_months.csv").write_text(
        "\n".join(out) + "\n", encoding="utf-8"
    )


def check_table(cache: Path, table: Path = TABLE) -> None:
    """Fails unless every month of lunar-lite's table for lunar years 1-1911 has
    the first day and the number it has in Liu's."""
    theirs = {v: j for j, labels in liu_months(cache).items() for v in labels}
    count, differ = 0, []
    for line in table.read_text(encoding="utf-8").splitlines():
        if line.startswith("#"):
            continue
        year_text, new_year, leap_text, *lengths = line.split()
        year, leap = int(year_text), int(leap_text)
        j = parse_date(f"{year_text}-{new_year}")
        labels = [(year, m, is_leap) for m in range(1, 13) for is_leap in (False, True)
                  if not is_leap or m == leap]  # fmt: skip
        for v, days in zip(labels, map(int, lengths), strict=True):
            if theirs.get(v) != j:
                differ.append(f"{label(v)} on {civil(j)}")
            count += 1
            j += days
    if differ:
        sys.exit(
            f"{len(differ)} of {count} months in {table.name} differ from Liu's: "
            f"{', '.join(differ[:20])}\nIf the fixtures changed, run table.py and then "
            "this again. If the difference is meant, update docs/*/accuracy/sources.md."
        )
    print(f"{table.name}: all {count:,} months are the same as Liu's")


def main() -> None:
    if len(sys.argv) != 2:
        sys.exit(__doc__)
    cache = Path(sys.argv[1])
    cache.mkdir(parents=True, exist_ok=True)
    hko(cache)
    historical(cache)
    check_table(cache)


if __name__ == "__main__":
    main()
