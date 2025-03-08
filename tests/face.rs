mod common;

use common::close;
use noduswright::face::{self, Face, FaceError};
use noduswright::geom::Vec2;
use noduswright::hours::Segment;

fn v(x: f64, y: f64) -> Vec2 {
    Vec2::new(x, y)
}

fn seg(a: Vec2, b: Vec2) -> Segment {
    Segment { a, b }
}

fn rect() -> Face {
    Face::Rectangle {
        width: 600.0,
        height: 400.0,
    }
}

/// An L shaped face, the corner of a building.
fn ell() -> Face {
    Face::Polygon(vec![
        v(0.0, 0.0),
        v(10.0, 0.0),
        v(10.0, 4.0),
        v(4.0, 4.0),
        v(4.0, 10.0),
        v(0.0, 10.0),
    ])
}

#[test]
fn outlines_are_checked() {
    assert!(rect().check().is_ok());
    assert_eq!(
        Face::Rectangle {
            width: 0.0,
            height: 1.0
        }
        .check(),
        Err(FaceError::Size("width 0 is not a positive size".into()))
    );
    assert!(Face::Circle {
        centre: v(0.0, 0.0),
        radius: -2.0
    }
    .check()
    .is_err());
    assert_eq!(
        Face::Polygon(vec![v(0.0, 0.0), v(1.0, 1.0)]).check(),
        Err(FaceError::TooFewCorners(2))
    );
    assert_eq!(
        Face::Polygon(vec![v(0.0, 0.0), v(1.0, 1.0), v(2.0, 2.0)]).check(),
        Err(FaceError::NoArea)
    );
    assert_eq!(
        FaceError::TooFewCorners(1).to_string(),
        "a polygon needs at least 3 corners, not 1"
    );
    assert_eq!(
        FaceError::NoArea.to_string(),
        "the polygon encloses no area"
    );
}

#[test]
fn containment() {
    assert!(rect().contains(v(0.0, 0.0)));
    assert!(rect().contains(v(600.0, 200.0)));
    assert!(!rect().contains(v(600.1, 200.0)));
    let c = Face::Circle {
        centre: v(5.0, 5.0),
        radius: 5.0,
    };
    assert!(c.contains(v(5.0, 10.0)));
    assert!(!c.contains(v(9.0, 9.0)));
    assert!(ell().contains(v(2.0, 8.0)));
    assert!(ell().contains(v(8.0, 2.0)));
    assert!(!ell().contains(v(8.0, 8.0)));
}

#[test]
fn bounds_and_reach() {
    assert_eq!(rect().bounds(), (v(0.0, 0.0), v(600.0, 400.0)));
    assert_eq!(ell().bounds(), (v(0.0, 0.0), v(10.0, 10.0)));
    let c = Face::Circle {
        centre: v(5.0, 5.0),
        radius: 2.0,
    };
    assert_eq!(c.bounds(), (v(3.0, 3.0), v(7.0, 7.0)));
    close("rect", rect().furthest_from(v(0.0, 0.0)), 721.11, 0.01);
    close("circle", c.furthest_from(v(5.0, 0.0)), 7.0, 1e-12);
}

#[test]
fn clip_to_a_rectangle() {
    let pieces = rect().clip_segment(seg(v(-100.0, 200.0), v(700.0, 200.0)));
    assert_eq!(pieces.len(), 1);
    assert!(pieces[0].a.close_to(v(0.0, 200.0), 1e-9));
    assert!(pieces[0].b.close_to(v(600.0, 200.0), 1e-9));
    // wholly inside is untouched, wholly outside is dropped
    let inside = seg(v(10.0, 10.0), v(20.0, 30.0));
    assert_eq!(rect().clip_segment(inside), vec![inside]);
    assert!(rect()
        .clip_segment(seg(v(-5.0, -5.0), v(-1.0, 500.0)))
        .is_empty());
}

#[test]
fn clip_to_a_circle() {
    let c = Face::Circle {
        centre: v(0.0, 0.0),
        radius: 10.0,
    };
    let pieces = c.clip_segment(seg(v(-20.0, 6.0), v(20.0, 6.0)));
    assert_eq!(pieces.len(), 1);
    close("enters", pieces[0].a.x, -8.0, 1e-9);
    close("leaves", pieces[0].b.x, 8.0, 1e-9);
    // starting from the middle it leaves once
    let out = c.clip_segment(seg(v(0.0, 0.0), v(0.0, 50.0)));
    close("radius", out[0].len(), 10.0, 1e-9);
    assert!(c
        .clip_segment(seg(v(-20.0, 12.0), v(20.0, 12.0)))
        .is_empty());
}

#[test]
fn clip_to_a_hollow_corner() {
    // across both arms of the L the line leaves and comes back
    let pieces = ell().clip_segment(seg(v(-1.0, 7.0), v(7.0, -1.0)));
    assert_eq!(pieces.len(), 1, "{pieces:?}");
    let pieces = ell().clip_segment(seg(v(-1.0, 11.0), v(11.0, -1.0)));
    assert_eq!(pieces.len(), 2, "{pieces:?}");
    close("first leaves at x = 4", pieces[0].b.x, 4.0, 1e-9);
    close("second enters at y = 4", pieces[1].a.y, 4.0, 1e-9);
    close("and x = 6", pieces[1].a.x, 6.0, 1e-9);
}

#[test]
fn clip_polylines_keep_their_joins() {
    let line = vec![
        v(-10.0, 50.0),
        v(100.0, 60.0),
        v(200.0, 80.0),
        v(700.0, 90.0),
    ];
    let pieces = rect().clip_polyline(&line);
    assert_eq!(pieces.len(), 1);
    assert_eq!(pieces[0].len(), 4);
    close("starts on the edge", pieces[0][0].x, 0.0, 1e-9);
    close("ends on the edge", pieces[0][3].x, 600.0, 1e-9);
    let zig = vec![v(100.0, 300.0), v(100.0, 500.0), v(200.0, 300.0)];
    assert_eq!(rect().clip_polyline(&zig).len(), 2);
}

#[test]
fn outlines_close() {
    let ring = rect().outline();
    assert_eq!(ring.len(), 5);
    assert_eq!(ring[0], ring[4]);
    let c = Face::Circle {
        centre: v(0.0, 0.0),
        radius: 1.0,
    }
    .outline();
    assert_eq!(c.len(), 181);
}

#[test]
fn polygon_area() {
    close(
        "ell",
        face::area(&match ell() {
            Face::Polygon(p) => p,
            _ => unreachable!(),
        }),
        64.0,
        1e-12,
    );
    let cw = vec![v(0.0, 0.0), v(0.0, 2.0), v(3.0, 2.0), v(3.0, 0.0)];
    close("clockwise", face::area(&cw), -6.0, 1e-12);
}
