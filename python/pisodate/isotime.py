"""ISO 8601 time parsing and formatting."""

from __future__ import annotations

from datetime import date, time, timedelta

from pisodate._pisodate import parse_time, strftime
from pisodate.duration import Duration
from pisodate.isostrf import TIME_EXT_COMPLETE, TZ_EXT


def time_isoformat(
    ttime: timedelta | Duration | time | date,
    format: str = TIME_EXT_COMPLETE + TZ_EXT,
) -> str:
    """Format time strings using Time-Extended-Complete with extended TZ as default."""
    return strftime(ttime, format)


__all__ = ["parse_time", "time_isoformat"]
