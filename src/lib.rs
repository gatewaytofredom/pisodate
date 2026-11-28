//! PyO3 bindings for `pisodate._pisodate`.

mod format;
mod parse;
mod simd;

use std::borrow::Cow;

use pyo3::exceptions::{PyTypeError, PyUnicodeDecodeError, PyValueError};
use pyo3::prelude::*;
use pyo3::sync::PyOnceLock;
use pyo3::types::{PyByteArray, PyBytes, PyString, PyType};

use crate::format::{duration_isoformat_impl, strfdt_impl, strfduration_impl, tz_isoformat_impl};
use crate::parse::{
    parse_date_bytes, parse_datetime_bytes, parse_duration_bytes, parse_time_bytes, parse_tz_bytes,
    ParseError, ParsedDuration, TzSpec,
};

static DATE_CLS: PyOnceLock<Py<PyType>> = PyOnceLock::new();
static TIME_CLS: PyOnceLock<Py<PyType>> = PyOnceLock::new();
static DATETIME_CLS: PyOnceLock<Py<PyType>> = PyOnceLock::new();
static TIMEDELTA_CLS: PyOnceLock<Py<PyType>> = PyOnceLock::new();
static DECIMAL_CLS: PyOnceLock<Py<PyType>> = PyOnceLock::new();
static ISOERROR_CLS: PyOnceLock<Py<PyType>> = PyOnceLock::new();
static DURATION_CLS: PyOnceLock<Py<PyType>> = PyOnceLock::new();
static FIXEDOFFSET_CLS: PyOnceLock<Py<PyType>> = PyOnceLock::new();
static UTC_OBJ: PyOnceLock<Py<PyAny>> = PyOnceLock::new();
static DECIMAL_ZERO: PyOnceLock<Py<PyAny>> = PyOnceLock::new();

fn get_date_cls(py: Python<'_>) -> PyResult<&Bound<'_, PyType>> {
    DATE_CLS
        .get_or_try_init(py, || {
            let m = py.import("datetime")?;
            let cls = m.getattr("date")?.cast_into::<PyType>()?;
            Ok(cls.unbind())
        })
        .map(|p| p.bind(py))
}

fn get_time_cls(py: Python<'_>) -> PyResult<&Bound<'_, PyType>> {
    TIME_CLS
        .get_or_try_init(py, || {
            let m = py.import("datetime")?;
            let cls = m.getattr("time")?.cast_into::<PyType>()?;
            Ok(cls.unbind())
        })
        .map(|p| p.bind(py))
}

fn get_datetime_cls(py: Python<'_>) -> PyResult<&Bound<'_, PyType>> {
    DATETIME_CLS
        .get_or_try_init(py, || {
            let m = py.import("datetime")?;
            let cls = m.getattr("datetime")?.cast_into::<PyType>()?;
            Ok(cls.unbind())
        })
        .map(|p| p.bind(py))
}

fn get_timedelta_cls(py: Python<'_>) -> PyResult<&Bound<'_, PyType>> {
    TIMEDELTA_CLS
        .get_or_try_init(py, || {
            let m = py.import("datetime")?;
            let cls = m.getattr("timedelta")?.cast_into::<PyType>()?;
            Ok(cls.unbind())
        })
        .map(|p| p.bind(py))
}

fn get_decimal_cls(py: Python<'_>) -> PyResult<&Bound<'_, PyType>> {
    DECIMAL_CLS
        .get_or_try_init(py, || {
            let m = py.import("decimal")?;
            let cls = m.getattr("Decimal")?.cast_into::<PyType>()?;
            Ok(cls.unbind())
        })
        .map(|p| p.bind(py))
}

fn get_decimal_zero(py: Python<'_>) -> PyResult<&Bound<'_, PyAny>> {
    DECIMAL_ZERO
        .get_or_try_init(py, || {
            let cls = get_decimal_cls(py)?;
            Ok(cls.call1((0,))?.unbind())
        })
        .map(|p| p.bind(py))
}

fn get_isoerror_cls(py: Python<'_>) -> PyResult<&Bound<'_, PyType>> {
    ISOERROR_CLS
        .get_or_try_init(py, || {
            let m = py.import("pisodate.isoerror")?;
            let cls = m.getattr("ISO8601Error")?.cast_into::<PyType>()?;
            Ok(cls.unbind())
        })
        .map(|p| p.bind(py))
}

fn get_duration_cls(py: Python<'_>) -> PyResult<&Bound<'_, PyType>> {
    DURATION_CLS
        .get_or_try_init(py, || {
            let m = py.import("pisodate.duration")?;
            let cls = m.getattr("Duration")?.cast_into::<PyType>()?;
            Ok(cls.unbind())
        })
        .map(|p| p.bind(py))
}

fn get_fixedoffset_cls(py: Python<'_>) -> PyResult<&Bound<'_, PyType>> {
    FIXEDOFFSET_CLS
        .get_or_try_init(py, || {
            let m = py.import("pisodate.tzinfo")?;
            let cls = m.getattr("FixedOffset")?.cast_into::<PyType>()?;
            Ok(cls.unbind())
        })
        .map(|p| p.bind(py))
}

fn get_utc_obj(py: Python<'_>) -> PyResult<&Bound<'_, PyAny>> {
    UTC_OBJ
        .get_or_try_init(py, || {
            let m = py.import("pisodate.tzinfo")?;
            let utc = m.getattr("UTC")?;
            Ok(utc.unbind())
        })
        .map(|p| p.bind(py))
}

/// Zero-copy borrow of `str | bytes | bytearray` as `Cow<'_, str>`, raising `UnicodeDecodeError`
/// on invalid UTF-8 and `TypeError` on non-string/bytes inputs.
fn extract_utf8_cow<'a>(py: Python<'_>, obj: &'a Bound<'_, PyAny>) -> PyResult<Cow<'a, str>> {
    if let Ok(s) = obj.cast::<PyString>() {
        return s.to_cow();
    }
    if let Ok(b) = obj.cast::<PyBytes>() {
        let raw = b.as_bytes();
        return match std::str::from_utf8(raw) {
            Ok(s) => Ok(Cow::Borrowed(s)),
            Err(err) => {
                let exc = PyUnicodeDecodeError::new_utf8(py, raw, err)?;
                Err(PyErr::from_value(exc.into_any()))
            }
        };
    }
    if let Ok(ba) = obj.cast::<PyByteArray>() {
        // SAFETY: `ba.as_bytes()` is valid while holding the GIL; we copy into `Owned` before
        // returning so no borrow outlives the bytearray buffer.
        let owned = unsafe { ba.as_bytes().to_vec() };
        return match std::str::from_utf8(&owned) {
            Ok(_) => {
                // SAFETY: `std::str::from_utf8` succeeded on `owned`.
                let s = unsafe { String::from_utf8_unchecked(owned) };
                Ok(Cow::Owned(s))
            }
            Err(err) => {
                let exc = PyUnicodeDecodeError::new_utf8(py, &owned, err)?;
                Err(PyErr::from_value(exc.into_any()))
            }
        };
    }
    Err(PyTypeError::new_err(format!(
        "Expecting str, bytes, or bytearray, got {:?}",
        obj.get_type().name()?
    )))
}

fn parse_err_to_py(py: Python<'_>, err: ParseError) -> PyErr {
    match err {
        ParseError::Iso(msg) => match get_isoerror_cls(py) {
            Ok(cls) => PyErr::from_type(cls.clone(), msg),
            Err(e) => e,
        },
        ParseError::Value(msg) => PyValueError::new_err(msg),
    }
}

fn tz_to_py(py: Python<'_>, tz: TzSpec, src: &str) -> PyResult<Py<PyAny>> {
    match tz {
        TzSpec::None => Ok(py.None()),
        TzSpec::Utc => Ok(get_utc_obj(py)?.clone().unbind()),
        TzSpec::Offset {
            hours,
            minutes,
            name_start,
            name_len,
        } => {
            let name = &src[name_start..name_start + name_len];
            let cls = get_fixedoffset_cls(py)?;
            Ok(cls.call1((hours, minutes, name))?.unbind())
        }
    }
}

fn span_to_decimal(
    py: Python<'_>,
    src: &str,
    span: Option<crate::parse::Span>,
) -> PyResult<Py<PyAny>> {
    match span {
        None => Ok(get_decimal_zero(py)?.clone().unbind()),
        Some(sp) => {
            let slice = &src[sp.start..sp.end];
            let cls = get_decimal_cls(py)?;
            if slice.contains(',') {
                let normalized = slice.replace(',', ".");
                Ok(cls.call1((normalized,))?.unbind())
            } else {
                Ok(cls.call1((slice,))?.unbind())
            }
        }
    }
}

#[inline]
fn parse_exact_micros_from_simple_secs(s: &str) -> Option<(i64, i64)> {
    // Handles integer or fractional seconds with <= 6 fractional digits without float rounding loss.
    let bytes = s.as_bytes();
    let mut dot_pos = None;
    for (i, &c) in bytes.iter().enumerate() {
        if c == b'.' || c == b',' {
            dot_pos = Some(i);
            break;
        }
    }
    match dot_pos {
        None => {
            if bytes.len() > 12 {
                return None;
            }
            let secs = s.parse::<i64>().ok()?;
            Some((secs, 0))
        }
        Some(idx) => {
            let int_part = &bytes[..idx];
            let frac_part = &bytes[idx + 1..];
            if int_part.len() > 12 || frac_part.len() > 6 {
                return None;
            }
            let int_str = std::str::from_utf8(int_part).ok()?;
            let secs = int_str.parse::<i64>().ok()?;
            let mut us = 0i64;
            let mut scale = 100_000i64;
            for &c in frac_part {
                us += ((c - b'0') as i64) * scale;
                scale /= 10;
            }
            Some((secs, us))
        }
    }
}

struct TdArgs {
    neg: bool,
    weeks_f: f64,
    days_f: f64,
    hours_f: f64,
    minutes_f: f64,
    seconds_f: f64,
    weeks_span: Option<crate::parse::Span>,
    days_span: Option<crate::parse::Span>,
    hours_span: Option<crate::parse::Span>,
    minutes_span: Option<crate::parse::Span>,
    seconds_span: Option<crate::parse::Span>,
}

fn build_timedelta(py: Python<'_>, src: &str, args: &TdArgs) -> PyResult<Py<PyAny>> {
    let td_cls = get_timedelta_cls(py)?;

    // Fast exact integer path when all present components are clean integers (except <=6-digit seconds).
    let int_only = |sp: Option<crate::parse::Span>| -> Option<i64> {
        match sp {
            None => Some(0),
            Some(s) => {
                let sl = &src[s.start..s.end];
                if sl.len() > 9 || sl.contains('.') || sl.contains(',') {
                    None
                } else {
                    sl.parse::<i64>().ok()
                }
            }
        }
    };

    if let (Some(w), Some(d), Some(h), Some(m), Some((sec, us))) = (
        int_only(args.weeks_span),
        int_only(args.days_span),
        int_only(args.hours_span),
        int_only(args.minutes_span),
        match args.seconds_span {
            None => Some((0i64, 0i64)),
            Some(s) => parse_exact_micros_from_simple_secs(&src[s.start..s.end]),
        },
    ) {
        let mut total_days = w * 7 + d;
        let mut total_secs = h * 3600 + m * 60 + sec;
        let mut total_us = us;
        if args.neg {
            total_days = -total_days;
            total_secs = -total_secs;
            total_us = -total_us;
        }
        return Ok(td_cls.call1((total_days, total_secs, total_us))?.unbind());
    }

    // General float path matching `timedelta(days=..., seconds=..., minutes=..., hours=..., weeks=...)`.
    let sign = if args.neg { -1.0 } else { 1.0 };
    let td = td_cls.call1((
        sign * args.days_f,
        sign * args.seconds_f,
        0i32,
        0i32,
        sign * args.minutes_f,
        sign * args.hours_f,
        sign * args.weeks_f,
    ))?;
    Ok(td.unbind())
}

#[pyfunction]
#[pyo3(signature = (datestring, yeardigits = 4, expanded = false, defaultmonth = 1, defaultday = 1))]
fn parse_date(
    py: Python<'_>,
    datestring: &Bound<'_, PyAny>,
    yeardigits: i32,
    expanded: bool,
    defaultmonth: i32,
    defaultday: i32,
) -> PyResult<Py<PyAny>> {
    let s = extract_utf8_cow(py, datestring)?;
    let (y, m, d) = parse_date_bytes(s.as_bytes(), yeardigits, expanded, defaultmonth, defaultday)
        .map_err(|e| parse_err_to_py(py, e))?;
    Ok(get_date_cls(py)?.call1((y, m, d))?.unbind())
}

#[pyfunction]
#[pyo3(signature = (timestring))]
fn parse_time(py: Python<'_>, timestring: &Bound<'_, PyAny>) -> PyResult<Py<PyAny>> {
    let s = extract_utf8_cow(py, timestring)?;
    let pt = parse_time_bytes(s.as_bytes()).map_err(|e| parse_err_to_py(py, e))?;
    let time_cls = get_time_cls(py)?;
    match pt.tz {
        TzSpec::None => Ok(time_cls
            .call1((pt.hour, pt.minute, pt.second, pt.microsecond))?
            .unbind()),
        tz => {
            let tz_obj = tz_to_py(py, tz, &s)?;
            Ok(time_cls
                .call1((pt.hour, pt.minute, pt.second, pt.microsecond, tz_obj))?
                .unbind())
        }
    }
}

#[pyfunction]
#[pyo3(signature = (datetimestring))]
fn parse_datetime(py: Python<'_>, datetimestring: &Bound<'_, PyAny>) -> PyResult<Py<PyAny>> {
    let s = extract_utf8_cow(py, datetimestring)?;
    let pdt = parse_datetime_bytes(s.as_bytes()).map_err(|e| parse_err_to_py(py, e))?;
    let dt_cls = get_datetime_cls(py)?;
    match pdt.tz {
        TzSpec::None => Ok(dt_cls
            .call1((
                pdt.year,
                pdt.month,
                pdt.day,
                pdt.hour,
                pdt.minute,
                pdt.second,
                pdt.microsecond,
            ))?
            .unbind()),
        tz => {
            let tz_obj = tz_to_py(py, tz, &s)?;
            Ok(dt_cls
                .call1((
                    pdt.year,
                    pdt.month,
                    pdt.day,
                    pdt.hour,
                    pdt.minute,
                    pdt.second,
                    pdt.microsecond,
                    tz_obj,
                ))?
                .unbind())
        }
    }
}

#[pyfunction]
#[pyo3(signature = (tzstring))]
fn parse_tzinfo(py: Python<'_>, tzstring: &Bound<'_, PyAny>) -> PyResult<Py<PyAny>> {
    let s = extract_utf8_cow(py, tzstring)?;
    let (tz, _) = parse_tz_bytes(s.as_bytes(), 0);
    tz_to_py(py, tz, &s)
}

#[pyfunction]
#[pyo3(signature = (datestring, as_timedelta_if_possible = true))]
fn parse_duration(
    py: Python<'_>,
    datestring: &Bound<'_, PyAny>,
    as_timedelta_if_possible: bool,
) -> PyResult<Py<PyAny>> {
    let s = extract_utf8_cow(py, datestring)?;
    let parsed = parse_duration_bytes(s.as_bytes()).map_err(|e| parse_err_to_py(py, e))?;
    match parsed {
        ParsedDuration::Standard {
            neg,
            years,
            months,
            weeks_f,
            days_f,
            hours_f,
            minutes_f,
            seconds_f,
            weeks_span,
            days_span,
            hours_span,
            minutes_span,
            seconds_span,
        } => {
            let td_args = TdArgs {
                neg,
                weeks_f,
                days_f,
                hours_f,
                minutes_f,
                seconds_f,
                weeks_span,
                days_span,
                hours_span,
                minutes_span,
                seconds_span,
            };
            if as_timedelta_if_possible && years.is_none() && months.is_none() {
                return build_timedelta(py, &s, &td_args);
            }
            let y_dec = span_to_decimal(py, &s, years)?;
            let m_dec = span_to_decimal(py, &s, months)?;
            let y_is_zero = years.is_none() || y_dec.bind(py).eq(0i32)?;
            let m_is_zero = months.is_none() || m_dec.bind(py).eq(0i32)?;

            if as_timedelta_if_possible && y_is_zero && m_is_zero {
                return build_timedelta(py, &s, &td_args);
            }

            let dur_cls = get_duration_cls(py)?;
            let dur = dur_cls.call1((
                days_f, seconds_f, 0i32, 0i32, minutes_f, hours_f, weeks_f, m_dec, y_dec,
            ))?;
            if neg {
                Ok(dur.neg()?.unbind())
            } else {
                Ok(dur.unbind())
            }
        }
        ParsedDuration::Alternative(pdt) => {
            if as_timedelta_if_possible && pdt.year == 0 && pdt.month == 0 {
                let td_cls = get_timedelta_cls(py)?;
                return Ok(td_cls
                    .call1((
                        pdt.day,
                        pdt.second,
                        pdt.microsecond,
                        0i32,
                        pdt.minute,
                        pdt.hour,
                    ))?
                    .unbind());
            }
            let dur_cls = get_duration_cls(py)?;
            Ok(dur_cls
                .call1((
                    pdt.day,
                    pdt.second,
                    pdt.microsecond,
                    0i32,
                    pdt.minute,
                    pdt.hour,
                    0i32,
                    pdt.month,
                    pdt.year,
                ))?
                .unbind())
        }
    }
}

#[pyfunction]
#[pyo3(signature = (dt, format = "%Z"))]
fn tz_isoformat(py: Python<'_>, dt: &Bound<'_, PyAny>, format: &str) -> PyResult<String> {
    tz_isoformat_impl(py, dt, format)
}

#[pyfunction]
#[pyo3(signature = (tdt, format, yeardigits = 4))]
fn strftime(
    py: Python<'_>,
    tdt: &Bound<'_, PyAny>,
    format: &str,
    yeardigits: i32,
) -> PyResult<String> {
    let td_cls = get_timedelta_cls(py)?;
    let dur_cls = get_duration_cls(py)?;
    if tdt.is_instance(dur_cls)? {
        strfduration_impl(py, tdt, format, yeardigits, true)
    } else if tdt.is_instance(td_cls)? {
        strfduration_impl(py, tdt, format, yeardigits, false)
    } else {
        strfdt_impl(py, tdt, format, yeardigits)
    }
}

#[pyfunction]
#[pyo3(signature = (tduration, format = "P%P"))]
fn duration_isoformat(
    py: Python<'_>,
    tduration: &Bound<'_, PyAny>,
    format: &str,
) -> PyResult<String> {
    let td_cls = get_timedelta_cls(py)?;
    let dur_cls = get_duration_cls(py)?;
    duration_isoformat_impl(py, tduration, format, dur_cls, td_cls)
}

#[pymodule(gil_used = false)]
fn _pisodate(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_function(wrap_pyfunction!(parse_date, m)?)?;
    m.add_function(wrap_pyfunction!(parse_time, m)?)?;
    m.add_function(wrap_pyfunction!(parse_datetime, m)?)?;
    m.add_function(wrap_pyfunction!(parse_tzinfo, m)?)?;
    m.add_function(wrap_pyfunction!(parse_duration, m)?)?;
    m.add_function(wrap_pyfunction!(tz_isoformat, m)?)?;
    m.add_function(wrap_pyfunction!(strftime, m)?)?;
    m.add_function(wrap_pyfunction!(duration_isoformat, m)?)?;
    Ok(())
}
