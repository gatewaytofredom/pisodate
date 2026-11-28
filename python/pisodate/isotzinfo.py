"""ISO 8601 time zone info parsing and formatting."""

from __future__ import annotations

import re

from pisodate._pisodate import parse_tzinfo, tz_isoformat
from pisodate.tzinfo import UTC, FixedOffset, Utc

TZ_REGEX = r"(?P<tzname>(Z|(?P<tzsign>[+-])(?P<tzhour>[0-9]{2})(:?(?P<tzmin>[0-9]{2}))?)?)"
TZ_RE = re.compile(TZ_REGEX)


def build_tzinfo(
    tzname: str | None, tzsign: str = "+", tzhour: float = 0, tzmin: float = 0
) -> FixedOffset | Utc | None:
    """Create a tzinfo instance according to given parameters."""
    if tzname is None or tzname == "":
        return None
    if tzname == "Z":
        return UTC
    tzsignum = -1 if tzsign == "-" else 1
    return FixedOffset(tzsignum * tzhour, tzsignum * tzmin, tzname)


__all__ = [
    "TZ_REGEX",
    "TZ_RE",
    "build_tzinfo",
    "parse_tzinfo",
    "tz_isoformat",
]
