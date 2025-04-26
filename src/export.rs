//! Layouts as data for other programs.
//!
//! CSV has one row a point, with the line it belongs to, so a spreadsheet
//! or a cutting program can take the dial apart again.

use std::fmt::Write as _;

use crate::layout::Layout;

/// Quotes a CSV field when it needs it.
pub fn csv_field(s: &str) -> String {
    if s.contains([',', '"', '\n', '\r']) {
        format!("\"{}\"", s.replace('"', "\"\""))
    } else {
        s.to_string()
    }
}

/// A coordinate with four decimals, with negative zero written as zero.
fn coord(v: f64) -> String {
    let v = if v.abs() < 5e-5 { 0.0 } else { v };
    format!("{v:.4}")
}

/// Every point of a layout, one row each, under the header
/// `kind,label,piece,point,x,y`. Pieces and points count from 0 within each
/// line.
pub fn csv(plan: &Layout) -> String {
    let mut s = String::from("kind,label,piece,point,x,y\n");
    let mut row = |kind: &str, label: &str, piece: usize, point: usize, x: f64, y: f64| {
        let _ = writeln!(
            s,
            "{kind},{},{piece},{point},{},{}",
            csv_field(label),
            coord(x),
            coord(y)
        );
    };
    row("foot", "", 0, 0, plan.foot.x, plan.foot.y);
    if let Some(c) = plan.centre {
        row("centre", "", 0, 0, c.x, c.y);
    }
    for (k, p) in plan.face.outline().iter().enumerate() {
        row("face", "", 0, k, p.x, p.y);
    }
    for h in &plan.hours {
        for (i, seg) in h.pieces.iter().enumerate() {
            row("hour", &h.label, i, 0, seg.a.x, seg.a.y);
            row("hour", &h.label, i, 1, seg.b.x, seg.b.y);
        }
    }
    for c in &plan.curves {
        for (i, piece) in c.pieces.iter().enumerate() {
            for (k, p) in piece.iter().enumerate() {
                row("date", &c.label, i, k, p.x, p.y);
            }
        }
    }
    for m in &plan.mean {
        for (i, piece) in m.pieces.iter().enumerate() {
            for (k, p) in piece.iter().enumerate() {
                row("mean", &m.label, i, k, p.x, p.y);
            }
        }
    }
    for c in &plan.counted {
        let label = format!("{} {}", c.count.name(), c.hour);
        for (i, piece) in c.pieces.iter().enumerate() {
            for (k, p) in piece.iter().enumerate() {
                row("counted", &label, i, k, p.x, p.y);
            }
        }
    }
    s
}
