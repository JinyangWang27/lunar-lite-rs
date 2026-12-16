"""Time one solar-to-lunar conversion in lunar-lite and other Python packages.

Run from python/:

    uv run --group bench bench/bench_solar_to_lunar.py

Each package gets the same dates, already in the type its API takes, so the time
covers one conversion up to a readable lunar year, month and day. Some packages
cache the last lunar year, so dates are timed both in random order and as
consecutive days.
"""

import datetime
import platform
import random
import timeit
from importlib.metadata import version
from typing import Any, Callable

import lunardate
import sxtwl
from lunar_python import Solar
from zhdate import ZhDate

import lunar_lite

DATES = 1_000
REPEATS = 7
# lunardate and zhdate stop at 2100 or before.
FIRST = datetime.date(1901, 3, 1)
LAST = datetime.date(2099, 12, 31)


def with_lunar_lite(date: datetime.date) -> Any:
    """Convert with lunar-lite."""
    lunar = lunar_lite.solar_to_lunar(date)
    return lunar.year, lunar.month, lunar.day


def with_lunar_python(date: tuple[int, int, int]) -> Any:
    """Convert with lunar_python."""
    lunar = Solar.fromYmd(*date).getLunar()
    return lunar.getYear(), abs(lunar.getMonth()), lunar.getDay()


def with_sxtwl(date: tuple[int, int, int]) -> Any:
    """Convert with sxtwl."""
    day = sxtwl.fromSolar(*date)
    return day.getLunarYear(), day.getLunarMonth(), day.getLunarDay()


def with_lunardate(date: tuple[int, int, int]) -> Any:
    """Convert with lunardate."""
    lunar = lunardate.LunarDate.from_solar_date(*date)
    return lunar.year, lunar.month, lunar.day


def with_zhdate(date: datetime.datetime) -> Any:
    """Convert with zhdate."""
    lunar = ZhDate.from_datetime(date)
    return lunar.lunar_year, lunar.lunar_month, lunar.lunar_day


def nanoseconds_per_call(convert: Callable[[Any], Any], dates: list[Any]) -> float:
    """Return the best mean time of one conversion over several runs."""

    def run() -> None:
        for date in dates:
            convert(date)

    timer = timeit.Timer(run)
    loops, _ = timer.autorange()
    return min(timer.repeat(REPEATS, loops)) / loops / len(dates) * 1e9


def main() -> None:
    """Print the results as a Markdown table."""
    rng = random.Random(0)
    span = (LAST - FIRST).days
    scattered = [FIRST + datetime.timedelta(days=rng.randint(0, span)) for _ in range(DATES)]
    consecutive = [datetime.date(2024, 1, 1) + datetime.timedelta(days=offset) for offset in range(DATES)]

    contenders: list[tuple[str, Callable[[Any], Any], Callable[[datetime.date], Any]]] = [
        ("lunar-lite", with_lunar_lite, lambda date: date),
        ("sxtwl", with_sxtwl, lambda date: (date.year, date.month, date.day)),
        ("lunardate", with_lunardate, lambda date: (date.year, date.month, date.day)),
        ("zhdate", with_zhdate, lambda date: datetime.datetime(date.year, date.month, date.day)),
        ("lunar_python", with_lunar_python, lambda date: (date.year, date.month, date.day)),
    ]
    results = [
        (
            name,
            nanoseconds_per_call(convert, [prepare(date) for date in scattered]),
            nanoseconds_per_call(convert, [prepare(date) for date in consecutive]),
        )
        for name, convert, prepare in contenders
    ]
    results.sort(key=lambda result: result[1])

    print(f"Python {platform.python_version()}, {platform.system()} {platform.machine()}\n")
    print("| Package | Version | Random dates | Consecutive days |")
    print("|---|---|---:|---:|")
    for name, random_order, in_order in results:
        print(f"| {name} | {version(name)} | {random_order / 1000:,.2f} µs | {in_order / 1000:,.2f} µs |")


if __name__ == "__main__":
    main()
