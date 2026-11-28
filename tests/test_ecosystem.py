"""Ecosystem edge-case tests collected from streamlink, python-zeep, and openapi-core."""

from __future__ import annotations

from datetime import date, datetime, time, timedelta, timezone

import pisodate
import pytest
from pisodate import (
    LOCAL,
    Duration,
    ISO8601Error,
    duration_isoformat,
    parse_date,
    parse_datetime,
    parse_duration,
    parse_time,
)
from pisodate.isodatetime import parse_datetime as sub_parse_datetime
from pisodate.tzinfo import UTC, FixedOffset


def test_streamlink_patterns() -> None:
    assert LOCAL is pisodate.tzinfo.LOCAL
    assert parse_datetime("2000-01-01T00:00:00Z") == datetime(
        2000, 1, 1, 0, 0, 0, tzinfo=timezone.utc
    )
    assert parse_datetime("2000-01-01T00:00:00+1245") == datetime(
        2000, 1, 1, 0, 0, 0, tzinfo=timezone(timedelta(hours=12, minutes=45))
    )
    with pytest.raises(ISO8601Error):
        parse_datetime("2000-01-01")
    with pytest.raises((ISO8601Error, ValueError)):
        parse_datetime("invalid-iso")
    dur = parse_duration("P1Y2M3DT4H5M6S")
    assert isinstance(dur, Duration)
    td = dur.totimedelta(start=datetime(2024, 1, 1, tzinfo=UTC))
    assert isinstance(td, timedelta)


def test_zeep_patterns() -> None:
    dur = parse_duration("P0Y1347M0D")
    assert isinstance(dur, Duration)
    assert duration_isoformat(dur) == "P1347M"
    assert parse_duration("P1,5D") == timedelta(days=1, seconds=43200)
    assert parse_time("21:14:42.120+0200") == time(
        21, 14, 42, 120000, tzinfo=FixedOffset(2, 0, "+0200")
    )
    assert parse_date("2016-03-04") == date(2016, 3, 4)
    with pytest.raises(ISO8601Error):
        parse_date("2016-03-04Z")


def test_openapi_core_patterns() -> None:
    assert sub_parse_datetime("2018-12-13T13:34:59+02:00") == datetime(
        2018, 12, 13, 13, 34, 59, tzinfo=FixedOffset(2)
    )
    assert sub_parse_datetime("2020-04-01T12:00:00Z") == datetime(2020, 4, 1, 12, 0, 0, tzinfo=UTC)
