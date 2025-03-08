//! The outline of a dial's face, and cutting lines to it.
//!
//! Lines are worked out on the infinite plane and then cut to the face, so
//! a face of any outline gets the same lines. A segment is cut by finding
//! every place it crosses the outline and keeping the pieces whose middles
//! are inside, which works for outlines that are not convex too.

use std::fmt;

use crate::curves::Polyline;
use crate::geom::Vec2;
use crate::hours::Segment;

/// The outline of a face, in face coordinates.
#[derive(Debug, Clone, PartialEq)]
pub enum Face {
    /// From the origin to `width` across and `height` up.
    Rectangle {
        width: f64,
        height: f64,
    },
    Circle {
        centre: Vec2,
        radius: f64,
    },
    /// Corners in order, either way round. The last joins back to the first.
    Polygon(Vec<Vec2>),
}

/// Why an outline cannot be used.
#[derive(Debug, Clone, PartialEq)]
pub enum FaceError {
    Size(String),
    TooFewCorners(usize),
    NoArea,
}

impl fmt::Display for FaceError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            FaceError::Size(m) => write!(f, "{m}"),
            FaceError::TooFewCorners(n) => {
                write!(f, "a polygon needs at least 3 corners, not {n}")
            }
            FaceError::NoArea => write!(f, "the polygon encloses no area"),
        }
    }
}

impl std::error::Error for FaceError {}

const EPS: f64 = 1e-12;

impl Face {
    /// Checks the outline has a size.
    pub fn check(&self) -> Result<(), FaceError> {
        let positive = |v: f64, what: &str| {
            if v.is_finite() && v > 0.0 {
                Ok(())
            } else {
                Err(FaceError::Size(format!(
                    "{what} {v} is not a positive size"
                )))
            }
        };
        match self {
            Face::Rectangle { width, height } => {
                positive(*width, "width")?;
                positive(*height, "height")
            }
            Face::Circle { radius, .. } => positive(*radius, "radius"),
            Face::Polygon(pts) => {
                if pts.len() < 3 {
                    return Err(FaceError::TooFewCorners(pts.len()));
                }
                if area(pts).abs() < EPS {
                    return Err(FaceError::NoArea);
                }
                Ok(())
            }
        }
    }

    /// The corners of the smallest upright box round the face.
    pub fn bounds(&self) -> (Vec2, Vec2) {
        match self {
            Face::Rectangle { width, height } => (Vec2::new(0.0, 0.0), Vec2::new(*width, *height)),
            Face::Circle { centre, radius } => (
                Vec2::new(centre.x - radius, centre.y - radius),
                Vec2::new(centre.x + radius, centre.y + radius),
            ),
            Face::Polygon(pts) => {
                let mut lo = pts[0];
                let mut hi = pts[0];
                for p in pts {
                    lo = Vec2::new(lo.x.min(p.x), lo.y.min(p.y));
                    hi = Vec2::new(hi.x.max(p.x), hi.y.max(p.y));
                }
                (lo, hi)
            }
        }
    }

    /// The furthest any point of the face lies from a point.
    pub fn furthest_from(&self, p: Vec2) -> f64 {
        match self {
            Face::Circle { centre, radius } => centre.dist(p) + radius,
            _ => self.outline().iter().map(|c| c.dist(p)).fold(0.0, f64::max),
        }
    }

    /// Whether a point is inside the face or on its edge.
    pub fn contains(&self, p: Vec2) -> bool {
        match self {
            Face::Rectangle { width, height } => {
                p.x >= -EPS && p.y >= -EPS && p.x <= width + EPS && p.y <= height + EPS
            }
            Face::Circle { centre, radius } => p.dist(*centre) <= radius + EPS,
            Face::Polygon(pts) => {
                let mut inside = false;
                let n = pts.len();
                for i in 0..n {
                    let (a, b) = (pts[i], pts[(i + 1) % n]);
                    if (a.y > p.y) != (b.y > p.y) {
                        let x = a.x + (p.y - a.y) * (b.x - a.x) / (b.y - a.y);
                        if p.x < x {
                            inside = !inside;
                        }
                    }
                }
                inside
            }
        }
    }

    /// The outline as a closed ring of points. A circle is given as a
    /// polygon of 180 sides.
    pub fn outline(&self) -> Polyline {
        let mut ring = match self {
            Face::Rectangle { width, height } => vec![
                Vec2::new(0.0, 0.0),
                Vec2::new(*width, 0.0),
                Vec2::new(*width, *height),
                Vec2::new(0.0, *height),
            ],
            Face::Circle { centre, radius } => (0..180)
                .map(|k| {
                    let a = (k as f64 * 2.0).to_radians();
                    Vec2::new(centre.x + radius * a.cos(), centre.y + radius * a.sin())
                })
                .collect(),
            Face::Polygon(pts) => pts.clone(),
        };
        ring.push(ring[0]);
        ring
    }

    /// Where a segment crosses the outline, as fractions along it.
    fn crossings(&self, a: Vec2, b: Vec2) -> Vec<f64> {
        let d = b - a;
        let mut out = Vec::new();
        match self {
            Face::Circle { centre, radius } => {
                let w = a - *centre;
                let qa = d.dot(d);
                let qb = 2.0 * w.dot(d);
                let qc = w.dot(w) - radius * radius;
                let disc = qb * qb - 4.0 * qa * qc;
                if qa > EPS && disc > 0.0 {
                    let s = disc.sqrt();
                    out.push((-qb - s) / (2.0 * qa));
                    out.push((-qb + s) / (2.0 * qa));
                }
            }
            _ => {
                let ring = self.outline();
                for w in ring.windows(2) {
                    let (c, e) = (w[0], w[1] - w[0]);
                    let denom = d.cross(e);
                    if denom.abs() < EPS {
                        continue;
                    }
                    let t = (c - a).cross(e) / denom;
                    let s = (c - a).cross(d) / denom;
                    if (-EPS..=1.0 + EPS).contains(&s) {
                        out.push(t);
                    }
                }
            }
        }
        out.retain(|t| *t > EPS && *t < 1.0 - EPS);
        out
    }

    /// The pieces of a segment inside the face.
    pub fn clip_segment(&self, seg: Segment) -> Vec<Segment> {
        let mut ts = vec![0.0, 1.0];
        ts.extend(self.crossings(seg.a, seg.b));
        ts.sort_by(f64::total_cmp);
        let mut out: Vec<Segment> = Vec::new();
        for w in ts.windows(2) {
            if w[1] - w[0] < EPS {
                continue;
            }
            let mid = seg.a.lerp(seg.b, 0.5 * (w[0] + w[1]));
            if !self.contains(mid) {
                continue;
            }
            let piece = Segment {
                a: seg.a.lerp(seg.b, w[0]),
                b: seg.a.lerp(seg.b, w[1]),
            };
            // pieces that touch are one piece
            match out.last_mut() {
                Some(last) if last.b.close_to(piece.a, 1e-9) => last.b = piece.b,
                _ => out.push(piece),
            }
        }
        out
    }

    /// The pieces of a polyline inside the face.
    pub fn clip_polyline(&self, line: &[Vec2]) -> Vec<Polyline> {
        let mut out: Vec<Polyline> = Vec::new();
        for w in line.windows(2) {
            for piece in self.clip_segment(Segment { a: w[0], b: w[1] }) {
                match out.last_mut() {
                    Some(last) if last.last().is_some_and(|p| p.close_to(piece.a, 1e-9)) => {
                        last.push(piece.b)
                    }
                    _ => out.push(vec![piece.a, piece.b]),
                }
            }
        }
        out
    }
}

/// The signed area of a polygon, positive when its corners run
/// anticlockwise.
pub fn area(pts: &[Vec2]) -> f64 {
    let n = pts.len();
    (0..n).map(|i| pts[i].cross(pts[(i + 1) % n])).sum::<f64>() / 2.0
}
