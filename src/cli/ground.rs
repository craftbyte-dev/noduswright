//! The commands for dials laid out on the ground.

use std::io::Write;
use std::path::PathBuf;

use clap::Args;

use super::Site;
use crate::analemmatic::Analemmatic;
use crate::angle;
use crate::error::{Error, Result};
use crate::hours;
use crate::layout;
use crate::shepherd::{Shepherd, ShepherdError};
use crate::sun;
use crate::svg as draw;
use crate::time;

#[derive(Args)]
pub(super) struct AnalemmaticArgs {
    #[command(flatten)]
    site: Site,
    /// Half the east to west width of the ellipse
    #[arg(long)]
    major: f64,
    /// First hour point, as 06:00
    #[arg(long, default_value = "06:00")]
    from: String,
    /// Last hour point, as 18:00
    #[arg(long, default_value = "18:00")]
    to: String,
    /// Move the hour points by the longitude correction, so the dial keeps
    /// zone time but for the equation of time
    #[arg(long)]
    zone_time: bool,
    /// The year the date scale is for
    #[arg(long, default_value_t = 2025)]
    year: i32,
    /// Also draw the dial as SVG into this file
    #[arg(long)]
    svg: Option<PathBuf>,
    /// The unit of the drawing: m, cm, mm, or none
    #[arg(long, default_value = "m")]
    units: String,
}

#[derive(Args)]
pub(super) struct ShepherdArgs {
    /// Latitude, such as 43.0 or "43 0 N"
    #[arg(long, allow_hyphen_values = true)]
    lat: String,
    /// Length of the level gnomon
    #[arg(long)]
    gnomon: f64,
    /// Distance round the cylinder
    #[arg(long)]
    circumference: f64,
    /// Length of the cylinder below the gnomon
    #[arg(long)]
    height: f64,
    /// The year the columns are for
    #[arg(long, default_value_t = 2025)]
    year: i32,
    /// Also draw the unrolled surface as SVG into this file
    #[arg(long)]
    svg: Option<PathBuf>,
    /// The unit of the drawing: m, cm, mm, or none
    #[arg(long, default_value = "mm")]
    units: String,
}

fn units_of(units: &str) -> Result<String> {
    match units {
        "m" | "cm" | "mm" => Ok(units.to_string()),
        "none" => Ok(String::new()),
        other => Err(Error::option(
            "--units",
            format!("{other:?} is not m, cm, mm or none"),
        )),
    }
}

pub(super) fn shepherd(a: &ShepherdArgs, out: &mut dyn Write) -> Result<()> {
    let lat = crate::coord::parse_latitude(&a.lat).map_err(|e| Error::option("--lat", e))?;
    let units = units_of(&a.units)?;
    let pillar = Shepherd::new(lat, a.gnomon, a.circumference, a.height, a.year).map_err(|e| {
        let ShepherdError::Size { what, .. } = &e;
        let option = match *what {
            "gnomon" => "--gnomon",
            "circumference" => "--circumference",
            _ => "--height",
        };
        Error::option(option, e)
    })?;
    writeln!(
        out,
        "pillar dial at {}, gnomon {}, {} round and {} long",
        angle::format_dm(lat, 'N', 'S'),
        a.gnomon,
        a.circumference,
        a.height
    )?;
    writeln!(
        out,
        "shadow drop on the first of each month, by hours from noon"
    )?;
    write!(out, "month   ")?;
    for k in 0..=6 {
        write!(out, "{:>8}", format!("{k}h"))?;
    }
    writeln!(out)?;
    for (d, _) in pillar.months() {
        write!(out, "{:<8}", month_name(d.month))?;
        let dec = sun::on(d, 12.0).declination;
        for k in 0..=6 {
            match pillar.drop(dec, 15.0 * k as f64) {
                Some(v) if v <= a.height => write!(out, "{v:>8.1}")?,
                Some(_) => write!(out, "{:>8}", "off")?,
                None => write!(out, "{:>8}", "-")?,
            }
        }
        writeln!(out)?;
    }
    if let Some(path) = &a.svg {
        let months: Vec<(String, f64)> = pillar
            .months()
            .into_iter()
            .map(|(d, x)| (month_name(d.month).to_string(), x))
            .collect();
        let curves: Vec<(String, Vec<crate::curves::Polyline>)> = (0..=6)
            .map(|k| {
                let label = if k == 0 {
                    "12".to_string()
                } else {
                    format!("{} and {}", 12 - k, 12 + k)
                };
                (label, pillar.hour_curve(k as f64))
            })
            .collect();
        let text = draw::render_pillar(
            "pillar dial",
            a.circumference,
            a.height,
            &months,
            &curves,
            &units,
        );
        std::fs::write(path, text).map_err(|e| Error::file(path, e))?;
        writeln!(out, "drawing written to {}", path.display())?;
    }
    Ok(())
}

pub(super) fn analemmatic(a: &AnalemmaticArgs, out: &mut dyn Write) -> Result<()> {
    let place = a.site.place()?;
    let dial =
        Analemmatic::new(place.latitude, a.major).map_err(|e| Error::option("--major", e))?;
    let from = time::parse_time(&a.from).map_err(|e| Error::option("--from", e))?;
    let to = time::parse_time(&a.to).map_err(|e| Error::option("--to", e))?;
    if to < from {
        return Err(Error::option("--to", "must not be before --from"));
    }
    let units = units_of(&a.units)?;
    // the longitude correction moves every hour point round by a quarter
    // degree a minute
    let shift = if a.zone_time {
        place.longitude_correction() / 4.0
    } else {
        0.0
    };
    writeln!(
        out,
        "analemmatic dial at {}, semi-major {:.3}, semi-minor {:.3}",
        angle::format_dm(place.latitude, 'N', 'S'),
        dial.major,
        dial.minor()
    )?;
    if a.zone_time {
        writeln!(
            out,
            "hour points moved {} for zone time",
            time::format_minutes(place.longitude_correction())
        )?;
    }
    writeln!(out, "hour    point")?;
    let mut marks = Vec::new();
    for t in hours::times(from, to, 60.0) {
        let p = dial.hour_point(hours::hour_angle_of(t) + shift);
        let label = layout::hour_label(t);
        writeln!(out, "{label:<6}  {}", point_3(p))?;
        marks.push((label, p));
    }
    writeln!(out, "date scale, along the north to south axis")?;
    let mut dates = Vec::new();
    for (d, p) in dial.date_scale(a.year) {
        writeln!(out, "{d}  {:>8.3}", p.y)?;
        dates.push((month_name(d.month).to_string(), p));
    }
    // the tallest gnomon any of the hours needs at the solstices and equinox
    let eps = sun::obliquity_in(a.year);
    let mut tallest: Option<(f64, f64, &str)> = None;
    for (dec, when) in [
        (eps, "the summer solstice"),
        (0.0, "the equinoxes"),
        (-eps, "the winter solstice"),
    ] {
        for t in hours::times(from, to, 60.0) {
            if let Some(h) = dial.height_needed(dec, hours::hour_angle_of(t) + shift) {
                if tallest.is_none_or(|(best, _, _)| h > best) {
                    tallest = Some((h, t, when));
                }
            }
        }
    }
    if let Some((h, t, when)) = tallest {
        writeln!(
            out,
            "tallest gnomon needed {:.3}, at {} on {when}",
            h,
            time::format_time(t)
        )?;
    }
    if let Some(path) = &a.svg {
        let text = draw::render_analemmatic(
            "analemmatic dial",
            dial.major,
            dial.minor(),
            &marks,
            &dates,
            &units,
        );
        std::fs::write(path, text).map_err(|e| Error::file(path, e))?;
        writeln!(out, "drawing written to {}", path.display())?;
    }
    Ok(())
}

fn point_3(p: crate::geom::Vec2) -> String {
    let z = |v: f64| if v.abs() < 5e-4 { 0.0 } else { v };
    format!("({:.3}, {:.3})", z(p.x), z(p.y))
}

fn month_name(m: u32) -> &'static str {
    [
        "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
    ][(m as usize + 11) % 12]
}
