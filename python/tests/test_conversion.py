"""Solar and lunar dates, conversion between them and leap months."""

from __future__ import annotations

import copy
import datetime
import pickle

import pytest

import lunar_lite
from lunar_lite import LunarDate, LunarError, SolarDate, lunar_to_solar, solar_to_lunar


def test_round_trip_every_day_1850_to_2150() -> None:
    """Every day converts to a lunar date and back."""
    date = datetime.date(1850, 1, 1)
    while date.year <= 2150:
        assert lunar_to_solar(solar_to_lunar(date)).to_date() == date
        date += datetime.timedelta(days=1)


@pytest.mark.parametrize(
    ("solar", "lunar", "chinese"),
    [
        (SolarDate(1, 1, 1), LunarDate(0, 11, 18), "庚申年十一月十八"),
        (SolarDate(1, 2, 12), LunarDate(1, 1, 1), "辛酉年正月初一"),
        (SolarDate(9999, 1, 1), LunarDate(9998, 11, 22), "戊戌年十一月廿二"),
        (SolarDate(9999, 12, 31), LunarDate(9999, 12, 2), "己亥年十二月初二"),
    ],
)
def test_ends_of_the_range(solar: SolarDate, lunar: LunarDate, chinese: str) -> None:
    """Years 1 and 9999 convert both ways."""
    assert solar_to_lunar(solar) == lunar
    assert lunar_to_solar(lunar) == solar
    assert lunar.to_chinese_string() == chinese


@pytest.mark.parametrize(
    "new_year",
    [
        datetime.date(1901, 2, 19),
        datetime.date(1954, 2, 3),
        datetime.date(1985, 2, 20),
        datetime.date(2000, 2, 5),
        datetime.date(2023, 1, 22),
        datetime.date(2024, 2, 10),
        datetime.date(2025, 1, 29),
        datetime.date(2026, 2, 17),
        datetime.date(2033, 1, 31),
        datetime.date(2100, 2, 9),
    ],
)
def test_chinese_new_year(new_year: datetime.date) -> None:
    """Chinese New Year is the first day of the lunar year."""
    assert solar_to_lunar(new_year) == LunarDate(new_year.year, 1, 1)
    assert lunar_to_solar(LunarDate(new_year.year, 1, 1)).to_date() == new_year


def test_leap_second_month_of_2023() -> None:
    """2023 has both 二月 and 闰二月."""
    leap = LunarDate(2023, 2, 1, is_leap_month=True)
    assert solar_to_lunar(datetime.date(2023, 3, 22)) == leap
    assert lunar_to_solar(leap) == SolarDate(2023, 3, 22)
    assert lunar_to_solar(LunarDate(2023, 2, 1)) == SolarDate(2023, 2, 20)
    assert leap.to_chinese_string() == "癸卯年闰二月初一"
    assert leap.chinese_month_name() == "闰二月"
    assert leap.chinese_day_name() == "初一"


@pytest.mark.parametrize(("year", "month"), [(2020, 4), (2023, 2), (2025, 6), (2033, 11), (2024, None), (2026, None)])
def test_leap_month(year: int, month: int | None) -> None:
    """leap_month() and has_leap_month() agree."""
    assert lunar_lite.leap_month(year) == month
    assert lunar_lite.has_leap_month(year) is (month is not None)


def test_lunar_month_days() -> None:
    """The regular and the leap month have their own lengths."""
    assert lunar_lite.lunar_month_days(2023, 2) == 30
    assert lunar_lite.lunar_month_days(2023, 2, is_leap_month=True) == 29
    with pytest.raises(LunarError, match="Invalid lunar month: 2024-02"):
        lunar_lite.lunar_month_days(2024, 2, True)


@pytest.mark.parametrize(
    ("fields", "message"),
    [
        ((2023, 2, 29), "Invalid solar date: 2023-02-29"),
        ((2023, 13, 1), "Invalid solar date: 2023-13-01"),
        ((1582, 10, 10), "Invalid solar date: 1582-10-10"),
        ((0, 1, 1), "Solar year 0 is out of supported range"),
        ((10000, 1, 1), "Solar year 10000 is out of supported range"),
        ((2023, 300, 1), "Value 300 is out of range"),
        ((2023, 1, -1), "Value -1 is out of range"),
        ((10**30, 1, 1), f"Value {10**30} is out of range"),
    ],
)
def test_invalid_solar_dates(fields: tuple[int, int, int], message: str) -> None:
    """A solar date that does not exist raises LunarError with a plain message."""
    with pytest.raises(LunarError) as caught:
        SolarDate(*fields)
    assert str(caught.value) == message


@pytest.mark.parametrize(
    "fields",
    [(2024, 13, 1, False), (2024, 1, 30, False), (2024, 1, 0, False), (2024, 2, 1, True), (10000, 1, 1, False)],
)
def test_invalid_lunar_dates(fields: tuple[int, int, int, bool]) -> None:
    """A lunar date that does not exist raises LunarError."""
    with pytest.raises(LunarError):
        LunarDate(*fields)


def test_lunar_dates_before_solar_year_1() -> None:
    """Lunar year -1 exists, but its solar dates are out of range."""
    with pytest.raises(LunarError, match="Solar year -1 is out of supported range"):
        lunar_to_solar(LunarDate(-1, 1, 1))


def test_error_type() -> None:
    """LunarError is a ValueError, and a wrong type is still a TypeError."""
    assert issubclass(LunarError, ValueError)
    with pytest.raises(TypeError, match=r"expected datetime.date or SolarDate, not str"):
        solar_to_lunar("2024-02-10")  # type: ignore[arg-type]


def test_datetime_date() -> None:
    """datetime.date and datetime.datetime convert by their fields."""
    date = datetime.date(2024, 2, 10)
    assert SolarDate.from_date(date) == SolarDate(2024, 2, 10)
    assert SolarDate(2024, 2, 10).to_date() == date
    assert solar_to_lunar(datetime.datetime(2024, 2, 10, 23, 59)) == solar_to_lunar(date)


def test_datetime_date_before_the_gregorian_calendar() -> None:
    """Before 15 October 1582 the fields are copied, not the day they name."""
    assert SolarDate.from_date(datetime.date(1500, 3, 1)) == SolarDate(1500, 3, 1)
    with pytest.raises(LunarError, match="Invalid solar date: 1582-10-10"):
        SolarDate.from_date(datetime.date(1582, 10, 10))
    with pytest.raises(LunarError, match=r"datetime.date cannot represent SolarDate\(year=1500, month=2, day=29\)"):
        SolarDate(1500, 2, 29).to_date()


@pytest.mark.parametrize("date", [SolarDate(2024, 2, 10), LunarDate(2023, 2, 1), LunarDate(2023, 2, 1, True)])
def test_value_semantics(date: SolarDate | LunarDate) -> None:
    """Dates are hashable, immutable, and rebuilt by repr(), copy and pickle."""
    again = eval(repr(date), {"SolarDate": SolarDate, "LunarDate": LunarDate})
    assert again == date
    assert hash(again) == hash(date)
    assert {again, date} == {date}
    assert date != (date.year, date.month, date.day)
    assert copy.deepcopy(date) == date
    assert pickle.loads(pickle.dumps(date)) == date
    with pytest.raises(AttributeError):
        date.year = 2000  # type: ignore[misc]


def test_repr() -> None:
    """repr() shows every field."""
    assert repr(SolarDate(2024, 2, 10)) == "SolarDate(year=2024, month=2, day=10)"
    assert repr(LunarDate(2023, 2, 1, True)) == "LunarDate(year=2023, month=2, day=1, is_leap_month=True)"


def test_order() -> None:
    """Solar dates order in time; lunar dates order by field, as in the Rust crate."""
    assert SolarDate(2023, 12, 31) < SolarDate(2024, 1, 1) <= SolarDate(2024, 1, 1)
    assert LunarDate(2023, 2, 1) < LunarDate(2023, 2, 1, True) < LunarDate(2023, 3, 1)

    regular, leap = LunarDate(2023, 2, 30), LunarDate(2023, 2, 1, True)
    assert sorted([regular, leap]) == [leap, regular]
    assert sorted([leap, regular], key=lunar_to_solar) == [regular, leap]
