"""Chinese lunar calendar conversion, solar terms and four pillars."""

import datetime
from typing import Final, Literal, final

from typing_extensions import Never, Self

__all__ = [
    "FourPillars",
    "LunarDate",
    "LunarError",
    "SolarDate",
    "SolarTerm",
    "SolarTermDateTime",
    "StemBranch",
    "__version__",
    "current_solar_term",
    "four_pillars_from_solar_date",
    "has_leap_month",
    "leap_month",
    "lunar_month_days",
    "lunar_to_solar",
    "lunar_year_stem_branch",
    "solar_term_datetime",
    "solar_term_on",
    "solar_to_lunar",
    "time_index",
]

__version__: Final[str]

class LunarError(ValueError):
    """A date, time or year that does not exist or is outside the supported range."""

@final
class SolarDate:
    """A date in the solar calendar, from year 1 to 9999.

    Dates before 15 October 1582 are in the Julian calendar, and 5 to 14 October
    1582 do not exist. Raises LunarError if the date is not a real one.
    """

    def __new__(cls, year: int, month: int, day: int) -> Self: ...
    @staticmethod
    def from_date(date: datetime.date) -> SolarDate:
        """Return the SolarDate with the same year, month and day as a datetime.date.

        The fields are copied as they are. Before 15 October 1582 the same fields
        name a different day: datetime.date extends the Gregorian calendar
        backwards, while SolarDate uses the Julian calendar. The time of a
        datetime.datetime is ignored.
        """

    def to_date(self) -> datetime.date:
        """Return the datetime.date with the same year, month and day.

        The fields are copied as they are; see from_date() for dates before 15
        October 1582. Raises LunarError for a Julian leap day that datetime.date
        does not have, such as 29 February 1500.
        """

    @property
    def year(self) -> int:
        """The year, 1 to 9999."""

    @property
    def month(self) -> int:
        """The month, 1 to 12."""

    @property
    def day(self) -> int:
        """The day of the month, 1 to 31."""

    def __eq__(self, other: object, /) -> bool: ...
    def __hash__(self, /) -> int: ...
    def __lt__(self, other: SolarDate, /) -> bool: ...
    def __le__(self, other: SolarDate, /) -> bool: ...
    def __gt__(self, other: SolarDate, /) -> bool: ...
    def __ge__(self, other: SolarDate, /) -> bool: ...
    def __getnewargs__(self) -> tuple[int, int, int]: ...

@final
class LunarDate:
    """A date in the Chinese lunar calendar.

    is_leap_month marks the second of two months with the same number. Raises
    LunarError if the date does not exist, for example in a leap month that the
    year does not have.

    Dates order by year, month, day and then is_leap_month. In a year with a leap
    month that is not always the order in time; sort with key=lunar_to_solar for
    that.
    """

    def __new__(cls, year: int, month: int, day: int, is_leap_month: bool = False) -> Self: ...
    @property
    def year(self) -> int:
        """The lunar year: the solar year in which it begins."""

    @property
    def month(self) -> int:
        """The month, 1 to 12."""

    @property
    def day(self) -> int:
        """The day of the month, 1 to 30."""

    @property
    def is_leap_month(self) -> bool:
        """Whether this is the leap month with this number."""

    def to_chinese_string(self) -> str:
        """Return the date in Chinese, such as '甲辰年正月初一'."""

    def chinese_month_name(self) -> str:
        """Return the month's Chinese name, such as '正月' or '闰二月'."""

    def chinese_day_name(self) -> str:
        """Return the day's Chinese name, such as '初一' or '廿九'."""

    def __eq__(self, other: object, /) -> bool: ...
    def __hash__(self, /) -> int: ...
    def __lt__(self, other: LunarDate, /) -> bool: ...
    def __le__(self, other: LunarDate, /) -> bool: ...
    def __gt__(self, other: LunarDate, /) -> bool: ...
    def __ge__(self, other: LunarDate, /) -> bool: ...
    def __getnewargs__(self) -> tuple[int, int, int, bool]: ...

@final
class StemBranch:
    """One of the sixty stem-branch (干支) pairs, such as 甲子.

    str() gives the two characters. Instances come from lunar_year_stem_branch()
    and FourPillars.
    """

    # Cannot be constructed: no argument satisfies Never.
    def __new__(cls, _: Never, /) -> Self: ...
    @property
    def stem(self) -> str:
        """The Heavenly Stem (天干), such as '甲'."""

    @property
    def branch(self) -> str:
        """The Earthly Branch (地支), such as '子'."""

    @property
    def zodiac(self) -> str:
        """The zodiac animal (生肖) of the branch, such as '鼠'."""

    @property
    def cycle_index(self) -> int:
        """The position in the sixty-step cycle, from 0 (甲子) to 59 (癸亥)."""

    def __eq__(self, other: object, /) -> bool: ...
    def __hash__(self, /) -> int: ...

@final
class SolarTerm:
    """One of the 24 solar terms (节气), in the order they fall in a solar year.

    The first is XIAO_HAN (小寒) in early January and the last is DONG_ZHI (冬至)
    in late December.
    """

    # Cannot be constructed: no argument satisfies Never.
    def __new__(cls, _: Never, /) -> Self: ...

    XIAO_HAN: Final[SolarTerm]
    DA_HAN: Final[SolarTerm]
    LI_CHUN: Final[SolarTerm]
    YU_SHUI: Final[SolarTerm]
    JING_ZHE: Final[SolarTerm]
    CHUN_FEN: Final[SolarTerm]
    QING_MING: Final[SolarTerm]
    GU_YU: Final[SolarTerm]
    LI_XIA: Final[SolarTerm]
    XIAO_MAN: Final[SolarTerm]
    MANG_ZHONG: Final[SolarTerm]
    XIA_ZHI: Final[SolarTerm]
    XIAO_SHU: Final[SolarTerm]
    DA_SHU: Final[SolarTerm]
    LI_QIU: Final[SolarTerm]
    CHU_SHU: Final[SolarTerm]
    BAI_LU: Final[SolarTerm]
    QIU_FEN: Final[SolarTerm]
    HAN_LU: Final[SolarTerm]
    SHUANG_JIANG: Final[SolarTerm]
    LI_DONG: Final[SolarTerm]
    XIAO_XUE: Final[SolarTerm]
    DA_XUE: Final[SolarTerm]
    DONG_ZHI: Final[SolarTerm]

    @staticmethod
    def all() -> list[SolarTerm]:
        """Return all 24 terms in order, 小寒 first."""

    @staticmethod
    def from_chinese_name(name: str) -> SolarTerm | None:
        """Return the term with a simplified-Chinese name such as '清明', or None."""

    @property
    def index(self) -> int:
        """The position in the solar year, from 0 (小寒) to 23 (冬至)."""

    @property
    def chinese_name(self) -> str:
        """The name in simplified Chinese, such as '清明'."""

    @property
    def is_jie(self) -> bool:
        """Whether this is one of the twelve 节, which start a solar month."""

    def __eq__(self, other: object, /) -> bool: ...
    def __hash__(self, /) -> int: ...
    def __lt__(self, other: SolarTerm, /) -> bool: ...
    def __le__(self, other: SolarTerm, /) -> bool: ...
    def __gt__(self, other: SolarTerm, /) -> bool: ...
    def __ge__(self, other: SolarTerm, /) -> bool: ...
    def __int__(self, /) -> int: ...

@final
class SolarTermDateTime:
    """The moment a solar term begins, in China Standard Time (UTC+8)."""

    # Cannot be constructed: no argument satisfies Never.
    def __new__(cls, _: Never, /) -> Self: ...
    @property
    def date(self) -> SolarDate:
        """The solar date."""

    @property
    def hour(self) -> int:
        """The hour, 0 to 23."""

    @property
    def minute(self) -> int:
        """The minute, 0 to 59."""

    @property
    def second(self) -> int:
        """The second, 0 to 59."""

    def to_datetime(self) -> datetime.datetime:
        """Return a datetime.datetime with the same fields and a UTC+8 time zone.

        The date is copied as in SolarDate.to_date(), with the same limits before
        15 October 1582.
        """

    def __eq__(self, other: object, /) -> bool: ...
    def __hash__(self, /) -> int: ...
    def __lt__(self, other: SolarTermDateTime, /) -> bool: ...
    def __le__(self, other: SolarTermDateTime, /) -> bool: ...
    def __gt__(self, other: SolarTermDateTime, /) -> bool: ...
    def __ge__(self, other: SolarTermDateTime, /) -> bool: ...

@final
class FourPillars:
    """The four pillars (四柱) of a date and time.

    str() gives the year, month, day and hour pillars separated by spaces.
    """

    # Cannot be constructed: no argument satisfies Never.
    def __new__(cls, _: Never, /) -> Self: ...
    @property
    def yearly(self) -> StemBranch:
        """The year pillar (年柱)."""

    @property
    def monthly(self) -> StemBranch:
        """The month pillar (月柱)."""

    @property
    def daily(self) -> StemBranch:
        """The day pillar (日柱)."""

    @property
    def hourly(self) -> StemBranch:
        """The hour pillar (时柱)."""

    def __eq__(self, other: object, /) -> bool: ...
    def __hash__(self, /) -> int: ...

def solar_to_lunar(date: SolarDate | datetime.date) -> LunarDate:
    """Convert a solar date to a lunar date.

    Accepts a SolarDate or a datetime.date, whose fields are read as in
    SolarDate.from_date().
    """

def lunar_to_solar(date: LunarDate) -> SolarDate:
    """Convert a lunar date to a solar date.

    Raises LunarError if the solar date falls outside years 1 to 9999.
    """

def leap_month(year: int) -> int | None:
    """Return the number of the month that a lunar year repeats, or None."""

def has_leap_month(year: int) -> bool:
    """Return whether a lunar year has a leap month."""

def lunar_month_days(year: int, month: int, is_leap_month: bool = False) -> int:
    """Return the number of days in a lunar month, 29 or 30 (28 for the
    twelfth month of lunar year 236).

    Raises LunarError if the year has no such month or leap month.
    """

def lunar_year_stem_branch(lunar_year: int) -> StemBranch:
    """Return the stem-branch of a lunar year, which begins at Chinese New Year.

    The year pillar of four_pillars_from_solar_date() begins at 立春 instead,
    unless told otherwise.
    """

def solar_term_on(date: SolarDate | datetime.date) -> SolarTerm | None:
    """Return the solar term that begins on a date, or None.

    Days are China Standard Time (UTC+8). Accepts a SolarDate or a datetime.date.
    """

def current_solar_term(date: SolarDate | datetime.date) -> tuple[SolarTerm, SolarTermDateTime]:
    """Return the solar term in effect on a date and when it began.

    A term that begins during the day counts for the whole day. Accepts a
    SolarDate or a datetime.date. Raises LunarError for 1 to 4 January of year 1,
    before the first supported term.
    """

def solar_term_datetime(year: int, term: SolarTerm) -> SolarTermDateTime:
    """Return when a solar term begins in a solar year from 1 to 9999.

    In some years before 1582 and after 9244, 小寒 falls in late December of the
    year before.
    """

def time_index(hour: int, minute: int) -> int:
    """Return the 时辰 index of a clock time, from 0 to 12.

    子时 is split in two: 0 is 00:00 to 00:59 and 12 is 23:00 to 23:59. Each index
    between covers two hours, so 1 is 01:00 to 02:59.
    """

def four_pillars_from_solar_date(
    date: SolarDate | datetime.date,
    time_index: int,
    *,
    year_divide: Literal["exact", "normal"] = "exact",
    month_divide: Literal["exact", "normal"] = "exact",
) -> FourPillars:
    """Return the four pillars of a solar date and a 时辰 index from time_index().

    year_divide is when the year pillar changes: 'exact' for the date of 立春, or
    'normal' for Chinese New Year. month_divide is when the month pillar changes:
    'exact' for the second each 节 begins, or 'normal' for lunar months. Index 12
    (23:00 to 23:59) counts as the next day. Accepts a SolarDate or a
    datetime.date.
    """
