//! The sun's direction in the sky of a place.
//!
//! A direction is a unit [`Vec3`] in the site frame, east, north and up. The
//! hour angle is in degrees from apparent noon, negative in the morning and
//! positive in the afternoon, fifteen degrees to the hour.

use crate::angle;
use crate::geom::Vec3;

/// The direction of the north celestial pole at a latitude. A polar style
/// points along it; in the southern hemisphere it is below the horizon and
/// the style points the other way, at the south pole.
pub fn pole(latitude: f64) -> Vec3 {
    Vec3::new(0.0, angle::cos(latitude), angle::sin(latitude))
}

/// The direction of the sun at a latitude, for its declination and hour
/// angle.
pub fn direction(latitude: f64, declination: f64, hour_angle: f64) -> Vec3 {
    let (sp, cp) = (angle::sin(latitude), angle::cos(latitude));
    let (sd, cd) = (angle::sin(declination), angle::cos(declination));
    let (sh, ch) = (angle::sin(hour_angle), angle::cos(hour_angle));
    Vec3::new(-cd * sh, cp * sd - sp * cd * ch, sp * sd + cp * cd * ch)
}

/// The altitude in degrees of a direction above the horizon.
pub fn altitude(dir: Vec3) -> f64 {
    angle::asin(dir.z / dir.len())
}

/// The azimuth in degrees of a direction, clockwise from north. Straight up
/// and straight down have no azimuth and give 0.
pub fn azimuth(dir: Vec3) -> f64 {
    if dir.x.abs() < 1e-15 && dir.y.abs() < 1e-15 {
        return 0.0;
    }
    angle::normalize(angle::atan2(dir.x, dir.y))
}

/// A direction from its altitude and azimuth.
pub fn from_alt_az(altitude: f64, azimuth: f64) -> Vec3 {
    let c = angle::cos(altitude);
    Vec3::new(
        c * angle::sin(azimuth),
        c * angle::cos(azimuth),
        angle::sin(altitude),
    )
}

/// The declination and hour angle of a direction seen from a latitude, the
/// reverse of [`direction`].
pub fn equatorial(latitude: f64, dir: Vec3) -> (f64, f64) {
    let d = dir.unit().unwrap_or(Vec3::new(0.0, 0.0, 1.0));
    let p = pole(latitude);
    let declination = angle::asin(d.dot(p));
    // the hour angle is measured round the pole from the meridian, which
    // at the equator is the zenith and elsewhere is the zenith tilted
    let meridian = Vec3::new(0.0, -angle::sin(latitude), angle::cos(latitude));
    let west = Vec3::new(-1.0, 0.0, 0.0);
    let hour_angle = angle::atan2(d.dot(west), d.dot(meridian));
    (declination, hour_angle)
}

/// The hour angle at which the sun stands at an altitude, east of the
/// meridian in the morning and west in the afternoon. `None` when the sun
/// never reaches that altitude on the day, and `Some(180)` when it never
/// falls below it.
pub fn hour_angle_at_altitude(latitude: f64, declination: f64, altitude: f64) -> Option<f64> {
    let (sp, cp) = (angle::sin(latitude), angle::cos(latitude));
    let (sd, cd) = (angle::sin(declination), angle::cos(declination));
    let denom = cp * cd;
    if denom.abs() < 1e-12 {
        // at a pole, or the sun at a pole: the altitude does not change
        let fixed = angle::asin(sp * sd);
        return if fixed >= altitude { Some(180.0) } else { None };
    }
    let c = (angle::sin(altitude) - sp * sd) / denom;
    if c > 1.0 {
        None
    } else if c < -1.0 {
        Some(180.0)
    } else {
        Some(angle::acos(c))
    }
}

/// The altitude of the centre of the sun's disc at the moment of rising or
/// setting, allowing for refraction and the disc's half width.
pub const RISING_ALTITUDE: f64 = -0.833;

/// The hour angle of sunset for a declination, from the standard altitude.
/// Sunrise is at the negative of it.
pub fn sunset_hour_angle(latitude: f64, declination: f64) -> Option<f64> {
    hour_angle_at_altitude(latitude, declination, RISING_ALTITUDE)
}

/// The hour angle of sunset on the geometric horizon, which is what fixes
/// the hours that are counted from sunrise or sunset on old dials.
pub fn geometric_sunset(latitude: f64, declination: f64) -> Option<f64> {
    hour_angle_at_altitude(latitude, declination, 0.0)
}

/// Hours between sunrise and sunset.
pub fn day_length(latitude: f64, declination: f64) -> f64 {
    match sunset_hour_angle(latitude, declination) {
        Some(h) => 2.0 * h / 15.0,
        None => 0.0,
    }
}
