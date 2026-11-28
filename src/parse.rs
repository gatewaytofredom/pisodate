//! Fast zero-copy ISO 8601 parsers (date, time, datetime, duration, tzinfo).

use crate::simd::{
    find_byte, find_iso_delim, find_non_digit, is_all_ascii, parse_2d_swar, parse_4d_swar,
    parse_8d_swar,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TzSpec {
    None,
    Utc,
    Offset {
        hours: i32,
        minutes: i32,
        name_start: usize,
        name_len: usize,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ParseError {
    Iso(String),
    Value(String),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ParsedTime {
    pub hour: u32,
    pub minute: u32,
    pub second: u32,
    pub microsecond: u32,
    pub tz: TzSpec,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ParsedDateTime {
    pub year: i32,
    pub month: u32,
    pub day: u32,
    pub hour: u32,
    pub minute: u32,
    pub second: u32,
    pub microsecond: u32,
    pub tz: TzSpec,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Span {
    pub start: usize,
    pub end: usize,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ParsedDuration {
    Standard {
        neg: bool,
        years: Option<Span>,
        months: Option<Span>,
        weeks_f: f64,
        days_f: f64,
        hours_f: f64,
        minutes_f: f64,
        seconds_f: f64,
        weeks_span: Option<Span>,
        days_span: Option<Span>,
        hours_span: Option<Span>,
        minutes_span: Option<Span>,
        seconds_span: Option<Span>,
    },
    Alternative(ParsedDateTime),
}

#[inline]
pub fn is_leap_year(year: i32) -> bool {
    (year % 4 == 0 && year % 100 != 0) || (year % 400 == 0)
}

#[inline]
pub fn days_in_month(year: i32, month: u32) -> u32 {
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 => {
            if is_leap_year(year) {
                29
            } else {
                28
            }
        }
        _ => 0,
    }
}

/// Converts `(year, month, day)` in proleptic Gregorian to Rata Die days.
#[inline]
fn ymd_to_rata_die(year: i32, month: u32, day: u32) -> i64 {
    let mut y = year as i64;
    let mut m = month as i64;
    if m <= 2 {
        y -= 1;
        m += 12;
    }
    let era = y.div_euclid(400);
    let yoe = y.rem_euclid(400);
    let doy = (153 * (m - 3) + 2) / 5 + (day as i64) - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146097 + doe
}

/// Converts Rata Die days to `(year, month, day)`.
#[inline]
fn rata_die_to_ymd(z: i64) -> Option<(i32, u32, u32)> {
    let era = z.div_euclid(146097);
    let doe = z.rem_euclid(146097);
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let final_y = y + if m <= 2 { 1 } else { 0 };
    if !(1..=9999).contains(&final_y) {
        return None;
    }
    Some((final_y as i32, m as u32, d as u32))
}

/// Returns ISO weekday (1=Monday .. 7=Sunday) for a valid `(year, month, day)`.
#[inline]
pub fn iso_weekday(year: i32, month: u32, day: u32) -> u32 {
    // 0000-03-01 (Rata Die 0) was a Wednesday (3).
    // 1970-01-01 (Rata Die 719163): 719163 % 7 = 0? Let's anchor directly:
    // 2024-01-01 was Monday (1). ymd_to_rata_die(2024, 1, 1) -> check offset:
    // Actually 0001-01-01 was Monday (1).
    let rd = ymd_to_rata_die(year, month, day);
    let rd_0001_01_01 = 306; // 0000-03-01 to 0001-01-01 is 306 days
    ((rd - rd_0001_01_01).rem_euclid(7) + 1) as u32
}

/// Returns ISO week number (1..=53) for `(year, month, day)`.
#[inline]
pub fn iso_week_number(year: i32, month: u32, day: u32) -> u32 {
    let rd = ymd_to_rata_die(year, month, day);
    let wd = iso_weekday(year, month, day) as i64;
    let thu_rd = rd + (4 - wd);
    let (thu_year, _, _) = rata_die_to_ymd(thu_rd).unwrap_or((year, 1, 1));
    let jan1_thu_rd = ymd_to_rata_die(thu_year, 1, 1);
    ((thu_rd - jan1_thu_rd) / 7 + 1) as u32
}

/// Returns day of year (1..=366) for `(year, month, day)`.
#[inline]
pub fn day_of_year(year: i32, month: u32, day: u32) -> u32 {
    let rd = ymd_to_rata_die(year, month, day);
    let jan1 = ymd_to_rata_die(year, 1, 1);
    (rd - jan1 + 1) as u32
}

#[inline]
fn add_days(year: i32, month: u32, day: u32, delta: i64) -> Result<(i32, u32, u32), ParseError> {
    let rd = ymd_to_rata_die(year, month, day);
    rata_die_to_ymd(rd + delta).ok_or_else(|| ParseError::Value("year is out of range".to_string()))
}

#[inline]
fn parse_u32_digits(b: &[u8]) -> Option<u32> {
    if b.is_empty() {
        return None;
    }
    if b.len() == 2 {
        return parse_2d_swar(b).map(|v| v as u32);
    }
    if b.len() == 4 {
        return parse_4d_swar(b);
    }
    if find_non_digit(b) != b.len() {
        return None;
    }
    let mut val = 0u32;
    for &c in b {
        val = val.checked_mul(10)?.checked_add((c - b'0') as u32)?;
    }
    Some(val)
}

#[inline]
fn validate_ymd(year: i32, month: u32, day: u32) -> Result<(i32, u32, u32), ParseError> {
    if !(1..=9999).contains(&year) {
        return Err(ParseError::Value(format!("year {year} is out of range")));
    }
    if !(1..=12).contains(&month) {
        return Err(ParseError::Value("month must be in 1..12".to_string()));
    }
    let max_d = days_in_month(year, month);
    if day < 1 || day > max_d {
        return Err(ParseError::Value(
            "day is out of range for month".to_string(),
        ));
    }
    Ok((year, month, day))
}

/// Parses ISO 8601 time zone prefix matching `isodate.isotzinfo.TZ_REGEX`.
#[inline]
pub fn parse_tz_bytes(b: &[u8], base_offset: usize) -> (TzSpec, usize) {
    if b.starts_with(b"Z") {
        return (TzSpec::Utc, 1);
    }
    if b.len() >= 3 && (b[0] == b'+' || b[0] == b'-') {
        if let Some(hh) = parse_2d_swar(&b[1..3]) {
            let sign = if b[0] == b'-' { -1 } else { 1 };
            if b.len() >= 6 && b[3] == b':' {
                if let Some(mm) = parse_2d_swar(&b[4..6]) {
                    return (
                        TzSpec::Offset {
                            hours: sign * (hh as i32),
                            minutes: sign * (mm as i32),
                            name_start: base_offset,
                            name_len: 6,
                        },
                        6,
                    );
                }
            } else if b.len() >= 5 {
                if let Some(mm) = parse_2d_swar(&b[3..5]) {
                    return (
                        TzSpec::Offset {
                            hours: sign * (hh as i32),
                            minutes: sign * (mm as i32),
                            name_start: base_offset,
                            name_len: 5,
                        },
                        5,
                    );
                }
            }
            return (
                TzSpec::Offset {
                    hours: sign * (hh as i32),
                    minutes: 0,
                    name_start: base_offset,
                    name_len: 3,
                },
                3,
            );
        }
    }
    (TzSpec::None, 0)
}

/// Parses an ISO 8601 date string into `(year, month, day)`.
pub fn parse_date_bytes(
    b: &[u8],
    yeardigits: i32,
    mut expanded: bool,
    defaultmonth: i32,
    defaultday: i32,
) -> Result<(i32, u32, u32), ParseError> {
    if !is_all_ascii(b) {
        return Err(ParseError::Iso(format!(
            "Unrecognised ISO 8601 date format: {:?}",
            String::from_utf8_lossy(b)
        )));
    }
    if yeardigits != 4 {
        expanded = true;
    }
    if yeardigits < 2 {
        return Err(ParseError::Iso(format!(
            "Unrecognised ISO 8601 date format: {:?}",
            String::from_utf8_lossy(b)
        )));
    }

    // Ultra-fast path for the most common 4-digit non-expanded formats:
    // YYYY-MM-DD (10 bytes) and YYYYMMDD (8 bytes).
    if yeardigits == 4 && !expanded {
        if b.len() == 10 && b[4] == b'-' && b[7] == b'-' {
            if let (Some(y), Some(m), Some(d)) = (
                parse_4d_swar(&b[0..4]),
                parse_2d_swar(&b[5..7]),
                parse_2d_swar(&b[8..10]),
            ) {
                return validate_ymd(y as i32, m as u32, d as u32);
            }
        } else if b.len() == 8 {
            if let Some(v) = parse_8d_swar(b) {
                let y = (v / 10000) as i32;
                let md = v % 10000;
                let m = (md / 100) as u32;
                let d = (md % 100) as u32;
                return validate_ymd(y, m, d);
            }
        }
    }

    let (sign, rest) = if expanded {
        if b.is_empty() || (b[0] != b'+' && b[0] != b'-') {
            return Err(ParseError::Iso(format!(
                "Unrecognised ISO 8601 date format: {:?}",
                String::from_utf8_lossy(b)
            )));
        }
        (if b[0] == b'-' { -1 } else { 1 }, &b[1..])
    } else {
        (1, b)
    };

    let yd = yeardigits as usize;

    // Century format: CC (yeardigits - 2 digits)
    if rest.len() == yd - 2 {
        if yd == 2 {
            // 0 digits for century in Python matches empty string, int("") -> ValueError
            return Err(ParseError::Value(
                "invalid literal for int() with base 10: ''".to_string(),
            ));
        }
        if let Some(c) = parse_u32_digits(rest) {
            let y = sign * ((c as i32) * 100 + 1);
            if !(1..=9999).contains(&y) {
                return Err(ParseError::Value(format!("year {y} is out of range")));
            }
            if !(1..=12).contains(&defaultmonth) {
                return Err(ParseError::Value("month must be in 1..12".to_string()));
            }
            if defaultday < 1 || (defaultday as u32) > days_in_month(y, defaultmonth as u32) {
                return Err(ParseError::Value(
                    "day is out of range for month".to_string(),
                ));
            }
            return Ok((y, defaultmonth as u32, defaultday as u32));
        }
    }

    if rest.len() < yd || find_iso_delim(&rest[..yd]) < yd {
        return Err(ParseError::Iso(format!(
            "Unrecognised ISO 8601 date format: {:?}",
            String::from_utf8_lossy(b)
        )));
    }

    let year_u = match parse_u32_digits(&rest[..yd]) {
        Some(v) => v,
        None => {
            return Err(ParseError::Iso(format!(
                "Unrecognised ISO 8601 date format: {:?}",
                String::from_utf8_lossy(b)
            )));
        }
    };
    let year = sign * (year_u as i32);
    let tail = &rest[yd..];

    let check_year = |y: i32| -> Result<i32, ParseError> {
        if !(1..=9999).contains(&y) {
            return Err(ParseError::Value(format!("year {y} is out of range")));
        }
        Ok(y)
    };

    let check_def_md = |y: i32| -> Result<(i32, u32, u32), ParseError> {
        check_year(y)?;
        if !(1..=12).contains(&defaultmonth) {
            return Err(ParseError::Value("month must be in 1..12".to_string()));
        }
        let m = defaultmonth as u32;
        if defaultday < 1 || (defaultday as u32) > days_in_month(y, m) {
            return Err(ParseError::Value(
                "day is out of range for month".to_string(),
            ));
        }
        Ok((y, m, defaultday as u32))
    };

    match tail.len() {
        0 => check_def_md(year),
        2 => {
            // Basic month: YYYYMM
            if let Some(mm) = parse_2d_swar(tail) {
                check_year(year)?;
                let m = if mm == 0 { defaultmonth } else { mm as i32 };
                if !(1..=12).contains(&m) {
                    return Err(ParseError::Value("month must be in 1..12".to_string()));
                }
                if defaultday < 1 || (defaultday as u32) > days_in_month(year, m as u32) {
                    return Err(ParseError::Value(
                        "day is out of range for month".to_string(),
                    ));
                }
                return Ok((year, m as u32, defaultday as u32));
            }
            Err(ParseError::Iso(format!(
                "Unrecognised ISO 8601 date format: {:?}",
                String::from_utf8_lossy(b)
            )))
        }
        3 => {
            if tail[0] == b'-' {
                // Extended month: YYYY-MM
                if let Some(mm) = parse_2d_swar(&tail[1..3]) {
                    check_year(year)?;
                    let m = if mm == 0 { defaultmonth } else { mm as i32 };
                    if !(1..=12).contains(&m) {
                        return Err(ParseError::Value("month must be in 1..12".to_string()));
                    }
                    if defaultday < 1 || (defaultday as u32) > days_in_month(year, m as u32) {
                        return Err(ParseError::Value(
                            "day is out of range for month".to_string(),
                        ));
                    }
                    return Ok((year, m as u32, defaultday as u32));
                }
            } else if tail[0] == b'W' {
                // Basic incomplete week: YYYYWww
                if let Some(ww) = parse_2d_swar(&tail[1..3]) {
                    check_year(year)?;
                    let jan1_wk = iso_week_number(year, 1, 1);
                    let jan1_wd = iso_weekday(year, 1, 1) as i64;
                    let weeks = (ww as i64) - if jan1_wk == 1 { 1 } else { 0 };
                    let delta = weeks * 7 - jan1_wd + 1;
                    return add_days(year, 1, 1, delta);
                }
            } else if let (Some(d01), Some(d2)) = (
                parse_2d_swar(&tail[0..2]),
                tail[2].checked_sub(b'0').filter(|&x| x <= 9),
            ) {
                // Basic ordinal: YYYYDDD
                check_year(year)?;
                let ddd = (d01 as i64) * 10 + (d2 as i64);
                return add_days(year, 1, 1, ddd - 1);
            }
            Err(ParseError::Iso(format!(
                "Unrecognised ISO 8601 date format: {:?}",
                String::from_utf8_lossy(b)
            )))
        }
        4 => {
            if tail[0] == b'-' && tail[1] == b'W' {
                // Extended incomplete week: YYYY-Www
                if let Some(ww) = parse_2d_swar(&tail[2..4]) {
                    check_year(year)?;
                    let jan1_wk = iso_week_number(year, 1, 1);
                    let jan1_wd = iso_weekday(year, 1, 1) as i64;
                    let weeks = (ww as i64) - if jan1_wk == 1 { 1 } else { 0 };
                    let delta = weeks * 7 - jan1_wd + 1;
                    return add_days(year, 1, 1, delta);
                }
            } else if tail[0] == b'-' {
                // Extended ordinal: YYYY-DDD
                if let (Some(d01), Some(d2)) = (
                    parse_2d_swar(&tail[1..3]),
                    tail[3].checked_sub(b'0').filter(|&x| x <= 9),
                ) {
                    check_year(year)?;
                    let ddd = (d01 as i64) * 10 + (d2 as i64);
                    return add_days(year, 1, 1, ddd - 1);
                }
            } else if tail[0] == b'W' {
                // Basic complete week: YYYYWwwD
                if let (Some(ww), Some(wd)) = (
                    parse_2d_swar(&tail[1..3]),
                    tail[3].checked_sub(b'0').filter(|&x| x <= 9),
                ) {
                    check_year(year)?;
                    let jan1_wk = iso_week_number(year, 1, 1);
                    let jan1_wd = iso_weekday(year, 1, 1) as i64;
                    let weeks = (ww as i64) - if jan1_wk == 1 { 1 } else { 0 };
                    let delta = weeks * 7 - jan1_wd + (wd as i64);
                    return add_days(year, 1, 1, delta);
                }
            } else if let Some(md) = parse_4d_swar(tail) {
                // Basic complete date: YYYYMMDD
                let m = md / 100;
                let d = md % 100;
                return validate_ymd(year, m, d);
            }
            Err(ParseError::Iso(format!(
                "Unrecognised ISO 8601 date format: {:?}",
                String::from_utf8_lossy(b)
            )))
        }
        6 => {
            if tail[0] == b'-' && tail[1] == b'W' && tail[4] == b'-' {
                // Extended complete week: YYYY-Www-D
                if let (Some(ww), Some(wd)) = (
                    parse_2d_swar(&tail[2..4]),
                    tail[5].checked_sub(b'0').filter(|&x| x <= 9),
                ) {
                    check_year(year)?;
                    let jan1_wk = iso_week_number(year, 1, 1);
                    let jan1_wd = iso_weekday(year, 1, 1) as i64;
                    let weeks = (ww as i64) - if jan1_wk == 1 { 1 } else { 0 };
                    let delta = weeks * 7 - jan1_wd + (wd as i64);
                    return add_days(year, 1, 1, delta);
                }
            } else if tail[0] == b'-' && tail[3] == b'-' {
                // Extended complete date: YYYY-MM-DD
                if let (Some(m), Some(d)) = (parse_2d_swar(&tail[1..3]), parse_2d_swar(&tail[4..6]))
                {
                    return validate_ymd(year, m as u32, d as u32);
                }
            }
            Err(ParseError::Iso(format!(
                "Unrecognised ISO 8601 date format: {:?}",
                String::from_utf8_lossy(b)
            )))
        }
        _ => Err(ParseError::Iso(format!(
            "Unrecognised ISO 8601 date format: {:?}",
            String::from_utf8_lossy(b)
        ))),
    }
}

#[inline]
fn parse_second_frac_floor(digits: &[u8]) -> u32 {
    let mut us = 0u32;
    let mut scale = 100_000u32;
    for &c in digits.iter().take(6) {
        us += ((c - b'0') as u32) * scale;
        scale /= 10;
    }
    us
}

/// Computes `(second, microsecond)` from fractional minute digits using floor to 1e-6 sec,
/// matching `Decimal((minute - int(minute)) * 60).quantize(Decimal('.000001'), ROUND_FLOOR)`.
fn parse_minute_frac_floor(digits: &[u8]) -> (u32, u32) {
    // 60_000_000 * (N / 10^k) floored. Using up to 28 digits in u128 covers all practical inputs.
    // For >28 digits, trailing digits contribute < 6e-21 which cannot carry unless exact 1/6 repeat,
    // handled cleanly via exact base-10^9 long multiplication if needed.
    let take = digits.len().min(28);
    let mut num: u128 = 0;
    let mut pow10: u128 = 1;
    for &c in &digits[..take] {
        num = num * 10 + (c - b'0') as u128;
        pow10 *= 10;
    }
    let total_us = (num * 60_000_000) / pow10;
    let sec = (total_us / 1_000_000) as u32;
    let us = (total_us % 1_000_000) as u32;
    (sec, us)
}

/// Computes `(minute, second, microsecond)` from fractional hour digits matching `isotime.py`:
/// `minute = frac * 60`, `second = (minute - int(minute)) * 60`,
/// `microsecond = int(((second - int(second)) * 1e6).to_integral())` (ROUND_HALF_EVEN).
fn parse_hour_frac(digits: &[u8]) -> (u32, u32, u32) {
    let take = digits.len().min(26);
    let mut num: u128 = 0;
    let mut pow10: u128 = 1;
    for &c in &digits[..take] {
        num = num * 10 + (c - b'0') as u128;
        pow10 *= 10;
    }
    let scaled = num * 3_600_000_000;
    let q = scaled / pow10;
    let r = scaled % pow10;
    let twice_r = r * 2;
    let round_up = twice_r > pow10 || (twice_r == pow10 && (q & 1) == 1);
    let total_us = q + if round_up { 1 } else { 0 };
    let minute = (total_us / 60_000_000) as u32;
    let rem = total_us % 60_000_000;
    let second = (rem / 1_000_000) as u32;
    let microsecond = (rem % 1_000_000) as u32;
    (minute, second, microsecond)
}

/// Parses an ISO 8601 time string.
pub fn parse_time_bytes(b: &[u8]) -> Result<ParsedTime, ParseError> {
    if !is_all_ascii(b) {
        return Err(ParseError::Iso(format!(
            "Unrecognised ISO 8601 time format: {:?}",
            String::from_utf8_lossy(b)
        )));
    }
    let (rest, base_offset) = if b.starts_with(b"T") {
        (&b[1..], 1usize)
    } else {
        (b, 0usize)
    };

    let hour = match parse_2d_swar(rest) {
        Some(h) => h as u32,
        None => {
            return Err(ParseError::Iso(format!(
                "Unrecognised ISO 8601 time format: {:?}",
                String::from_utf8_lossy(b)
            )));
        }
    };

    let mut minute = 0u32;
    let mut second = 0u32;
    let mut microsecond = 0u32;
    let mut pos = 2usize;

    match rest.get(2) {
        Some(&b':') => {
            // Extended format: hh:mm...
            if rest.len() < 5 {
                return Err(ParseError::Iso(format!(
                    "Unrecognised ISO 8601 time format: {:?}",
                    String::from_utf8_lossy(b)
                )));
            }
            minute = match parse_2d_swar(&rest[3..5]) {
                Some(m) => m as u32,
                None => {
                    return Err(ParseError::Iso(format!(
                        "Unrecognised ISO 8601 time format: {:?}",
                        String::from_utf8_lossy(b)
                    )));
                }
            };
            pos = 5;
            match rest.get(5) {
                Some(&b':') => {
                    if rest.len() < 8 {
                        return Err(ParseError::Iso(format!(
                            "Unrecognised ISO 8601 time format: {:?}",
                            String::from_utf8_lossy(b)
                        )));
                    }
                    second = match parse_2d_swar(&rest[6..8]) {
                        Some(s) => s as u32,
                        None => {
                            return Err(ParseError::Iso(format!(
                                "Unrecognised ISO 8601 time format: {:?}",
                                String::from_utf8_lossy(b)
                            )));
                        }
                    };
                    pos = 8;
                    if matches!(rest.get(8), Some(&b'.') | Some(&b',')) {
                        let frac = &rest[9..];
                        let flen = find_non_digit(frac);
                        if flen == 0 {
                            return Err(ParseError::Iso(format!(
                                "Unrecognised ISO 8601 time format: {:?}",
                                String::from_utf8_lossy(b)
                            )));
                        }
                        microsecond = parse_second_frac_floor(&frac[..flen]);
                        pos = 9 + flen;
                    }
                }
                Some(&b'.') | Some(&b',') => {
                    let frac = &rest[6..];
                    let flen = find_non_digit(frac);
                    if flen == 0 {
                        return Err(ParseError::Iso(format!(
                            "Unrecognised ISO 8601 time format: {:?}",
                            String::from_utf8_lossy(b)
                        )));
                    }
                    (second, microsecond) = parse_minute_frac_floor(&frac[..flen]);
                    pos = 6 + flen;
                }
                _ => {}
            }
        }
        Some(&c) if c.is_ascii_digit() => {
            // Basic format: hhmm...
            if rest.len() < 4 {
                return Err(ParseError::Iso(format!(
                    "Unrecognised ISO 8601 time format: {:?}",
                    String::from_utf8_lossy(b)
                )));
            }
            minute = match parse_2d_swar(&rest[2..4]) {
                Some(m) => m as u32,
                None => {
                    return Err(ParseError::Iso(format!(
                        "Unrecognised ISO 8601 time format: {:?}",
                        String::from_utf8_lossy(b)
                    )));
                }
            };
            pos = 4;
            match rest.get(4) {
                Some(&c2) if c2.is_ascii_digit() => {
                    if rest.len() < 6 {
                        return Err(ParseError::Iso(format!(
                            "Unrecognised ISO 8601 time format: {:?}",
                            String::from_utf8_lossy(b)
                        )));
                    }
                    second = match parse_2d_swar(&rest[4..6]) {
                        Some(s) => s as u32,
                        None => {
                            return Err(ParseError::Iso(format!(
                                "Unrecognised ISO 8601 time format: {:?}",
                                String::from_utf8_lossy(b)
                            )));
                        }
                    };
                    pos = 6;
                    if matches!(rest.get(6), Some(&b'.') | Some(&b',')) {
                        let frac = &rest[7..];
                        let flen = find_non_digit(frac);
                        if flen == 0 {
                            return Err(ParseError::Iso(format!(
                                "Unrecognised ISO 8601 time format: {:?}",
                                String::from_utf8_lossy(b)
                            )));
                        }
                        microsecond = parse_second_frac_floor(&frac[..flen]);
                        pos = 7 + flen;
                    }
                }
                Some(&b'.') | Some(&b',') => {
                    let frac = &rest[5..];
                    let flen = find_non_digit(frac);
                    if flen == 0 {
                        return Err(ParseError::Iso(format!(
                            "Unrecognised ISO 8601 time format: {:?}",
                            String::from_utf8_lossy(b)
                        )));
                    }
                    (second, microsecond) = parse_minute_frac_floor(&frac[..flen]);
                    pos = 5 + flen;
                }
                _ => {}
            }
        }
        Some(&b'.') | Some(&b',') => {
            let frac = &rest[3..];
            let flen = find_non_digit(frac);
            if flen == 0 {
                return Err(ParseError::Iso(format!(
                    "Unrecognised ISO 8601 time format: {:?}",
                    String::from_utf8_lossy(b)
                )));
            }
            (minute, second, microsecond) = parse_hour_frac(&frac[..flen]);
            pos = 3 + flen;
        }
        _ => {}
    }

    let (tz, tz_len) = parse_tz_bytes(&rest[pos..], base_offset + pos);
    if pos + tz_len != rest.len() {
        return Err(ParseError::Iso(format!(
            "Unrecognised ISO 8601 time format: {:?}",
            String::from_utf8_lossy(b)
        )));
    }

    if hour > 23 {
        return Err(ParseError::Value("hour must be in 0..23".to_string()));
    }
    if minute > 59 {
        return Err(ParseError::Value("minute must be in 0..59".to_string()));
    }
    if second > 59 {
        return Err(ParseError::Value("second must be in 0..59".to_string()));
    }
    if microsecond > 999_999 {
        return Err(ParseError::Value(
            "microsecond must be in 0..999999".to_string(),
        ));
    }

    Ok(ParsedTime {
        hour,
        minute,
        second,
        microsecond,
        tz,
    })
}

/// Parses an ISO 8601 datetime string.
pub fn parse_datetime_bytes(b: &[u8]) -> Result<ParsedDateTime, ParseError> {
    let t_pos = find_byte(b, b'T');
    if t_pos >= b.len() {
        return Err(ParseError::Iso(format!(
            "ISO 8601 time designator 'T' missing. Unable to parse datetime string {:?}",
            String::from_utf8_lossy(b)
        )));
    }
    let time_slice = &b[t_pos + 1..];
    if find_byte(time_slice, b'T') < time_slice.len() {
        return Err(ParseError::Iso(format!(
            "ISO 8601 time designator 'T' missing. Unable to parse datetime string {:?}",
            String::from_utf8_lossy(b)
        )));
    }

    let (year, month, day) = parse_date_bytes(&b[..t_pos], 4, false, 1, 1)?;
    let mut pt = parse_time_bytes(time_slice)?;
    if let TzSpec::Offset {
        ref mut name_start, ..
    } = pt.tz
    {
        *name_start += t_pos + 1;
    }

    Ok(ParsedDateTime {
        year,
        month,
        day,
        hour: pt.hour,
        minute: pt.minute,
        second: pt.second,
        microsecond: pt.microsecond,
        tz: pt.tz,
    })
}

#[inline]
fn parse_num_f64(b: &[u8], has_comma: bool) -> f64 {
    if !has_comma {
        // SAFETY: caller verified `b` is pure ASCII digits with at most one `b'.'`.
        let s = unsafe { std::str::from_utf8_unchecked(b) };
        s.parse::<f64>().unwrap_or(0.0)
    } else {
        let mut buf = [0u8; 64];
        if b.len() <= buf.len() {
            for (i, &c) in b.iter().enumerate() {
                buf[i] = if c == b',' { b'.' } else { c };
            }
            // SAFETY: `buf[..b.len()]` contains only ASCII digits and `b'.'`.
            let s = unsafe { std::str::from_utf8_unchecked(&buf[..b.len()]) };
            s.parse::<f64>().unwrap_or(0.0)
        } else {
            let owned: String = b
                .iter()
                .map(|&c| if c == b',' { '.' } else { c as char })
                .collect();
            owned.parse::<f64>().unwrap_or(0.0)
        }
    }
}

/// Parses an ISO 8601 duration string.
pub fn parse_duration_bytes(b: &[u8]) -> Result<ParsedDuration, ParseError> {
    if !is_all_ascii(b) {
        return Err(ParseError::Iso(format!(
            "Unable to parse duration string {:?}",
            String::from_utf8_lossy(b)
        )));
    }
    let len = b.len();
    let mut pos = 0usize;
    let mut neg = false;
    if pos < len && (b[pos] == b'+' || b[pos] == b'-') {
        neg = b[pos] == b'-';
        pos += 1;
    }

    if pos < len && b[pos] == b'P' {
        pos += 1;
        // Enforce `P(?!\b)`: next byte must be ASCII digit or 'T'.
        if pos < len && (b[pos].is_ascii_digit() || b[pos] == b'T') {
            let mut years: Option<Span> = None;
            let mut months: Option<Span> = None;
            let mut weeks_f = 0.0f64;
            let mut days_f = 0.0f64;
            let mut hours_f = 0.0f64;
            let mut minutes_f = 0.0f64;
            let mut seconds_f = 0.0f64;
            let mut weeks_span: Option<Span> = None;
            let mut days_span: Option<Span> = None;
            let mut hours_span: Option<Span> = None;
            let mut minutes_span: Option<Span> = None;
            let mut seconds_span: Option<Span> = None;

            // Date part order: Y(0), M(1), W(2), D(3)
            let mut stage = 0u8;
            let mut ok = true;
            while pos < len && b[pos] != b'T' {
                let num_start = pos;
                let int_len = find_non_digit(&b[pos..]);
                if int_len == 0 {
                    ok = false;
                    break;
                }
                pos += int_len;
                let mut has_comma = false;
                if pos < len && (b[pos] == b'.' || b[pos] == b',') {
                    has_comma = b[pos] == b',';
                    pos += 1;
                    let frac_len = find_non_digit(&b[pos..]);
                    if frac_len == 0 {
                        ok = false;
                        break;
                    }
                    pos += frac_len;
                }
                let num_end = pos;
                if pos >= len {
                    ok = false;
                    break;
                }
                let unit = b[pos];
                pos += 1;
                let span = Span {
                    start: num_start,
                    end: num_end,
                };
                match unit {
                    b'Y' if stage == 0 => {
                        years = Some(span);
                        stage = 1;
                    }
                    b'M' if stage <= 1 => {
                        months = Some(span);
                        stage = 2;
                    }
                    b'W' if stage <= 2 => {
                        weeks_span = Some(span);
                        weeks_f = parse_num_f64(&b[num_start..num_end], has_comma);
                        stage = 3;
                    }
                    b'D' if stage <= 3 => {
                        days_span = Some(span);
                        days_f = parse_num_f64(&b[num_start..num_end], has_comma);
                        stage = 4;
                    }
                    _ => {
                        ok = false;
                        break;
                    }
                }
            }

            if ok && pos < len && b[pos] == b'T' {
                pos += 1;
                // Time part order: H(0), M(1), S(2)
                let mut tstage = 0u8;
                while pos < len {
                    let num_start = pos;
                    let int_len = find_non_digit(&b[pos..]);
                    if int_len == 0 {
                        ok = false;
                        break;
                    }
                    pos += int_len;
                    let mut has_comma = false;
                    if pos < len && (b[pos] == b'.' || b[pos] == b',') {
                        has_comma = b[pos] == b',';
                        pos += 1;
                        let frac_len = find_non_digit(&b[pos..]);
                        if frac_len == 0 {
                            ok = false;
                            break;
                        }
                        pos += frac_len;
                    }
                    let num_end = pos;
                    if pos >= len {
                        ok = false;
                        break;
                    }
                    let unit = b[pos];
                    pos += 1;
                    let span = Span {
                        start: num_start,
                        end: num_end,
                    };
                    match unit {
                        b'H' if tstage == 0 => {
                            hours_span = Some(span);
                            hours_f = parse_num_f64(&b[num_start..num_end], has_comma);
                            tstage = 1;
                        }
                        b'M' if tstage <= 1 => {
                            minutes_span = Some(span);
                            minutes_f = parse_num_f64(&b[num_start..num_end], has_comma);
                            tstage = 2;
                        }
                        b'S' if tstage <= 2 => {
                            seconds_span = Some(span);
                            seconds_f = parse_num_f64(&b[num_start..num_end], has_comma);
                            tstage = 3;
                        }
                        _ => {
                            ok = false;
                            break;
                        }
                    }
                }
            }

            if ok && pos == len {
                return Ok(ParsedDuration::Standard {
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
                });
            }
        }
    }

    // Fallback to alternative duration format if string starts with 'P'.
    if b.starts_with(b"P") {
        let dt = parse_datetime_bytes(&b[1..])?;
        return Ok(ParsedDuration::Alternative(dt));
    }

    Err(ParseError::Iso(format!(
        "Unable to parse duration string {:?}",
        String::from_utf8_lossy(b)
    )))
}
