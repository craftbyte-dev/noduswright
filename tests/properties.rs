//! Properties that hold for any dial, tried on many made up at random.
//!
//! The numbers come from a small seeded generator, so a failure names its
//! seed and can be run again exactly.

mod common;

use common::close;
use noduswright::angle;
use noduswright::coord;
use noduswright::dial::{Dial, Gnomon};
use noduswright::face::Face;
use noduswright::geom::Vec2;
use noduswright::hours::{self, Segment};
use noduswright::plane::Plane;
use noduswright::sky;
use noduswright::time::Date;

/// A xorshift generator, enough for picking test cases.
struct Rng(u64);

impl Rng {
    fn new(seed: u64) -> Rng {
        Rng(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1)
    }

    fn next(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.0 = x;
        x
    }

    /// A number in `[lo, hi)`.
    fn uniform(&mut self, lo: f64, hi: f64) -> f64 {
        lo + (hi - lo) * (self.next() >> 11) as f64 / (1u64 << 53) as f64
    }
}

/// A dial at a random place on a random plane, with its foot at the origin.
fn random_dial(rng: &mut Rng) -> Dial {
    let lat = rng.uniform(-65.0, 65.0);
    let plane = Plane::new(rng.uniform(0.0, 360.0), rng.uniform(0.0, 180.0)).unwrap();
    Dial::new(
        lat,
        plane,
        Gnomon {
            foot: Vec2::new(rng.uniform(-50.0, 50.0), rng.uniform(-50.0, 50.0)),
            height: rng.uniform(10.0, 200.0),
        },
    )
}

#[test]
fn a_shadow_reads_back_to_its_sun() {
    for seed in 0..300 {
        let mut rng = Rng::new(seed);
        let d = random_dial(&mut rng);
        let (dec, ha) = (rng.uniform(-23.44, 23.44), rng.uniform(-180.0, 180.0));
        let Some(p) = d.shadow_at(dec, ha) else {
            continue;
        };
        let (dec2, ha2) = sky::equatorial(d.latitude, d.nodus() - d.plane.from_face(p, 0.0));
        close(&format!("seed {seed} declination"), dec2, dec, 1e-7);
        close(
            &format!("seed {seed} hour angle"),
            angle::signed(ha2 - ha),
            0.0,
            1e-7,
        );
    }
}

#[test]
fn hour_lines_hold_their_hour_and_meet_at_the_centre() {
    let mut drawn = 0;
    for seed in 0..300 {
        let mut rng = Rng::new(1000 + seed);
        let d = random_dial(&mut rng);
        let ha = rng.uniform(-150.0, 150.0);
        let Some(line) = hours::hour_line(&d, ha, -23.44, 23.44, 5000.0) else {
            continue;
        };
        drawn += 1;
        for p in [line.segment.a, line.segment.b, line.segment.midpoint()] {
            let (_, h) = sky::equatorial(d.latitude, d.nodus() - d.plane.from_face(p, 0.0));
            close(&format!("seed {seed}"), angle::signed(h - ha), 0.0, 1e-6);
        }
        if let Some(c) = d.centre() {
            let s = line.segment;
            let scale = s.len().max(1.0) * (s.a.dist(c) + s.b.dist(c)).max(1.0);
            close(
                &format!("seed {seed} through the centre"),
                (s.b - s.a).cross(c - s.a) / scale,
                0.0,
                1e-6,
            );
        }
    }
    assert!(drawn > 100, "only {drawn} lines drawn");
}

#[test]
fn style_lines_follow_the_general_formula() {
    let mut checked = 0;
    for seed in 0..300 {
        let mut rng = Rng::new(2000 + seed);
        let d = random_dial(&mut rng);
        let pol = d.polar();
        if pol.style_height < 1.0 {
            continue;
        }
        let ha = rng.uniform(-150.0, 150.0);
        let Some(seg) = hours::style_line(&d, ha, -23.44, 23.44, 1e5) else {
            continue;
        };
        let got = angle::tan(seg.heading() - pol.substyle).abs();
        let want = (angle::sin(pol.style_height) * angle::tan(ha - pol.longitude_difference)).abs();
        let tol = 1e-6 * (1.0 + want * want);
        close(&format!("seed {seed}"), got, want, tol);
        checked += 1;
    }
    assert!(checked > 100, "only {checked} checked");
}

#[test]
fn clipped_pieces_stay_inside_a_convex_face() {
    for seed in 0..300 {
        let mut rng = Rng::new(3000 + seed);
        // a random convex polygon: points round a circle in order
        let n = 3 + (rng.next() % 6) as usize;
        let mut angles: Vec<f64> = (0..n).map(|_| rng.uniform(0.0, 360.0)).collect();
        angles.sort_by(f64::total_cmp);
        let pts: Vec<Vec2> = angles
            .iter()
            .map(|a| Vec2::new(100.0 * angle::cos(*a), 100.0 * angle::sin(*a)))
            .collect();
        let centroid = pts.iter().fold(Vec2::new(0.0, 0.0), |acc, p| acc + *p) * (1.0 / n as f64);
        let face = Face::Polygon(pts);
        if face.check().is_err() {
            continue;
        }
        let seg = Segment {
            a: Vec2::new(rng.uniform(-150.0, 150.0), rng.uniform(-150.0, 150.0)),
            b: Vec2::new(rng.uniform(-150.0, 150.0), rng.uniform(-150.0, 150.0)),
        };
        let pieces = face.clip_segment(seg);
        // a convex face leaves at most one piece
        assert!(pieces.len() <= 1, "seed {seed}");
        for p in &pieces {
            for t in [0.0, 0.25, 0.5, 0.75, 1.0] {
                let q = p.a.lerp(p.b, t);
                // a whisker of slack for points on the edge, moving them
                // towards the middle of the face, which is always inside
                let inside = face.contains(q) || face.contains(q.lerp(centroid, 1e-9));
                assert!(inside, "seed {seed}: {q:?}");
            }
        }
    }
}

#[test]
fn written_coordinates_read_back() {
    for seed in 0..500 {
        let mut rng = Rng::new(4000 + seed);
        let lat = rng.uniform(-90.0, 90.0);
        let lon = rng.uniform(-180.0, 180.0);
        let back_lat = coord::parse_latitude(&angle::format_dm(lat, 'N', 'S')).unwrap();
        let back_lon = coord::parse_longitude(&angle::format_dm(lon, 'E', 'W')).unwrap();
        // written to the nearest minute
        close(
            &format!("seed {seed} lat"),
            back_lat,
            lat,
            0.5 / 60.0 + 1e-9,
        );
        close(
            &format!("seed {seed} lon"),
            back_lon,
            lon,
            0.5 / 60.0 + 1e-9,
        );
    }
}

#[test]
fn julian_days_round_trip() {
    let start = Date::new(1600, 1, 1).unwrap();
    for seed in 0..500 {
        let mut rng = Rng::new(5000 + seed);
        let n = (rng.next() % 200_000) as i64;
        let day = start.add_days(n);
        assert_eq!(start.days_until(day), n, "seed {seed}");
        let hours = rng.uniform(0.0, 24.0);
        let (back, h) = Date::from_julian_day(day.julian_day(hours));
        assert_eq!(back, day, "seed {seed}");
        close(&format!("seed {seed}"), h, hours, 1e-6);
        assert!(Date::new(day.year, day.month, day.day).is_ok());
    }
}
