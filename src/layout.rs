//! Every line of a dial, worked out and cut to its face.

use crate::analemma;
use crate::counted::{self, Count};
use crate::curves::{self, Polyline};
use crate::face::Face;
use crate::geom::Vec2;
use crate::hours::{self, Segment};
use crate::skylines::{self, SkyLine};
use crate::spec::{Design, Extent, Lines};
use crate::time;

/// The hour lines for one time.
#[derive(Debug, Clone, PartialEq)]
pub struct HourMark {
    /// Apparent solar time in hours.
    pub time: f64,
    /// The hour angle the line is drawn for, which differs from the time's
    /// by the longitude correction on lines that keep zone time.
    pub hour_angle: f64,
    pub label: String,
    /// The figure written against the line on the dial, if it has one.
    pub numeral: Option<String>,
    /// The summer time figure, on dials that carry them.
    pub summer: Option<String>,
    /// What is left of the line on the face. Usually one piece, none when
    /// the hour misses the face or is never lit, more on an outline with a
    /// hollow in it.
    pub pieces: Vec<Segment>,
}

/// One declination line.
#[derive(Debug, Clone, PartialEq)]
pub struct Curve {
    pub label: String,
    pub declination: f64,
    pub pieces: Vec<Polyline>,
}

/// A line of hours counted from the horizon.
#[derive(Debug, Clone, PartialEq)]
pub struct CountedMark {
    pub count: Count,
    pub hour: u32,
    pub pieces: Vec<Polyline>,
}

/// A line of the sky: the horizon, an altitude or a bearing.
#[derive(Debug, Clone, PartialEq)]
pub struct SkyMark {
    pub line: SkyLine,
    pub label: String,
    pub pieces: Vec<Polyline>,
}

/// A mean time line for one clock time.
#[derive(Debug, Clone, PartialEq)]
pub struct MeanMark {
    /// Clock time in hours.
    pub time: f64,
    pub label: String,
    pub pieces: Vec<Polyline>,
}

/// A dial set out.
#[derive(Debug, Clone, PartialEq)]
pub struct Layout {
    pub name: String,
    pub face: Face,
    /// The foot of the gnomon, under the nodus.
    pub foot: Vec2,
    /// The centre of the dial, if it has one and it is on the face.
    pub centre: Option<Vec2>,
    pub hours: Vec<HourMark>,
    pub curves: Vec<Curve>,
    pub mean: Vec<MeanMark>,
    pub counted: Vec<CountedMark>,
    pub sky: Vec<SkyMark>,
    /// The substyle across the face, the line the gnomon plate stands on.
    pub substyle: Vec<Segment>,
}

/// Degrees of hour angle between the first samples of a declination line,
/// before the bends are filled in.
pub const STEP: f64 = 5.0;

/// How far a drawn curve may stray from the true one, as a part of the
/// size of the face: a tenth of a millimetre on a dial half a metre across.
pub const TOLERANCE: f64 = 2e-4;

/// The label of an apparent time on a dial: the hour alone on the hour, and
/// hours and minutes between.
pub fn hour_label(t: f64) -> String {
    let minutes = (t * 60.0).round() as i64;
    if minutes % 60 == 0 {
        format!("{}", minutes / 60)
    } else {
        time::format_time(t)
    }
}

/// Sets out a design.
pub fn lay_out(design: &Design) -> Layout {
    let dial = design.dial();
    let face = design.face.clone();
    // nothing beyond the furthest corner of the face can show on it
    let reach = face.furthest_from(dial.gnomon.foot) * 1.01 + dial.gnomon.height * 0.01;
    let eps = design.obliquity();
    let (lo, hi) = face.bounds();
    let tol = (hi.x - lo.x).max(hi.y - lo.y) * TOLERANCE;
    let mut hours_out = Vec::new();
    let mut curves_out = Vec::new();
    let mut mean_out = Vec::new();
    let mut counted_out = Vec::new();
    let mut sky_out = Vec::new();
    for set in &design.lines {
        match set {
            Lines::Hours {
                times,
                extent,
                shift,
            } => {
                for &t in times {
                    let ha = hours::hour_angle_of(t) + shift;
                    let seg = match extent {
                        Extent::Dates => {
                            hours::hour_line(&dial, ha, -eps, eps, reach).map(|l| l.segment)
                        }
                        Extent::Style => hours::style_line(&dial, ha, -eps, eps, reach),
                    };
                    let pieces = seg.map(|s| face.clip_segment(s)).unwrap_or_default();
                    hours_out.push(HourMark {
                        time: t,
                        hour_angle: ha,
                        label: hour_label(t),
                        numeral: design.numerals.label(t),
                        summer: design.numerals.summer_label(t),
                        pieces,
                    });
                }
            }
            Lines::Sky(lines) => {
                for line in lines {
                    let pieces = skylines::sky_line(&dial, *line, eps, tol, reach).cut(&face);
                    sky_out.push(SkyMark {
                        line: *line,
                        label: line.label(),
                        pieces,
                    });
                }
            }
            Lines::Counted { count, hours } => {
                for &hour in hours {
                    let pieces =
                        counted::counted_line(&dial, *count, hour as f64, -eps, eps, reach)
                            .cut(&face);
                    counted_out.push(CountedMark {
                        count: *count,
                        hour,
                        pieces,
                    });
                }
            }
            Lines::Mean { times, clock, half } => {
                for &t in times {
                    let pieces = analemma::mean_time_line(
                        &dial,
                        &design.place,
                        *clock,
                        *half,
                        design.year,
                        t,
                        reach,
                    )
                    .cut(&face);
                    mean_out.push(MeanMark {
                        time: t,
                        label: hour_label(t),
                        pieces,
                    });
                }
            }
            Lines::Declinations(named) => {
                for n in named {
                    let pieces =
                        curves::declination_line(&dial, n.declination, STEP, tol, reach).cut(&face);
                    curves_out.push(Curve {
                        label: n.label.clone(),
                        declination: n.declination,
                        pieces,
                    });
                }
            }
        }
    }
    // the substyle runs both ways through the foot, as far as the face goes
    let heading = dial.polar().substyle.to_radians();
    let along = Vec2::new(heading.cos(), heading.sin()) * reach;
    let substyle = face.clip_segment(Segment {
        a: dial.gnomon.foot - along,
        b: dial.gnomon.foot + along,
    });
    Layout {
        name: design.name.clone(),
        foot: dial.gnomon.foot,
        centre: dial.centre().filter(|c| face.contains(*c)),
        face,
        hours: hours_out,
        curves: curves_out,
        mean: mean_out,
        counted: counted_out,
        sky: sky_out,
        substyle,
    }
}

/// Cutting traced lines to the outline of a face.
trait Cut {
    fn cut(self, face: &Face) -> Vec<Polyline>;
}

impl Cut for Vec<Polyline> {
    fn cut(self, face: &Face) -> Vec<Polyline> {
        self.iter().flat_map(|p| face.clip_polyline(p)).collect()
    }
}
