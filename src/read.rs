//! Reading a dial: from where the shadow falls back to the time and date.
//!
//! The line from the shadow to the nodus points at the sun, so a shadow
//! point gives the sun's declination and hour angle outright. The hour
//! angle is apparent time. The declination is reached twice a year, once
//! with the sun climbing and once falling, so the date comes in two
//! candidates, and the clock time follows from each date's equation of
//! time.

use crate::geom::Vec2;
use crate::sky;
use crate::spec::Design;
use crate::sun;
use crate::time::{self, Date};

/// What a shadow point says.
#[derive(Debug, Clone, PartialEq)]
pub struct Reading {
    pub declination: f64,
    pub hour_angle: f64,
    /// Apparent solar time in hours.
    pub apparent: f64,
    pub altitude: f64,
    pub azimuth: f64,
    /// Whether the sun could throw this shadow: above the horizon and in
    /// front of the face.
    pub possible: bool,
    /// The days of the dial's year with the sun at this declination, with
    /// the clock time on each. One day at the solstices, none when the sun
    /// never reaches the declination.
    pub dates: Vec<(Date, f64)>,
}

/// The days of a year on which the sun's declination at noon passes
/// `declination`, the nearer day of each crossing.
pub fn dates_with_declination(year: i32, declination: f64) -> Vec<Date> {
    let jan1 = Date {
        year,
        month: 1,
        day: 1,
    };
    let days = if time::is_leap(year) { 366 } else { 365 };
    let dec = |n: i64| sun::on(jan1.add_days(n), 12.0).declination - declination;
    let mut out = Vec::new();
    for n in 0..days - 1 {
        let (a, b) = (dec(n), dec(n + 1));
        if a == 0.0 || a.signum() != b.signum() && b != 0.0 {
            out.push(jan1.add_days(if a.abs() <= b.abs() { n } else { n + 1 }));
        }
    }
    out.dedup();
    out
}

/// Reads a shadow point on the face of a design.
pub fn read_shadow(design: &Design, p: Vec2) -> Reading {
    let dial = design.dial();
    let towards = dial.nodus() - dial.plane.from_face(p, 0.0);
    let (declination, hour_angle) = sky::equatorial(dial.latitude, towards);
    let altitude = sky::altitude(towards);
    let azimuth = sky::azimuth(towards);
    let possible = dial.lit(towards.unit().unwrap_or(towards));
    let apparent = (12.0 + hour_angle / 15.0).rem_euclid(24.0);
    let eps = design.obliquity();
    let dates = if declination.abs() > eps + 0.05 {
        Vec::new()
    } else {
        let mut found = dates_with_declination(design.year, declination);
        if found.is_empty() {
            // at a solstice the declination is touched rather than crossed
            let (month, day) = if declination > 0.0 { (6, 21) } else { (12, 21) };
            found.push(Date {
                year: design.year,
                month,
                day,
            });
        }
        found
            .into_iter()
            .map(|d| (d, design.place.clock_time(d, apparent)))
            .collect()
    };
    Reading {
        declination,
        hour_angle,
        apparent,
        altitude,
        azimuth,
        possible,
        dates,
    }
}
