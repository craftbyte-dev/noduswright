//! Reading latitudes and longitudes in the forms people write them.
//!
//! A dial's place comes off a map, a phone or an old survey, so all of these
//! are accepted for the same latitude:
//!
//! ```text
//! 52.2053   52.2053N   52 12 19 N   52°12'19"N   52°12.3'N   N52 12.3
//! ```
//!
//! A hemisphere letter and a minus sign are not allowed together, since one
//! of them would have to be ignored.

use std::fmt;

/// Why an angle could not be read.
#[derive(Debug, Clone, PartialEq)]
pub enum ParseError {
    Empty,
    BadNumber(String),
    TooManyParts(String),
    MinutesOutOfRange(f64),
    SecondsOutOfRange(f64),
    FractionNotLast(String),
    WrongHemisphere {
        letter: char,
        expected: &'static str,
    },
    SignAndLetter(String),
    OutOfRange {
        value: f64,
        limit: f64,
    },
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ParseError::Empty => write!(f, "no angle given"),
            ParseError::BadNumber(s) => write!(f, "{s:?} is not a number"),
            ParseError::TooManyParts(s) => {
                write!(f, "{s:?} has more than degrees, minutes and seconds")
            }
            ParseError::MinutesOutOfRange(m) => write!(f, "{m} minutes is 60 or more"),
            ParseError::SecondsOutOfRange(s) => write!(f, "{s} seconds is 60 or more"),
            ParseError::FractionNotLast(s) => {
                write!(f, "only the last part of {s:?} may have a fraction")
            }
            ParseError::WrongHemisphere { letter, expected } => {
                write!(f, "{letter} is not one of {expected}")
            }
            ParseError::SignAndLetter(s) => {
                write!(f, "{s:?} has both a sign and a hemisphere letter")
            }
            ParseError::OutOfRange { value, limit } => {
                write!(f, "{value} is outside plus or minus {limit}")
            }
        }
    }
}

impl std::error::Error for ParseError {}

/// Reads a latitude, north positive.
pub fn parse_latitude(s: &str) -> Result<f64, ParseError> {
    parse_with(s, ('N', 'S'), "N or S", 90.0)
}

/// Reads a longitude, east positive.
pub fn parse_longitude(s: &str) -> Result<f64, ParseError> {
    parse_with(s, ('E', 'W'), "E or W", 180.0)
}

/// Reads a signed angle in degrees, minutes and seconds with no hemisphere.
pub fn parse_angle(s: &str) -> Result<f64, ParseError> {
    let t = s.trim();
    if t.is_empty() {
        return Err(ParseError::Empty);
    }
    let (negative, body) = split_sign(t);
    let v = parse_parts(body, t)?;
    Ok(if negative { -v } else { v })
}

fn parse_with(
    s: &str,
    letters: (char, char),
    expected: &'static str,
    limit: f64,
) -> Result<f64, ParseError> {
    let t = s.trim();
    if t.is_empty() {
        return Err(ParseError::Empty);
    }
    let mut body = t;
    let mut letter = None;
    if let Some(c) = body.chars().last().filter(char::is_ascii_alphabetic) {
        letter = Some(c);
        body = &body[..body.len() - 1];
    } else if let Some(c) = body.chars().next().filter(char::is_ascii_alphabetic) {
        letter = Some(c);
        body = &body[1..];
    }
    let (negative, body) = split_sign(body.trim());
    let mut v = parse_parts(body, t)?;
    if let Some(c) = letter {
        if negative {
            return Err(ParseError::SignAndLetter(t.to_string()));
        }
        let c = c.to_ascii_uppercase();
        if c == letters.1 {
            v = -v;
        } else if c != letters.0 {
            return Err(ParseError::WrongHemisphere {
                letter: c,
                expected,
            });
        }
    } else if negative {
        v = -v;
    }
    if v.abs() > limit {
        return Err(ParseError::OutOfRange { value: v, limit });
    }
    Ok(v)
}

fn split_sign(s: &str) -> (bool, &str) {
    if let Some(rest) = s.strip_prefix('-') {
        (true, rest)
    } else if let Some(rest) = s.strip_prefix('+') {
        (false, rest)
    } else {
        (false, s)
    }
}

/// Reads up to three parts separated by spaces or by the usual marks.
fn parse_parts(body: &str, whole: &str) -> Result<f64, ParseError> {
    let spaced: String = body
        .chars()
        .map(|c| match c {
            '°' | '\'' | '"' | '′' | '″' | 'º' | 'd' | 'm' | 's' | ':' => ' ',
            c => c,
        })
        .collect();
    let parts: Vec<&str> = spaced.split_whitespace().collect();
    if parts.is_empty() {
        return Err(ParseError::BadNumber(whole.to_string()));
    }
    if parts.len() > 3 {
        return Err(ParseError::TooManyParts(whole.to_string()));
    }
    let mut values = Vec::with_capacity(3);
    for (i, p) in parts.iter().enumerate() {
        if !p.chars().all(|c| c.is_ascii_digit() || c == '.') {
            return Err(ParseError::BadNumber(p.to_string()));
        }
        let v: f64 = p
            .parse()
            .map_err(|_| ParseError::BadNumber(p.to_string()))?;
        if p.contains('.') && i + 1 < parts.len() {
            return Err(ParseError::FractionNotLast(whole.to_string()));
        }
        values.push(v);
    }
    let minutes = values.get(1).copied().unwrap_or(0.0);
    let seconds = values.get(2).copied().unwrap_or(0.0);
    if minutes >= 60.0 {
        return Err(ParseError::MinutesOutOfRange(minutes));
    }
    if seconds >= 60.0 {
        return Err(ParseError::SecondsOutOfRange(seconds));
    }
    Ok(values[0] + minutes / 60.0 + seconds / 3600.0)
}
