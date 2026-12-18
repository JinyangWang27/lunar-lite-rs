# /// script
# requires-python = ">=3.11"
# dependencies = ["pyarrow"]
# ///
"""Writes target/histories_shuo.csv (or $HISTORIES_SHUO_CSV): the first days
of lunar months (朔) that the official histories record, from their 本纪, for
tests/histories_shuo.rs. That file is not committed; the exceptions are.

    uv run tools/histories-shuo/generate.py CACHE_DIR

The text is the Hugging Face dataset JinyangWang27/chinese-official-histories
(the parquet version of https://github.com/JinyangWang27/26-histories) at
HISTORIES_REVISION. CACHE_DIR keeps it and sanmiao's era table, downloaded once
and checked against their SHA-256. The output is deterministic.

The 本纪 are read in order, keeping track of the era (年号), year and month
in the text. Every "某月某干支朔" becomes one row: the lunar year, month and
leap flag lunar-lite uses, the 干支 of the first day, and where it is. Eras
come from sanmiao's era table. Records are left out where the date cannot be
read with confidence: a year or month the parser cannot place, an unresolved
character (`{?…}`) between the month and the 干支, the 改正朔 years (when months
were numbered from another month) and years outside 1-1911.

A record lunar-lite disagrees with is listed in
tests/fixtures/histories_shuo_exceptions.csv with a reason (see REASONS); the
test fails on any other mismatch.
"""

import bisect
import csv
import hashlib
import os
import re
import sys
import urllib.request
from collections import Counter, defaultdict
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
FIXTURES = ROOT / "tests" / "fixtures"
TABLE = ROOT / "data" / "lunar_table" / "historical_years.txt"
SITE_DATA = ROOT / "tools" / "historical-fixtures" / "data"

HISTORIES_REVISION = "8ef7898e5bd886e0a9ca33f44f78336f873de25f"
HISTORIES_URL = (
    "https://huggingface.co/datasets/JinyangWang27/chinese-official-histories/resolve/"
    f"{HISTORIES_REVISION}/data/train-00000-of-00001.parquet"
)
HISTORIES_SHA256 = "a2a666a6621eb86e9384f65c941b543d93e079202ed7a5361e6eacdd14e8e0b0"
SANMIAO_COMMIT = "656db162fb5766793cb518a1dfacf5524970b171"
ERA_URL = f"https://raw.githubusercontent.com/PotatoSinology/sanmiao/{SANMIAO_COMMIT}/src/sanmiao/data/era_table.csv"

# Books whose 本纪 are read, with the years they cover. 史记 ends before 1 CE.
# 新元史 is left out: it is a 20th-century compilation whose dates come from
# 元史 and other sources already here, not a record of its own.
BOOKS = {
    "汉书": (-206, 23), "后汉书": (25, 220), "三国志": (220, 280),
    "晋书": (265, 420), "宋书": (420, 479), "南齐书": (479, 502),
    "梁书": (502, 557), "陈书": (557, 589), "魏书": (386, 550),
    "北齐书": (550, 577), "周书": (557, 581), "隋书": (581, 618),
    "南史": (420, 589), "北史": (386, 618), "旧唐书": (618, 907),
    "新唐书": (618, 907), "旧五代史": (880, 960), "新五代史": (880, 960),
    "宋史": (960, 1279), "辽史": (907, 1125), "金史": (1115, 1234),
    "元史": (1206, 1368), "明史": (1368, 1644), "清史稿": (1616, 1911),
}  # fmt: skip

# Years numbered from another month at the time (改正朔): 新, 景初, 武周, 唐肃宗.
RENUMBERED = {*range(9, 24), *range(237, 240), *range(690, 701), 762}

STEMS = "甲乙丙丁戊己庚辛壬癸"
BRANCHES = "子丑寅卯辰巳午未申酉戌亥"
CYCLE = [STEMS[i % 10] + BRANCHES[i % 12] for i in range(60)]
DIGITS = {c: i for i, c in enumerate("一二三四五六七八九", 1)}
NUM = "[一二三四五六七八九十]"


def jdn(y: int, m: int, d: int) -> int:
    """Julian Day Number: Julian calendar before 1582-10-15, Gregorian after."""
    a = (14 - m) // 12
    yy, mm = y + 4800 - a, m + 12 * a - 3
    n = d + (153 * mm + 2) // 5 + 365 * yy + yy // 4
    return (
        n - yy // 100 + yy // 400 - 32045 if (y, m, d) >= (1582, 10, 15) else n - 32083
    )


def day_cycle(j: int) -> int:
    """Index in the sexagenary cycle (甲子 = 0) of the day with JDN j."""
    return (j + 49) % 60


assert CYCLE[day_cycle(jdn(2000, 1, 1))] == "戊午"


def number(s: str) -> int | None:
    """一 .. 九十九, 元 and 正 (1), 腊 (12)."""
    if s in ("元", "正"):
        return 1
    if s == "腊":
        return 12
    if "十" in s:
        tens, _, units = s.partition("十")
        if (tens and tens not in DIGITS) or (units and units not in DIGITS):
            return None
        return DIGITS.get(tens, 1) * 10 + DIGITS.get(units, 0)
    return DIGITS.get(s) if len(s) == 1 else None


def eras(cache: Path, months: dict) -> dict[str, list[tuple[int, int]]]:
    """Era name -> [(first year, last year)], from sanmiao's era table.

    era_start_year is the year an era was proclaimed: when its first day is
    the next lunar New Year (建文, 永乐), its first year is the next year. The
    last year is the lunar year of its last day where that is later."""
    path = cache / f"era_table-{SANMIAO_COMMIT[:7]}.csv"
    if not path.exists():
        req = urllib.request.Request(ERA_URL, headers={"User-Agent": "fixture-generator"})
        with urllib.request.urlopen(req, timeout=60) as r:
            path.write_bytes(r.read())
    starts = sorted((j, y, m == 1 and not leap) for (y, m, leap), (j, _) in months.items())

    def lunar_year(j: int) -> tuple[int, bool] | None:
        """(lunar year, whether j is its New Year) of the day with JDN j."""
        if not starts[0][0] <= j < starts[-1][0] + 30:
            return None
        start, y, first_month = starts[bisect.bisect_right(starts, (j, 10**9, True)) - 1]
        return y, first_month and start == j

    out: dict[str, set[tuple[int, int]]] = defaultdict(set)
    with path.open(encoding="utf-8") as f:
        for row in csv.DictReader(f):
            try:
                first = int(float(row["era_start_year"]))
                last = int(float(row["era_end_year"] or row["era_start_year"]))
                j0 = int(float(row["era_start_jdn"]) + 0.5)
                j1 = int(float(row["era_end_jdn"]) + 0.5)
                count = int(float(row["max_year"] or 1))
            except ValueError:
                continue
            start, end = lunar_year(j0), lunar_year(j1 - 1)
            if start == (first + 1, True):
                first += 1
            last = max(last, first + count - 1, end[0] if end else last)
            # sanmiao's simplified names write 宣 as 亘 (宣德 -> 亘德).
            for name in {row["era_name"], row["era_name_simp"], row["era_name_simp"].replace("亘", "宣")}:
                if name:
                    out[name].add((first, last))
    return {k: sorted(v) for k, v in out.items()}


def lunar_lite_months() -> dict[tuple[int, int, bool], tuple[int, int]]:
    """(year, month, leap) -> (JDN of the first day, days), from lunar-lite's
    table for lunar years 1-1911."""
    months = {}
    for line in TABLE.read_text(encoding="utf-8").splitlines():
        data = line.partition("#")[0].strip()
        if not data:
            continue
        year, new_year, leap, *lengths = data.replace(",", " ").split()
        y, lp = int(year), int(leap)
        mm, dd = map(int, new_year.split("-"))
        j = jdn(y, mm, dd)
        labels = [(m, False) for m in range(1, 13)]
        if lp:
            labels.insert(lp, (lp, True))
        assert len(labels) == len(lengths), line
        for (m, is_leap), n in zip(labels, map(int, lengths)):
            months[(y, m, is_leap)] = (j, n)
            j += n
    return months


TOKEN = re.compile(
    # "改元曰广德", "改乾元为上元"; "改X为Y元年" is left to the year.
    r"(?P<gaiyuan>改(?:元(?:为|曰)?|[\u4e00-\u9fff]{2}(?:为|曰))[\u4e00-\u9fff]{2,4})"
    rf"(?![\u4e00-\u9fff]{{0,2}}(?:元|{NUM}{{1,3}})[年载])"
    rf"|(?P<year>[\u4e00-\u9fff]{{0,4}}?(?:元|{NUM}{{1,3}})[年载])"
    rf"|(?P<jian>建[{BRANCHES}]月)"
    rf"|(?P<month>(?:春|夏|秋|冬)?闰?(?:正|腊|十有?一|十有?二|{NUM})?月)"
    rf"|(?P<gz>[{STEMS}][{BRANCHES}])"
)
CLAUSE_START = set("。，；」”\n") | {""}
YEAR_FOLLOWERS = set("春夏秋冬正二三四五六七八九十闰，" + STEMS)


def histories(cache: Path) -> dict[str, list[dict]]:
    """Book -> its 本纪 rows of the dataset, in book order."""
    import pyarrow.parquet as pq

    path = cache / f"chinese-official-histories-{HISTORIES_REVISION[:7]}.parquet"
    if not path.exists():
        req = urllib.request.Request(HISTORIES_URL, headers={"User-Agent": "fixture-generator"})
        with urllib.request.urlopen(req, timeout=300) as r:
            path.write_bytes(r.read())
    digest = hashlib.sha256(path.read_bytes()).hexdigest()
    if digest != HISTORIES_SHA256:
        sys.exit(f"{path}: SHA-256 {digest}, expected {HISTORIES_SHA256}")
    books = defaultdict(list)
    for row in pq.read_table(path, columns=["book", "chapter_index", "chapter", "path", "text"]).to_pylist():
        name = row["path"].rpartition("/")[2]
        if row["book"] in BOOKS and re.search(r"·.*纪", name) and "志" not in name:
            books[row["book"]].append(row)
    return {book: sorted(rows, key=lambda r: r["chapter_index"]) for book, rows in books.items()}


def extract(chapters: dict[str, list[dict]], era_table: dict[str, list[tuple[int, int]]]) -> tuple[list[dict], Counter]:
    """Every dated 干支 in the 本纪 of BOOKS: kind 朔 for a first day, day
    otherwise (kept to check a month's other days)."""
    records, stats = [], Counter()
    for book, (lo, hi) in BOOKS.items():
        year = era_span = month = None
        leap = False
        month_at = year_end = 0
        for chapter in chapters.get(book, []):
            text = chapter["text"]
            for m in TOKEN.finditer(text):
                before = text[m.start() - 1 : m.start()]
                after = text[m.end() : m.end() + 1]
                if m.group("gaiyuan"):
                    # "改元曰广德", "改元为X", "改乾元为上元"
                    g = m.group("gaiyuan")
                    if g[1] != "元" and g[1:3] not in era_table:  # 改名为…
                        continue
                    tail = g[2 if g[1] == "元" else 3 :].lstrip("为曰")
                    for k in range(len(tail), 1, -1):
                        spans = [s for s in era_table.get(tail[:k], []) if year is not None and abs(s[0] - year) <= 1]
                        if spans:
                            era_span, year = spans[0], spans[0][0]
                            break
                    continue
                if m.group("year"):
                    mm = re.fullmatch(rf"(.*?)(元|{NUM}{{1,3}})[年载]", m.group("year"))
                    prefix, n = mm.group(1), number(mm.group(2))
                    k = next((k for k in range(len(prefix)) if prefix[k:] in era_table), len(prefix))
                    hit = prefix[k:] or None
                    lead = text[: m.start() + k]
                    # "改咸亨五年为上元元年": the era changes, the year goes on;
                    # "以明年为顺治元年": the era starts next year.
                    if hit and lead.endswith("为") and n == 1 and year is not None:
                        spans = [s for s in era_table[hit] if s[0] - year == lead.endswith("明年为")]
                        if spans:
                            era_span = spans[0]
                            stats["era renamed"] += 1
                        continue
                    # A year opens a clause and is followed by a season, a
                    # month, the year's 干支 or a comma; any other is a mention
                    # ("以明年为顺治元年", "自顺治元年五月朔").
                    if n is None or before not in CLAUSE_START or after not in YEAR_FOLLOWERS:
                        continue
                    if hit:
                        # Of the eras with this name in the book's years, the
                        # one that puts the year closest to the current one,
                        # rather after it than before.
                        spans = [s for s in era_table[hit] if lo - 5 <= s[0] <= hi + 5 and s[0] + n - 1 <= s[1]]
                        if not spans:
                            year = None  # another dynasty's era
                            continue
                        ref = year if year is not None else spans[0][0]
                        era_span = min(spans, key=lambda s: (s[0] + n - 1 < ref, abs(s[0] + n - 1 - ref), s[0]))
                    elif prefix:
                        year = None  # an era name not in the table
                        continue
                    if era_span and era_span[0] + n - 1 <= era_span[1]:
                        year, month, leap = era_span[0] + n - 1, None, False
                        year_end = m.end()
                    else:
                        year = None
                    continue
                if m.group("jian"):
                    month = None  # 762: months named by their branch (建辰月)
                    continue
                if m.group("month"):
                    if not (
                        before in CLAUSE_START
                        or (before == "年" and m.start() == year_end)
                        or (m.group(0)[0] in "春夏秋冬" and before in CLAUSE_START | set(STEMS + BRANCHES))
                    ):
                        continue
                    mm = re.fullmatch(rf"(?:春|夏|秋|冬)?(闰)?(正|腊|十有?一|十有?二|{NUM})?月", m.group(0))
                    if mm.group(2):
                        month, leap = number(mm.group(2).replace("有", "")), bool(mm.group(1))
                    elif mm.group(1):
                        leap = True  # 闰月: the leap month after the current one
                    else:
                        continue
                    month_at = m.start()
                    continue
                if before not in CLAUSE_START | {"月", "、"} or after not in "，。、；：朔晦":
                    continue
                kind = "朔" if after == "朔" else "day"
                if kind == "朔":
                    stats["朔"] += 1
                if year is None or month is None:
                    stats[f"{kind}: date unknown"] += 1
                    continue
                if "{?" in text[month_at : m.end()]:
                    stats[f"{kind}: unresolved character"] += 1
                    continue
                if not 1 <= year <= 1911 or year in RENUMBERED:
                    stats[f"{kind}: outside 1-1911 or 改正朔"] += 1
                    continue
                if m.group("gz") not in CYCLE:
                    stats[f"{kind}: not a 干支 (e.g. 壬亥)"] += 1
                    continue
                # The clause the record is in, at most 16 characters.
                start = max(max(text.rfind(c, 0, m.start()) for c in "\n。，；：") + 1, m.end() + 1 - 16)
                records.append(
                    {
                        "book": book, "juan": chapter["chapter"], "year": year, "month": month,
                        "leap": leap, "gz": CYCLE.index(m.group("gz")), "kind": kind,
                        "text": text[start : m.end() + 1].replace(",", "，").replace("#", ""),
                    }
                )  # fmt: skip
    return records, stats


# Books written from a regime whose calendar differed from the line that
# lunar-lite follows, with the regimes' names in data/regimes.csv.
REGIME_BOOKS = {
    "三国志": ("吴", "蜀"), "魏书": ("北魏、北齐",), "北齐书": ("北魏、北齐",),
    "周书": ("西魏、北周",), "隋书": ("隋",), "北史": ("北魏、北齐", "西魏、北周", "隋"),
    "辽史": ("辽、金",), "金史": ("辽、金",),
}  # fmt: skip

# Why lunar-lite may disagree with a record. The test fails on any other
# mismatch.
REASONS = {
    "regime": "该政权自用历法，sanmiao 的该政权历表与史书相合",
    "liao-jin": "辽、金自行颁历，与 lunar-lite 所依的历不同；sanmiao 的辽金历表也不合此条",
    "disputed": "sanmiao 与 Liu 历表在此月分歧，lunar-lite 沿用 2.2 的结果",
    "one-day": "朔差一日，原因未明",
    "char": "干支与该月朔日只差一字（如乙/己、辰/申），疑史文或录文讹误",
    "month": "干支是相邻月份的朔日：史文月份有误或解析错月",
    "year": "干支是相邻年份同月的朔日：疑纪年解析有误",
    "text": "干支与该月朔日不合，疑史文讹误",
}


def read_rows(path: Path) -> list[list[str]]:
    rows = []
    for line in path.read_text(encoding="utf-8").splitlines():
        data = line.partition("#")[0].strip()
        if data:
            rows.append(data.split(","))
    return rows


def classify(records: list[dict], months: dict) -> tuple[list[dict], list[dict], Counter]:
    """(kept 朔 records, the exceptions among them, stats).

    A run of two or more consecutive records that all fit lunar-lite's same
    month some years away, and none of them their own year, is a year the
    parser got wrong: those are dropped, not tested."""
    first = {k: day_cycle(j) for k, (j, _) in months.items()}
    regime = {}
    for name, day, y, m, leap, _ in read_rows(SITE_DATA / "regimes.csv"):
        regime[(name, int(y), int(m), leap == "1")] = day_cycle(jdn(*map(int, day.split("-"))))
    disputed = {(int(y), int(m), leap == "1") for _, y, m, leap, _ in read_rows(SITE_DATA / "disputed.csv")}

    def key(r: dict) -> tuple[int, int, bool]:
        return (r["year"], r["month"], r["leap"])

    def shift(r: dict) -> int | None:
        """Years to the nearest lunar-lite month of this number starting on
        the record's 干支 (0: it fits)."""
        years = [d for d in range(-40, 41) if first.get((r["year"] + d, r["month"], r["leap"])) == r["gz"]]
        return min(years, key=lambda d: (abs(d), d)) if years else None

    shuo = [r for r in records if r["kind"] == "朔"]
    shifts = [shift(r) for r in shuo]
    drop, stats = set(), Counter()
    i = 0
    while i < len(shuo):
        j = i
        while (
            shifts[i] not in (0, None)
            and j + 1 < len(shuo)
            and shifts[j + 1] == shifts[i]
            and shuo[j + 1]["book"] == shuo[i]["book"]
        ):
            j += 1
        if j > i:
            drop.update(range(i, j + 1))
        i = j + 1
    stats["朔: year misread (dropped)"] = len(drop)
    kept = [r for n, r in enumerate(shuo) if n not in drop]

    exceptions = []
    for r in kept:
        k = key(r)
        if first.get(k) == r["gz"]:
            continue
        y, m, leap = k
        if any(regime.get((name, *k)) == r["gz"] for name in REGIME_BOOKS.get(r["book"], ())):
            reason = "regime"
        elif r["book"] in ("辽史", "金史"):
            reason = "liao-jin"
        elif k in disputed:
            reason = "disputed"
        elif k in first and (r["gz"] - first[k]) % 60 in (1, 59):
            reason = "one-day"
        elif r["gz"] in {first.get((y, m + d, lp)) for d in (-1, 0, 1) for lp in (False, True)} - {first.get(k)}:
            reason = "month"
        elif shift(r) is not None and abs(shift(r)) <= 3:
            reason = "year"
        elif k in first and (r["gz"] % 10 == first[k] % 10 or r["gz"] % 12 == first[k] % 12):
            reason = "char"
        else:
            reason = "text"
        exceptions.append(dict(r, reason=reason))
    return kept, exceptions, stats


def main() -> None:
    cache = Path(sys.argv[1])
    cache.mkdir(parents=True, exist_ok=True)
    months = lunar_lite_months()
    records, stats = extract(histories(cache), eras(cache, months))
    kept, exceptions, more = classify(records, months)
    stats.update(more)

    def row(r: dict) -> str:
        return f"{r['book']},{r['juan']},{r['year']},{r['month']},{int(r['leap'])},{CYCLE[r['gz']]}"

    source = (
        "# Source: the 本纪 in the Hugging Face dataset\n"
        f"# JinyangWang27/chinese-official-histories (CC BY 4.0, revision {HISTORIES_REVISION[:7]}),\n"
        "# from https://github.com/JinyangWang27/26-histories, parsed by\n"
        "# tools/histories-shuo/generate.py. Eras from\n"
        f"# sanmiao's era table (commit {SANMIAO_COMMIT[:7]}; MIT, see LICENSE-THIRD-PARTY.md).\n"
    )
    out = Path(os.environ.get("HISTORIES_SHUO_CSV", ROOT / "target" / "histories_shuo.csv"))
    out.parent.mkdir(parents=True, exist_ok=True)
    out.write_text(
        "# First days of lunar months (朔) recorded in the official histories: every\n"
        "# \"某月某干支朔\" in the 本纪 of the books in BOOKS whose date could be read,\n"
        "# lunar years 1-1911 except the 改正朔 years. year, month and leap are\n"
        "# lunar-lite's lunar date of the month; stem_branch is the 干支 the history\n"
        "# gives its first day; text is the clause, for finding it in the book.\n"
        + source + "#\n# book,juan,year,month,leap,stem_branch,text\n"
        + "".join(f"{row(r)},{r['text']}\n" for r in kept),
        encoding="utf-8",
    )  # fmt: skip
    legend = "".join(f"#   {k}: {v}\n" for k, v in REASONS.items())
    (FIXTURES / "histories_shuo_exceptions.csv").write_text(
        "# Records of the official histories (see tools/histories-shuo/generate.py)\n"
        "# whose 干支 is not the first day of the month in lunar-lite, and why.\n"
        "# Written by tools/histories-shuo/generate.py.\n"
        "# reason:\n" + legend + "#\n# book,juan,year,month,leap,stem_branch,reason\n"
        + "".join(f"{row(r)},{r['reason']}\n" for r in sorted(exceptions, key=lambda r: (list(REASONS).index(r["reason"]), list(BOOKS).index(r["book"]), r["year"], r["month"]))),
        encoding="utf-8",
    )  # fmt: skip
    for k, v in sorted(stats.items()):
        print(f"{k}: {v}")
    print(f"records: {len(kept)}, matching: {len(kept) - len(exceptions)}, exceptions: {len(exceptions)}")
    print(Counter(r["reason"] for r in exceptions))


if __name__ == "__main__":
    main()
