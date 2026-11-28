"""ISO 8601 date parsing and formatting."""

from __future__ import annotations

from datetime import date, time, timedelta

from pisodate._pisodate import parse_date, strftime
from pisodate.duration import Duration
from pisodate.isostrf import DATE_EXT_COMPLETE


def date_isoformat(
    tdate: timedelta | Duration | time | date,
    format: str = DATE_EXT_COMPLETE,
    yeardigits: int = 4,
) -> str:
    """Format date strings using Date-Extended-Complete as default format."""
    return strftime(tdate, format, yeardigits)


__all__ = ["parse_date", "date_isoformat"]
