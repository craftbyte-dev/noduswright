mod common;

use common::close;
use noduswright::angle;
use noduswright::dial::{Dial, Gnomon};
use noduswright::geom::Vec2;
use noduswright::hours::{self, Setting};
use noduswright::plane::Plane;

const EPS: f64 = 23.44;

fn table(lat: f64, plane: Plane) -> Vec<Setting> {
    let d = Dial::new(
        lat,
        plane,
        Gnomon {
            foot: Vec2::new(0.0, 0.0),
            height: 1.0,
        },
    );
    hours::setting_out(&d, &hours::times(0.0, 24.0, 60.0), -EPS, EPS)
}

fn at(t: &[Setting], time: f64) -> Setting {
    *t.iter().find(|s| s.time == time).unwrap()
}

#[test]
fn horizontal_dial_from_north() {
    let t = table(52.0, Plane::horizontal());
    for h in [8.0, 10.0, 12.0, 15.0, 17.0] {
        let want = angle::atan(angle::sin(52.0) * angle::tan(15.0 * (h - 12.0)));
        close(&format!("{h}"), at(&t, h).from_reference, want, 1e-6);
        close("substyle is north", at(&t, h).from_substyle, want, 1e-6);
    }
    // six o'clock lines run due east and west, and the summer sun reaches
    // the hours beyond them
    close("six", at(&t, 6.0).from_reference, -90.0, 1e-6);
    // past six the line swings round beyond east and west
    let past = 180.0 + angle::atan(angle::sin(52.0) * angle::tan(105.0));
    close("seven pm", at(&t, 19.0).from_reference, past, 1e-6);
    assert!(t.iter().all(|s| s.offset.is_none()));
    assert_eq!(t.first().unwrap().time, 4.0);
    assert_eq!(t.last().unwrap().time, 20.0);
}

#[test]
fn south_wall_from_straight_down() {
    let t = table(52.0, Plane::vertical(180.0));
    assert_eq!(t.len(), 11, "seven to five");
    for h in [7.0, 9.0, 12.0, 14.0, 17.0] {
        let want = angle::atan(angle::cos(52.0) * angle::tan(15.0 * (h - 12.0)));
        // afternoon lines lie to the right of the vertical: anticlockwise
        // as the face is seen, so negative
        close(&format!("{h}"), at(&t, h).from_reference, -want, 1e-6);
    }
}

#[test]
fn declining_wall_from_its_substyle() {
    let (lat, dec) = (52.0, 30.0);
    let plane = Plane::vertical(180.0 + dec);
    let pol = plane.polar(lat);
    let t = table(lat, plane);
    for s in &t {
        let h = 15.0 * (s.time - 12.0) - pol.longitude_difference;
        let want = angle::atan(angle::sin(pol.style_height) * angle::tan(h));
        close(
            &format!("{}", s.time),
            angle::tan(s.from_substyle),
            angle::tan(-want),
            1e-6,
        );
    }
    // the noon line of every wall is vertical, since the meridian plane is
    close("noon", at(&t, 12.0).from_reference, 0.0, 1e-9);
}

#[test]
fn polar_dial_offsets() {
    let t = table(52.0, Plane::new(180.0, 52.0).unwrap());
    for s in &t {
        let h = 15.0 * (s.time - 12.0);
        close(
            &format!("{}", s.time),
            s.offset.unwrap(),
            angle::tan(h),
            1e-6,
        );
        assert_eq!(s.from_substyle, 0.0);
    }
    assert!(t.iter().all(|s| s.time > 6.0 && s.time < 18.0));
}
