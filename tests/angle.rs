mod common;

use common::close;
use noduswright::angle::{self, Dms};

#[test]
fn trig_in_degrees() {
    close("sin 30", angle::sin(30.0), 0.5, 1e-12);
    close("cos 60", angle::cos(60.0), 0.5, 1e-12);
    close("tan 45", angle::tan(45.0), 1.0, 1e-12);
    close("asin", angle::asin(0.5), 30.0, 1e-12);
    close("acos", angle::acos(0.5), 60.0, 1e-12);
    close("atan", angle::atan(1.0), 45.0, 1e-12);
    close(
        "atan2 second quadrant",
        angle::atan2(1.0, -1.0),
        135.0,
        1e-12,
    );
}

#[test]
fn inverse_trig_clamps_rounding() {
    assert_eq!(angle::asin(1.000_000_000_1), 90.0);
    assert_eq!(angle::acos(-1.000_000_000_1), 180.0);
}

#[test]
fn normalize_wraps_both_ways() {
    close("over", angle::normalize(370.0), 10.0, 1e-12);
    close("under", angle::normalize(-10.0), 350.0, 1e-12);
    close("far under", angle::normalize(-725.0), 355.0, 1e-12);
    assert_eq!(angle::normalize(360.0), 0.0);
    assert!(angle::normalize(-1e-15) < 360.0);
}

#[test]
fn signed_keeps_half_turn_positive() {
    assert_eq!(angle::signed(180.0), 180.0);
    assert_eq!(angle::signed(-180.0), 180.0);
    close("190", angle::signed(190.0), -170.0, 1e-12);
    close("-190", angle::signed(-190.0), 170.0, 1e-12);
}

#[test]
fn difference_takes_the_short_way() {
    close("across north", angle::difference(350.0, 10.0), 20.0, 1e-12);
    close("opposite", angle::difference(90.0, 270.0), 180.0, 1e-12);
    close("same", angle::difference(-30.0, 330.0), 0.0, 1e-12);
}

#[test]
fn dms_splits_and_joins() {
    let d = Dms::from_degrees(52.2053, 1);
    assert_eq!((d.degrees, d.minutes), (52, 12));
    close("seconds", d.seconds, 19.1, 1e-9);
    close("back", d.to_degrees(), 52.205305555, 1e-8);
}

#[test]
fn dms_keeps_the_sign_of_small_angles() {
    let d = Dms::from_degrees(-0.5, 0);
    assert!(d.negative);
    assert_eq!((d.degrees, d.minutes), (0, 30));
    close("back", d.to_degrees(), -0.5, 1e-12);
    assert!(!Dms::from_degrees(-0.0000001, 0).negative);
}

#[test]
fn dms_carries_rounded_seconds() {
    let d = Dms::from_degrees(10.0 + 59.0 / 60.0 + 59.96 / 3600.0, 0);
    assert_eq!((d.degrees, d.minutes), (11, 0));
    assert_eq!(d.seconds, 0.0);
}

#[test]
fn format_dm_writes_a_hemisphere() {
    assert_eq!(angle::format_dm(52.2053, 'N', 'S'), "52°12'N");
    assert_eq!(angle::format_dm(-0.1275, 'E', 'W'), "0°08'W");
    assert_eq!(angle::format_dm(33.9999, 'N', 'S'), "34°00'N");
}

#[test]
fn format_deg_drops_negative_zero() {
    assert_eq!(angle::format_deg(-0.0004, 2), "0.00°");
    assert_eq!(angle::format_deg(-12.345, 1), "-12.3°");
    assert_eq!(angle::format_deg(7.0, 0), "7°");
}

#[test]
fn format_dm_rounds_once() {
    // 161°27'29.74" is nearer 27 minutes than 28; rounding the seconds to 30
    // first would carry it up
    assert_eq!(angle::format_dm(-161.458_265_4, 'E', 'W'), "161°27'W");
    assert_eq!(angle::format_dm(-0.004, 'E', 'W'), "0°00'E");
    assert_eq!(angle::format_dm(10.999, 'N', 'S'), "11°00'N");
}
