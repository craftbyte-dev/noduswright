//! The analemmatic dial.
//!
//! A level ellipse of hour points with an upright gnomon, often a person,
//! who stands on a date scale along the north to south axis. The hour
//! points are the orthographic projection of an equatorial dial's hours
//! onto the ground, and moving the gnomon with the seasons makes its shadow
//! cross the ellipse at the right hour whatever the sun's declination.
//!
//! The ellipse's centre is the origin, `x` runs east and `y` north, and the
//! semi-major axis `major` runs east to west.

use crate::angle;
use crate::geom::Vec2;
use crate::sky;
use crate::sun;
use crate::time::Date;

/// An analemmatic dial at a latitude.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Analemmatic {
    pub latitude: f64,
    /// Half the east to west width of the ellipse.
    pub major: f64,
}

/// Why an analemmatic dial cannot be laid out.
#[derive(Debug, Clone, PartialEq, thiserror::Error)]
pub enum AnalemmaticError {
    #[error("the semi-major axis {0} is not a positive size")]
    Size(f64),
    #[error("at the equator the ellipse closes to a line")]
    Equator,
    #[error("at the pole the date scale runs off to infinity")]
    Pole,
}

impl Analemmatic {
    pub fn new(latitude: f64, major: f64) -> Result<Analemmatic, AnalemmaticError> {
        if !(major.is_finite() && major > 0.0) {
            return Err(AnalemmaticError::Size(major));
        }
        if latitude.abs() < 1.0 {
            return Err(AnalemmaticError::Equator);
        }
        if latitude.abs() > 89.0 {
            return Err(AnalemmaticError::Pole);
        }
        Ok(Analemmatic { latitude, major })
    }

    /// Half the north to south length of the ellipse.
    pub fn minor(&self) -> f64 {
        self.major * angle::sin(self.latitude).abs()
    }

    /// The hour point for an hour angle of the sun.
    pub fn hour_point(&self, hour_angle: f64) -> Vec2 {
        Vec2::new(
            self.major * angle::sin(hour_angle),
            self.major * angle::sin(self.latitude) * angle::cos(hour_angle),
        )
    }

    /// Where the gnomon stands for a declination of the sun.
    pub fn gnomon_at(&self, declination: f64) -> Vec2 {
        Vec2::new(
            0.0,
            self.major * angle::cos(self.latitude) * angle::tan(declination),
        )
    }

    /// The unit direction of the shadow on the ground for the sun at a
    /// declination and hour angle, or `None` when the sun is down.
    pub fn shadow_direction(&self, declination: f64, hour_angle: f64) -> Option<Vec2> {
        let s = sky::direction(self.latitude, declination, hour_angle);
        if s.z <= 0.0 {
            return None;
        }
        let ground = Vec2::new(-s.x, -s.y);
        let len = ground.len();
        (len > 1e-12).then(|| ground * (1.0 / len))
    }

    /// How far the hour point lies off the shadow of a gnomon placed for the
    /// declination. It is zero for a dial laid out right, which is what
    /// makes the dial work; anything else is a mistake in the layout.
    pub fn miss(&self, declination: f64, hour_angle: f64) -> Option<f64> {
        let d = self.shadow_direction(declination, hour_angle)?;
        let to_point = self.hour_point(hour_angle) - self.gnomon_at(declination);
        Some(d.cross(to_point).abs())
    }

    /// How tall the gnomon must be for its shadow to reach the hour point.
    pub fn height_needed(&self, declination: f64, hour_angle: f64) -> Option<f64> {
        let s = sky::direction(self.latitude, declination, hour_angle);
        if s.z <= 0.0 {
            return None;
        }
        let reach = self
            .hour_point(hour_angle)
            .dist(self.gnomon_at(declination));
        Some(reach * angle::tan(sky::altitude(s)))
    }

    /// The date scale: where the gnomon stands on the first of each month
    /// of a year, at noon.
    pub fn date_scale(&self, year: i32) -> Vec<(Date, Vec2)> {
        (1..=12)
            .map(|month| {
                let d = Date {
                    year,
                    month,
                    day: 1,
                };
                (d, self.gnomon_at(sun::on(d, 12.0).declination))
            })
            .collect()
    }
}
