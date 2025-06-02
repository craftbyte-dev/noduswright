mod common;

use common::close;
use noduswright::lit::{self, Spell};
use noduswright::place::Place;
use noduswright::plane::Plane;
use noduswright::sky;
use noduswright::time::Date;

fn d(m: u32, day: u32) -> Date {
    Date::new(2025, m, day).unwrap()
}

fn greenwich() -> Place {
    Place::new(51.4769, 0.0, 0.0).unwrap()
}

/// The sun's direction at a clock time.
fn sun_dir(p: &Place, date: Date, clock: f64) -> noduswright::geom::Vec3 {
    let s = p.sun(date, clock);
    sky::direction(p.latitude, s.declination, p.hour_angle(date, clock))
}

#[test]
fn a_level_face_is_lit_from_sunrise_to_sunset() {
    let p = greenwich();
    let spells = lit::spells(&p, &Plane::horizontal(), d(6, 21));
    assert_eq!(spells.len(), 1);
    // the spell runs on the geometric horizon, so it starts a few minutes
    // after the sunrise of the almanac, which allows for refraction
    let (rise, set) = p.sunrise_sunset(d(6, 21)).unwrap();
    assert!(spells[0].from > rise && spells[0].from - rise < 0.2);
    assert!(spells[0].to < set && set - spells[0].to < 0.2);
    for edge in [spells[0].from, spells[0].to] {
        close(
            "on the horizon",
            sky::altitude(sun_dir(&p, d(6, 21), edge)),
            0.0,
            0.01,
        );
    }
}

#[test]
fn a_south_wall_at_the_equinox_has_twelve_hours() {
    let p = greenwich();
    let wall = Plane::vertical(180.0);
    let spells = lit::spells(&p, &wall, d(9, 22));
    assert_eq!(spells.len(), 1);
    // the light comes and goes as the sun crosses the plane of the wall,
    // close to six and six
    for edge in [spells[0].from, spells[0].to] {
        close(
            "in the wall",
            sun_dir(&p, d(9, 22), edge).dot(wall.normal()),
            0.0,
            1e-4,
        );
    }
    close("on", spells[0].from, 6.0, 0.15);
    close("hours", spells[0].hours(), 12.0, 0.05);
}

#[test]
fn a_north_wall_gets_two_spells_in_summer() {
    let p = greenwich();
    let spells = lit::spells(&p, &Plane::vertical(0.0), d(6, 21));
    assert_eq!(spells.len(), 2);
    assert!(spells[0].to < 9.0 && spells[1].from > 15.0);
    assert!(lit::spells(&p, &Plane::vertical(0.0), d(12, 21)).is_empty());
}

#[test]
fn the_midnight_sun_cuts_at_midnight() {
    let tromso = Place::new(69.65, 18.96, 1.0).unwrap();
    let spells = lit::spells(&tromso, &Plane::horizontal(), d(6, 21));
    assert_eq!(
        spells,
        [Spell {
            from: 0.0,
            to: 24.0
        }]
    );
    assert!(lit::spells(&tromso, &Plane::horizontal(), d(12, 21)).is_empty());
}

#[test]
fn lit_at_an_instant() {
    let p = greenwich();
    assert!(lit::is_lit(&p, &Plane::vertical(180.0), d(3, 20), 12.0));
    assert!(!lit::is_lit(&p, &Plane::vertical(0.0), d(3, 20), 12.0));
    assert!(!lit::is_lit(&p, &Plane::horizontal(), d(3, 20), 0.0));
}
