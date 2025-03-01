//! Curved lines: the path of the shadow through a day.
//!
//! With the sun's declination held fixed, the shadow of the nodus traces a
//! conic on the face through the day: a straight line at the equinoxes, and
//! otherwise a hyperbola, or an ellipse where the sun never sets. The curve
//! is sampled at a fixed step of hour angle and cut into pieces where the
//! sun goes down, goes behind the face, or the shadow runs out of reach.

use crate::dial::Dial;
use crate::geom::Vec2;
use crate::sun;

/// Connected points on the face.
pub type Polyline = Vec<Vec2>;

/// Samples `f` from `from` to `to` every `step` and returns the stretches
/// where it gives a point. The ends of every stretch are found to within a
/// millionth of the step by bisection, so a curve stops exactly where the
/// shadow leaves the face rather than at the last whole step.
pub fn trace<F>(f: F, from: f64, to: f64, step: f64) -> Vec<Polyline>
where
    F: Fn(f64) -> Option<Vec2>,
{
    let count = ((to - from) / step).ceil().max(1.0) as usize;
    let at = |k: usize| from + (to - from) * k as f64 / count as f64;
    let mut pieces = Vec::new();
    let mut current: Polyline = Vec::new();
    let mut prev: Option<(f64, Option<Vec2>)> = None;
    for k in 0..=count {
        let x = at(k);
        let here = f(x);
        if let Some((px, before)) = prev {
            match (before, here) {
                (Some(_), None) => {
                    current.push(edge(&f, px, x));
                    pieces.push(std::mem::take(&mut current));
                }
                (None, Some(_)) => current.push(edge(&f, x, px)),
                _ => {}
            }
        }
        if let Some(p) = here {
            current.push(p);
        }
        prev = Some((x, here));
    }
    if !current.is_empty() {
        pieces.push(current);
    }
    pieces.retain(|p| p.len() >= 2);
    pieces
}

/// The last point given by `f` going from `inside`, where it gives one, to
/// `outside`, where it does not.
fn edge<F>(f: &F, inside: f64, outside: f64) -> Vec2
where
    F: Fn(f64) -> Option<Vec2>,
{
    let (mut a, mut b) = (inside, outside);
    let mut best = f(a).expect("inside end gives a point");
    for _ in 0..40 {
        let m = 0.5 * (a + b);
        match f(m) {
            Some(p) => {
                best = p;
                a = m;
            }
            None => b = m,
        }
    }
    best
}

/// The path of the shadow through the day for a declination of the sun.
/// `step` is in degrees of hour angle and `reach` limits how far from the
/// foot of the gnomon a shadow is followed. A curve that runs right round
/// the day, under the midnight sun, comes back as one piece.
pub fn declination_line(dial: &Dial, declination: f64, step: f64, reach: f64) -> Vec<Polyline> {
    let foot = dial.gnomon.foot;
    let f = |h: f64| {
        dial.shadow_at(declination, h)
            .filter(|p| p.dist(foot) <= reach)
    };
    let mut pieces = trace(f, -180.0, 180.0, step);
    // a curve lit at midnight is cut at the start and end of the day; join it
    if pieces.len() >= 2 && f(-180.0).is_some() && f(180.0).is_some() {
        let mut last = pieces.pop().unwrap_or_default();
        let first = pieces.remove(0);
        last.extend(first.into_iter().skip(1));
        pieces.insert(0, last);
    }
    pieces
}

/// A declination line worth drawing, with the name it goes by.
#[derive(Debug, Clone, PartialEq)]
pub struct Named {
    pub label: String,
    pub declination: f64,
}

/// The equinox and the two solstices for an obliquity of the ecliptic.
pub fn solstices(obliquity: f64) -> Vec<Named> {
    vec![
        Named {
            label: "summer solstice".into(),
            declination: obliquity,
        },
        Named {
            label: "equinoxes".into(),
            declination: 0.0,
        },
        Named {
            label: "winter solstice".into(),
            declination: -obliquity,
        },
    ]
}

/// The lines for the sun entering each sign of the zodiac. Signs the sun
/// enters at the same declination share a line, so there are seven, from
/// Cancer down to Capricorn.
pub fn zodiac(obliquity: f64) -> Vec<Named> {
    let mut out: Vec<Named> = Vec::new();
    // walk from Cancer at 90 degrees of longitude down to Capricorn at 270,
    // naming each line by the signs entered on it
    for k in 0..7i32 {
        let rising = 90 - 30 * k; // longitudes 90, 60, ... -90
        let falling = 90 + 30 * k; // longitudes 90, 120, ... 270
        let sign = |lon: i32| sun::SIGNS[(lon.rem_euclid(360) / 30) as usize];
        let declination = sun::declination_at_longitude(rising as f64, obliquity);
        let label = if rising.rem_euclid(360) == falling.rem_euclid(360) {
            sign(rising).to_string()
        } else {
            format!("{} and {}", sign(rising), sign(falling))
        };
        out.push(Named { label, declination });
    }
    out
}
