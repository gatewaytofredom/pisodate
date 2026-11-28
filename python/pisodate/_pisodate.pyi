from __future__ import annotations

from datetime import date, datetime, time, timedelta, tzinfo

from pisodate.duration import Duration

__all__ = [
    "parse_date",
    "parse_time",
    "parse_datetime",
    "parse_tzinfo",
    "parse_duration",
    "tz_isoformat",
    "strftime",
    "duration_isoformat",
]

def parse_date(
    datestring: str | bytes | bytearray,
    yeardigits: int = 4,
    expanded: bool = False,
    defaultmonth: int = 1,
    defaultday: int = 1,
) -> date: ...
def parse_time(timestring: str | bytes | bytearray) -> time: ...
def parse_datetime(datetimestring: str | bytes | bytearray) -> datetime: ...
def parse_tzinfo(tzstring: str | bytes | bytearray) -> tzinfo | None: ...
def parse_duration(
    datestring: str | bytes | bytearray, as_timedelta_if_possible: bool = True
) -> timedelta | Duration: ...
def tz_isoformat(dt: datetime | time, format: str = "%Z") -> str: ...
def strftime(tdt: timedelta | Duration | time | date, format: str, yeardigits: int = 4) -> str: ...
def duration_isoformat(
    tduration: timedelta | Duration | time | date, format: str = "P%P"
) -> str: ...
