//! A dial: a plane at a place, with a gnomon over it.
//!
//! The gnomon is reduced to its nodus, the point whose shadow is read. It
//! stands `height` off the face, square above the foot point. A dial with a
//! straight polar style is the same thing: the style is the line through the
//! nodus parallel to the earth's axis, and it meets the face at the centre
//! of the dial, where every hour line meets.

use crate::geom::{Vec2, Vec3};
use crate::plane::{Plane, Polar};
use crate::sky;

/// Where the nodus stands over the face.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Gnomon {
    /// The point of the face square below the nodus.
    pub foot: Vec2,
    /// How far the nodus stands off the face, in the units of the face.
    pub height: f64,
}

/// A planar dial.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Dial {
    /// Latitude in degrees, north positive.
    pub latitude: f64,
    pub plane: Plane,
    pub gnomon: Gnomon,
}

/// A sun closer than this to the plane of the face, as the cosine of its
/// angle to the normal, casts no usable shadow.
pub const GRAZING: f64 = 1e-9;

impl Dial {
    pub fn new(latitude: f64, plane: Plane, gnomon: Gnomon) -> Dial {
        Dial {
            latitude,
            plane,
            gnomon,
        }
    }

    /// The nodus in the site frame, with the origin of the face at the
    /// origin.
    pub fn nodus(&self) -> Vec3 {
        self.plane.from_face(self.gnomon.foot, self.gnomon.height)
    }

    /// Where a ray from the direction `sun` through the nodus meets the
    /// plane, as long as the sun is in front of the face. The horizon is
    /// not considered.
    pub fn project(&self, sun: Vec3) -> Option<Vec2> {
        let n = self.plane.normal();
        let sn = sun.dot(n);
        if sn <= GRAZING * sun.len() {
            return None;
        }
        let x = self.nodus() - sun * (self.gnomon.height / sn);
        Some(self.plane.to_face(x))
    }

    /// Whether the sun in a direction is above the horizon and shines on the
    /// face.
    pub fn lit(&self, sun: Vec3) -> bool {
        sun.z > 0.0 && sun.dot(self.plane.normal()) > GRAZING * sun.len()
    }

    /// The shadow of the nodus with the sun in a direction, or `None` when
    /// the sun is down or behind the face.
    pub fn shadow(&self, sun: Vec3) -> Option<Vec2> {
        if sun.z <= 0.0 {
            return None;
        }
        self.project(sun)
    }

    /// The shadow of the nodus for a declination and hour angle of the sun.
    pub fn shadow_at(&self, declination: f64, hour_angle: f64) -> Option<Vec2> {
        self.shadow(sky::direction(self.latitude, declination, hour_angle))
    }

    /// The polar style through the nodus.
    pub fn polar(&self) -> Polar {
        self.plane.polar(self.latitude)
    }

    /// The centre of the dial, where the polar style through the nodus meets
    /// the face. A polar dial, whose style runs parallel to the face, has
    /// none.
    pub fn centre(&self) -> Option<Vec2> {
        let style = self.polar().style;
        let sn = style.dot(self.plane.normal());
        if sn.abs() < GRAZING {
            return None;
        }
        let c = self.nodus() - style * (self.gnomon.height / sn);
        Some(self.plane.to_face(c))
    }

    /// The length of the polar style from the centre to the nodus, which is
    /// how long the edge of a gnomon plate has to be.
    pub fn style_length(&self) -> Option<f64> {
        let style = self.polar().style;
        let sn = style.dot(self.plane.normal());
        if sn.abs() < GRAZING {
            None
        } else {
            Some(self.gnomon.height / sn)
        }
    }
}
