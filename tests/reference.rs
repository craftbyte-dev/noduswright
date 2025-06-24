//! The printed reference is a dial in its own right, and a sound one.

use noduswright::check::{self, Level};
use noduswright::layout;
use noduswright::reference::REFERENCE;
use noduswright::spec::{Design, Lines};

#[test]
fn the_reference_reads() {
    let d = Design::parse(REFERENCE).unwrap();
    assert_eq!(d.name, "Reference dial");
    assert_eq!(d.lines.len(), 8);
    assert!(matches!(d.lines[0], Lines::Hours { .. }));
    assert!(matches!(d.lines[1], Lines::Mean { .. }));
    assert!(matches!(d.lines[2], Lines::Declinations(_)));
    assert!(matches!(d.lines[7], Lines::Sky(_)));
    assert_eq!(d.numerals.summer, Some(1.0));
    assert_eq!(d.drawing.units, "mm");
}

#[test]
fn the_reference_checks_clean() {
    let d = Design::parse(REFERENCE).unwrap();
    let plan = layout::lay_out(&d);
    let warnings: Vec<String> = check::check(&d, &plan)
        .into_iter()
        .filter(|i| i.level == Level::Warning)
        .map(|i| i.to_string())
        .collect();
    assert!(warnings.is_empty(), "{warnings:?}");
}

#[test]
fn every_table_and_kind_is_shown() {
    for table in [
        "[place]",
        "[plane]",
        "[gnomon]",
        "[face]",
        "[numerals]",
        "[drawing]",
    ] {
        assert!(REFERENCE.contains(table), "{table}");
    }
    for kind in [
        "hours",
        "mean",
        "declinations",
        "italian",
        "babylonian",
        "temporary",
        "altitude",
        "azimuth",
    ] {
        assert!(REFERENCE.contains(&format!("kind = \"{kind}\"")), "{kind}");
    }
    // the commented alternatives name the other shapes and the style length
    assert!(REFERENCE.contains("shape = \"circle\""));
    assert!(REFERENCE.contains("shape = \"polygon\""));
    assert!(REFERENCE.contains("# style = "));
    assert!(REFERENCE.contains("kind = \"horizon\" and nothing else"));
}

#[test]
fn the_format_command_prints_it() {
    let mut out = Vec::new();
    let mut err = Vec::new();
    let code = noduswright::cli::run(["noduswright", "format"], &mut out, &mut err);
    assert_eq!(code, noduswright::cli::OK);
    assert_eq!(String::from_utf8(out).unwrap(), REFERENCE);
}
