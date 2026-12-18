# /// script
# requires-python = ">=3.11"
# ///
"""Builds the accuracy pages (GitHub Pages) from the committed fixtures.

    uv run tools/historical-fixtures/site.py OUT_DIR

Reads tests/fixtures/, data/lunar_table/corrections.txt and this folder's
data/, and writes OUT_DIR/index.html. Needs no network.
"""

import bisect
import os
import sys
from html import escape
from pathlib import Path

from generate import FIXTURES, REGIMES, SITE_DATA, label, parse_date

ROOT = FIXTURES.parents[1]
REPO = "https://github.com/JinyangWang27/lunar-lite-rs"

# (first lunar year, last lunar year, heading, what explains most differences)
PERIODS = [
    (1, 618, "1–618: 汉 to 隋", (
        "Most are months numbered differently in years whose calendar moved the "
        "first month (改正朔: 新, 9–23; 魏 景初, 237–239), where lunar-lite keeps "
        "the 建寅 numbering."
    )),
    (619, 1280, "619–1280: 唐 to 宋", (
        "From the 麟德历 (665) until the 授时历 (1281), a month began a day later "
        "when the new moon fell late in the day (进朔). lunar-lite doesn't apply "
        "进朔, which is the likely cause of nearly all the months it starts a day "
        "early; this hasn't been checked month by month. Most months numbered "
        "differently are 武周's 建子 calendar (690–700), 唐肃宗's (761–762), and "
        "year boundaries where lunar-lite's months overlap (659/660, 754/755, "
        "773/774, 1069/1070)."
    )),
    (1281, 1644, "1281–1644: 元 and 明", (
        "The 授时历 and 大统历 computed new moons with their own tables and "
        "rules; where these differ from modern astronomy by a few hours, a month "
        "starts a day apart."
    )),
    (1645, 1911, "1645–1911: 清", (
        "The 时宪历 used apparent time at Beijing and the methods of the "
        "历象考成; lunar-lite uses modern astronomy in UTC+8."
    )),
]  # fmt: skip


def rows(path: Path) -> list[tuple[list[str], str]]:
    """(comma-separated fields, comment) for every data line of a fixture."""
    out = []
    for line in path.read_text(encoding="utf-8").splitlines():
        data, _, comment = line.partition("#")
        if data.strip():
            out.append((data.split()[0].split(","), comment.strip()))
    return out


class LunarLite:
    """lunar-lite's solar-to-lunar answers, from its committed snapshots."""

    def __init__(self) -> None:
        self.months = []  # (first day, days, (year, month, leap))
        for text in (FIXTURES / "snapshot_lunar_years.txt").read_text().splitlines():
            f = text.split()
            if text.startswith("#") or f[1] == "-":
                continue
            year, leap, j = int(f[0]), int(f[2]), parse_date(f[1])
            labels = [(year, m, is_leap) for m in range(1, 13) for is_leap in (False, True)
                      if not is_leap or m == leap]  # fmt: skip
            for v, days in zip(labels, map(int, f[3:]), strict=True):
                self.months.append((j, days, v))
                j += days
        self.months.sort()
        self.starts = [m[0] for m in self.months]
        self.exceptions = {}
        path = FIXTURES / "snapshot_solar_to_lunar_disagreements.txt"
        for text in path.read_text().splitlines():
            if not text.startswith("#"):
                date, year, month, day = text.split()
                v = (int(year), abs(int(month)), int(month) < 0)
                self.exceptions[parse_date(date)] = label(v, int(day))

    def on(self, j: int) -> str:
        """lunar-lite's lunar date for the day j, like `23/闰11/1`."""
        if j in self.exceptions:
            return self.exceptions[j]
        start, days, v = self.months[bisect.bisect_right(self.starts, j) - 1]
        assert j < start + days, j
        return label(v, j - start + 1)


def table(head: list[str], body: list[list[str]]) -> str:
    th = "".join(f"<th>{escape(h)}</th>" for h in head)
    tr = "".join(
        "<tr>" + "".join(f"<td>{escape(c)}</td>" for c in r) + "</tr>" for r in body
    )
    return f"<table><thead><tr>{th}</tr></thead><tbody>{tr}</tbody></table>"


def details(summary: str, inner: str) -> str:
    return f"<details><summary>{escape(summary)}</summary>{inner}</details>"


def build() -> str:
    lite = LunarLite()
    html = []

    # Historical calendar, 1-1911.
    checked = rows(FIXTURES / "historical_months.csv")
    diffs = []
    path = FIXTURES / "historical_months_differences.txt"
    for text in path.read_text(encoding="utf-8").splitlines():
        if text.startswith("#"):
            continue
        fields, ours = text.split("  lunar-lite: ")
        date, year, month, leap = fields.split(",")
        day = int(ours.rsplit("/", 1)[1])
        kind = (
            "numbered differently"
            if day == 1
            else "a day early"
            if day == 2
            else "a day late"
        )
        diffs.append(
            (int(year), date, label((int(year), int(month), leap == "1")), ours, kind)
        )
    summary, sections = [], []
    for first, last, heading, why in PERIODS:
        n = sum(1 for (_, y, *_), _ in checked if first <= int(y) <= last)
        mine = [d for d in diffs if first <= d[0] <= last]
        count = {
            k: sum(1 for d in mine if d[4] == k)
            for k in ("a day early", "a day late", "numbered differently")
        }
        summary.append(
            [heading, f"{n:,}", f"{len(mine):,}", *(f"{c:,}" for c in count.values())]
        )
        sections.append(
            f"<h3>{escape(heading)}</h3><p>{escape(why)}</p>"
            + details(f"The {len(mine):,} months",
                      table(["First day", "Historical month", "lunar-lite on that day", "lunar-lite starts it"],
                            [list(d[1:]) for d in mine]))
        )  # fmt: skip

    # Hong Kong Observatory, 1901-2100.
    hko = rows(FIXTURES / "hko_lunar_months.csv")
    hko_diffs = []
    for (date, year, month, leap), _ in hko:
        want = label((int(year), int(month), leap == "1"))
        got = lite.on(parse_date(date))
        if got != want:
            hko_diffs.append([date, want, got])
    summary.append(
        [
            "1901–2100: Hong Kong Observatory",
            f"{len(hko):,}",
            f"{len(hko_diffs)}",
            "",
            "",
            "",
        ]
    )

    html.append(f"""
<h2>Summary</h2>
<p>lunar-lite's first day of every lunar month, compared with published calendars.</p>
{table(["Period", "Months checked", "Differ", "A day early", "A day late", "Numbered differently"], summary)}
<p>From 1912 on, the calendar follows a rule (GB/T 33661-2017: a month begins on the day of the new
moon at UTC+8, the winter solstice falls in the eleventh month, and the first month without a major
solar term in a 13-month year is the leap month), checked against the
<a href="https://www.hko.gov.hk/en/gts/time/conversion.htm">Hong Kong Observatory's tables</a>.
Before 1912 the right answer is what the calendar of the time said, whatever its astronomy:
lunar-lite is checked against that historical calendar, not against modern astronomy.</p>
<p>Only months that two independent sources agree on are checked; see <a href="#sources">Sources</a>.</p>

<h2>1901–2100: Hong Kong Observatory</h2>
{table(["First day (HKO)", "Lunar month", "lunar-lite on that day"], hko_diffs)}
<p>The 2057 month's new moon falls within seconds of midnight, which lunar-lite's model places on the other side.</p>
""")

    corrections = []
    for text in (
        (ROOT / "data/lunar_table/corrections.txt")
        .read_text(encoding="utf-8")
        .splitlines()
    ):
        data, _, model = text.partition("#")
        if data.strip():
            y, m, leap, day = data.split()
            corrections.append(
                [
                    label((int(y), int(m), leap == "1")).removesuffix("/1"),
                    day,
                    model.strip(),
                ]
            )
    html.append(f"""
<h3>Months lunar-lite corrects</h3>
<p>In these months the astronomical model is a day off the Hong Kong Observatory, and lunar-lite
follows the Observatory (<a href="{REPO}/blob/main/data/lunar_table/corrections.txt">corrections.txt</a>).</p>
{table(["Lunar month", "First day", "The model's first day"], corrections)}
""")

    html.append("<h2>1–1911: the historical calendar</h2>" + "".join(sections))

    # Other regimes.
    regimes = rows(SITE_DATA / "regimes.csv")
    reg_rows, reg_sections = [], []
    for name, stream, first, last in REGIMES:
        mine = [f for f, _ in regimes if f[0] == name]
        starts = sum(1 for f in mine if not f[5].endswith("/1"))
        reg_rows.append(
            [
                name,
                str(stream),
                f"{first}–{last}",
                f"{starts:,}",
                f"{len(mine) - starts:,}",
            ]
        )
        if mine:
            body = [
                [
                    f[1],
                    label((int(f[2]), int(f[3]), f[4] == "1")),
                    f[5],
                    lite.on(parse_date(f[1])),
                ]
                for f in mine
            ]
            reg_sections.append(details(f"{name}: {len(mine):,} months",
                                        table(["First day", f"{name}'s month", "The line on that day",
                                               "lunar-lite on that day"], body)))  # fmt: skip
    html.append(f"""
<h2>Calendars of other regimes</h2>
<p>When China was divided, rival states issued their own calendars, and the same day could be a
different date in each. lunar-lite follows one line: 曹魏, 晋 and the Southern Dynasties until 陈
fell (589), then 隋, 唐, 五代, 宋, 元, 明 and 清. This is sanmiao's <code>cal_stream</code> 1 before
590-06-09 and 3 after. The others, from sanmiao's other streams:</p>
{table(["Regime", "sanmiao stream", "Years", "Months starting on another day", "Months numbered differently"], reg_rows)}
{"".join(reg_sections)}
""")

    # Where the sources disagree.
    errata = [
        [label((int(y), int(m), leap == "1")), date, c]
        for (date, y, m, leap), c in checked
        if c
    ]
    disputed = []
    for (date, y, m, leap), _ in rows(SITE_DATA / "disputed.csv"):
        v = label((int(y), int(m), leap == "1"))
        ours = lite.on(parse_date(date))
        disputed.append([date, v, ours, "yes" if ours == v else "no"])
    agree = sum(1 for d in disputed if d[3] == "yes")
    html.append(f"""
<h2 id="sources">Sources</h2>
<p>The historical months come from <a href="https://github.com/PotatoSinology/sanmiao">sanmiao</a>
(MIT, © 2025 Daniel Patrick Morgan), kept only where
<a href="https://ytliu0.github.io/ChineseCalendar/">Yuk Tung Liu's Chinese calendar</a> has the
same first day. For 1–1644 both derive from 张培瑜's 《三千五百年历日天象》; Liu applies about 40
published errata to it. Liu's data is GPL-3.0, so none of it is copied here.</p>

<h3>Errata</h3>
<p>sanmiao still has these errors of 张培瑜's tables; the checked months use the corrected date.</p>
{table(["Lunar month", "First day", "Source"], errata)}

<h3>Months the sources disagree on</h3>
<p>In {len(disputed)} months sanmiao and Liu have different first days, so they are not checked.
lunar-lite agrees with sanmiao's date in {agree} of them. They are reported to sanmiao in
<a href="https://github.com/PotatoSinology/sanmiao/issues/4">issue #4</a>; lunar-lite keeps its
answer until one side is shown to be right.</p>
{details(f"The {len(disputed)} months", table(["First day (sanmiao)", "Lunar month", "lunar-lite on that day", "lunar-lite agrees"], disputed))}
""")  # fmt: skip
    return "\n".join(html)


PAGE = """<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>lunar-lite: accuracy against published calendars</title>
<style>
body {{ font: 16px/1.6 system-ui, sans-serif; max-width: 62rem; margin: 2rem auto; padding: 0 1rem; color: #1f2328; }}
table {{ border-collapse: collapse; margin: 1rem 0; font-variant-numeric: tabular-nums; }}
th, td {{ border-bottom: 1px solid #d0d7de; padding: .25rem .75rem; text-align: left; }}
tbody tr:nth-child(even) {{ background: #f6f8fa; }}
summary {{ cursor: pointer; font-weight: 600; }}
details {{ margin: .5rem 0 1.5rem; }}
footer {{ margin-top: 3rem; color: #59636e; font-size: .875rem; }}
@media (prefers-color-scheme: dark) {{
  body {{ background: #0d1117; color: #e6edf3; }}
  th, td {{ border-color: #30363d; }}
  tbody tr:nth-child(even) {{ background: #161b22; }}
  a {{ color: #58a6ff; }}
  footer {{ color: #9198a1; }}
}}
</style>
</head>
<body>
<h1>How accurate is lunar-lite?</h1>
<p><a href="{repo}">lunar-lite</a> converts between the Gregorian and Chinese lunar calendars.
This page lists every month where it disagrees with a published calendar, and why.
Dates before 1582-10-15 are in the Julian calendar. Lunar dates are written year/month/day,
with 闰 for a leap month.</p>
{body}
<footer>Generated from <a href="{repo}/tree/{commit}">{commit_short}</a> by
<code>tools/historical-fixtures/site.py</code>.</footer>
</body>
</html>
"""


def main() -> None:
    if len(sys.argv) != 2:
        sys.exit(__doc__)
    out = Path(sys.argv[1])
    out.mkdir(parents=True, exist_ok=True)
    commit = os.environ.get("GITHUB_SHA", "main")
    page = PAGE.format(repo=REPO, body=build(), commit=commit, commit_short=commit[:7])
    (out / "index.html").write_text(page, encoding="utf-8")


if __name__ == "__main__":
    main()
