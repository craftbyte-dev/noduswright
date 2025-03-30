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
}

impl Default for Options {
    fn default() -> Options {
        Options {
            units: "mm".into(),
            margin: 10.0,
            labels: true,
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

/// Draws a layout.
pub fn render(plan: &Layout, opt: &Options) -> String {
    let (lo, hi) = plan.face.bounds();
    let size = (hi.x - lo.x).max(hi.y - lo.y);
    let m = opt.margin;
    let (w, h) = (hi.x - lo.x + 2.0 * m, hi.y - lo.y + 2.0 * m);
    // face coordinates to drawing coordinates
    let at = |p: Vec2| (num(p.x - lo.x + m), num(hi.y - p.y + m));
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
    let ring: Vec<String> = plan
        .face
        .outline()
        .iter()
        .map(|p| {
            let (x, y) = at(*p);
            format!("{x},{y}")
        })
        .collect();
    let _ = writeln!(
        s,
        r#"<polygon class="face" points="{}" fill="none" stroke="black" stroke-width="{thick}"/>"#,
        ring.join(" ")
    );

    let _ = writeln!(
        s,
        r#"<g class="dates" fill="none" stroke="black" stroke-width="{thin}">"#
    );
    for c in &plan.curves {
        for piece in &c.pieces {
            let pts: Vec<String> = piece
                .iter()
                .map(|p| {
                    let (x, y) = at(*p);
                    format!("{x},{y}")
                })
                .collect();
            let _ = writeln!(
                s,
                r#"<polyline data-label="{}" points="{}"/>"#,
                escape(&c.label),
                pts.join(" ")
            );
        }
    }
    let _ = writeln!(s, "</g>");

    let _ = writeln!(
        s,
        r#"<g class="counted" fill="none" stroke="black" stroke-width="{thin}" stroke-dasharray="{thin} {dot}">"#,
        dot = num(size / 200.0)
    );
    for mark in &plan.counted {
        for piece in &mark.pieces {
            let pts: Vec<String> = piece
                .iter()
                .map(|p| {
                    let (x, y) = at(*p);
                    format!("{x},{y}")
                })
                .collect();
            let _ = writeln!(
                s,
                r#"<polyline data-count="{}" data-hour="{}" points="{}"/>"#,
                mark.count.name(),
                mark.hour,
                pts.join(" ")
            );
        }
    }
    let _ = writeln!(s, "</g>");

    let _ = writeln!(
        s,
        r#"<g class="mean" fill="none" stroke="black" stroke-width="{thin}" stroke-dasharray="{dash}">"#,
        dash = num(size / 100.0)
    );
    for mark in &plan.mean {
        for piece in &mark.pieces {
            let pts: Vec<String> = piece
                .iter()
                .map(|p| {
                    let (x, y) = at(*p);
                    format!("{x},{y}")
                })
                .collect();
            let _ = writeln!(
                s,
                r#"<polyline data-clock="{}" points="{}"/>"#,
                escape(&mark.label),
                pts.join(" ")
            );
        }
    }
    let _ = writeln!(s, "</g>");

    let _ = writeln!(
        s,
        r#"<g class="hours" stroke="black" stroke-width="{thick}">"#
    );
    for mark in &plan.hours {
        for seg in &mark.pieces {
            let (x1, y1) = at(seg.a);
            let (x2, y2) = at(seg.b);
            let _ = writeln!(
                s,
                r#"<line data-hour="{}" x1="{x1}" y1="{y1}" x2="{x2}" y2="{y2}"/>"#,
                escape(&mark.label)
            );
        }
    }
    let _ = writeln!(s, "</g>");

    if opt.labels {
        let _ = writeln!(
            s,
            r#"<g class="numbers" font-family="serif" font-size="{font}" text-anchor="middle" dominant-baseline="middle">"#
        );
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
            let p = far + (near - far) * (back / len);
            let (x, y) = at(p);
            let _ = writeln!(s, r#"<text x="{x}" y="{y}">{}</text>"#, escape(numeral));
        }
        let _ = writeln!(s, "</g>");
    }

    let (fx, fy) = at(plan.foot);
    let _ = writeln!(
        s,
        r#"<circle class="foot" cx="{fx}" cy="{fy}" r="{}" fill="black"/>"#,
        num(size / 150.0)
    );
    if let Some(c) = plan.centre {
        let (cx, cy) = at(c);
        let _ = writeln!(
            s,
            r#"<circle class="centre" cx="{cx}" cy="{cy}" r="{}" fill="none" stroke="black" stroke-width="{thin}"/>"#,
            num(size / 100.0)
        );
    }
    s.push_str("</svg>\n");
    s
}
