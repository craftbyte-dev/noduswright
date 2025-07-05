use std::process::Command;

use noduswright::cli;

/// What one run printed, and how it ended.
pub struct Run {
    pub code: i32,
    pub out: String,
    pub err: String,
}

pub fn run(args: &[&str]) -> Run {
    let mut out = Vec::new();
    let mut err = Vec::new();
    let mut full = vec!["noduswright"];
    full.extend_from_slice(args);
    let code = cli::run(full, &mut out, &mut err);
    Run {
        code,
        out: String::from_utf8(out).unwrap(),
        err: String::from_utf8(err).unwrap(),
    }
}

#[test]
fn help_and_version_go_to_stdout() {
    let r = run(&["--help"]);
    assert_eq!(r.code, cli::OK);
    assert!(r.out.contains("Set out sundials"));
    assert!(r.out.contains("sun"));
    let r = run(&["--version"]);
    assert_eq!(r.code, cli::OK);
    assert!(r.out.starts_with("noduswright 0."));
}

#[test]
fn unknown_commands_are_usage_errors() {
    let r = run(&["moon"]);
    assert_eq!(r.code, cli::USAGE);
    assert!(r.err.contains("moon"));
    let r = run(&["sun", "--date", "2025-06-21"]);
    assert_eq!(r.code, cli::USAGE);
    assert!(r.err.contains("--lat"));
}

#[test]
fn sun_through_midsummer_day() {
    let r = run(&[
        "sun",
        "--lat",
        "51 30 N",
        "--lon",
        "0 7 W",
        "--date",
        "2025-06-21",
    ]);
    assert_eq!(r.code, cli::OK, "{}", r.err);
    let lines: Vec<&str> = r.out.lines().collect();
    assert_eq!(lines[0], "2025-06-21 at 51°30'N 0°07'W, zone +00:00");
    assert_eq!(lines[1], "declination       23.44°");
    assert_eq!(lines[2], "equation of time  -1m 52s");
    assert_eq!(lines[3], "sunrise 03:43  noon 12:02  sunset 20:22");
    // the sun is up from four in the morning to eight at night
    let rows: Vec<&&str> = lines[5..].iter().collect();
    assert_eq!(rows.len(), 17);
    assert!(rows[0].starts_with("  04:00"));
    assert!(rows[16].starts_with("  20:00"));
    let noonish = rows.iter().find(|l| l.starts_with("  12:00")).unwrap();
    assert!(noonish.contains("61.9°"), "{noonish}");
}

#[test]
fn sun_in_the_polar_night() {
    let r = run(&[
        "sun",
        "--lat",
        "78.2",
        "--lon",
        "15.6",
        "--zone",
        "+1",
        "--date",
        "2025-12-21",
    ]);
    assert_eq!(r.code, cli::OK);
    assert!(r.out.contains("no sunrise or sunset"));
    assert!(r.out.contains("the sun stays below the horizon"));
}

#[test]
fn sun_rejects_bad_values() {
    let r = run(&["sun", "--lat", "95", "--date", "2025-06-21"]);
    assert_eq!(r.code, cli::PROBLEMS);
    assert_eq!(
        r.err,
        "noduswright: --lat: 95 is outside plus or minus 90\n"
    );
    let r = run(&["sun", "--lat", "52", "--date", "2025-13-01"]);
    assert_eq!(r.code, cli::PROBLEMS);
    assert!(r.err.contains("not a day of the calendar"));
    let r = run(&["sun", "--lat", "52", "--date", "2025-06-01", "--every", "0"]);
    assert_eq!(r.code, cli::PROBLEMS);
    let r = run(&["sun", "--lat", "52", "--lon", "x", "--date", "2025-06-01"]);
    assert!(r.err.starts_with("noduswright: --lon:"));
    let r = run(&[
        "sun",
        "--lat",
        "52",
        "--zone",
        "+20",
        "--date",
        "2025-06-01",
    ]);
    assert!(r.err.starts_with("noduswright: --zone:"));
}

#[test]
fn plane_of_a_declining_wall() {
    let r = run(&["plane", "--lat", "52", "--facing", "210"]);
    assert_eq!(r.code, cli::OK, "{}", r.err);
    assert!(r.out.contains("declination           30.00° west"));
    assert!(r.out.contains("reclination           0.00°"));
    assert!(r.out.contains("style height          32.22°"));
    assert!(r
        .out
        .contains("substyle              21.34° right of straight down"));
    assert!(r
        .out
        .contains("longitude difference  36.23°, 2h 25m after noon"));
}

#[test]
fn plane_names_the_special_cases() {
    let r = run(&["plane", "--lat", "52", "--facing", "180", "--tilt", "52"]);
    assert!(r.out.contains("a polar dial"));
    let r = run(&["plane", "--lat", "52", "--facing", "0", "--tilt", "38"]);
    assert!(r.out.contains("an equatorial dial"));
    let r = run(&["plane", "--lat", "52", "--facing", "135"]);
    assert!(r.out.contains("45.00° east"));
    assert!(r.out.contains("before noon"));
    assert!(r.out.contains("left of straight down"));
    let r = run(&["plane", "--lat", "52", "--tilt", "0"]);
    assert!(r.out.contains("substyle              north"));
    assert!(r.out.contains("longitude difference  0.00°, at noon"));
    let r = run(&["plane", "--lat", "-35", "--tilt", "0"]);
    assert!(r.out.contains("substyle              south\n"));
    let r = run(&["plane", "--lat", "52", "--facing", "180"]);
    assert!(r.out.contains("substyle              straight down"));
    let r = run(&["plane", "--lat", "52", "--tilt", "200"]);
    assert_eq!(r.code, cli::PROBLEMS);
    assert!(r.err.contains("tilt 200"));
}

#[test]
fn the_binary_runs() {
    let out = Command::new(env!("CARGO_BIN_EXE_noduswright"))
        .args(["plane", "--lat", "40"])
        .output()
        .unwrap();
    assert!(out.status.success());
    assert!(String::from_utf8_lossy(&out.stdout).contains("style height          50.00°"));
    let bad = Command::new(env!("CARGO_BIN_EXE_noduswright"))
        .args(["plane"])
        .output()
        .unwrap();
    assert_eq!(bad.status.code(), Some(2));
}

#[test]
fn layout_of_the_porch() {
    let r = run(&["layout", "tests/testdata/porch.toml"]);
    assert_eq!(r.code, cli::OK, "{}", r.err);
    let lines: Vec<&str> = r.out.lines().collect();
    assert_eq!(
        lines[0],
        "South porch: 52°12'N 0°07'E, face looking 200.5° tilted 90.0°"
    );
    assert_eq!(
        lines[1],
        "style height 35.04°, substyle 15.20° right of straight down"
    );
    assert_eq!(
        lines[2],
        "centre (255.1, 545.2) off the face, nodus 120 off the face over (300.0, 380.0)"
    );
    assert!(lines.contains(&"6       not on the face"));
    assert!(lines.contains(&"12      (255.1, 347.2)  (255.1, 146.6)"));
    assert!(lines.contains(&"summer solstice     23.44°  39 points"));
}

#[test]
fn layout_of_a_missing_file() {
    let r = run(&["layout", "tests/testdata/nothing.toml"]);
    assert_eq!(r.code, cli::PROBLEMS);
    assert!(r
        .err
        .starts_with("noduswright: tests/testdata/nothing.toml: "));
}

#[test]
fn svg_to_stdout_and_to_a_file() {
    let r = run(&["svg", "tests/testdata/porch.toml"]);
    assert_eq!(r.code, cli::OK, "{}", r.err);
    assert!(r.out.starts_with("<svg "));
    assert_eq!(r.out.matches("<line ").count(), 9);
    let r = run(&[
        "svg",
        "--no-numbers",
        "--units",
        "none",
        "tests/testdata/porch.toml",
    ]);
    assert!(!r.out.contains("<text "));
    assert!(r.out.contains("width=\"620\""));
    let dir = std::env::temp_dir().join(format!("noduswright-cli-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("porch.svg");
    let r = run(&[
        "svg",
        "tests/testdata/porch.toml",
        "-o",
        path.to_str().unwrap(),
    ]);
    assert_eq!(r.code, cli::OK);
    assert!(r.out.is_empty());
    assert!(std::fs::read_to_string(&path)
        .unwrap()
        .contains("<title>South porch</title>"));
    let r = run(&[
        "svg",
        "tests/testdata/porch.toml",
        "-o",
        dir.join("no/such/dir.svg").to_str().unwrap(),
    ]);
    assert_eq!(r.code, cli::PROBLEMS);
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn svg_refuses_odd_units() {
    let r = run(&["svg", "--units", "furlong", "tests/testdata/porch.toml"]);
    assert_eq!(r.code, cli::PROBLEMS);
    assert_eq!(
        r.err,
        "noduswright: --units: \"furlong\" is not m, cm, mm, in or none\n"
    );
}

#[test]
fn layout_lists_mean_time_lines() {
    let r = run(&["layout", "tests/testdata/garden.toml"]);
    assert_eq!(r.code, cli::OK, "{}", r.err);
    assert!(
        r.out.contains(
            "\nmean time lines\n12      366 days\n13      2 pieces, 348 days\n12      183 days\n"
        ),
        "{}",
        r.out
    );
}

#[test]
fn layout_lists_counted_hours() {
    let r = run(&["layout", "tests/testdata/italian.toml"]);
    assert_eq!(r.code, cli::OK, "{}", r.err);
    assert!(
        r.out.contains("\nitalian hours\n15      178 points\n"),
        "{}",
        r.out
    );
    assert!(r.out.contains("\nbabylonian hours\n1       79 points\n"));
    assert!(r
        .out
        .contains("11      not on the face\n\ntemporary hours\n3       156 points\n"));
}

#[test]
fn svg_names_the_date_lines_when_asked() {
    let r = run(&["svg", "--date-labels", "tests/testdata/porch.toml"]);
    assert_eq!(r.code, cli::OK, "{}", r.err);
    assert!(r.out.contains(">winter solstice</text>"));
}

#[test]
fn table_for_a_declining_wall() {
    let r = run(&[
        "table", "--lat", "52", "--facing", "210", "--from", "06:00", "--to", "18:00",
    ]);
    assert_eq!(r.code, cli::OK, "{}", r.err);
    let lines: Vec<&str> = r.out.lines().collect();
    assert_eq!(
        lines[0],
        "hour lines for a face looking 210.0° tilted 90.0° at 52°00'N"
    );
    assert_eq!(
        lines[1],
        "style height 32.22°, substyle 21.34° right of straight down"
    );
    assert_eq!(lines[2], "angles clockwise as the face is seen");
    assert_eq!(lines[3], "hour    from substyle  from straight down");
    assert_eq!(lines[4], "8             101.57°     80.23°");
    assert_eq!(lines[8], "12             21.34°      0.00°");
    assert_eq!(lines.len(), 15);
}

#[test]
fn table_for_a_polar_dial_and_a_horizontal_one() {
    let r = run(&[
        "table", "--lat", "52", "--tilt", "52", "--from", "09:00", "--to", "15:00",
    ]);
    assert!(r.out.contains("substyle straight up"));
    assert!(r
        .out
        .contains("a polar dial: lines parallel to the substyle, in gnomon heights across"));
    assert!(r.out.contains("\n9        -1.0000\n"));
    assert!(r.out.contains("\n15        1.0000\n"));
    let r = run(&[
        "table", "--lat", "52", "--tilt", "0", "--from", "12:00", "--to", "13:00",
    ]);
    assert!(r.out.contains("hour    from substyle  from north"));
    assert!(
        r.out.contains("\n13             11.92°     11.92°\n"),
        "{}",
        r.out
    );
}

#[test]
fn table_refuses_bad_ranges() {
    let r = run(&["table", "--lat", "52", "--from", "14:00", "--to", "10:00"]);
    assert_eq!(r.err, "noduswright: --to: must not be before --from\n");
    let r = run(&["table", "--lat", "52", "--every", "0"]);
    assert_eq!(r.code, cli::PROBLEMS);
    let r = run(&["table", "--lat", "52", "--from", "9"]);
    assert!(r.err.starts_with("noduswright: --from:"));
    let r = run(&["table", "--lat", "52", "--to", "99:00"]);
    assert!(r.err.starts_with("noduswright: --to:"));
    // a north wall gets only the early morning and the evening of summer
    let r = run(&["table", "--lat", "52", "--facing", "0"]);
    assert!(
        r.out.contains("\n19            -66.48°    113.52°\n"),
        "{}",
        r.out
    );
    assert!(!r.out.contains("\n12 "));
    // a face looking straight down at the ground is never lit
    let r = run(&["table", "--lat", "52", "--tilt", "180"]);
    assert!(r.out.ends_with("no hour is ever lit\n"), "{}", r.out);
}

#[test]
fn read_a_shadow_on_the_porch() {
    let r = run(&["read", "tests/testdata/porch.toml", "--at", "255.1,300"]);
    assert_eq!(r.code, cli::OK, "{}", r.err);
    let lines: Vec<&str> = r.out.lines().collect();
    assert_eq!(lines[0], "shadow at (255.1, 300.0)");
    assert_eq!(
        lines[1],
        "sun at declination -5.82°, at noon, altitude 32.0° azimuth 180.0°"
    );
    assert_eq!(lines[2], "apparent time 12:00");
    // the sun is late in March and early in October
    assert_eq!(lines[3], "on 2025-03-05 the clocks say 12:11");
    assert_eq!(lines[4], "on 2025-10-07 the clocks say 11:47");
    assert_eq!(lines.len(), 5);
    let r = run(&["read", "tests/testdata/porch.toml", "--at", "400,250"]);
    assert!(r
        .out
        .contains("sun at declination 15.79°, 2h 56m after noon, altitude 39.8° azimuth 240.3°\n"));
    assert!(r.out.contains("on 2025-05-03 the clocks say 14:52\n"));
}

#[test]
fn read_refuses_impossible_shadows() {
    let r = run(&["read", "tests/testdata/porch.toml", "--at", "300,440"]);
    assert_eq!(r.code, cli::OK);
    assert!(
        r.out
            .ends_with("the sun cannot throw that shadow: it would be below the horizon\n"),
        "{}",
        r.out
    );
    let r = run(&["read", "tests/testdata/porch.toml", "--at", "300,-9000"]);
    assert!(
        r.out.ends_with("the sun never reaches that declination\n"),
        "{}",
        r.out
    );
    let r = run(&["read", "tests/testdata/porch.toml", "--at", "300"]);
    assert_eq!(r.code, cli::PROBLEMS);
    assert_eq!(
        r.err,
        "noduswright: --at: \"300\" is not a point like 120,85\n"
    );
    let r = run(&["read", "tests/testdata/porch.toml", "--at", "a,b"]);
    assert_eq!(r.code, cli::PROBLEMS);
}

#[test]
fn decline_a_wall_from_two_readings() {
    let r = run(&[
        "decline",
        "--lat",
        "52.2053",
        "--lon",
        "0.1218",
        "--zone",
        "+1",
        "--date",
        "2025-04-10",
        "--reading",
        "10:00:00,-40",
        "--reading",
        "11:30:00,-17.5",
    ]);
    assert_eq!(r.code, cli::OK, "{}", r.err);
    assert_eq!(
        r.out,
        "readings on 2025-04-10 at 52°12'N 0°07'E\n\
         \x20 time      sun bearing  shadow  wall faces\n\
         \x20 10:00:00       123.5°  -40.0°      163.5°\n\
         \x20 11:30:00       149.0°  -17.5°      166.5°\n\
         the wall faces 165.0°, declining 15.0° east\n\
         the readings agree to within 1.5°\n"
    );
}

#[test]
fn decline_names_square_walls_and_bad_readings() {
    // at noon by the clock on the 13th of June at Greenwich the sun is a
    // tenth of a degree short of south
    let square = "--reading=12:00:00,0";
    let r = run(&["decline", "--lat", "52", "--date", "2025-06-13", square]);
    assert!(r
        .out
        .contains("  12:00:00       179.9°    0.0°      179.9°\n"));
    assert!(r.out.contains("the wall faces 179.9°, declining 0.1° east"));
    let noon = "--reading=12:00:00,-0.1";
    let r = run(&["decline", "--lat", "52", "--date", "2025-06-13", noon]);
    assert!(
        r.out.contains("the wall faces 180.0°, a direct south wall"),
        "{}",
        r.out
    );
    assert!(!r.out.contains("agree"));
    let r = run(&[
        "decline",
        "--lat",
        "52",
        "--date",
        "2025-06-13",
        "--reading",
        "noon",
    ]);
    assert_eq!(r.code, cli::PROBLEMS);
    assert_eq!(
        r.err,
        "noduswright: --reading: \"noon\" is not a time and an angle like 10:42:30,12.5\n"
    );
    let r = run(&[
        "decline",
        "--lat",
        "52",
        "--date",
        "2025-06-13",
        "--reading",
        "12:00,91",
    ]);
    assert_eq!(
        r.err,
        "noduswright: --reading: a shadow at 91 degrees from square is not on the board\n"
    );
    let r = run(&["decline", "--lat", "52", "--date", "2025-06-13"]);
    assert_eq!(r.code, cli::USAGE);
}

#[test]
fn analemmatic_dial_on_a_lawn() {
    let r = run(&[
        "analemmatic",
        "--lat",
        "52.2",
        "--lon",
        "0.12",
        "--major",
        "3",
    ]);
    assert_eq!(r.code, cli::OK, "{}", r.err);
    let lines: Vec<&str> = r.out.lines().collect();
    assert_eq!(
        lines[0],
        "analemmatic dial at 52°12'N, semi-major 3.000, semi-minor 2.370"
    );
    assert_eq!(lines[1], "hour    point");
    assert_eq!(lines[2], "6       (-3.000, 0.000)");
    assert_eq!(lines[8], "12      (0.000, 2.370)");
    assert_eq!(lines[15], "date scale, along the north to south axis");
    assert_eq!(lines[16], "2025-01-01    -0.779");
    assert_eq!(lines[22], "2025-07-01     0.783");
    assert_eq!(
        lines[28],
        "tallest gnomon needed 2.866, at 12:00 on the summer solstice"
    );
    assert_eq!(lines.len(), 29);
}

#[test]
fn analemmatic_zone_time_and_drawing() {
    let dir = std::env::temp_dir().join(format!("noduswright-ana-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("lawn.svg");
    let r = run(&[
        "analemmatic",
        "--lat",
        "52.2",
        "--lon",
        "-3",
        "--major",
        "3",
        "--zone-time",
        "--from",
        "11:00",
        "--to",
        "13:00",
        "--svg",
        path.to_str().unwrap(),
    ]);
    assert_eq!(r.code, cli::OK, "{}", r.err);
    // twelve minutes west of the zone meridian, noon by the clock comes
    // while the sun is still three degrees east of south, and like the
    // morning points the noon point moves to the west
    assert!(
        r.out.contains("hour points moved -12m 00s for zone time"),
        "{}",
        r.out
    );
    let noon = r.out.lines().find(|l| l.starts_with("12 ")).unwrap();
    assert!(noon.starts_with("12      (-0.157,"), "{noon}");
    let svg = std::fs::read_to_string(&path).unwrap();
    // a quarter of the axis spare on each side
    assert!(svg.contains("width=\"7.5m\""), "{}", &svg[..200]);
    assert_eq!(svg.matches("<circle ").count(), 3);
    assert!(svg.contains(">Jul</text>"));
    assert!(svg.contains(r#"<polyline class="ellipse""#));
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn analemmatic_refuses_bad_sizes() {
    let r = run(&["analemmatic", "--lat", "52", "--major", "0"]);
    assert_eq!(
        r.err,
        "noduswright: --major: the semi-major axis 0 is not a positive size\n"
    );
    let r = run(&["analemmatic", "--lat", "0.2", "--major", "3"]);
    assert_eq!(
        r.err,
        "noduswright: --major: at the equator the ellipse closes to a line\n"
    );
    let r = run(&[
        "analemmatic",
        "--lat",
        "52",
        "--major",
        "3",
        "--units",
        "ft",
    ]);
    assert_eq!(
        r.err,
        "noduswright: --units: \"ft\" is not m, cm, mm, in or none\n"
    );
    let r = run(&[
        "analemmatic",
        "--lat",
        "52",
        "--major",
        "3",
        "--from",
        "14:00",
        "--to",
        "10:00",
    ]);
    assert_eq!(r.code, cli::PROBLEMS);
}

#[test]
fn shepherd_table_and_drawing() {
    let dir = std::env::temp_dir().join(format!("noduswright-pillar-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("pillar.svg");
    let r = run(&[
        "shepherd",
        "--lat",
        "43",
        "--gnomon",
        "30",
        "--circumference",
        "200",
        "--height",
        "60",
        "--svg",
        path.to_str().unwrap(),
    ]);
    assert_eq!(r.code, cli::OK, "{}", r.err);
    let lines: Vec<&str> = r.out.lines().collect();
    assert_eq!(
        lines[0],
        "pillar dial at 43°00'N, gnomon 30, 200 round and 60 long"
    );
    assert_eq!(
        lines[2],
        "month         0h      1h      2h      3h      4h      5h      6h"
    );
    assert_eq!(
        lines[3],
        "Jan         13.4    12.5    10.0     6.5     2.1       -       -"
    );
    assert_eq!(
        lines[8],
        "Jun          off     off    47.1    32.6    22.2    14.4     8.0"
    );
    let svg = std::fs::read_to_string(&path).unwrap();
    assert!(svg.contains(r#"width="209.6mm""#), "{}", &svg[..120]);
    assert_eq!(svg.matches("<line ").count(), 12);
    assert!(svg.contains(r#"data-hours="9 and 15""#));
    // the noon curve runs off the bottom in summer, so it is in two pieces
    assert_eq!(svg.matches(r#"data-hours="12""#).count(), 2);
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn shepherd_names_the_bad_size() {
    let r = run(&[
        "shepherd",
        "--lat",
        "43",
        "--gnomon",
        "30",
        "--circumference=-5",
        "--height",
        "60",
    ]);
    assert_eq!(
        r.err,
        "noduswright: --circumference: circumference -5 is not a positive size\n"
    );
    let r = run(&[
        "shepherd",
        "--lat",
        "43",
        "--gnomon",
        "0",
        "--circumference",
        "5",
        "--height",
        "60",
    ]);
    assert!(r.err.starts_with("noduswright: --gnomon: "));
    let r = run(&[
        "shepherd",
        "--lat",
        "43",
        "--gnomon",
        "3",
        "--circumference",
        "5",
        "--height",
        "0",
    ]);
    assert!(r.err.starts_with("noduswright: --height: "));
    let r = run(&[
        "shepherd",
        "--lat",
        "x",
        "--gnomon",
        "3",
        "--circumference",
        "5",
        "--height",
        "1",
    ]);
    assert!(r.err.starts_with("noduswright: --lat: "));
}

#[test]
fn export_as_csv() {
    let r = run(&["export", "tests/testdata/porch.toml"]);
    assert_eq!(r.code, cli::OK, "{}", r.err);
    assert!(r
        .out
        .starts_with("kind,label,piece,point,x,y\nfoot,,0,0,300.0000,380.0000\n"));
    let dir = std::env::temp_dir().join(format!("noduswright-export-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("porch.csv");
    let r = run(&[
        "export",
        "tests/testdata/porch.toml",
        "-o",
        path.to_str().unwrap(),
    ]);
    assert_eq!(r.code, cli::OK);
    assert!(std::fs::read_to_string(&path).unwrap().lines().count() > 100);
    std::fs::remove_dir_all(&dir).unwrap();
    let r = run(&["export", "--format", "xls", "tests/testdata/porch.toml"]);
    assert_eq!(
        r.err,
        "noduswright: --format: \"xls\" is not csv, json or dxf\n"
    );
}

#[test]
fn export_as_json() {
    let r = run(&["export", "--format", "json", "tests/testdata/porch.toml"]);
    assert_eq!(r.code, cli::OK, "{}", r.err);
    let doc: serde_json::Value = serde_json::from_str(&r.out).unwrap();
    assert_eq!(doc["name"], "South porch");
    assert_eq!(doc["face"]["shape"], "rectangle");
}

#[test]
fn check_reports_and_sets_the_exit_code() {
    let r = run(&["check", "tests/testdata/porch.toml"]);
    assert_eq!(r.code, cli::PROBLEMS);
    assert!(r.out.starts_with("warning: 6 is never lit on this face\n"));
    assert!(
        r.out.ends_with("South porch: 4 warnings, 1 note\n"),
        "{}",
        r.out
    );
    let r = run(&["check", "tests/testdata/garden.toml"]);
    assert_eq!(r.code, cli::OK, "{}", r.out);
    assert_eq!(r.out, "Garden noon mark: nothing to report\n");
    let r = run(&["check", "tests/testdata/italian.toml"]);
    assert_eq!(r.code, cli::PROBLEMS);
    assert!(r
        .out
        .contains("warning: babylonian hour 11 misses the face\n"));
    assert!(r.out.ends_with("1 warning, 1 note\n"), "{}", r.out);
}

#[test]
fn gnomon_plates() {
    let r = run(&["gnomon", "tests/testdata/porch.toml"]);
    assert_eq!(r.code, cli::OK, "{}", r.err);
    assert_eq!(
        r.out,
        "South porch: gnomon plate\n\
         style height 35.04°\n\
         base 72.5 along the substyle from (281.0, 450.0) to the foot at (300.0, 380.0)\n\
         upright 120.0 at the foot, up to the nodus\n\
         cut at the edge of the face, where the style edge stands 69.1 high\n"
    );
    let dir = std::env::temp_dir().join(format!("noduswright-plate-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("plate.svg");
    let r = run(&[
        "gnomon",
        "tests/testdata/garden.toml",
        "--svg",
        path.to_str().unwrap(),
    ]);
    assert!(r
        .out
        .contains("style edge 102.3 from the centre to the nodus\n"));
    let svg = std::fs::read_to_string(&path).unwrap();
    assert!(svg.contains("<title>Garden noon mark gnomon</title>"));
    // a triangle closed back on its first corner
    let pts = svg
        .split("points=\"")
        .nth(1)
        .unwrap()
        .split('"')
        .next()
        .unwrap();
    assert_eq!(pts.split(' ').count(), 4);
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn layout_and_check_with_sky_lines() {
    let r = run(&["layout", "tests/testdata/sky.toml"]);
    assert!(
        r.out.contains("\nsky lines\naltitude 20°      83 points\n"),
        "{}",
        r.out
    );
    assert!(r.out.contains("horizon           not on the face\n"));
    let r = run(&["check", "tests/testdata/sky.toml"]);
    assert!(r
        .out
        .contains("warning: the horizon line misses the face\n"));
}

#[test]
fn export_as_dxf() {
    let r = run(&["export", "--format", "dxf", "tests/testdata/porch.toml"]);
    assert_eq!(r.code, cli::OK, "{}", r.err);
    assert!(r.out.starts_with("  0\nSECTION\n  2\nHEADER\n"));
    assert!(r.out.ends_with("  0\nEOF\n"));
}

#[test]
fn eot_for_a_plaque() {
    let r = run(&["eot", "--lon", "0 7 E"]);
    assert_eq!(r.code, cli::OK, "{}", r.err);
    let lines: Vec<&str> = r.out.lines().collect();
    assert_eq!(lines[0], "equation of time for 2025 at 0°07'E, zone +00:00");
    assert_eq!(lines[1], "date        sun          add to the dial");
    assert_eq!(lines[2], "2025-01-01    3m 41s slow  +3m 13s");
    assert_eq!(lines[5], "2025-02-15   14m 06s slow  +13m 38s");
    assert_eq!(lines.len(), 2 + 24);
    let nov = lines.iter().find(|l| l.starts_with("2025-11-01")).unwrap();
    assert!(nov.contains(" fast  -"), "{nov}");
}

#[test]
fn eot_every_so_many_days() {
    let r = run(&["eot", "--lon", "-2.58", "--every", "100"]);
    assert_eq!(
        r.out,
        "equation of time for 2025 at 2°35'W, zone +00:00\n\
         date        sun          add to the dial\n\
         2025-01-01    3m 41s slow  +14m 00s\n\
         2025-04-11    0m 58s slow  +11m 17s\n\
         2025-07-20    6m 25s slow  +16m 44s\n\
         2025-10-28   16m 17s fast  -5m 58s\n"
    );
    let r = run(&["eot", "--year", "1200"]);
    assert_eq!(r.code, cli::PROBLEMS);
    assert!(r.err.starts_with("noduswright: --year: "));
    let r = run(&["eot", "--lon", "west"]);
    assert!(r.err.starts_with("noduswright: --lon: "));
    let r = run(&["eot", "--zone", "+30"]);
    assert!(r.err.starts_with("noduswright: --zone: "));
    // a leap year has its 29th of February
    let r = run(&["eot", "--year", "2024", "--every", "1"]);
    assert!(r.out.contains("\n2024-02-29 "));
    assert!(r.out.contains("\n2024-12-31 "));
}

#[test]
fn lit_on_a_north_wall_and_the_porch() {
    let r = run(&["lit", "--lat", "52.2", "--facing", "0"]);
    assert_eq!(r.code, cli::OK, "{}", r.err);
    let lines: Vec<&str> = r.out.lines().collect();
    assert_eq!(
        lines[0],
        "sun on a face looking 0.0° tilted 90.0° at 52°12'N"
    );
    assert_eq!(lines[1], "date        hours  spells");
    assert_eq!(lines[2], "2025-01-21    0.0  none");
    assert_eq!(
        lines[7],
        "2025-06-21    7.2  03:46 to 07:20, 16:43 to 20:18"
    );
    let r = run(&["lit", "--lat", "52.2", "--lon", "0.12", "--facing", "200.5"]);
    assert!(
        r.out.contains("2025-12-21    7.5  08:14 to 15:42\n"),
        "{}",
        r.out
    );
    assert!(r.out.ends_with("on average 9.6 hours a day\n"));
    let r = run(&["lit", "--lat", "52", "--tilt", "200"]);
    assert_eq!(r.code, cli::PROBLEMS);
    let r = run(&["lit", "--lat", "52", "--year", "1400"]);
    assert!(r.err.starts_with("noduswright: --year: "));
}

#[test]
fn the_spec_says_how_to_draw_and_the_flags_win() {
    let dir = std::env::temp_dir().join(format!("noduswright-drawing-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let spec = dir.join("porch.toml");
    let text = std::fs::read_to_string("tests/testdata/porch.toml").unwrap()
        + "\n[drawing]\nunits = \"cm\"\nmargin = 0\nnumbers = false\ndate_labels = true\n";
    std::fs::write(&spec, text).unwrap();
    let r = run(&["svg", spec.to_str().unwrap()]);
    assert_eq!(r.code, cli::OK, "{}", r.err);
    assert!(r.out.contains("width=\"600cm\""));
    assert!(!r.out.contains("class=\"numbers\""));
    assert!(r.out.contains("class=\"date-labels\""));
    let r = run(&["svg", "--units", "mm", spec.to_str().unwrap()]);
    assert!(r.out.contains("width=\"600mm\""));
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn new_writes_a_spec_that_checks_clean() {
    let dir = std::env::temp_dir().join(format!("noduswright-new-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    for (k, args) in [
        &[
            "--lat", "52.2", "--lon", "0.12", "--facing", "200.5", "--width", "600", "--height",
            "450",
        ][..],
        &[
            "--lat", "40", "--tilt", "0", "--width", "400", "--height", "400",
        ][..],
        &[
            "--lat", "-33.9", "--facing", "10", "--width", "800", "--height", "600",
        ][..],
    ]
    .iter()
    .enumerate()
    {
        let mut all = vec!["new", "--name", "Mrs \"Hedges\" wall"];
        all.extend_from_slice(args);
        let r = run(&all);
        assert_eq!(r.code, cli::OK, "{}", r.err);
        assert!(r.out.starts_with("name = \"Mrs \\\"Hedges\\\" wall\"\n"));
        let path = dir.join(format!("new{k}.toml"));
        std::fs::write(&path, &r.out).unwrap();
        let c = run(&["check", path.to_str().unwrap()]);
        assert_eq!(c.code, cli::OK, "{}\n{}", r.out, c.out);
    }
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn new_sizes_the_porch() {
    let r = run(&[
        "new", "--lat", "52.2", "--lon", "0.12", "--facing", "200.5", "--width", "600", "--height",
        "450",
    ]);
    assert!(
        r.out
            .contains("\n[gnomon]\nfoot = [300, 396]\nheight = 159\n"),
        "{}",
        r.out
    );
    assert!(r.out.contains("from = \"09:00\"\nto = \"17:00\"\n"));
    let r = run(&[
        "new", "--lat", "52", "--tilt", "180", "--width", "100", "--height", "100",
    ]);
    assert_eq!(
        r.err,
        "noduswright: --facing: the sun never reaches this face round noon\n"
    );
    let r = run(&["new", "--lat", "52", "--width", "0", "--height", "100"]);
    assert_eq!(r.err, "noduswright: width 0 is not a positive size\n");
}

#[test]
fn sun_on_a_north_wall_at_midsummer() {
    let r = run(&[
        "sun",
        "--lat",
        "51 30 N",
        "--lon",
        "0 7 W",
        "--date",
        "2025-06-21",
        "--facing",
        "0",
        "--every",
        "120",
    ]);
    assert_eq!(r.code, cli::OK, "{}", r.err);
    let lines: Vec<&str> = r.out.lines().collect();
    assert_eq!(
        lines[4],
        "on the face looking 0.0° tilted 90.0°: 03:50 to 07:23, 16:42 to 20:15"
    );
    assert_eq!(lines[5], "  clock  solar  altitude  azimuth  face");
    assert_eq!(lines[6], "  04:00  03:58      1.2°    52.2°  on");
    assert_eq!(lines[8], "  08:00  07:58     36.3°    97.5°");
    assert_eq!(lines[14], "  20:00  19:58      1.8°   306.9°  on");
    // a face that never sees the sun that day
    let r = run(&[
        "sun",
        "--lat",
        "51.5",
        "--date",
        "2025-12-21",
        "--facing",
        "0",
    ]);
    assert!(r
        .out
        .contains("on the face looking 0.0° tilted 90.0°: never\n"));
    assert!(!r.out.contains("  on\n"));
    // the tilt needs a facing
    let r = run(&[
        "sun",
        "--lat",
        "51.5",
        "--date",
        "2025-12-21",
        "--tilt",
        "45",
    ]);
    assert_eq!(r.code, cli::USAGE);
    let r = run(&[
        "sun",
        "--lat",
        "51.5",
        "--date",
        "2025-12-21",
        "--facing",
        "0",
        "--tilt",
        "190",
    ]);
    assert_eq!(r.code, cli::PROBLEMS);
}

#[test]
fn svg_with_construction_lines() {
    let r = run(&["svg", "--construction", "tests/testdata/porch.toml"]);
    assert!(r.out.contains("<line class=\"substyle\""));
    let r = run(&["export", "--format", "json", "tests/testdata/porch.toml"]);
    let doc: serde_json::Value = serde_json::from_str(&r.out).unwrap();
    assert_eq!(doc["substyle"].as_array().unwrap().len(), 1);
}

#[test]
fn table_as_csv_and_in_units() {
    let r = run(&[
        "table", "--lat", "52", "--facing", "210", "--from", "08:00", "--to", "10:00", "--csv",
    ]);
    assert_eq!(r.code, cli::OK, "{}", r.err);
    assert_eq!(
        r.out,
        "hour,from_substyle,from_reference,offset\n8,101.5692,80.2315,\n9,73.8608,52.5231,\n10,50.4406,29.1029,\n"
    );
    let r = run(&[
        "table", "--lat", "52", "--tilt", "52", "--from", "09:00", "--to", "10:00", "--height",
        "80",
    ]);
    assert!(
        r.out.contains("in the units of the face across"),
        "{}",
        r.out
    );
    assert!(r.out.contains("\n9       -80.0000\n"), "{}", r.out);
    let r = run(&[
        "table", "--lat", "52", "--tilt", "52", "--from", "15:00", "--to", "15:00", "--height",
        "80", "--csv",
    ]);
    assert_eq!(
        r.out,
        "hour,from_substyle,from_reference,offset\n15,0.0000,180.0000,80.0000\n"
    );
    let r = run(&["table", "--lat", "52", "--height", "0"]);
    assert_eq!(
        r.err,
        "noduswright: --height: 0 is not a height above the face\n"
    );
}

#[test]
fn check_as_json() {
    let r = run(&["check", "--json", "tests/testdata/porch.toml"]);
    assert_eq!(r.code, cli::PROBLEMS);
    let doc: serde_json::Value = serde_json::from_str(&r.out).unwrap();
    assert_eq!(doc["name"], "South porch");
    assert_eq!(doc["warnings"], 4);
    assert_eq!(doc["notes"], 1);
    let issues = doc["issues"].as_array().unwrap();
    assert_eq!(issues.len(), 5);
    assert_eq!(issues[0]["level"], "warning");
    assert_eq!(issues[0]["message"], "6 is never lit on this face");
    assert_eq!(issues[4]["level"], "note");
    let r = run(&["check", "--json", "tests/testdata/garden.toml"]);
    assert_eq!(r.code, cli::OK);
    let doc: serde_json::Value = serde_json::from_str(&r.out).unwrap();
    assert_eq!(doc["warnings"], 0);
    assert!(doc["issues"].as_array().unwrap().is_empty());
    // the text and the json come from the same findings
    let text = run(&["check", "tests/testdata/italian.toml"]);
    let json = run(&["check", "--json", "tests/testdata/italian.toml"]);
    let doc: serde_json::Value = serde_json::from_str(&json.out).unwrap();
    for issue in doc["issues"].as_array().unwrap() {
        let line = format!(
            "{}: {}",
            issue["level"].as_str().unwrap(),
            issue["message"].as_str().unwrap()
        );
        assert!(text.out.contains(&line), "{line}");
    }
    assert_eq!(text.code, json.code);
}

#[test]
fn read_as_json() {
    let r = run(&[
        "read",
        "--json",
        "tests/testdata/porch.toml",
        "--at",
        "400,250",
    ]);
    assert_eq!(r.code, cli::OK, "{}", r.err);
    let doc: serde_json::Value = serde_json::from_str(&r.out).unwrap();
    assert_eq!(doc["at"], serde_json::json!([400.0, 250.0]));
    assert_eq!(doc["possible"], true);
    assert!((doc["declination"].as_f64().unwrap() - 15.79).abs() < 0.01);
    assert_eq!(doc["dates"][0]["date"], "2025-05-03");
    assert!(doc["dates"][0]["clock"]
        .as_str()
        .unwrap()
        .starts_with("14:52"));
    let r = run(&[
        "read",
        "--json",
        "tests/testdata/porch.toml",
        "--at",
        "300,440",
    ]);
    let doc: serde_json::Value = serde_json::from_str(&r.out).unwrap();
    assert_eq!(doc["possible"], false);
}

#[test]
fn every_command_has_help() {
    for (command, says) in [
        ("sun", "sunrise, noon and"),
        ("plane", "style height, the substyle"),
        ("eot", "what to add to the"),
        ("lit", "21st of each month"),
        ("new", "as tall as the face allows"),
        ("format", "working spec"),
        ("decline", "level board against the wall"),
        ("table", "protractor"),
        ("layout", "Set out every line"),
        ("svg", "full size"),
        ("read", "two dates in the year"),
        ("export", "layer for each kind of line"),
        ("gnomon", "gnomon plate"),
        ("check", "Notes do not"),
        ("analemmatic", "analemmatic dial"),
        ("shepherd", "pillar dial"),
    ] {
        let r = run(&["help", command]);
        assert_eq!(r.code, cli::OK, "{command}: {}", r.err);
        let text = r.out.split_whitespace().collect::<Vec<_>>().join(" ");
        assert!(text.contains(says), "{command}: {}", r.out);
        let r = run(&[command, "--help"]);
        assert_eq!(r.code, cli::OK, "{command}");
    }
}

#[test]
fn the_version_is_0_2() {
    assert_eq!(run(&["--version"]).out, "noduswright 0.2.0\n");
}
