use noduswright::numerals::{roman, Numerals, RomanError, Style};

#[test]
fn roman_figures() {
    let want = [
        (1, "I"),
        (3, "III"),
        (5, "V"),
        (9, "IX"),
        (12, "XII"),
        (14, "XIV"),
        (19, "XIX"),
        (24, "XXIV"),
        (40, "XL"),
        (1999, "MCMXCIX"),
        (2025, "MMXXV"),
        (3999, "MMMCMXCIX"),
    ];
    for (n, r) in want {
        assert_eq!(roman(n, false).unwrap(), r, "{n}");
    }
}

#[test]
fn the_clockmakers_four() {
    assert_eq!(roman(4, false).unwrap(), "IIII");
    assert_eq!(roman(4, true).unwrap(), "IV");
    assert_eq!(roman(14, false).unwrap(), "XIV");
}

#[test]
fn roman_limits() {
    assert_eq!(roman(0, false), Err(RomanError::OutOfRange(0)));
    assert_eq!(roman(4000, false), Err(RomanError::OutOfRange(4000)));
    assert_eq!(
        RomanError::OutOfRange(0).to_string(),
        "0 cannot be written in roman figures"
    );
}

#[test]
fn twenty_four_hour_labels() {
    let n = Numerals::default();
    assert_eq!(n.label(6.0).as_deref(), Some("6"));
    assert_eq!(n.label(13.0).as_deref(), Some("13"));
    assert_eq!(n.label(0.0).as_deref(), Some("24"));
    assert_eq!(n.label(24.0).as_deref(), Some("24"));
    assert_eq!(n.label(9.5), None);
    assert_eq!(n.label(11.999_99).as_deref(), Some("12"));
}

#[test]
fn twelve_hour_roman_labels() {
    let n = Numerals {
        style: Style::Roman,
        twelve: true,
        ..Numerals::default()
    };
    let labels: Vec<String> = (6..=18).map(|h| n.label(h as f64).unwrap()).collect();
    assert_eq!(
        labels,
        ["VI", "VII", "VIII", "IX", "X", "XI", "XII", "I", "II", "III", "IIII", "V", "VI"]
    );
    assert_eq!(n.label(0.0).as_deref(), Some("XII"));
}

#[test]
fn labels_between_the_hours() {
    let n = Numerals {
        between: true,
        ..Numerals::default()
    };
    assert_eq!(n.label(9.5).as_deref(), Some("9:30"));
    assert_eq!(n.label(13.25).as_deref(), Some("13:15"));
    let r = Numerals {
        style: Style::Roman,
        between: true,
        subtractive_four: true,
        twelve: true,
        summer: None,
    };
    assert_eq!(r.label(16.75).as_deref(), Some("IV:45"));
}

#[test]
fn style_names() {
    assert_eq!(Style::Arabic.to_string(), "arabic");
    assert_eq!(Style::Roman.to_string(), "roman");
}

#[test]
fn summer_time_figures() {
    let n = Numerals {
        summer: Some(1.0),
        ..Numerals::default()
    };
    assert_eq!(n.summer_label(12.0).as_deref(), Some("13"));
    assert_eq!(n.summer_label(23.0).as_deref(), Some("24"));
    assert_eq!(Numerals::default().summer_label(12.0), None);
}
