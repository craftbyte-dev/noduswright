//! The plane a dial is drawn on.
//!
//! A plane is given by the compass bearing its face looks towards and by its
//! tilt from the horizontal: 0 for a horizontal dial looking up, 90 for a
//! wall, more than 90 for a face that leans forward over the viewer, and
//! 180 for a ceiling.
//!
//! Points on the face use two axes in the plane. `u` runs to the right of
//! someone standing in front of the dial and looking at it, and is always
//! level; `v` runs up the face. On a horizontal dial, where every direction
//! is level, `u` is east and `v` north.

use std::fmt;

use crate::angle;
use crate::geom::{Vec2, Vec3, EAST, NORTH, UP};
use crate::sky;

/// The orientation of a dial's face.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Plane {
    /// Bearing in degrees, clockwise from north, of the direction the face
    /// looks towards. Ignored when the plane is horizontal.
    pub facing: f64,
    /// Degrees from the horizontal, from 0 to 180.
    pub tilt: f64,
}

/// Why a plane is not usable.
#[derive(Debug, Clone, PartialEq)]
pub enum PlaneError {
    Facing(f64),
    Tilt(f64),
}

impl fmt::Display for PlaneError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            PlaneError::Facing(v) => write!(f, "facing {v} is not a bearing"),
            PlaneError::Tilt(v) => write!(f, "tilt {v} is outside 0 to 180"),
        }
    }
}

impl std::error::Error for PlaneError {}

/// Planes this close to level, in degrees, are treated as level.
const LEVEL: f64 = 1e-9;

impl Plane {
    pub fn new(facing: f64, tilt: f64) -> Result<Plane, PlaneError> {
        if !facing.is_finite() {
            return Err(PlaneError::Facing(facing));
        }
        if !(0.0..=180.0).contains(&tilt) {
            return Err(PlaneError::Tilt(tilt));
        }
        Ok(Plane {
            facing: angle::normalize(facing),
            tilt,
        })
    }

    /// A horizontal dial.
    pub fn horizontal() -> Plane {
        Plane {
            facing: 180.0,
            tilt: 0.0,
        }
    }

    /// A vertical dial on a wall facing a bearing.
    pub fn vertical(facing: f64) -> Plane {
        Plane {
            facing: angle::normalize(facing),
            tilt: 90.0,
        }
    }

    /// Whether the face is level, looking straight up or straight down.
    pub fn is_level(&self) -> bool {
        self.tilt < LEVEL || self.tilt > 180.0 - LEVEL
    }

    /// The unit normal, pointing out of the face.
    pub fn normal(&self) -> Vec3 {
        let s = angle::sin(self.tilt);
        Vec3::new(
            s * angle::sin(self.facing),
            s * angle::cos(self.facing),
            angle::cos(self.tilt),
        )
    }

    /// The two axes of the face, `u` to the viewer's right and `v` up the
    /// face.
    pub fn axes(&self) -> (Vec3, Vec3) {
        let n = self.normal();
        if self.is_level() {
            let v = if self.tilt < 90.0 { NORTH } else { -NORTH };
            return (EAST, v);
        }
        let u = UP.cross(n).unit().unwrap_or(EAST);
        (u, n.cross(u))
    }

    /// A point in the site frame seen in face coordinates. The part of it
    /// off the face is dropped.
    pub fn to_face(&self, p: Vec3) -> Vec2 {
        let (u, v) = self.axes();
        Vec2::new(p.dot(u), p.dot(v))
    }

    /// A point of the face in the site frame, raised `height` off the face.
    pub fn from_face(&self, p: Vec2, height: f64) -> Vec3 {
        let (u, v) = self.axes();
        u * p.x + v * p.y + self.normal() * height
    }

    /// The gnomonic declination: how far the face turns from due south, in
    /// degrees, positive towards the west. A wall facing south south west
    /// declines 22.5 west.
    pub fn declination(&self) -> f64 {
        angle::signed(self.facing - 180.0)
    }

    /// How far the face leans back from vertical, in degrees. Negative for a
    /// face that leans forward.
    pub fn reclination(&self) -> f64 {
        90.0 - self.tilt
    }
}

/// How a polar style stands on a plane at a latitude.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Polar {
    /// Angle in degrees between the style and the face. 90 for an equatorial
    /// dial, 0 for a polar dial whose style is parallel to the face.
    pub style_height: f64,
    /// Direction of the substyle, the line under the style, as a heading on
    /// the face in degrees anticlockwise from `u`. It points from the centre
    /// of the dial the way the style leans.
    pub substyle: f64,
    /// Hour angle in degrees at which the shadow lies along the substyle.
    pub longitude_difference: f64,
    /// Unit direction of the style in the site frame, from the centre of the
    /// dial out towards the nodus.
    pub style: Vec3,
}

impl Plane {
    /// The polar style of a dial on this plane at a latitude.
    pub fn polar(&self, latitude: f64) -> Polar {
        let n = self.normal();
        let p = sky::pole(latitude);
        let pn = p.dot(n);
        let style = if pn < 0.0 { -p } else { p };
        let under = style - n * style.dot(n);
        let substyle = self.to_face(under).heading();
        let (_, longitude_difference) = sky::equatorial(latitude, n);
        Polar {
            style_height: angle::asin(pn.abs()),
            substyle,
            longitude_difference,
            style,
        }
    }
}
