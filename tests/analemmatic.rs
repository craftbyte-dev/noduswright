mod common;

use common::close;
use noduswright::analemmatic::{Analemmatic, AnalemmaticError};
use noduswright::angle;

#[test]
fn sizes_are_checked() {
    assert_eq!(
        Analemmatic::new(52.0, 0.0),
        Err(AnalemmaticError::Size(0.0))
    );
    assert_eq!(Analemmatic::new(0.5, 3.0), Err(AnalemmaticError::Equator));
    assert_eq!(Analemmatic::new(-89.5, 3.0), Err(AnalemmaticError::Pole));
    assert_eq!(
        AnalemmaticError::Size(-1.0).to_string(),
        "the semi-major axis -1 is not a positive size"
    );
    assert_eq!(
        AnalemmaticError::Equator.to_string(),
        "at the equator the ellipse closes to a line"
    );
    assert_eq!(
        AnalemmaticError::Pole.to_string(),
        "at the pole the date scale runs off to infinity"
    );
}

#[test]
fn hour_points_lie_on_the_ellipse() {
    let a = Analemmatic::new(52.0, 3.0).unwrap();
    close("minor", a.minor(), 3.0 * angle::sin(52.0), 1e-12);
    for h in [-105.0, -60.0, -15.0, 0.0, 30.0, 90.0] {
        let p = a.hour_point(h);
        let e = (p.x / a.major).powi(2) + (p.y / a.minor()).powi(2);
        close("on the ellipse", e, 1.0, 1e-12);
    }
    // noon is at the north end, six at the east and west ends
    assert!(a
        .hour_point(0.0)
        .close_to(noduswright::geom::Vec2::new(0.0, a.minor()), 1e-12));
    close("six", a.hour_point(-90.0).x, -3.0, 1e-12);
}

#[test]
fn the_shadow_always_crosses_the_right_hour() {
    for lat in [35.0, 52.0, 60.0, -33.9] {
        let a = Analemmatic::new(lat, 3.0).unwrap();
        let mut checked = 0;
        for dec in [-23.44, -12.0, 0.0, 8.0, 23.44] {
            for k in -8..=8 {
                let h = 15.0 * k as f64;
                let Some(miss) = a.miss(dec, h) else {
                    continue;
                };
                assert!(miss < 1e-9, "{lat} {dec} {h}: misses by {miss}");
                // and the hour point is on the shadow side of the gnomon
                let d = a.shadow_direction(dec, h).unwrap();
                let along = d.dot(a.hour_point(h) - a.gnomon_at(dec));
                assert!(along > 0.0, "{lat} {dec} {h}");
                checked += 1;
            }
        }
        assert!(checked > 40, "{lat}: {checked}");
    }
}

#[test]
fn the_gnomon_walks_north_in_summer() {
    let a = Analemmatic::new(52.0, 3.0).unwrap();
    assert_eq!(a.gnomon_at(0.0).y, 0.0);
    close(
        "summer",
        a.gnomon_at(23.44).y,
        3.0 * angle::cos(52.0) * angle::tan(23.44),
        1e-12,
    );
    assert!(a.gnomon_at(-23.44).y < 0.0);
    let scale = a.date_scale(2025);
    assert_eq!(scale.len(), 12);
    // furthest south at the start of January, furthest north in July
    let south = scale.iter().min_by(|p, q| p.1.y.total_cmp(&q.1.y)).unwrap();
    let north = scale.iter().max_by(|p, q| p.1.y.total_cmp(&q.1.y)).unwrap();
    assert_eq!(south.0.month, 1);
    assert!(north.0.month == 6 || north.0.month == 7);
}

#[test]
fn how_tall_the_gnomon_must_be() {
    // at noon on the equinox at 52 north the gnomon stands at the centre and
    // the noon point is the minor axis away, under a sun at 38 degrees
    let a = Analemmatic::new(52.0, 3.0).unwrap();
    let want = a.minor() * angle::tan(38.0);
    close("noon", a.height_needed(0.0, 0.0).unwrap(), want, 1e-9);
    assert!(a.height_needed(-20.0, -100.0).is_none());
    assert!(a.miss(-20.0, -100.0).is_none());
}
