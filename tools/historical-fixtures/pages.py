# /// script
# requires-python = ">=3.11"
# dependencies = ["zensical==0.1.7"]
# ///
"""Builds the accuracy pages (GitHub Pages) from the committed fixtures.

    uv run tools/historical-fixtures/pages.py OUT_DIR

Reads tests/fixtures/, data/lunar_table/corrections.txt and this folder's
data/, writes Markdown pages in the words of pages_text.py, and builds them
with Zensical: English in OUT_DIR, Chinese in OUT_DIR/zh. Needs no network
once uv has installed Zensical.
"""

import bisect
import json
import os
import shutil
import subprocess
import sys
import tempfile
from html import escape
from pathlib import Path

from generate import FIXTURES, REGIMES, SITE_DATA, label, parse_date
from pages_text import TEXT

ROOT = FIXTURES.parents[1]
REPO = "https://github.com/JinyangWang27/lunar-lite-rs"
SITE = "https://jinyangwang27.github.io/lunar-lite-rs/"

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


def cell(text: str) -> str:
    return escape(text).replace("|", "&#124;")


def table(head: list[str], body: list[list[str]], indent: str = "") -> str:
    lines = ["| " + " | ".join(cell(h) for h in head) + " |"]
    lines.append("|" + "---|" * len(head))
    lines += ["| " + " | ".join(cell(c) for c in r) + " |" for r in body]
    return "\n".join(indent + line for line in lines) + "\n"


def details(summary: str, head: list[str], body: list[list[str]]) -> str:
    """A collapsed block (pymdownx.details) holding a table."""
    return f'??? note "{cell(summary)}"\n\n' + table(head, body, indent="    ")


def build(t: dict, lite: LunarLite) -> dict[str, str]:
    """Markdown of each page, by file name, in the order of the navigation."""
    pages = {}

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
            f"## {heading}\n\n{cell(why)}\n\n"
            + details(t["n_months"].format(n=f"{len(mine):,}"), t["diff_head"],
                      [list(d[1:]) for d in mine])
        )  # fmt: skip

    # Hong Kong Observatory, 1901-2100.
    hko = rows(FIXTURES / "hko_lunar_months.csv")
    hko_diffs = []
    for (date, year, month, leap), _ in hko:
        want = label((int(year), int(month), leap == "1"))
        got = lite.on(parse_date(date))
        if got != want:
            hko_diffs.append([date, want, got])
    summary.append([t["hko_h"], f"{len(hko):,}", f"{len(hko_diffs)}", "", "", ""])

    pages["index.md"] = f"""# {t["h1"]}

{t["intro_html"].format(repo=REPO)}

## {t["summary_h"]}

{cell(t["summary_p"])}

{table(t["summary_head"], summary)}
{t["rule_html"]}

{t["checked_html"]}
"""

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
    url = f"{REPO}/blob/main/data/lunar_table/corrections.txt"
    pages["hko.md"] = f"""# {t["hko_h"]}

{table(t["hko_head"], hko_diffs)}
{cell(t["hko_note"])}

## {t["corrections_h"]}

{t["corrections_html"].format(url=url)}

{table(t["corrections_head"], corrections)}"""

    pages["historical.md"] = f"# {t['historical_h']}\n\n" + "\n".join(sections)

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
            reg_sections.append(details(title, head, body))
    pages["regimes.md"] = f"""# {t["regimes_h"]}

{t["regimes_html"]}

{table(t["regimes_head"], reg_rows)}
""" + "\n".join(reg_sections)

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
    pages["sources.md"] = f"""# {t["sources_h"]}

{t["sources_html"]}

## {t["errata_h"]}

{cell(t["errata_p"])}

{table(t["errata_head"], errata)}
## {t["disputed_h"]}

{t["disputed_html"].format(n=len(disputed), agree=agree)}

{details(t["n_months"].format(n=len(disputed)), t["disputed_head"], disputed)}"""
    return pages


# Language -> folder under OUT_DIR.
SITES = {"en": "", "zh": "zh"}


def q(value: str) -> str:
    """A TOML string: JSON strings are valid TOML basic strings."""
    return json.dumps(value, ensure_ascii=False)


def config(t: dict, nav: list[tuple[str, str]], footer: str) -> str:
    """zensical.toml for one language."""
    lang = t["lang"].split("-")[0]
    alternates = "".join(
        f"\n[[project.extra.alternate]]\nname = {q(TEXT[code]['language_name'])}\n"
        f"link = {q(SITE + folder + ('/' if folder else ''))}\nlang = {q(code)}\n"
        for code, folder in SITES.items()
    )
    return f"""[project]
site_name = {q(t["site_name"])}
site_url = {q(SITE + SITES[lang] + ("/" if SITES[lang] else ""))}
repo_url = {q(REPO)}
docs_dir = "docs"
site_dir = "site"
copyright = {q(footer)}
nav = [{", ".join("{ " + q(title) + " = " + q(file) + " }" for title, file in nav)}]

[project.theme]
language = {q(lang)}
features = ["navigation.footer", "navigation.top", "navigation.tracking", "search.highlight", "toc.follow"]

[[project.theme.palette]]
media = "(prefers-color-scheme: light)"
scheme = "default"
toggle.icon = "lucide/sun"
toggle.name = {q(t["dark_mode"])}

[[project.theme.palette]]
media = "(prefers-color-scheme: dark)"
scheme = "slate"
toggle.icon = "lucide/moon"
toggle.name = {q(t["light_mode"])}
{alternates}
[project.markdown_extensions]
admonition = {{}}
attr_list = {{}}
md_in_html = {{}}
tables = {{}}
toc.permalink = true
pymdownx.details = {{}}
"""


def main() -> None:
    if len(sys.argv) != 2:
        sys.exit(__doc__)
    out = Path(sys.argv[1]).resolve()
    commit = os.environ.get("GITHUB_SHA", "main")
    lite = LunarLite()
    with tempfile.TemporaryDirectory() as work:
        for lang, folder in SITES.items():
            t = TEXT[lang]
            pages = build(t, lite)
            docs = Path(work) / lang / "docs"
            docs.mkdir(parents=True)
            for name, text in pages.items():
                (docs / name).write_text(text, encoding="utf-8")
            nav = list(zip(t["nav"], pages, strict=True))
            footer = t["footer_html"].format(
                repo=REPO,
                commit=commit,
                commit_short=commit[:7],
                licenses=f"{SITE}LICENSE-THIRD-PARTY.txt",
            )
            cfg = Path(work) / lang / "zensical.toml"
            cfg.write_text(config(t, nav, footer), encoding="utf-8")
            build_cmd = [sys.executable, "-m", "zensical", "build", "--strict"]
            subprocess.run([*build_cmd, "-f", str(cfg)], check=True)
            # Zensical builds inside its project; copy the site into place.
            site = Path(work) / lang / "site"
            shutil.copytree(site, out / folder, dirs_exist_ok=True)
    # sanmiao's MIT licence asks for its notice to accompany the data.
    notices = (ROOT / "LICENSE-THIRD-PARTY.md").read_text(encoding="utf-8")
    (out / "LICENSE-THIRD-PARTY.txt").write_text(notices, encoding="utf-8")


if __name__ == "__main__":
    main()
