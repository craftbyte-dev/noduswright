mod common;

use common::close;
use noduswright::angle;
use noduswright::geom::Vec2;
use noduswright::layout::{self, hour_label};
use noduswright::sky;
use noduswright::spec::Design;

const PORCH: &str = include_str!("testdata/porch.toml");

fn porch() -> Design {
    Design::parse(PORCH).unwrap()
}

/// The declination and hour angle of the sun that throws the shadow on a
/// point of the face.
fn sun_for(d: &Design, p: Vec2) -> (f64, f64) {
    let dial = d.dial();
    let towards = dial.nodus() - dial.plane.from_face(p, 0.0);
    sky::equatorial(dial.latitude, towards)
}

#[test]
fn labels() {
    assert_eq!(hour_label(6.0), "6");
    assert_eq!(hour_label(13.0), "13");
    assert_eq!(hour_label(13.5), "13:30");
    assert_eq!(hour_label(9.25), "09:15");
}

#[test]
fn every_hour_line_point_is_at_its_hour() {
    let d = porch();
    let plan = layout::lay_out(&d);
    assert_eq!(plan.hours.len(), 13);
    let mut drawn = 0;
    for h in &plan.hours {
        for seg in &h.pieces {
            for p in [seg.a, seg.b, seg.midpoint()] {
                assert!(plan.face.contains(p), "{} at {p:?}", h.label);
                let (dec, ha) = sun_for(&d, p);
                close(&h.label, ha, 15.0 * (h.time - 12.0), 1e-6);
                assert!(dec.abs() <= d.obliquity() + 1e-6, "{} dec {dec}", h.label);
            }
            drawn += 1;
        }
    }
    assert_eq!(drawn, 9);
}

#[test]
fn the_porch_misses_the_early_morning() {
    let plan = layout::lay_out(&porch());
    let missing: Vec<&str> = plan
        .hours
        .iter()
        .filter(|h| h.pieces.is_empty())
        .map(|h| h.label.as_str())
        .collect();
    assert_eq!(missing, ["6", "7", "8", "18"]);
}

#[test]
fn noon_is_vertical_under_the_centre() {
    let d = porch();
    let plan = layout::lay_out(&d);
    let noon = plan.hours.iter().find(|h| h.label == "12").unwrap();
    let c = d.dial().centre().unwrap();
    // the centre is above the top of the face, so it is not reported
    assert!(c.y > 450.0);
    assert!(plan.centre.is_none());
    let seg = noon.pieces[0];
    close("vertical", seg.a.x, seg.b.x, 1e-9);
    close("under the centre", seg.a.x, c.x, 1e-9);
}

#[test]
fn curves_follow_their_declination() {
    let d = porch();
    let plan = layout::lay_out(&d);
    assert_eq!(plan.curves.len(), 3);
    for c in &plan.curves {
        assert_eq!(c.pieces.len(), 1, "{}", c.label);
        let piece = &c.pieces[0];
        for (k, p) in piece.iter().enumerate() {
            assert!(plan.face.contains(*p));
            // the ends cut by the face lie on a chord between two samples,
            // within the drawing tolerance of the true curve; the rest are
            // on it
            let end = k == 0 || k == piece.len() - 1;
            let tol = if end { 5e-3 } else { 1e-6 };
            close(&c.label, sun_for(&d, *p).0, c.declination, tol);
        }
    }
}

#[test]
fn style_lines_start_at_the_centre() {
    let text = PORCH
        .replace(
            "[[lines]]\nkind = \"hours\"",
            "[[lines]]\nkind = \"hours\"\nextent = \"style\"",
        )
        .replace("foot = [300, 380]", "foot = [300, 200]");
    let d = Design::parse(&text).unwrap();
    let plan = layout::lay_out(&d);
    let c = plan.centre.expect("the centre is on the face now");
    for h in &plan.hours {
        for seg in &h.pieces {
            assert!(seg.a.close_to(c, 1e-6), "{} starts at {:?}", h.label, seg.a);
            // and runs to the edge of the face
            let b = seg.b;
            let on_edge = b.x.abs() < 1e-6 || (b.x - 600.0).abs() < 1e-6 || b.y.abs() < 1e-6;
            assert!(on_edge, "{} ends at {b:?}", h.label);
        }
    }
    let six = plan.hours.iter().find(|h| h.label == "6").unwrap();
    assert!(
        six.pieces.is_empty(),
        "the sun never shines on the wall at six"
    );
}

#[test]
fn horizontal_dial_on_a_round_face() {
    let d = Design::parse(
        r#"
        [place]
        latitude = 40
        [plane]
        tilt = 0
        [gnomon]
        foot = [0, 0]
        height = 30
        [face]
        shape = "circle"
        centre = [0, 0]
        radius = 150
        [[lines]]
        kind = "hours"
        from = "04:00"
        to = "20:00"
        [[lines]]
        kind = "declinations"
        set = "zodiac"
        "#,
    )
    .unwrap();
    let plan = layout::lay_out(&d);
    // the hour lines between the solstices run from the winter end to the
    // summer end, so read their direction from the centre
    let centre = plan.centre.expect("the centre is inside the circle");
    let from_centre = |label: &str| {
        let h = plan.hours.iter().find(|h| h.label == label).unwrap();
        (h.pieces[0].midpoint() - centre).heading()
    };
    // the noon line runs north
    close("noon heading", from_centre("12"), 90.0, 1e-9);
    // three hours after noon the line is at atan(sin 40 tan 45) east of north
    let want = angle::atan(angle::sin(40.0) * angle::tan(45.0));
    close("15 h", 90.0 - from_centre("15"), want, 1e-6);
    close("9 h", from_centre("9") - 90.0, want, 1e-6);
    // the zodiac gives seven lines; the summer ones stay inside the circle
    // while the winter ones run off it
    assert_eq!(plan.curves.len(), 7);
    for c in &plan.curves {
        for p in c.pieces.iter().flatten() {
            assert!(p.len() <= 150.0 + 1e-6);
        }
    }
}

const GARDEN: &str = include_str!("testdata/garden.toml");

#[test]
fn mean_time_lines_on_the_garden_dial() {
    let d = Design::parse(GARDEN).unwrap();
    let plan = layout::lay_out(&d);
    assert_eq!(plan.mean.len(), 3);
    let labels: Vec<&str> = plan.mean.iter().map(|m| m.label.as_str()).collect();
    assert_eq!(labels, ["12", "13", "12"]);
    // noon by the clock in Bristol is the whole figure on the face
    assert_eq!(plan.mean[0].pieces.len(), 1);
    assert_eq!(plan.mean[0].pieces[0].len(), 366);
    // the winter loop of one o'clock runs off the top of the face
    assert_eq!(plan.mean[1].pieces.len(), 2);
    for m in &plan.mean {
        for p in m.pieces.iter().flatten() {
            assert!(plan.face.contains(*p));
        }
    }
    // the half year of local noon has half the days
    let days = plan.mean[2].pieces[0].len();
    assert!((180..=186).contains(&days), "{days}");
}

#[test]
fn clock_noon_lies_west_of_the_sun_in_bristol() {
    let plan = layout::lay_out(&Design::parse(GARDEN).unwrap());
    let apparent_noon_x = plan.hours.iter().find(|h| h.label == "12").unwrap().pieces[0]
        .a
        .x;
    let zone = &plan.mean[0].pieces[0];
    let mean_x = zone.iter().map(|p| p.x).sum::<f64>() / zone.len() as f64;
    assert!(mean_x < apparent_noon_x - 1.0, "{mean_x}");
    let local = &plan.mean[2].pieces[0];
    assert!(local.iter().any(|p| p.x > apparent_noon_x));
}

const ITALIAN: &str = include_str!("testdata/italian.toml");

#[test]
fn italian_hours_mirror_babylonian_on_a_south_wall() {
    use noduswright::counted::Count;
    let plan = layout::lay_out(&Design::parse(ITALIAN).unwrap());
    let find = |count: Count, hour: u32| {
        plan.counted
            .iter()
            .find(|c| c.count == count && c.hour == hour)
            .unwrap()
    };
    for i in 15..=23 {
        let it = &find(Count::Italian, i).pieces[0];
        let ba = &find(Count::Babylonian, 24 - i).pieces[0];
        assert_eq!(it.len(), ba.len(), "italian {i}");
        // the two run in step through the declinations, mirrored about the
        // noon line under the foot
        for (p, q) in it.iter().zip(ba) {
            close("mirror x", p.x - 500.0, 500.0 - q.x, 1e-6);
            close("same y", p.y, q.y, 1e-6);
        }
    }
    assert!(find(Count::Babylonian, 11).pieces.is_empty());
    // the sixth temporary hour is the noon line
    for p in &find(Count::Temporary, 6).pieces[0] {
        close("noon", p.x, 500.0, 1e-6);
    }
}

#[test]
fn numerals_are_carried_on_the_marks() {
    let text = format!("{PORCH}\n[numerals]\nstyle = \"roman\"\n");
    let plan = layout::lay_out(&Design::parse(&text).unwrap());
    let figures: Vec<Option<&str>> = plan.hours.iter().map(|h| h.numeral.as_deref()).collect();
    assert_eq!(figures[0], Some("VI"));
    assert_eq!(figures[7], Some("XIII"));
    assert_eq!(plan.hours[7].label, "13");
}

const SKY: &str = include_str!("testdata/sky.toml");

#[test]
fn sky_lines_on_a_level_dial() {
    use noduswright::skylines::{self, SkyLine};
    let d = Design::parse(SKY).unwrap();
    let plan = layout::lay_out(&d);
    let labels: Vec<&str> = plan.sky.iter().map(|s| s.label.as_str()).collect();
    assert_eq!(
        labels,
        [
            "altitude 20°",
            "altitude 30°",
            "altitude 45°",
            "altitude 60°",
            "azimuth 135°",
            "azimuth 180°",
            "azimuth 225°",
            "horizon"
        ]
    );
    let dial = d.dial();
    for s in &plan.sky {
        for p in s.pieces.iter().flatten() {
            assert!(plan.face.contains(*p));
            match s.line {
                SkyLine::Altitude(a) => close(&s.label, skylines::altitude_at(&dial, *p), a, 1e-3),
                SkyLine::Azimuth(a) => close(&s.label, skylines::azimuth_at(&dial, *p), a, 1e-6),
                SkyLine::Horizon => unreachable!("a level dial's horizon is at infinity"),
            }
        }
    }
    assert!(plan.sky[7].pieces.is_empty());
}

#[test]
fn corrected_hour_lines_keep_zone_time() {
    // Bristol is 2.58 degrees west of Greenwich, so at noon by the clock
    // the sun is still 2.58 degrees short of the meridian
    let text = GARDEN.replace(
        "from = \"11:00\"\nto = \"13:00\"",
        "from = \"11:00\"\nto = \"13:00\"\ncorrection = true",
    );
    let d = Design::parse(&text).unwrap();
    let plan = layout::lay_out(&d);
    for h in &plan.hours {
        let seg = h.pieces[0];
        let (_, ha) = sun_for(&d, seg.midpoint());
        close(&h.label, ha, 15.0 * (h.time - 12.0) - 2.5833, 1e-6);
    }
    // the noon line leans away from the meridian
    let noon = &plan.hours.iter().find(|h| h.label == "12").unwrap().pieces[0];
    assert!((noon.a.x - noon.b.x).abs() > 1.0);
}

#[test]
fn month_lines_on_the_porch() {
    let text = PORCH.replace("set = \"solstices\"", "set = \"months\"");
    let d = Design::parse(&text).unwrap();
    let plan = layout::lay_out(&d);
    assert_eq!(plan.curves.len(), 12);
    for c in &plan.curves {
        assert_eq!(c.pieces.len(), 1, "{} reaches the face", c.label);
    }
    // the first of January and of December are a degree apart in
    // declination, so their lines run close together all day
    let jan = &plan.curves[0];
    let dec = &plan.curves[11];
    close(
        "a degree apart",
        jan.declination - dec.declination,
        -1.08,
        0.02,
    );
    let noon_y = |c: &noduswright::layout::Curve| {
        c.pieces[0]
            .iter()
            .min_by(|a, b| (a.x - 255.1).abs().total_cmp(&(b.x - 255.1).abs()))
            .unwrap()
            .y
    };
    assert!((noon_y(jan) - noon_y(dec)).abs() < 5.0);
}

#[test]
fn the_substyle_runs_through_the_foot_across_the_face() {
    let d = porch();
    let plan = layout::lay_out(&d);
    assert_eq!(plan.substyle.len(), 1);
    let s = plan.substyle[0];
    // through the foot, along the substyle, from edge to edge
    close(
        "through the foot",
        (s.b - s.a).cross(plan.foot - s.a) / s.len(),
        0.0,
        1e-9,
    );
    close(
        "along",
        noduswright::angle::signed(s.heading() - d.dial().polar().substyle + 180.0).abs(),
        180.0,
        1e-9,
    );
    for p in [s.a, s.b] {
        let on_edge = p.x.abs() < 1e-9
            || (p.x - 600.0).abs() < 1e-9
            || p.y.abs() < 1e-9
            || (p.y - 450.0).abs() < 1e-9;
        assert!(on_edge, "{p:?}");
    }
}

#[test]
fn marks_carry_the_hour_angle_they_are_drawn_for() {
    let plan = layout::lay_out(&porch());
    for h in &plan.hours {
        close(&h.label, h.hour_angle, 15.0 * (h.time - 12.0), 1e-12);
    }
}
