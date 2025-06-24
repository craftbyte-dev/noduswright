//! The command line.
//!
//! [`run`] takes the arguments and two writers, so the tests drive it
//! exactly as the binary does and read what it prints.

use std::ffi::OsString;
use std::io::Write;

use clap::{Args, Parser, Subcommand};

mod dial;
mod ground;
mod site;

use crate::angle;
use crate::coord;
use crate::error::{Error, Result};
use crate::geom::Vec2;
use crate::place::Place;
use crate::plane::Plane;
use crate::time;

/// Everything went to plan.
pub const OK: i32 = 0;
/// The input could be read as arguments but not used.
pub const PROBLEMS: i32 = 1;
/// The arguments themselves were wrong.
pub const USAGE: i32 = 2;

#[derive(Parser)]
#[command(name = "noduswright", version, about = "Set out sundials on any plane")]
pub(super) struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// The sun through one day at a place
    Sun(site::SunArgs),
    /// How a polar style stands on a plane
    Plane(site::PlaneArgs),
    /// The equation of time through a year, for a plaque beside a dial
    Eot(site::EotArgs),
    /// When the sun is on a face through the year
    Lit(site::LitArgs),
    /// Write a starter spec for a face, with the gnomon sized to fit it
    New(site::NewArgs),
    /// Print the spec format, as a dial to start from
    Format,
    /// Which way a wall faces, from shadows on a board held square to it
    Decline(site::DeclineArgs),
    /// The angles to set out hour lines from the centre of a dial
    Table(site::TableArgs),
    /// Set out every line of a dial described in a spec file
    Layout(dial::LayoutArgs),
    /// Draw a dial described in a spec file as SVG
    Svg(dial::SvgArgs),
    /// Read the time from where a shadow falls on a dial
    Read(dial::ReadArgs),
    /// Write every point of a dial as data
    Export(dial::ExportArgs),
    /// Set out the gnomon plate for a dial
    Gnomon(dial::GnomonArgs),
    /// Look a dial's spec over for lines that will not show
    Check(dial::CheckArgs),
    /// Lay out an analemmatic dial on the ground
    Analemmatic(ground::AnalemmaticArgs),
    /// Lay out a shepherd's pillar dial
    Shepherd(ground::ShepherdArgs),
}

/// Where the dial is.
#[derive(Args)]
pub(super) struct Site {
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
    pub(super) fn place(&self) -> Result<Place> {
        let lat = coord::parse_latitude(&self.lat).map_err(|e| Error::option("--lat", e))?;
        let lon = coord::parse_longitude(&self.lon).map_err(|e| Error::option("--lon", e))?;
        let zone = time::parse_offset(&self.zone).map_err(|e| Error::option("--zone", e))?;
        Ok(Place::new(lat, lon, zone)?)
    }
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
    // every command but check succeeds or fails outright; check can run
    // and still find warnings
    let result = match cli.command {
        Command::Check(a) => dial::check_command(&a, out),
        other => dispatch(other, out).map(|()| true),
    };
    match result {
        Ok(true) => OK,
        Ok(false) => PROBLEMS,
        Err(e) => {
            let _ = writeln!(err, "noduswright: {e}");
            PROBLEMS
        }
    }
}

/// Says where the substyle runs on the face the way a setter out reads it:
/// from straight down on a wall or a sloping face, from north on a level
/// one.
pub(super) fn substyle_words(plane: &Plane, heading: f64) -> String {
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

pub(super) fn point(p: Vec2) -> String {
    let z = |v: f64| if v.abs() < 0.05 { 0.0 } else { v };
    format!("({:.1}, {:.1})", z(p.x), z(p.y))
}

/// Reads a point written `x,y`.
pub(super) fn parse_point(s: &str) -> Option<Vec2> {
    let (x, y) = s.split_once(',')?;
    let x: f64 = x.trim().parse().ok()?;
    let y: f64 = y.trim().parse().ok()?;
    (x.is_finite() && y.is_finite()).then(|| Vec2::new(x, y))
}

fn dispatch(command: Command, out: &mut dyn Write) -> Result<()> {
    match command {
        Command::Sun(a) => site::sun(&a, out),
        Command::Plane(a) => site::plane(&a, out),
        Command::Eot(a) => site::eot(&a, out),
        Command::Lit(a) => site::lit(&a, out),
        Command::New(a) => site::new_spec(&a, out),
        Command::Format => out
            .write_all(crate::reference::REFERENCE.as_bytes())
            .map_err(Error::from),
        Command::Decline(a) => site::decline_command(&a, out),
        Command::Table(a) => site::table(&a, out),
        Command::Layout(a) => dial::layout(&a, out),
        Command::Svg(a) => dial::svg(&a, out),
        Command::Read(a) => dial::read_command(&a, out),
        Command::Export(a) => dial::export_command(&a, out),
        Command::Gnomon(a) => dial::gnomon_command(&a, out),
        Command::Analemmatic(a) => ground::analemmatic(&a, out),
        Command::Shepherd(a) => ground::shepherd(&a, out),
        Command::Check(a) => dial::check_command(&a, out).map(|_| ()),
    }
}
