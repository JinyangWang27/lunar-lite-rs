"""Stem-branch years, 时辰 and the four pillars."""

import datetime

import pytest

from lunar_lite import LunarError, SolarDate, four_pillars_from_solar_date, lunar_year_stem_branch, time_index


def test_lunar_year_stem_branch() -> None:
    """2024 is a 甲辰 (dragon) year."""
    year = lunar_year_stem_branch(2024)
    assert str(year) == "甲辰"
    assert repr(year) == "<StemBranch 甲辰>"
    assert (year.stem, year.branch, year.zodiac, year.cycle_index) == ("甲", "辰", "龙", 40)
    assert year == lunar_year_stem_branch(1964)
    assert hash(year) == hash(lunar_year_stem_branch(1964))
    assert year != lunar_year_stem_branch(2025)


@pytest.mark.parametrize(
    ("hour", "minute", "index"), [(0, 0, 0), (0, 59, 0), (1, 0, 1), (3, 30, 2), (22, 59, 11), (23, 0, 12)]
)
def test_time_index(hour: int, minute: int, index: int) -> None:
    """子时 is split between index 0 and index 12."""
    assert time_index(hour, minute) == index


def test_time_index_out_of_range() -> None:
    """A clock time that does not exist raises LunarError."""
    with pytest.raises(LunarError, match="Invalid time: 24:00"):
        time_index(24, 0)


def test_four_pillars() -> None:
    """The example from the main README."""
    pillars = four_pillars_from_solar_date(datetime.date(2000, 8, 16), time_index(3, 30))
    assert str(pillars) == "庚辰 甲申 丙午 庚寅"
    assert repr(pillars) == "<FourPillars 庚辰 甲申 丙午 庚寅>"
    assert [str(p) for p in (pillars.yearly, pillars.monthly, pillars.daily, pillars.hourly)] == str(pillars).split()
    assert pillars == four_pillars_from_solar_date(SolarDate(2000, 8, 16), 2)


def test_four_pillars_boundaries() -> None:
    """Between 立春 and Chinese New Year the two year conventions differ."""
    date = SolarDate(2024, 2, 5)
    assert str(four_pillars_from_solar_date(date, 6).yearly) == "甲辰"
    normal = four_pillars_from_solar_date(date, 6, year_divide="normal", month_divide="normal")
    assert str(normal.yearly) == "癸卯"
    assert str(normal.monthly) == "乙丑"


def test_four_pillars_errors() -> None:
    """Bad arguments raise LunarError."""
    with pytest.raises(LunarError, match="Invalid time index: 13"):
        four_pillars_from_solar_date(SolarDate(2000, 8, 16), 13)
    with pytest.raises(LunarError, match="year_divide must be 'exact' or 'normal', not 'lunar'"):
        four_pillars_from_solar_date(SolarDate(2000, 8, 16), 2, year_divide="lunar")  # type: ignore[arg-type]
