mod common;

use common::close;
use noduswright::angle;
use noduswright::dial::{Dial, Gnomon};
use noduswright::geom::Vec2;
use noduswright::hours::{self, Segment};
use noduswright::plane::Plane;

const EPS: f64 = 23.44;

fn dial(lat: f64, plane: Plane) -> Dial {
    Dial::new(
        lat,
        plane,
        Gnomon {
            foot: Vec2::new(0.0, 0.0),
            height: 100.0,
        },
    )
}

/// The angle of a style line from its start, the centre, against a heading.
fn angle_from(seg: &Segment, heading: f64) -> f64 {
    angle::signed(seg.heading() - heading)
}

#[test]
fn horizontal_dial_hour_angles() {
    let d = dial(52.0, Plane::horizontal());
    for h in [-75.0, -45.0, -15.0, 15.0, 30.0, 60.0, 75.0] {
        let seg = hours::style_line(&d, h, -EPS, EPS, 1000.0).unwrap();
        assert!(seg.a.close_to(d.centre().unwrap(), 1e-6));
        // tan(angle from the noon line) = sin(lat) tan(H), afternoon to the east
        let want = -angle::atan(angle::sin(52.0) * angle::tan(h));
        close("angle", angle_from(&seg, 90.0), want, 1e-6);
    }
}

#[test]
fn south_wall_hour_angles() {
    let d = dial(52.0, Plane::vertical(180.0));
    for h in [-75.0, -30.0, 0.0, 45.0, 75.0] {
        let seg = hours::style_line(&d, h, -EPS, EPS, 1000.0).unwrap();
        // tan(angle from the vertical) = cos(lat) tan(H), afternoon to the right
        let want = angle::atan(angle::cos(52.0) * angle::tan(h));
        close("angle", angle_from(&seg, -90.0), want, 1e-6);
    }
}

#[test]
fn every_plane_follows_the_general_formula() {
    // the angle of an hour line from the substyle is atan(sin SH tan(H - DL))
    for (lat, facing, tilt) in [
        (52.0, 210.0, 90.0),
        (40.0, 150.0, 60.0),
        (35.0, 250.0, 110.0),
        (-30.0, 20.0, 80.0),
        (60.0, 180.0, 20.0),
    ] {
        let d = dial(lat, Plane::new(facing, tilt).unwrap());
        let pol = d.polar();
        let mut checked = 0;
        for k in -11..=11 {
            let h = pol.longitude_difference + 7.5 * k as f64;
            let Some(seg) = hours::style_line(&d, h, -EPS, EPS, 5000.0) else {
                continue;
            };
            let got = angle_from(&seg, pol.substyle);
            let want = angle::atan(
                angle::sin(pol.style_height) * angle::tan(h - pol.longitude_difference),
            );
            close(
                &format!("{lat} {facing} {tilt} H {h}"),
                angle::tan(got).abs(),
                angle::tan(want).abs(),
                1e-6,
            );
            checked += 1;
        }
        assert!(checked >= 5, "{lat} {facing} {tilt}: only {checked} lines");
    }
}

#[test]
fn south_wall_is_lit_six_to_six() {
    let d = dial(52.0, Plane::vertical(180.0));
    assert!(hours::hour_line(&d, -90.0, -EPS, EPS, 1000.0).is_none());
    assert!(hours::hour_line(&d, 95.0, -EPS, EPS, 1000.0).is_none());
    assert!(hours::hour_line(&d, -85.0, -EPS, EPS, 1000.0).is_some());
}

#[test]
fn noon_line_between_the_solstices() {
    let d = dial(52.0, Plane::vertical(180.0));
    let line = hours::hour_line(&d, 0.0, -EPS, EPS, 1000.0).unwrap();
    let ys = [line.segment.a.y, line.segment.b.y];
    close("winter end", ys[0], -100.0 * angle::tan(38.0 - EPS), 1e-6);
    close("summer end", ys[1], -100.0 * angle::tan(38.0 + EPS), 1e-6);
    close("x", line.segment.a.x, 0.0, 1e-9);
    close("dec a", line.declinations.0, -EPS, 1e-6);
    close("dec b", line.declinations.1, EPS, 1e-6);
}

#[test]
fn early_hours_need_a_high_sun() {
    // at five in the morning on a horizontal dial at 52 north the sun is up
    // only when its declination passes 11.43
    let d = dial(52.0, Plane::horizontal());
    let (lo, hi) = hours::lit_declinations(&d, -105.0, -EPS, EPS).unwrap();
    close(
        "lo",
        lo,
        angle::atan(-angle::cos(105.0) / angle::tan(52.0)),
        1e-9,
    );
    close("hi", hi, EPS, 1e-9);
    assert!(hours::lit_declinations(&d, -135.0, -EPS, EPS).is_none());
}

#[test]
fn a_grazing_end_is_cut_at_the_reach() {
    // the south wall at 52 north at forty minutes past six in the morning is
    // lit from declination -7.7 up to 12.5, where the sun grazes the wall
    let d = dial(52.0, Plane::vertical(180.0));
    let (lo, hi) = hours::lit_declinations(&d, -80.0, -EPS, EPS).unwrap();
    close("horizon", lo, -7.73, 0.01);
    close("grazing", hi, 12.53, 0.01);
    // at the horizon end the sun is low in the east and the shadow already
    // lies 570 out, so a reach of 400 leaves nothing
    assert!(hours::hour_line(&d, -80.0, -EPS, EPS, 400.0).is_none());
    let line = hours::hour_line(&d, -80.0, -EPS, EPS, 2000.0).unwrap();
    let near = line.segment.a.len().min(line.segment.b.len());
    let far = line.segment.a.len().max(line.segment.b.len());
    close("cut at the reach", far, 2000.0, 1e-6);
    assert!(near > 400.0, "horizon end {near}");
}

#[test]
fn never_lit_hours_have_no_line() {
    let east = dial(52.0, Plane::vertical(90.0));
    assert!(hours::hour_line(&east, 0.0, -EPS, EPS, 1000.0).is_none());
    assert!(hours::style_line(&east, 30.0, -EPS, EPS, 1000.0).is_none());
    assert!(hours::style_line(&east, -45.0, -EPS, EPS, 1000.0).is_some());
}

#[test]
fn polar_dial_lines_are_parallel() {
    let d = dial(52.0, Plane::new(180.0, 52.0).unwrap());
    let a = hours::style_line(&d, -45.0, -EPS, EPS, 1000.0).unwrap();
    let b = hours::style_line(&d, 30.0, -EPS, EPS, 1000.0).unwrap();
    close("parallel", angle::sin(a.heading() - b.heading()), 0.0, 1e-9);
    // the lines stand off the substyle by height times tan H
    close(
        "offset",
        a.midpoint().x.abs(),
        100.0 * angle::tan(45.0),
        1e-6,
    );
}

#[test]
fn time_steps() {
    assert_eq!(
        hours::times(9.0, 10.0, 15.0),
        vec![9.0, 9.25, 9.5, 9.75, 10.0]
    );
    assert_eq!(hours::times(6.0, 18.0, 60.0).len(), 13);
    close("hour angle", hours::hour_angle_of(15.5), 52.5, 1e-12);
    let s = Segment {
        a: Vec2::new(0.0, 0.0),
        b: Vec2::new(0.0, 4.0),
    };
    close("len", s.len(), 4.0, 1e-12);
    close("heading", s.heading(), 90.0, 1e-12);
    assert_eq!(s.midpoint(), Vec2::new(0.0, 2.0));
}
