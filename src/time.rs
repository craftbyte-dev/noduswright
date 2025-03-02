//! Calendar dates, Julian days and times of day.
//!
//! Only the Gregorian calendar is handled. A dial set out for a date before
//! 1583 would need the Julian calendar and a different sun anyway.

use std::fmt;

/// Why a date or time could not be read.
#[derive(Debug, Clone, PartialEq)]
pub enum TimeError {
    BadDate(String),
    NoSuchDay { year: i32, month: u32, day: u32 },
    BeforeGregorian(i32),
    BadTime(String),
    BadOffset(String),
}

impl fmt::Display for TimeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            TimeError::BadDate(s) => write!(f, "{s:?} is not a date like 2025-06-21"),
            TimeError::NoSuchDay { year, month, day } => {
                write!(
                    f,
                    "{year:04}-{month:02}-{day:02} is not a day of the calendar"
                )
            }
            TimeError::BeforeGregorian(y) => {
                write!(f, "{y} is before the Gregorian calendar")
            }
            TimeError::BadTime(s) => write!(f, "{s:?} is not a time like 14:30"),
            TimeError::BadOffset(s) => write!(f, "{s:?} is not an offset like +01:00"),
        }
    }
}

impl std::error::Error for TimeError {}

/// A day of the Gregorian calendar.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Date {
    pub year: i32,
    pub month: u32,
    pub day: u32,
}

/// Whether a year has a 29th of February.
pub fn is_leap(year: i32) -> bool {
    (year % 4 == 0 && year % 100 != 0) || year % 400 == 0
}

/// The number of days in a month, or 0 for a month that does not exist.
pub fn days_in_month(year: i32, month: u32) -> u32 {
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if is_leap(year) => 29,
        2 => 28,
        _ => 0,
    }
}

/// The Julian day of 2000 January 1 at noon, the J2000 epoch.
pub const J2000: f64 = 2_451_545.0;

impl Date {
    pub fn new(year: i32, month: u32, day: u32) -> Result<Date, TimeError> {
        if year < 1583 {
            return Err(TimeError::BeforeGregorian(year));
        }
        if day == 0 || day > days_in_month(year, month) {
            return Err(TimeError::NoSuchDay { year, month, day });
        }
        Ok(Date { year, month, day })
    }

    /// Reads a date written `YYYY-MM-DD`.
    pub fn parse(s: &str) -> Result<Date, TimeError> {
        let bad = || TimeError::BadDate(s.to_string());
        let mut parts = s.trim().split('-');
        let mut next = || -> Result<&str, TimeError> { parts.next().ok_or_else(bad) };
        let (y, m, d) = (next()?, next()?, next()?);
        if parts.next().is_some() || y.len() != 4 || m.len() != 2 || d.len() != 2 {
            return Err(bad());
        }
        let num = |p: &str| p.parse::<u32>().map_err(|_| bad());
        Date::new(num(y)? as i32, num(m)?, num(d)?)
    }

    /// The day of the year, 1 for the first of January.
    pub fn ordinal(self) -> u32 {
        (1..self.month)
            .map(|m| days_in_month(self.year, m))
            .sum::<u32>()
            + self.day
    }

    /// The date that is day `n` of a year, counting the first of January as 1.
    pub fn from_ordinal(year: i32, n: u32) -> Result<Date, TimeError> {
        let mut left = n;
        for month in 1..=12 {
            let len = days_in_month(year, month);
            if left >= 1 && left <= len {
                return Date::new(year, month, left);
            }
            left = left.saturating_sub(len);
        }
        Err(TimeError::NoSuchDay {
            year,
            month: 13,
            day: n,
        })
    }

    /// The Julian day at a time of day in hours of universal time.
    pub fn julian_day(self, hours: f64) -> f64 {
        let (mut y, mut m) = (self.year as f64, self.month as f64);
        if self.month <= 2 {
            y -= 1.0;
            m += 12.0;
        }
        let a = (y / 100.0).floor();
        let b = 2.0 - a + (a / 4.0).floor();
        (365.25 * (y + 4716.0)).floor() + (30.6001 * (m + 1.0)).floor() + self.day as f64 + b
            - 1524.5
            + hours / 24.0
    }

    /// The date and the hours of the day for a Julian day.
    pub fn from_julian_day(jd: f64) -> (Date, f64) {
        let z = (jd + 0.5).floor();
        let f = jd + 0.5 - z;
        let alpha = ((z - 1_867_216.25) / 36_524.25).floor();
        let a = z + 1.0 + alpha - (alpha / 4.0).floor();
        let b = a + 1524.0;
        let c = ((b - 122.1) / 365.25).floor();
        let d = (365.25 * c).floor();
        let e = ((b - d) / 30.6001).floor();
        let day = b - d - (30.6001 * e).floor();
        let month = if e < 14.0 { e - 1.0 } else { e - 13.0 };
        let year = if month > 2.0 { c - 4716.0 } else { c - 4715.0 };
        let date = Date {
            year: year as i32,
            month: month as u32,
            day: day as u32,
        };
        (date, f * 24.0)
    }

    /// The date `n` days later, or earlier for a negative `n`.
    pub fn add_days(self, n: i64) -> Date {
        Date::from_julian_day(self.julian_day(12.0) + n as f64).0
    }

    /// The number of days from `self` to `other`.
    pub fn days_until(self, other: Date) -> i64 {
        (other.julian_day(12.0) - self.julian_day(12.0)).round() as i64
    }
}

impl fmt::Display for Date {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:04}-{:02}-{:02}", self.year, self.month, self.day)
    }
}

/// Reads a time of day written `HH:MM` or `HH:MM:SS` and returns hours.
/// `24:00` is allowed, as the end of a day.
pub fn parse_time(s: &str) -> Result<f64, TimeError> {
    let bad = || TimeError::BadTime(s.to_string());
    let parts: Vec<&str> = s.trim().split(':').collect();
    if parts.len() < 2 || parts.len() > 3 || parts.iter().any(|p| p.is_empty()) {
        return Err(bad());
    }
    let h: u32 = parts[0].parse().map_err(|_| bad())?;
    let m: u32 = parts[1].parse().map_err(|_| bad())?;
    let sec: f64 = match parts.get(2) {
        Some(p) => p.parse().map_err(|_| bad())?,
        None => 0.0,
    };
    if m >= 60 || !(0.0..60.0).contains(&sec) || h > 24 || (h == 24 && (m > 0 || sec > 0.0)) {
        return Err(bad());
    }
    Ok(h as f64 + m as f64 / 60.0 + sec / 3600.0)
}

/// Writes hours as `HH:MM`, rounding to the minute and wrapping at midnight.
pub fn format_time(hours: f64) -> String {
    let minutes = (hours * 60.0).round().rem_euclid(1440.0) as u32;
    format!("{:02}:{:02}", minutes / 60, minutes % 60)
}

/// Writes hours as `HH:MM:SS`, wrapping at midnight.
pub fn format_time_seconds(hours: f64) -> String {
    let secs = (hours * 3600.0).round().rem_euclid(86_400.0) as u32;
    format!("{:02}:{:02}:{:02}", secs / 3600, secs / 60 % 60, secs % 60)
}

/// Writes a signed number of minutes as `+16m 25s`, the way the equation of
/// time is given in tables.
pub fn format_minutes(minutes: f64) -> String {
    let secs = (minutes * 60.0).round() as i64;
    let sign = if secs < 0 { '-' } else { '+' };
    let secs = secs.abs();
    format!("{sign}{}m {:02}s", secs / 60, secs % 60)
}

/// Reads an offset from universal time such as `+01:00`, `-5`, `+5:30` or
/// `UTC+2`, and returns hours.
pub fn parse_offset(s: &str) -> Result<f64, TimeError> {
    let bad = || TimeError::BadOffset(s.to_string());
    let t = s.trim();
    let t = t
        .strip_prefix("UTC")
        .or_else(|| t.strip_prefix("GMT"))
        .unwrap_or(t);
    if t.is_empty() {
        return Ok(0.0);
    }
    let (sign, body) = match t.as_bytes()[0] {
        b'+' => (1.0, &t[1..]),
        b'-' => (-1.0, &t[1..]),
        _ => (1.0, t),
    };
    let (h, m) = match body.split_once(':') {
        Some((h, m)) => (h, m),
        None => (body, "0"),
    };
    let h: u32 = h.parse().map_err(|_| bad())?;
    let m: u32 = m.parse().map_err(|_| bad())?;
    if h > 14 || m >= 60 || (m != 0 && m % 15 != 0) {
        return Err(bad());
    }
    Ok(sign * (h as f64 + m as f64 / 60.0))
}

/// Writes an offset from universal time in hours as `+01:00`.
pub fn format_offset(hours: f64) -> String {
    let minutes = (hours * 60.0).round() as i64;
    let sign = if minutes < 0 { '-' } else { '+' };
    let minutes = minutes.abs();
    format!("{sign}{:02}:{:02}", minutes / 60, minutes % 60)
}

/// Writes a number of minutes as hours and minutes, `2h 25m`, rounding to
/// the minute.
pub fn format_span(minutes: f64) -> String {
    let m = minutes.abs().round() as i64;
    let sign = if minutes < 0.0 && m > 0 { "-" } else { "" };
    if m < 60 {
        format!("{sign}{m}m")
    } else {
        format!("{sign}{}h {:02}m", m / 60, m % 60)
    }
}
