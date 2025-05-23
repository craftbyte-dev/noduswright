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
    assert_eq!(dates, 39 + 28 + 25);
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

fn doc(text: &str) -> serde_json::Value {
    let plan = layout::lay_out(&Design::parse(text).unwrap());
    serde_json::from_str(&export::json(&plan)).unwrap()
}

#[test]
fn json_of_the_porch() {
    let d = doc(PORCH);
    assert_eq!(d["name"], "South porch");
    assert_eq!(
        d["face"],
        serde_json::json!({"shape": "rectangle", "width": 600.0, "height": 450.0})
    );
    assert_eq!(d["foot"], serde_json::json!([300.0, 380.0]));
    assert!(d["centre"].is_null());
    let hours = d["hours"].as_array().unwrap();
    assert_eq!(hours.len(), 13);
    assert_eq!(hours[0]["label"], "6");
    assert_eq!(hours[0]["numeral"], "6");
    assert_eq!(hours[0]["pieces"].as_array().unwrap().len(), 0);
    let noon = &hours[6];
    assert_eq!(noon["time"], 12.0);
    let seg = noon["pieces"][0].as_array().unwrap();
    assert_eq!(seg[0][0], seg[1][0]);
    let dates = d["dates"].as_array().unwrap();
    assert_eq!(dates.len(), 3);
    assert_eq!(dates[1]["declination"], 0.0);
    assert_eq!(dates[0]["pieces"][0].as_array().unwrap().len(), 39);
    assert!(d["mean"].as_array().unwrap().is_empty());
}

#[test]
fn json_of_other_faces_and_lines() {
    let round = include_str!("testdata/garden.toml").replace(
        "shape = \"rectangle\"\nwidth = 400\nheight = 400",
        "shape = \"circle\"\ncentre = [200, 200]\nradius = 200",
    );
    let d = doc(&round);
    assert_eq!(d["face"]["shape"], "circle");
    assert_eq!(d["face"]["centre"], serde_json::json!([200.0, 200.0]));
    assert_eq!(d["mean"].as_array().unwrap().len(), 3);
    assert!(d["centre"].is_array());
    let tri = PORCH.replace(
        "shape = \"rectangle\"\nwidth = 600\nheight = 450",
        "shape = \"polygon\"\npoints = [[0, 0], [600, 0], [300, 450]]",
    );
    assert_eq!(doc(&tri)["face"]["points"].as_array().unwrap().len(), 3);
    let it = doc(include_str!("testdata/italian.toml"));
    let counted = it["counted"].as_array().unwrap();
    assert_eq!(counted[0]["count"], "italian");
    assert_eq!(counted[0]["hour"], 15);
}

#[test]
fn sky_lines_are_exported() {
    let r = rows(include_str!("testdata/sky.toml"));
    assert!(r
        .iter()
        .any(|row| row[0] == "sky" && row[1] == "altitude 45°"));
    let d = doc(include_str!("testdata/sky.toml"));
    let sky = d["sky"].as_array().unwrap();
    assert_eq!(sky.len(), 8);
    assert_eq!(sky[7]["label"], "horizon");
    assert!(sky[7]["pieces"].as_array().unwrap().is_empty());
}

/// The DXF as (code, value) pairs.
fn dxf_pairs(text: &str) -> Vec<(i32, String)> {
    let plan = layout::lay_out(&Design::parse(text).unwrap());
    let out = export::dxf(&plan);
    let lines: Vec<&str> = out.lines().collect();
    assert_eq!(lines.len() % 2, 0, "codes and values come in pairs");
    lines
        .chunks(2)
        .map(|c| (c[0].trim().parse().unwrap(), c[1].to_string()))
        .collect()
}

#[test]
fn dxf_of_the_porch() {
    let pairs = dxf_pairs(PORCH);
    let count = |kind: &str| pairs.iter().filter(|(c, v)| *c == 0 && v == kind).count();
    assert_eq!(count("SECTION"), 2);
    assert_eq!(count("ENDSEC"), 2);
    assert_eq!(count("EOF"), 1);
    assert_eq!(count("LINE"), 9);
    assert_eq!(count("POLYLINE"), 1 + 3);
    assert_eq!(count("SEQEND"), 4);
    assert_eq!(count("TEXT"), 9);
    assert_eq!(count("CIRCLE"), 1);
    assert!(pairs.contains(&(1, "AC1009".to_string())));
    // every entity is on a layer
    let layers: std::collections::BTreeSet<&str> = pairs
        .iter()
        .filter(|(c, _)| *c == 8)
        .map(|(_, v)| v.as_str())
        .collect();
    assert_eq!(
        layers.into_iter().collect::<Vec<_>>(),
        ["DATES", "FACE", "GNOMON", "HOURS", "NUMERALS"]
    );
    // the foot is where the spec put it
    let circle = pairs
        .iter()
        .position(|p| p == &(0, "CIRCLE".to_string()))
        .unwrap();
    assert_eq!(pairs[circle + 2], (10, "300.000000".to_string()));
    assert_eq!(pairs[circle + 3], (20, "380.000000".to_string()));
}

#[test]
fn dxf_layers_for_every_kind_of_line() {
    let pairs = dxf_pairs(include_str!("testdata/garden.toml"));
    assert!(pairs.contains(&(8, "MEAN".to_string())));
    let pairs = dxf_pairs(include_str!("testdata/italian.toml"));
    assert!(pairs.contains(&(8, "COUNTED".to_string())));
    let pairs = dxf_pairs(include_str!("testdata/sky.toml"));
    assert!(pairs.contains(&(8, "SKY".to_string())));
    // the face outline is one closed polyline
    let first = pairs
        .iter()
        .position(|p| p == &(0, "POLYLINE".to_string()))
        .unwrap();
    assert_eq!(pairs[first + 1], (8, "FACE".to_string()));
    assert!(pairs[first..].iter().any(|p| p == &(70, "1".to_string())));
}
