"""This module provides datetime.tzinfo implementations compatible with isodate."""

from __future__ import annotations

import time
from datetime import datetime, timedelta, tzinfo
from typing import Literal

ZERO = timedelta(0)


class Utc(tzinfo):
    """Universal time coordinated time zone."""

    def utcoffset(self, dt: datetime | None) -> timedelta:
        """Return offset from UTC in minutes east of UTC, which is ZERO for UTC."""
        return ZERO

    def tzname(self, dt: datetime | None) -> Literal["UTC"]:
        """Return the time zone name corresponding to dt."""
        return "UTC"

    def dst(self, dt: datetime | None) -> timedelta:
        """Return the daylight saving time adjustment, which is ZERO for UTC."""
        return ZERO

    def __reduce__(self) -> tuple[object, tuple[()]]:
        """When unpickling a Utc object, return the singleton UTC instance."""
        return _Utc, ()


UTC = Utc()


def _Utc() -> Utc:
    """Helper function for unpickling a Utc object."""
    return UTC


class FixedOffset(tzinfo):
    """A class building tzinfo objects for fixed-offset time zones."""

    __slots__ = ("_FixedOffset__offset", "_FixedOffset__name")

    def __init__(
        self, offset_hours: float = 0, offset_minutes: float = 0, name: str = "UTC"
    ) -> None:
        self.__offset = timedelta(hours=offset_hours, minutes=offset_minutes)
        self.__name = name

    def utcoffset(self, dt: datetime | None) -> timedelta:
        """Return offset from UTC."""
        return self.__offset

    def tzname(self, dt: datetime | None) -> str:
        """Return the time zone name."""
        return self.__name

    def dst(self, dt: datetime | None) -> timedelta:
        """Return daylight saving time adjustment (ZERO)."""
        return ZERO

    def __repr__(self) -> str:
        """Return nicely formatted repr string."""
        return f"<FixedOffset {self.__name!r}>"


STDOFFSET = timedelta(seconds=-time.timezone)
DSTOFFSET = timedelta(seconds=-time.altzone) if time.daylight else STDOFFSET
DSTDIFF = DSTOFFSET - STDOFFSET


class LocalTimezone(tzinfo):
    """A class capturing the platform's idea of local time."""

    def utcoffset(self, dt: datetime | None) -> timedelta:
        """Return offset from UTC."""
        if self._isdst(dt):
            return DSTOFFSET
        return STDOFFSET

    def dst(self, dt: datetime | None) -> timedelta:
        """Return daylight saving offset."""
        if self._isdst(dt):
            return DSTDIFF
        return ZERO

    def tzname(self, dt: datetime | None) -> str:
        """Return the local time zone name."""
        return time.tzname[self._isdst(dt)]

    def _isdst(self, dt: datetime | None) -> bool:
        """Return True if DST is active for dt."""
        if dt is None:
            raise Exception("datetime object dt was None!")
        tt = (
            dt.year,
            dt.month,
            dt.day,
            dt.hour,
            dt.minute,
            dt.second,
            dt.weekday(),
            0,
            -1,
        )
        stamp = time.mktime(tt)
        local_tt = time.localtime(stamp)
        return local_tt.tm_isdst > 0


LOCAL = LocalTimezone()
