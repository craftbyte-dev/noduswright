//! Hour lines of mean time.
//!
//! A plain dial shows apparent time, which runs up to a quarter of an hour
//! ahead of or behind the clocks through the year. A dial that keeps clock
//! time draws each hour as the path of the shadow at that clock time on
//! every day of the year: a figure of eight, the analemma, whose width is
//! the equation of time and whose length is the sun's swing in declination.

use crate::curves::{self, Polyline};
use crate::dial::Dial;
use crate::place::Place;
use crate::sky;
use crate::sun;
use crate::time::Date;

/// Which clock a mean time line keeps.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Clock {
    /// The zone's clocks, with the longitude correction built in.
    Zone,
    /// Local mean time, for the place's own meridian.
    Local,
}

/// Which part of the year a line is drawn for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Half {
    /// The whole year: the closed figure of eight.
    Both,
    /// From the winter solstice to the summer solstice, the sun climbing.
    Rising,
    /// From the summer solstice to the winter solstice, the sun falling.
    Falling,
}

/// The direction of the sun at a clock time `day` days after the first of
/// January of a year, the fraction of the day included.
pub fn sun_at(place: &Place, clock: Clock, year: i32, day: f64, hours: f64) -> crate::geom::Vec3 {
    let jan1 = Date {
        year,
        month: 1,
        day: 1,
    };
    let offset = match clock {
        Clock::Zone => place.zone,
        // local mean time is universal time moved by the longitude
        Clock::Local => place.longitude / 15.0,
    };
    let jd = jan1.julian_day(hours - offset) + day;
    let s = sun::at_julian_day(jd);
    let ut = hours - offset;
    let apparent = ut + place.longitude / 15.0 + s.equation_of_time / 60.0;
    sky::direction(place.latitude, s.declination, 15.0 * (apparent - 12.0))
}

/// The days of a year the half asked for covers, counted from the first of
/// January, with the solstices placed on the days the sun turns.
fn span(half: Half, year: i32) -> (f64, f64) {
    let length = if crate::time::is_leap(year) {
        366.0
    } else {
        365.0
    };
    // the solstices fall close to the 21st of June and of December
    let june = Date {
        year,
        month: 6,
        day: 21,
    }
    .ordinal() as f64
        - 1.0;
    let december = Date {
        year,
        month: 12,
        day: 21,
    }
    .ordinal() as f64
        - 1.0;
    match half {
        Half::Both => (0.0, length),
        Half::Falling => (june, december),
        // from the December solstice of the year before
        Half::Rising => (december - length, june),
    }
}

/// The mean time line for a clock time in hours, as pieces where the shadow
/// is on the face within `reach` of the foot. Days are followed one at a
/// time, with the ends found by bisection.
pub fn mean_time_line(
    dial: &Dial,
    place: &Place,
    clock: Clock,
    half: Half,
    year: i32,
    hours: f64,
    reach: f64,
) -> Vec<Polyline> {
    let foot = dial.gnomon.foot;
    let f = |day: f64| {
        dial.shadow(sun_at(place, clock, year, day, hours))
            .filter(|p| p.dist(foot) <= reach)
    };
    let (from, to) = span(half, year);
    curves::trace(f, from, to, 1.0)
}
