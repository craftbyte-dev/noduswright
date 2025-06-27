//! Hour lines of apparent solar time.
//!
//! The sun at a fixed hour angle lies on a great circle through the poles,
//! and as its declination changes the shadow of the nodus runs along a
//! straight line on the face: the hour line. Writing the sun's direction as
//! `e + t p`, with `e` on the equator, `p` the pole and `t` the tangent of
//! the declination, every condition on the line is linear in `t`, so the
//! stretch of it the shadow actually reaches is found exactly.

use crate::angle;
use crate::dial::{Dial, GRAZING};
use crate::geom::{Vec2, Vec3};
use crate::sky;

/// A straight piece of line on the face.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Segment {
    pub a: Vec2,
    pub b: Vec2,
}

impl Segment {
    pub fn len(&self) -> f64 {
        self.a.dist(self.b)
    }

    /// Heading from `a` to `b` in degrees anticlockwise from the face's `u`.
    pub fn heading(&self) -> f64 {
        (self.b - self.a).heading()
    }

    pub fn midpoint(&self) -> Vec2 {
        self.a.lerp(self.b, 0.5)
    }
}

/// An hour line, with the declinations at its two ends.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HourLine {
    pub hour_angle: f64,
    pub segment: Segment,
    /// The declinations of the sun when the shadow is at `segment.a` and
    /// `segment.b`.
    pub declinations: (f64, f64),
}

/// How the lit stretch of an hour line ends at one side.
#[derive(Debug, Clone, Copy, PartialEq)]
enum End {
    /// The declination limit asked for, or the horizon.
    Finite(f64),
    /// The sun grazing the face, where the shadow runs off to infinity.
    Grazing(f64),
}

impl End {
    fn t(self) -> f64 {
        match self {
            End::Finite(t) | End::Grazing(t) => t,
        }
    }
}

/// The equator and pole directions for an hour angle, `e` and `p`.
fn basis(dial: &Dial, hour_angle: f64) -> (Vec3, Vec3) {
    (
        sky::direction(dial.latitude, 0.0, hour_angle),
        sky::pole(dial.latitude),
    )
}

/// The tangents of the declinations between `lo` and `hi` for which the sun
/// at an hour angle is up and in front of the face.
fn lit_range(dial: &Dial, hour_angle: f64, lo: f64, hi: f64) -> Option<(End, End)> {
    let (e, p) = basis(dial, hour_angle);
    let n = dial.plane.normal();
    let mut low = End::Finite(angle::tan(lo));
    let mut high = End::Finite(angle::tan(hi));
    // each condition reads a + b t > 0
    for (a, b, face) in [(e.dot(n), p.dot(n), true), (e.z, p.z, false)] {
        if b.abs() < 1e-12 {
            if a <= GRAZING {
                return None;
            }
            continue;
        }
        let t0 = -a / b;
        let end = if face {
            End::Grazing(t0)
        } else {
            End::Finite(t0)
        };
        if b > 0.0 && t0 >= low.t() {
            low = end;
        } else if b < 0.0 && t0 <= high.t() {
            high = end;
        }
    }
    if low.t() >= high.t() {
        None
    } else {
        Some((low, high))
    }
}

/// The declinations, between `lo` and `hi`, for which the sun at an hour
/// angle is up and shines on the face.
pub fn lit_declinations(dial: &Dial, hour_angle: f64, lo: f64, hi: f64) -> Option<(f64, f64)> {
    let (a, b) = lit_range(dial, hour_angle, lo, hi)?;
    Some((angle::atan(a.t()), angle::atan(b.t())))
}

/// The shadow for the sun at `e + t p`, without regard to the horizon.
fn at(dial: &Dial, hour_angle: f64, t: f64) -> Option<Vec2> {
    let (e, p) = basis(dial, hour_angle);
    dial.project(e + p * t)
}

/// The whole hour line, as a point on it and a unit direction along which
/// `t` increases.
fn carrier(dial: &Dial, hour_angle: f64, t0: f64, t1: f64) -> Option<(Vec2, Vec2)> {
    let a = at(dial, hour_angle, t0)?;
    let b = at(dial, hour_angle, t1)?;
    let d = b - a;
    let len = d.len();
    if len < 1e-12 {
        return None;
    }
    Some((a, d * (1.0 / len)))
}

/// Where a line through `q` along unit `d` enters and leaves the circle of
/// radius `r` round `c`, as distances along the line.
fn circle_span(q: Vec2, d: Vec2, c: Vec2, r: f64) -> Option<(f64, f64)> {
    let w = q - c;
    let b = w.dot(d);
    let disc = b * b - (w.dot(w) - r * r);
    if disc <= 0.0 {
        return None;
    }
    let s = disc.sqrt();
    Some((-b - s, -b + s))
}

/// The stretch of an hour line the shadow reaches while the declination is
/// between `lo` and `hi`. Where the sun grazes the face the line would run
/// to infinity, so it is cut off `reach` from the foot of the gnomon.
pub fn hour_line(dial: &Dial, hour_angle: f64, lo: f64, hi: f64, reach: f64) -> Option<HourLine> {
    let (low, high) = lit_range(dial, hour_angle, lo, hi)?;
    let (t0, t1) = (low.t(), high.t());
    let inset = (t1 - t0) * 1e-3;
    let (q, d) = carrier(dial, hour_angle, t0 + inset, t1 - inset)?;
    let pos = |t: f64| at(dial, hour_angle, t).map(|x| (x - q).dot(d));
    let s0 = match low {
        End::Finite(t) => pos(t)?,
        End::Grazing(_) => f64::NEG_INFINITY,
    };
    let s1 = match high {
        End::Finite(t) => pos(t)?,
        End::Grazing(_) => f64::INFINITY,
    };
    let (c0, c1) = circle_span(q, d, dial.gnomon.foot, reach)?;
    let (a, b) = (s0.max(c0), s1.min(c1));
    if a >= b {
        return None;
    }
    let segment = Segment {
        a: q + d * a,
        b: q + d * b,
    };
    let dec_at =
        |x: Vec2| sky::equatorial(dial.latitude, dial.nodus() - dial.plane.from_face(x, 0.0)).0;
    Some(HourLine {
        hour_angle,
        segment,
        declinations: (dec_at(segment.a), dec_at(segment.b)),
    })
}

/// The hour line as a dial with a long polar style shows it: from the
/// centre of the dial out to `reach` from the foot, on the side the shadow
/// falls. A polar dial has no centre, and its lines run the whole way
/// across. The hour must be lit on some day with declination between `lo`
/// and `hi`.
pub fn style_line(dial: &Dial, hour_angle: f64, lo: f64, hi: f64, reach: f64) -> Option<Segment> {
    let (low, high) = lit_range(dial, hour_angle, lo, hi)?;
    let (t0, t1) = (low.t(), high.t());
    let inset = (t1 - t0) * 1e-3;
    let (q, d) = carrier(dial, hour_angle, t0 + inset, t1 - inset)?;
    let (c0, c1) = circle_span(q, d, dial.gnomon.foot, reach)?;
    // the line runs from the centre outwards, so `a` is always the centre
    let (start, end) = match dial.centre() {
        None => (c0, c1),
        Some(c) => {
            let sc = (c - q).dot(d);
            let lit = at(dial, hour_angle, (t0 + t1) / 2.0).map(|x| (x - q).dot(d))?;
            if lit >= sc {
                (sc.max(c0), c1)
            } else {
                (sc.min(c1), c0)
            }
        }
    };
    // nothing is left when the centre is beyond the reach on the far side
    let room = match dial.centre() {
        None => end - start,
        Some(c) => {
            let sc = (c - q).dot(d);
            if start >= sc - 1e-9 && end > start {
                end - start
            } else if start <= sc + 1e-9 && end < start {
                start - end
            } else {
                0.0
            }
        }
    };
    if room <= 1e-12 {
        return None;
    }
    Some(Segment {
        a: q + d * start,
        b: q + d * end,
    })
}

/// The hour angle for an apparent solar time in hours.
pub fn hour_angle_of(hours: f64) -> f64 {
    15.0 * (hours - 12.0)
}

/// Apparent times from `from` to `to` hours, every `step` minutes.
pub fn times(from: f64, to: f64, step: f64) -> Vec<f64> {
    let count = ((to - from) * 60.0 / step + 1e-9).floor() as usize;
    (0..=count).map(|k| from + k as f64 * step / 60.0).collect()
}

/// How one hour line is set out from the centre of a dial.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Setting {
    /// Apparent time in hours.
    pub time: f64,
    /// Degrees from the substyle, positive clockwise as the face is seen.
    pub from_substyle: f64,
    /// Degrees from the reference line, positive clockwise as the face is
    /// seen. The reference is straight down from the centre on a wall or a
    /// sloping face, and north on a level one.
    pub from_reference: f64,
    /// On a polar dial, which has no centre, the distance of the hour line
    /// from the substyle in units of the gnomon height; `None` otherwise.
    pub offset: Option<f64>,
}

/// The clockwise angle as seen from the front of a face, from a reference
/// heading to a heading, both anticlockwise from `u`.
fn clockwise(from: f64, to: f64) -> f64 {
    let c = -angle::signed(to - from);
    // a half turn reads the same either way; call it plus
    if c <= -180.0 + 1e-9 {
        180.0
    } else {
        c
    }
}

/// The setting out table for hours of apparent time: every hour that is
/// lit on some day between the declinations `lo` and `hi`.
pub fn setting_out(dial: &Dial, times: &[f64], lo: f64, hi: f64) -> Vec<Setting> {
    let pol = dial.polar();
    let reference = if dial.plane.is_level() { 90.0 } else { -90.0 };
    let reach = 1e6 * dial.gnomon.height;
    let mut out = Vec::new();
    for &t in times {
        let ha = hour_angle_of(t);
        let Some(seg) = style_line(dial, ha, lo, hi, reach) else {
            continue;
        };
        let setting = match dial.centre() {
            Some(_) => Setting {
                time: t,
                from_substyle: clockwise(pol.substyle, seg.heading()),
                from_reference: clockwise(reference, seg.heading()),
                offset: None,
            },
            None => {
                // the lines are parallel to the substyle; measure across
                let across = Vec2::new(-angle::sin(pol.substyle), angle::cos(pol.substyle));
                let off = (seg.midpoint() - dial.gnomon.foot).dot(across);
                Setting {
                    time: t,
                    from_substyle: 0.0,
                    from_reference: clockwise(reference, pol.substyle),
                    offset: Some(-off / dial.gnomon.height),
                }
            }
        };
        out.push(setting);
    }
    out
}
