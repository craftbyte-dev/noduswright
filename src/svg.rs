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
}

impl Default for Options {
    fn default() -> Options {
        Options {
            units: "mm".into(),
            margin: 10.0,
            labels: true,
            date_labels: false,
        }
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
    if !body.is_empty() {
        let _ = writeln!(s, "{open}");
        s.push_str(&body);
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
        }
        if !body.is_empty() {
            let _ = writeln!(s, "{text_group}");
            s.push_str(&body);
            let _ = writeln!(s, "</g>");
        }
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
        if !body.is_empty() {
            let _ = writeln!(
                s,
                r#"<g class="date-labels" font-family="serif" text-anchor="end">"#
            );
            s.push_str(&body);
            let _ = writeln!(s, "</g>");
        }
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
