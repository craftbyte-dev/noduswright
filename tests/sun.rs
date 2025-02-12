mod common;

use common::close;
use noduswright::sun::{self, SIGNS};
use noduswright::time::Date;

fn d(y: i32, m: u32, day: u32) -> Date {
    Date::new(y, m, day).unwrap()
}

#[test]
fn meeus_example_25a() {
    // 1992 October 13 at 0h TD, Meeus example 25.a
    let s = sun::on(d(1992, 10, 13), 0.0);
    close("longitude", s.longitude, 199.908_88, 0.002);
    close("declination", s.declination, -7.785_07, 0.002);
    close("right ascension", s.right_ascension, 198.380_83, 0.002);
    close("obliquity", s.obliquity, 23.439_99, 0.001);
}

#[test]
fn equinox_and_solstices_of_2025() {
    // March equinox 20 March 09:01, June solstice 21 June 02:42 and
    // December solstice 21 December 15:03, all universal time
    let mar = sun::on(d(2025, 3, 20), 9.0 + 1.0 / 60.0);
    close("march", mar.declination, 0.0, 0.01);
    close("march longitude", mar.longitude, 0.0, 0.01);
    let jun = sun::on(d(2025, 6, 21), 2.7);
    close("june", jun.declination, 23.436, 0.005);
    close("june longitude", jun.longitude, 90.0, 0.01);
    let dec = sun::on(d(2025, 12, 21), 15.05);
    close("december", dec.declination, -23.436, 0.005);
}

#[test]
fn equation_of_time_extremes() {
    // the dial is about 16.4 minutes fast in early November and 14.2
    // minutes slow in mid February
    let nov = sun::on(d(2025, 11, 3), 12.0).equation_of_time;
    close("november", nov, 16.43, 0.08);
    let feb = sun::on(d(2025, 2, 11), 12.0).equation_of_time;
    close("february", feb, -14.2, 0.08);
    let jul = sun::on(d(2025, 7, 26), 12.0).equation_of_time;
    close("july", jul, -6.55, 0.1);
    let may = sun::on(d(2025, 5, 14), 12.0).equation_of_time;
    close("may", may, 3.65, 0.1);
}

#[test]
fn equation_of_time_crosses_zero_four_times() {
    let start = d(2025, 1, 1);
    let mut crossings = Vec::new();
    let mut prev = sun::on(start, 12.0).equation_of_time;
    for n in 1..365 {
        let day = start.add_days(n);
        let now = sun::on(day, 12.0).equation_of_time;
        if prev.signum() != now.signum() {
            crossings.push(day.to_string());
        }
        prev = now;
    }
    assert_eq!(
        crossings,
        ["2025-04-15", "2025-06-13", "2025-09-01", "2025-12-25"]
    );
}

#[test]
fn zodiac_declinations() {
    let eps = 23.44;
    close("aries", sun::declination_at_longitude(0.0, eps), 0.0, 1e-12);
    close(
        "cancer",
        sun::declination_at_longitude(90.0, eps),
        eps,
        1e-12,
    );
    close(
        "leo",
        sun::declination_at_longitude(120.0, eps),
        20.15,
        0.01,
    );
    close(
        "taurus",
        sun::declination_at_longitude(30.0, eps),
        11.47,
        0.01,
    );
    close(
        "capricorn",
        sun::declination_at_longitude(270.0, eps),
        -eps,
        1e-12,
    );
    assert_eq!(SIGNS[3], "Cancer");
    assert_eq!(SIGNS.len(), 12);
}

#[test]
fn obliquity_falls_slowly() {
    let a = sun::obliquity_in(2000);
    let b = sun::obliquity_in(2100);
    close("2000", a, 23.439, 0.003);
    assert!(b < a);
    // the mean obliquity drops 0.013 degrees a century, and nutation moves
    // each year's value by up to 0.0026 either way
    close("drop over a century", a - b, 0.013, 0.0055);
}
