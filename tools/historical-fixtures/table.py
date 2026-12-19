# /// script
# requires-python = ">=3.11"
# ///
"""Writes data/lunar_table/historical_years.txt, lunar-lite's table for lunar
years 1..=1911.

    uv run tools/historical-fixtures/table.py

Every month comes from the historical calendar in
tests/fixtures/historical_months.csv, with three exceptions:

- A month in data/disputed.csv, where the sources disagree, keeps the first day
  and number lunar-lite's astronomical model gave it in 2.2 (its snapshot at
  commit 2b848ab, read with git), unless data/resolved.csv gives its first day
  with the evidence for it.
- In the 改正朔 years the months are numbered as 建寅 months, as lunar-lite has
  always numbered them: each month is the one after the month before, and a
  leap month stays a leap month, except where the old numbering ends (see
  `renumber`).
- 1911's last month, which the fixture does not reach, comes from the same
  snapshot (the Hong Kong Observatory agrees).

Needs git and commit 2b848ab; no network.
"""

import bisect
import subprocess

from generate import FIXTURES, LIU_RENUMBERED, SITE_DATA, civil, jdn, parse_date

ROOT = FIXTURES.parents[1]
OUT = ROOT / "data" / "lunar_table" / "historical_years.txt"
LAST_YEAR = 1911
# The last commit before this table, whose snapshot has the model's months.
SNAPSHOT = "2b848ab"

Label = tuple[int, int, bool]  # (lunar year, month, leap)


def data_rows(text: str) -> list[list[str]]:
    out = []
    for line in text.splitlines():
        data = line.partition("#")[0].strip()
        if data:
            out.append(data.split()[0].split(","))
    return out


def lunar_lite_2_2_months() -> list[tuple[int, int, Label]]:
    """(first day, days, label) of lunar-lite 2.2.0's months, sorted."""
    text = subprocess.run(
        ["git", "show", f"{SNAPSHOT}:tests/fixtures/snapshot_lunar_years.txt"],
        cwd=ROOT, check=True, capture_output=True, encoding="utf-8",
    ).stdout  # fmt: skip
    months = []
    for line in text.splitlines():
        f = line.split()
        # Years before solar year 1 have no date; they are not needed.
        if line.startswith("#") or f[1] == "-":
            continue
        year, j, leap = int(f[0]), parse_date(f[1]), int(f[2])
        labels = [(year, m, is_leap) for m in range(1, 13) for is_leap in (False, True)
                  if not is_leap or m == leap]  # fmt: skip
        for v, days in zip(labels, map(int, f[3:]), strict=True):
            months.append((j, days, v))
            j += days
    return sorted(months)


def following(v: Label) -> Label:
    year, month, _ = v
    return (year + 1, 1, False) if month == 12 else (year, month + 1, False)


def renumber(months: list[list]) -> None:
    """Numbers the months of the 改正朔 years as 建寅 months, in place.

    `months` holds [first day, label, renumbered?] in order. Each renumbered
    month follows the month before it; a leap month stays a leap month, except
    the last one of a run when the next month's number needs the month to be a
    regular one (景初 and 新 end with a 闰十二月 that returns to 建寅).
    """
    for i, m in enumerate(months):
        if not m[2]:
            continue
        prev = months[i - 1][1]
        leap = m[1][2]
        if leap and not months[i + 1][2]:
            leap = following(following(prev)) != months[i + 1][1]
        m[1] = (prev[0], prev[1], True) if leap else following(prev)
        if not months[i + 1][2]:
            assert following(m[1]) == months[i + 1][1], civil(months[i + 1][0])


def main() -> None:
    lite = lunar_lite_2_2_months()
    lite_starts = [m[0] for m in lite]

    def lite_month(j: int) -> tuple[int, int, Label]:
        """lunar-lite 2.2.0's month on day j (the latest one starting by then)."""
        month = lite[bisect.bisect_right(lite_starts, j) - 1]
        assert month[0] <= j < month[0] + month[1], civil(j)
        return month

    first = {}  # first day -> [first day, label, renumbered?]
    for d, y, m, leap in data_rows(
        (FIXTURES / "historical_months.csv").read_text(encoding="utf-8")
    ):
        v = (int(y), int(m), leap == "1")
        first[parse_date(d)] = [parse_date(d), v, v[0] in LIU_RENUMBERED]
    resolved = {
        (int(y), int(m), leap == "1"): parse_date(d)
        for d, y, m, leap in data_rows(
            (SITE_DATA / "resolved.csv").read_text(encoding="utf-8")
        )
    }
    for d, y, _, _, kind in data_rows(
        (SITE_DATA / "disputed.csv").read_text(encoding="utf-8")
    ):
        # The month lunar-lite 2.2.0 had about that time.
        j, _, v = lite_month(parse_date(d) + 14)
        if v in resolved:
            right = resolved.pop(v)
            assert abs(right - j) == 1, (d, v)
            j = right
        # Where the sources differ only in the number, they share the first day.
        assert kind == "first_day" or j == parse_date(d), (d, v)
        assert j not in first, d
        first[j] = [j, v, int(y) in LIU_RENUMBERED]
    assert not resolved, f"not in disputed.csv: {resolved}"
    months = sorted(first.values())
    j, days, v = lite_month(months[-1][0] + 40)
    assert v == (LAST_YEAR, 12, False) and j - months[-1][0] in (29, 30)
    months.append([j, v, False])
    end = j + days
    renumber(months)

    rows = []
    starts = [m[0] for m in months] + [end]
    for year in range(1, LAST_YEAR + 1):
        ms = [(m[1], a, b - a) for m, a, b in zip(months, starts, starts[1:])
              if m[1][0] == year]  # fmt: skip
        labels = [v for v, _, _ in ms]
        leaps = [v[1] for v in labels if v[2]]
        want = [(year, m, False) for m in range(1, 13)]
        if leaps:
            want.insert(leaps[0], (year, leaps[0], True))
        assert labels == want, (year, labels)
        date = civil(ms[0][1])
        assert date.startswith(f"{year:04}-0"), date
        lengths = [n for _, _, n in ms]
        # 景初's reform made 青龙四年十二月, the last month of 236, 28 days long.
        last = (28,) if year == 236 else (29, 30)
        assert all(n in (29, 30) for n in lengths[:-1]), (year, lengths)
        assert lengths[-1] in last, (year, lengths)
        lengths_text = " ".join(map(str, lengths))
        rows.append(f"{year} {date[5:]} {(leaps or [0])[0]:>2} {lengths_text}")
    assert jdn(1912, 2, 18) == end

    OUT.write_text(
        "# Lunar years 1..=1911, one row per year. Generated; do not edit by hand.\n"
        "#\n"
        "# Source: the historical calendar in tests/fixtures/historical_months.csv.\n"
        "# Disputed months (tools/historical-fixtures/data/disputed.csv) keep the\n"
        "# answer of lunar-lite 2.2.0, except those in data/resolved.csv next to it,\n"
        "# and the 改正朔 years are numbered as 建寅 months. Regenerate with\n"
        "#   uv run tools/historical-fixtures/table.py\n"
        "#\n"
        "# Columns: lunar year, date of lunar New Year (MM-DD, same year; Julian\n"
        "# calendar), leap month (0 = none), then the length in days of every month\n"
        "# in calendar order, the leap month directly after its regular month.\n"
        "#\n" + "\n".join(rows) + "\n",
        encoding="utf-8",
    )


if __name__ == "__main__":
    main()
