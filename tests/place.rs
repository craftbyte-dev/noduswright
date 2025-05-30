mod common;

use common::close;
use noduswright::place::{Place, PlaceError};
use noduswright::time::Date;

fn d(y: i32, m: u32, day: u32) -> Date {
    Date::new(y, m, day).unwrap()
}

fn greenwich() -> Place {
    Place::new(51.4769, 0.0, 0.0).unwrap()
}

#[test]
fn places_are_checked() {
    assert_eq!(Place::new(91.0, 0.0, 0.0), Err(PlaceError::Latitude(91.0)));
    assert_eq!(
        Place::new(0.0, -181.0, 0.0),
        Err(PlaceError::Longitude(-181.0))
    );
    assert_eq!(Place::new(0.0, 0.0, 15.0), Err(PlaceError::Zone(15.0)));
    assert_eq!(Place::new(0.0, 0.0, 1.1), Err(PlaceError::Zone(1.1)));
    assert!(Place::new(0.0, 0.0, 5.75).is_ok());
    assert!(Place::new(f64::NAN, 0.0, 0.0).is_err());
    assert_eq!(
        PlaceError::Zone(1.1).to_string(),
        "zone 1.1 hours is not a time zone"
    );
    assert_eq!(
        PlaceError::Latitude(91.0).to_string(),
        "latitude 91 is outside plus or minus 90"
    );
    assert_eq!(
        PlaceError::Longitude(200.0).to_string(),
        "longitude 200 is outside plus or minus 180"
    );
}

#[test]
fn longitude_correction() {
    // Bristol is two and a half degrees west, ten minutes behind Greenwich
    let bristol = Place::new(51.45, -2.5833, 0.0).unwrap();
    close("bristol", bristol.longitude_correction(), -10.333, 0.001);
    // Vigo keeps Central European time though it lies west of Greenwich
    let vigo = Place::new(42.24, -8.72, 1.0).unwrap();
    close("vigo", vigo.longitude_correction(), -94.88, 0.01);
    close("mean time", vigo.mean_time(12.0), 12.0 - 94.88 / 60.0, 1e-9);
}

#[test]
fn noon_at_greenwich() {
    // apparent noon falls 16 minutes early in November and 14 late in
    // February
    close(
        "november",
        greenwich().noon(d(2025, 11, 3)),
        11.0 + 43.6 / 60.0,
        0.3 / 60.0,
    );
    close(
        "february",
        greenwich().noon(d(2025, 2, 11)),
        12.0 + 14.2 / 60.0,
        0.3 / 60.0,
    );
}

#[test]
fn apparent_and_clock_time_are_inverse() {
    let p = Place::new(40.4168, -3.7038, 1.0).unwrap();
    let day = d(2025, 8, 1);
    for clock in [7.25, 12.0, 15.5, 20.75] {
        let back = p.clock_time(day, p.apparent_time(day, clock));
        close("round trip", back, clock, 1e-6);
    }
}

#[test]
fn hour_angles() {
    let g = greenwich();
    let day = d(2025, 6, 13);
    // the equation of time is near zero, so noon by the clock is noon by the sun
    close("noon", g.hour_angle(day, 12.0), 0.0, 0.2);
    close("three", g.hour_angle(day, 15.0), 45.0, 0.2);
    close("wraps", g.hour_angle(day, 0.0), 180.0, 0.2);
}

#[test]
fn sunrise_and_sunset_in_london() {
    let london = Place::new(51.5074, -0.1278, 0.0).unwrap();
    let (rise, set) = london.sunrise_sunset(d(2025, 6, 21)).unwrap();
    // 04:43 and 21:21 summer time
    close("rise", rise, 3.0 + 43.0 / 60.0, 1.5 / 60.0);
    close("set", set, 20.0 + 21.0 / 60.0, 1.5 / 60.0);
    let (rise, set) = london.sunrise_sunset(d(2025, 12, 21)).unwrap();
    close("winter rise", rise, 8.0 + 4.0 / 60.0, 1.5 / 60.0);
    close("winter set", set, 15.0 + 54.0 / 60.0, 1.5 / 60.0);
}

#[test]
fn sunrise_in_the_south() {
    let sydney = Place::new(-33.8688, 151.2093, 11.0).unwrap();
    let (rise, set) = sydney.sunrise_sunset(d(2025, 12, 21)).unwrap();
    close("rise", rise, 5.0 + 41.0 / 60.0, 1.5 / 60.0);
    close("set", set, 20.0 + 5.0 / 60.0, 1.5 / 60.0);
}

#[test]
fn no_sunrise_in_the_arctic_winter() {
    let tromso = Place::new(69.65, 18.96, 1.0).unwrap();
    assert_eq!(tromso.sunrise_sunset(d(2025, 12, 21)), None);
    assert_eq!(tromso.sunrise_sunset(d(2025, 6, 21)), None);
    assert!(tromso.sunrise_sunset(d(2025, 3, 21)).is_some());
}

#[test]
fn what_to_add_to_a_dial() {
    // at Greenwich it is only the equation of time, taken off
    let g = greenwich();
    for (m, day) in [(2, 11), (11, 3), (7, 26)] {
        let date = d(2025, m, day);
        let eot = g.sun(date, 12.0).equation_of_time;
        close("greenwich", g.dial_correction(date), -eot, 0.02);
    }
    // in Bristol the ten minutes of longitude are added on top
    let bristol = Place::new(51.45, -2.5833, 0.0).unwrap();
    let date = d(2025, 6, 13);
    close(
        "bristol",
        bristol.dial_correction(date) - greenwich().dial_correction(date),
        10.333,
        0.01,
    );
}
