mod common;

use common::close;
use noduswright::angle;
use noduswright::gnomon;
use noduswright::spec::Design;

const PORCH: &str = include_str!("testdata/porch.toml");
const GARDEN: &str = include_str!("testdata/garden.toml");

#[test]
fn a_full_triangle_from_the_centre() {
    // the garden dial's centre is on the face, so the plate runs to it
    let d = Design::parse(GARDEN).unwrap();
    let p = gnomon::plate(&d);
    assert!(!p.cut);
    assert_eq!(p.corners.len(), 3);
    let c = d.dial().centre().unwrap();
    assert!(p.base.a.close_to(c, 1e-9));
    assert!(p.base.b.close_to(d.gnomon.foot, 1e-9));
    // the edge rises at the style height, which on a level dial is the
    // latitude
    let (b, h) = (p.corners[1].x, p.corners[2].y);
    close("height", h, 80.0, 1e-12);
    close("angle", angle::atan(h / b), d.place.latitude, 1e-9);
    close("style height", p.style_height, d.place.latitude, 1e-9);
}

#[test]
fn a_plate_cut_at_the_edge_of_the_face() {
    // the porch centre is above the top of the face
    let d = Design::parse(PORCH).unwrap();
    let p = gnomon::plate(&d);
    assert!(p.cut);
    assert_eq!(p.corners.len(), 4);
    close("starts on the top edge", p.base.a.y, 450.0, 1e-9);
    // the cut end still lies under the style edge: its height grows at the
    // tangent of the style height from the centre
    let c = d.dial().centre().unwrap();
    let rise = p.corners[3].y;
    close(
        "rise",
        rise,
        c.dist(p.base.a) * angle::tan(p.style_height),
        1e-9,
    );
    close("upright", p.corners[2].y, 120.0, 1e-12);
    // the base runs along the substyle
    let heading = (p.base.b - p.base.a).heading();
    close(
        "along the substyle",
        angle::signed(heading - d.dial().polar().substyle),
        0.0,
        1e-9,
    );
}

#[test]
fn a_polar_dial_has_a_strip() {
    let polar = PORCH
        .replace("facing = 200.5", "facing = 180")
        .replace("tilt = 90", "tilt = 52.2");
    let d = Design::parse(&polar).unwrap();
    let p = gnomon::plate(&d);
    assert!(p.cut);
    assert_eq!(p.corners.len(), 4);
    close("even height", p.corners[3].y, p.corners[2].y, 1e-12);
    close("style height", p.style_height, 0.0, 1e-9);
}
