use std::path::Path;

use noduswright::error::Error;
use noduswright::face::FaceError;
use noduswright::place::PlaceError;
use noduswright::plane::PlaneError;
use noduswright::spec::SpecError;
use noduswright::time::TimeError;

#[test]
fn wrapped_errors_keep_their_words() {
    let cases: Vec<(Error, &str)> = vec![
        (
            TimeError::BadTime("x".into()).into(),
            "\"x\" is not a time like 14:30",
        ),
        (
            PlaceError::Zone(20.0).into(),
            "zone 20 hours is not a time zone",
        ),
        (PlaneError::Tilt(-4.0).into(), "tilt -4 is outside 0 to 180"),
        (FaceError::NoArea.into(), "the polygon encloses no area"),
        (
            SpecError::Field {
                field: "plane".into(),
                message: "no".into(),
            }
            .into(),
            "plane: no",
        ),
    ];
    for (e, want) in cases {
        assert_eq!(e.to_string(), want);
    }
}

#[test]
fn options_and_files_are_named() {
    assert_eq!(
        Error::option("--lat", "too far north").to_string(),
        "--lat: too far north"
    );
    assert_eq!(
        Error::file(Path::new("out/dial.svg"), "no such directory").to_string(),
        "out/dial.svg: no such directory"
    );
    let io = std::io::Error::new(std::io::ErrorKind::BrokenPipe, "pipe closed");
    assert_eq!(
        Error::from(io).to_string(),
        "writing the output: pipe closed"
    );
}

#[test]
fn toml_messages_lose_their_trailing_newline() {
    let e = SpecError::Toml("bad key\n\n".into());
    assert_eq!(e.to_string(), "bad key");
}
