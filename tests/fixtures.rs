//! Checks of the fixture files themselves: both file types hold the items of the plan, every
//! value row has a tolerance factor of at least 64 and its scale columns, and the inputs of
//! every row can be read.

#[expect(dead_code, reason = "lint standard v1 baseline: refactory clears it")]
mod common;

const ONE_D: [&str; 10] = [
    "linear",
    "hermite",
    "spline_not_a_knot",
    "spline_natural",
    "spline_clamped",
    "spline_second",
    "spline_periodic",
    "pchip",
    "akima",
    "makima",
];

const SLOPES: [&str; 8] = [
    "spline_not_a_knot",
    "spline_natural",
    "spline_clamped",
    "spline_second",
    "spline_periodic",
    "pchip",
    "akima",
    "makima",
];

const GRID: [&str; 2] = ["bilinear", "bicubic"];

fn check(file: &str, want: &[&str], rows: usize, values: &[&str], scales: &[&str]) {
    let all = common::read_rows(file);
    assert_eq!(all.len(), rows, "{file}");
    let mut names: Vec<&str> = all.iter().map(|r| r.get("item")).collect();
    names.sort_unstable();
    names.dedup();
    let mut want = want.to_vec();
    want.sort_unstable();
    assert_eq!(names, want, "{file}");
    for r in &all {
        let _ = common::input::<f64>(r, 1.0, 1.0);
        if r.error().is_none() {
            assert!(r.num("k") >= 64.0, "{file}: {r:?}");
            assert!(r.get(values[0]) != "-", "{file}: {r:?}");
            for s in scales {
                if r.get(s) != "-" {
                    assert!(r.num(s) >= 0.0, "{file}: {r:?}");
                }
            }
        } else {
            assert!(values.iter().all(|v| r.get(v) == "-"), "{file}: {r:?}");
            assert_eq!(r.get("k"), "-", "{file}: {r:?}");
        }
    }
}

#[test]
fn slope_files_hold_the_slope_methods() {
    check("slopes.tsv", &SLOPES, 135, &["slopes"], &["scale"]);
    check("slopes_f32.tsv", &SLOPES, 135, &["slopes"], &["scale"]);
}

#[test]
fn point_files_hold_every_1d_item() {
    let v = ["value", "d1", "d2"];
    let s = ["s0", "s1", "s2"];
    check("points.tsv", &ONE_D, 1939, &v, &s);
    check("points_f32.tsv", &ONE_D, 1939, &v, &s);
}

#[test]
fn integral_files_hold_every_1d_item() {
    check("integrals.tsv", &ONE_D, 624, &["integral"], &["scale"]);
    check("integrals_f32.tsv", &ONE_D, 540, &["integral"], &["scale"]);
}

#[test]
fn grid_files_hold_both_2d_items() {
    let v = ["value", "dx", "dy"];
    let s = ["s0", "sx", "sy"];
    check("grid2d.tsv", &GRID, 280, &v, &s);
    check("grid2d_f32.tsv", &GRID, 280, &v, &s);
}

#[test]
fn every_error_text_is_a_known_kind() {
    let kinds = [
        "TooFewPoints",
        "NotIncreasing",
        "NotFinite",
        "LengthMismatch",
        "BufferTooShort",
        "InvalidInput",
        "OutsideGrid",
        "OutOfRange",
    ];
    for base in ["slopes", "points", "integrals", "grid2d"] {
        for file in [format!("{base}.tsv"), format!("{base}_f32.tsv")] {
            for r in common::read_rows(&file) {
                if let Some(e) = r.error() {
                    let kind = e.split(':').next().unwrap_or("");
                    assert!(kinds.contains(&kind), "{file}: {e}");
                }
            }
        }
    }
}
