use noduswright::export::{self, csv_field};
use noduswright::layout;
use noduswright::spec::Design;

const PORCH: &str = include_str!("testdata/porch.toml");

fn rows(text: &str) -> Vec<Vec<String>> {
    let plan = layout::lay_out(&Design::parse(text).unwrap());
    export::csv(&plan)
        .lines()
        .map(|l| l.split(',').map(str::to_string).collect())
        .collect()
}

#[test]
fn fields_are_quoted_only_when_needed() {
    assert_eq!(csv_field("noon"), "noon");
    assert_eq!(csv_field("a,b"), "\"a,b\"");
    assert_eq!(csv_field("the \"porch\""), "\"the \"\"porch\"\"\"");
    assert_eq!(csv_field("two\nlines"), "\"two\nlines\"");
}

#[test]
fn the_porch_as_rows() {
    let r = rows(PORCH);
    assert_eq!(r[0], ["kind", "label", "piece", "point", "x", "y"]);
    assert_eq!(r[1], ["foot", "", "0", "0", "300.0000", "380.0000"]);
    // the porch centre is off the face, so the outline follows the foot
    assert_eq!(r[2], ["face", "", "0", "0", "0.0000", "0.0000"]);
    assert_eq!(r[6], ["face", "", "0", "4", "0.0000", "0.0000"]);
    let hours: Vec<&Vec<String>> = r.iter().filter(|row| row[0] == "hour").collect();
    assert_eq!(hours.len(), 18, "nine lines of two ends");
    let noon: Vec<&&Vec<String>> = hours.iter().filter(|row| row[1] == "12").collect();
    assert_eq!(noon[0][4], noon[1][4], "the noon line is upright");
    let dates = r.iter().filter(|row| row[0] == "date").count();
    assert_eq!(dates, 94 + 131 + 112);
    // every row has six fields
    assert!(r.iter().all(|row| row.len() == 6));
}

#[test]
fn every_kind_of_line_is_written() {
    let r = rows(include_str!("testdata/italian.toml"));
    assert!(r
        .iter()
        .any(|row| row[0] == "counted" && row[1] == "italian 23"));
    assert!(r
        .iter()
        .any(|row| row[0] == "counted" && row[1] == "temporary 6"));
    let r = rows(include_str!("testdata/garden.toml"));
    let mean = r
        .iter()
        .filter(|row| row[0] == "mean" && row[1] == "12")
        .count();
    assert_eq!(mean, 366 + 183);
    assert!(r.iter().any(|row| row[0] == "centre"));
    // the second piece of one o'clock is numbered 1 and starts again at 0
    assert!(r
        .iter()
        .any(|row| row[0] == "mean" && row[1] == "13" && row[2] == "1" && row[3] == "0"));
}

#[test]
fn dated_lines_carry_their_date() {
    let text = PORCH.replace(
        "set = \"solstices\"",
        "set = \"solstices\"\ndates = [\"2025-05-01\"]",
    );
    let plan = layout::lay_out(&Design::parse(&text).unwrap());
    let out = export::csv(&plan);
    assert!(out.contains("\ndate,2025-05-01,0,0,"));
}
