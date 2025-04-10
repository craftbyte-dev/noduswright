//! The command line.
//!
//! [`run`] takes the arguments and two writers, so the tests drive it
//! exactly as the binary does and read what it prints.

use std::ffi::OsString;
use std::io::Write;
use std::path::PathBuf;

use clap::{Args, Parser, Subcommand};

use crate::angle;
use crate::coord;
use crate::decline::{self, Observation};
use crate::dial::{Dial, Gnomon};
use crate::error::{Error, Result};
use crate::geom::Vec2;
use crate::hours;
use crate::layout;
use crate::place::Place;
use crate::plane::Plane;
use crate::read;
use crate::sky;
use crate::spec::Design;
use crate::svg as draw;
use crate::time::{self, Date};

/// Everything went to plan.
pub const OK: i32 = 0;
/// The input could be read as arguments but not used.
pub const PROBLEMS: i32 = 1;
/// The arguments themselves were wrong.
pub const USAGE: i32 = 2;

#[derive(Parser)]
#[command(name = "noduswright", version, about = "Set out sundials on any plane")]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// The sun through one day at a place
    Sun(SunArgs),
    /// How a polar style stands on a plane
    Plane(PlaneArgs),
    /// Which way a wall faces, from shadows on a board held square to it
    Decline(DeclineArgs),
    /// The angles to set out hour lines from the centre of a dial
    Table(TableArgs),
    /// Set out every line of a dial described in a spec file
    Layout(LayoutArgs),
    /// Draw a dial described in a spec file as SVG
    Svg(SvgArgs),
    /// Read the time from where a shadow falls on a dial
    Read(ReadArgs),
}

#[derive(Args)]
struct SvgArgs {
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
struct DeclineArgs {
    #[command(flatten)]
    site: Site,
    /// The day the readings were taken, as 2025-04-10
    #[arg(long)]
    date: String,
    /// A clock time and the shadow's angle from square, as 10:42:30,12.5;
    /// positive when the shadow leans right as you face the wall
    #[arg(long = "reading", required = true, allow_hyphen_values = true)]
    readings: Vec<String>,
}

#[derive(Args)]
struct TableArgs {
    #[command(flatten)]
    plane: PlaneArgs,
    /// First hour of apparent time, as 06:00
    #[arg(long, default_value = "00:00")]
    from: String,
    /// Last hour of apparent time, as 18:00
    #[arg(long, default_value = "24:00")]
    to: String,
    /// Minutes between lines
    #[arg(long, default_value_t = 60)]
    every: u32,
}

#[derive(Args)]
struct ReadArgs {
    /// The dial's spec, a TOML file
    spec: PathBuf,
    /// Where the tip of the shadow is on the face, as x,y
    #[arg(long, allow_hyphen_values = true)]
    at: String,
}

#[derive(Args)]
struct LayoutArgs {
    /// The dial's spec, a TOML file
    spec: PathBuf,
}

/// Where the dial is.
#[derive(Args)]
struct Site {
    /// Latitude, such as 52.2 or "52 12 N"
    #[arg(long, allow_hyphen_values = true)]
    lat: String,
    /// Longitude, east positive, such as -0.12 or "0 7 W"
    #[arg(long, allow_hyphen_values = true, default_value = "0")]
    lon: String,
    /// Offset of the clocks from universal time, such as +01:00
    #[arg(long, allow_hyphen_values = true, default_value = "0")]
    zone: String,
}

impl Site {
    fn place(&self) -> Result<Place> {
        let lat = coord::parse_latitude(&self.lat).map_err(|e| Error::option("--lat", e))?;
        let lon = coord::parse_longitude(&self.lon).map_err(|e| Error::option("--lon", e))?;
        let zone = time::parse_offset(&self.zone).map_err(|e| Error::option("--zone", e))?;
        Ok(Place::new(lat, lon, zone)?)
    }
}

#[derive(Args)]
struct SunArgs {
    #[command(flatten)]
    site: Site,
    /// The day, as 2025-06-21
    #[arg(long)]
    date: String,
    /// Minutes between rows of the table
    #[arg(long, default_value_t = 60)]
    every: u32,
}

#[derive(Args)]
struct PlaneArgs {
    /// Latitude, such as 52.2 or "52 12 N"
    #[arg(long, allow_hyphen_values = true)]
    lat: String,
    /// Bearing the face looks towards, clockwise from north
    #[arg(long, allow_hyphen_values = true, default_value_t = 180.0)]
    facing: f64,
    /// Tilt of the face from horizontal: 0 level, 90 a wall
    #[arg(long, default_value_t = 90.0)]
    tilt: f64,
}

/// Runs the command line and returns the exit code.
pub fn run<I, T>(args: I, out: &mut dyn Write, err: &mut dyn Write) -> i32
where
    I: IntoIterator<Item = T>,
    T: Into<OsString> + Clone,
{
    let cli = match Cli::try_parse_from(args) {
        Ok(cli) => cli,
        Err(e) => {
            use clap::error::ErrorKind;
            let text = e.render().to_string();
            return match e.kind() {
                ErrorKind::DisplayHelp
                | ErrorKind::DisplayVersion
                | ErrorKind::DisplayHelpOnMissingArgumentOrSubcommand => {
                    let _ = write!(out, "{text}");
                    OK
                }
                _ => {
                    let _ = write!(err, "{text}");
                    USAGE
                }
            };
        }
    };
    let result = match cli.command {
        Command::Sun(a) => sun(&a, out),
        Command::Plane(a) => plane(&a, out),
        Command::Decline(a) => decline_command(&a, out),
        Command::Table(a) => table(&a, out),
        Command::Layout(a) => layout(&a, out),
        Command::Svg(a) => svg(&a, out),
        Command::Read(a) => read_command(&a, out),
    };
    match result {
        Ok(()) => OK,
        Err(e) => {
            let _ = writeln!(err, "noduswright: {e}");
            PROBLEMS
        }
    }
}

fn sun(a: &SunArgs, out: &mut dyn Write) -> Result<()> {
    let place = a.site.place()?;
    let date = Date::parse(&a.date)?;
    if a.every == 0 || a.every > 720 {
        return Err(Error::option(
            "--every",
            "must be between 1 and 720 minutes",
        ));
    }
    let noon_sun = place.sun(date, place.noon(date));
    writeln!(
        out,
        "{date} at {} {}, zone {}",
        angle::format_dm(place.latitude, 'N', 'S'),
        angle::format_dm(place.longitude, 'E', 'W'),
        time::format_offset(place.zone)
    )?;
    writeln!(
        out,
        "declination       {}",
        angle::format_deg(noon_sun.declination, 2)
    )?;
    writeln!(
        out,
        "equation of time  {}",
        time::format_minutes(noon_sun.equation_of_time)
    )?;
    let noon = time::format_time(place.noon(date));
    match place.sunrise_sunset(date) {
        Some((rise, set)) => writeln!(
            out,
            "sunrise {}  noon {noon}  sunset {}",
            time::format_time(rise),
            time::format_time(set)
        )?,
        None => writeln!(out, "no sunrise or sunset  noon {noon}")?,
    }
    writeln!(out, "  clock  solar  altitude  azimuth")?;
    let mut rows = 0;
    let mut minute = 0;
    while minute < 1440 {
        let clock = minute as f64 / 60.0;
        let s = place.sun(date, clock);
        let h = place.hour_angle(date, clock);
        let dir = sky::direction(place.latitude, s.declination, h);
        let alt = sky::altitude(dir);
        if alt > 0.0 {
            writeln!(
                out,
                "  {}  {}  {:>7.1}°  {:>6.1}°",
                time::format_time(clock),
                time::format_time(place.apparent_time(date, clock)),
                alt,
                sky::azimuth(dir)
            )?;
            rows += 1;
        }
        minute += a.every;
    }
    if rows == 0 {
        writeln!(out, "  the sun stays below the horizon")?;
    }
    Ok(())
}

fn plane(a: &PlaneArgs, out: &mut dyn Write) -> Result<()> {
    let lat = coord::parse_latitude(&a.lat).map_err(|e| Error::option("--lat", e))?;
    let plane = Plane::new(a.facing, a.tilt)?;
    let pol = plane.polar(lat);
    writeln!(
        out,
        "face looking {:.1}° tilted {:.1}° at {}",
        plane.facing,
        plane.tilt,
        angle::format_dm(lat, 'N', 'S')
    )?;
    let dec = plane.declination();
    let side = if dec.abs() < 0.05 {
        String::new()
    } else if dec > 0.0 {
        " west".into()
    } else {
        " east".into()
    };
    writeln!(out, "declination           {:.2}°{side}", dec.abs())?;
    writeln!(out, "reclination           {:.2}°", plane.reclination())?;
    writeln!(out, "style height          {:.2}°", pol.style_height)?;
    writeln!(
        out,
        "substyle              {}",
        substyle_words(&plane, pol.substyle)
    )?;
    let dl = pol.longitude_difference;
    let when = if dl.abs() < 0.005 {
        "at noon".to_string()
    } else {
        format!(
            "{} {} noon",
            time::format_span(dl.abs() * 4.0),
            if dl > 0.0 { "after" } else { "before" }
        )
    };
    writeln!(out, "longitude difference  {:.2}°, {when}", dl.abs())?;
    if pol.style_height < 0.05 {
        writeln!(out, "the style lies parallel to the face: a polar dial")?;
    } else if pol.style_height > 89.95 {
        writeln!(
            out,
            "the style stands square to the face: an equatorial dial"
        )?;
    }
    Ok(())
}

/// Says where the substyle runs on the face the way a setter out reads it:
/// from straight down on a wall or a sloping face, from north on a level
/// one.
fn substyle_words(plane: &Plane, heading: f64) -> String {
    let side = |a: f64, plus: &str, minus: &str, from: &str| {
        if a.abs() < 0.005 {
            from.to_string()
        } else {
            format!(
                "{:.2}° {} of {from}",
                a.abs(),
                if a > 0.0 { plus } else { minus }
            )
        }
    };
    if plane.is_level() {
        // on a level face u is east, so the angle from north is measured
        // clockwise for the setter out
        let a = -angle::signed(heading - 90.0);
        if 180.0 - a.abs() < 0.005 {
            "south".to_string()
        } else {
            side(a, "east", "west", "north")
        }
    } else {
        let a = angle::signed(heading + 90.0);
        if 180.0 - a.abs() < 0.005 {
            "straight up".to_string()
        } else {
            side(a, "right", "left", "straight down")
        }
    }
}

fn point(p: Vec2) -> String {
    let z = |v: f64| if v.abs() < 0.05 { 0.0 } else { v };
    format!("({:.1}, {:.1})", z(p.x), z(p.y))
}

fn layout(a: &LayoutArgs, out: &mut dyn Write) -> Result<()> {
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

fn svg(a: &SvgArgs, out: &mut dyn Write) -> Result<()> {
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

fn table(a: &TableArgs, out: &mut dyn Write) -> Result<()> {
    let lat = coord::parse_latitude(&a.plane.lat).map_err(|e| Error::option("--lat", e))?;
    let plane = Plane::new(a.plane.facing, a.plane.tilt)?;
    let from = time::parse_time(&a.from).map_err(|e| Error::option("--from", e))?;
    let to = time::parse_time(&a.to).map_err(|e| Error::option("--to", e))?;
    if to < from {
        return Err(Error::option("--to", "must not be before --from"));
    }
    if a.every == 0 || a.every > 240 {
        return Err(Error::option(
            "--every",
            "must be between 1 and 240 minutes",
        ));
    }
    let dial = Dial::new(
        lat,
        plane,
        Gnomon {
            foot: Vec2::new(0.0, 0.0),
            height: 1.0,
        },
    );
    let pol = dial.polar();
    let eps = crate::sun::obliquity_in(2025);
    let rows = hours::setting_out(&dial, &hours::times(from, to, a.every as f64), -eps, eps);
    writeln!(
        out,
        "hour lines for a face looking {:.1}° tilted {:.1}° at {}",
        plane.facing,
        plane.tilt,
        angle::format_dm(lat, 'N', 'S')
    )?;
    writeln!(
        out,
        "style height {:.2}°, substyle {}",
        pol.style_height,
        substyle_words(&plane, pol.substyle)
    )?;
    let reference = if plane.is_level() {
        "north"
    } else {
        "straight down"
    };
    if rows.is_empty() {
        writeln!(out, "no hour is ever lit")?;
        return Ok(());
    }
    if dial.centre().is_none() {
        writeln!(
            out,
            "a polar dial: lines parallel to the substyle, at gnomon heights across"
        )?;
        writeln!(out, "hour    offset")?;
        for r in &rows {
            writeln!(
                out,
                "{:<6}  {:>8.4}",
                layout::hour_label(r.time),
                r.offset.unwrap_or(0.0)
            )?;
        }
        return Ok(());
    }
    writeln!(out, "angles clockwise as the face is seen")?;
    writeln!(out, "hour    from substyle  from {reference}")?;
    for r in &rows {
        writeln!(
            out,
            "{:<6}  {:>13}  {:>9}",
            layout::hour_label(r.time),
            angle::format_deg(r.from_substyle, 2),
            angle::format_deg(r.from_reference, 2)
        )?;
    }
    Ok(())
}

/// Reads a point written `x,y`.
fn parse_point(s: &str) -> Option<Vec2> {
    let (x, y) = s.split_once(',')?;
    let x: f64 = x.trim().parse().ok()?;
    let y: f64 = y.trim().parse().ok()?;
    (x.is_finite() && y.is_finite()).then(|| Vec2::new(x, y))
}

fn read_command(a: &ReadArgs, out: &mut dyn Write) -> Result<()> {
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

fn decline_command(a: &DeclineArgs, out: &mut dyn Write) -> Result<()> {
    let place = a.site.place()?;
    let date = Date::parse(&a.date)?;
    let mut obs = Vec::with_capacity(a.readings.len());
    for r in &a.readings {
        let bad = || {
            Error::option(
                "--reading",
                format!("{r:?} is not a time and an angle like 10:42:30,12.5"),
            )
        };
        let (t, ang) = r.split_once(',').ok_or_else(bad)?;
        let clock = time::parse_time(t).map_err(|_| bad())?;
        let angle: f64 = ang.trim().parse().map_err(|_| bad())?;
        obs.push(Observation { clock, angle });
    }
    let found =
        decline::wall_facing(&place, date, &obs).map_err(|e| Error::option("--reading", e))?;
    writeln!(
        out,
        "readings on {date} at {} {}",
        angle::format_dm(place.latitude, 'N', 'S'),
        angle::format_dm(place.longitude, 'E', 'W')
    )?;
    writeln!(out, "  time      sun bearing  shadow  wall faces")?;
    for (k, o) in obs.iter().enumerate() {
        writeln!(
            out,
            "  {}  {:>10.1}°  {:>5.1}°  {:>9.1}°",
            time::format_time_seconds(o.clock),
            found.sun_azimuths[k],
            o.angle,
            found.each[k]
        )?;
    }
    let plane = Plane::vertical(found.facing);
    let dec = plane.declination();
    let way = if dec.abs() < 0.05 {
        "a direct south wall".to_string()
    } else if dec.abs() > 179.95 {
        "a direct north wall".to_string()
    } else {
        format!(
            "declining {:.1}° {}",
            dec.abs(),
            if dec > 0.0 { "west" } else { "east" }
        )
    };
    writeln!(out, "the wall faces {:.1}°, {way}", found.facing)?;
    if obs.len() > 1 {
        writeln!(out, "the readings agree to within {:.1}°", found.spread)?;
    }
    Ok(())
}
