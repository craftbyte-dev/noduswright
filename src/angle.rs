//! Angles in degrees.
//!
//! Dialling is done in degrees throughout: the tables a dial maker checks
//! against are in degrees, and so are the readings taken off a wall. These
//! helpers keep the conversions to radians in one place.

/// Sine of an angle in degrees.
pub fn sin(deg: f64) -> f64 {
    deg.to_radians().sin()
}

/// Cosine of an angle in degrees.
pub fn cos(deg: f64) -> f64 {
    deg.to_radians().cos()
}

/// Tangent of an angle in degrees.
pub fn tan(deg: f64) -> f64 {
    deg.to_radians().tan()
}

/// Arc sine in degrees. The argument is clamped to the range of the sine,
/// so a value pushed just past 1 by rounding still gives 90.
pub fn asin(x: f64) -> f64 {
    x.clamp(-1.0, 1.0).asin().to_degrees()
}

/// Arc cosine in degrees, clamped like [`asin`].
pub fn acos(x: f64) -> f64 {
    x.clamp(-1.0, 1.0).acos().to_degrees()
}

/// Arc tangent in degrees.
pub fn atan(x: f64) -> f64 {
    x.atan().to_degrees()
}

/// Two argument arc tangent in degrees, in (-180, 180].
pub fn atan2(y: f64, x: f64) -> f64 {
    y.atan2(x).to_degrees()
}

/// Brings an angle into [0, 360).
pub fn normalize(deg: f64) -> f64 {
    let r = deg.rem_euclid(360.0);
    // rem_euclid can return 360 itself for tiny negative inputs
    if r >= 360.0 {
        0.0
    } else {
        r
    }
}

/// Brings an angle into (-180, 180].
pub fn signed(deg: f64) -> f64 {
    let r = normalize(deg);
    if r > 180.0 {
        r - 360.0
    } else {
        r
    }
}

/// The smallest angle between two directions, in [0, 180].
pub fn difference(a: f64, b: f64) -> f64 {
    signed(a - b).abs()
}

/// An angle split into degrees, minutes and seconds. The parts are all
/// positive and the sign is kept apart, so that -0.5 degrees is not lost as
/// zero degrees and thirty minutes.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Dms {
    pub negative: bool,
    pub degrees: u32,
    pub minutes: u32,
    pub seconds: f64,
}

impl Dms {
    /// Splits an angle, rounding the seconds to `places` decimals and
    /// carrying into the minutes and degrees when they round up to 60.
    pub fn from_degrees(deg: f64, places: u32) -> Dms {
        let negative = deg < 0.0;
        let scale = 10f64.powi(places as i32);
        let total = (deg.abs() * 3600.0 * scale).round() / scale;
        let degrees = (total / 3600.0).floor();
        let rest = total - degrees * 3600.0;
        let minutes = (rest / 60.0).floor();
        let seconds = ((rest - minutes * 60.0) * scale).round() / scale;
        Dms {
            negative: negative && total > 0.0,
            degrees: degrees as u32,
            minutes: minutes as u32,
            seconds,
        }
    }

    /// Joins the parts back into degrees.
    pub fn to_degrees(self) -> f64 {
        let v = self.degrees as f64 + self.minutes as f64 / 60.0 + self.seconds / 3600.0;
        if self.negative {
            -v
        } else {
            v
        }
    }
}

/// Writes an angle as degrees and minutes with a hemisphere letter, the
/// way a latitude or longitude is written on a dial: `52°12'N`.
pub fn format_dm(deg: f64, positive: char, negative: char) -> String {
    // round the whole angle to minutes once; rounding the seconds first and
    // then the minutes from them can carry a minute too far
    let total = (deg.abs() * 60.0).round() as u64;
    let (degrees, minutes) = (total / 60, total % 60);
    let letter = if deg < 0.0 && total > 0 {
        negative
    } else {
        positive
    };
    format!("{degrees}°{minutes:02}'{letter}")
}

/// Writes an angle as signed degrees with a fixed number of decimals.
pub fn format_deg(deg: f64, places: usize) -> String {
    let v = if deg.abs() < 0.5 * 10f64.powi(-(places as i32)) {
        0.0
    } else {
        deg
    };
    format!("{v:.places$}°")
}
