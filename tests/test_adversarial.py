"""Layer 2: Adversarial, UTF-8, bytes/bytearray, DoS, and edge-case tests."""

from __future__ import annotations

from datetime import date, datetime, time, timedelta
from typing import Any

import pisodate
import pytest
from pisodate import (
    UTC,
    FixedOffset,
    ISO8601Error,
    parse_date,
    parse_datetime,
    parse_duration,
    parse_time,
    parse_tzinfo,
)


@pytest.mark.parametrize(
    "fn, sample, expected",
    [
        (parse_date, "2024-05-18", date(2024, 5, 18)),
        (parse_time, "14:35:22Z", time(14, 35, 22, tzinfo=UTC)),
        (parse_datetime, "2024-05-18T14:35:22Z", datetime(2024, 5, 18, 14, 35, 22, tzinfo=UTC)),
        (parse_duration, "P1DT2H", timedelta(days=1, hours=2)),
    ],
)
def test_str_bytes_bytearray_inputs(fn: Any, sample: str, expected: Any) -> None:
    assert fn(sample) == expected
    assert fn(sample.encode("utf-8")) == expected
    assert fn(bytearray(sample.encode("utf-8"))) == expected


@pytest.mark.parametrize(
    "fn",
    [parse_date, parse_time, parse_datetime, parse_duration, parse_tzinfo],
)
def test_invalid_utf8_and_wrong_types(fn: Any) -> None:
    with pytest.raises(UnicodeDecodeError):
        fn(b"\xff\xfe\xfd")
    with pytest.raises(UnicodeDecodeError):
        fn(bytearray(b"2024-\x80-01"))
    with pytest.raises(TypeError):
        fn(12345)
    with pytest.raises(TypeError):
        fn(None)
    with pytest.raises(TypeError):
        fn(date(2024, 1, 1))


@pytest.mark.parametrize(
    "bad",
    [
        "",
        "\x00",
        "2024-05-18\x00",
        "2024-05-18\n",
        "2024-05-18 ",
        " 2024-05-18",
        "\x1f2024-05-18",
        "2024-05-18T12:00:00\ud800",
        "é" * 50,
    ],
)
def test_control_nul_and_whitespace_rejected(bad: str) -> None:
    for fn in (parse_date, parse_time, parse_datetime, parse_duration):
        with pytest.raises((ISO8601Error, ValueError)):
            fn(bad)


def test_long_dos_inputs_rejected_linearly() -> None:
    huge_digits = "1" * 100_000
    with pytest.raises(ISO8601Error):
        parse_date(huge_digits)
    with pytest.raises(ISO8601Error):
        parse_time(huge_digits)
    with pytest.raises(ISO8601Error):
        parse_datetime(huge_digits)
    with pytest.raises(ISO8601Error):
        parse_duration("P" + huge_digits + "X")
    # Valid huge integer duration parses fast without backtracking
    dur = parse_duration("PT" + "0" * 50_000 + "1S")
    assert dur == timedelta(seconds=1)


def test_negative_durations_and_bounds() -> None:
    assert parse_duration("-P1D") == timedelta(days=-1)
    assert parse_duration("-P1DT2H") == timedelta(days=-1, hours=-2)
    with pytest.raises(ISO8601Error):
        parse_duration("P-1D")
    with pytest.raises(ISO8601Error):
        parse_duration("P")
    assert parse_duration("PT") == timedelta(0)

    with pytest.raises(ValueError):
        parse_time("24:00:00")
    with pytest.raises(ValueError):
        parse_datetime("2024-01-01T24:00:00")
    with pytest.raises(ValueError):
        parse_date("0000-01-01")
    with pytest.raises(ValueError):
        parse_date("2023-02-29")


def test_tzinfo_equality_and_hashing() -> None:
    assert hash(UTC) == hash(pisodate.UTC)
    assert UTC == pisodate.UTC
    f1 = FixedOffset(2, 0, "+02:00")
    f2 = FixedOffset(2, 0, "+02:00")
    assert isinstance(hash(f1), int)
    assert f1 != f2
    assert time(12, 0, tzinfo=f1) == time(12, 0, tzinfo=f2)
    assert datetime(2024, 1, 1, 12, 0, tzinfo=f1) == datetime(2024, 1, 1, 12, 0, tzinfo=f2)
