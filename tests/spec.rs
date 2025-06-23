mod common;

use common::close;
use noduswright::analemma::{Clock, Half};
use noduswright::face::Face;
use noduswright::geom::Vec2;
use noduswright::spec::{Design, Extent, Lines, SpecError};

const PORCH: &str = r#"
name = "South porch"
year = 2025

[place]
latitude = "52 12 N"
longitude = "0 7 E"
zone = "+00:00"

[plane]
facing = 200.5
tilt = 90

[gnomon]
foot = [300, 380]
height = 120

[face]
shape = "rectangle"
width = 600
height = 450

[[lines]]
kind = "hours"
from = "06:00"
to = "18:00"
every = 30

[[lines]]
kind = "declinations"
set = "solstices"
values = [10.5]
dates = ["2025-05-01"]
"#;

fn field_error(text: &str) -> (String, String) {
    match Design::parse(text) {
        Err(SpecError::Field { field, message }) => (field, message),
        other => panic!("expected a field error, got {other:?}"),
    }
}

fn with(replace: &str, by: &str) -> String {
    assert!(PORCH.contains(replace), "{replace}");
    PORCH.replacen(replace, by, 1)
}

#[test]
fn reads_the_porch_dial() {
    let d = Design::parse(PORCH).unwrap();
    assert_eq!(d.name, "South porch");
    assert_eq!(d.year, 2025);
    close("lat", d.place.latitude, 52.2, 1e-12);
    close("lon", d.place.longitude, 7.0 / 60.0, 1e-12);
    close("facing", d.plane.facing, 200.5, 1e-12);
    close("foot y", d.gnomon.foot.y, 380.0, 1e-12);
    assert_eq!(d.lines.len(), 2);
    match &d.lines[0] {
        Lines::Hours {
            times,
            extent,
            shift,
        } => {
            assert_eq!(times.len(), 25);
            assert_eq!(*extent, Extent::Dates);
            assert_eq!(*shift, 0.0);
        }
        other => panic!("{other:?}"),
    }
    match &d.lines[1] {
        Lines::Declinations(named) => {
            let labels: Vec<&str> = named.iter().map(|n| n.label.as_str()).collect();
            assert_eq!(
                labels,
                [
                    "summer solstice",
                    "equinoxes",
                    "winter solstice",
                    "+10.5°",
                    "2025-05-01"
                ]
            );
            close("may day", named[4].declination, 15.24, 0.02);
        }
        other => panic!("{other:?}"),
    }
    let dial = d.dial();
    close("dial latitude", dial.latitude, 52.2, 1e-12);
}

#[test]
fn defaults_fill_the_gaps() {
    let d = Design::parse(
        r#"
        [place]
        latitude = 40
        [plane]
        tilt = 0
        [gnomon]
        foot = [0, 0]
        height = 10
        "#,
    )
    .unwrap();
    assert_eq!(d.name, "dial");
    assert_eq!(d.year, 2025);
    assert_eq!(d.place.longitude, 0.0);
    assert_eq!(d.place.zone, 0.0);
    assert_eq!(d.plane.facing, 180.0);
    assert!(d.lines.is_empty());
    close("obliquity", d.obliquity(), 23.4385, 0.0005);
}

#[test]
fn numbers_or_text() {
    let d = Design::parse(&with("latitude = \"52 12 N\"", "latitude = -33.9")).unwrap();
    close("lat", d.place.latitude, -33.9, 1e-12);
    let d = Design::parse(&with("zone = \"+00:00\"", "zone = 10")).unwrap();
    close("zone", d.place.zone, 10.0, 1e-12);
    let d = Design::parse(&with("zone = \"+00:00\"", "zone = \"UTC+5:30\"")).unwrap();
    close("zone", d.place.zone, 5.5, 1e-12);
}

#[test]
fn style_extent() {
    let d = Design::parse(&with("every = 30", "every = 30\nextent = \"style\"")).unwrap();
    assert!(matches!(
        d.lines[0],
        Lines::Hours {
            extent: Extent::Style,
            ..
        }
    ));
}

#[test]
fn bad_values_name_their_field() {
    let cases = [
        (
            "latitude = \"52 12 N\"",
            "latitude = \"52 12 E\"",
            "place.latitude",
            "E is not one of N or S",
        ),
        (
            "longitude = \"0 7 E\"",
            "longitude = 200",
            "place.longitude",
            "200 is outside plus or minus 180",
        ),
        (
            "zone = \"+00:00\"",
            "zone = \"soon\"",
            "place.zone",
            "\"soon\" is not an offset like +01:00",
        ),
        (
            "zone = \"+00:00\"",
            "zone = 3.3",
            "place",
            "zone 3.3 hours is not a time zone",
        ),
        (
            "tilt = 90",
            "tilt = 270",
            "plane",
            "tilt 270 is outside 0 to 180",
        ),
        (
            "height = 120",
            "height = 0",
            "gnomon.height",
            "0 is not a height above the face",
        ),
        (
            "year = 2025",
            "year = 1200",
            "year",
            "1200 is outside 1583 to 3000",
        ),
        (
            "from = \"06:00\"",
            "from = \"6am\"",
            "lines[0].from",
            "\"6am\" is not a time like 14:30",
        ),
        (
            "to = \"18:00\"",
            "to = \"05:00\"",
            "lines[0].to",
            "must not be before from",
        ),
        (
            "every = 30",
            "every = 0.5",
            "lines[0].every",
            "0.5 minutes is outside 1 to 240",
        ),
        (
            "every = 30",
            "every = 30\nextent = \"far\"",
            "lines[0].extent",
            "\"far\" is not dates or style",
        ),
        (
            "set = \"solstices\"",
            "set = \"weeks\"",
            "lines[1].set",
            "\"weeks\" is not solstices, zodiac or months",
        ),
        (
            "values = [10.5]",
            "values = [30]",
            "lines[1].values",
            "the sun never reaches declination 30",
        ),
        (
            "dates = [\"2025-05-01\"]",
            "dates = [\"May Day\"]",
            "lines[1].dates",
            "\"May Day\" is not a date like 2025-06-21",
        ),
    ];
    for (from, to, want_field, want_message) in cases {
        let (f, m) = field_error(&with(from, to));
        assert_eq!((f.as_str(), m.as_str()), (want_field, want_message), "{to}");
    }
}

#[test]
fn an_empty_declination_set_is_refused() {
    let text = with(
        "set = \"solstices\"\nvalues = [10.5]\ndates = [\"2025-05-01\"]",
        "",
    );
    let (f, m) = field_error(&text);
    assert_eq!(f, "lines[1].set");
    assert_eq!(m, "give a set, values or dates");
}

#[test]
fn shape_errors_come_from_toml() {
    let e = Design::parse(&with("[gnomon]", "[gnomen]")).unwrap_err();
    assert!(matches!(e, SpecError::Toml(_)));
    assert!(e.to_string().contains("gnomen"), "{e}");
    let e = Design::parse(&with("kind = \"hours\"", "kind = \"minutes\"")).unwrap_err();
    assert!(e.to_string().contains("minutes"), "{e}");
    let e = Design::parse("[place]\nlatitude = 52\n").unwrap_err();
    assert!(e.to_string().contains("missing field"), "{e}");
}

#[test]
fn loading_a_missing_file() {
    let e = Design::load(std::path::Path::new("no/such/dial.toml")).unwrap_err();
    assert!(matches!(e, SpecError::Io(_)));
    assert!(e.to_string().starts_with("no/such/dial.toml: "), "{e}");
}

#[test]
fn loading_a_file() {
    let dir = std::env::temp_dir().join(format!("noduswright-spec-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("porch.toml");
    std::fs::write(&path, PORCH).unwrap();
    let d = Design::load(&path).unwrap();
    assert_eq!(d.name, "South porch");
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn faces() {
    let d = Design::parse(PORCH).unwrap();
    assert_eq!(
        d.face,
        Face::Rectangle {
            width: 600.0,
            height: 450.0
        }
    );
    let round = with(
        "shape = \"rectangle\"\nwidth = 600\nheight = 450",
        "shape = \"circle\"\ncentre = [300, 300]\nradius = 280",
    );
    assert!(
        matches!(Design::parse(&round).unwrap().face, Face::Circle { radius, .. } if radius == 280.0)
    );
    let poly = with(
        "shape = \"rectangle\"\nwidth = 600\nheight = 450",
        "shape = \"polygon\"\npoints = [[0, 0], [600, 0], [300, 450]]",
    );
    assert!(matches!(Design::parse(&poly).unwrap().face, Face::Polygon(ref p) if p.len() == 3));
    let bad = with("width = 600", "width = -1");
    let (f, m) = field_error(&bad);
    assert_eq!(
        (f.as_str(), m.as_str()),
        ("face", "width -1 is not a positive size")
    );
    let e = Design::parse(&with("shape = \"rectangle\"", "shape = \"oval\"")).unwrap_err();
    assert!(e.to_string().contains("oval"), "{e}");
}

#[test]
fn a_missing_face_is_a_square_round_the_foot() {
    let text = with(
        "[face]\nshape = \"rectangle\"\nwidth = 600\nheight = 450\n",
        "",
    );
    let d = Design::parse(&text).unwrap();
    let (lo, hi) = d.face.bounds();
    assert_eq!(lo, Vec2::new(-300.0, -220.0));
    assert_eq!(hi, Vec2::new(900.0, 980.0));
}

#[test]
fn mean_time_lines() {
    let text = format!(
        "{PORCH}\n[[lines]]\nkind = \"mean\"\nfrom = \"10:00\"\nto = \"14:00\"\nclock = \"local\"\nhalf = \"falling\"\n"
    );
    let d = Design::parse(&text).unwrap();
    match &d.lines[2] {
        Lines::Mean { times, clock, half } => {
            assert_eq!(times, &[10.0, 11.0, 12.0, 13.0, 14.0]);
            assert_eq!(*clock, Clock::Local);
            assert_eq!(*half, Half::Falling);
        }
        other => panic!("{other:?}"),
    }
    let plain = format!("{PORCH}\n[[lines]]\nkind = \"mean\"\nfrom = \"12:00\"\nto = \"12:00\"\n");
    match &Design::parse(&plain).unwrap().lines[2] {
        Lines::Mean { times, clock, half } => {
            assert_eq!(times, &[12.0]);
            assert_eq!((*clock, *half), (Clock::Zone, Half::Both));
        }
        other => panic!("{other:?}"),
    }
    for (bad, f, m) in [
        (
            "clock = \"solar\"",
            "lines[2].clock",
            "\"solar\" is not zone or local",
        ),
        (
            "half = \"winter\"",
            "lines[2].half",
            "\"winter\" is not both, rising or falling",
        ),
        (
            "every = 500.0",
            "lines[2].every",
            "500 minutes is outside 1 to 240",
        ),
    ] {
        let text = format!("{PORCH}\n[[lines]]\nkind = \"mean\"\n{bad}\n");
        assert_eq!(field_error(&text), (f.to_string(), m.to_string()), "{bad}");
    }
}

#[test]
fn counted_hours() {
    use noduswright::counted::Count;
    let parse = |extra: &str| Design::parse(&format!("{PORCH}\n[[lines]]\n{extra}\n"));
    let d = parse("kind = \"italian\"").unwrap();
    assert_eq!(
        d.lines[2],
        Lines::Counted {
            count: Count::Italian,
            hours: (13..=23).collect()
        }
    );
    let d = parse("kind = \"babylonian\"\nfrom = 2\nto = 4").unwrap();
    assert_eq!(
        d.lines[2],
        Lines::Counted {
            count: Count::Babylonian,
            hours: vec![2, 3, 4]
        }
    );
    let d = parse("kind = \"temporary\"").unwrap();
    assert!(
        matches!(&d.lines[2], Lines::Counted { count: Count::Temporary, hours } if hours.len() == 11)
    );
    let e = parse("kind = \"temporary\"\nto = 13").unwrap_err();
    assert_eq!(
        e.to_string(),
        "lines[2].to: temporary hours run to 12 at most"
    );
    let e = parse("kind = \"italian\"\nfrom = 20\nto = 18").unwrap_err();
    assert_eq!(e.to_string(), "lines[2].to: must not be before from");
    assert!(parse("kind = \"italian\"\nfrom = -1").is_err());
}

#[test]
fn numerals() {
    use noduswright::numerals::{Numerals, Style};
    assert_eq!(Design::parse(PORCH).unwrap().numerals, Numerals::default());
    let text = format!(
        "{PORCH}\n[numerals]\nstyle = \"roman\"\nclock = 12\nfour = \"IV\"\nbetween = true\n"
    );
    assert_eq!(
        Design::parse(&text).unwrap().numerals,
        Numerals {
            style: Style::Roman,
            twelve: true,
            subtractive_four: true,
            between: true,
            summer: None
        }
    );
    for (bad, f, m) in [
        (
            "style = \"greek\"",
            "numerals.style",
            "\"greek\" is not arabic or roman",
        ),
        ("clock = 10", "numerals.clock", "10 is not 12 or 24"),
        ("four = \"4\"", "numerals.four", "\"4\" is not IIII or IV"),
    ] {
        let text = format!("{PORCH}\n[numerals]\n{bad}\n");
        assert_eq!(field_error(&text), (f.to_string(), m.to_string()), "{bad}");
    }
}

#[test]
fn sky_lines() {
    use noduswright::skylines::SkyLine;
    let parse = |extra: &str| Design::parse(&format!("{PORCH}\n[[lines]]\n{extra}\n"));
    assert_eq!(
        parse("kind = \"horizon\"").unwrap().lines[2],
        Lines::Sky(vec![SkyLine::Horizon])
    );
    assert_eq!(
        parse("kind = \"altitude\"\nvalues = [10, 20.5]")
            .unwrap()
            .lines[2],
        Lines::Sky(vec![SkyLine::Altitude(10.0), SkyLine::Altitude(20.5)])
    );
    assert_eq!(
        parse("kind = \"azimuth\"\nvalues = [90]").unwrap().lines[2],
        Lines::Sky(vec![SkyLine::Azimuth(90.0)])
    );
    for (bad, msg) in [
        (
            "kind = \"altitude\"\nvalues = []",
            "lines[2].values: give at least one altitude",
        ),
        (
            "kind = \"altitude\"\nvalues = [95]",
            "lines[2].values: altitude 95 is not between 0 and 90",
        ),
        (
            "kind = \"azimuth\"\nvalues = []",
            "lines[2].values: give at least one bearing",
        ),
        (
            "kind = \"azimuth\"\nvalues = [360]",
            "lines[2].values: bearing 360 is not between 0 and 360",
        ),
    ] {
        assert_eq!(parse(bad).unwrap_err().to_string(), msg);
    }
    assert!(parse("kind = \"horizon\"\nvalues = [1]").is_err());
}

#[test]
fn longitude_correction_on_hour_lines() {
    // the porch is seven minutes of arc east of Greenwich, so its clocks
    // are 28 seconds behind the sun
    let d = Design::parse(&with("every = 30", "every = 30\ncorrection = true")).unwrap();
    match &d.lines[0] {
        Lines::Hours { shift, .. } => close("shift", *shift, 7.0 / 60.0, 1e-12),
        other => panic!("{other:?}"),
    }
}

#[test]
fn summer_time_numerals() {
    let d = Design::parse(&format!("{PORCH}\n[numerals]\nsummer = 1\n")).unwrap();
    assert_eq!(d.numerals.summer, Some(1.0));
    let e = Design::parse(&format!("{PORCH}\n[numerals]\nsummer = 0.3\n")).unwrap_err();
    assert_eq!(
        e.to_string(),
        "numerals.summer: 0.3 hours is not a summer time offset"
    );
    assert!(Design::parse(&format!("{PORCH}\n[numerals]\nsummer = 3\n")).is_err());
}

#[test]
fn month_lines_and_short_dates() {
    let text = with(
        "set = \"solstices\"\nvalues = [10.5]\ndates = [\"2025-05-01\"]",
        "set = \"months\"\ndates = [\"06-21\", \"2025-12-25\"]",
    );
    let d = Design::parse(&text).unwrap();
    let Lines::Declinations(named) = &d.lines[1] else {
        panic!("{:?}", d.lines[1]);
    };
    assert_eq!(named.len(), 14);
    assert_eq!(named[0].label, "January");
    assert_eq!(named[11].label, "December");
    close("january", named[0].declination, -23.0, 0.05);
    close("july", named[6].declination, 23.1, 0.05);
    assert_eq!(named[12].label, "06-21");
    close("midsummer", named[12].declination, 23.44, 0.01);
    let bad = with("dates = [\"2025-05-01\"]", "dates = [\"02-30\"]");
    let (f, m) = field_error(&bad);
    assert_eq!(
        (f.as_str(), m.as_str()),
        ("lines[1].dates", "\"02-30\" is not a date like 2025-06-21")
    );
}

#[test]
fn drawing_table() {
    let d = Design::parse(PORCH).unwrap();
    assert_eq!(d.drawing, noduswright::svg::Options::default());
    let text = format!("{PORCH}\n[drawing]\nunits = \"in\"\nmargin = 2.5\nnumbers = false\n");
    let d = Design::parse(&text).unwrap();
    assert_eq!(d.drawing.units, "in");
    assert_eq!(d.drawing.margin, 2.5);
    assert!(!d.drawing.labels);
    assert!(!d.drawing.date_labels);
    let none = format!("{PORCH}\n[drawing]\nunits = \"none\"\n");
    assert_eq!(Design::parse(&none).unwrap().drawing.units, "");
    for (bad, f, m) in [
        (
            "units = \"ft\"",
            "drawing.units",
            "\"ft\" is not m, cm, mm, in or none",
        ),
        ("margin = -1", "drawing.margin", "-1 is not a margin"),
    ] {
        let text = format!("{PORCH}\n[drawing]\n{bad}\n");
        assert_eq!(field_error(&text), (f.to_string(), m.to_string()), "{bad}");
    }
}

#[test]
fn a_gnomon_by_its_style_length() {
    let d = Design::parse(&with("height = 120\n", "style = 200\n")).unwrap();
    let sh = d.dial().polar().style_height;
    close(
        "height",
        d.gnomon.height,
        200.0 * noduswright::angle::sin(sh),
        1e-9,
    );
    close("style back", d.dial().style_length().unwrap(), 200.0, 1e-9);
    let both = with("height = 120\n", "height = 120\nstyle = 200\n");
    assert_eq!(
        field_error(&both),
        (
            "gnomon".to_string(),
            "give the height or the style length, not both".to_string()
        )
    );
    let neither = with("height = 120\n", "");
    assert_eq!(
        field_error(&neither),
        (
            "gnomon".to_string(),
            "give the height of the nodus or the length of the style".to_string()
        )
    );
    let bad = with("height = 120\n", "style = -3\n");
    assert_eq!(
        field_error(&bad),
        ("gnomon.style".to_string(), "-3 is not a length".to_string())
    );
    let polar = with("height = 120\n", "style = 200\n")
        .replace("facing = 200.5", "facing = 180")
        .replace("tilt = 90", "tilt = 52.2");
    assert_eq!(
        field_error(&polar),
        (
            "gnomon.style".to_string(),
            "the style runs along the face of a polar dial; give the height".to_string()
        )
    );
}

#[test]
fn construction_in_the_drawing_table() {
    let text = format!("{PORCH}\n[drawing]\nconstruction = true\n");
    assert!(Design::parse(&text).unwrap().drawing.construction);
    assert!(!Design::parse(PORCH).unwrap().drawing.construction);
}
