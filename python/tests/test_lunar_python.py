"""Cross-check against lunar_python, an independent implementation."""

import datetime

from lunar_python import Solar

from lunar_lite import solar_to_lunar


def test_every_day_1901_to_2100() -> None:
    """Both packages give the same lunar date for each of the 73,049 days.

    If this fails, report the dates and check them against a published calendar.
    Do not change lunar-lite only to match lunar_python.
    """
    mismatches = []
    date = datetime.date(1901, 1, 1)
    while date.year <= 2100:
        theirs = Solar.fromYmd(date.year, date.month, date.day).getLunar()
        # lunar_python writes a leap month as a negative number.
        expected = (theirs.getYear(), abs(theirs.getMonth()), theirs.getDay(), theirs.getMonth() < 0)
        ours = solar_to_lunar(date)
        actual = (ours.year, ours.month, ours.day, ours.is_leap_month)
        if actual != expected:
            mismatches.append(f"{date}: lunar-lite {actual}, lunar_python {expected}")
        date += datetime.timedelta(days=1)
    assert not mismatches, f"{len(mismatches)} days differ:\n" + "\n".join(mismatches)
