# /// script
# requires-python = ">=3.11"
# ///
"""Builds the accuracy pages (GitHub Pages) from the committed fixtures.

    uv run tools/historical-fixtures/pages.py OUT_DIR

Reads tests/fixtures/, data/lunar_table/corrections.txt and this folder's
data/, and writes OUT_DIR/index.html (English) and OUT_DIR/zh/index.html
(Chinese), in the words of pages_text.py. Needs no network.
"""

import bisect
import os
import sys
from html import escape
from pathlib import Path

from generate import FIXTURES, REGIMES, SITE_DATA, label, parse_date
from pages_text import TEXT

ROOT = FIXTURES.parents[1]
REPO = "https://github.com/JinyangWang27/lunar-lite-rs"

# Lunar years of each period; pages_text.py has their headings and explanations.
# The first period starts at lunar year 0, whose last month begins in 1 CE.
PERIODS = [(0, 618), (619, 1280), (1281, 1644), (1645, 1911)]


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
        years = []  # (year, leap month, New Year or None, month lengths)
        for text in (FIXTURES / "snapshot_lunar_years.txt").read_text().splitlines():
            if not text.startswith("#"):
                f = text.split()
                new_year = None if f[1] == "-" else parse_date(f[1])
                years.append((int(f[0]), int(f[2]), new_year, list(map(int, f[3:]))))
        # A New Year before solar year 1 is recorded as `-`: count back from
        # the next one, so the first weeks of 1 CE have their months.
        next_new_year = None
        for k in reversed(range(len(years))):
            year, leap, new_year, lengths = years[k]
            if new_year is None:
                new_year = next_new_year - sum(lengths)
                years[k] = (year, leap, new_year, lengths)
            next_new_year = new_year
        self.months = []  # (first day, days, (year, month, leap))
        for year, leap, j, lengths in years:
            labels = [(year, m, is_leap) for m in range(1, 13) for is_leap in (False, True)
                      if not is_leap or m == leap]  # fmt: skip
            for v, days in zip(labels, lengths, strict=True):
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
        i = bisect.bisect_right(self.starts, j) - 1
        assert i >= 0, j
        start, days, v = self.months[i]
        assert j < start + days, j
        return label(v, j - start + 1)


def table(head: list[str], body: list[list[str]]) -> str:
    th = "".join(f"<th>{escape(h)}</th>" for h in head)
    tr = "".join(
        "<tr>" + "".join(f"<td>{escape(c)}</td>" for c in r) + "</tr>" for r in body
    )
    # The wrapper scrolls a wide table on its own on narrow screens.
    table = f"<table><thead><tr>{th}</tr></thead><tbody>{tr}</tbody></table>"
    return f'<div class="scroll">{table}</div>'


def details(summary: str, inner: str) -> str:
    return f"<details><summary>{escape(summary)}</summary>{inner}</details>"


def build(t: dict, lite: LunarLite) -> str:
    html = []

    # Historical calendar, 1-1911.
    checked = rows(FIXTURES / "historical_months.csv")
    diffs = []
    path = FIXTURES / "historical_months_differences.txt"
    for text in path.read_text(encoding="utf-8").splitlines():
        if text.startswith("#"):
            continue
        fields, ours = text.split("  lunar-lite: ")
        date, year, month, leap, kind = fields.split(",")
        kind = {
            "early": t["a_day_early"],
            "late": t["a_day_late"],
            "label": t["numbered_differently"],
        }[kind]
        diffs.append(
            (int(year), date, label((int(year), int(month), leap == "1")), ours, kind)
        )
    # Self-check: lunar-lite's answers from the snapshots must match what
    # tests/historical_calendar.rs found on every checked first day.
    found = {d[1]: d[3] for d in diffs}
    for (date, year, month, leap), _ in checked:
        want = found.get(date, label((int(year), int(month), leap == "1")))
        assert lite.on(parse_date(date)) == want, date
    summary, sections = [], []
    kinds = (t["a_day_early"], t["a_day_late"], t["numbered_differently"])
    for (first, last), (heading, why) in zip(PERIODS, t["periods"], strict=True):
        n = sum(1 for (_, y, *_), _ in checked if first <= int(y) <= last)
        mine = [d for d in diffs if first <= d[0] <= last]
        count = {k: sum(1 for d in mine if d[4] == k) for k in kinds}
        summary.append(
            [heading, f"{n:,}", f"{len(mine):,}", *(f"{c:,}" for c in count.values())]
        )
        sections.append(
            f"<h3>{escape(heading)}</h3><p>{escape(why)}</p>"
            + details(t["n_months"].format(n=f"{len(mine):,}"),
                      table(t["diff_head"], [list(d[1:]) for d in mine]))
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
            t["hko_h"],
            f"{len(hko):,}",
            f"{len(hko_diffs)}",
            "",
            "",
            "",
        ]
    )

    html.append(f"""
<h2>{escape(t["summary_h"])}</h2>
<p>{escape(t["summary_p"])}</p>
{table(t["summary_head"], summary)}
<p>{t["rule_html"]}</p>
<p>{t["checked_html"]}</p>

<h2>{escape(t["hko_h"])}</h2>
{table(t["hko_head"], hko_diffs)}
<p>{escape(t["hko_note"])}</p>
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
<h3>{escape(t["corrections_h"])}</h3>
<p>{t["corrections_html"].format(url=f"{REPO}/blob/main/data/lunar_table/corrections.txt")}</p>
{table(t["corrections_head"], corrections)}
""")

    html.append(f"<h2>{escape(t['historical_h'])}</h2>" + "".join(sections))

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
            head = [h.format(name=name) for h in t["regime_head"]]
            title = t["regime_summary"].format(name=name, n=f"{len(mine):,}")
            reg_sections.append(details(title, table(head, body)))
    html.append(f"""
<h2>{escape(t["regimes_h"])}</h2>
<p>{t["regimes_html"]}</p>
{table(t["regimes_head"], reg_rows)}
{"".join(reg_sections)}
""")

    # Where the sources disagree.
    errata = [
        [label((int(y), int(m), leap == "1")), date, c]
        for (date, y, m, leap), c in checked
        if c
    ]
    disputed = []
    for (date, y, m, leap, kind), _ in rows(SITE_DATA / "disputed.csv"):
        v = label((int(y), int(m), leap == "1"))
        ours = lite.on(parse_date(date))
        agrees = t["yes"] if ours == v else t["no"]
        disputed.append([date, v, t["disputed_" + kind], ours, agrees])
    agree = sum(1 for d in disputed if d[4] == t["yes"])
    html.append(f"""
<h2 id="sources">{escape(t["sources_h"])}</h2>
<p>{t["sources_html"]}</p>

<h3>{escape(t["errata_h"])}</h3>
<p>{escape(t["errata_p"])}</p>
{table(t["errata_head"], errata)}

<h3>{escape(t["disputed_h"])}</h3>
<p>{t["disputed_html"].format(n=len(disputed), agree=agree)}</p>
{details(t["n_months"].format(n=len(disputed)), table(t["disputed_head"], disputed))}
""")  # fmt: skip
    return "\n".join(html)


PAGE = """<!DOCTYPE html>
<html lang="{lang}">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>{title}</title>
<link rel="alternate" hreflang="{other_lang}" href="{other_href}">
<style>
body {{ font: 16px/1.6 system-ui, sans-serif; max-width: 62rem; margin: 2rem auto; padding: 0 1rem; color: #1f2328; }}
table {{ border-collapse: collapse; margin: 1rem 0; font-variant-numeric: tabular-nums; }}
th, td {{ border-bottom: 1px solid #d0d7de; padding: .25rem .75rem; text-align: left; }}
tbody tr:nth-child(even) {{ background: #f6f8fa; }}
summary {{ cursor: pointer; font-weight: 600; }}
nav {{ text-align: right; }}
details {{ margin: .5rem 0 1.5rem; }}
.scroll {{ overflow-x: auto; }}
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
<nav><a href="{other_href}" hreflang="{other_lang}" lang="{other_lang}">{other_language}</a></nav>
<h1>{h1}</h1>
<p>{intro}</p>
{body}
<footer>{footer}</footer>
</body>
</html>
"""


# Language -> (output folder, link to the other language's page, link to the
# site root).
PAGES = {"en": ("", "zh/", ""), "zh": ("zh", "../", "../")}


def main() -> None:
    if len(sys.argv) != 2:
        sys.exit(__doc__)
    commit = os.environ.get("GITHUB_SHA", "main")
    lite = LunarLite()
    # sanmiao's MIT licence asks for its notice to accompany the data.
    root = Path(sys.argv[1])
    root.mkdir(parents=True, exist_ok=True)
    notices = (ROOT / "LICENSE-THIRD-PARTY.md").read_text(encoding="utf-8")
    (root / "LICENSE-THIRD-PARTY.txt").write_text(notices, encoding="utf-8")
    for lang, (folder, other_href, home) in PAGES.items():
        t = TEXT[lang]
        other = next(code for code in PAGES if code != lang)
        page = PAGE.format(
            lang=t["lang"],
            title=escape(t["title"]),
            other_lang=TEXT[other]["lang"],
            other_href=other_href,
            other_language=escape(t["other_language"]),
            h1=escape(t["h1"]),
            intro=t["intro_html"].format(repo=REPO),
            body=build(t, lite),
            footer=t["footer_html"].format(
                repo=REPO,
                commit=commit,
                commit_short=commit[:7],
                licenses=f"{home}LICENSE-THIRD-PARTY.txt",
            ),
        )
        out = root / folder
        out.mkdir(parents=True, exist_ok=True)
        (out / "index.html").write_text(page, encoding="utf-8")


if __name__ == "__main__":
    main()
