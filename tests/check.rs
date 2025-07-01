use noduswright::check::{self, Issue, Level};
use noduswright::layout;
use noduswright::spec::Design;

const PORCH: &str = include_str!("testdata/porch.toml");

fn issues(text: &str) -> Vec<String> {
    let d = Design::parse(text).unwrap();
    check::check(&d, &layout::lay_out(&d))
        .iter()
        .map(Issue::to_string)
        .collect()
}

#[test]
fn the_porch_misses_its_early_hours() {
    assert_eq!(
        issues(PORCH),
        [
            "warning: 6 is never lit on this face",
            "warning: 7 is never lit on this face",
            "warning: 8 is lit but misses the face",
            // the midsummer sun at six in the evening just reaches the wall,
            // grazing it, and throws the shadow far off the side
            "warning: 18 is lit but misses the face",
            // a dial of apparent time says how far it runs from the clocks
            "note: to get clock time add between -16m 56s and +13m 46s to the dial through the year; noduswright eot makes the table",
        ]
    );
}

#[test]
fn a_tall_gnomon_loses_the_summer_line() {
    let tall = PORCH.replace("height = 120", "height = 400");
    let found = issues(&tall);
    assert!(
        found.contains(
            &"warning: the summer solstice line misses the face: the gnomon may be too tall for it"
                .to_string()
        ),
        "{found:?}"
    );
}

#[test]
fn a_foot_off_the_face() {
    let off = PORCH.replace("foot = [300, 380]", "foot = [300, 500]");
    assert!(issues(&off).contains(&"warning: the foot of the gnomon is off the face".to_string()));
}

#[test]
fn notes_about_the_style_and_the_light() {
    // a north wall at 52 north: the style is low and the sun rarely there
    let north = PORCH.replace("facing = 200.5", "facing = 0");
    let found = issues(&north);
    assert!(
        found
            .iter()
            .any(|m| m.starts_with("note: the face is lit for only 0.0 hours")),
        "{found:?}"
    );
    // a polar dial's style lies along the face
    let polar = PORCH
        .replace("tilt = 90", "tilt = 52.2")
        .replace("facing = 200.5", "facing = 180");
    let found = issues(&polar);
    assert!(
        found
            .iter()
            .any(|m| m.starts_with("note: the style stands only 0.0° off the face")),
        "{found:?}"
    );
}

#[test]
fn crowded_hour_lines() {
    // quarter hours on a horizontal dial at 52 north crowd near noon
    let crowd = r#"
        [place]
        latitude = 52
        [plane]
        tilt = 0
        [gnomon]
        foot = [0, 0]
        height = 20
        [[lines]]
        kind = "hours"
        from = "11:00"
        to = "13:00"
        every = 15
        extent = "style"
        "#;
    let found = issues(crowd);
    // on a face 200 across the numbers need 8 of room, and quarter hours
    // round noon are 6 apart where they would be written
    assert_eq!(found.len(), 9, "{found:?}");
    assert!(found[8].starts_with("note: to get clock time add between "));
    assert_eq!(
        found[0],
        "note: the numbers for 11 and 11:15 would be only 6.3 apart"
    );
    assert_eq!(
        found[4],
        "note: the numbers for 12 and 12:15 would be only 6.0 apart"
    );
}

#[test]
fn a_design_without_hours() {
    let dates_only = PORCH.replace(
        "kind = \"hours\"\nfrom = \"06:00\"\nto = \"18:00\"",
        "kind = \"declinations\"\nvalues = [5.0]",
    );
    assert!(issues(&dates_only).contains(&"note: no hour lines are asked for".to_string()));
}

#[test]
fn levels_and_display() {
    let i = Issue {
        level: Level::Note,
        message: "x".into(),
    };
    assert_eq!(i.to_string(), "note: x");
    assert!(Level::Warning < Level::Note);
}

#[test]
fn the_check_says_how_tall_the_gnomon_can_be() {
    let tall = PORCH.replace("height = 120", "height = 400");
    let found = issues(&tall);
    assert!(
        found.contains(&"warning: a gnomon 400 high throws the shadows round noon off the face; 152 would keep them on".to_string()),
        "{found:?}"
    );
    let short = PORCH.replace("height = 120", "height = 40");
    let found = issues(&short);
    assert!(
        found.contains(
            &"note: the gnomon could stand 152 high and spread the lines over more of the face"
                .to_string()
        ),
        "{found:?}"
    );
    // the porch as drawn is between the two
    assert!(!issues(PORCH).iter().any(|m| m.contains("gnomon")));
}
