//! The commands that work from a dial's spec file.

use std::io::Write;
use std::path::PathBuf;

use clap::Args;

use super::{parse_point, point, substyle_words};
use crate::angle;
use crate::error::{Error, Result};
use crate::export;
use crate::layout;
use crate::read;
use crate::spec::Design;
use crate::svg as draw;
use crate::time;

#[derive(Args)]
pub(super) struct SvgArgs {
    /// The dial's spec, a TOML file
    spec: PathBuf,
    /// Write the drawing here instead of to standard output
    #[arg(short, long)]
    output: Option<PathBuf>,
    /// The unit the face is measured in: m, cm, mm, in or none; the spec's
    /// drawing table, or mm, when not given
    #[arg(long)]
    units: Option<String>,
    /// Leave the hour numbers off
    #[arg(long)]
    no_numbers: bool,
    /// Name the declination lines
    #[arg(long)]
    date_labels: bool,
    /// Draw the substyle and mark the foot, for setting the gnomon
    #[arg(long)]
    construction: bool,
}

#[derive(Args)]
pub(super) struct ReadArgs {
    /// The dial's spec, a TOML file
    spec: PathBuf,
    /// Where the tip of the shadow is on the face, as x,y
    #[arg(long, allow_hyphen_values = true)]
    at: String,
    /// Write the reading as JSON
    #[arg(long)]
    json: bool,
}

#[derive(Args)]
pub(super) struct LayoutArgs {
    /// The dial's spec, a TOML file
    spec: PathBuf,
}

pub(super) fn layout(a: &LayoutArgs, out: &mut dyn Write) -> Result<()> {
    let design = Design::load(&a.spec)?;
    let dial = design.dial();
    let plan = layout::lay_out(&design);
    let pol = dial.polar();
    writeln!(
        out,
        "{}: {} {}, face looking {:.1}° tilted {:.1}°",
        plan.name,
        angle::format_dm(design.place.latitude, 'N', 'S'),
        angle::format_dm(design.place.longitude, 'E', 'W'),
        design.plane.facing,
        design.plane.tilt
    )?;
    writeln!(
        out,
        "style height {:.2}°, substyle {}",
        pol.style_height,
        substyle_words(&design.plane, pol.substyle)
    )?;
    let centre = match dial.centre() {
        Some(c) if plan.centre.is_some() => format!("centre {}", point(c)),
        Some(c) => format!("centre {} off the face", point(c)),
        None => "no centre, the hour lines are parallel".to_string(),
    };
    writeln!(
        out,
        "{centre}, nodus {} off the face over {}",
        design.gnomon.height,
        point(plan.foot)
    )?;
    if !plan.hours.is_empty() {
        writeln!(out)?;
        writeln!(out, "hour    from            to")?;
        for h in &plan.hours {
            if h.pieces.is_empty() {
                writeln!(out, "{:<6}  not on the face", h.label)?;
            }
            for p in &h.pieces {
                writeln!(out, "{:<6}  {:<14}  {}", h.label, point(p.a), point(p.b))?;
            }
        }
    }
    let mut last = None;
    for c in &plan.counted {
        if last != Some(c.count) {
            writeln!(out)?;
            writeln!(out, "{} hours", c.count.name())?;
            last = Some(c.count);
        }
        let what = summary(&c.pieces, "points");
        writeln!(out, "{:<6}  {what}", c.hour)?;
    }
    if !plan.sky.is_empty() {
        writeln!(out)?;
        writeln!(out, "sky lines")?;
        for c in &plan.sky {
            let what = summary(&c.pieces, "points");
            writeln!(out, "{:<16}  {what}", c.label)?;
        }
    }
    if !plan.mean.is_empty() {
        writeln!(out)?;
        writeln!(out, "mean time lines")?;
        for m in &plan.mean {
            let what = summary(&m.pieces, "days");
            writeln!(out, "{:<6}  {what}", m.label)?;
        }
    }
    if !plan.curves.is_empty() {
        writeln!(out)?;
        writeln!(out, "declination lines")?;
        for c in &plan.curves {
            let what = summary(&c.pieces, "points");
            writeln!(
                out,
                "{:<18} {:>7}  {what}",
                c.label,
                angle::format_deg(c.declination, 2)
            )?;
        }
    }
    Ok(())
}

pub(super) fn svg(a: &SvgArgs, out: &mut dyn Write) -> Result<()> {
    let units = match &a.units {
        None => None,
        Some(u) => Some(draw::units(u).ok_or_else(|| {
            Error::option("--units", format!("{u:?} is not m, cm, mm, in or none"))
        })?),
    };
    let design = Design::load(&a.spec)?;
    let plan = layout::lay_out(&design);
    // the command line has the last word over the spec's drawing table
    let mut opt = design.drawing.clone();
    if let Some(u) = units {
        opt.units = u;
    }
    if a.no_numbers {
        opt.labels = false;
    }
    if a.date_labels {
        opt.date_labels = true;
    }
    if a.construction {
        opt.construction = true;
    }
    let text = draw::render(&plan, &opt);
    match &a.output {
        Some(path) => std::fs::write(path, text).map_err(|e| Error::file(path, e))?,
        None => out.write_all(text.as_bytes())?,
    }
    Ok(())
}

pub(super) fn read_command(a: &ReadArgs, out: &mut dyn Write) -> Result<()> {
    let p = parse_point(&a.at)
        .ok_or_else(|| Error::option("--at", format!("{:?} is not a point like 120,85", a.at)))?;
    let design = Design::load(&a.spec)?;
    let r = read::read_shadow(&design, p);
    if a.json {
        let dates: Vec<serde_json::Value> = r
            .dates
            .iter()
            .map(|(d, clock)| {
                serde_json::json!({"date": d.to_string(), "clock": time::format_time_seconds(*clock)})
            })
            .collect();
        let round = |v: f64| (v * 1e4).round() / 1e4;
        let doc = serde_json::json!({
            "at": [p.x, p.y],
            "possible": r.possible,
            "declination": round(r.declination),
            "hour_angle": round(r.hour_angle),
            "apparent": time::format_time_seconds(r.apparent),
            "altitude": round(r.altitude),
            "azimuth": round(r.azimuth),
            "dates": dates,
        });
        writeln!(
            out,
            "{}",
            serde_json::to_string_pretty(&doc).unwrap_or_default()
        )?;
        return Ok(());
    }
    writeln!(out, "shadow at {}", point(p))?;
    // within half a minute of noon reads as noon
    let when = if r.hour_angle.abs() * 4.0 < 0.5 {
        "at noon".to_string()
    } else {
        format!(
            "{} {} noon",
            time::format_span(r.hour_angle.abs() * 4.0),
            if r.hour_angle > 0.0 {
                "after"
            } else {
                "before"
            }
        )
    };
    writeln!(
        out,
        "sun at declination {}, {when}, altitude {:.1}° azimuth {:.1}°",
        angle::format_deg(r.declination, 2),
        r.altitude,
        r.azimuth
    )?;
    if !r.possible {
        let why = if r.altitude <= 0.0 {
            "below the horizon"
        } else {
            "behind the face"
        };
        writeln!(out, "the sun cannot throw that shadow: it would be {why}")?;
        return Ok(());
    }
    writeln!(out, "apparent time {}", time::format_time(r.apparent))?;
    if r.dates.is_empty() {
        writeln!(out, "the sun never reaches that declination")?;
    }
    for (date, clock) in &r.dates {
        writeln!(
            out,
            "on {date} the clocks say {}",
            time::format_time(*clock)
        )?;
    }
    Ok(())
}

#[derive(Args)]
pub(super) struct ExportArgs {
    /// The dial's spec, a TOML file
    spec: PathBuf,
    /// The format to write: csv, json or dxf
    #[arg(long, default_value = "csv")]
    format: String,
    /// Write here instead of to standard output
    #[arg(short, long)]
    output: Option<PathBuf>,
}

pub(super) fn export_command(a: &ExportArgs, out: &mut dyn Write) -> Result<()> {
    let design = Design::load(&a.spec)?;
    let plan = layout::lay_out(&design);
    let text = match a.format.as_str() {
        "csv" => export::csv(&plan),
        "json" => export::json(&plan),
        "dxf" => export::dxf(&plan),
        other => {
            return Err(Error::option(
                "--format",
                format!("{other:?} is not csv, json or dxf"),
            ))
        }
    };
    match &a.output {
        Some(path) => std::fs::write(path, text).map_err(|e| Error::file(path, e))?,
        None => out.write_all(text.as_bytes())?,
    }
    Ok(())
}

#[derive(Args)]
pub(super) struct CheckArgs {
    /// The dial's spec, a TOML file
    spec: PathBuf,
    /// Write what was found as JSON, for another program to read
    #[arg(long)]
    json: bool,
}

/// Prints what the check found; the run fails when there are warnings.
pub(super) fn check_command(a: &CheckArgs, out: &mut dyn Write) -> Result<bool> {
    let design = Design::load(&a.spec)?;
    let plan = layout::lay_out(&design);
    let found = crate::check::check(&design, &plan);
    let warnings = found
        .iter()
        .filter(|i| i.level == crate::check::Level::Warning)
        .count();
    if a.json {
        let issues: Vec<serde_json::Value> = found
            .iter()
            .map(|i| {
                serde_json::json!({
                    "level": match i.level {
                        crate::check::Level::Warning => "warning",
                        crate::check::Level::Note => "note",
                    },
                    "message": i.message,
                })
            })
            .collect();
        let doc = serde_json::json!({
            "name": design.name,
            "warnings": warnings,
            "notes": found.len() - warnings,
            "issues": issues,
        });
        writeln!(
            out,
            "{}",
            serde_json::to_string_pretty(&doc).unwrap_or_default()
        )?;
        return Ok(warnings == 0);
    }
    for issue in &found {
        writeln!(out, "{issue}")?;
    }
    if found.is_empty() {
        writeln!(out, "{}: nothing to report", design.name)?;
    } else {
        writeln!(
            out,
            "{}: {warnings} warning{}, {} note{}",
            design.name,
            if warnings == 1 { "" } else { "s" },
            found.len() - warnings,
            if found.len() - warnings == 1 { "" } else { "s" }
        )?;
    }
    Ok(warnings == 0)
}

#[derive(Args)]
pub(super) struct GnomonArgs {
    /// The dial's spec, a TOML file
    spec: PathBuf,
    /// Also draw the plate flat as SVG into this file
    #[arg(long)]
    svg: Option<PathBuf>,
}

pub(super) fn gnomon_command(a: &GnomonArgs, out: &mut dyn Write) -> Result<()> {
    let design = Design::load(&a.spec)?;
    let plate = crate::gnomon::plate(&design);
    writeln!(out, "{}: gnomon plate", design.name)?;
    writeln!(out, "style height {:.2}°", plate.style_height)?;
    let base = plate.base.len();
    writeln!(
        out,
        "base {base:.1} along the substyle from {} to the foot at {}",
        point(plate.base.a),
        point(plate.base.b)
    )?;
    let upright = plate.corners[2].y;
    writeln!(out, "upright {upright:.1} at the foot, up to the nodus")?;
    if plate.corners.len() == 4 {
        writeln!(
            out,
            "cut at the edge of the face, where the style edge stands {:.1} high",
            plate.corners[3].y
        )?;
    } else {
        let edge = base.hypot(upright);
        writeln!(out, "style edge {edge:.1} from the centre to the nodus")?;
    }
    if let Some(path) = &a.svg {
        let text = draw::render_plate(&format!("{} gnomon", design.name), &plate.corners, "mm");
        std::fs::write(path, text).map_err(|e| Error::file(path, e))?;
        writeln!(out, "template written to {}", path.display())?;
    }
    Ok(())
}

/// How much of a traced line reached the face, for the layout table.
fn summary(pieces: &[crate::curves::Polyline], unit: &str) -> String {
    let points: usize = pieces.iter().map(Vec::len).sum();
    match pieces.len() {
        0 => "not on the face".to_string(),
        1 => format!("{points} {unit}"),
        n => format!("{n} pieces, {points} {unit}"),
    }
}
