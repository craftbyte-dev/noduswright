//! A dial described in a TOML file.
//!
//! ```toml
//! name = "South porch"
//! year = 2025
//!
//! [place]
//! latitude = "52 12 N"
//! longitude = "0 7 E"
//! zone = "+00:00"
//!
//! [plane]
//! facing = 200.5    # the bearing the face looks towards
//! tilt = 90         # a wall
//!
//! [gnomon]
//! foot = [300, 380] # from the bottom left of the face
//! height = 120
//!
//! [face]
//! shape = "rectangle"
//! width = 600
//! height = 450
//!
//! [numerals]
//! style = "roman"   # or arabic
//! clock = 12        # or 24
//!
//! [[lines]]
//! kind = "hours"
//! from = "06:00"
//! to = "18:00"
//! every = 60
//!
//! [[lines]]
//! kind = "declinations"
//! set = "solstices"
//! ```
//!
//! Face coordinates are measured from the bottom left corner of the face,
//! `x` to the right and `y` up, in whatever unit the dial is made in.

use std::fmt;
use std::path::Path;

use serde::Deserialize;

use crate::analemma::{Clock, Half};
use crate::coord;
use crate::counted::Count;
use crate::curves::{self, Named};
use crate::dial::{Dial, Gnomon};
use crate::face::Face;
use crate::geom::Vec2;
use crate::numerals::{Numerals, Style};
use crate::place::Place;
use crate::plane::Plane;
use crate::skylines::SkyLine;
use crate::sun;
use crate::time::{self, Date};

/// Why a spec could not be used.
#[derive(Debug, Clone, PartialEq, thiserror::Error)]
pub enum SpecError {
    /// The file could not be read.
    #[error("{0}")]
    Io(String),
    /// The text is not TOML of the right shape.
    #[error("{}", .0.trim_end())]
    Toml(String),
    /// A value is the right shape but cannot be used.
    #[error("{field}: {message}")]
    Field { field: String, message: String },
}

fn field(field: impl Into<String>, message: impl fmt::Display) -> SpecError {
    SpecError::Field {
        field: field.into(),
        message: message.to_string(),
    }
}

/// A number, or text to be read as one.
#[derive(Debug, Clone, Deserialize)]
#[serde(untagged)]
enum NumOrText {
    Num(f64),
    Text(String),
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct RawSpec {
    name: Option<String>,
    year: Option<i32>,
    place: RawPlace,
    plane: RawPlane,
    gnomon: RawGnomon,
    face: Option<RawFace>,
    numerals: Option<RawNumerals>,
    drawing: Option<RawDrawing>,
    #[serde(default)]
    lines: Vec<RawLines>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct RawDrawing {
    units: Option<String>,
    margin: Option<f64>,
    numbers: Option<bool>,
    date_labels: Option<bool>,
    construction: Option<bool>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct RawNumerals {
    style: Option<String>,
    clock: Option<u32>,
    four: Option<String>,
    between: Option<bool>,
    summer: Option<f64>,
}

#[derive(Debug, Deserialize)]
#[serde(tag = "shape", rename_all = "lowercase", deny_unknown_fields)]
enum RawFace {
    Rectangle { width: f64, height: f64 },
    Circle { centre: [f64; 2], radius: f64 },
    Polygon { points: Vec<[f64; 2]> },
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct RawPlace {
    latitude: NumOrText,
    #[serde(default)]
    longitude: Option<NumOrText>,
    #[serde(default)]
    zone: Option<NumOrText>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct RawPlane {
    facing: Option<f64>,
    tilt: f64,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct RawGnomon {
    foot: [f64; 2],
    height: Option<f64>,
    style: Option<f64>,
}

#[derive(Debug, Deserialize)]
#[serde(tag = "kind", rename_all = "lowercase", deny_unknown_fields)]
enum RawLines {
    Hours {
        from: Option<String>,
        to: Option<String>,
        every: Option<f64>,
        extent: Option<String>,
        correction: Option<bool>,
    },
    Mean {
        from: Option<String>,
        to: Option<String>,
        every: Option<f64>,
        clock: Option<String>,
        half: Option<String>,
    },
    Italian {
        from: Option<u32>,
        to: Option<u32>,
    },
    Babylonian {
        from: Option<u32>,
        to: Option<u32>,
    },
    Temporary {
        from: Option<u32>,
        to: Option<u32>,
    },
    Horizon {},
    Altitude {
        values: Vec<f64>,
    },
    Azimuth {
        values: Vec<f64>,
    },
    Declinations {
        set: Option<String>,
        values: Option<Vec<f64>>,
        dates: Option<Vec<String>>,
    },
}

/// How far an hour line is drawn.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Extent {
    /// Between the solstice lines, the stretch the nodus reaches.
    Dates,
    /// From the centre of the dial, as a long polar style throws it.
    Style,
}

/// One set of lines to draw.
#[derive(Debug, Clone, PartialEq)]
pub enum Lines {
    /// Hour lines of apparent time, at these hours.
    Hours {
        times: Vec<f64>,
        extent: Extent,
        /// Degrees of hour angle added to every line, the longitude
        /// correction when the lines keep zone time.
        shift: f64,
    },
    /// Declination lines.
    Declinations(Vec<Named>),
    /// Lines of the sun's altitude or bearing, or the horizon.
    Sky(Vec<SkyLine>),
    /// Hours counted from the horizon, by number.
    Counted { count: Count, hours: Vec<u32> },
    /// Hour lines of mean time, at these clock times.
    Mean {
        times: Vec<f64>,
        clock: Clock,
        half: Half,
    },
}

/// A dial ready to be set out.
#[derive(Debug, Clone, PartialEq)]
pub struct Design {
    pub name: String,
    pub year: i32,
    pub place: Place,
    pub plane: Plane,
    pub gnomon: Gnomon,
    pub face: Face,
    pub numerals: Numerals,
    /// How the dial is drawn, unless the command line says otherwise.
    pub drawing: crate::svg::Options,
    pub lines: Vec<Lines>,
}

impl Design {
    /// Reads a spec from TOML text.
    pub fn parse(text: &str) -> Result<Design, SpecError> {
        let raw: RawSpec = toml::from_str(text).map_err(|e| SpecError::Toml(e.to_string()))?;
        build(raw)
    }

    /// Reads a spec from a file.
    pub fn load(path: &Path) -> Result<Design, SpecError> {
        let text = std::fs::read_to_string(path)
            .map_err(|e| SpecError::Io(format!("{}: {e}", path.display())))?;
        Design::parse(&text)
    }

    /// The dial the spec describes.
    pub fn dial(&self) -> Dial {
        Dial::new(self.place.latitude, self.plane, self.gnomon)
    }

    /// The obliquity used for the solstice lines.
    pub fn obliquity(&self) -> f64 {
        sun::obliquity_in(self.year)
    }
}

fn angle_of(
    v: &NumOrText,
    name: &str,
    read: fn(&str) -> Result<f64, coord::ParseError>,
) -> Result<f64, SpecError> {
    match v {
        NumOrText::Num(n) => read(&n.to_string()).map_err(|e| field(name, e)),
        NumOrText::Text(t) => read(t).map_err(|e| field(name, e)),
    }
}

fn build(raw: RawSpec) -> Result<Design, SpecError> {
    let year = raw.year.unwrap_or(2025);
    if !(1583..=3000).contains(&year) {
        return Err(field("year", format!("{year} is outside 1583 to 3000")));
    }
    let latitude = angle_of(&raw.place.latitude, "place.latitude", coord::parse_latitude)?;
    let longitude = match &raw.place.longitude {
        Some(v) => angle_of(v, "place.longitude", coord::parse_longitude)?,
        None => 0.0,
    };
    let zone = match &raw.place.zone {
        None => 0.0,
        Some(NumOrText::Num(n)) => *n,
        Some(NumOrText::Text(t)) => time::parse_offset(t).map_err(|e| field("place.zone", e))?,
    };
    let place = Place::new(latitude, longitude, zone).map_err(|e| field("place", e))?;
    let plane = Plane::new(raw.plane.facing.unwrap_or(180.0), raw.plane.tilt)
        .map_err(|e| field("plane", e))?;
    // the nodus is given by its height, or by the length of the style edge
    // from the centre of the dial to it, which rises at the style height
    let height = match (raw.gnomon.height, raw.gnomon.style) {
        (Some(_), Some(_)) => {
            return Err(field(
                "gnomon",
                "give the height or the style length, not both",
            ))
        }
        (None, None) => {
            return Err(field(
                "gnomon",
                "give the height of the nodus or the length of the style",
            ))
        }
        (Some(h), None) => {
            if !(h.is_finite() && h > 0.0) {
                return Err(field(
                    "gnomon.height",
                    format!("{h} is not a height above the face"),
                ));
            }
            h
        }
        (None, Some(l)) => {
            if !(l.is_finite() && l > 0.0) {
                return Err(field("gnomon.style", format!("{l} is not a length")));
            }
            let sh = plane.polar(latitude).style_height;
            if sh < 0.5 {
                return Err(field(
                    "gnomon.style",
                    "the style runs along the face of a polar dial; give the height",
                ));
            }
            l * crate::angle::sin(sh)
        }
    };
    let gnomon = Gnomon {
        foot: Vec2::new(raw.gnomon.foot[0], raw.gnomon.foot[1]),
        height,
    };
    let face = match raw.face {
        // without an outline, a square ten heights across round the foot
        None => {
            let r = 5.0 * gnomon.height;
            let (x, y) = (gnomon.foot.x, gnomon.foot.y);
            Face::Polygon(vec![
                Vec2::new(x - r, y - r),
                Vec2::new(x + r, y - r),
                Vec2::new(x + r, y + r),
                Vec2::new(x - r, y + r),
            ])
        }
        Some(RawFace::Rectangle { width, height }) => Face::Rectangle { width, height },
        Some(RawFace::Circle { centre, radius }) => Face::Circle {
            centre: Vec2::new(centre[0], centre[1]),
            radius,
        },
        Some(RawFace::Polygon { points }) => {
            Face::Polygon(points.iter().map(|p| Vec2::new(p[0], p[1])).collect())
        }
    };
    face.check().map_err(|e| field("face", e))?;
    let numerals = match raw.numerals {
        None => Numerals::default(),
        Some(n) => read_numerals(n)?,
    };
    let drawing = read_drawing(raw.drawing)?;
    let obliquity = sun::obliquity_in(year);
    let mut lines = Vec::new();
    for (k, l) in raw.lines.into_iter().enumerate() {
        let at = |name: &str| format!("lines[{k}].{name}");
        lines.push(match l {
            RawLines::Hours {
                from,
                to,
                every,
                extent,
                correction,
            } => {
                let times = read_times(k, from, to, every)?;
                let extent = match extent.as_deref() {
                    None | Some("dates") => Extent::Dates,
                    Some("style") => Extent::Style,
                    Some(other) => {
                        return Err(field(
                            at("extent"),
                            format!("{other:?} is not dates or style"),
                        ))
                    }
                };
                // the clocks of a place east of its zone's meridian are
                // behind the sun, so its hour lines turn towards the morning
                let shift = if correction.unwrap_or(false) {
                    place.longitude_correction() / 4.0
                } else {
                    0.0
                };
                Lines::Hours {
                    times,
                    extent,
                    shift,
                }
            }
            RawLines::Mean {
                from,
                to,
                every,
                clock,
                half,
            } => {
                let times = read_times(k, from, to, every)?;
                let clock = match clock.as_deref() {
                    None | Some("zone") => Clock::Zone,
                    Some("local") => Clock::Local,
                    Some(other) => {
                        return Err(field(
                            at("clock"),
                            format!("{other:?} is not zone or local"),
                        ))
                    }
                };
                let half = match half.as_deref() {
                    None | Some("both") => Half::Both,
                    Some("rising") => Half::Rising,
                    Some("falling") => Half::Falling,
                    Some(other) => {
                        return Err(field(
                            at("half"),
                            format!("{other:?} is not both, rising or falling"),
                        ))
                    }
                };
                Lines::Mean { times, clock, half }
            }
            RawLines::Italian { from, to } => counted(k, Count::Italian, from, to, (13, 23), 24)?,
            RawLines::Babylonian { from, to } => {
                counted(k, Count::Babylonian, from, to, (1, 11), 24)?
            }
            RawLines::Temporary { from, to } => {
                counted(k, Count::Temporary, from, to, (1, 11), 12)?
            }
            RawLines::Horizon {} => Lines::Sky(vec![SkyLine::Horizon]),
            RawLines::Altitude { values } => {
                if values.is_empty() {
                    return Err(field(at("values"), "give at least one altitude"));
                }
                for v in &values {
                    if !(*v > 0.0 && *v < 90.0) {
                        return Err(field(
                            at("values"),
                            format!("altitude {v} is not between 0 and 90"),
                        ));
                    }
                }
                Lines::Sky(values.into_iter().map(SkyLine::Altitude).collect())
            }
            RawLines::Azimuth { values } => {
                if values.is_empty() {
                    return Err(field(at("values"), "give at least one bearing"));
                }
                for v in &values {
                    if !(0.0..360.0).contains(v) {
                        return Err(field(
                            at("values"),
                            format!("bearing {v} is not between 0 and 360"),
                        ));
                    }
                }
                Lines::Sky(values.into_iter().map(SkyLine::Azimuth).collect())
            }
            RawLines::Declinations { set, values, dates } => {
                let mut named = match set.as_deref() {
                    None => Vec::new(),
                    Some("solstices") => curves::solstices(obliquity, latitude),
                    Some("zodiac") => curves::zodiac(obliquity),
                    Some("months") => (1..=12)
                        .map(|month| {
                            let date = Date {
                                year,
                                month,
                                day: 1,
                            };
                            Named {
                                label: MONTHS[month as usize - 1].to_string(),
                                declination: place.sun(date, place.noon(date)).declination,
                            }
                        })
                        .collect(),
                    Some(other) => {
                        return Err(field(
                            at("set"),
                            format!("{other:?} is not solstices, zodiac or months"),
                        ))
                    }
                };
                for v in values.unwrap_or_default() {
                    if !(-obliquity..=obliquity).contains(&v) {
                        return Err(field(
                            at("values"),
                            format!("the sun never reaches declination {v}"),
                        ));
                    }
                    named.push(Named {
                        label: format!("{v:+}°"),
                        declination: v,
                    });
                }
                for d in dates.unwrap_or_default() {
                    let date = read_date(&d, year).map_err(|e| field(at("dates"), e))?;
                    let declination = place.sun(date, place.noon(date)).declination;
                    named.push(Named {
                        label: d,
                        declination,
                    });
                }
                if named.is_empty() {
                    return Err(field(at("set"), "give a set, values or dates"));
                }
                Lines::Declinations(named)
            }
        });
    }
    Ok(Design {
        name: raw.name.unwrap_or_else(|| "dial".into()),
        year,
        place,
        plane,
        gnomon,
        face,
        numerals,
        drawing,
        lines,
    })
}

/// Reads the `from`, `to` and `every` of a set of hour lines into the times
/// they give, in hours.
fn read_times(
    k: usize,
    from: Option<String>,
    to: Option<String>,
    every: Option<f64>,
) -> Result<Vec<f64>, SpecError> {
    let at = |name: &str| format!("lines[{k}].{name}");
    let read = |v: Option<String>, name: &str, default: f64| match v {
        None => Ok(default),
        Some(s) => time::parse_time(&s).map_err(|e| field(at(name), e)),
    };
    let from = read(from, "from", 0.0)?;
    let to = read(to, "to", 24.0)?;
    if to < from {
        return Err(field(at("to"), "must not be before from"));
    }
    let every = every.unwrap_or(60.0);
    if !(1.0..=240.0).contains(&every) {
        return Err(field(
            at("every"),
            format!("{every} minutes is outside 1 to 240"),
        ));
    }
    Ok(crate::hours::times(from, to, every))
}

/// Reads a set of counted hours, which run from `from` to `to` inclusive
/// and cannot pass `most`.
fn counted(
    k: usize,
    count: Count,
    from: Option<u32>,
    to: Option<u32>,
    default: (u32, u32),
    most: u32,
) -> Result<Lines, SpecError> {
    let from = from.unwrap_or(default.0);
    let to = to.unwrap_or(default.1);
    if to > most {
        return Err(field(
            format!("lines[{k}].to"),
            format!("{} hours run to {most} at most", count.name()),
        ));
    }
    if to < from {
        return Err(field(format!("lines[{k}].to"), "must not be before from"));
    }
    Ok(Lines::Counted {
        count,
        hours: (from..=to).collect(),
    })
}

fn read_numerals(n: RawNumerals) -> Result<Numerals, SpecError> {
    let style = match n.style.as_deref() {
        None | Some("arabic") => Style::Arabic,
        Some("roman") => Style::Roman,
        Some(other) => {
            return Err(field(
                "numerals.style",
                format!("{other:?} is not arabic or roman"),
            ))
        }
    };
    let twelve = match n.clock {
        None | Some(24) => false,
        Some(12) => true,
        Some(other) => return Err(field("numerals.clock", format!("{other} is not 12 or 24"))),
    };
    let subtractive_four = match n.four.as_deref() {
        None | Some("IIII") => false,
        Some("IV") => true,
        Some(other) => {
            return Err(field(
                "numerals.four",
                format!("{other:?} is not IIII or IV"),
            ))
        }
    };
    let summer = match n.summer {
        None => None,
        Some(h) if h > 0.0 && h <= 2.0 && (h * 4.0).fract() == 0.0 => Some(h),
        Some(h) => {
            return Err(field(
                "numerals.summer",
                format!("{h} hours is not a summer time offset"),
            ))
        }
    };
    Ok(Numerals {
        style,
        twelve,
        subtractive_four,
        between: n.between.unwrap_or(false),
        summer,
    })
}

/// The months, for naming the date lines of the first of each.
const MONTHS: [&str; 12] = [
    "January",
    "February",
    "March",
    "April",
    "May",
    "June",
    "July",
    "August",
    "September",
    "October",
    "November",
    "December",
];

/// Reads a date in full, `2025-06-21`, or as a month and day, `06-21`, in
/// the spec's year.
fn read_date(s: &str, year: i32) -> Result<Date, time::TimeError> {
    let t = s.trim();
    if t.len() == 5 && t.as_bytes()[2] == b'-' {
        return Date::parse(&format!("{year:04}-{t}"))
            .map_err(|_| time::TimeError::BadDate(s.to_string()));
    }
    Date::parse(t)
}

fn read_drawing(raw: Option<RawDrawing>) -> Result<crate::svg::Options, SpecError> {
    let mut opt = crate::svg::Options::default();
    let Some(d) = raw else {
        return Ok(opt);
    };
    if let Some(u) = d.units {
        opt.units = crate::svg::units(&u).ok_or_else(|| {
            field(
                "drawing.units",
                format!("{u:?} is not m, cm, mm, in or none"),
            )
        })?;
    }
    if let Some(m) = d.margin {
        if !(m.is_finite() && m >= 0.0) {
            return Err(field("drawing.margin", format!("{m} is not a margin")));
        }
        opt.margin = m;
    }
    opt.labels = d.numbers.unwrap_or(opt.labels);
    opt.date_labels = d.date_labels.unwrap_or(opt.date_labels);
    opt.construction = d.construction.unwrap_or(opt.construction);
    Ok(opt)
}
