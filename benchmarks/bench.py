"""Head-to-head microbenchmark comparing pisodate vs isodate."""

from __future__ import annotations

import datetime
import statistics
import timeit
from typing import Any, Callable

import isodate

import pisodate


def bench_one(
    name: str,
    ref_fn: Callable[[], Any],
    new_fn: Callable[[], Any],
    iters: int = 20000,
    runs: int = 5,
) -> tuple[float, float, float]:
    ref_times = [timeit.timeit(ref_fn, number=iters) / iters * 1e6 for _ in range(runs)]
    new_times = [timeit.timeit(new_fn, number=iters) / iters * 1e6 for _ in range(runs)]
    ref_med = statistics.median(ref_times)
    new_med = statistics.median(new_times)
    speedup = ref_med / new_med
    print(f"{name:28s} | isodate: {ref_med:6.3f} us | pisodate: {new_med:6.3f} us | {speedup:5.2f}x")
    return ref_med, new_med, speedup


def main() -> None:
    d_obj = datetime.date(2024, 5, 18)
    dt_obj = datetime.datetime(2024, 5, 18, 14, 35, 22, 123456, tzinfo=isodate.UTC)
    dt_obj_p = datetime.datetime(2024, 5, 18, 14, 35, 22, 123456, tzinfo=pisodate.UTC)
    td_obj = datetime.timedelta(days=1, hours=2, minutes=3, seconds=4, microseconds=500000)
    dur_ref = isodate.Duration(years=1, months=2, days=3, hours=4, minutes=5, seconds=6)
    dur_new = pisodate.Duration(years=1, months=2, days=3, hours=4, minutes=5, seconds=6)

    print("Benchmark                    | isodate          | pisodate         | Speedup")
    print("-" * 78)
    bench_one(
        "parse_date (extended)",
        lambda: isodate.parse_date("2024-05-18"),
        lambda: pisodate.parse_date("2024-05-18"),
    )
    bench_one(
        "parse_date (week)",
        lambda: isodate.parse_date("2024-W20-6"),
        lambda: pisodate.parse_date("2024-W20-6"),
    )
    bench_one(
        "parse_time (frac+tz)",
        lambda: isodate.parse_time("14:35:22.123456+02:00"),
        lambda: pisodate.parse_time("14:35:22.123456+02:00"),
    )
    bench_one(
        "parse_datetime (Z)",
        lambda: isodate.parse_datetime("2024-05-18T14:35:22.123456Z"),
        lambda: pisodate.parse_datetime("2024-05-18T14:35:22.123456Z"),
    )
    bench_one(
        "parse_datetime (+02:00)",
        lambda: isodate.parse_datetime("2024-05-18T14:35:22.123456+02:00"),
        lambda: pisodate.parse_datetime("2024-05-18T14:35:22.123456+02:00"),
    )
    bench_one(
        "parse_duration (timedelta)",
        lambda: isodate.parse_duration("P1DT2H3M4.5S"),
        lambda: pisodate.parse_duration("P1DT2H3M4.5S"),
    )
    bench_one(
        "parse_duration (Duration)",
        lambda: isodate.parse_duration("P1Y2M3DT4H5M6S"),
        lambda: pisodate.parse_duration("P1Y2M3DT4H5M6S"),
    )
    bench_one(
        "parse_tzinfo (+05:30)",
        lambda: isodate.parse_tzinfo("+05:30"),
        lambda: pisodate.parse_tzinfo("+05:30"),
    )
    bench_one(
        "date_isoformat",
        lambda: isodate.date_isoformat(d_obj),
        lambda: pisodate.date_isoformat(d_obj),
    )
    bench_one(
        "datetime_isoformat",
        lambda: isodate.datetime_isoformat(dt_obj),
        lambda: pisodate.datetime_isoformat(dt_obj_p),
    )
    bench_one(
        "duration_isoformat (td)",
        lambda: isodate.duration_isoformat(td_obj),
        lambda: pisodate.duration_isoformat(td_obj),
    )
    bench_one(
        "duration_isoformat (Dur)",
        lambda: isodate.duration_isoformat(dur_ref),
        lambda: pisodate.duration_isoformat(dur_new),
    )


if __name__ == "__main__":
    main()
