# pisodate

[![CI](https://github.com/gatewaytofredom/pisodate/actions/workflows/ci.yml/badge.svg)](https://github.com/gatewaytofredom/pisodate/actions/workflows/ci.yml)
[![PyPI](https://img.shields.io/pypi/v/pisodate.svg)](https://pypi.org/project/pisodate/)
[![Python Versions](https://img.shields.io/pypi/pyversions/pisodate.svg)](https://pypi.org/project/pisodate/)
[![License: BSD-3-Clause](https://img.shields.io/badge/License-BSD_3--Clause-blue.svg)](https://github.com/gatewaytofredom/pisodate/blob/main/LICENSE)

Fast drop-in replacement for `isodate` in Python, parsing and formatting ISO 8601 dates, times, datetimes, durations, and time zones up to 12x faster.

## Install

```bash
pip install pisodate
```

Prebuilt wheels are included for Linux, macOS, and Windows (Python 3.9+, no Rust toolchain needed).

## Usage

```python
import pisodate as isodate

dt = isodate.parse_datetime("2024-05-18T14:35:22.123456Z")
dur = isodate.parse_duration("P1Y2M3DT4H5M6S")
text = isodate.datetime_isoformat(dt)
```

All `isodate` submodules (`isoerror`, `isodates`, `isotime`, `isodatetime`, `isoduration`, `isotzinfo`, `duration`, `tzinfo`, `isostrf`) and constants (`UTC`, `FixedOffset`, `LOCAL`, `Duration`, `ISO8601Error`) are supported directly.

## Performance

| Workload | `isodate` (x86 / M4) | `pisodate` (x86-64 AVX2) | `pisodate` (Apple M4 NEON) |
|---|---:|---:|---:|
| `parse_date` (extended) | 1.520 us / 0.561 us | 0.379 us (4.01x) | 0.114 us (4.93x) |
| `parse_date` (week) | 3.081 us / 1.177 us | 0.253 us (12.20x) | 0.147 us (8.01x) |
| `parse_time` (frac+tz) | 5.612 us / 2.104 us | 1.240 us (4.53x) | 0.500 us (4.21x) |
| `parse_datetime` (`Z`) | 5.049 us / 2.144 us | 0.530 us (9.53x) | 0.175 us (12.26x) |
| `parse_duration` (`timedelta`) | 4.821 us / 2.458 us | 0.601 us (8.02x) | 0.265 us (9.26x) |
| `datetime_isoformat` | 4.933 us / 1.970 us | 1.060 us (4.65x) | 0.488 us (4.03x) |

## Under the hood

- Written in Rust (PyO3) with zero external runtime dependencies and runtime SIMD dispatch (AVX2 / SSE2 / ARM64 NEON)
- Compact `cp39-abi3` wheel with free-threaded Python support (`gil_used = false`) and PEP 561 type stubs (`py.typed`)

## License

BSD-3-Clause
