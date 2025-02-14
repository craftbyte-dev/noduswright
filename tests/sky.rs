mod common;

use common::close;
use noduswright::geom::Vec3;
use noduswright::sky;

#[test]
fn noon_sun_on_the_meridian() {
    let d = sky::direction(52.0, 0.0, 0.0);
    close("east", d.x, 0.0, 1e-12);
    close("altitude", sky::altitude(d), 38.0, 1e-9);
    close("azimuth", sky::azimuth(d), 180.0, 1e-9);
    let june = sky::direction(52.0, 23.44, 0.0);
    close("june altitude", sky::altitude(june), 61.44, 1e-9);
}

#[test]
fn afternoon_sun_is_west() {
    let d = sky::direction(52.0, 10.0, 45.0);
    assert!(d.x < 0.0);
    assert!(sky::azimuth(d) > 180.0);
    let m = sky::direction(52.0, 10.0, -45.0);
    close("mirror", sky::azimuth(m), 360.0 - sky::azimuth(d), 1e-9);
}

#[test]
fn equinox_sun_rises_due_east() {
    let d = sky::direction(40.0, 0.0, -90.0);
    close("altitude", sky::altitude(d), 0.0, 1e-9);
    close("azimuth", sky::azimuth(d), 90.0, 1e-9);
    close("unit", d.len(), 1.0, 1e-12);
}

#[test]
fn the_pole_stands_at_the_latitude() {
    close("north", sky::altitude(sky::pole(52.0)), 52.0, 1e-9);
    close("south", sky::altitude(sky::pole(-33.9)), -33.9, 1e-9);
    // a sun on the celestial equator is square to the pole at every hour
    for h in [-120.0, -30.0, 0.0, 75.0] {
        close(
            "square",
            sky::direction(52.0, 0.0, h).dot(sky::pole(52.0)),
            0.0,
            1e-12,
        );
    }
}

#[test]
fn altitude_and_azimuth_round_trip() {
    let d = sky::from_alt_az(25.0, 230.0);
    close("alt", sky::altitude(d), 25.0, 1e-9);
    close("az", sky::azimuth(d), 230.0, 1e-9);
    assert_eq!(sky::azimuth(Vec3::new(0.0, 0.0, 1.0)), 0.0);
}

#[test]
fn equatorial_reverses_direction() {
    for (lat, dec, h) in [
        (52.0, 18.0, -62.0),
        (-33.9, -20.0, 40.0),
        (0.0, 5.0, 170.0),
        (70.0, 23.0, -179.0),
    ] {
        let (d2, h2) = sky::equatorial(lat, sky::direction(lat, dec, h));
        close("declination", d2, dec, 1e-9);
        close("hour angle", h2, h, 1e-9);
    }
}

#[test]
fn sunset_hour_angles() {
    // at the equinox on the geometric horizon the sun sets six hours after noon
    close(
        "equinox",
        sky::geometric_sunset(52.0, 0.0).unwrap(),
        90.0,
        1e-9,
    );
    // cos H = -tan(lat) tan(dec)
    let want =
        noduswright::angle::acos(-noduswright::angle::tan(52.0) * noduswright::angle::tan(23.44));
    close(
        "june",
        sky::geometric_sunset(52.0, 23.44).unwrap(),
        want,
        1e-9,
    );
    // refraction and the disc make the day a little longer
    assert!(sky::sunset_hour_angle(52.0, 0.0).unwrap() > 90.0);
    close("equinox day", sky::day_length(0.0, 0.0), 12.11, 0.01);
}

#[test]
fn polar_day_and_night() {
    assert_eq!(sky::geometric_sunset(70.0, 23.0), Some(180.0));
    assert_eq!(sky::geometric_sunset(70.0, -23.0), None);
    assert_eq!(sky::day_length(70.0, -23.0), 0.0);
    close("midnight sun", sky::day_length(70.0, 23.0), 24.0, 1e-9);
    // at the pole itself the sun circles at its declination
    assert_eq!(sky::geometric_sunset(90.0, 10.0), Some(180.0));
    assert_eq!(sky::geometric_sunset(90.0, -10.0), None);
}

#[test]
fn hour_angle_for_an_altitude() {
    let h = sky::hour_angle_at_altitude(52.0, 10.0, 30.0).unwrap();
    close(
        "altitude reached",
        sky::altitude(sky::direction(52.0, 10.0, h)),
        30.0,
        1e-9,
    );
    assert_eq!(sky::hour_angle_at_altitude(52.0, 10.0, 60.0), None);
}
