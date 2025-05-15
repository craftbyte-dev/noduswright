mod common;

use common::close;
use noduswright::angle;
use noduswright::curves::Polyline;
use noduswright::dial::{Dial, Gnomon};
use noduswright::geom::Vec2;
use noduswright::plane::Plane;
use noduswright::sky;
use noduswright::skylines::{self, SkyLine};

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

fn bow(line: &Polyline) -> f64 {
    let (a, b) = (line[0], line[line.len() - 1]);
    line.iter()
        .map(|p| ((b - a).cross(*p - a) / (b - a).len()).abs())
        .fold(0.0, f64::max)
}

#[test]
fn labels() {
    assert_eq!(SkyLine::Horizon.label(), "horizon");
    assert_eq!(SkyLine::Altitude(30.0).label(), "altitude 30°");
    assert_eq!(SkyLine::Azimuth(225.0).label(), "azimuth 225°");
}

#[test]
fn almucantars_on_a_level_dial_are_circles_round_the_foot() {
    let d = dial(52.0, Plane::horizontal());
    for a in [15.0, 30.0, 45.0, 60.0] {
        let pieces = skylines::sky_line(&d, SkyLine::Altitude(a), EPS, 0.01, 5000.0);
        assert!(!pieces.is_empty(), "{a}");
        for p in pieces.iter().flatten() {
            close(&format!("{a}"), p.len(), 100.0 / angle::tan(a), 1e-3);
            close("altitude", skylines::altitude_at(&d, *p), a, 1e-6);
        }
    }
    // the noon sun never climbs to 70 at 52 north
    assert!(skylines::sky_line(&d, SkyLine::Altitude(70.0), EPS, 0.01, 5000.0).is_empty());
}

#[test]
fn azimuth_lines_are_straight_and_on_their_bearing() {
    let d = dial(52.0, Plane::vertical(200.0));
    for az in [120.0, 160.0, 200.0, 240.0] {
        let pieces = skylines::sky_line(&d, SkyLine::Azimuth(az), EPS, 0.01, 3000.0);
        assert_eq!(pieces.len(), 1, "{az}");
        assert!(bow(&pieces[0]) < 1e-6);
        for p in &pieces[0] {
            close("bearing", skylines::azimuth_at(&d, *p), az, 1e-6);
        }
    }
}

#[test]
fn the_horizon_line_is_level_with_the_nodus_on_a_wall() {
    let d = dial(52.0, Plane::vertical(180.0));
    let pieces = skylines::sky_line(&d, SkyLine::Horizon, EPS, 0.01, 3000.0);
    // the horizon sun is in front of a south wall only at the winter
    // sunrises and sunsets, between east and 130 and between 230 and west,
    // so the line comes in two pieces either side of the foot
    assert_eq!(pieces.len(), 2);
    for p in pieces.iter().flatten() {
        close("level", p.y, 0.0, 1e-3);
    }
    let sides: Vec<f64> = pieces.iter().map(|p| p[0].x.signum()).collect();
    assert_eq!(sides[0], -sides[1]);
}

#[test]
fn sky_lines_stay_where_the_sun_goes() {
    let d = dial(52.0, Plane::horizontal());
    let pieces = skylines::sky_line(&d, SkyLine::Altitude(20.0), EPS, 0.01, 5000.0);
    for p in pieces.iter().flatten() {
        let (dec, _) = sky::equatorial(52.0, d.nodus() - d.plane.from_face(*p, 0.0));
        assert!(dec.abs() <= EPS + 1e-6);
    }
    // at 20 degrees the sun is never due north at 52 north
    for p in pieces.iter().flatten() {
        assert!(angle::difference(skylines::azimuth_at(&d, *p), 0.0) > 30.0);
    }
}

#[test]
fn bearings_the_sun_reaches() {
    assert!(skylines::bearing_reached(52.0, 180.0, EPS));
    assert!(skylines::bearing_reached(52.0, 60.0, EPS));
    assert!(!skylines::bearing_reached(52.0, 0.0, EPS));
    assert!(!skylines::bearing_reached(52.0, 40.0, EPS));
}
