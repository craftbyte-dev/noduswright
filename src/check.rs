//! Looking a design over before anything is cut.
//!
//! These are the questions an experienced dial maker asks of a drawing:
//! does every line asked for appear, is the gnomon the right size for the
//! face, will the numbers crowd, and is the face worth putting a dial on.

use std::fmt;

use crate::hours;
use crate::layout::Layout;
use crate::spec::{Design, Lines};

/// How much an issue matters.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Level {
    /// Something asked for will not be on the dial, or will be wrong.
    Warning,
    /// Worth knowing, but the dial is sound.
    Note,
}

/// One thing found.
#[derive(Debug, Clone, PartialEq)]
pub struct Issue {
    pub level: Level,
    pub message: String,
}

impl fmt::Display for Issue {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let level = match self.level {
            Level::Warning => "warning",
            Level::Note => "note",
        };
        write!(f, "{level}: {}", self.message)
    }
}

/// Hour lines whose outer ends are closer than the face's size divided by
/// this crowd their numbers.
pub const CROWDED: f64 = 25.0;

/// A gnomon shorter than the tallest that fits by this much leaves much of
/// the face bare.
pub const ROOM: f64 = 2.0;

/// A height rounded down to three figures or a tenth, whichever is coarser,
/// so that it still fits.
fn round_down(h: f64) -> f64 {
    let step = if h >= 100.0 { 1.0 } else { 0.1 };
    (h / step).floor() * step
}

/// A style lower than this many degrees spreads the hour lines a long way.
pub const LOW_STYLE: f64 = 10.0;

/// Looks a design and its layout over.
pub fn check(design: &Design, plan: &Layout) -> Vec<Issue> {
    let mut out = Vec::new();
    let mut warn = |m: String| {
        out.push(Issue {
            level: Level::Warning,
            message: m,
        })
    };
    let dial = design.dial();
    let eps = design.obliquity();

    if !plan.face.contains(dial.gnomon.foot) {
        warn("the foot of the gnomon is off the face".into());
    }
    for h in &plan.hours {
        if !h.pieces.is_empty() {
            continue;
        }
        let ha = hours::hour_angle_of(h.time);
        if hours::lit_declinations(&dial, ha, -eps, eps).is_none() {
            warn(format!("{} is never lit on this face", h.label));
        } else {
            warn(format!("{} is lit but misses the face", h.label));
        }
    }
    for c in &plan.curves {
        if c.pieces.is_empty() {
            // which line runs off first depends on the plane: the winter
            // line on a level dial, the summer line on a south wall
            warn(format!(
                "the {} line misses the face: the gnomon may be too tall for it",
                c.label
            ));
        }
    }
    // every other traced line is either on the face or it is not
    let traced = plan
        .mean
        .iter()
        .map(|m| {
            (
                format!("the mean time line for {}", m.label),
                m.pieces.is_empty(),
            )
        })
        .chain(
            plan.sky
                .iter()
                .map(|c| (format!("the {} line", c.label), c.pieces.is_empty())),
        )
        .chain(plan.counted.iter().map(|c| {
            (
                format!("{} hour {}", c.count.name(), c.hour),
                c.pieces.is_empty(),
            )
        }));
    for (what, missing) in traced {
        if missing {
            warn(format!("{what} misses the face"));
        }
    }

    // the tallest gnomon that keeps the shadows round noon on the face
    let fit = crate::sizing::fit_height(&dial, &plan.face, &crate::sizing::usual_suns(eps));
    let mut notes = Vec::new();
    if let Some(fit) = fit {
        let h = dial.gnomon.height;
        if h > fit * 1.001 {
            out.push(Issue {
                level: Level::Warning,
                message: format!(
                    "a gnomon {h} high throws the shadows round noon off the face; {} would keep them on",
                    round_down(fit)
                ),
            });
        } else if h < fit / ROOM {
            notes.push(format!(
                "the gnomon could stand {} high and spread the lines over more of the face",
                round_down(fit)
            ));
        }
    }
    let pol = dial.polar();
    if pol.style_height < LOW_STYLE {
        notes.push(format!(
            "the style stands only {:.1}° off the face, so the hour lines spread far apart",
            pol.style_height
        ));
    }
    // crowding is judged where the numbers go, at the outer ends of the
    // lines, against the room a figure needs on this size of face
    let (lo, hi) = plan.face.bounds();
    let room = (hi.x - lo.x).max(hi.y - lo.y) / CROWDED;
    let ends: Vec<(&str, crate::geom::Vec2)> = plan
        .hours
        .iter()
        .filter_map(|h| {
            let s = h.pieces.first()?;
            let foot = plan.foot;
            let far = if s.a.dist(foot) > s.b.dist(foot) {
                s.a
            } else {
                s.b
            };
            Some((h.label.as_str(), far))
        })
        .collect();
    for w in ends.windows(2) {
        let gap = w[0].1.dist(w[1].1);
        if gap < room {
            notes.push(format!(
                "the numbers for {} and {} would be only {gap:.1} apart",
                w[0].0, w[1].0
            ));
        }
    }
    let lit_hours = (0..96)
        .filter(|k| {
            let ha = -180.0 + 3.75 * *k as f64;
            dial.shadow_at(0.0, ha).is_some()
        })
        .count() as f64
        / 4.0;
    if lit_hours < 4.0 {
        notes.push(format!(
            "the face is lit for only {lit_hours:.1} hours at the equinoxes"
        ));
    }
    // a dial of apparent time alone runs ahead of and behind the clocks
    let keeps_clock_time = design.lines.iter().any(|l| match l {
        Lines::Mean { .. } => true,
        Lines::Hours { shift, .. } => *shift != 0.0,
        _ => false,
    });
    let has_hours = design
        .lines
        .iter()
        .any(|l| matches!(l, Lines::Hours { .. }));
    if has_hours && !keeps_clock_time {
        let corrections: Vec<f64> = (0..365)
            .step_by(4)
            .map(|n| {
                let d = crate::time::Date {
                    year: design.year,
                    month: 1,
                    day: 1,
                }
                .add_days(n);
                design.place.dial_correction(d)
            })
            .collect();
        let most = corrections
            .iter()
            .copied()
            .fold(f64::NEG_INFINITY, f64::max);
        let least = corrections.iter().copied().fold(f64::INFINITY, f64::min);
        notes.push(format!(
            "to get clock time add between {} and {} to the dial through the year; noduswright eot makes the table",
            crate::time::format_minutes(least),
            crate::time::format_minutes(most)
        ));
    }
    let asks_for_hours = design
        .lines
        .iter()
        .any(|l| matches!(l, Lines::Hours { .. } | Lines::Mean { .. }));
    if !asks_for_hours {
        notes.push("no hour lines are asked for".into());
    }
    out.extend(notes.into_iter().map(|m| Issue {
        level: Level::Note,
        message: m,
    }));
    out
}
