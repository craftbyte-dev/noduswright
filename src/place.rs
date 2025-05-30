//! Where a dial stands, and the clocks kept there.
//!
//! Three times matter to a dial maker:
//!
//! - apparent solar time, which is what a plain dial shows, with noon when
//!   the sun crosses the meridian;
//! - local mean time, apparent time less the equation of time;
//! - zone time, mean time on the zone's central meridian, which is what the
//!   clocks show. The longitude correction is the difference between the
//!   place's meridian and the zone's, four minutes to the degree.

use crate::angle;
use crate::sky;
use crate::sun::{self, Sun};
use crate::time::Date;

/// The latitude, longitude and time zone of a dial.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Place {
    /// Degrees, north positive.
    pub latitude: f64,
    /// Degrees, east positive.
    pub longitude: f64,
    /// Hours ahead of universal time kept by the clocks, without summer time.
    pub zone: f64,
}

/// Why a place is not usable.
#[derive(Debug, Clone, PartialEq, thiserror::Error)]
pub enum PlaceError {
    #[error("latitude {0} is outside plus or minus 90")]
    Latitude(f64),
    #[error("longitude {0} is outside plus or minus 180")]
    Longitude(f64),
    #[error("zone {0} hours is not a time zone")]
    Zone(f64),
}

impl Place {
    pub fn new(latitude: f64, longitude: f64, zone: f64) -> Result<Place, PlaceError> {
        if !latitude.is_finite() || latitude.abs() > 90.0 {
            return Err(PlaceError::Latitude(latitude));
        }
        if !longitude.is_finite() || longitude.abs() > 180.0 {
            return Err(PlaceError::Longitude(longitude));
        }
        if !(-12.0..=14.0).contains(&zone) || (zone * 4.0).fract() != 0.0 {
            return Err(PlaceError::Zone(zone));
        }
        Ok(Place {
            latitude,
            longitude,
            zone,
        })
    }

    /// Minutes by which local mean time is ahead of zone time: positive east
    /// of the zone's meridian.
    pub fn longitude_correction(&self) -> f64 {
        4.0 * (self.longitude - 15.0 * self.zone)
    }

    /// The sun at a clock time on a date.
    pub fn sun(&self, date: Date, clock: f64) -> Sun {
        sun::on(date, clock - self.zone)
    }

    /// Local mean time at a clock time.
    pub fn mean_time(&self, clock: f64) -> f64 {
        clock + self.longitude_correction() / 60.0
    }

    /// Apparent solar time at a clock time on a date.
    pub fn apparent_time(&self, date: Date, clock: f64) -> f64 {
        self.mean_time(clock) + self.sun(date, clock).equation_of_time / 60.0
    }

    /// The sun's hour angle at a clock time on a date.
    pub fn hour_angle(&self, date: Date, clock: f64) -> f64 {
        angle::signed(15.0 * (self.apparent_time(date, clock) - 12.0))
    }

    /// The clock time at which apparent time reaches `apparent` hours. The
    /// equation of time is taken at the answer, so it is found by repeating.
    pub fn clock_time(&self, date: Date, apparent: f64) -> f64 {
        let mut clock = apparent - self.longitude_correction() / 60.0;
        for _ in 0..4 {
            let eot = self.sun(date, clock).equation_of_time;
            clock = apparent - self.longitude_correction() / 60.0 - eot / 60.0;
        }
        clock
    }

    /// The clock time of apparent noon.
    pub fn noon(&self, date: Date) -> f64 {
        self.clock_time(date, 12.0)
    }

    /// The clock times of sunrise and sunset, or `None` on a day the sun
    /// stays up or stays down.
    pub fn sunrise_sunset(&self, date: Date) -> Option<(f64, f64)> {
        let mut out = [0.0; 2];
        for (k, sign) in [-1.0, 1.0].into_iter().enumerate() {
            let mut clock = self.noon(date) + sign * 6.0;
            for _ in 0..4 {
                let dec = self.sun(date, clock).declination;
                let h = sky::sunset_hour_angle(self.latitude, dec)?;
                if h >= 180.0 {
                    return None;
                }
                clock = self.clock_time(date, 12.0 + sign * h / 15.0);
            }
            out[k] = clock;
        }
        Some((out[0], out[1]))
    }
}

impl Place {
    /// Minutes to add to what a plain dial reads at noon on a date to get
    /// the time the clocks show: the equation of time taken off, and the
    /// longitude correction too.
    pub fn dial_correction(&self, date: Date) -> f64 {
        (self.noon(date) - 12.0) * 60.0
    }
}
