mod common;

use common::close;
use noduswright::angle;
use noduswright::curves::{self, Polyline};
use noduswright::dial::{Dial, Gnomon};
use noduswright::geom::Vec2;
use noduswright::plane::Plane;
use noduswright::sky;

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

/// The declination of the sun that throws the shadow onto a point.
fn declination_of(d: &Dial, p: Vec2) -> f64 {
    let towards_sun = d.nodus() - d.plane.from_face(p, 0.0);
    sky::equatorial(d.latitude, towards_sun).0
}

#[test]
fn every_point_belongs_to_its_declination() {
    let d = dial(52.0, Plane::vertical(200.0));
    for dec in [-23.44, -11.47, 11.47, 23.44] {
        let pieces = curves::declination_line(&d, dec, 2.0, 0.0, 2000.0);
        assert!(!pieces.is_empty(), "{dec}");
        for p in pieces.iter().flatten() {
            close("declination", declination_of(&d, *p), dec, 1e-6);
            assert!(p.len() <= 2000.0 + 1e-6);
        }
    }
}

#[test]
fn equinox_line_is_straight() {
    let d = dial(45.0, Plane::new(160.0, 70.0).unwrap());
    let pieces = curves::declination_line(&d, 0.0, 3.0, 0.0, 3000.0);
    assert_eq!(pieces.len(), 1);
    let line: &Polyline = &pieces[0];
    let (a, b) = (line[0], line[line.len() - 1]);
    for p in line {
        close(
            "on the line",
            (b - a).cross(*p - a) / (b - a).len(),
            0.0,
            1e-6,
        );
    }
}

#[test]
fn summer_line_on_a_south_wall_is_cut_where_the_sun_grazes() {
    // at 52 north with the sun at 23.44 the south wall is lit while
    // cos H > tan(dec) / tan(lat), within 70.6 degrees of noon
    let d = dial(52.0, Plane::vertical(180.0));
    let pieces = curves::declination_line(&d, 23.44, 1.0, 0.0, 1500.0);
    assert_eq!(pieces.len(), 1);
    let line = &pieces[0];
    close("first end at the reach", line[0].len(), 1500.0, 1e-3);
    close(
        "last end at the reach",
        line[line.len() - 1].len(),
        1500.0,
        1e-3,
    );
    // the curve is the same either side of noon
    close("symmetric", line[0].x + line[line.len() - 1].x, 0.0, 1e-3);
    let limit = angle::acos(angle::tan(23.44) / angle::tan(52.0));
    close("limit", limit, 70.2, 0.01);
    let towards_sun = d.nodus() - d.plane.from_face(line[0], 0.0);
    let (_, first) = sky::equatorial(52.0, towards_sun);
    // the reach stops the curve short of the grazing limit
    assert!(first > -limit, "first hour angle {first}");
    // with a reach far enough away it runs right up to it
    let far = curves::declination_line(&d, 23.44, 1.0, 0.0, 1e7);
    let towards_sun = d.nodus() - d.plane.from_face(far[0][0], 0.0);
    close(
        "grazing",
        sky::equatorial(52.0, towards_sun).1,
        -limit,
        0.01,
    );
}

#[test]
fn horizon_ends_are_exact() {
    let d = dial(52.0, Plane::horizontal());
    let pieces = curves::declination_line(&d, 15.0, 5.0, 0.0, 1e9);
    let line = &pieces[0];
    // sunrise at the geometric horizon throws an infinitely long shadow;
    // with no reach to stop it the bisection walks out a very long way
    assert!(line[0].len() > 1e5);
    let pieces = curves::declination_line(&d, 15.0, 5.0, 0.0, 800.0);
    close("cut at the reach", pieces[0][0].len(), 800.0, 1e-3);
}

#[test]
fn midnight_sun_draws_one_closed_curve() {
    let d = dial(75.0, Plane::horizontal());
    let pieces = curves::declination_line(&d, 20.0, 5.0, 0.0, 5000.0);
    assert_eq!(pieces.len(), 1);
    let line = &pieces[0];
    // it runs right round, from midnight back to midnight
    assert!(line[0].close_to(line[line.len() - 1], 1e-6));
    assert!(line.len() > 70);
}

#[test]
fn polar_night_draws_nothing() {
    let d = dial(70.0, Plane::horizontal());
    assert!(curves::declination_line(&d, -23.0, 2.0, 0.0, 1000.0).is_empty());
}

#[test]
fn east_wall_gets_the_morning_only() {
    let d = dial(52.0, Plane::vertical(90.0));
    let pieces = curves::declination_line(&d, -20.0, 1.0, 0.0, 3000.0);
    assert_eq!(pieces.len(), 1);
    for p in &pieces[0] {
        let towards_sun = d.nodus() - d.plane.from_face(*p, 0.0);
        let (_, h) = sky::equatorial(52.0, towards_sun);
        assert!(h < 1e-6, "lit at hour angle {h}");
    }
}

#[test]
fn trace_finds_the_edges() {
    let f = |x: f64| (x.abs() < 1.0).then(|| Vec2::new(x, 0.0));
    let pieces = curves::trace(f, -3.0, 3.0, 0.5);
    assert_eq!(pieces.len(), 1);
    close("start", pieces[0][0].x, -1.0, 1e-6);
    close("end", pieces[0].last().unwrap().x, 1.0, 1e-6);
    let two = curves::trace(
        |x: f64| (x.abs() > 1.0).then(|| Vec2::new(x, 0.0)),
        -3.0,
        3.0,
        0.5,
    );
    assert_eq!(two.len(), 2);
    assert!(curves::trace(|_| None, 0.0, 1.0, 0.1).is_empty());
}

#[test]
fn named_lines() {
    let s = curves::solstices(23.44, 52.0);
    assert_eq!(s.len(), 3);
    assert_eq!(s[0].label, "summer solstice");
    close("winter", s[2].declination, -23.44, 1e-12);
    let z = curves::zodiac(23.44);
    let labels: Vec<&str> = z.iter().map(|n| n.label.as_str()).collect();
    assert_eq!(
        labels,
        [
            "Cancer",
            "Gemini and Leo",
            "Taurus and Virgo",
            "Aries and Libra",
            "Pisces and Scorpio",
            "Aquarius and Sagittarius",
            "Capricorn"
        ]
    );
    close("leo", z[1].declination, 20.15, 0.01);
    close("aries", z[3].declination, 0.0, 1e-9);
    close("capricorn", z[6].declination, -23.44, 1e-9);
}

#[test]
fn fine_tracing_follows_the_bends() {
    let d = dial(52.0, Plane::vertical(200.0));
    let coarse = curves::declination_line(&d, 23.44, 10.0, 0.0, 2000.0);
    let fine = curves::declination_line(&d, 23.44, 10.0, 0.05, 2000.0);
    assert!(fine[0].len() > coarse[0].len());
    // between any two neighbouring points the true curve stays within the
    // tolerance of the chord
    for w in fine[0].windows(2) {
        let (a, b) = (w[0], w[1]);
        let mid_sun = |p: Vec2| {
            let towards = d.nodus() - d.plane.from_face(p, 0.0);
            sky::equatorial(52.0, towards).1
        };
        let hm = 0.5 * (mid_sun(a) + mid_sun(b));
        let pm = d.shadow_at(23.44, hm).unwrap();
        let off = ((b - a).cross(pm - a) / (b - a).len()).abs();
        assert!(off <= 0.05 + 1e-9, "strays {off}");
    }
}

#[test]
fn fine_tracing_leaves_straight_lines_alone() {
    let d = dial(45.0, Plane::new(160.0, 70.0).unwrap());
    let coarse = curves::declination_line(&d, 0.0, 15.0, 0.0, 3000.0);
    let fine = curves::declination_line(&d, 0.0, 15.0, 0.01, 3000.0);
    assert_eq!(coarse, fine);
}

#[test]
fn fine_tracing_bridges_a_gap_inside_a_step() {
    // a function with a hole smaller than the step: refinement must not
    // walk into the hole
    let f = |x: f64| (!(0.4..0.6).contains(&x)).then(|| Vec2::new(x, x * x));
    let pieces = curves::trace_fine(f, 0.0, 2.0, 1.0, 1e-3);
    assert_eq!(pieces.len(), 1);
    assert!(pieces[0].iter().all(|p| !(0.4..0.6).contains(&p.x)));
}

#[test]
fn southern_summer_is_in_december() {
    let s = curves::solstices(23.44, -33.9);
    assert_eq!(s[0].label, "summer solstice");
    close("summer", s[0].declination, -23.44, 1e-12);
    close("winter", s[2].declination, 23.44, 1e-12);
}
