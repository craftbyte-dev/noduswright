mod common;

use common::close;
use noduswright::angle;
use noduswright::shepherd::{Shepherd, ShepherdError};
use noduswright::time::Date;

fn pillar() -> Shepherd {
    Shepherd::new(43.0, 30.0, 200.0, 150.0, 2025).unwrap()
}

#[test]
fn sizes_are_checked() {
    assert_eq!(
        Shepherd::new(43.0, 0.0, 200.0, 150.0, 2025),
        Err(ShepherdError::Size {
            what: "gnomon",
            value: 0.0
        })
    );
    assert!(Shepherd::new(43.0, 30.0, -1.0, 150.0, 2025).is_err());
    assert_eq!(
        Shepherd::new(43.0, 30.0, 200.0, f64::NAN, 2025)
            .unwrap_err()
            .to_string(),
        "height NaN is not a positive size"
    );
}

#[test]
fn columns_run_round_the_year() {
    let p = pillar();
    assert_eq!(p.column(Date::new(2025, 1, 1).unwrap()), 0.0);
    close(
        "midyear",
        p.column(Date::new(2025, 7, 2).unwrap()),
        200.0 * 182.0 / 365.0,
        1e-9,
    );
    let months = p.months();
    assert_eq!(months.len(), 12);
    assert!(months.windows(2).all(|w| w[1].1 > w[0].1));
    let leap = Shepherd::new(43.0, 30.0, 200.0, 150.0, 2024).unwrap();
    close(
        "leap",
        leap.column(Date::new(2024, 12, 31).unwrap()),
        200.0 * 365.0 / 366.0,
        1e-9,
    );
}

#[test]
fn the_drop_is_the_tangent_of_the_altitude() {
    let p = pillar();
    // noon at the equinox at 43 north: the sun stands at 47 degrees
    close(
        "noon",
        p.drop(0.0, 0.0).unwrap(),
        30.0 * angle::tan(47.0),
        1e-9,
    );
    assert!(p.drop(-20.0, -100.0).is_none());
}

#[test]
fn morning_and_afternoon_share_a_curve() {
    let p = pillar();
    for h in [1.0, 2.5, 4.0] {
        let am = p.hour_curve(-h);
        let pm = p.hour_curve(h);
        assert_eq!(am, pm, "{h}");
    }
}

#[test]
fn the_noon_curve_dips_lowest_at_midsummer() {
    let p = pillar();
    let curve = &p.hour_curve(0.0);
    // the summer noon sun at 70 degrees throws a shadow of 85, which fits
    // on a cylinder 150 long, so the curve runs the whole year
    assert_eq!(curve.len(), 1);
    let lowest = curve[0].iter().min_by(|a, b| a.y.total_cmp(&b.y)).unwrap();
    let june = p.column(Date::new(2025, 6, 21).unwrap());
    assert!((lowest.x - june).abs() < 2.0, "{} {june}", lowest.x);
    close(
        "deepest",
        -lowest.y,
        30.0 * angle::tan(90.0 - 43.0 + 23.44),
        0.05,
    );
}

#[test]
fn a_short_cylinder_cuts_the_summer_off() {
    let short = Shepherd::new(43.0, 30.0, 200.0, 50.0, 2025).unwrap();
    let pieces = short.hour_curve(0.0);
    // the noon shadow is longer than 50 from spring to autumn, leaving the
    // winter half at each end of the year
    assert_eq!(pieces.len(), 2);
    for p in pieces.iter().flatten() {
        assert!(-p.y <= 50.0 + 1e-6);
    }
    // late hours stay short and never reach the bottom
    assert_eq!(short.hour_curve(5.0).len(), 1);
}
