//! Lines of the sky rather than of time.
//!
//! A dial can also show where the sun stands: its altitude above the
//! horizon, drawn as curves called almucantars, and its compass bearing,
//! drawn as straight lines. The horizon line, where the shadow lies when
//! the sun is just rising or setting, is straight too: it is where the
//! level plane through the nodus cuts the face. Each is drawn only where
//! the sun actually goes, between the solstices.

use crate::angle;
use crate::curves::{self, Polyline};
use crate::dial::Dial;
use crate::geom::Vec3;
use crate::sky;

/// A line of the sky.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum SkyLine {
    /// The sun on the horizon.
    Horizon,
    /// The sun at this many degrees above the horizon.
    Altitude(f64),
    /// The sun at this bearing, clockwise from north.
    Azimuth(f64),
}

impl SkyLine {
    /// The name of the line on a drawing.
    pub fn label(&self) -> String {
        match self {
            SkyLine::Horizon => "horizon".into(),
            SkyLine::Altitude(a) => format!("altitude {a}°"),
            SkyLine::Azimuth(a) => format!("azimuth {a}°"),
        }
    }
}

/// The shadow for the sun in a direction, as long as it shines on the face
/// and its declination is one it reaches in the year.
fn shadow_in_band(dial: &Dial, dir: Vec3, obliquity: f64) -> Option<crate::geom::Vec2> {
    let (dec, _) = sky::equatorial(dial.latitude, dir);
    if dec.abs() > obliquity {
        return None;
    }
    dial.project(dir)
}

/// The pieces of a sky line on the plane, within `reach` of the foot,
/// with bends filled in to `tol`.
pub fn sky_line(dial: &Dial, line: SkyLine, obliquity: f64, tol: f64, reach: f64) -> Vec<Polyline> {
    let foot = dial.gnomon.foot;
    let within = |p: crate::geom::Vec2| (p.dist(foot) <= reach).then_some(p);
    match line {
        SkyLine::Horizon | SkyLine::Altitude(_) => {
            let alt = match line {
                SkyLine::Altitude(a) => a,
                // a hair above, so the sun still lights the face
                _ => 1e-6,
            };
            let f = |az: f64| {
                shadow_in_band(dial, sky::from_alt_az(alt, az), obliquity).and_then(within)
            };
            let mut pieces = curves::trace_fine(f, 0.0, 360.0, 5.0, tol);
            // a line that runs through north is cut there; join it up
            if pieces.len() >= 2 && f(0.0).is_some() && f(360.0).is_some() {
                let mut last = pieces.pop().unwrap_or_default();
                let first = pieces.remove(0);
                last.extend(first.into_iter().skip(1));
                pieces.insert(0, last);
            }
            pieces
        }
        SkyLine::Azimuth(az) => {
            let f = |alt: f64| {
                shadow_in_band(dial, sky::from_alt_az(alt, az), obliquity).and_then(within)
            };
            curves::trace_fine(f, 1e-6, 90.0 - 1e-6, 1.0, tol)
        }
    }
}

/// The altitude of the sun that throws the shadow on a point of the face.
pub fn altitude_at(dial: &Dial, p: crate::geom::Vec2) -> f64 {
    sky::altitude(dial.nodus() - dial.plane.from_face(p, 0.0))
}

/// The bearing of the sun that throws the shadow on a point of the face.
pub fn azimuth_at(dial: &Dial, p: crate::geom::Vec2) -> f64 {
    sky::azimuth(dial.nodus() - dial.plane.from_face(p, 0.0))
}

/// Whether a bearing is one the sun can stand at above the horizon at a
/// latitude on some day, within the solstices.
pub fn bearing_reached(latitude: f64, azimuth: f64, obliquity: f64) -> bool {
    (1..90).any(|k| {
        let (dec, _) = sky::equatorial(latitude, sky::from_alt_az(k as f64, azimuth));
        dec.abs() <= obliquity
    }) || angle::difference(azimuth, 180.0) < 1e-9
}
