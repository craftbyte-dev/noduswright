//! Where the sun is.
//!
//! The sun's declination and the equation of time are worked out with the
//! low precision series from Meeus, the same one the NOAA solar calculator
//! uses. It is good to well under a minute of arc and a few seconds of time
//! for centuries either side of 2000, which is far finer than a shadow can
//! be read.

use crate::angle;
use crate::time::{Date, J2000};

/// The sun at one instant, as seen from the centre of the earth.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Sun {
    /// Declination in degrees, north positive.
    pub declination: f64,
    /// Apparent minus mean solar time, in minutes. A dial is fast by this
    /// much: positive in November, negative in February.
    pub equation_of_time: f64,
    /// Apparent ecliptic longitude in degrees, 0 at the March equinox.
    pub longitude: f64,
    /// Obliquity of the ecliptic in degrees.
    pub obliquity: f64,
    /// Right ascension in degrees.
    pub right_ascension: f64,
}

/// Julian centuries since J2000.
fn centuries(jd: f64) -> f64 {
    (jd - J2000) / 36_525.0
}

/// The sun at a Julian day in universal time.
pub fn at_julian_day(jd: f64) -> Sun {
    let t = centuries(jd);
    let l0 = angle::normalize(280.466_46 + t * (36_000.769_83 + 0.000_303_2 * t));
    let m = 357.529_11 + t * (35_999.050_29 - 0.000_153_7 * t);
    let e = 0.016_708_634 - t * (0.000_042_037 + 0.000_000_126_7 * t);
    let c = angle::sin(m) * (1.914_602 - t * (0.004_817 + 0.000_014 * t))
        + angle::sin(2.0 * m) * (0.019_993 - 0.000_101 * t)
        + angle::sin(3.0 * m) * 0.000_289;
    let true_longitude = l0 + c;
    let omega = 125.04 - 1934.136 * t;
    let longitude = angle::normalize(true_longitude - 0.005_69 - 0.004_78 * angle::sin(omega));
    let mean_obliquity =
        23.0 + (26.0 + (21.448 - t * (46.815 + t * (0.000_59 - t * 0.001_813))) / 60.0) / 60.0;
    let obliquity = mean_obliquity + 0.002_56 * angle::cos(omega);
    let declination = angle::asin(angle::sin(obliquity) * angle::sin(longitude));
    let right_ascension = angle::normalize(angle::atan2(
        angle::cos(obliquity) * angle::sin(longitude),
        angle::cos(longitude),
    ));

    let y = angle::tan(obliquity / 2.0).powi(2);
    let eq = y * angle::sin(2.0 * l0) - 2.0 * e * angle::sin(m)
        + 4.0 * e * y * angle::sin(m) * angle::cos(2.0 * l0)
        - 0.5 * y * y * angle::sin(4.0 * l0)
        - 1.25 * e * e * angle::sin(2.0 * m);
    // eq is in radians of hour angle; four minutes of time to the degree
    let equation_of_time = 4.0 * eq.to_degrees();

    Sun {
        declination,
        equation_of_time,
        longitude,
        obliquity,
        right_ascension,
    }
}

/// The sun on a date at a time of day in hours of universal time.
pub fn on(date: Date, hours_ut: f64) -> Sun {
    at_julian_day(date.julian_day(hours_ut))
}

/// The declination of the sun when it stands at an ecliptic longitude, for
/// an obliquity. This is how the zodiac date lines are found: the sun
/// enters each sign at a multiple of 30 degrees of longitude.
pub fn declination_at_longitude(longitude: f64, obliquity: f64) -> f64 {
    angle::asin(angle::sin(obliquity) * angle::sin(longitude))
}

/// The obliquity of the ecliptic in a year, for drawing the solstice lines
/// of a dial meant for that year.
pub fn obliquity_in(year: i32) -> f64 {
    at_julian_day(
        Date {
            year,
            month: 7,
            day: 1,
        }
        .julian_day(0.0),
    )
    .obliquity
}

/// The names of the twelve signs, from the one the sun enters at the March
/// equinox.
pub const SIGNS: [&str; 12] = [
    "Aries",
    "Taurus",
    "Gemini",
    "Cancer",
    "Leo",
    "Virgo",
    "Libra",
    "Scorpio",
    "Sagittarius",
    "Capricorn",
    "Aquarius",
    "Pisces",
];
