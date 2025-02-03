mod common;

use common::close;
use noduswright::geom::{Vec2, Vec3, EAST, NORTH, UP};

#[test]
fn cross_follows_the_right_hand() {
    assert_eq!(EAST.cross(NORTH), UP);
    assert_eq!(NORTH.cross(UP), EAST);
    assert_eq!(UP.cross(EAST), NORTH);
    assert_eq!(NORTH.cross(EAST), -UP);
}

#[test]
fn dot_and_length() {
    let a = Vec3::new(1.0, 2.0, 2.0);
    close("len", a.len(), 3.0, 1e-12);
    close("dot", a.dot(Vec3::new(2.0, 0.0, -1.0)), 0.0, 1e-12);
    let u = a.unit().unwrap();
    close("unit", u.len(), 1.0, 1e-12);
    assert!(Vec3::default().unit().is_none());
}

#[test]
fn angle_between_vectors() {
    close("right", EAST.angle_to(NORTH), 90.0, 1e-12);
    close(
        "diagonal",
        Vec3::new(1.0, 1.0, 0.0).angle_to(EAST),
        45.0,
        1e-12,
    );
    close("parallel", (UP * 3.0).angle_to(UP), 0.0, 1e-6);
}

#[test]
fn arithmetic() {
    let a = Vec3::new(1.0, 2.0, 3.0);
    let b = Vec3::new(0.5, -1.0, 2.0);
    assert_eq!(a + b, Vec3::new(1.5, 1.0, 5.0));
    assert_eq!(a - b, Vec3::new(0.5, 3.0, 1.0));
    assert_eq!(a * 2.0, Vec3::new(2.0, 4.0, 6.0));
    assert!((a + b - b).close_to(a, 1e-12));
    assert!(!a.close_to(b, 0.1));
}

#[test]
fn plane_points() {
    let a = Vec2::new(3.0, 4.0);
    close("len", a.len(), 5.0, 1e-12);
    close("dist", a.dist(Vec2::new(0.0, 0.0)), 5.0, 1e-12);
    close(
        "cross",
        Vec2::new(1.0, 0.0).cross(Vec2::new(0.0, 1.0)),
        1.0,
        1e-12,
    );
    close("heading", Vec2::new(-1.0, 1.0).heading(), 135.0, 1e-12);
    assert_eq!(a.lerp(Vec2::new(5.0, 0.0), 0.5), Vec2::new(4.0, 2.0));
    assert_eq!(a - Vec2::new(1.0, 1.0), Vec2::new(2.0, 3.0));
    assert!(a.close_to(Vec2::new(3.0, 4.0000001), 1e-6));
}
