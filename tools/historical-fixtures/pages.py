# /// script
# requires-python = ">=3.11"
# dependencies = ["zensical==0.1.7"]
# ///
"""Builds the accuracy pages (GitHub Pages).

    uv run tools/historical-fixtures/pages.py OUT_DIR

The words are in docs/: one Zensical project per language (docs/en.toml and
docs/en/, docs/zh.toml and docs/zh/), sharing docs/stylesheets/. Where a page shows something computed
from the data, it has a placeholder such as `{{ disputed }}`. This script
computes them from tests/fixtures/, data/lunar_table/corrections.txt and this
folder's data/, fills them in a copy of docs/, and builds it with Zensical:
English in OUT_DIR, Chinese in OUT_DIR/zh. Needs no network once uv has
installed Zensical.

A placeholder on a line of its own may hold several lines, such as a table's
rows; they take the placeholder's indentation. Every language must use every
value, and only those.
"""

import bisect
import re
import shutil
import subprocess
import sys
import tempfile
from html import escape
from pathlib import Path

from generate import FIXTURES, REGIMES, SITE_DATA, label, parse_date

ROOT = FIXTURES.parents[1]
DOCS = ROOT / "docs"
LANGUAGES = {"en": "", "zh": "zh"}  # language -> folder under OUT_DIR

# Lunar years of each period, and the key of its placeholders. The first
# period starts at lunar year 0, whose last month begins in 1 CE.
PERIODS = {"0-618": (0, 618), "619-1280": (619, 1280),
           "1281-1644": (1281, 1644), "1645-1911": (1645, 1911)}  # fmt: skip

# The words that appear inside generated table cells.
WORDS = {
    "en": {"early": "a day early", "late": "a day late",
           "label": "numbered differently", "first_day": "first day",
           "number": "month number", "yes": "yes", "no": "no"},
    "zh": {"early": "早一天", "late": "晚一天", "label": "月序不同",
           "first_day": "初一", "number": "月序", "yes": "是", "no": "否"},
}  # fmt: skip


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


def table_rows(body: list[list[str]]) -> str:
    return "\n".join("| " + " | ".join(cell(c) for c in r) + " |" for r in body)


def values(words: dict[str, str], lite: LunarLite) -> dict[str, str]:
    """Every placeholder's value, in one language's words."""
    v = {}

    # Historical calendar, 1-1911.
    checked = rows(FIXTURES / "historical_months.csv")
    diffs = []  # (year, first day, historical month, lunar-lite, kind)
    path = FIXTURES / "historical_months_differences.txt"
    for text in path.read_text(encoding="utf-8").splitlines():
        if not text.startswith("#"):
            fields, ours = text.split("  lunar-lite: ")
            date, year, month, leap, kind = fields.split(",")
            v_ = label((int(year), int(month), leap == "1"))
            diffs.append((int(year), date, v_, ours, kind))
    # Self-check: the differences listed must be exactly the rows that
    # tests/historical_calendar.rs would write from the snapshots.
    expected = set()
    for (date, year, month, leap), _ in checked:
        j, theirs = parse_date(date), label((int(year), int(month), leap == "1"))
        ours = lite.on(j)
        if ours != theirs:
            month_of = theirs.removesuffix("/1") + "/"  # e.g. `23/闰11/`
            if ours == month_of + "2":
                kind = "early"
            elif lite.on(j + 1) == month_of + "1":
                kind = "late"
            else:
                kind = "label"
            expected.add((int(year), date, theirs, ours, kind))
    assert expected == set(diffs), expected ^ set(diffs)
    for key, (first, last) in PERIODS.items():
        mine = [d for d in diffs if first <= d[0] <= last]
        v[f"checked:{key}"] = (
            f"{sum(1 for (_, y, *_), _ in checked if first <= int(y) <= last):,}"
        )
        v[f"differ:{key}"] = f"{len(mine):,}"
        for kind in ("early", "late", "label"):
            v[f"{kind}:{key}"] = f"{sum(1 for d in mine if d[4] == kind):,}"
        v[f"diffs:{key}"] = table_rows([[d[1], d[2], d[3], words[d[4]]] for d in mine])

    # Hong Kong Observatory, 1901-2100.
    hko = rows(FIXTURES / "hko_lunar_months.csv")
    hko_diffs = []
    for (date, year, month, leap), _ in hko:
        want = label((int(year), int(month), leap == "1"))
        got = lite.on(parse_date(date))
        if got != want:
            hko_diffs.append([date, want, got])
    v["hko_checked"] = f"{len(hko):,}"
    v["hko_differ"] = f"{len(hko_diffs):,}"
    v["hko_rows"] = table_rows(hko_diffs)
    corrections = []
    path = ROOT / "data/lunar_table/corrections.txt"
    for text in path.read_text(encoding="utf-8").splitlines():
        data, _, model = text.partition("#")
        if data.strip():
            y, m, leap, day = data.split()
            month = label((int(y), int(m), leap == "1")).removesuffix("/1")
            corrections.append([month, day, model.strip()])
    v["corrections_rows"] = table_rows(corrections)

    # Other regimes.
    regimes = rows(SITE_DATA / "regimes.csv")
    summary = []
    for name, stream, first, last in REGIMES:
        mine = [f for f, _ in regimes if f[0] == name]
        starts = sum(1 for f in mine if not f[5].endswith("/1"))
        summary.append(
            [
                name,
                str(stream),
                f"{first}–{last}",
                f"{starts:,}",
                f"{len(mine) - starts:,}",
            ]
        )
        v[f"months:{name}"] = f"{len(mine):,}"
        v[f"rows:{name}"] = table_rows(
            [[f[1], label((int(f[2]), int(f[3]), f[4] == "1")), f[5],
              lite.on(parse_date(f[1]))] for f in mine]
        )  # fmt: skip
    v["regimes"] = table_rows(summary)

    # Where the sources disagree.
    v["errata_rows"] = table_rows(
        [[label((int(y), int(m), leap == "1")), date, c]
         for (date, y, m, leap), c in checked if c]
    )  # fmt: skip
    disputed = []
    for (date, y, m, leap, kind), _ in rows(SITE_DATA / "disputed.csv"):
        theirs = label((int(y), int(m), leap == "1"))
        ours = lite.on(parse_date(date))
        agrees = words["yes"] if ours == theirs else words["no"]
        disputed.append([date, theirs, words[kind], ours, agrees])
    v["disputed"] = f"{len(disputed):,}"
    v["disputed_agree"] = f"{sum(1 for d in disputed if d[4] == words['yes']):,}"
    v["disputed_rows"] = table_rows(disputed)
    return v


PLACEHOLDER = re.compile(r"\{\{ (\S+) \}\}")


def fill(text: str, v: dict[str, str], used: set[str]) -> str:
    """Fills the placeholders of one page; a missing value is an error."""

    def value(m: re.Match) -> str:
        if m[1] not in v:
            raise KeyError(f"no value for {{{{ {m[1]} }}}}")
        used.add(m[1])
        return v[m[1]]

    out = []
    for line in text.split("\n"):
        whole = PLACEHOLDER.fullmatch(line.strip())
        if whole:  # Possibly several lines, each indented like the placeholder.
            indent = line[: len(line) - len(line.lstrip())]
            out += [indent + row for row in value(whole).split("\n")]
        else:
            new = PLACEHOLDER.sub(value, line)
            assert "\n" not in new, f"a multi-line value inside a line: {line}"
            out.append(new)
    return "\n".join(out)


def main() -> None:
    if len(sys.argv) != 2:
        sys.exit(__doc__)
    out = Path(sys.argv[1]).resolve()
    # Building into old output would leave removed pages reachable.
    if out.exists() and any(out.iterdir()):
        sys.exit(f"{out} is not empty: remove it or choose another directory")
    lite = LunarLite()
    with tempfile.TemporaryDirectory() as work:
        project = Path(work) / "docs"
        shutil.copytree(DOCS, project)
        for lang, folder in LANGUAGES.items():
            # Zensical serves files only from a language's own docs_dir.
            shutil.copytree(project / "stylesheets", project / lang / "stylesheets")
            v, used = values(WORDS[lang], lite), set()
            for page in sorted((project / lang).glob("**/*.md")):
                page.write_text(
                    fill(page.read_text(encoding="utf-8"), v, used), encoding="utf-8"
                )
            assert used == set(v), f"{lang} never shows {sorted(set(v) - used)}"
            cfg = project / f"{lang}.toml"
            subprocess.run(
                [sys.executable, "-m", "zensical", "build", "--strict", "-f", str(cfg)],
                check=True,
            )
            shutil.copytree(project / "_site" / lang, out / folder, dirs_exist_ok=True)
    # sanmiao's MIT licence asks for its notice to accompany the data.
    notices = (ROOT / "LICENSE-THIRD-PARTY.md").read_text(encoding="utf-8")
    (out / "LICENSE-THIRD-PARTY.txt").write_text(notices, encoding="utf-8")


if __name__ == "__main__":
    main()
