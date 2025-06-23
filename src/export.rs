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
    for c in &plan.sky {
        for (i, piece) in c.pieces.iter().enumerate() {
            for (k, p) in piece.iter().enumerate() {
                row("sky", &c.label, i, k, p.x, p.y);
            }
        }
    }
    s
}

/// A coordinate pair rounded to four decimals.
fn pair(p: crate::geom::Vec2) -> serde_json::Value {
    let r = |v: f64| {
        let v = (v * 1e4).round() / 1e4;
        if v == 0.0 {
            0.0
        } else {
            v
        }
    };
    serde_json::json!([r(p.x), r(p.y)])
}

fn pieces(lines: &[crate::curves::Polyline]) -> serde_json::Value {
    lines
        .iter()
        .map(|l| l.iter().map(|p| pair(*p)).collect::<Vec<_>>())
        .collect()
}

/// The whole layout as one JSON document, the lines grouped by kind.
pub fn json(plan: &Layout) -> String {
    use crate::face::Face;
    use serde_json::json;
    let face = match &plan.face {
        Face::Rectangle { width, height } => {
            json!({"shape": "rectangle", "width": width, "height": height})
        }
        Face::Circle { centre, radius } => {
            json!({"shape": "circle", "centre": pair(*centre), "radius": radius})
        }
        Face::Polygon(pts) => {
            json!({"shape": "polygon", "points": pts.iter().map(|p| pair(*p)).collect::<Vec<_>>()})
        }
    };
    let hours: Vec<serde_json::Value> = plan
        .hours
        .iter()
        .map(|h| {
            json!({
                "time": h.time,
                "label": h.label,
                "numeral": h.numeral,
                "pieces": h.pieces.iter().map(|s| json!([pair(s.a), pair(s.b)])).collect::<Vec<_>>(),
            })
        })
        .collect();
    let dates: Vec<serde_json::Value> = plan
        .curves
        .iter()
        .map(|c| {
            json!({
                "label": c.label,
                "declination": (c.declination * 1e4).round() / 1e4,
                "pieces": pieces(&c.pieces),
            })
        })
        .collect();
    let mean: Vec<serde_json::Value> = plan
        .mean
        .iter()
        .map(|m| json!({"time": m.time, "label": m.label, "pieces": pieces(&m.pieces)}))
        .collect();
    let counted: Vec<serde_json::Value> = plan
        .counted
        .iter()
        .map(|c| json!({"count": c.count.name(), "hour": c.hour, "pieces": pieces(&c.pieces)}))
        .collect();
    let doc = json!({
        "name": plan.name,
        "face": face,
        "foot": pair(plan.foot),
        "centre": plan.centre.map(pair),
        "hours": hours,
        "dates": dates,
        "mean": mean,
        "counted": counted,
        "substyle": plan
            .substyle
            .iter()
            .map(|s| json!([pair(s.a), pair(s.b)]))
            .collect::<Vec<_>>(),
        "sky": plan
            .sky
            .iter()
            .map(|c| json!({"label": c.label, "pieces": pieces(&c.pieces)}))
            .collect::<Vec<_>>(),
    });
    let mut text = serde_json::to_string_pretty(&doc).unwrap_or_default();
    text.push('\n');
    text
}

/// Writes DXF group codes and values, one to a line.
struct Dxf(String);

impl Dxf {
    fn pair(&mut self, code: i32, value: &str) {
        let _ = writeln!(self.0, "{code:>3}\n{value}");
    }

    fn num(&mut self, code: i32, v: f64) {
        let v = if v.abs() < 5e-7 { 0.0 } else { v };
        self.pair(code, &format!("{v:.6}"));
    }

    fn line(&mut self, layer: &str, a: crate::geom::Vec2, b: crate::geom::Vec2) {
        self.pair(0, "LINE");
        self.pair(8, layer);
        self.num(10, a.x);
        self.num(20, a.y);
        self.num(30, 0.0);
        self.num(11, b.x);
        self.num(21, b.y);
        self.num(31, 0.0);
    }

    fn polyline(&mut self, layer: &str, pts: &[crate::geom::Vec2], closed: bool) {
        self.pair(0, "POLYLINE");
        self.pair(8, layer);
        self.pair(66, "1");
        self.num(10, 0.0);
        self.num(20, 0.0);
        self.num(30, 0.0);
        self.pair(70, if closed { "1" } else { "0" });
        for p in pts {
            self.pair(0, "VERTEX");
            self.pair(8, layer);
            self.num(10, p.x);
            self.num(20, p.y);
            self.num(30, 0.0);
        }
        self.pair(0, "SEQEND");
        self.pair(8, layer);
    }

    fn text(&mut self, layer: &str, at: crate::geom::Vec2, height: f64, s: &str) {
        self.pair(0, "TEXT");
        self.pair(8, layer);
        self.num(10, at.x);
        self.num(20, at.y);
        self.num(30, 0.0);
        self.num(40, height);
        self.pair(1, s);
    }
}

/// The layout as a DXF drawing of release 12, the one every cutter reads,
/// with a layer for each kind of line and the numerals as text.
pub fn dxf(plan: &Layout) -> String {
    let mut d = Dxf(String::new());
    d.pair(0, "SECTION");
    d.pair(2, "HEADER");
    d.pair(9, "$ACADVER");
    d.pair(1, "AC1009");
    d.pair(0, "ENDSEC");
    d.pair(0, "SECTION");
    d.pair(2, "ENTITIES");
    let mut ring = plan.face.outline();
    ring.pop();
    d.polyline("FACE", &ring, true);
    for h in &plan.hours {
        for seg in &h.pieces {
            d.line("HOURS", seg.a, seg.b);
        }
    }
    for (layer, lines) in [
        (
            "DATES",
            plan.curves.iter().map(|c| &c.pieces).collect::<Vec<_>>(),
        ),
        ("MEAN", plan.mean.iter().map(|c| &c.pieces).collect()),
        ("COUNTED", plan.counted.iter().map(|c| &c.pieces).collect()),
        ("SKY", plan.sky.iter().map(|c| &c.pieces).collect()),
    ] {
        for pieces in lines {
            for p in pieces {
                d.polyline(layer, p, false);
            }
        }
    }
    let (lo, hi) = plan.face.bounds();
    let size = (hi.x - lo.x).max(hi.y - lo.y);
    for h in &plan.hours {
        let (Some(seg), Some(numeral)) = (h.pieces.first(), &h.numeral) else {
            continue;
        };
        let far = if seg.a.dist(plan.foot) > seg.b.dist(plan.foot) {
            seg.a
        } else {
            seg.b
        };
        d.text("NUMERALS", far, size / 30.0, numeral);
    }
    d.pair(0, "CIRCLE");
    d.pair(8, "GNOMON");
    d.num(10, plan.foot.x);
    d.num(20, plan.foot.y);
    d.num(30, 0.0);
    d.num(40, size / 150.0);
    d.pair(0, "ENDSEC");
    d.pair(0, "EOF");
    d.0
}
