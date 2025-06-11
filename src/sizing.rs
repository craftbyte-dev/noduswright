//! Choosing the height of the gnomon.
//!
//! With the foot fixed, every shadow moves away from the foot in proportion
//! to the height of the nodus, so the whole pattern of lines grows and
//! shrinks about the foot. The tallest gnomon a face can take is therefore
//! the smallest of the scales at which each of the points that must be on
//! the face reaches its edge.

use crate::dial::{Dial, Gnomon};
use crate::face::Face;
use crate::geom::Vec2;
use crate::hours::Segment;

/// How far along the ray from `foot` through `foot + dir` the face goes,
/// as a multiple of `dir`.
fn reach_along(face: &Face, foot: Vec2, dir: Vec2) -> f64 {
    let (lo, hi) = face.bounds();
    let far = (hi.x - lo.x + hi.y - lo.y + foot.dist(lo) + foot.dist(hi)) / dir.len();
    let ray = Segment {
        a: foot,
        b: foot + dir * far,
    };
    match face.clip_segment(ray).first() {
        Some(s) if s.a.close_to(foot, 1e-9) => s.b.dist(foot) / dir.len(),
        _ => 0.0,
    }
}

/// A sun further than this, as the cosine of its angle from square to the
/// face, throws its shadow more than three heights out, and that shadow is
/// let run off the face rather than shrink the whole dial to keep it.
pub const SLANT: f64 = 0.34;

/// The tallest nodus over `foot` for which the shadows at every one of the
/// sun's positions `suns`, as declination and hour angle, fall on the face.
/// Positions the sun does not light, or lights only at a slant, are left
/// out. `None` when none of them is left or the foot is off the face.
pub fn fit_height(dial: &Dial, face: &Face, suns: &[(f64, f64)]) -> Option<f64> {
    let foot = dial.gnomon.foot;
    if !face.contains(foot) {
        return None;
    }
    let unit = Dial::new(
        dial.latitude,
        dial.plane,
        Gnomon {
            foot: Vec2::new(0.0, 0.0),
            height: 1.0,
        },
    );
    let mut best: Option<f64> = None;
    let n = dial.plane.normal();
    for &(dec, ha) in suns {
        let sun = crate::sky::direction(dial.latitude, dec, ha);
        // the noon shadows always count, so every date line reaches the
        // face at least at noon
        if ha != 0.0 && sun.dot(n) < SLANT {
            continue;
        }
        let Some(p) = unit.shadow(sun) else {
            continue;
        };
        let scale = if p.len() < 1e-12 {
            f64::INFINITY
        } else {
            reach_along(face, foot, p)
        };
        best = Some(best.map_or(scale, |b: f64| b.min(scale)));
    }
    best.filter(|h| h.is_finite() && *h > 0.0)
}

/// The sun's positions a dial is usually sized to: the solstices and the
/// equinox, at every whole hour from three before to three after noon.
pub fn usual_suns(obliquity: f64) -> Vec<(f64, f64)> {
    let mut out = Vec::new();
    for dec in [-obliquity, 0.0, obliquity] {
        for k in -3..=3 {
            out.push((dec, 15.0 * k as f64));
        }
    }
    out
}
