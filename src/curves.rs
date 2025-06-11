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

/// The stretches where `f` gives a point, sampled every `step` from `from`
/// to `to`, each point kept with the value it was found at. The ends of
/// every stretch are found by bisection.
fn stretches<F>(f: &F, from: f64, to: f64, step: f64) -> Vec<Vec<(f64, Vec2)>>
where
    F: Fn(f64) -> Option<Vec2>,
{
    let count = ((to - from) / step).ceil().max(1.0) as usize;
    let at = |k: usize| from + (to - from) * k as f64 / count as f64;
    let mut pieces = Vec::new();
    let mut current = Vec::new();
    let mut prev: Option<(f64, Option<Vec2>)> = None;
    for k in 0..=count {
        let x = at(k);
        let here = f(x);
        if let Some((px, before)) = prev {
            match (before, here) {
                (Some(_), None) => {
                    current.push(edge(f, px, x));
                    pieces.push(std::mem::take(&mut current));
                }
                (None, Some(_)) => current.push(edge(f, x, px)),
                _ => {}
            }
        }
        if let Some(p) = here {
            current.push((x, p));
        }
        prev = Some((x, here));
    }
    if !current.is_empty() {
        pieces.push(current);
    }
    pieces.retain(|p| p.len() >= 2);
    pieces
}

/// Samples `f` from `from` to `to` every `step` and returns the stretches
/// where it gives a point. The ends of every stretch are found to within a
/// millionth of the step by bisection, so a curve stops exactly where the
/// shadow leaves the face rather than at the last whole step.
pub fn trace<F>(f: F, from: f64, to: f64, step: f64) -> Vec<Polyline>
where
    F: Fn(f64) -> Option<Vec2>,
{
    stretches(&f, from, to, step)
        .into_iter()
        .map(|piece| piece.into_iter().map(|(_, p)| p).collect())
        .collect()
}

/// Like [`trace`], but every step is halved again and again while the
/// curve's middle strays more than `tol` from the chord across it, so a
/// tight bend gets as many points as it needs and a straight run no more
/// than the coarse step gives. Ten halvings at most are made.
pub fn trace_fine<F>(f: F, from: f64, to: f64, step: f64, tol: f64) -> Vec<Polyline>
where
    F: Fn(f64) -> Option<Vec2>,
{
    stretches(&f, from, to, step)
        .into_iter()
        .map(|piece| {
            let mut out = vec![piece[0].1];
            for w in piece.windows(2) {
                refine(&f, w[0], w[1], tol, 10, &mut out);
                out.push(w[1].1);
            }
            out
        })
        .collect()
}

/// Adds the points between `a` and `b` that keep the curve within `tol` of
/// its chords.
fn refine<F>(f: &F, a: (f64, Vec2), b: (f64, Vec2), tol: f64, depth: u32, out: &mut Polyline)
where
    F: Fn(f64) -> Option<Vec2>,
{
    if depth == 0 || tol <= 0.0 {
        return;
    }
    let tm = 0.5 * (a.0 + b.0);
    // a gap inside the step is left as it is; the chord bridges it
    let Some(pm) = f(tm) else {
        return;
    };
    let chord = b.1 - a.1;
    let len = chord.len();
    let off = if len < 1e-12 {
        pm.dist(a.1)
    } else {
        (chord.cross(pm - a.1) / len).abs()
    };
    if off > tol {
        refine(f, a, (tm, pm), tol, depth - 1, out);
        out.push(pm);
        refine(f, (tm, pm), b, tol, depth - 1, out);
    }
}

/// The last point given by `f` going from `inside`, where it gives one, to
/// `outside`, where it does not, with the value it was found at.
fn edge<F>(f: &F, inside: f64, outside: f64) -> (f64, Vec2)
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
    (a, best)
}

/// The path of the shadow through the day for a declination of the sun.
/// `step` is in degrees of hour angle, `tol` how far in face units the
/// drawn line may stray from the true curve (0 for no refinement), and
/// `reach` limits how far from the foot of the gnomon a shadow is followed.
/// A curve that runs right round the day, under the midnight sun, comes
/// back as one piece.
pub fn declination_line(
    dial: &Dial,
    declination: f64,
    step: f64,
    tol: f64,
    reach: f64,
) -> Vec<Polyline> {
    let foot = dial.gnomon.foot;
    let f = |h: f64| {
        dial.shadow_at(declination, h)
            .filter(|p| p.dist(foot) <= reach)
    };
    let mut pieces = trace_fine(f, -180.0, 180.0, step, tol);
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

/// The equinox and the two solstices for an obliquity of the ecliptic, at
/// a latitude: south of the equator the summer solstice is the one with the
/// sun furthest south.
pub fn solstices(obliquity: f64, latitude: f64) -> Vec<Named> {
    let summer = if latitude < 0.0 {
        -obliquity
    } else {
        obliquity
    };
    vec![
        Named {
            label: "summer solstice".into(),
            declination: summer,
        },
        Named {
            label: "equinoxes".into(),
            declination: 0.0,
        },
        Named {
            label: "winter solstice".into(),
            declination: -summer,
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
