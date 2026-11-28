"""ISO 8601 formatting constants and strftime implementation."""

from __future__ import annotations

from datetime import date, time, timedelta
from typing import Callable

from pisodate._pisodate import strftime
from pisodate.duration import Duration
from pisodate.isotzinfo import tz_isoformat

# Date specific format strings
DATE_BAS_COMPLETE = "%Y%m%d"
DATE_EXT_COMPLETE = "%Y-%m-%d"
DATE_BAS_WEEK_COMPLETE = "%YW%W%w"
DATE_EXT_WEEK_COMPLETE = "%Y-W%W-%w"
DATE_BAS_ORD_COMPLETE = "%Y%j"
DATE_EXT_ORD_COMPLETE = "%Y-%j"
DATE_BAS_WEEK = "%YW%W"
DATE_EXT_WEEK = "%Y-W%W"
DATE_BAS_MONTH = "%Y%m"
DATE_EXT_MONTH = "%Y-%m"
DATE_YEAR = "%Y"
DATE_CENTURY = "%C"

# Time specific format strings
TIME_BAS_COMPLETE = "%H%M%S"
TIME_EXT_COMPLETE = "%H:%M:%S"
TIME_BAS_MINUTE = "%H%M"
TIME_EXT_MINUTE = "%H:%M"
TIME_HOUR = "%H"

# Time zone formats
TZ_BAS = "%z"
TZ_EXT = "%Z"
TZ_HOUR = "%h"

# DateTime formats
DT_EXT_COMPLETE = DATE_EXT_COMPLETE + "T" + TIME_EXT_COMPLETE + TZ_EXT
DT_BAS_COMPLETE = DATE_BAS_COMPLETE + "T" + TIME_BAS_COMPLETE + TZ_BAS
DT_EXT_ORD_COMPLETE = DATE_EXT_ORD_COMPLETE + "T" + TIME_EXT_COMPLETE + TZ_EXT
DT_BAS_ORD_COMPLETE = DATE_BAS_ORD_COMPLETE + "T" + TIME_BAS_COMPLETE + TZ_BAS
DT_EXT_WEEK_COMPLETE = DATE_EXT_WEEK_COMPLETE + "T" + TIME_EXT_COMPLETE + TZ_EXT
DT_BAS_WEEK_COMPLETE = DATE_BAS_WEEK_COMPLETE + "T" + TIME_BAS_COMPLETE + TZ_BAS

# Duration formats
D_DEFAULT = "P%P"
D_WEEK = "P%p"
D_ALT_EXT = "P" + DATE_EXT_COMPLETE + "T" + TIME_EXT_COMPLETE
D_ALT_BAS = "P" + DATE_BAS_COMPLETE + "T" + TIME_BAS_COMPLETE
D_ALT_EXT_ORD = "P" + DATE_EXT_ORD_COMPLETE + "T" + TIME_EXT_COMPLETE
D_ALT_BAS_ORD = "P" + DATE_BAS_ORD_COMPLETE + "T" + TIME_BAS_COMPLETE

STRF_DT_MAP: dict[str, Callable[[time | date, int], str]] = {
    "%d": lambda tdt, yds: f"{tdt.day:02d}",  # type: ignore[union-attr]
    "%f": lambda tdt, yds: f"{tdt.microsecond:06d}",  # type: ignore[union-attr]
    "%H": lambda tdt, yds: f"{tdt.hour:02d}",  # type: ignore[union-attr]
    "%j": lambda tdt, yds: f"{tdt.toordinal() - date(tdt.year, 1, 1).toordinal() + 1:03d}",  # type: ignore[union-attr, operator]
    "%m": lambda tdt, yds: f"{tdt.month:02d}",  # type: ignore[union-attr]
    "%M": lambda tdt, yds: f"{tdt.minute:02d}",  # type: ignore[union-attr]
    "%S": lambda tdt, yds: f"{tdt.second:02d}",  # type: ignore[union-attr]
    "%w": lambda tdt, yds: f"{tdt.isoweekday():1d}",  # type: ignore[union-attr]
    "%W": lambda tdt, yds: f"{tdt.isocalendar()[1]:02d}",  # type: ignore[union-attr]
    "%Y": lambda tdt, yds: f"{'+' if yds != 4 else ''}{tdt.year:0{yds}d}",  # type: ignore[union-attr]
    "%C": lambda tdt, yds: f"{'+' if yds != 4 else ''}{int(tdt.year / 100):0{yds - 2}d}",  # type: ignore[union-attr]
    "%h": lambda tdt, yds: tz_isoformat(tdt, "%h"),  # type: ignore[arg-type]
    "%Z": lambda tdt, yds: tz_isoformat(tdt, "%Z"),  # type: ignore[arg-type]
    "%z": lambda tdt, yds: tz_isoformat(tdt, "%z"),  # type: ignore[arg-type]
    "%%": lambda tdt, yds: "%",
}

STRF_D_MAP: dict[str, Callable[[timedelta | Duration, int], str]] = {
    "%d": lambda tdt, yds: f"{tdt.days:02d}",
    "%f": lambda tdt, yds: f"{tdt.microseconds:06d}",
    "%H": lambda tdt, yds: f"{int(tdt.seconds / 60 / 60):02d}",
    "%m": lambda tdt, yds: f"{int(tdt.months):02d}",  # type: ignore[union-attr]
    "%M": lambda tdt, yds: f"{int((tdt.seconds / 60) % 60):02d}",
    "%S": lambda tdt, yds: f"{tdt.seconds % 60:02d}",
    "%W": lambda tdt, yds: f"{int(abs(tdt.days / 7)):02d}",
    "%Y": lambda tdt, yds: f"{'+' if yds != 4 else ''}{int(tdt.years):0{yds}d}",  # type: ignore[union-attr]
    "%C": lambda tdt, yds: f"{'+' if yds != 4 else ''}{int(tdt.years / 100):0{yds - 2}d}",  # type: ignore[union-attr]
    "%%": lambda tdt, yds: "%",
}

__all__ = [
    "DATE_BAS_COMPLETE",
    "DATE_EXT_COMPLETE",
    "DATE_BAS_WEEK_COMPLETE",
    "DATE_EXT_WEEK_COMPLETE",
    "DATE_BAS_ORD_COMPLETE",
    "DATE_EXT_ORD_COMPLETE",
    "DATE_BAS_WEEK",
    "DATE_EXT_WEEK",
    "DATE_BAS_MONTH",
    "DATE_EXT_MONTH",
    "DATE_YEAR",
    "DATE_CENTURY",
    "TIME_BAS_COMPLETE",
    "TIME_EXT_COMPLETE",
    "TIME_BAS_MINUTE",
    "TIME_EXT_MINUTE",
    "TIME_HOUR",
    "TZ_BAS",
    "TZ_EXT",
    "TZ_HOUR",
    "DT_EXT_COMPLETE",
    "DT_BAS_COMPLETE",
    "DT_EXT_ORD_COMPLETE",
    "DT_BAS_ORD_COMPLETE",
    "DT_EXT_WEEK_COMPLETE",
    "DT_BAS_WEEK_COMPLETE",
    "D_DEFAULT",
    "D_WEEK",
    "D_ALT_EXT",
    "D_ALT_BAS",
    "D_ALT_EXT_ORD",
    "D_ALT_BAS_ORD",
    "STRF_DT_MAP",
    "STRF_D_MAP",
    "strftime",
]
