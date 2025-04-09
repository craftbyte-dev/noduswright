mod common;

use common::close;
use noduswright::geom::Vec2;
use noduswright::read::{self, dates_with_declination};
use noduswright::spec::Design;
use noduswright::time::Date;

const PORCH: &str = include_str!("testdata/porch.toml");

fn d(y: i32, m: u32, day: u32) -> Date {
    Date::new(y, m, day).unwrap()
}

#[test]
fn equinox_dates() {
    assert_eq!(
        dates_with_declination(2025, 0.0),
        [d(2025, 3, 20), d(2025, 9, 22)]
    );
}

#[test]
fn declination_dates_pair_round_the_solstice() {
    let got = dates_with_declination(2025, 20.0);
    assert_eq!(got.len(), 2);
    // equally far either side of midsummer, give or take a day
    let a = got[0].days_until(d(2025, 6, 21));
    let b = d(2025, 6, 21).days_until(got[1]);
    assert!((a - b).abs() <= 2, "{got:?}");
    // the winter declinations cross at the turn of the year too
    let winter = dates_with_declination(2025, -22.0);
    assert_eq!(winter.len(), 2);
    assert!(winter[0].month == 1 && winter[1].month == 11 || winter[1].month == 12);
    assert!(dates_with_declination(2025, 30.0).is_empty());
}

#[test]
fn a_shadow_reads_back_its_sun() {
    let design = Design::parse(PORCH).unwrap();
    let dial = design.dial();
    for (dec, h) in [(10.0, 15.0), (-15.0, -30.0), (22.0, 50.0)] {
        let p = dial.shadow_at(dec, h).unwrap();
        let r = read::read_shadow(&design, p);
        close("declination", r.declination, dec, 1e-9);
        close("hour angle", r.hour_angle, h, 1e-9);
        close("apparent", r.apparent, 12.0 + h / 15.0, 1e-9);
        assert!(r.possible);
        assert_eq!(r.dates.len(), 2, "{dec}");
    }
}

#[test]
fn the_clock_time_follows_each_date() {
    let design = Design::parse(PORCH).unwrap();
    let dial = design.dial();
    let p = dial.shadow_at(0.0, 15.0).unwrap();
    let r = read::read_shadow(&design, p);
    assert_eq!(r.dates.len(), 2);
    let (spring, clock_a) = r.dates[0];
    let (autumn, clock_b) = r.dates[1];
    assert_eq!((spring, autumn), (d(2025, 3, 20), d(2025, 9, 22)));
    // in March the sun is late by seven and a half minutes, in September
    // early by seven, and the porch is half a minute east of Greenwich
    close("march", clock_a, 13.0 + (7.5 - 0.47) / 60.0, 0.5 / 60.0);
    close("september", clock_b, 13.0 - (7.2 + 0.47) / 60.0, 0.5 / 60.0);
    close(
        "round trip",
        design.place.apparent_time(spring, clock_a),
        13.0,
        1e-6,
    );
}

#[test]
fn impossible_shadows_are_flagged() {
    let design = Design::parse(PORCH).unwrap();
    // straight above the nodus on the wall would need a sun below the horizon
    let r = read::read_shadow(&design, Vec2::new(300.0, 450.0));
    assert!(!r.possible);
    assert!(r.altitude < 0.0);
    // far down the wall needs a sun higher than it ever climbs
    let r = read::read_shadow(&design, Vec2::new(300.0, -5000.0));
    assert!(r.dates.is_empty());
}

#[test]
fn solstice_shadows_have_one_date() {
    let design = Design::parse(PORCH).unwrap();
    let eps = design.obliquity();
    let p = design.dial().shadow_at(eps, 0.0).unwrap();
    let r = read::read_shadow(&design, p);
    assert_eq!(r.dates.len(), 1, "{:?}", r.dates);
    assert_eq!(r.dates[0].0.month, 6);
}
