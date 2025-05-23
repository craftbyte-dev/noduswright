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
    /// The unit the face is measured in: mm, cm, in or none
    #[arg(long, default_value = "mm")]
    units: String,
    /// Leave the hour numbers off
    #[arg(long)]
    no_numbers: bool,
    /// Name the declination lines
    #[arg(long)]
    date_labels: bool,
}

#[derive(Args)]
pub(super) struct ReadArgs {
    /// The dial's spec, a TOML file
    spec: PathBuf,
    /// Where the tip of the shadow is on the face, as x,y
    #[arg(long, allow_hyphen_values = true)]
    at: String,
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
        let points: usize = c.pieces.iter().map(Vec::len).sum();
        let what = match c.pieces.len() {
            0 => "not on the face".to_string(),
            1 => format!("{points} points"),
            n => format!("{n} pieces, {points} points"),
        };
        writeln!(out, "{:<6}  {what}", c.hour)?;
    }
    if !plan.sky.is_empty() {
        writeln!(out)?;
        writeln!(out, "sky lines")?;
        for c in &plan.sky {
            let points: usize = c.pieces.iter().map(Vec::len).sum();
            let what = match c.pieces.len() {
                0 => "not on the face".to_string(),
                1 => format!("{points} points"),
                n => format!("{n} pieces, {points} points"),
            };
            writeln!(out, "{:<16}  {what}", c.label)?;
        }
    }
    if !plan.mean.is_empty() {
        writeln!(out)?;
        writeln!(out, "mean time lines")?;
        for m in &plan.mean {
            let points: usize = m.pieces.iter().map(Vec::len).sum();
            let what = match m.pieces.len() {
                0 => "not on the face".to_string(),
                1 => format!("{points} days"),
                n => format!("{n} pieces, {points} days"),
            };
            writeln!(out, "{:<6}  {what}", m.label)?;
        }
    }
    if !plan.curves.is_empty() {
        writeln!(out)?;
        writeln!(out, "declination lines")?;
        for c in &plan.curves {
            let points: usize = c.pieces.iter().map(Vec::len).sum();
            let what = match c.pieces.len() {
                0 => "not on the face".to_string(),
                1 => format!("{points} points"),
                n => format!("{n} pieces, {points} points"),
            };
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
    let units = match a.units.as_str() {
        "mm" | "cm" | "in" => a.units.clone(),
        "none" => String::new(),
        other => {
            return Err(Error::option(
                "--units",
                format!("{other:?} is not mm, cm, in or none"),
            ))
        }
    };
    let design = Design::load(&a.spec)?;
    let plan = layout::lay_out(&design);
    let text = draw::render(
        &plan,
        &draw::Options {
            units,
            labels: !a.no_numbers,
            date_labels: a.date_labels,
            ..draw::Options::default()
        },
    );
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
}

/// Prints what the check found; the run fails when there are warnings.
pub(super) fn check_command(a: &CheckArgs, out: &mut dyn Write) -> Result<bool> {
    let design = Design::load(&a.spec)?;
    let plan = layout::lay_out(&design);
    let found = crate::check::check(&design, &plan);
    for issue in &found {
        writeln!(out, "{issue}")?;
    }
    let warnings = found
        .iter()
        .filter(|i| i.level == crate::check::Level::Warning)
        .count();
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
