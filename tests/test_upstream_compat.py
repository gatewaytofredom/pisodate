"""Upstream isodate compatibility suite across all modules and formats."""

from __future__ import annotations

import pickle
import time as pytime
from datetime import date, datetime, time, timedelta
from typing import Any

import isodate
import pisodate
import pytest
from pisodate import (
    D_ALT_EXT,
    D_DEFAULT,
    D_WEEK,
    DATE_BAS_COMPLETE,
    DATE_BAS_MONTH,
    DATE_BAS_ORD_COMPLETE,
    DATE_BAS_WEEK,
    DATE_BAS_WEEK_COMPLETE,
    DATE_CENTURY,
    DATE_EXT_COMPLETE,
    DATE_EXT_MONTH,
    DATE_EXT_ORD_COMPLETE,
    DATE_EXT_WEEK,
    DATE_EXT_WEEK_COMPLETE,
    DATE_YEAR,
    DT_EXT_COMPLETE,
    LOCAL,
    TIME_BAS_COMPLETE,
    TIME_BAS_MINUTE,
    TIME_EXT_COMPLETE,
    TIME_EXT_MINUTE,
    TIME_HOUR,
    TZ_BAS,
    TZ_EXT,
    TZ_HOUR,
    UTC,
    Duration,
    FixedOffset,
    ISO8601Error,
    date_isoformat,
    datetime_isoformat,
    duration_isoformat,
    parse_date,
    parse_datetime,
    parse_duration,
    parse_time,
    parse_tzinfo,
    strftime,
    time_isoformat,
    tz_isoformat,
    tzinfo,
)

DATE_CASES: list[tuple[int, str, date | None, str]] = [
    (4, "19", date(1901, 1, 1), DATE_CENTURY),
    (4, "1985", date(1985, 1, 1), DATE_YEAR),
    (4, "1985-04", date(1985, 4, 1), DATE_EXT_MONTH),
    (4, "198504", date(1985, 4, 1), DATE_BAS_MONTH),
    (4, "1985-04-12", date(1985, 4, 12), DATE_EXT_COMPLETE),
    (4, "19850412", date(1985, 4, 12), DATE_BAS_COMPLETE),
    (4, "1985102", date(1985, 4, 12), DATE_BAS_ORD_COMPLETE),
    (4, "1985-102", date(1985, 4, 12), DATE_EXT_ORD_COMPLETE),
    (4, "1985W155", date(1985, 4, 12), DATE_BAS_WEEK_COMPLETE),
    (4, "1985-W15-5", date(1985, 4, 12), DATE_EXT_WEEK_COMPLETE),
    (4, "1985W15", date(1985, 4, 8), DATE_BAS_WEEK),
    (4, "1985-W15", date(1985, 4, 8), DATE_EXT_WEEK),
    (4, "1989-W15", date(1989, 4, 10), DATE_EXT_WEEK),
    (4, "1989-W15-5", date(1989, 4, 14), DATE_EXT_WEEK_COMPLETE),
    (4, "1-W1-1", None, DATE_BAS_WEEK_COMPLETE),
    (6, "+0019", date(1901, 1, 1), DATE_CENTURY),
    (6, "+001985", date(1985, 1, 1), DATE_YEAR),
    (6, "+001985-04", date(1985, 4, 1), DATE_EXT_MONTH),
    (6, "+001985-04-12", date(1985, 4, 12), DATE_EXT_COMPLETE),
    (6, "+0019850412", date(1985, 4, 12), DATE_BAS_COMPLETE),
    (6, "+001985102", date(1985, 4, 12), DATE_BAS_ORD_COMPLETE),
    (6, "+001985-102", date(1985, 4, 12), DATE_EXT_ORD_COMPLETE),
    (6, "+001985W155", date(1985, 4, 12), DATE_BAS_WEEK_COMPLETE),
    (6, "+001985-W15-5", date(1985, 4, 12), DATE_EXT_WEEK_COMPLETE),
    (6, "+001985W15", date(1985, 4, 8), DATE_BAS_WEEK),
    (6, "+001985-W15", date(1985, 4, 8), DATE_EXT_WEEK),
]


@pytest.mark.parametrize("yeardigits, datestring, expected, fmt", DATE_CASES)
def test_date_parse_and_format(
    yeardigits: int, datestring: str, expected: date | None, fmt: str
) -> None:
    if expected is None:
        with pytest.raises(ISO8601Error):
            parse_date(datestring, yeardigits)
        with pytest.raises(AttributeError):
            date_isoformat(expected, fmt, yeardigits)  # type: ignore[arg-type]
    else:
        assert parse_date(datestring, yeardigits) == expected
        assert date_isoformat(expected, fmt, yeardigits) == datestring


TIME_CASES: list[tuple[str, time | None, str | None]] = [
    ("232050", time(23, 20, 50), TIME_BAS_COMPLETE + TZ_BAS),
    ("23:20:50", time(23, 20, 50), TIME_EXT_COMPLETE + TZ_EXT),
    ("2320", time(23, 20), TIME_BAS_MINUTE),
    ("23:20", time(23, 20), TIME_EXT_MINUTE),
    ("23", time(23), TIME_HOUR),
    ("232050,5", time(23, 20, 50, 500000), None),
    ("23:20:50.5", time(23, 20, 50, 500000), None),
    ("15:33:42.123456", time(15, 33, 42, 123456), None),
    ("15:33:42.1234564", time(15, 33, 42, 123456), None),
    ("15:33:42.1234557", time(15, 33, 42, 123455), None),
    ("10:59:59.9999999Z", time(10, 59, 59, 999999, tzinfo=UTC), None),
    ("2320,8", time(23, 20, 48), None),
    ("23:20,8", time(23, 20, 48), None),
    ("23,3", time(23, 18), None),
    ("232030Z", time(23, 20, 30, tzinfo=UTC), TIME_BAS_COMPLETE + TZ_BAS),
    ("2320Z", time(23, 20, tzinfo=UTC), TIME_BAS_MINUTE + TZ_BAS),
    ("23Z", time(23, tzinfo=UTC), TIME_HOUR + TZ_BAS),
    ("23:20:30Z", time(23, 20, 30, tzinfo=UTC), TIME_EXT_COMPLETE + TZ_EXT),
    ("23:20Z", time(23, 20, tzinfo=UTC), TIME_EXT_MINUTE + TZ_EXT),
    (
        "152746+0100",
        time(15, 27, 46, tzinfo=FixedOffset(1, 0, "+0100")),
        TIME_BAS_COMPLETE + TZ_BAS,
    ),
    (
        "152746-0500",
        time(15, 27, 46, tzinfo=FixedOffset(-5, 0, "-0500")),
        TIME_BAS_COMPLETE + TZ_BAS,
    ),
    (
        "152746+01",
        time(15, 27, 46, tzinfo=FixedOffset(1, 0, "+01:00")),
        TIME_BAS_COMPLETE + TZ_HOUR,
    ),
    (
        "152746-05",
        time(15, 27, 46, tzinfo=FixedOffset(-5, 0, "-05:00")),
        TIME_BAS_COMPLETE + TZ_HOUR,
    ),
    (
        "15:27:46+01:00",
        time(15, 27, 46, tzinfo=FixedOffset(1, 0, "+01:00")),
        TIME_EXT_COMPLETE + TZ_EXT,
    ),
    (
        "15:27:46-05:00",
        time(15, 27, 46, tzinfo=FixedOffset(-5, 0, "-05:00")),
        TIME_EXT_COMPLETE + TZ_EXT,
    ),
    (
        "15:27:46+01",
        time(15, 27, 46, tzinfo=FixedOffset(1, 0, "+01:00")),
        TIME_EXT_COMPLETE + TZ_HOUR,
    ),
    (
        "15:27:46-05",
        time(15, 27, 46, tzinfo=FixedOffset(-5, 0, "-05:00")),
        TIME_EXT_COMPLETE + TZ_HOUR,
    ),
    (
        "15:27:46-05:30",
        time(15, 27, 46, tzinfo=FixedOffset(-5, -30, "-05:30")),
        TIME_EXT_COMPLETE + TZ_EXT,
    ),
    (
        "15:27:46-0545",
        time(15, 27, 46, tzinfo=FixedOffset(-5, -45, "-0545")),
        TIME_EXT_COMPLETE + TZ_BAS,
    ),
    ("1:17:30", None, TIME_EXT_COMPLETE),
]


@pytest.mark.parametrize("timestring, expectation, fmt", TIME_CASES)
def test_time_parse_and_format(timestring: str, expectation: time | None, fmt: str | None) -> None:
    if expectation is None:
        with pytest.raises(ISO8601Error):
            parse_time(timestring)
        with pytest.raises(AttributeError):
            time_isoformat(expectation, fmt or TIME_EXT_COMPLETE)  # type: ignore[arg-type]
    else:
        assert parse_time(timestring) == expectation
        if fmt is not None:
            assert time_isoformat(expectation, fmt) == timestring


DATETIME_CASES: list[tuple[str, datetime | None, str, str]] = [
    (
        "19850412T1015",
        datetime(1985, 4, 12, 10, 15),
        DATE_BAS_COMPLETE + "T" + TIME_BAS_MINUTE,
        "19850412T1015",
    ),
    (
        "1985-04-12T10:15",
        datetime(1985, 4, 12, 10, 15),
        DATE_EXT_COMPLETE + "T" + TIME_EXT_MINUTE,
        "1985-04-12T10:15",
    ),
    (
        "1985102T1015Z",
        datetime(1985, 4, 12, 10, 15, tzinfo=UTC),
        DATE_BAS_ORD_COMPLETE + "T" + TIME_BAS_MINUTE + TZ_BAS,
        "1985102T1015Z",
    ),
    (
        "1985-102T10:15Z",
        datetime(1985, 4, 12, 10, 15, tzinfo=UTC),
        DATE_EXT_ORD_COMPLETE + "T" + TIME_EXT_MINUTE + TZ_EXT,
        "1985-102T10:15Z",
    ),
    (
        "1985W155T1015+0400",
        datetime(1985, 4, 12, 10, 15, tzinfo=FixedOffset(4, 0, "+0400")),
        DATE_BAS_WEEK_COMPLETE + "T" + TIME_BAS_MINUTE + TZ_BAS,
        "1985W155T1015+0400",
    ),
    (
        "1985-W15-5T10:15+04",
        datetime(1985, 4, 12, 10, 15, tzinfo=FixedOffset(4, 0, "+0400")),
        DATE_EXT_WEEK_COMPLETE + "T" + TIME_EXT_MINUTE + TZ_HOUR,
        "1985-W15-5T10:15+04",
    ),
    (
        "1985-W15-5T10:15-0430",
        datetime(1985, 4, 12, 10, 15, tzinfo=FixedOffset(-4, -30, "-0430")),
        DATE_EXT_WEEK_COMPLETE + "T" + TIME_EXT_MINUTE + TZ_BAS,
        "1985-W15-5T10:15-0430",
    ),
    (
        "1985-W15-5T10:15+04:45",
        datetime(1985, 4, 12, 10, 15, tzinfo=FixedOffset(4, 45, "+04:45")),
        DATE_EXT_WEEK_COMPLETE + "T" + TIME_EXT_MINUTE + TZ_EXT,
        "1985-W15-5T10:15+04:45",
    ),
    (
        "20110410T101225.123000Z",
        datetime(2011, 4, 10, 10, 12, 25, 123000, tzinfo=UTC),
        DATE_BAS_COMPLETE + "T" + TIME_BAS_COMPLETE + ".%f" + TZ_BAS,
        "20110410T101225.123000Z",
    ),
    (
        "2012-10-12T08:29:46.069178Z",
        datetime(2012, 10, 12, 8, 29, 46, 69178, tzinfo=UTC),
        DATE_EXT_COMPLETE + "T" + TIME_EXT_COMPLETE + ".%f" + TZ_BAS,
        "2012-10-12T08:29:46.069178Z",
    ),
    (
        "2012-10-30T08:55:22.1234567Z",
        datetime(2012, 10, 30, 8, 55, 22, 123456, tzinfo=UTC),
        DATE_EXT_COMPLETE + "T" + TIME_EXT_COMPLETE + ".%f" + TZ_BAS,
        "2012-10-30T08:55:22.123456Z",
    ),
    (
        "2014-08-18 14:55:22.123456Z",
        None,
        DATE_EXT_COMPLETE + "T" + TIME_EXT_COMPLETE + ".%f" + TZ_BAS,
        "2014-08-18T14:55:22.123456Z",
    ),
]


@pytest.mark.parametrize("datetimestring, expected, fmt, output", DATETIME_CASES)
def test_datetime_parse_and_format(
    datetimestring: str, expected: datetime | None, fmt: str, output: str
) -> None:
    if expected is None:
        with pytest.raises(ISO8601Error):
            parse_datetime(datetimestring)
        with pytest.raises(AttributeError):
            datetime_isoformat(expected, fmt)  # type: ignore[arg-type]
    else:
        assert parse_datetime(datetimestring) == expected
        assert datetime_isoformat(expected, fmt) == output


DURATION_CASES: list[tuple[str, Duration | timedelta, str, str | None]] = [
    ("P18Y9M4DT11H9M8S", Duration(4, 8, 0, 0, 9, 11, 0, 9, 18), D_DEFAULT, None),
    ("P2W", timedelta(weeks=2), D_WEEK, None),
    ("P3Y6M4DT12H30M5S", Duration(4, 5, 0, 0, 30, 12, 0, 6, 3), D_DEFAULT, None),
    ("P23DT23H", timedelta(hours=23, days=23), D_DEFAULT, None),
    ("P4Y", Duration(years=4), D_DEFAULT, None),
    ("P1M", Duration(months=1), D_DEFAULT, None),
    ("PT1M", timedelta(minutes=1), D_DEFAULT, None),
    ("P0.5Y", Duration(years=0.5), D_DEFAULT, None),
    ("PT36H", timedelta(hours=36), D_DEFAULT, "P1DT12H"),
    ("P1DT12H", timedelta(days=1, hours=12), D_DEFAULT, None),
    ("+P11D", timedelta(days=11), D_DEFAULT, "P11D"),
    ("-P2W", timedelta(weeks=-2), D_WEEK, None),
    ("-P2.2W", timedelta(weeks=-2.2), D_DEFAULT, "-P15DT9H36M"),
    ("PT22.22S", timedelta(seconds=22.22), "PT%S.%fS", "PT22.220000S"),
    ("-P2Y", Duration(years=-2), D_DEFAULT, None),
    ("-P3Y6M4DT12H30M5S", Duration(-4, -5, 0, 0, -30, -12, 0, -6, -3), D_DEFAULT, None),
    ("-P1DT2H3M4S", timedelta(days=-1, hours=-2, minutes=-3, seconds=-4), D_DEFAULT, None),
    ("P0018-09-04T11:09:08", Duration(4, 8, 0, 0, 9, 11, 0, 9, 18), D_ALT_EXT, None),
]


@pytest.mark.parametrize("durstr, expected, fmt, altstr", DURATION_CASES)
def test_duration_parse_and_format(
    durstr: str, expected: Duration | timedelta, fmt: str, altstr: str | None
) -> None:
    assert parse_duration(durstr) == expected
    assert duration_isoformat(expected, fmt) == (altstr or durstr)


def test_duration_math_and_totimedelta() -> None:
    assert date(2000, 2, 29) + Duration(years=1) == date(2001, 2, 28)
    assert date(2000, 4, 1) + Duration(years=-1, months=-1, days=-1) == date(1999, 2, 28)
    assert Duration(years=1, months=2, days=10).totimedelta(datetime(1998, 2, 25)) == timedelta(434)
    assert Duration(years=1, months=2, days=10).totimedelta(datetime(2000, 2, 25)) == timedelta(435)
    assert Duration(years=1, months=1) * 3 == Duration(years=3, months=3)
    assert -Duration(years=1, months=1) == Duration(months=-13)
    assert Duration(years=1, months=1) == Duration(months=13)
    assert Duration(days=1) == timedelta(days=1)
    assert Duration(years=1) != timedelta(days=365)


def test_strftime_local_and_pickle(monkeypatch: pytest.MonkeyPatch) -> None:
    localtime_orig = pytime.localtime

    def localtime_mock(secs: float) -> pytime.struct_time:
        tt = localtime_orig(secs)
        dst = 1 if tt.tm_year < 2000 else 0
        return pytime.struct_time(
            (
                tt.tm_year,
                tt.tm_mon,
                tt.tm_mday,
                tt.tm_hour,
                tt.tm_min,
                tt.tm_sec,
                tt.tm_wday,
                tt.tm_yday,
                dst,
            )
        )

    monkeypatch.setattr(pytime, "localtime", localtime_mock)
    monkeypatch.setattr(tzinfo, "STDOFFSET", timedelta(seconds=36000))
    monkeypatch.setattr(tzinfo, "DSTOFFSET", timedelta(seconds=39600))
    monkeypatch.setattr(tzinfo, "DSTDIFF", tzinfo.DSTOFFSET - tzinfo.STDOFFSET)

    assert strftime(datetime(2012, 12, 25, 13, 30, 0, 0, LOCAL), DT_EXT_COMPLETE) == (
        "2012-12-25T13:30:00+10:00"
    )
    assert strftime(datetime(1999, 12, 25, 13, 30, 0, 0, LOCAL), DT_EXT_COMPLETE) == (
        "1999-12-25T13:30:00+11:00"
    )

    dti = parse_datetime("2012-10-26T09:33+00:00")
    dur = Duration(10, 10, years=10, months=10)
    for proto in range(0, pickle.HIGHEST_PROTOCOL + 1):
        assert dti == pickle.loads(pickle.dumps(dti, proto))
        assert dur == pickle.loads(pickle.dumps(dur, proto))
    assert UTC is pickle.loads(pickle.dumps(UTC))


def test_submodule_api_parity() -> None:
    assert set(pisodate.__all__) == set(isodate.__all__)
    assert parse_tzinfo("Z") is UTC
    assert parse_tzinfo("") is None
    assert tz_isoformat(datetime(2024, 1, 1, tzinfo=UTC)) == "Z"
    assert tz_isoformat(datetime(2024, 1, 1)) == ""
    fo = parse_tzinfo("+05:30")
    assert isinstance(fo, FixedOffset)
    assert fo.utcoffset(None) == timedelta(hours=5, minutes=30)
    assert issubclass(ISO8601Error, ValueError)
    # Verify submodule objects are accessible identically
    import importlib

    submods = {
        name: importlib.import_module(f"pisodate.{name}")
        for name in (
            "duration",
            "isodates",
            "isodatetime",
            "isoduration",
            "isoerror",
            "isostrf",
            "isotime",
            "isotzinfo",
            "tzinfo",
        )
    }

    objs: list[Any] = [
        submods["duration"].Duration,
        submods["isodates"].parse_date,
        submods["isodatetime"].parse_datetime,
        submods["isoduration"].parse_duration,
        submods["isoerror"].ISO8601Error,
        submods["isostrf"].strftime,
        submods["isotime"].parse_time,
        submods["isotzinfo"].parse_tzinfo,
        submods["tzinfo"].UTC,
        submods["tzinfo"].FixedOffset,
        submods["tzinfo"].LOCAL,
    ]
    assert all(obj is not None for obj in objs)
