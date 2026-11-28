//! Fast ISO 8601 formatting functions (`strftime`, `tz_isoformat`, `duration_isoformat`).

use std::fmt::Write as _;

use pyo3::exceptions::{PyOverflowError, PyValueError};
use pyo3::intern;
use pyo3::prelude::*;
use pyo3::types::PyType;

use crate::parse::{day_of_year, iso_week_number, iso_weekday};
use crate::simd::find_byte;

/// Formats the timezone offset of a `datetime` or `time` object according to ISO 8601.
pub fn tz_isoformat_impl(py: Python<'_>, dt: &Bound<'_, PyAny>, format: &str) -> PyResult<String> {
    let tzinfo = dt.getattr(intern!(py, "tzinfo"))?;
    if tzinfo.is_none() {
        return Ok(String::new());
    }
    let utcoffset = tzinfo.call_method1(intern!(py, "utcoffset"), (dt,))?;
    if utcoffset.is_none() {
        return Ok(String::new());
    }
    let days = utcoffset.getattr(intern!(py, "days"))?.extract::<i64>()?;
    let secs = utcoffset
        .getattr(intern!(py, "seconds"))?
        .extract::<i64>()?;
    let us = utcoffset
        .getattr(intern!(py, "microseconds"))?
        .extract::<i64>()?;
    if days == 0 && secs == 0 && us == 0 {
        let dst = tzinfo.call_method1(intern!(py, "dst"), (dt,))?;
        let dst_days = dst.getattr(intern!(py, "days"))?.extract::<i64>()?;
        let dst_secs = dst.getattr(intern!(py, "seconds"))?.extract::<i64>()?;
        let dst_us = dst.getattr(intern!(py, "microseconds"))?.extract::<i64>()?;
        if dst_days == 0 && dst_secs == 0 && dst_us == 0 {
            return Ok("Z".to_string());
        }
    }

    let total_seconds = days * 86400 + secs;
    let sign = if total_seconds < 0 { '-' } else { '+' };
    let abs_secs = total_seconds.unsigned_abs();
    let total_minutes = abs_secs / 60;
    let hours = total_minutes / 60;
    let minutes = total_minutes % 60;
    if hours > 99 {
        return Err(PyOverflowError::new_err(
            "can not handle differences > 99 hours",
        ));
    }
    match format {
        "%Z" => Ok(format!("{sign}{hours:02}:{minutes:02}")),
        "%z" => Ok(format!("{sign}{hours:02}{minutes:02}")),
        "%h" => Ok(format!("{sign}{hours:02}")),
        _ => Err(PyValueError::new_err(format!(
            "unknown format string \"{format}\""
        ))),
    }
}

#[inline]
fn fmt_year_with_sign(out: &mut String, year: i64, yeardigits: i32) {
    if yeardigits != 4 {
        out.push('+');
    }
    let w = yeardigits.max(0) as usize;
    if year < 0 {
        let _ = write!(out, "-{:0width$}", -year, width = w.saturating_sub(1));
    } else {
        let _ = write!(out, "{year:0width$}", width = w);
    }
}

/// Formats `timedelta` or `Duration` instances according to `format`.
pub fn strfduration_impl(
    py: Python<'_>,
    tdt: &Bound<'_, PyAny>,
    format: &str,
    yeardigits: i32,
    is_duration: bool,
) -> PyResult<String> {
    let bytes = format.as_bytes();
    let len = bytes.len();
    let mut out = String::with_capacity(len + 16);
    let mut i = 0usize;

    let mut cached_days: Option<i64> = None;
    let mut cached_seconds: Option<i64> = None;
    let mut cached_microseconds: Option<i64> = None;

    let mut get_dsm = || -> PyResult<(i64, i64, i64)> {
        if let (Some(d), Some(s), Some(u)) = (cached_days, cached_seconds, cached_microseconds) {
            return Ok((d, s, u));
        }
        let d = tdt.getattr(intern!(py, "days"))?.extract::<i64>()?;
        let s = tdt.getattr(intern!(py, "seconds"))?.extract::<i64>()?;
        let u = tdt.getattr(intern!(py, "microseconds"))?.extract::<i64>()?;
        cached_days = Some(d);
        cached_seconds = Some(s);
        cached_microseconds = Some(u);
        Ok((d, s, u))
    };

    while i < len {
        let pct_rel = find_byte(&bytes[i..], b'%');
        if pct_rel > 0 {
            out.push_str(&format[i..i + pct_rel]);
        }
        i += pct_rel;
        if i >= len {
            break;
        }
        if i + 1 >= len {
            out.push('%');
            break;
        }
        let spec = bytes[i + 1];
        match spec {
            b'%' => {
                out.push('%');
                i += 2;
            }
            b'd' => {
                let (d, _, _) = get_dsm()?;
                let _ = write!(out, "{d:02}");
                i += 2;
            }
            b'f' => {
                let (_, _, u) = get_dsm()?;
                let _ = write!(out, "{u:06}");
                i += 2;
            }
            b'H' => {
                let (_, s, _) = get_dsm()?;
                let h = s / 3600;
                let _ = write!(out, "{h:02}");
                i += 2;
            }
            b'M' => {
                let (_, s, _) = get_dsm()?;
                let m = (s / 60) % 60;
                let _ = write!(out, "{m:02}");
                i += 2;
            }
            b'S' => {
                let (_, s, _) = get_dsm()?;
                let _ = write!(out, "{:02}", s % 60);
                i += 2;
            }
            b'W' => {
                let (d, _, _) = get_dsm()?;
                let w = ((d as f64) / 7.0).abs() as i64;
                let _ = write!(out, "{w:02}");
                i += 2;
            }
            b'p' => {
                let (d, _, _) = get_dsm()?;
                let w = d.div_euclid(7).abs();
                let _ = write!(out, "{w}W");
                i += 2;
            }
            b'm' => {
                let m = tdt
                    .getattr(intern!(py, "months"))?
                    .call_method0(intern!(py, "__int__"))?
                    .extract::<i64>()?;
                let _ = write!(out, "{m:02}");
                i += 2;
            }
            b'Y' => {
                let y = tdt
                    .getattr(intern!(py, "years"))?
                    .call_method0(intern!(py, "__int__"))?
                    .extract::<i64>()?;
                fmt_year_with_sign(&mut out, y, yeardigits);
                i += 2;
            }
            b'C' => {
                let y = tdt
                    .getattr(intern!(py, "years"))?
                    .call_method0(intern!(py, "__float__"))?
                    .extract::<f64>()?;
                let c = (y / 100.0) as i64;
                if yeardigits != 4 {
                    out.push('+');
                }
                let w = (yeardigits - 2).max(0) as usize;
                let _ = write!(out, "{c:0width$}", width = w);
                i += 2;
            }
            b'P' => {
                let start_len = out.len();
                if is_duration {
                    let years_obj = tdt.getattr(intern!(py, "years"))?;
                    if years_obj.is_truthy()? {
                        let abs_y = years_obj.call_method0(intern!(py, "__abs__"))?;
                        let _ = write!(out, "{}Y", abs_y.str()?);
                    }
                    let months_obj = tdt.getattr(intern!(py, "months"))?;
                    if months_obj.is_truthy()? {
                        let abs_m = months_obj.call_method0(intern!(py, "__abs__"))?;
                        let _ = write!(out, "{}M", abs_m.str()?);
                    }
                }
                let (d, s, u) = get_dsm()?;
                let total_us = ((d as i128 * 86400 + s as i128) * 1_000_000 + u as i128).abs();
                let total_secs = total_us / 1_000_000;
                let rem_us = (total_us % 1_000_000) as u32;
                let secs = (total_secs % 60) as u32;
                let total_mins = total_secs / 60;
                let mins = (total_mins % 60) as u32;
                let total_hours = total_mins / 60;
                let hours = (total_hours % 24) as u32;
                let days = total_hours / 24;

                if days != 0 {
                    let _ = write!(out, "{days}D");
                }
                if hours != 0 || mins != 0 || secs != 0 || rem_us != 0 {
                    out.push('T');
                    if hours != 0 {
                        let _ = write!(out, "{hours}H");
                    }
                    if mins != 0 {
                        let _ = write!(out, "{mins}M");
                    }
                    if secs != 0 || rem_us != 0 {
                        if rem_us != 0 {
                            let mut frac_buf = format!("{rem_us:06}");
                            while frac_buf.ends_with('0') {
                                frac_buf.pop();
                            }
                            let _ = write!(out, "{secs}.{frac_buf}S");
                        } else {
                            let _ = write!(out, "{secs}S");
                        }
                    }
                }
                if out.len() == start_len {
                    out.push_str("0D");
                }
                i += 2;
            }
            _ => {
                out.push('%');
                let ch = format[i + 1..].chars().next().unwrap_or_default();
                out.push(ch);
                i += 1 + ch.len_utf8();
            }
        }
    }
    Ok(out)
}

/// Formats `date`, `time`, or `datetime` instances according to `format`.
pub fn strfdt_impl(
    py: Python<'_>,
    tdt: &Bound<'_, PyAny>,
    format: &str,
    yeardigits: i32,
) -> PyResult<String> {
    let bytes = format.as_bytes();
    let len = bytes.len();
    let mut out = String::with_capacity(len + 16);
    let mut i = 0usize;

    let mut cached_ymd: Option<(i32, u32, u32)> = None;
    let mut cached_hmsu: Option<(u32, u32, u32, u32)> = None;

    let mut get_ymd = || -> PyResult<(i32, u32, u32)> {
        if let Some(ymd) = cached_ymd {
            return Ok(ymd);
        }
        let ymd = (
            tdt.getattr(intern!(py, "year"))?.extract::<i32>()?,
            tdt.getattr(intern!(py, "month"))?.extract::<u32>()?,
            tdt.getattr(intern!(py, "day"))?.extract::<u32>()?,
        );
        cached_ymd = Some(ymd);
        Ok(ymd)
    };

    let mut get_hmsu = || -> PyResult<(u32, u32, u32, u32)> {
        if let Some(hmsu) = cached_hmsu {
            return Ok(hmsu);
        }
        let hmsu = (
            tdt.getattr(intern!(py, "hour"))?.extract::<u32>()?,
            tdt.getattr(intern!(py, "minute"))?.extract::<u32>()?,
            tdt.getattr(intern!(py, "second"))?.extract::<u32>()?,
            tdt.getattr(intern!(py, "microsecond"))?.extract::<u32>()?,
        );
        cached_hmsu = Some(hmsu);
        Ok(hmsu)
    };

    while i < len {
        let pct_rel = find_byte(&bytes[i..], b'%');
        if pct_rel > 0 {
            out.push_str(&format[i..i + pct_rel]);
        }
        i += pct_rel;
        if i >= len {
            break;
        }
        if i + 1 >= len {
            out.push('%');
            break;
        }
        let spec = bytes[i + 1];
        match spec {
            b'%' => {
                out.push('%');
                i += 2;
            }
            b'Y' => {
                let (y, _, _) = get_ymd()?;
                fmt_year_with_sign(&mut out, y as i64, yeardigits);
                i += 2;
            }
            b'C' => {
                let (y, _, _) = get_ymd()?;
                let c = y / 100;
                if yeardigits != 4 {
                    out.push('+');
                }
                let w = (yeardigits - 2).max(0) as usize;
                let _ = write!(out, "{c:0width$}", width = w);
                i += 2;
            }
            b'm' => {
                let (_, m, _) = get_ymd()?;
                let _ = write!(out, "{m:02}");
                i += 2;
            }
            b'd' => {
                let (_, _, d) = get_ymd()?;
                let _ = write!(out, "{d:02}");
                i += 2;
            }
            b'j' => {
                let (y, m, d) = get_ymd()?;
                let doy = day_of_year(y, m, d);
                let _ = write!(out, "{doy:03}");
                i += 2;
            }
            b'w' => {
                let (y, m, d) = get_ymd()?;
                let wd = iso_weekday(y, m, d);
                let _ = write!(out, "{wd}");
                i += 2;
            }
            b'W' => {
                let (y, m, d) = get_ymd()?;
                let wk = iso_week_number(y, m, d);
                let _ = write!(out, "{wk:02}");
                i += 2;
            }
            b'H' => {
                let (h, _, _, _) = get_hmsu()?;
                let _ = write!(out, "{h:02}");
                i += 2;
            }
            b'M' => {
                let (_, m, _, _) = get_hmsu()?;
                let _ = write!(out, "{m:02}");
                i += 2;
            }
            b'S' => {
                let (_, _, s, _) = get_hmsu()?;
                let _ = write!(out, "{s:02}");
                i += 2;
            }
            b'f' => {
                let (_, _, _, u) = get_hmsu()?;
                let _ = write!(out, "{u:06}");
                i += 2;
            }
            b'z' => {
                out.push_str(&tz_isoformat_impl(py, tdt, "%z")?);
                i += 2;
            }
            b'Z' => {
                out.push_str(&tz_isoformat_impl(py, tdt, "%Z")?);
                i += 2;
            }
            b'h' => {
                out.push_str(&tz_isoformat_impl(py, tdt, "%h")?);
                i += 2;
            }
            _ => {
                out.push('%');
                let ch = format[i + 1..].chars().next().unwrap_or_default();
                out.push(ch);
                i += 1 + ch.len_utf8();
            }
        }
    }
    Ok(out)
}

/// Formats `timedelta` or `Duration` with leading `-` if negative, matching `duration_isoformat`.
pub fn duration_isoformat_impl(
    py: Python<'_>,
    tduration: &Bound<'_, PyAny>,
    format: &str,
    duration_cls: &Bound<'_, PyType>,
    timedelta_cls: &Bound<'_, PyType>,
) -> PyResult<String> {
    let (is_neg, is_dur) = if tduration.is_instance(duration_cls)? {
        let years_neg = tduration.getattr(intern!(py, "years"))?.lt(0i32)?;
        let months_neg = tduration.getattr(intern!(py, "months"))?.lt(0i32)?;
        let td = tduration.getattr(intern!(py, "tdelta"))?;
        let td_neg = td.getattr(intern!(py, "days"))?.extract::<i64>()? < 0;
        (years_neg || months_neg || td_neg, true)
    } else if tduration.is_instance(timedelta_cls)? {
        let td_neg = tduration.getattr(intern!(py, "days"))?.extract::<i64>()? < 0;
        (td_neg, false)
    } else {
        (false, false)
    };

    let body = strfduration_impl(py, tduration, format, 4, is_dur)?;
    if is_neg {
        Ok(format!("-{body}"))
    } else {
        Ok(body)
    }
}
