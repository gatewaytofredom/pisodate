"""ISO 8601 datetime parsing and formatting."""

from __future__ import annotations

from datetime import date, time, timedelta

from pisodate._pisodate import parse_datetime, strftime
from pisodate.duration import Duration
from pisodate.isostrf import DATE_EXT_COMPLETE, TIME_EXT_COMPLETE, TZ_EXT


def datetime_isoformat(
    tdt: timedelta | Duration | time | date,
    format: str = DATE_EXT_COMPLETE + "T" + TIME_EXT_COMPLETE + TZ_EXT,
) -> str:
    """Format datetime strings using Extended-Complete as default format."""
    return strftime(tdt, format)


__all__ = ["parse_datetime", "datetime_isoformat"]
