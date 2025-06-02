//! When the sun is on a face.
//!
//! Before a wall is given a dial it is worth knowing how much sun it gets:
//! a wall facing west of south is in sun all afternoon, a north wall only
//! in the early morning and the evening of summer, which gives it two
//! spells of light a day.

use crate::place::Place;
use crate::plane::Plane;
use crate::sky;
use crate::time::Date;

/// A stretch of a day with the sun on the face, in clock hours.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Spell {
    pub from: f64,
    pub to: f64,
}

impl Spell {
    pub fn hours(&self) -> f64 {
        self.to - self.from
    }
}

/// Whether the sun shines on a face at a clock time on a date.
pub fn is_lit(place: &Place, plane: &Plane, date: Date, clock: f64) -> bool {
    let s = place.sun(date, clock);
    let dir = sky::direction(place.latitude, s.declination, place.hour_angle(date, clock));
    dir.z > 0.0 && dir.dot(plane.normal()) > 0.0
}

/// The clock time where the light changes between `a`, on one side, and
/// `b`, on the other, to within a second.
fn edge(place: &Place, plane: &Plane, date: Date, mut a: f64, mut b: f64) -> f64 {
    let lit_a = is_lit(place, plane, date, a);
    for _ in 0..20 {
        let m = 0.5 * (a + b);
        if is_lit(place, plane, date, m) == lit_a {
            a = m;
        } else {
            b = m;
        }
    }
    0.5 * (a + b)
}

/// The spells of sun on a face through a day of clock time, from midnight
/// to midnight. A face lit at midnight, under the midnight sun, has its
/// spell cut at midnight.
pub fn spells(place: &Place, plane: &Plane, date: Date) -> Vec<Spell> {
    const STEP: f64 = 5.0 / 60.0;
    let mut out = Vec::new();
    let mut start = is_lit(place, plane, date, 0.0).then_some(0.0);
    let mut t = 0.0;
    while t < 24.0 {
        let next = (t + STEP).min(24.0);
        let (was, now) = (
            is_lit(place, plane, date, t),
            is_lit(place, plane, date, next),
        );
        if was != now {
            let at = edge(place, plane, date, t, next);
            if now {
                start = Some(at);
            } else if let Some(from) = start.take() {
                out.push(Spell { from, to: at });
            }
        }
        t = next;
    }
    if let Some(from) = start {
        out.push(Spell { from, to: 24.0 });
    }
    out
}
