mod common;

use common::close;
use noduswright::angle;
use noduswright::dial::{Dial, Gnomon};
use noduswright::geom::{Vec2, Vec3};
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

#[test]
fn horizontal_shadow_at_equinox_noon() {
    let d = dial(52.0, Plane::horizontal());
    let s = d.shadow_at(0.0, 0.0).unwrap();
    close("east", s.x, 0.0, 1e-9);
    close("north", s.y, 100.0 / angle::tan(38.0), 1e-9);
}

#[test]
fn horizontal_shadow_length_follows_altitude() {
    let d = dial(52.0, Plane::horizontal());
    for (dec, h) in [(20.0, -60.0), (-10.0, 30.0), (23.4, 95.0)] {
        let sun = sky::direction(52.0, dec, h);
        let s = d.shadow(sun).unwrap();
        close(
            "length",
            s.len(),
            100.0 / angle::tan(sky::altitude(sun)),
            1e-9,
        );
        // the shadow points away from the sun
        let away = sky::azimuth(sun) + 180.0;
        close(
            "bearing",
            angle::difference(90.0 - s.heading(), away),
            0.0,
            1e-9,
        );
    }
}

#[test]
fn wall_shadow_drops_below_the_nodus() {
    let d = dial(52.0, Plane::vertical(180.0));
    let s = d.shadow_at(0.0, 0.0).unwrap();
    close("across", s.x, 0.0, 1e-9);
    close("drop", s.y, -100.0 * angle::tan(38.0), 1e-9);
    // in the afternoon the sun is south west and the shadow swings east,
    // to the right of someone facing the wall
    assert!(d.shadow_at(0.0, 30.0).unwrap().x > 0.0);
    assert!(d.shadow_at(0.0, -30.0).unwrap().x < 0.0);
}

#[test]
fn no_shadow_behind_the_face_or_after_dark() {
    let d = dial(52.0, Plane::vertical(180.0));
    // the summer sun at six in the morning is north of east, behind the wall
    assert!(d.shadow_at(20.0, -90.0).is_none());
    assert!(!d.lit(sky::direction(52.0, 20.0, -90.0)));
    // the winter sun at six is below the horizon
    assert!(d.shadow_at(-20.0, -90.0).is_none());
    // without the horizon the point still exists in front of the face
    assert!(d.project(sky::direction(52.0, -20.0, -80.0)).is_some());
    assert!(d.lit(sky::direction(52.0, 0.0, 10.0)));
}

#[test]
fn the_foot_moves_the_shadow_with_it() {
    let mut d = dial(52.0, Plane::vertical(200.0));
    let a = d.shadow_at(10.0, 15.0).unwrap();
    d.gnomon.foot = Vec2::new(30.0, -12.0);
    let b = d.shadow_at(10.0, 15.0).unwrap();
    assert!((b - a).close_to(Vec2::new(30.0, -12.0), 1e-9));
}

#[test]
fn horizontal_dial_centre_is_south_of_the_foot() {
    let d = dial(52.0, Plane::horizontal());
    let c = d.centre().unwrap();
    close("east", c.x, 0.0, 1e-9);
    close("south", c.y, -100.0 / angle::tan(52.0), 1e-9);
    close(
        "style",
        d.style_length().unwrap(),
        100.0 / angle::sin(52.0),
        1e-9,
    );
}

#[test]
fn shadows_of_one_hour_line_up_through_the_centre() {
    let d = dial(48.5, Plane::new(225.0, 70.0).unwrap());
    let c = d.centre().unwrap();
    let pts: Vec<Vec2> = [-20.0, -5.0, 10.0, 23.0]
        .iter()
        .filter_map(|&dec| d.shadow_at(dec, 30.0))
        .collect();
    assert_eq!(pts.len(), 4);
    for p in &pts[1..] {
        close("collinear", (pts[0] - c).cross(*p - c), 0.0, 1e-6);
    }
}

#[test]
fn polar_dial_has_no_centre() {
    let d = dial(52.0, Plane::new(180.0, 52.0).unwrap());
    assert!(d.centre().is_none());
    assert!(d.style_length().is_none());
    close("height", d.polar().style_height, 0.0, 1e-9);
}

#[test]
fn nodus_sits_off_the_face() {
    let d = dial(52.0, Plane::new(160.0, 80.0).unwrap());
    let n = d.nodus();
    close("height", n.dot(d.plane.normal()), 100.0, 1e-9);
    assert!(d.project(Vec3::new(0.0, 0.0, 0.0)).is_none());
}
