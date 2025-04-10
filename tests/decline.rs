mod common;

use common::close;
use noduswright::angle;
use noduswright::decline::{self, DeclineError, Observation};
use noduswright::place::Place;
use noduswright::sky;
use noduswright::time::Date;

fn cambridge() -> Place {
    Place::new(52.2053, 0.1218, 1.0).unwrap()
}

fn day() -> Date {
    Date::new(2025, 4, 10).unwrap()
}

/// The angle a wall facing `facing` would show at a clock time.
fn reading(place: &Place, facing: f64, clock: f64) -> Observation {
    let s = place.sun(day(), clock);
    let dir = sky::direction(
        place.latitude,
        s.declination,
        place.hour_angle(day(), clock),
    );
    // the shadow runs back into the wall, square to it when the sun is
    Observation {
        clock,
        angle: angle::signed(sky::azimuth(dir) - facing),
    }
}

#[test]
fn one_reading_gives_the_wall() {
    let p = cambridge();
    for facing in [160.0, 180.0, 205.5, 230.0] {
        let f = decline::wall_facing(&p, day(), &[reading(&p, facing, 11.5)]).unwrap();
        close("facing", f.facing, facing, 1e-9);
        assert_eq!(f.spread, 0.0);
    }
}

#[test]
fn readings_through_a_morning_agree() {
    let p = cambridge();
    let obs: Vec<Observation> = [10.0, 10.75, 11.5, 12.25]
        .iter()
        .map(|&c| reading(&p, 205.5, c))
        .collect();
    let f = decline::wall_facing(&p, day(), &obs).unwrap();
    close("facing", f.facing, 205.5, 1e-9);
    assert_eq!(f.each.len(), 4);
    // the sun moves west through the morning
    assert!(f.sun_azimuths.windows(2).all(|w| w[1] > w[0]));
    assert!(f.spread < 1e-9);
}

#[test]
fn a_careless_reading_shows_in_the_spread() {
    let p = cambridge();
    let mut obs: Vec<Observation> = [10.0, 11.0, 12.0]
        .iter()
        .map(|&c| reading(&p, 180.0, c))
        .collect();
    obs[1].angle -= 1.5;
    let f = decline::wall_facing(&p, day(), &obs).unwrap();
    // the mean of bearings is taken round the circle, which for readings
    // this close is the plain mean to within a few millionths
    close("mean", f.facing, 180.5, 1e-4);
    close("spread", f.spread, 1.0, 1e-4);
}

#[test]
fn north_facing_walls_wrap_round() {
    // a north wall sees the sun in the evening of summer
    let p = cambridge();
    let summer = Date::new(2025, 6, 21).unwrap();
    let s = p.sun(summer, 20.0);
    let dir = sky::direction(p.latitude, s.declination, p.hour_angle(summer, 20.0));
    let az = sky::azimuth(dir);
    let obs = [
        Observation {
            clock: 20.0,
            angle: angle::signed(az - 358.0),
        },
        Observation {
            clock: 20.0,
            angle: angle::signed(az - 4.0),
        },
    ];
    let f = decline::wall_facing(&p, summer, &obs).unwrap();
    close("across north", f.facing, 1.0, 1e-6);
}

#[test]
fn bad_readings_are_refused() {
    let p = cambridge();
    assert_eq!(
        decline::wall_facing(&p, day(), &[]),
        Err(DeclineError::NoReadings)
    );
    let off = Observation {
        clock: 11.0,
        angle: 95.0,
    };
    assert_eq!(
        decline::wall_facing(&p, day(), &[off]),
        Err(DeclineError::OffTheBoard(95.0))
    );
    let night = Observation {
        clock: 23.0,
        angle: 0.0,
    };
    assert_eq!(
        decline::wall_facing(&p, day(), &[night]),
        Err(DeclineError::SunDown("23:00:00".into()))
    );
    assert_eq!(
        DeclineError::OffTheBoard(95.0).to_string(),
        "a shadow at 95 degrees from square is not on the board"
    );
    assert_eq!(
        DeclineError::NoReadings.to_string(),
        "no readings were given"
    );
    assert_eq!(
        DeclineError::SunDown("23:00:00".into()).to_string(),
        "at 23:00:00 the sun is below the horizon"
    );
}
