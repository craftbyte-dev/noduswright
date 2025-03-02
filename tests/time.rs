mod common;

use common::close;
use noduswright::time::{
    days_in_month, format_minutes, format_offset, format_span, format_time, format_time_seconds,
    is_leap, parse_offset, parse_time, Date, TimeError, J2000,
};

fn d(y: i32, m: u32, day: u32) -> Date {
    Date::new(y, m, day).unwrap()
}

#[test]
fn leap_years() {
    assert!(is_leap(2024));
    assert!(!is_leap(2025));
    assert!(!is_leap(1900));
    assert!(is_leap(2000));
    assert_eq!(days_in_month(2024, 2), 29);
    assert_eq!(days_in_month(2025, 2), 28);
    assert_eq!(days_in_month(2025, 13), 0);
}

#[test]
fn dates_are_checked() {
    assert_eq!(
        Date::new(2025, 2, 29),
        Err(TimeError::NoSuchDay {
            year: 2025,
            month: 2,
            day: 29
        })
    );
    assert!(Date::new(2024, 2, 29).is_ok());
    assert_eq!(Date::new(1500, 1, 1), Err(TimeError::BeforeGregorian(1500)));
    assert!(Date::new(2025, 4, 0).is_err());
}

#[test]
fn parse_iso_dates() {
    assert_eq!(Date::parse("2025-06-21").unwrap(), d(2025, 6, 21));
    assert_eq!(Date::parse(" 2025-12-01 ").unwrap(), d(2025, 12, 1));
    for bad in [
        "2025-6-21",
        "21-06-2025",
        "2025-06",
        "2025-06-21-1",
        "2025-0x-01",
    ] {
        assert_eq!(
            Date::parse(bad),
            Err(TimeError::BadDate(bad.to_string())),
            "{bad}"
        );
    }
    assert!(matches!(
        Date::parse("2025-02-30"),
        Err(TimeError::NoSuchDay { .. })
    ));
    assert_eq!(d(2025, 3, 9).to_string(), "2025-03-09");
}

#[test]
fn ordinal_days() {
    assert_eq!(d(2025, 1, 1).ordinal(), 1);
    assert_eq!(d(2025, 3, 1).ordinal(), 60);
    assert_eq!(d(2024, 3, 1).ordinal(), 61);
    assert_eq!(d(2025, 12, 31).ordinal(), 365);
    assert_eq!(Date::from_ordinal(2024, 366).unwrap(), d(2024, 12, 31));
    assert_eq!(Date::from_ordinal(2025, 172).unwrap(), d(2025, 6, 21));
    assert!(Date::from_ordinal(2025, 366).is_err());
    assert!(Date::from_ordinal(2025, 0).is_err());
}

#[test]
fn julian_days_from_meeus() {
    close("J2000", d(2000, 1, 1).julian_day(12.0), J2000, 1e-9);
    close(
        "1987 June 19.5",
        d(1987, 6, 19).julian_day(12.0),
        2_446_966.0,
        1e-9,
    );
    close(
        "1988 January 27",
        d(1988, 1, 27).julian_day(0.0),
        2_447_187.5,
        1e-9,
    );
    close(
        "1957 October 4.81",
        d(1957, 10, 4).julian_day(0.81 * 24.0),
        2_436_116.31,
        1e-6,
    );
}

#[test]
fn julian_days_back_to_dates() {
    let (date, hours) = Date::from_julian_day(2_436_116.31);
    assert_eq!(date, d(1957, 10, 4));
    close("hours", hours, 0.81 * 24.0, 1e-6);
    for (y, m, day) in [(2024, 2, 29), (2025, 3, 1), (1600, 12, 31), (2100, 1, 1)] {
        let (back, h) = Date::from_julian_day(d(y, m, day).julian_day(6.5));
        assert_eq!(back, d(y, m, day));
        close("hours", h, 6.5, 1e-6);
    }
}

#[test]
fn stepping_days() {
    assert_eq!(d(2025, 2, 27).add_days(2), d(2025, 3, 1));
    assert_eq!(d(2024, 2, 27).add_days(2), d(2024, 2, 29));
    assert_eq!(d(2025, 1, 1).add_days(-1), d(2024, 12, 31));
    assert_eq!(d(2025, 1, 1).days_until(d(2025, 12, 31)), 364);
    assert_eq!(d(2025, 6, 21).days_until(d(2025, 3, 20)), -93);
}

#[test]
fn times_of_day() {
    close("hm", parse_time("14:30").unwrap(), 14.5, 1e-12);
    close("hms", parse_time("06:15:36").unwrap(), 6.26, 1e-12);
    close("end of day", parse_time("24:00").unwrap(), 24.0, 1e-12);
    for bad in [
        "14", "14:60", "25:00", "24:01", "a:00", "12::00", "1:2:3:4", "12:00:61",
    ] {
        assert_eq!(
            parse_time(bad),
            Err(TimeError::BadTime(bad.to_string())),
            "{bad}"
        );
    }
}

#[test]
fn writing_times() {
    assert_eq!(format_time(14.5), "14:30");
    assert_eq!(format_time(11.999), "12:00");
    assert_eq!(format_time(23.999), "00:00");
    assert_eq!(format_time(-0.5), "23:30");
    assert_eq!(format_time_seconds(6.26), "06:15:36");
    assert_eq!(format_minutes(16.41), "+16m 25s");
    assert_eq!(format_minutes(-14.2), "-14m 12s");
    assert_eq!(format_minutes(0.0), "+0m 00s");
}

#[test]
fn zone_offsets() {
    close("plus", parse_offset("+01:00").unwrap(), 1.0, 1e-12);
    close("minus hours", parse_offset("-5").unwrap(), -5.0, 1e-12);
    close("india", parse_offset("+5:30").unwrap(), 5.5, 1e-12);
    close("nepal", parse_offset("+05:45").unwrap(), 5.75, 1e-12);
    close("utc prefix", parse_offset("UTC+2").unwrap(), 2.0, 1e-12);
    close("bare utc", parse_offset("UTC").unwrap(), 0.0, 1e-12);
    close("gmt", parse_offset("GMT-3").unwrap(), -3.0, 1e-12);
    for bad in ["+15", "+1:07", "one", "+1:60"] {
        assert_eq!(
            parse_offset(bad),
            Err(TimeError::BadOffset(bad.to_string())),
            "{bad}"
        );
    }
}

#[test]
fn error_messages() {
    assert_eq!(
        TimeError::BadDate("x".into()).to_string(),
        "\"x\" is not a date like 2025-06-21"
    );
    assert_eq!(
        TimeError::NoSuchDay {
            year: 2025,
            month: 2,
            day: 30
        }
        .to_string(),
        "2025-02-30 is not a day of the calendar"
    );
    assert_eq!(
        TimeError::BeforeGregorian(1200).to_string(),
        "1200 is before the Gregorian calendar"
    );
    assert_eq!(
        TimeError::BadTime("9".into()).to_string(),
        "\"9\" is not a time like 14:30"
    );
    assert_eq!(
        TimeError::BadOffset("q".into()).to_string(),
        "\"q\" is not an offset like +01:00"
    );
}

#[test]
fn writing_offsets() {
    assert_eq!(format_offset(0.0), "+00:00");
    assert_eq!(format_offset(5.75), "+05:45");
    assert_eq!(format_offset(-3.5), "-03:30");
    assert_eq!(format_offset(-10.0), "-10:00");
}

#[test]
fn writing_spans() {
    assert_eq!(format_span(144.9), "2h 25m");
    assert_eq!(format_span(59.4), "59m");
    assert_eq!(format_span(-75.0), "-1h 15m");
    assert_eq!(format_span(-0.2), "0m");
}
