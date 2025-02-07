mod common;

use common::close;
use noduswright::coord::{parse_angle, parse_latitude, parse_longitude, ParseError};

#[test]
fn decimal_degrees() {
    close("plain", parse_latitude("52.2053").unwrap(), 52.2053, 1e-12);
    close("signed", parse_latitude("-33.865").unwrap(), -33.865, 1e-12);
    close("plus", parse_longitude("+151.21").unwrap(), 151.21, 1e-12);
}

#[test]
fn hemisphere_letters_either_end() {
    close(
        "trailing",
        parse_latitude("52.2053N").unwrap(),
        52.2053,
        1e-12,
    );
    close(
        "spaced",
        parse_latitude("33.865 S").unwrap(),
        -33.865,
        1e-12,
    );
    close(
        "leading",
        parse_longitude("W0.1275").unwrap(),
        -0.1275,
        1e-12,
    );
    close(
        "lower case",
        parse_longitude("0.1275w").unwrap(),
        -0.1275,
        1e-12,
    );
}

#[test]
fn degrees_minutes_seconds() {
    let want = 52.0 + 12.0 / 60.0 + 19.0 / 3600.0;
    close("spaces", parse_latitude("52 12 19 N").unwrap(), want, 1e-12);
    close("marks", parse_latitude("52°12'19\"N").unwrap(), want, 1e-12);
    close("primes", parse_latitude("52°12′19″N").unwrap(), want, 1e-12);
    close(
        "letters",
        parse_latitude("52d12m19sN").unwrap(),
        want,
        1e-12,
    );
    close(
        "decimal minutes",
        parse_latitude("N52 12.3").unwrap(),
        52.205,
        1e-12,
    );
    close("colons", parse_angle("-1:30").unwrap(), -1.5, 1e-12);
}

#[test]
fn small_negative_longitude_keeps_its_sign() {
    close(
        "minus zero degrees",
        parse_longitude("-0 7.65").unwrap(),
        -0.1275,
        1e-12,
    );
    close(
        "west zero degrees",
        parse_longitude("0 7.65 W").unwrap(),
        -0.1275,
        1e-12,
    );
}

#[test]
fn rejects_bad_forms() {
    assert_eq!(parse_latitude("  "), Err(ParseError::Empty));
    assert_eq!(parse_angle(""), Err(ParseError::Empty));
    assert!(matches!(
        parse_latitude("five"),
        Err(ParseError::BadNumber(_))
    ));
    assert!(matches!(parse_latitude("N"), Err(ParseError::BadNumber(_))));
    assert!(matches!(
        parse_latitude("1 2 3 4"),
        Err(ParseError::TooManyParts(_))
    ));
    assert_eq!(
        parse_latitude("52 61 N"),
        Err(ParseError::MinutesOutOfRange(61.0))
    );
    assert_eq!(
        parse_latitude("52 1 60"),
        Err(ParseError::SecondsOutOfRange(60.0))
    );
    assert!(matches!(
        parse_latitude("52.5 30"),
        Err(ParseError::FractionNotLast(_))
    ));
    assert!(matches!(
        parse_latitude("-52 N"),
        Err(ParseError::SignAndLetter(_))
    ));
}

#[test]
fn hemisphere_must_match_the_axis() {
    assert_eq!(
        parse_latitude("52E"),
        Err(ParseError::WrongHemisphere {
            letter: 'E',
            expected: "N or S"
        })
    );
    assert!(matches!(
        parse_longitude("10 N"),
        Err(ParseError::WrongHemisphere { letter: 'N', .. })
    ));
}

#[test]
fn range_limits() {
    assert!(parse_latitude("90 S").is_ok());
    assert_eq!(
        parse_latitude("90.5"),
        Err(ParseError::OutOfRange {
            value: 90.5,
            limit: 90.0
        })
    );
    assert!(parse_longitude("180 W").is_ok());
    assert!(matches!(
        parse_longitude("181"),
        Err(ParseError::OutOfRange { .. })
    ));
}

#[test]
fn errors_read_as_sentences() {
    let msgs = [
        (ParseError::Empty, "no angle given"),
        (
            ParseError::MinutesOutOfRange(61.0),
            "61 minutes is 60 or more",
        ),
        (
            ParseError::SecondsOutOfRange(75.0),
            "75 seconds is 60 or more",
        ),
        (
            ParseError::WrongHemisphere {
                letter: 'E',
                expected: "N or S",
            },
            "E is not one of N or S",
        ),
        (
            ParseError::OutOfRange {
                value: 91.0,
                limit: 90.0,
            },
            "91 is outside plus or minus 90",
        ),
    ];
    for (e, want) in msgs {
        assert_eq!(e.to_string(), want);
    }
    let e = parse_latitude("1 2 3 4").unwrap_err();
    assert_eq!(
        e.to_string(),
        "\"1 2 3 4\" has more than degrees, minutes and seconds"
    );
    let e = parse_latitude("-5 S").unwrap_err();
    assert_eq!(
        e.to_string(),
        "\"-5 S\" has both a sign and a hemisphere letter"
    );
    let e = parse_latitude("5.5 3").unwrap_err();
    assert_eq!(
        e.to_string(),
        "only the last part of \"5.5 3\" may have a fraction"
    );
    assert_eq!(
        parse_latitude("x").unwrap_err().to_string(),
        "\"x\" is not a number"
    );
}
