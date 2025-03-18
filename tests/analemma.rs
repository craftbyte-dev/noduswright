use noduswright::analemma::{self, Clock, Half};
use noduswright::dial::{Dial, Gnomon};
use noduswright::geom::Vec2;
use noduswright::place::Place;
use noduswright::plane::Plane;
use noduswright::sun;
use noduswright::time::Date;

fn horizontal(place: &Place) -> Dial {
    Dial::new(
        place.latitude,
        Plane::horizontal(),
        Gnomon {
            foot: Vec2::new(0.0, 0.0),
            height: 100.0,
        },
    )
}

fn greenwich() -> Place {
    Place::new(51.4769, 0.0, 0.0).unwrap()
}

#[test]
fn noon_figure_of_eight_closes() {
    let p = greenwich();
    let d = horizontal(&p);
    let pieces = analemma::mean_time_line(&d, &p, Clock::Zone, Half::Both, 2025, 12.0, 1e4);
    assert_eq!(pieces.len(), 1);
    let line = &pieces[0];
    assert_eq!(line.len(), 366);
    // 365 days on, the sun is a quarter of a day short of where it started
    assert!(
        line[0].dist(line[365]) < 1.0,
        "{:?} {:?}",
        line[0],
        line[365]
    );
}

#[test]
fn noon_line_crosses_the_meridian_four_times() {
    let p = greenwich();
    let d = horizontal(&p);
    let line = &analemma::mean_time_line(&d, &p, Clock::Zone, Half::Both, 2025, 12.0, 1e4)[0];
    // the noon line of apparent time is x = 0 through the foot
    let crossings = line
        .windows(2)
        .filter(|w| w[0].x.signum() != w[1].x.signum())
        .count();
    assert_eq!(crossings, 4);
}

#[test]
fn width_is_the_equation_of_time() {
    let p = greenwich();
    let d = horizontal(&p);
    let line = &analemma::mean_time_line(&d, &p, Clock::Zone, Half::Both, 2025, 12.0, 1e4)[0];
    // each day's point is the shadow at that day's declination with the sun
    // off the meridian by the equation of time, a quarter degree a minute
    for (month, day) in [(11, 3), (2, 11), (7, 26)] {
        let date = Date::new(2025, month, day).unwrap();
        let s = sun::on(date, 12.0);
        let want = d
            .shadow_at(s.declination, s.equation_of_time / 4.0)
            .unwrap();
        let got = line[date.ordinal() as usize - 1];
        assert!(got.close_to(want, 1e-9), "{date}: {got:?} {want:?}");
    }
    // the sun is ahead in the autumn, so the figure reaches furthest east
    // then; it is behind in the winter and early spring, furthest west
    let index_of = |better: fn(f64, f64) -> bool| {
        (0..line.len())
            .reduce(|a, b| if better(line[b].x, line[a].x) { b } else { a })
            .unwrap()
    };
    let east = index_of(|a, b| a > b);
    let west = index_of(|a, b| a < b);
    assert!((290..350).contains(&east), "east on day {east}");
    assert!((15..75).contains(&west), "west on day {west}");
    assert!(line[east].x > 0.0 && line[west].x < 0.0);
}

#[test]
fn zone_time_carries_the_longitude_correction() {
    // Bristol keeps Greenwich time but lies ten minutes west of it, so at
    // noon by the clock the sun has not yet reached the meridian and the
    // shadow falls west of the apparent noon line
    let bristol = Place::new(51.45, -2.5833, 0.0).unwrap();
    let d = horizontal(&bristol);
    let zone = &analemma::mean_time_line(&d, &bristol, Clock::Zone, Half::Both, 2025, 12.0, 1e4)[0];
    let local =
        &analemma::mean_time_line(&d, &bristol, Clock::Local, Half::Both, 2025, 12.0, 1e4)[0];
    let mean_x = |l: &Vec<Vec2>| l.iter().map(|q| q.x).sum::<f64>() / l.len() as f64;
    assert!(mean_x(zone) < mean_x(local) - 1.0);
    // local mean time is centred on the meridian
    assert!(mean_x(local).abs() < 1.0, "{}", mean_x(local));
}

#[test]
fn halves_of_the_year() {
    let p = greenwich();
    let d = horizontal(&p);
    let rising = &analemma::mean_time_line(&d, &p, Clock::Zone, Half::Rising, 2025, 12.0, 1e4)[0];
    let falling = &analemma::mean_time_line(&d, &p, Clock::Zone, Half::Falling, 2025, 12.0, 1e4)[0];
    // each half starts at one solstice and ends at the other
    let len = |q: &Vec2| q.len();
    assert!(
        len(&rising[0]) > len(rising.last().unwrap()),
        "winter shadows are long"
    );
    assert!(len(&falling[0]) < len(falling.last().unwrap()));
    assert!(rising.len() > 170 && rising.len() < 190, "{}", rising.len());
    assert!(
        falling.len() > 175 && falling.len() < 190,
        "{}",
        falling.len()
    );
    // the two halves meet at the solstices
    assert!(rising.last().unwrap().dist(falling[0]) < 0.5);
}

#[test]
fn a_wall_loses_part_of_the_figure() {
    // at three in the afternoon the summer sun is round past a south east
    // wall, while the winter sun still shines on it
    let p = greenwich();
    let d = Dial::new(
        p.latitude,
        Plane::vertical(135.0),
        Gnomon {
            foot: Vec2::new(0.0, 0.0),
            height: 100.0,
        },
    );
    let pieces = analemma::mean_time_line(&d, &p, Clock::Zone, Half::Both, 2025, 15.0, 1e4);
    assert!(!pieces.is_empty());
    let points: usize = pieces.iter().map(Vec::len).sum();
    assert!(points < 366, "{points}");
    for piece in &pieces {
        assert!(piece.len() >= 2);
    }
}
