//! Finding which way a wall faces from the sun.
//!
//! A compass is no use against a wall full of iron cramps and wiring, so the
//! dial maker holds a level board square against the wall with a pin
//! upright in it, notes the time to the second, and measures the angle the
//! pin's shadow makes with a line drawn on the board square to the wall.
//! The shadow points straight away from the sun, whose bearing at that
//! moment is known, so the wall's bearing follows. A few readings through a
//! morning are averaged.

use crate::angle;
use crate::place::Place;
use crate::sky;
use crate::time::Date;

/// One reading against the wall.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Observation {
    /// Clock time in hours.
    pub clock: f64,
    /// Degrees from the line square to the wall to the shadow, which runs
    /// back towards the wall; positive when the shadow leans to the right of
    /// someone facing the wall.
    pub angle: f64,
}

/// What a set of readings says about the wall.
#[derive(Debug, Clone, PartialEq)]
pub struct Finding {
    /// The bearing the wall faces, clockwise from north.
    pub facing: f64,
    /// The bearing each reading gave on its own.
    pub each: Vec<f64>,
    /// The sun's bearing at each reading.
    pub sun_azimuths: Vec<f64>,
    /// The largest difference of any one reading from the mean, in degrees.
    pub spread: f64,
}

/// Why the readings cannot be used.
#[derive(Debug, Clone, PartialEq, thiserror::Error)]
pub enum DeclineError {
    #[error("no readings were given")]
    NoReadings,
    #[error("a shadow at {0} degrees from square is not on the board")]
    OffTheBoard(f64),
    #[error("at {0} the sun is below the horizon")]
    SunDown(String),
}

/// The bearing a wall faces, from shadow readings taken on a date.
pub fn wall_facing(
    place: &Place,
    date: Date,
    obs: &[Observation],
) -> Result<Finding, DeclineError> {
    if obs.is_empty() {
        return Err(DeclineError::NoReadings);
    }
    let mut each = Vec::with_capacity(obs.len());
    let mut sun_azimuths = Vec::with_capacity(obs.len());
    for o in obs {
        if o.angle.is_nan() || o.angle.abs() >= 90.0 {
            return Err(DeclineError::OffTheBoard(o.angle));
        }
        let s = place.sun(date, o.clock);
        let dir = sky::direction(
            place.latitude,
            s.declination,
            place.hour_angle(date, o.clock),
        );
        if sky::altitude(dir) <= 0.0 {
            return Err(DeclineError::SunDown(crate::time::format_time_seconds(
                o.clock,
            )));
        }
        let az = sky::azimuth(dir);
        // with the sun in front the shadow runs back into the wall, along
        // the square line when the sun stands square to the wall. Seen by
        // someone facing the wall a shadow leaning right has swung
        // clockwise, which puts the sun anticlockwise of the wall's facing
        each.push(angle::normalize(az - o.angle));
        sun_azimuths.push(az);
    }
    let (sin, cos) = each.iter().fold((0.0, 0.0), |(s, c), b| {
        (s + angle::sin(*b), c + angle::cos(*b))
    });
    let facing = angle::normalize(angle::atan2(sin, cos));
    let spread = each
        .iter()
        .map(|b| angle::difference(*b, facing))
        .fold(0.0, f64::max);
    Ok(Finding {
        facing,
        each,
        sun_azimuths,
        spread,
    })
}
