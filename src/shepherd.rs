//! The shepherd's dial, a pillar dial read by the height of the sun.
//!
//! A level gnomon sticks out from the top of an upright cylinder. Turned so
//! that the gnomon stands over the day's column and points at the sun, it
//! throws a shadow straight down the cylinder, as long as the gnomon times
//! the tangent of the sun's altitude. The hours are curves across the
//! columns of the year, and since the sun stands as high an hour before
//! noon as an hour after, each curve serves a morning hour and an
//! afternoon one.
//!
//! The surface is drawn unrolled: `x` runs round the cylinder from the
//! first of January, `y` runs up, with the gnomon at `y = 0` and the
//! shadows below it.

use crate::angle;
use crate::curves::{self, Polyline};
use crate::geom::Vec2;
use crate::sky;
use crate::sun;
use crate::time::{self, Date};

/// A pillar dial.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Shepherd {
    pub latitude: f64,
    /// Length of the gnomon.
    pub gnomon: f64,
    /// Distance round the cylinder.
    pub circumference: f64,
    /// Length of the cylinder below the gnomon.
    pub height: f64,
    pub year: i32,
}

/// Why a pillar dial cannot be laid out.
#[derive(Debug, Clone, PartialEq, thiserror::Error)]
pub enum ShepherdError {
    #[error("{what} {value} is not a positive size")]
    Size { what: &'static str, value: f64 },
}

impl Shepherd {
    pub fn new(
        latitude: f64,
        gnomon: f64,
        circumference: f64,
        height: f64,
        year: i32,
    ) -> Result<Shepherd, ShepherdError> {
        for (what, value) in [
            ("gnomon", gnomon),
            ("circumference", circumference),
            ("height", height),
        ] {
            if !(value.is_finite() && value > 0.0) {
                return Err(ShepherdError::Size { what, value });
            }
        }
        Ok(Shepherd {
            latitude,
            gnomon,
            circumference,
            height,
            year,
        })
    }

    fn days(&self) -> f64 {
        if time::is_leap(self.year) {
            366.0
        } else {
            365.0
        }
    }

    /// How far round the cylinder a day's column is, the first of January
    /// at 0.
    pub fn column(&self, date: Date) -> f64 {
        self.circumference * (date.ordinal() as f64 - 1.0) / self.days()
    }

    /// How far down the cylinder the shadow falls for the sun at a
    /// declination and hour angle, or `None` when the sun is down.
    pub fn drop(&self, declination: f64, hour_angle: f64) -> Option<f64> {
        let alt = sky::altitude(sky::direction(self.latitude, declination, hour_angle));
        (alt > 0.0).then(|| self.gnomon * angle::tan(alt))
    }

    /// The curve for an hour so many hours either side of apparent noon,
    /// traced through the year a day at a time, cut where the shadow runs
    /// off the bottom of the cylinder or the sun is down.
    pub fn hour_curve(&self, from_noon: f64) -> Vec<Polyline> {
        let jan1 = Date {
            year: self.year,
            month: 1,
            day: 1,
        };
        let f = |day: f64| {
            let dec = sun::at_julian_day(jan1.julian_day(12.0) + day).declination;
            let drop = self.drop(dec, 15.0 * from_noon)?;
            (drop <= self.height).then(|| Vec2::new(self.circumference * day / self.days(), -drop))
        };
        curves::trace(f, 0.0, self.days(), 1.0)
    }

    /// The edges of the month columns, the first of each month.
    pub fn months(&self) -> Vec<(Date, f64)> {
        (1..=12)
            .map(|month| {
                let d = Date {
                    year: self.year,
                    month,
                    day: 1,
                };
                (d, self.column(d))
            })
            .collect()
    }
}
