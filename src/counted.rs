//! Hours counted from sunrise or sunset.
//!
//! Before clocks kept mean time, Italian towns counted the hours of the day
//! from the previous sunset, so that the 24th hour was the end of the
//! working day, and the Babylonian hours counted from sunrise. A dial shows
//! them with lines for a fixed number of hours after the horizon was
//! crossed. For a nodus over a plane these lines come out straight, which
//! is a good check on any drawing of them.
//!
//! Temporary hours split the daylight into twelve equal parts whatever its
//! length. Their lines are not quite straight, but so nearly that the old
//! dial makers drew them with a rule.
//!
//! The horizon is the geometric one, with no allowance for refraction, as
//! it was on the old dials.

use crate::angle;
use crate::curves::{self, Polyline};
use crate::dial::Dial;
use crate::sky;

/// Which way the hours are counted.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Count {
    /// Hours since sunset.
    Italian,
    /// Hours since sunrise.
    Babylonian,
    /// Twelfths of the daylight, long in summer and short in winter: the
    /// temporary or unequal hours of the ancient and the church dials. The
    /// sixth ends at noon and the twelfth at sunset.
    Temporary,
}

impl Count {
    pub fn name(self) -> &'static str {
        match self {
            Count::Italian => "italian",
            Count::Babylonian => "babylonian",
            Count::Temporary => "temporary",
        }
    }
}

/// The hour angle at which `hours` have passed since sunset or sunrise for
/// a declination, or for temporary hours the end of the hour numbered
/// `hours`. `None` when the sun neither rises nor sets that day.
pub fn hour_angle(count: Count, latitude: f64, declination: f64, hours: f64) -> Option<f64> {
    let set = sky::geometric_sunset(latitude, declination)?;
    if set >= 180.0 {
        return None;
    }
    let h = match count {
        // sunset was at +set the day before
        Count::Italian => set + 15.0 * hours - 360.0,
        Count::Babylonian => -set + 15.0 * hours,
        Count::Temporary => -set + hours * set / 6.0,
    };
    Some(angle::signed(h))
}

/// The line for an hour counted from the horizon, traced across the year's
/// declinations from `lo` to `hi`. It is followed through steps of a
/// quarter degree of declination and cut where the shadow leaves the face
/// or runs beyond `reach` of the foot.
pub fn counted_line(
    dial: &Dial,
    count: Count,
    hours: f64,
    lo: f64,
    hi: f64,
    reach: f64,
) -> Vec<Polyline> {
    let foot = dial.gnomon.foot;
    let f = |dec: f64| {
        let h = hour_angle(count, dial.latitude, dec, hours)?;
        dial.shadow_at(dec, h).filter(|p| p.dist(foot) <= reach)
    };
    curves::trace(f, lo, hi, 0.25)
}
