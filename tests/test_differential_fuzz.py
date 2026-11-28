"""Layer 1: Hypothesis differential fuzzing comparing pisodate against isodate."""

from __future__ import annotations

from datetime import date, datetime, time, timedelta
from typing import Callable

import isodate
import pisodate
from hypothesis import given, settings
from hypothesis import strategies as st


def _compare_call(fn_ref: Callable[[], object], fn_new: Callable[[], object]) -> None:
    ref_exc: BaseException | None = None
    ref_val: object = None
    try:
        ref_val = fn_ref()
    except BaseException as exc:
        ref_exc = exc

    if ref_exc is not None:
        try:
            new_val = fn_new()
        except BaseException as new_exc:
            if isinstance(ref_exc, isodate.ISO8601Error):
                assert isinstance(new_exc, pisodate.ISO8601Error), (
                    f"Expected ISO8601Error, got {type(new_exc)}: {new_exc}"
                )
            else:
                assert type(new_exc) is type(ref_exc), (
                    f"Expected {type(ref_exc)}, got {type(new_exc)}: {new_exc}"
                )
            return
        raise AssertionError(f"pisodate returned {new_val!r} while isodate raised {ref_exc!r}")

    new_val = fn_new()
    if isinstance(ref_val, isodate.Duration):
        assert isinstance(new_val, pisodate.Duration)
        assert new_val.years == ref_val.years
        assert new_val.months == ref_val.months
        assert new_val.tdelta == ref_val.tdelta
    elif isinstance(ref_val, isodate.FixedOffset):
        assert isinstance(new_val, pisodate.FixedOffset)
        assert new_val.utcoffset(None) == ref_val.utcoffset(None)
        assert new_val.tzname(None) == ref_val.tzname(None)
    elif ref_val is isodate.UTC:
        assert new_val is pisodate.UTC
    else:
        assert new_val == ref_val


# Structured ISO generators + arbitrary text
date_strings = st.one_of(
    st.dates().map(lambda d: d.strftime("%Y-%m-%d")),
    st.dates().map(lambda d: d.strftime("%Y%m%d")),
    st.dates().map(lambda d: d.strftime("%Y-%j")),
    st.dates().map(lambda d: d.strftime("%Y%j")),
    st.dates().map(
        lambda d: f"{d.isocalendar()[0]:04d}-W{d.isocalendar()[1]:02d}-{d.isocalendar()[2]}"
    ),
    st.dates().map(
        lambda d: f"{d.isocalendar()[0]:04d}W{d.isocalendar()[1]:02d}{d.isocalendar()[2]}"
    ),
    st.dates().map(lambda d: f"{d.isocalendar()[0]:04d}-W{d.isocalendar()[1]:02d}"),
    st.dates().map(lambda d: d.strftime("%Y-%m")),
    st.dates().map(lambda d: d.strftime("%Y%m")),
    st.dates().map(lambda d: d.strftime("%Y")),
    st.integers(min_value=1, max_value=99).map(lambda c: f"{c:02d}"),
    st.text(max_size=24),
)

tz_strings = st.one_of(
    st.just(""),
    st.just("Z"),
    st.tuples(
        st.sampled_from(["+", "-"]),
        st.integers(0, 23),
        st.integers(0, 59),
        st.sampled_from(["", ":", "bare"]),
    ).map(lambda t: f"{t[0]}{t[1]:02d}" if t[3] == "bare" else f"{t[0]}{t[1]:02d}{t[3]}{t[2]:02d}"),
    st.text(max_size=12),
)

time_strings = st.one_of(
    st.tuples(
        st.sampled_from(["", "T"]),
        st.times(),
        st.sampled_from([":", ""]),
        st.sampled_from(["", ".5", ",25", ".123456", ".1234567"]),
        st.sampled_from(["", "Z", "+02:00", "-0530", "+01"]),
    ).map(
        lambda x: f"{x[0]}{x[1].hour:02d}{x[2]}{x[1].minute:02d}{x[2]}{x[1].second:02d}{x[3]}{x[4]}"
    ),
    st.tuples(
        st.integers(0, 23),
        st.integers(0, 59),
        st.sampled_from([".5", ",8", ".1234"]),
        st.sampled_from(["", "Z", "+00:00"]),
    ).map(lambda x: f"{x[0]:02d}:{x[1]:02d}{x[2]}{x[3]}"),
    st.tuples(
        st.integers(0, 23),
        st.sampled_from(["", ".5", ",25", ".12345"]),
        st.sampled_from(["", "Z"]),
    ).map(lambda x: f"{x[0]:02d}{x[1]}{x[2]}"),
    st.text(max_size=24),
)

duration_strings = st.one_of(
    st.tuples(
        st.sampled_from(["", "+", "-"]),
        st.integers(0, 20),
        st.integers(0, 20),
        st.integers(0, 10),
        st.integers(0, 40),
        st.integers(0, 30),
        st.integers(0, 90),
        st.integers(0, 90),
        st.sampled_from(["", ".5", ",25", ".123456"]),
    ).map(lambda d: f"{d[0]}P{d[1]}Y{d[2]}M{d[3]}W{d[4]}DT{d[5]}H{d[6]}M{d[7]}{d[8]}S"),
    st.tuples(
        st.sampled_from(["", "-"]),
        st.integers(1, 500),
        st.sampled_from(["W", "D", "M", "Y"]),
    ).map(lambda d: f"{d[0]}P{d[1]}{d[2]}"),
    st.tuples(
        st.sampled_from(["", "-"]),
        st.integers(0, 100),
        st.sampled_from([".", ","]),
        st.integers(0, 999),
        st.sampled_from(["H", "M", "S", "D", "W"]),
    ).map(
        lambda d: (
            f"{d[0]}PT{d[1]}{d[2]}{d[3]}{d[4]}"
            if d[4] in ("H", "M", "S")
            else f"{d[0]}P{d[1]}{d[2]}{d[3]}{d[4]}"
        )
    ),
    st.text(max_size=32),
)


@given(s=date_strings)
@settings(max_examples=300)
def test_fuzz_parse_date(s: str) -> None:
    _compare_call(lambda: isodate.parse_date(s), lambda: pisodate.parse_date(s))


@given(
    s=st.one_of(
        st.dates().map(lambda d: d.strftime("+%06Y-%m-%d")),
        st.dates().map(lambda d: d.strftime("-%06Y-%m-%d")),
        st.dates().map(lambda d: d.strftime("+%06Y%m%d")),
        st.text(max_size=20),
    ),
    yd=st.sampled_from([4, 6]),
    exp=st.booleans(),
)
@settings(max_examples=150)
def test_fuzz_parse_date_expanded(s: str, yd: int, exp: bool) -> None:
    _compare_call(
        lambda: isodate.parse_date(s, yeardigits=yd, expanded=exp),
        lambda: pisodate.parse_date(s, yeardigits=yd, expanded=exp),
    )


@given(s=time_strings)
@settings(max_examples=300)
def test_fuzz_parse_time(s: str) -> None:
    _compare_call(lambda: isodate.parse_time(s), lambda: pisodate.parse_time(s))


@given(d=date_strings, t=time_strings, sep=st.sampled_from(["T", " ", "TT", ""]))
@settings(max_examples=300)
def test_fuzz_parse_datetime(d: str, t: str, sep: str) -> None:
    s = f"{d}{sep}{t}"
    _compare_call(lambda: isodate.parse_datetime(s), lambda: pisodate.parse_datetime(s))


@given(s=duration_strings, as_td=st.booleans())
@settings(max_examples=300)
def test_fuzz_parse_duration(s: str, as_td: bool) -> None:
    _compare_call(
        lambda: isodate.parse_duration(s, as_timedelta_if_possible=as_td),
        lambda: pisodate.parse_duration(s, as_timedelta_if_possible=as_td),
    )


@given(s=tz_strings)
@settings(max_examples=200)
def test_fuzz_parse_tzinfo(s: str) -> None:
    _compare_call(lambda: isodate.parse_tzinfo(s), lambda: pisodate.parse_tzinfo(s))


@given(
    dt=st.datetimes(min_value=datetime(1, 1, 1), max_value=datetime(9999, 12, 31)),
    tz_choice=st.sampled_from([None, "UTC", "+02:00", "-05:30"]),
    fmt=st.sampled_from(
        [
            pisodate.DT_EXT_COMPLETE,
            pisodate.DT_BAS_COMPLETE,
            pisodate.DT_EXT_ORD_COMPLETE,
            pisodate.DT_EXT_WEEK_COMPLETE,
            "%Y-%m-%dT%H:%M:%S.%f%Z",
        ]
    ),
)
@settings(max_examples=150)
def test_fuzz_strftime_datetime(dt: datetime, tz_choice: str | None, fmt: str) -> None:
    if tz_choice == "UTC":
        dt_ref = dt.replace(tzinfo=isodate.UTC)
        dt_new = dt.replace(tzinfo=pisodate.UTC)
    elif tz_choice == "+02:00":
        dt_ref = dt.replace(tzinfo=isodate.FixedOffset(2, 0, "+02:00"))
        dt_new = dt.replace(tzinfo=pisodate.FixedOffset(2, 0, "+02:00"))
    elif tz_choice == "-05:30":
        dt_ref = dt.replace(tzinfo=isodate.FixedOffset(-5, -30, "-05:30"))
        dt_new = dt.replace(tzinfo=pisodate.FixedOffset(-5, -30, "-05:30"))
    else:
        dt_ref = dt
        dt_new = dt
    assert pisodate.datetime_isoformat(dt_new, fmt) == isodate.datetime_isoformat(dt_ref, fmt)


@given(
    days=st.integers(-500, 500),
    seconds=st.integers(0, 86399),
    microseconds=st.integers(0, 999999),
    years=st.integers(-20, 20),
    months=st.integers(-20, 20),
)
@settings(max_examples=150)
def test_fuzz_duration_isoformat(
    days: int, seconds: int, microseconds: int, years: int, months: int
) -> None:
    td = timedelta(days=days, seconds=seconds, microseconds=microseconds)
    assert pisodate.duration_isoformat(td) == isodate.duration_isoformat(td)
    dur_ref = isodate.Duration(
        days=days, seconds=seconds, microseconds=microseconds, years=years, months=months
    )
    dur_new = pisodate.Duration(
        days=days, seconds=seconds, microseconds=microseconds, years=years, months=months
    )
    assert pisodate.duration_isoformat(dur_new) == isodate.duration_isoformat(dur_ref)


@given(d=st.dates(), t=st.times())
@settings(max_examples=100)
def test_fuzz_date_and_time_isoformat(d: date, t: time) -> None:
    assert pisodate.date_isoformat(d) == isodate.date_isoformat(d)
    assert pisodate.time_isoformat(t) == isodate.time_isoformat(t)
