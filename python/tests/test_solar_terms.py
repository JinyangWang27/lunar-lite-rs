"""The 24 solar terms."""

import datetime

import pytest

from lunar_lite import LunarError, SolarDate, SolarTerm, current_solar_term, solar_term_datetime, solar_term_on


def test_terms() -> None:
    """The terms are in solar-year order and have Chinese names."""
    terms = SolarTerm.all()
    assert [term.index for term in terms] == list(range(24))
    assert terms == sorted(terms)
    assert (terms[0], terms[-1]) == (SolarTerm.XIAO_HAN, SolarTerm.DONG_ZHI)
    assert SolarTerm.QING_MING.chinese_name == "清明"
    assert SolarTerm.LI_CHUN.is_jie
    assert not SolarTerm.DONG_ZHI.is_jie
    assert all(SolarTerm.from_chinese_name(term.chinese_name) == term for term in terms)
    assert SolarTerm.from_chinese_name("春节") is None


def test_every_constant_names_its_own_term() -> None:
    """Each constant matches its position and prints its own name."""
    assert [repr(term) for term in SolarTerm.all()] == [
        f"SolarTerm.{name}" for name in sorted(vars(SolarTerm), key=_position) if name.isupper()
    ]


def _position(name: str) -> int:
    value = getattr(SolarTerm, name)
    return int(value) if isinstance(value, SolarTerm) else -1


def test_solar_term_on() -> None:
    """A term is found on its own day only."""
    assert solar_term_on(datetime.date(2024, 12, 21)) == SolarTerm.DONG_ZHI
    assert solar_term_on(SolarDate(2024, 12, 22)) is None


def test_current_solar_term() -> None:
    """The current term may have begun in the year before."""
    term, starts = current_solar_term(datetime.date(2025, 1, 3))
    assert term == SolarTerm.DONG_ZHI
    assert starts.date == SolarDate(2024, 12, 21)


def test_solar_term_datetime() -> None:
    """Times are to the second, in UTC+8."""
    starts = solar_term_datetime(2000, SolarTerm.LI_CHUN)
    assert (starts.date, starts.hour, starts.minute, starts.second) == (SolarDate(2000, 2, 4), 20, 40, 24)
    assert repr(starts) == "<SolarTermDateTime 2000-02-04 20:40:24>"
    utc_plus_8 = datetime.timezone(datetime.timedelta(hours=8))
    assert starts.to_datetime() == datetime.datetime(2000, 2, 4, 20, 40, 24, tzinfo=utc_plus_8)
    assert starts < solar_term_datetime(2000, SolarTerm.YU_SHUI)


def test_out_of_range() -> None:
    """Years outside 1 to 9999 raise LunarError."""
    with pytest.raises(LunarError, match="Solar year 10000 is out of supported range"):
        solar_term_datetime(10000, SolarTerm.LI_CHUN)
    with pytest.raises(LunarError):
        current_solar_term(SolarDate(1, 1, 1))
