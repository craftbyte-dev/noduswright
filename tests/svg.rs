use noduswright::layout;
use noduswright::spec::Design;
use noduswright::svg::{self, Options};

const PORCH: &str = include_str!("testdata/porch.toml");

fn drawing(text: &str, opt: &Options) -> String {
    svg::render(&layout::lay_out(&Design::parse(text).unwrap()), opt)
}

/// The value of an attribute in the first element that has it.
fn attr<'a>(s: &'a str, element: &str, name: &str) -> &'a str {
    let start = s.find(&format!("<{element}")).unwrap();
    let rest = &s[start..];
    let key = format!(" {name}=\"");
    let i = rest.find(&key).unwrap() + key.len();
    let j = rest[i..].find('"').unwrap();
    &rest[i..i + j]
}

#[test]
fn numbers_are_short() {
    assert_eq!(svg::num(12.0), "12");
    assert_eq!(svg::num(12.5), "12.5");
    assert_eq!(svg::num(1.0 / 3.0), "0.333");
    assert_eq!(svg::num(-0.0001), "0");
    assert_eq!(svg::num(-2.25), "-2.25");
}

#[test]
fn text_is_escaped() {
    assert_eq!(
        svg::escape(r#"Tom & "Jerry" <'s>"#),
        "Tom &amp; &quot;Jerry&quot; &lt;&apos;s&gt;"
    );
}

#[test]
fn the_drawing_is_full_size() {
    let s = drawing(PORCH, &Options::default());
    assert!(s.starts_with("<svg xmlns=\"http://www.w3.org/2000/svg\""));
    assert!(s.ends_with("</svg>\n"));
    assert_eq!(attr(&s, "svg", "width"), "620mm");
    assert_eq!(attr(&s, "svg", "height"), "470mm");
    assert_eq!(attr(&s, "svg", "viewBox"), "0 0 620 470");
    assert!(s.contains("<title>South porch</title>"));
}

#[test]
fn every_drawn_hour_is_a_line_with_a_number() {
    let s = drawing(PORCH, &Options::default());
    assert_eq!(s.matches("<line ").count(), 9);
    assert_eq!(s.matches("<text ").count(), 9);
    assert!(s.contains(r#"<line data-hour="12""#));
    assert!(!s.contains(r#"<line data-hour="6""#));
    assert!(s.contains(">12</text>"));
    let quiet = drawing(
        PORCH,
        &Options {
            labels: false,
            ..Options::default()
        },
    );
    assert_eq!(quiet.matches("<text ").count(), 0);
}

#[test]
fn y_is_turned_over() {
    // the noon line runs from (255.1, 347.2) to (255.1, 146.6) on the face;
    // with a margin of 10 and a face 450 high that is y = 112.8 and 313.4
    let s = drawing(PORCH, &Options::default());
    let i = s.find(r#"<line data-hour="12""#).unwrap();
    let line = &s[i..s[i..].find('\n').unwrap() + i];
    assert_eq!(attr(line, "line", "x1"), attr(line, "line", "x2"));
    let y1: f64 = attr(line, "line", "y1").parse().unwrap();
    let y2: f64 = attr(line, "line", "y2").parse().unwrap();
    assert!((y1 - 112.8).abs() < 0.1, "{y1}");
    assert!((y2 - 313.4).abs() < 0.1, "{y2}");
}

#[test]
fn declination_lines_are_polylines() {
    let s = drawing(PORCH, &Options::default());
    assert_eq!(s.matches("<polyline ").count(), 3);
    assert!(s.contains(r#"data-label="summer solstice""#));
}

#[test]
fn foot_and_centre() {
    let s = drawing(PORCH, &Options::default());
    assert_eq!(attr(&s, "circle class=\"foot\"", "cx"), "310");
    assert_eq!(attr(&s, "circle class=\"foot\"", "cy"), "80");
    // the porch centre is off the top of the face, so it is not drawn
    assert!(!s.contains("class=\"centre\""));
    let low = PORCH.replace("foot = [300, 380]", "foot = [300, 200]");
    assert!(drawing(&low, &Options::default()).contains("class=\"centre\""));
}

#[test]
fn units_and_margin() {
    let s = drawing(
        PORCH,
        &Options {
            units: "".into(),
            margin: 0.0,
            labels: true,
            date_labels: false,
            construction: false,
        },
    );
    assert_eq!(attr(&s, "svg", "width"), "600");
    assert_eq!(attr(&s, "svg", "viewBox"), "0 0 600 450");
}

#[test]
fn mean_time_lines_are_dashed() {
    let s = drawing(include_str!("testdata/garden.toml"), &Options::default());
    assert!(s.contains(
        r#"<g class="mean" fill="none" stroke="black" stroke-width="0.667" stroke-dasharray="4">"#
    ));
    assert_eq!(s.matches("<polyline data-clock=").count(), 4);
    assert_eq!(s.matches("<polyline data-clock=\"13\"").count(), 2);
}

#[test]
fn counted_hours_are_dotted() {
    let s = drawing(include_str!("testdata/italian.toml"), &Options::default());
    assert_eq!(s.matches("<polyline data-count=\"italian\"").count(), 9);
    assert_eq!(s.matches("<polyline data-count=\"babylonian\"").count(), 10);
    assert_eq!(s.matches("<polyline data-count=\"temporary\"").count(), 7);
    assert!(s.contains(r#"<polyline data-count="italian" data-hour="23" points=""#));
}

#[test]
fn roman_numerals_on_the_drawing() {
    let text = format!("{PORCH}\n[numerals]\nstyle = \"roman\"\nclock = 12\n");
    let s = drawing(&text, &Options::default());
    for figure in ["IX", "X", "XI", "XII", "I", "II", "III", "IIII", "V"] {
        assert!(s.contains(&format!(">{figure}</text>")), "{figure}");
    }
    // the lines keep their clock times
    assert!(s.contains(r#"<line data-hour="16""#));
    // half hours are drawn but not numbered
    let half = PORCH.replace("to = \"18:00\"", "to = \"18:00\"\nevery = 30");
    let s = drawing(&half, &Options::default());
    // 08:30 to 17:30 reach the face, nine of them on the hour
    assert_eq!(s.matches("<line ").count(), 19);
    assert!(s.contains(r#"<line data-hour="08:30""#));
    assert_eq!(s.matches("<text ").count(), 9);
}

#[test]
fn empty_groups_are_left_out() {
    let s = drawing(PORCH, &Options::default());
    assert!(!s.contains("class=\"mean\""));
    assert!(!s.contains("class=\"counted\""));
    assert!(s.contains("class=\"dates\""));
}

#[test]
fn date_lines_can_be_named() {
    let s = drawing(PORCH, &Options::default());
    assert!(!s.contains("class=\"date\""));
    let s = drawing(
        PORCH,
        &Options {
            date_labels: true,
            ..Options::default()
        },
    );
    assert_eq!(s.matches("<text class=\"date\"").count(), 3);
    assert!(s.contains(">summer solstice</text>"));
    assert!(s.contains(r#"<g class="date-labels" font-family="serif" text-anchor="end">"#));
}

#[test]
fn sky_lines_are_grey() {
    let s = drawing(include_str!("testdata/sky.toml"), &Options::default());
    assert!(s.contains(r#"<g class="sky" fill="none" stroke="grey""#));
    assert_eq!(s.matches("<polyline data-sky=").count(), 7);
    assert!(s.contains(r#"data-sky="azimuth 180°""#));
}

#[test]
fn summer_figures_sit_inside_the_others() {
    let text = format!("{PORCH}\n[numerals]\nsummer = 1\n");
    let s = drawing(&text, &Options::default());
    assert_eq!(s.matches("<text class=\"summer\"").count(), 9);
    // the noon line carries 12 and, for summer time, 13
    assert!(s.contains(">12</text>"));
    assert!(s.contains("font-size=\"13.333\">13</text>"), "{s}");
    assert_eq!(
        drawing(PORCH, &Options::default())
            .matches("class=\"summer\"")
            .count(),
        0
    );
}

#[test]
fn construction_lines_on_request() {
    assert!(!drawing(PORCH, &Options::default()).contains("class=\"construction\""));
    let s = drawing(
        PORCH,
        &Options {
            construction: true,
            ..Options::default()
        },
    );
    assert!(s.contains(r#"<g class="construction" stroke="black""#));
    // the substyle and the two arms of the cross at the foot
    assert_eq!(s.matches(r#"<line class="substyle""#).count(), 1);
    let group = s.split(r#"<g class="construction""#).nth(1).unwrap();
    let group = &group[..group.find("</g>").unwrap()];
    assert_eq!(group.matches("<line ").count(), 3);
}
