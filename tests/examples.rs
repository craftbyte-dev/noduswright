//! Every example dial is laid out, drawn and checked, and every point of it
//! is tested against the sun that would throw it.

mod common;

use std::path::PathBuf;

use common::close;
use noduswright::check::{self, Level};
use noduswright::geom::Vec2;
use noduswright::layout;
use noduswright::sky;
use noduswright::spec::Design;
use noduswright::svg;

fn examples() -> Vec<PathBuf> {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("examples");
    let mut found: Vec<PathBuf> = std::fs::read_dir(dir)
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| p.extension().is_some_and(|x| x == "toml"))
        .collect();
    found.sort();
    found
}

fn sun_for(d: &Design, p: Vec2) -> (f64, f64) {
    let dial = d.dial();
    sky::equatorial(dial.latitude, dial.nodus() - dial.plane.from_face(p, 0.0))
}

#[test]
fn there_are_eight_examples() {
    let names: Vec<String> = examples()
        .iter()
        .map(|p| p.file_stem().unwrap().to_string_lossy().into_owned())
        .collect();
    assert_eq!(
        names,
        [
            "church-porch",
            "garden-horizontal",
            "lawn-months",
            "polar-dial",
            "reclining-slate",
            "sydney-north-wall",
            "venetian-italian",
            "zone-time-garden"
        ]
    );
}

#[test]
fn every_example_checks_clean() {
    for path in examples() {
        let d = Design::load(&path).unwrap();
        let plan = layout::lay_out(&d);
        let warnings: Vec<String> = check::check(&d, &plan)
            .into_iter()
            .filter(|i| i.level == Level::Warning)
            .map(|i| i.to_string())
            .collect();
        assert!(warnings.is_empty(), "{}: {warnings:?}", path.display());
    }
}

#[test]
fn every_hour_line_point_is_at_its_hour() {
    for path in examples() {
        let d = Design::load(&path).unwrap();
        let plan = layout::lay_out(&d);
        for h in &plan.hours {
            for seg in &h.pieces {
                for p in [seg.a, seg.b, seg.midpoint()] {
                    // the centre of a dial belongs to every hour
                    if plan.centre.is_some_and(|c| c.dist(p) < 1e-6) {
                        continue;
                    }
                    let (_, ha) = sun_for(&d, p);
                    let want = h.hour_angle;
                    close(
                        &format!("{} {}", path.display(), h.label),
                        noduswright::angle::signed(ha - want),
                        0.0,
                        1e-6,
                    );
                }
            }
        }
    }
}

#[test]
fn every_date_line_point_is_at_its_declination() {
    for path in examples() {
        let d = Design::load(&path).unwrap();
        let plan = layout::lay_out(&d);
        for c in &plan.curves {
            for piece in &c.pieces {
                let last = piece.len() - 1;
                for (k, p) in piece.iter().enumerate() {
                    // points inside a piece are samples of the true curve;
                    // the two ends were cut by the face from a chord, which
                    // strays from the curve by up to the drawing tolerance
                    let tol = if k == 0 || k == last { 2e-2 } else { 1e-6 };
                    close(
                        &format!("{} {}", path.display(), c.label),
                        sun_for(&d, *p).0,
                        c.declination,
                        tol,
                    );
                }
            }
        }
    }
}

#[test]
fn every_example_draws() {
    for path in examples() {
        let d = Design::load(&path).unwrap();
        let s = svg::render(&layout::lay_out(&d), &svg::Options::default());
        assert!(s.starts_with("<svg "), "{}", path.display());
        assert!(s.contains(&format!("<title>{}</title>", svg::escape(&d.name))));
        assert!(s.matches("<line ").count() + s.matches("<polyline ").count() > 3);
    }
}

#[test]
fn the_southern_wall_has_its_afternoon_on_the_left() {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("examples/sydney-north-wall.toml");
    let d = Design::load(&path).unwrap();
    let plan = layout::lay_out(&d);
    let x_at = |label: &str| {
        let h = plan.hours.iter().find(|h| h.label == label).unwrap();
        h.pieces[0].midpoint().x
    };
    assert!(x_at("15") < x_at("12") && x_at("12") < x_at("9"));
}

#[test]
fn the_cornish_garden_keeps_the_clocks() {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("examples/zone-time-garden.toml");
    let d = Design::load(&path).unwrap();
    let plan = layout::lay_out(&d);
    // twenty minutes of longitude west turn every line five degrees round
    for h in &plan.hours {
        let seg = h.pieces[0];
        let (_, ha) = sun_for(&d, seg.b);
        close(
            &h.label,
            ha,
            15.0 * (h.time - 12.0) - (5.0 + 4.0 / 60.0),
            1e-6,
        );
    }
    let noon = plan.hours.iter().find(|h| h.label == "12").unwrap();
    assert_eq!(noon.numeral.as_deref(), Some("12"));
    assert_eq!(noon.summer.as_deref(), Some("13"));
    assert_eq!(plan.mean.len(), 1);
    assert_eq!(plan.mean[0].pieces.len(), 1);
}
