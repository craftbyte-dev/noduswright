//! Drawing a layout as SVG.
//!
//! The drawing is at full size: one unit of the face is one unit of the
//! drawing, and the `units` option names it so a printer or a cutter scales
//! it right. Face coordinates run up and SVG runs down, so every point is
//! turned over about the top of the face.

use std::fmt::Write as _;

use crate::geom::Vec2;
use crate::layout::Layout;

/// How the drawing is made.
#[derive(Debug, Clone, PartialEq)]
pub struct Options {
    /// The unit of the face, written on the width and height: `mm`, `cm`,
    /// `in`, or empty for plain user units.
    pub units: String,
    /// Space round the face, in face units.
    pub margin: f64,
    /// Whether to write the hour numbers.
    pub labels: bool,
    /// Whether to name the declination lines.
    pub date_labels: bool,
    /// Whether to draw the construction lines: the substyle and a cross at
    /// the foot, for setting the gnomon.
    pub construction: bool,
}

impl Default for Options {
    fn default() -> Options {
        Options {
            units: "mm".into(),
            margin: 10.0,
            labels: true,
            date_labels: false,
            construction: false,
        }
    }
}

/// The unit written on a drawing's size for a name, or `None` for a name
/// it does not know. `none` gives plain user units.
pub fn units(name: &str) -> Option<String> {
    match name {
        "m" | "cm" | "mm" | "in" => Some(name.to_string()),
        "none" => Some(String::new()),
        _ => None,
    }
}

/// Escapes text for an attribute or an element.
pub fn escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&apos;"),
            c => out.push(c),
        }
    }
    out
}

/// A number short enough for a drawing: three decimals, trailing zeros
/// dropped.
pub fn num(v: f64) -> String {
    let v = if v.abs() < 5e-4 { 0.0 } else { v };
    let s = format!("{v:.3}");
    let s = s.trim_end_matches('0').trim_end_matches('.');
    s.to_string()
}

/// Face coordinates turned into drawing coordinates.
struct Canvas {
    lo: Vec2,
    hi: Vec2,
    margin: f64,
}

impl Canvas {
    fn at(&self, p: Vec2) -> (String, String) {
        (
            num(p.x - self.lo.x + self.margin),
            num(self.hi.y - p.y + self.margin),
        )
    }

    fn points(&self, pts: &[Vec2]) -> String {
        let mut out = String::new();
        for (k, p) in pts.iter().enumerate() {
            let (x, y) = self.at(*p);
            if k > 0 {
                out.push(' ');
            }
            let _ = write!(out, "{x},{y}");
        }
        out
    }
}

/// Writes a group of polylines, each with its own attributes, leaving the
/// group out altogether when it would be empty.
fn polylines<'a, I>(s: &mut String, canvas: &Canvas, open: &str, lines: I)
where
    I: IntoIterator<Item = (String, &'a [Vec2])>,
{
    let mut body = String::new();
    for (attrs, pts) in lines {
        let _ = writeln!(
            body,
            r#"<polyline {attrs} points="{}"/>"#,
            canvas.points(pts)
        );
    }
    group(s, open, &body);
}

/// Writes a group round a body, or nothing when the body is empty.
fn group(s: &mut String, open: &str, body: &str) {
    if !body.is_empty() {
        let _ = writeln!(s, "{open}");
        s.push_str(body);
        let _ = writeln!(s, "</g>");
    }
}

/// Draws a layout.
pub fn render(plan: &Layout, opt: &Options) -> String {
    let (lo, hi) = plan.face.bounds();
    let size = (hi.x - lo.x).max(hi.y - lo.y);
    let m = opt.margin;
    let (w, h) = (hi.x - lo.x + 2.0 * m, hi.y - lo.y + 2.0 * m);
    let canvas = Canvas { lo, hi, margin: m };
    let thin = num(size / 600.0);
    let thick = num(size / 300.0);
    let font = num(size / 30.0);

    let mut s = String::new();
    let _ = writeln!(
        s,
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="{}{u}" height="{}{u}" viewBox="0 0 {} {}">"#,
        num(w),
        num(h),
        num(w),
        num(h),
        u = opt.units
    );
    let _ = writeln!(s, "<title>{}</title>", escape(&plan.name));
    let _ = writeln!(
        s,
        r#"<polygon class="face" points="{}" fill="none" stroke="black" stroke-width="{thick}"/>"#,
        canvas.points(&plan.face.outline())
    );

    polylines(
        &mut s,
        &canvas,
        &format!(r#"<g class="dates" fill="none" stroke="black" stroke-width="{thin}">"#),
        plan.curves.iter().flat_map(|c| {
            c.pieces.iter().map(|p| {
                (
                    format!(r#"data-label="{}""#, escape(&c.label)),
                    p.as_slice(),
                )
            })
        }),
    );
    polylines(
        &mut s,
        &canvas,
        &format!(
            r#"<g class="counted" fill="none" stroke="black" stroke-width="{thin}" stroke-dasharray="{thin} {}">"#,
            num(size / 200.0)
        ),
        plan.counted.iter().flat_map(|c| {
            c.pieces.iter().map(|p| {
                (
                    format!(r#"data-count="{}" data-hour="{}""#, c.count.name(), c.hour),
                    p.as_slice(),
                )
            })
        }),
    );
    polylines(
        &mut s,
        &canvas,
        &format!(
            r#"<g class="mean" fill="none" stroke="black" stroke-width="{thin}" stroke-dasharray="{}">"#,
            num(size / 100.0)
        ),
        plan.mean.iter().flat_map(|c| {
            c.pieces.iter().map(|p| {
                (
                    format!(r#"data-clock="{}""#, escape(&c.label)),
                    p.as_slice(),
                )
            })
        }),
    );

    polylines(
        &mut s,
        &canvas,
        &format!(
            r#"<g class="sky" fill="none" stroke="grey" stroke-width="{thin}" stroke-dasharray="{} {}">"#,
            num(size / 60.0),
            num(size / 200.0)
        ),
        plan.sky.iter().flat_map(|c| {
            c.pieces
                .iter()
                .map(|p| (format!(r#"data-sky="{}""#, escape(&c.label)), p.as_slice()))
        }),
    );

    if plan.hours.iter().any(|h| !h.pieces.is_empty()) {
        let _ = writeln!(
            s,
            r#"<g class="hours" stroke="black" stroke-width="{thick}">"#
        );
        for mark in &plan.hours {
            for seg in &mark.pieces {
                let (x1, y1) = canvas.at(seg.a);
                let (x2, y2) = canvas.at(seg.b);
                let _ = writeln!(
                    s,
                    r#"<line data-hour="{}" x1="{x1}" y1="{y1}" x2="{x2}" y2="{y2}"/>"#,
                    escape(&mark.label)
                );
            }
        }
        let _ = writeln!(s, "</g>");
    }

    let text_group = format!(
        r#"<g class="numbers" font-family="serif" font-size="{font}" text-anchor="middle" dominant-baseline="middle">"#
    );
    if opt.labels {
        let mut body = String::new();
        for mark in &plan.hours {
            let (Some(seg), Some(numeral)) = (mark.pieces.first(), &mark.numeral) else {
                continue;
            };
            // write the number just inside the end further from the foot
            let (near, far) = if seg.a.dist(plan.foot) > seg.b.dist(plan.foot) {
                (seg.b, seg.a)
            } else {
                (seg.a, seg.b)
            };
            let len = near.dist(far);
            if len < 1e-9 {
                continue;
            }
            let back = (size / 25.0).min(len / 2.0);
            let (x, y) = canvas.at(far + (near - far) * (back / len));
            let _ = writeln!(body, r#"<text x="{x}" y="{y}">{}</text>"#, escape(numeral));
            // the summer figure sits further in, smaller
            if let Some(summer) = &mark.summer {
                let again = (2.2 * back).min(len * 0.9);
                let (x, y) = canvas.at(far + (near - far) * (again / len));
                let _ = writeln!(
                    body,
                    r#"<text class="summer" x="{x}" y="{y}" font-size="{}">{}</text>"#,
                    num(size / 45.0),
                    escape(summer)
                );
            }
        }
        group(&mut s, &text_group, &body);
    }
    if opt.date_labels {
        let mut body = String::new();
        for c in &plan.curves {
            // name each date line at the end of its first piece
            let Some(end) = c.pieces.first().and_then(|p| p.last()) else {
                continue;
            };
            let (x, y) = canvas.at(*end);
            let _ = writeln!(
                body,
                r#"<text class="date" x="{x}" y="{y}" font-size="{}">{}</text>"#,
                num(size / 50.0),
                escape(&c.label)
            );
        }
        group(
            &mut s,
            r#"<g class="date-labels" font-family="serif" text-anchor="end">"#,
            &body,
        );
    }

    if opt.construction {
        let mut body = String::new();
        for seg in &plan.substyle {
            let (x1, y1) = canvas.at(seg.a);
            let (x2, y2) = canvas.at(seg.b);
            let _ = writeln!(
                body,
                r#"<line class="substyle" x1="{x1}" y1="{y1}" x2="{x2}" y2="{y2}"/>"#
            );
        }
        let arm = size / 40.0;
        for (dx, dy) in [(arm, 0.0), (0.0, arm)] {
            let (x1, y1) = canvas.at(plan.foot - Vec2::new(dx, dy));
            let (x2, y2) = canvas.at(plan.foot + Vec2::new(dx, dy));
            let _ = writeln!(body, r#"<line x1="{x1}" y1="{y1}" x2="{x2}" y2="{y2}"/>"#);
        }
        group(
            &mut s,
            &format!(
                r#"<g class="construction" stroke="black" stroke-width="{thin}" stroke-dasharray="{} {} {} {}">"#,
                num(size / 50.0),
                num(size / 200.0),
                num(size / 400.0),
                num(size / 200.0)
            ),
            &body,
        );
    }

    let (fx, fy) = canvas.at(plan.foot);
    let _ = writeln!(
        s,
        r#"<circle class="foot" cx="{fx}" cy="{fy}" r="{}" fill="black"/>"#,
        num(size / 150.0)
    );
    if let Some(c) = plan.centre {
        let (cx, cy) = canvas.at(c);
        let _ = writeln!(
            s,
            r#"<circle class="centre" cx="{cx}" cy="{cy}" r="{}" fill="none" stroke="black" stroke-width="{thin}"/>"#,
            num(size / 100.0)
        );
    }
    s.push_str("</svg>\n");
    s
}

/// Draws an analemmatic dial: the ellipse, its hour points with their
/// numbers, and the date scale the gnomon stands on. `hours` and `dates`
/// are the marks and their places, with the ellipse centred on the origin.
pub fn render_analemmatic(
    name: &str,
    major: f64,
    minor: f64,
    hours: &[(String, Vec2)],
    dates: &[(String, Vec2)],
    units: &str,
) -> String {
    let margin = major * 0.25;
    let lo = Vec2::new(-major - margin, -minor - margin);
    let hi = Vec2::new(major + margin, minor + margin);
    let canvas = Canvas {
        lo,
        hi,
        margin: 0.0,
    };
    let (w, h) = (hi.x - lo.x, hi.y - lo.y);
    let thin = num(major / 300.0);
    let font = num(major / 15.0);
    let mut s = String::new();
    let _ = writeln!(
        s,
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="{}{units}" height="{}{units}" viewBox="0 0 {} {}">"#,
        num(w),
        num(h),
        num(w),
        num(h)
    );
    let _ = writeln!(s, "<title>{}</title>", escape(name));
    let ring: Vec<Vec2> = (0..=180)
        .map(|k| {
            let a = (k as f64 * 2.0).to_radians();
            Vec2::new(major * a.cos(), minor * a.sin())
        })
        .collect();
    let _ = writeln!(
        s,
        r#"<polyline class="ellipse" points="{}" fill="none" stroke="black" stroke-width="{thin}"/>"#,
        canvas.points(&ring)
    );
    let _ = writeln!(
        s,
        r#"<g class="hour-points" font-family="serif" font-size="{font}" text-anchor="middle" dominant-baseline="middle">"#
    );
    for (label, p) in hours {
        let (x, y) = canvas.at(*p);
        let _ = writeln!(
            s,
            r#"<circle cx="{x}" cy="{y}" r="{}" fill="black"/>"#,
            num(major / 80.0)
        );
        // the number sits outside the ellipse, along the line from the centre
        let out = if p.len() > 1e-12 {
            *p * (1.0 + major * 0.12 / p.len())
        } else {
            *p
        };
        let (tx, ty) = canvas.at(out);
        let _ = writeln!(s, r#"<text x="{tx}" y="{ty}">{}</text>"#, escape(label));
    }
    let _ = writeln!(s, "</g>");
    if let (Some(first), Some(last)) = (
        dates.iter().map(|d| d.1.y).reduce(f64::min),
        dates.iter().map(|d| d.1.y).reduce(f64::max),
    ) {
        let (x1, y1) = canvas.at(Vec2::new(0.0, first));
        let (x2, y2) = canvas.at(Vec2::new(0.0, last));
        let _ = writeln!(
            s,
            r#"<g class="date-scale" stroke="black" stroke-width="{thin}" font-family="serif" font-size="{}">"#,
            num(major / 30.0)
        );
        let _ = writeln!(s, r#"<line x1="{x1}" y1="{y1}" x2="{x2}" y2="{y2}"/>"#);
        for (label, p) in dates {
            let (xa, ya) = canvas.at(*p - Vec2::new(major / 40.0, 0.0));
            let (xb, yb) = canvas.at(*p + Vec2::new(major / 40.0, 0.0));
            let _ = writeln!(s, r#"<line x1="{xa}" y1="{ya}" x2="{xb}" y2="{yb}"/>"#);
            let (tx, ty) = canvas.at(*p + Vec2::new(major / 30.0, 0.0));
            let _ = writeln!(
                s,
                r#"<text x="{tx}" y="{ty}" stroke="none">{}</text>"#,
                escape(label)
            );
        }
        let _ = writeln!(s, "</g>");
    }
    s.push_str("</svg>\n");
    s
}

/// Draws the unrolled surface of a pillar dial: the month columns and the
/// hour curves, ready to wrap round the cylinder with the gnomon at the
/// top edge.
pub fn render_pillar(
    name: &str,
    circumference: f64,
    height: f64,
    months: &[(String, f64)],
    curves: &[(String, Vec<crate::curves::Polyline>)],
    units: &str,
) -> String {
    let margin = height * 0.08;
    let canvas = Canvas {
        lo: Vec2::new(0.0, -height),
        hi: Vec2::new(circumference, 0.0),
        margin,
    };
    let (w, h) = (circumference + 2.0 * margin, height + 2.0 * margin);
    let size = circumference.max(height);
    let thin = num(size / 600.0);
    let thick = num(size / 300.0);
    let mut s = String::new();
    let _ = writeln!(
        s,
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="{}{units}" height="{}{units}" viewBox="0 0 {} {}">"#,
        num(w),
        num(h),
        num(w),
        num(h)
    );
    let _ = writeln!(s, "<title>{}</title>", escape(name));
    let outline = [
        Vec2::new(0.0, 0.0),
        Vec2::new(circumference, 0.0),
        Vec2::new(circumference, -height),
        Vec2::new(0.0, -height),
        Vec2::new(0.0, 0.0),
    ];
    let _ = writeln!(
        s,
        r#"<polyline class="surface" points="{}" fill="none" stroke="black" stroke-width="{thick}"/>"#,
        canvas.points(&outline)
    );
    let _ = writeln!(
        s,
        r#"<g class="months" stroke="black" stroke-width="{thin}" font-family="serif" font-size="{}" text-anchor="middle">"#,
        num(size / 50.0)
    );
    for (k, (label, x)) in months.iter().enumerate() {
        let (x1, y1) = canvas.at(Vec2::new(*x, 0.0));
        let (x2, y2) = canvas.at(Vec2::new(*x, -height));
        let _ = writeln!(s, r#"<line x1="{x1}" y1="{y1}" x2="{x2}" y2="{y2}"/>"#);
        let next = months.get(k + 1).map(|m| m.1).unwrap_or(circumference);
        let (tx, ty) = canvas.at(Vec2::new((x + next) / 2.0, margin * 0.4));
        let _ = writeln!(
            s,
            r#"<text x="{tx}" y="{ty}" stroke="none">{}</text>"#,
            escape(label)
        );
    }
    let _ = writeln!(s, "</g>");
    polylines(
        &mut s,
        &canvas,
        &format!(r#"<g class="hours" fill="none" stroke="black" stroke-width="{thick}">"#),
        curves.iter().flat_map(|(label, pieces)| {
            pieces
                .iter()
                .map(move |p| (format!(r#"data-hours="{}""#, escape(label)), p.as_slice()))
        }),
    );
    s.push_str("</svg>\n");
    s
}

/// Draws a gnomon plate flat, at full size, base down, as a cutting
/// template.
pub fn render_plate(name: &str, corners: &[Vec2], units: &str) -> String {
    let lo = Vec2::new(
        corners.iter().map(|p| p.x).fold(f64::INFINITY, f64::min),
        corners.iter().map(|p| p.y).fold(f64::INFINITY, f64::min),
    );
    let hi = Vec2::new(
        corners
            .iter()
            .map(|p| p.x)
            .fold(f64::NEG_INFINITY, f64::max),
        corners
            .iter()
            .map(|p| p.y)
            .fold(f64::NEG_INFINITY, f64::max),
    );
    let size = (hi.x - lo.x).max(hi.y - lo.y);
    let margin = size * 0.05;
    let canvas = Canvas { lo, hi, margin };
    let (w, h) = (hi.x - lo.x + 2.0 * margin, hi.y - lo.y + 2.0 * margin);
    let mut s = String::new();
    let _ = writeln!(
        s,
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="{}{units}" height="{}{units}" viewBox="0 0 {} {}">"#,
        num(w),
        num(h),
        num(w),
        num(h)
    );
    let _ = writeln!(s, "<title>{}</title>", escape(name));
    let mut ring = corners.to_vec();
    if let Some(first) = corners.first() {
        ring.push(*first);
    }
    let _ = writeln!(
        s,
        r#"<polyline class="plate" points="{}" fill="none" stroke="black" stroke-width="{}"/>"#,
        canvas.points(&ring),
        num(size / 300.0)
    );
    s.push_str("</svg>\n");
    s
}
