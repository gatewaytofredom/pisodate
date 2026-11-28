"""Layer 4: 8-thread concurrency hammer test and 20k-iteration tracemalloc leak check."""

from __future__ import annotations

import gc
import tracemalloc
from concurrent.futures import ThreadPoolExecutor
from datetime import date, datetime, time, timedelta

import pisodate


def test_8_thread_concurrency() -> None:
    def worker(tid: int) -> None:
        for i in range(500):
            d = pisodate.parse_date("2024-05-18")
            assert d == date(2024, 5, 18)
            t = pisodate.parse_time("14:35:22.123456+02:00")
            assert t == time(14, 35, 22, 123456, tzinfo=pisodate.FixedOffset(2, 0, "+02:00"))
            dt = pisodate.parse_datetime("2024-05-18T14:35:22.123456Z")
            assert dt == datetime(2024, 5, 18, 14, 35, 22, 123456, tzinfo=pisodate.UTC)
            td = pisodate.parse_duration("P1DT2H3M4.5S")
            assert td == timedelta(days=1, hours=2, minutes=3, seconds=4, microseconds=500000)
            dur = pisodate.parse_duration("P1Y2M3DT4H5M6S")
            assert isinstance(dur, pisodate.Duration)
            assert pisodate.datetime_isoformat(dt) == "2024-05-18T14:35:22Z"
            assert (
                pisodate.datetime_isoformat(dt, "%Y-%m-%dT%H:%M:%S.%f%Z")
                == "2024-05-18T14:35:22.123456Z"
            )
            assert pisodate.duration_isoformat(dur) == "P1Y2M3DT4H5M6S"
            assert tid >= 0 and i >= 0

    with ThreadPoolExecutor(max_workers=8) as pool:
        futures = [pool.submit(worker, tid) for tid in range(8)]
        for f in futures:
            f.result()


def test_20k_tracemalloc_leak_check() -> None:
    # Warm up caches before snapshotting
    dt = pisodate.parse_datetime("2024-05-18T14:35:22.123456Z")
    dur = pisodate.parse_duration("P1Y2M3DT4H5M6S")
    assert dt is not None and dur is not None

    gc.collect()
    tracemalloc.start()
    snap1 = tracemalloc.take_snapshot()

    for _ in range(20_000):
        _ = pisodate.parse_date("2024-05-18")
        _ = pisodate.parse_time("14:35:22.123456+02:00")
        _ = pisodate.parse_datetime("2024-05-18T14:35:22.123456Z")
        _ = pisodate.parse_duration("P1DT2H3M4.5S")
        _ = pisodate.parse_duration("P1Y2M3DT4H5M6S")
        _ = pisodate.datetime_isoformat(dt)
        _ = pisodate.duration_isoformat(dur)

    gc.collect()
    snap2 = tracemalloc.take_snapshot()
    tracemalloc.stop()

    diffs = snap2.compare_to(snap1, "lineno")
    total_growth = sum(d.size_diff for d in diffs if d.size_diff > 0)
    assert total_growth < 256 * 1024, f"Unexpected memory growth: {total_growth} bytes"
