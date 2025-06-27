//! The commands about the sky and the plane, which need no spec file.

use std::io::Write;

use clap::Args;

use super::{substyle_words, Site};
use crate::angle;
use crate::coord;
use crate::decline::{self, Observation};
use crate::dial::{Dial, Gnomon};
use crate::error::{Error, Result};
use crate::geom::Vec2;
use crate::hours;
use crate::layout;
use crate::plane::Plane;
use crate::sky;
use crate::time::{self, Date};

#[derive(Args)]
pub(super) struct DeclineArgs {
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
pub(super) struct TableArgs {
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
    /// The height of the gnomon, to give a polar dial's offsets in the
    /// units of the face rather than in gnomon heights
    #[arg(long)]
    height: Option<f64>,
    /// Write the table as CSV, for a spreadsheet
    #[arg(long)]
    csv: bool,
}

#[derive(Args)]
pub(super) struct SunArgs {
    #[command(flatten)]
    site: Site,
    /// The day, as 2025-06-21
    #[arg(long)]
    date: String,
    /// Minutes between rows of the table
    #[arg(long, default_value_t = 60)]
    every: u32,
    /// Also say when the sun is on a face looking this way, clockwise from
    /// north
    #[arg(long, allow_hyphen_values = true)]
    facing: Option<f64>,
    /// The tilt of that face: 0 level, 90 a wall
    #[arg(long, requires = "facing", default_value_t = 90.0)]
    tilt: f64,
}

#[derive(Args)]
pub(super) struct PlaneArgs {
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

pub(super) fn sun(a: &SunArgs, out: &mut dyn Write) -> Result<()> {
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
    let face = match a.facing {
        Some(f) => Some(Plane::new(f, a.tilt)?),
        None => None,
    };
    if let Some(plane) = &face {
        let spells = crate::lit::spells(&place, plane, date);
        let text = if spells.is_empty() {
            "never".to_string()
        } else {
            spells
                .iter()
                .map(|s| {
                    format!(
                        "{} to {}",
                        time::format_time(s.from),
                        time::format_time(s.to)
                    )
                })
                .collect::<Vec<_>>()
                .join(", ")
        };
        writeln!(
            out,
            "on the face looking {:.1}° tilted {:.1}°: {text}",
            plane.facing, plane.tilt
        )?;
    }
    let column = if face.is_some() { "  face" } else { "" };
    writeln!(out, "  clock  solar  altitude  azimuth{column}")?;
    let mut rows = 0;
    let mut minute = 0;
    while minute < 1440 {
        let clock = minute as f64 / 60.0;
        let s = place.sun(date, clock);
        let h = place.hour_angle(date, clock);
        let dir = sky::direction(place.latitude, s.declination, h);
        let alt = sky::altitude(dir);
        if alt > 0.0 {
            let on = match &face {
                Some(plane) if dir.dot(plane.normal()) > 0.0 => "  on",
                _ => "",
            };
            writeln!(
                out,
                "  {}  {}  {:>7.1}°  {:>6.1}°{on}",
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

pub(super) fn plane(a: &PlaneArgs, out: &mut dyn Write) -> Result<()> {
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

pub(super) fn table(a: &TableArgs, out: &mut dyn Write) -> Result<()> {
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
    let height = match a.height {
        None => 1.0,
        Some(h) if h.is_finite() && h > 0.0 => h,
        Some(h) => {
            return Err(Error::option(
                "--height",
                format!("{h} is not a height above the face"),
            ))
        }
    };
    let pol = dial.polar();
    let eps = crate::sun::obliquity_in(2025);
    let rows = hours::setting_out(&dial, &hours::times(from, to, a.every as f64), -eps, eps);
    if a.csv {
        writeln!(out, "hour,from_substyle,from_reference,offset")?;
        for r in &rows {
            let offset = r
                .offset
                .map(|o| format!("{:.4}", o * height))
                .unwrap_or_default();
            writeln!(
                out,
                "{},{:.4},{:.4},{offset}",
                layout::hour_label(r.time),
                r.from_substyle + 0.0,
                r.from_reference + 0.0
            )?;
        }
        return Ok(());
    }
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
        let across = if a.height.is_some() {
            "in the units of the face"
        } else {
            "in gnomon heights"
        };
        writeln!(
            out,
            "a polar dial: lines parallel to the substyle, {across} across"
        )?;
        writeln!(out, "hour    offset")?;
        for r in &rows {
            writeln!(
                out,
                "{:<6}  {:>8.4}",
                layout::hour_label(r.time),
                r.offset.unwrap_or(0.0) * height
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

pub(super) fn decline_command(a: &DeclineArgs, out: &mut dyn Write) -> Result<()> {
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

#[derive(Args)]
pub(super) struct EotArgs {
    /// Longitude, east positive, for the longitude correction
    #[arg(long, allow_hyphen_values = true, default_value = "0")]
    lon: String,
    /// Offset of the clocks from universal time, such as +01:00
    #[arg(long, allow_hyphen_values = true, default_value = "0")]
    zone: String,
    /// The year of the table
    #[arg(long, default_value_t = 2025)]
    year: i32,
    /// Days between rows; 0 gives the first and the fifteenth of each month
    #[arg(long, default_value_t = 0)]
    every: u32,
}

pub(super) fn eot(a: &EotArgs, out: &mut dyn Write) -> Result<()> {
    let lon = coord::parse_longitude(&a.lon).map_err(|e| Error::option("--lon", e))?;
    let zone = time::parse_offset(&a.zone).map_err(|e| Error::option("--zone", e))?;
    // the latitude does not change the time of noon
    let place = crate::place::Place::new(0.0, lon, zone)?;
    let jan1 = Date::new(a.year, 1, 1).map_err(|e| Error::option("--year", e))?;
    let days: Vec<Date> = if a.every == 0 {
        (1..=12)
            .flat_map(|m| [1, 15].map(|d| Date::new(a.year, m, d).unwrap_or(jan1)))
            .collect()
    } else {
        let length = if time::is_leap(a.year) { 366 } else { 365 };
        (0..length)
            .step_by(a.every as usize)
            .map(|n| jan1.add_days(n))
            .collect()
    };
    writeln!(
        out,
        "equation of time for {} at {}, zone {}",
        a.year,
        angle::format_dm(lon, 'E', 'W'),
        time::format_offset(zone)
    )?;
    writeln!(out, "date        sun          add to the dial")?;
    for d in days {
        let e = place.sun(d, place.noon(d)).equation_of_time;
        let fast = if e >= 0.0 { "fast" } else { "slow" };
        writeln!(
            out,
            "{d}  {:>3}m {:02}s {fast}  {}",
            (e.abs() * 60.0).round() as i64 / 60,
            (e.abs() * 60.0).round() as i64 % 60,
            time::format_minutes(place.dial_correction(d))
        )?;
    }
    Ok(())
}

#[derive(Args)]
pub(super) struct LitArgs {
    #[command(flatten)]
    site: Site,
    /// Bearing the face looks towards, clockwise from north
    #[arg(long, allow_hyphen_values = true, default_value_t = 180.0)]
    facing: f64,
    /// Tilt of the face from horizontal: 0 level, 90 a wall
    #[arg(long, default_value_t = 90.0)]
    tilt: f64,
    /// The year
    #[arg(long, default_value_t = 2025)]
    year: i32,
}

pub(super) fn lit(a: &LitArgs, out: &mut dyn Write) -> Result<()> {
    let place = a.site.place()?;
    let plane = Plane::new(a.facing, a.tilt)?;
    Date::new(a.year, 1, 1).map_err(|e| Error::option("--year", e))?;
    writeln!(
        out,
        "sun on a face looking {:.1}° tilted {:.1}° at {}",
        plane.facing,
        plane.tilt,
        angle::format_dm(place.latitude, 'N', 'S')
    )?;
    writeln!(out, "date        hours  spells")?;
    let mut total = 0.0;
    for month in 1..=12 {
        let date = Date::new(a.year, month, 21)?;
        let spells = crate::lit::spells(&place, &plane, date);
        // an empty sum of floats is negative zero, which would print as -0.0
        let hours: f64 = spells.iter().map(|s| s.hours()).sum::<f64>() + 0.0;
        total += hours;
        let text = if spells.is_empty() {
            "none".to_string()
        } else {
            spells
                .iter()
                .map(|s| {
                    format!(
                        "{} to {}",
                        time::format_time(s.from),
                        time::format_time(s.to)
                    )
                })
                .collect::<Vec<_>>()
                .join(", ")
        };
        writeln!(out, "{date}  {hours:>5.1}  {text}")?;
    }
    writeln!(out, "on average {:.1} hours a day", total / 12.0)?;
    Ok(())
}

#[derive(Args)]
pub(super) struct NewArgs {
    #[command(flatten)]
    site: Site,
    /// Bearing the face looks towards, clockwise from north
    #[arg(long, allow_hyphen_values = true, default_value_t = 180.0)]
    facing: f64,
    /// Tilt of the face from horizontal: 0 level, 90 a wall
    #[arg(long, default_value_t = 90.0)]
    tilt: f64,
    /// Width of the face
    #[arg(long)]
    width: f64,
    /// Height of the face
    #[arg(long)]
    height: f64,
    /// What the dial is called
    #[arg(long, default_value = "new dial")]
    name: String,
}

/// Writes a starter spec for a rectangular face, with the gnomon as tall as
/// the face allows.
pub(super) fn new_spec(a: &NewArgs, out: &mut dyn Write) -> Result<()> {
    let place = a.site.place()?;
    let plane = Plane::new(a.facing, a.tilt)?;
    let face = crate::face::Face::Rectangle {
        width: a.width,
        height: a.height,
    };
    face.check()?;
    // shadows fall below the nodus on a wall, and away from the sun on a
    // level face: north of it in the north, south in the south
    let up = if a.tilt >= 45.0 || place.latitude < 0.0 {
        0.88
    } else {
        0.2
    };
    let foot = Vec2::new(a.width / 2.0, a.height * up);
    let probe = Dial::new(place.latitude, plane, Gnomon { foot, height: 1.0 });
    let eps = crate::sun::obliquity_in(2025);
    let height = crate::sizing::fit_height(&probe, &face, &crate::sizing::usual_suns(eps))
        .ok_or_else(|| Error::option("--facing", "the sun never reaches this face round noon"))?;
    // round down, so the fit still holds
    let height = (height * 10.0).floor() / 10.0;
    let quote = |s: &str| s.replace('\\', "\\\\").replace('"', "\\\"");
    let text = |from: f64, to: f64| {
        let mut t = String::new();
        let mut line = |s: String| {
            t.push_str(&s);
            t.push('\n');
        };
        line(format!("name = \"{}\"", quote(&a.name)));
        line("year = 2025".into());
        line(String::new());
        line("[place]".into());
        line(format!("latitude = {}", place.latitude));
        line(format!("longitude = {}", place.longitude));
        line(format!("zone = {}", place.zone));
        line(String::new());
        line("[plane]".into());
        line(format!("facing = {}", plane.facing));
        line(format!("tilt = {}", plane.tilt));
        line(String::new());
        line("[gnomon]".into());
        line(format!("foot = [{}, {}]", foot.x, foot.y));
        line(format!("height = {height}"));
        line(String::new());
        line("[face]".into());
        line("shape = \"rectangle\"".into());
        line(format!("width = {}", a.width));
        line(format!("height = {}", a.height));
        line(String::new());
        line("[[lines]]".into());
        line("kind = \"hours\"".into());
        line(format!("from = \"{}\"", time::format_time(from)));
        line(format!("to = \"{}\"", time::format_time(to)));
        line(String::new());
        line("[[lines]]".into());
        line("kind = \"declinations\"".into());
        line("set = \"solstices\"".into());
        t
    };
    // lay the dial out with every hour, then ask only for those that land
    let first = crate::spec::Design::parse(&text(0.0, 23.0))?;
    let drawn: Vec<f64> = crate::layout::lay_out(&first)
        .hours
        .iter()
        .filter(|h| !h.pieces.is_empty())
        .map(|h| h.time)
        .collect();
    let (from, to) = match (drawn.first(), drawn.last()) {
        (Some(f), Some(t)) => (*f, *t),
        _ => return Err(Error::option("--facing", "no hour line lands on this face")),
    };
    out.write_all(text(from, to).as_bytes())?;
    Ok(())
}
