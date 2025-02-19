mod common;

use common::close;
use noduswright::angle;
use noduswright::geom::{Vec2, Vec3};
use noduswright::plane::{Plane, PlaneError};

#[test]
fn planes_are_checked() {
    assert!(matches!(
        Plane::new(f64::NAN, 90.0),
        Err(PlaneError::Facing(_))
    ));
    assert_eq!(Plane::new(0.0, 181.0), Err(PlaneError::Tilt(181.0)));
    assert_eq!(Plane::new(0.0, -1.0), Err(PlaneError::Tilt(-1.0)));
    assert_eq!(Plane::new(-30.0, 90.0).unwrap().facing, 330.0);
    assert_eq!(
        PlaneError::Tilt(200.0).to_string(),
        "tilt 200 is outside 0 to 180"
    );
    assert_eq!(
        PlaneError::Facing(f64::INFINITY).to_string(),
        "facing inf is not a bearing"
    );
}

#[test]
fn normals_point_out_of_the_face() {
    assert!(Plane::horizontal()
        .normal()
        .close_to(Vec3::new(0.0, 0.0, 1.0), 1e-12));
    assert!(Plane::vertical(180.0)
        .normal()
        .close_to(Vec3::new(0.0, -1.0, 0.0), 1e-12));
    assert!(Plane::vertical(90.0)
        .normal()
        .close_to(Vec3::new(1.0, 0.0, 0.0), 1e-12));
    let ceiling = Plane::new(0.0, 180.0).unwrap();
    assert!(ceiling.normal().close_to(Vec3::new(0.0, 0.0, -1.0), 1e-12));
}

#[test]
fn axes_are_square_and_level() {
    for (facing, tilt) in [
        (180.0, 90.0),
        (213.0, 90.0),
        (95.0, 60.0),
        (310.0, 120.0),
        (180.0, 0.0),
        (0.0, 180.0),
    ] {
        let p = Plane::new(facing, tilt).unwrap();
        let (u, v) = p.axes();
        let n = p.normal();
        close("u unit", u.len(), 1.0, 1e-12);
        close("v unit", v.len(), 1.0, 1e-12);
        close("u.v", u.dot(v), 0.0, 1e-12);
        close("u.n", u.dot(n), 0.0, 1e-12);
        close("v.n", v.dot(n), 0.0, 1e-12);
        close("u level", u.z, 0.0, 1e-12);
        // right handed: u then v then out of the face
        assert!(u.cross(v).close_to(n, 1e-12), "{facing} {tilt}");
    }
}

#[test]
fn a_south_wall_has_east_to_the_right() {
    let (u, v) = Plane::vertical(180.0).axes();
    assert!(u.close_to(Vec3::new(1.0, 0.0, 0.0), 1e-12));
    assert!(v.close_to(Vec3::new(0.0, 0.0, 1.0), 1e-12));
    let (u, v) = Plane::horizontal().axes();
    assert!(u.close_to(Vec3::new(1.0, 0.0, 0.0), 1e-12));
    assert!(v.close_to(Vec3::new(0.0, 1.0, 0.0), 1e-12));
}

#[test]
fn face_coordinates_round_trip() {
    let p = Plane::new(140.0, 75.0).unwrap();
    let q = Vec2::new(12.5, -3.0);
    let world = p.from_face(q, 4.0);
    close("height", world.dot(p.normal()), 4.0, 1e-12);
    assert!(p.to_face(world).close_to(q, 1e-12));
}

#[test]
fn declination_and_reclination() {
    close("ssw", Plane::vertical(202.5).declination(), 22.5, 1e-12);
    close("se", Plane::vertical(135.0).declination(), -45.0, 1e-12);
    close("north", Plane::vertical(0.0).declination(), 180.0, 1e-12);
    close(
        "leaning back",
        Plane::new(180.0, 60.0).unwrap().reclination(),
        30.0,
        1e-12,
    );
    close(
        "leaning out",
        Plane::new(180.0, 110.0).unwrap().reclination(),
        -20.0,
        1e-12,
    );
    assert!(Plane::horizontal().is_level());
    assert!(!Plane::new(180.0, 0.001).unwrap().is_level());
}

#[test]
fn horizontal_dial_style() {
    let pol = Plane::horizontal().polar(52.2);
    close("style height", pol.style_height, 52.2, 1e-9);
    close("substyle points north", pol.substyle, 90.0, 1e-9);
    close("longitude difference", pol.longitude_difference, 0.0, 1e-9);
    assert!(pol.style.z > 0.0);
}

#[test]
fn direct_south_wall_style() {
    let pol = Plane::vertical(180.0).polar(52.2);
    close("style height", pol.style_height, 90.0 - 52.2, 1e-9);
    close("substyle hangs down", pol.substyle, -90.0, 1e-9);
    close("longitude difference", pol.longitude_difference, 0.0, 1e-9);
    // the style points down to the south pole
    assert!(pol.style.z < 0.0 && pol.style.y < 0.0);
}

#[test]
fn declining_wall_follows_the_textbook() {
    // a wall at 52 north declining 30 west
    let (lat, dec) = (52.0, 30.0);
    let pol = Plane::vertical(180.0 + dec).polar(lat);
    close(
        "sin SH = cos lat cos D",
        angle::sin(pol.style_height),
        angle::cos(lat) * angle::cos(dec),
        1e-12,
    );
    close(
        "tan DL = tan D / sin lat",
        angle::tan(pol.longitude_difference),
        angle::tan(dec) / angle::sin(lat),
        1e-9,
    );
    // the substyle lies off the vertical by atan(sin D / tan lat), on the
    // east side, which is the viewer's right
    let from_down = angle::signed(pol.substyle + 90.0);
    close(
        "substyle distance",
        from_down,
        angle::atan(angle::sin(dec) / angle::tan(lat)),
        1e-9,
    );
    assert!(pol.longitude_difference > 0.0, "an afternoon substyle");
}

#[test]
fn polar_and_equatorial_planes() {
    // a face tilted up to the south at the latitude contains the axis
    let polar = Plane::new(180.0, 52.0).unwrap().polar(52.0);
    close("polar style height", polar.style_height, 0.0, 1e-9);
    // a face looking north, tilted up at the co-latitude, is square to it,
    // and so is its underside looking south and down
    let upper = Plane::new(0.0, 90.0 - 52.0).unwrap().polar(52.0);
    close("upper style height", upper.style_height, 90.0, 1e-9);
    let lower = Plane::new(180.0, 90.0 + 52.0).unwrap().polar(52.0);
    close("lower style height", lower.style_height, 90.0, 1e-9);
    assert!(upper.style.z > 0.0 && lower.style.z < 0.0);
}

#[test]
fn southern_hemisphere_horizontal_dial() {
    let pol = Plane::horizontal().polar(-33.9);
    close("style height", pol.style_height, 33.9, 1e-9);
    // the style rises towards the south celestial pole
    close("substyle points south", pol.substyle, -90.0, 1e-9);
    assert!(pol.style.y < 0.0 && pol.style.z > 0.0);
}
