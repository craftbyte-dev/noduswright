//! The numbers written against the hour lines.
//!
//! Dials are numbered in roman figures as often as not, and many write four
//! as IIII, the clockmaker's four, which balances VIII across the face. A
//! twelve hour dial numbers one in the afternoon as I again.

use std::fmt;

/// Roman or arabic figures.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Style {
    Arabic,
    Roman,
}

/// How hours are numbered.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Numerals {
    pub style: Style,
    /// Count the hours to 12 and start again, rather than to 24.
    pub twelve: bool,
    /// Write four as IV rather than IIII.
    pub subtractive_four: bool,
    /// Number the lines between the hours too, as `9:30`.
    pub between: bool,
    /// Hours that summer time puts the clocks ahead, for a second set of
    /// figures beside the first.
    pub summer: Option<f64>,
}

impl Default for Numerals {
    fn default() -> Numerals {
        Numerals {
            style: Style::Arabic,
            twelve: false,
            subtractive_four: false,
            between: false,
            summer: None,
        }
    }
}

/// Why a number cannot be written in roman figures.
#[derive(Debug, Clone, PartialEq, thiserror::Error)]
pub enum RomanError {
    #[error("{0} cannot be written in roman figures")]
    OutOfRange(u32),
}

/// Writes a number from 1 to 3999 in roman figures. Four on its own is
/// IIII unless `subtractive_four` is set; everything else, fourteen
/// included, is written in the usual subtractive way.
pub fn roman(n: u32, subtractive_four: bool) -> Result<String, RomanError> {
    if n == 0 || n > 3999 {
        return Err(RomanError::OutOfRange(n));
    }
    const TABLE: [(u32, &str); 13] = [
        (1000, "M"),
        (900, "CM"),
        (500, "D"),
        (400, "CD"),
        (100, "C"),
        (90, "XC"),
        (50, "L"),
        (40, "XL"),
        (10, "X"),
        (9, "IX"),
        (5, "V"),
        (4, "IV"),
        (1, "I"),
    ];
    let mut left = n;
    let mut out = String::new();
    for (value, figure) in TABLE {
        while left >= value {
            out.push_str(figure);
            left -= value;
        }
    }
    // the clockmaker's four is only ever the four itself
    if n == 4 && !subtractive_four {
        out = "IIII".to_string();
    }
    Ok(out)
}

impl Numerals {
    /// The figure for a time in hours, or `None` when the time falls between
    /// hours and those are not numbered.
    pub fn label(&self, t: f64) -> Option<String> {
        let minutes = (t * 60.0).round() as i64;
        let (hour, minute) = (minutes.div_euclid(60), minutes.rem_euclid(60));
        if minute != 0 && !self.between {
            return None;
        }
        let mut h = hour.rem_euclid(24) as u32;
        if self.twelve {
            h %= 12;
            if h == 0 {
                h = 12;
            }
        } else if h == 0 {
            h = 24;
        }
        let figure = match self.style {
            Style::Arabic => h.to_string(),
            Style::Roman => roman(h, self.subtractive_four).ok()?,
        };
        Some(if minute == 0 {
            figure
        } else {
            format!("{figure}:{minute:02}")
        })
    }
}

impl Numerals {
    /// The summer time figure for a time, if the dial has them.
    pub fn summer_label(&self, t: f64) -> Option<String> {
        self.label(t + self.summer?)
    }
}

impl fmt::Display for Style {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Style::Arabic => "arabic",
            Style::Roman => "roman",
        })
    }
}
