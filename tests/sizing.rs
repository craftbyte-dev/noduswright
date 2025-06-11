mod common;

use common::close;
use noduswright::dial::{Dial, Gnomon};
use noduswright::face::Face;
use noduswright::geom::Vec2;
use noduswright::plane::Plane;
use noduswright::sizing;

const EPS: f64 = 23.44;

fn wall(foot: Vec2) -> Dial {
    Dial::new(52.0, Plane::vertical(180.0), Gnomon { foot, height: 1.0 })
}

fn face() -> Face {
    Face::Rectangle {
        width: 600.0,
        height: 450.0,
    }
}

#[test]
fn the_noon_summer_shadow_sets_a_wall_dial_height() {
    // on a south wall the lowest shadow is the summer noon one, which falls
    // h tan(61.44) below the nodus; with the foot 400 up it must stay above
    // the bottom edge
    let d = wall(Vec2::new(300.0, 400.0));
    let h = sizing::fit_height(&d, &face(), &[(EPS, 0.0)]).unwrap();
    close(
        "height",
        h,
        400.0 / noduswright::angle::tan(90.0 - 52.0 + EPS),
        1e-6,
    );
}

#[test]
fn every_point_lands_on_the_face_at_the_fitted_height() {
    let mut d = wall(Vec2::new(300.0, 400.0));
    let suns = sizing::usual_suns(EPS);
    let h = sizing::fit_height(&d, &face(), &suns).unwrap();
    d.gnomon.height = h;
    let mut on_edge = 0;
    // the shadows that count are the noon ones and those of a sun not too
    // slanting across the face
    let counts = |dec: f64, ha: f64| {
        let sun = noduswright::sky::direction(52.0, dec, ha);
        ha == 0.0 || sun.dot(d.plane.normal()) >= sizing::SLANT
    };
    for &(dec, ha) in &suns {
        let Some(p) = d.shadow_at(dec, ha) else {
            continue;
        };
        if !counts(dec, ha) {
            continue;
        }
        assert!(face().contains(p), "{dec} {ha}: {p:?}");
        let (x, y) = (p.x, p.y);
        if x.abs() < 1e-6 || (x - 600.0).abs() < 1e-6 || y.abs() < 1e-6 || (y - 450.0).abs() < 1e-6
        {
            on_edge += 1;
        }
    }
    // the tallest gnomon puts at least one shadow right on the edge
    assert!(on_edge >= 1);
    // and a little taller pushes one off
    d.gnomon.height = h * 1.01;
    assert!(suns
        .iter()
        .filter(|(dec, ha)| counts(*dec, *ha))
        .filter_map(|&(dec, ha)| d.shadow_at(dec, ha))
        .any(|p| !face().contains(p)));
}

#[test]
fn nothing_to_fit() {
    let d = wall(Vec2::new(300.0, 400.0));
    // the sun is never in front of a south wall at midnight
    assert_eq!(sizing::fit_height(&d, &face(), &[(0.0, 180.0)]), None);
    let off = wall(Vec2::new(-10.0, 400.0));
    assert_eq!(sizing::fit_height(&off, &face(), &[(EPS, 0.0)]), None);
    assert_eq!(sizing::usual_suns(EPS).len(), 21);
}
