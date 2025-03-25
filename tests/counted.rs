mod common;

use common::close;
use noduswright::counted::{self, Count};
use noduswright::curves::Polyline;
use noduswright::dial::{Dial, Gnomon};
use noduswright::geom::Vec2;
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

/// The largest distance of any point from the chord of the line.
fn bow(line: &Polyline) -> f64 {
    let (a, b) = (line[0], line[line.len() - 1]);
    let d = b - a;
    line.iter()
        .map(|p| (d.cross(*p - a) / d.len()).abs())
        .fold(0.0, f64::max)
}

#[test]
fn names() {
    assert_eq!(Count::Italian.name(), "italian");
    assert_eq!(Count::Babylonian.name(), "babylonian");
    assert_eq!(Count::Temporary.name(), "temporary");
}

#[test]
fn equinox_hours() {
    // at the equinox the sun sets at six, so the eighteenth italian hour and
    // the sixth babylonian hour both fall at noon
    close(
        "italian 18",
        counted::hour_angle(Count::Italian, 45.0, 0.0, 18.0).unwrap(),
        0.0,
        1e-9,
    );
    close(
        "babylonian 6",
        counted::hour_angle(Count::Babylonian, 45.0, 0.0, 6.0).unwrap(),
        0.0,
        1e-9,
    );
    close(
        "italian 21",
        counted::hour_angle(Count::Italian, 45.0, 0.0, 21.0).unwrap(),
        45.0,
        1e-9,
    );
    close(
        "babylonian 1",
        counted::hour_angle(Count::Babylonian, 45.0, 0.0, 1.0).unwrap(),
        -75.0,
        1e-9,
    );
}

#[test]
fn long_days_move_the_hours() {
    // at midsummer at 52 north the sun sets late, so noon comes fewer
    // italian hours after the last sunset
    let set = noduswright::sky::geometric_sunset(52.0, EPS).unwrap();
    let italian_noon = 24.0 - set / 15.0;
    close(
        "noon",
        counted::hour_angle(Count::Italian, 52.0, EPS, italian_noon).unwrap(),
        0.0,
        1e-9,
    );
    assert!(italian_noon < 16.5);
}

#[test]
fn no_count_without_a_sunset() {
    assert!(counted::hour_angle(Count::Italian, 75.0, 20.0, 12.0).is_none());
    assert!(counted::hour_angle(Count::Babylonian, 75.0, -20.0, 3.0).is_none());
}

#[test]
fn the_lines_are_straight() {
    for (lat, facing, tilt) in [(52.0, 180.0, 0.0), (45.0, 200.0, 90.0), (40.0, 140.0, 65.0)] {
        let d = dial(lat, Plane::new(facing, tilt).unwrap());
        for (count, hours) in [
            (Count::Italian, 16.0),
            (Count::Italian, 19.0),
            (Count::Babylonian, 4.0),
            (Count::Babylonian, 7.0),
        ] {
            let pieces = counted::counted_line(&d, count, hours, -EPS, EPS, 2000.0);
            assert_eq!(pieces.len(), 1, "{lat} {facing} {tilt} {count:?} {hours}");
            let line = &pieces[0];
            assert!(line.len() > 50);
            assert!(bow(line) < 1e-6, "{count:?} {hours} bows by {}", bow(line));
        }
    }
}

#[test]
fn the_equinox_point_is_where_the_sun_says() {
    let d = dial(52.0, Plane::horizontal());
    let line = &counted::counted_line(&d, Count::Italian, 20.0, -EPS, EPS, 2000.0)[0];
    // the line passes through the shadow of two in the afternoon on the
    // equinox, when twenty hours have passed since six the evening before
    let at_equinox = d.shadow_at(0.0, 30.0).unwrap();
    let (a, b) = (line[0], line[line.len() - 1]);
    let off = (b - a).cross(at_equinox - a) / (b - a).len();
    close("on the line", off, 0.0, 1e-6);
}

#[test]
fn babylonian_and_italian_hours_cross_on_the_noon_line_at_the_equinox() {
    let d = dial(45.0, Plane::vertical(180.0));
    let it = &counted::counted_line(&d, Count::Italian, 18.0, -EPS, EPS, 2000.0)[0];
    let ba = &counted::counted_line(&d, Count::Babylonian, 6.0, -EPS, EPS, 2000.0)[0];
    let noon = d.shadow_at(0.0, 0.0).unwrap();
    for line in [it, ba] {
        let (a, b) = (line[0], line[line.len() - 1]);
        close(
            "through noon",
            (b - a).cross(noon - a) / (b - a).len(),
            0.0,
            1e-6,
        );
    }
}

#[test]
fn temporary_hours_split_the_daylight() {
    // at the equinox they are ordinary hours from six in the morning
    for k in 0..=12 {
        close(
            "equinox",
            counted::hour_angle(Count::Temporary, 52.0, 0.0, k as f64).unwrap(),
            -90.0 + 15.0 * k as f64,
            1e-9,
        );
    }
    // the sixth always ends at noon
    for dec in [-23.0, -10.0, 15.0, 23.0] {
        close(
            "sixth",
            counted::hour_angle(Count::Temporary, 52.0, dec, 6.0).unwrap(),
            0.0,
            1e-9,
        );
    }
    // summer hours are long: the first ends more than an hour after sunrise
    let set = noduswright::sky::geometric_sunset(52.0, 23.0).unwrap();
    let first = counted::hour_angle(Count::Temporary, 52.0, 23.0, 1.0).unwrap();
    assert!(first + set > 15.0);
}

#[test]
fn temporary_hour_lines_are_nearly_straight() {
    let d = dial(52.0, Plane::vertical(180.0));
    let line = &counted::counted_line(&d, Count::Temporary, 3.0, -EPS, EPS, 2000.0)[0];
    let len = line[0].dist(line[line.len() - 1]);
    let b = bow(line);
    // not straight, but within a few hundredths of the length
    assert!(b > 1e-3, "bow {b}");
    assert!(b < 0.02 * len, "bow {b} on a line {len} long");
    // and the sixth lies along the noon line
    let noon = &counted::counted_line(&d, Count::Temporary, 6.0, -EPS, EPS, 2000.0)[0];
    for p in noon {
        close("on the noon line", p.x, 0.0, 1e-6);
    }
}
