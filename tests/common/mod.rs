//! The fixture reader and the replay helpers, shared by every test file (`mod common;`).
//!
//! A test calls one helper per float type with the item name of the fixture and a closure
//! that computes the result from the inputs of a row ([`Input`], converted to `T`):
//!
//! - [`replay_slopes`]: `tests/fixtures/slopes.tsv` (or `slopes_f32.tsv`); the closure gives
//!   the slopes `d_0..d_(n-1)`. Check: `|d_j - o_j| <= k eps scale` for every `j`.
//! - [`replay_points`]: `points*.tsv`; the closure gives `[value, d1, d2]` at `input.t` with
//!   the rule `input.ext` (linear: `d2` is not compared). Check: `|value - o| <= k eps s0`,
//!   `|d1 - o| <= k eps s1`, `|d2 - o| <= k eps s2`.
//! - [`replay_integrals`]: `integrals*.tsv`; the closure gives the integral from `input.a` to
//!   `input.b`. Check: `|I - o| <= k eps scale`.
//! - [`replay_grid2d`]: `grid2d*.tsv`; the closure gives `[value, dz/dx, dz/dy]` at `input.p`.
//!   Check: `|value - o| <= k eps s0`, `|dx - o| <= k eps sx`, `|dy - o| <= k eps sy`.
//!
//! Every helper also checks (`eps` is the machine epsilon of `T`, `o` the fixture value):
//!
//! - Error rows: the call returns exactly the error of the row (`Kind:name:index`, see
//!   [`code`]).
//! - Route P, the scale rule: the same call with every value input (`y`, `z`, and the end
//!   values and slopes in `extra`) times 2 gives every result times 2; the same call with every
//!   position input (`x`, `y` of a 2-D grid, `t`, `a`, `b`, `p`) times 2 gives the value times
//!   1, a first derivative times 1/2, a second derivative times 1/4 and an integral times 2
//!   (the slopes in `extra` are made 1/2 and the second derivatives 1/4 for this call). Both
//!   within `4 eps` of the scale of the result. A method with a fixed constant that is not
//!   scaled (a threshold, a fixed step) fails this check.
//!
//! The helper panics at the end with the list of every failed row, and returns a
//! [`Report`] (rows, error rows, the largest ratio `|y - o| / (k eps scale)`).
//!
//! A shared regression test exercises every replay route in each test crate, including
//! crates whose other tests do not use fixtures.

use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;

use ricemath_interp::{Error, Extrapolate, Float};

/// The inputs of one fixture row, converted to `T`. The fields that the file does not have
/// are empty (or 0).
#[derive(Clone, Debug)]
pub(crate) struct Input<T> {
    /// The knots (2-D: the grid along x).
    pub x: Vec<T>,
    /// The values (2-D: the grid along y).
    pub y: Vec<T>,
    /// 2-D: the values in row-major order, `z[i * ny + j]`.
    pub z: Vec<T>,
    /// The column `extra`: clamped `[left, right]` slopes, second-derivative `[left, right]`,
    /// or the given slopes of `hermite`; empty for `-`.
    pub extra: Vec<T>,
    /// The rule for points outside the grid.
    pub ext: Extrapolate,
    /// The point of a `points` row.
    pub t: T,
    /// The limits of an `integrals` row.
    pub a: T,
    /// The upper limit of an `integrals` row.
    pub b: T,
    /// The point of a `grid2d` row.
    pub p: [T; 2],
}

/// The result of a replay.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Report {
    /// The rows of the item that were replayed.
    pub rows: usize,
    /// The rows that expect an error.
    pub error_rows: usize,
    /// The largest `|y - o| / (k eps scale)` over the value rows (at most 1 when all pass).
    pub max_ratio: f64,
}

/// One data row: the cells by column name.
#[derive(Clone, Debug)]
pub(crate) struct Row {
    pub cells: HashMap<String, String>,
}

impl Row {
    pub(crate) fn get(&self, col: &str) -> &str {
        self.cells
            .get(col)
            .unwrap_or_else(|| fail(&format!("no column {col}")))
    }

    pub(crate) fn num(&self, col: &str) -> f64 {
        let s = self.get(col);
        s.parse()
            .unwrap_or_else(|e| fail(&format!("bad number {s:?} in column {col}: {e}")))
    }

    pub(crate) fn list(&self, col: &str) -> Vec<f64> {
        let s = self.get(col);
        if s == "-" {
            return Vec::new();
        }
        s.split(',')
            .map(|v| {
                v.parse()
                    .unwrap_or_else(|e| fail(&format!("bad number {v:?} in column {col}: {e}")))
            })
            .collect()
    }

    pub(crate) fn error(&self) -> Option<&str> {
        match self.get("error") {
            "-" => None,
            e => Some(e),
        }
    }
}

fn fixture_text(name: &str) -> String {
    let path: PathBuf = [env!("CARGO_MANIFEST_DIR"), "tests", "fixtures", name]
        .iter()
        .collect();
    fs::read_to_string(&path).unwrap_or_else(|e| fail(&format!("{}: {e}", path.display())))
}

/// The fixture file `base` (`slopes`, `points`, `integrals`, `grid2d`) of the type `T`.
pub(crate) fn file_of<T: Float>(base: &str) -> String {
    if T::MANTISSA_DIGITS == 53 {
        format!("{base}.tsv")
    } else {
        format!("{base}_f32.tsv")
    }
}

/// Stops the test with `msg`: a failed fixture row or a malformed fixture file is a test fault.
#[cfg_attr(
    not(test),
    expect(
        clippy::panic,
        reason = "stays: the helper must stop the test with the message of the failed fixture row or malformed file, and a panic is how a Rust test fails"
    )
)]
fn fail(msg: &str) -> ! {
    panic!("{msg}")
}

/// The element `i` of `v`, or NaN (which no check accepts) when `i` is out of range.
fn at<T: Float>(v: &[T], i: usize) -> T {
    v.get(i).copied().unwrap_or_else(|| T::from_f64(f64::NAN))
}

/// Every data row of a fixture file (lines starting with `#` are the header).
pub(crate) fn read_rows(name: &str) -> Vec<Row> {
    let text = fixture_text(name);
    let mut lines = text.lines().filter(|l| !l.starts_with('#'));
    let head: Vec<String> = lines
        .next()
        .unwrap_or_else(|| fail(&format!("{name}: no column line")))
        .split('\t')
        .map(str::to_string)
        .collect();
    assert_eq!(
        head.get(..2),
        Some(&["item".to_string(), "case".to_string()][..]),
        "{name}"
    );
    assert_eq!(head.last().map(String::as_str), Some("k"), "{name}");
    lines
        .map(|l| {
            let cells: Vec<&str> = l.split('\t').collect();
            assert_eq!(cells.len(), head.len(), "{name}: {l}");
            Row {
                cells: head
                    .iter()
                    .cloned()
                    .zip(cells.iter().map(|c| (*c).to_string()))
                    .collect(),
            }
        })
        .collect()
}

/// The rows of `item` in the fixture file `base` of the type `T`.
pub(crate) fn rows_of<T: Float>(base: &str, item: &str) -> Vec<Row> {
    let rows: Vec<Row> = read_rows(&file_of::<T>(base))
        .into_iter()
        .filter(|r| r.get("item") == item)
        .collect();
    assert!(!rows.is_empty(), "no rows of {item} in {base}");
    rows
}

/// The fixture text of an error: `Kind`, `Kind:name` or `Kind:name:index`.
pub(crate) fn code(e: &Error) -> String {
    match e {
        Error::TooFewPoints { name, .. } => format!("TooFewPoints:{name}"),
        Error::NotIncreasing { name, index } => format!("NotIncreasing:{name}:{index}"),
        Error::NotFinite { name, index } => format!("NotFinite:{name}:{index}"),
        Error::LengthMismatch { name, .. } => format!("LengthMismatch:{name}"),
        Error::BufferTooShort { name, .. } => format!("BufferTooShort:{name}"),
        Error::InvalidInput { name, .. } => format!("InvalidInput:{name}"),
        Error::OutsideGrid => "OutsideGrid".to_string(),
        Error::OutOfRange { name } => format!("OutOfRange:{name}"),
        _ => format!("{e:?}"),
    }
}

fn conv<T: Float>(v: &[f64], f: f64) -> Vec<T> {
    v.iter().map(|&q| T::from_f64(q * f)).collect()
}

/// The inputs of a row, with every value input times `vs` and every position input times
/// `ps` (the slopes in `extra` times `vs / ps`, the second derivatives `vs / ps^2`).
pub(crate) fn input<T: Float>(row: &Row, vs: f64, ps: f64) -> Input<T> {
    let item = row.get("item");
    let has = |c: &str| row.cells.contains_key(c);
    let extra_f = match item {
        "spline_second" => vs / (ps * ps),
        "hermite" | "spline_clamped" => vs / ps,
        _ => vs,
    };
    let two_d = has("z");
    let ext = match row.cells.get("ext").map(String::as_str) {
        Some("error") => Extrapolate::Error,
        _ => Extrapolate::EndPiece,
    };
    let one = |c: &str, f: f64| {
        if has(c) {
            T::from_f64(row.num(c) * f)
        } else {
            T::ZERO
        }
    };
    Input {
        x: conv(&row.list("x"), ps),
        y: conv(&row.list("y"), if two_d { ps } else { vs }),
        z: if two_d {
            conv(&row.list("z"), vs)
        } else {
            Vec::new()
        },
        extra: if has("extra") {
            conv(&row.list("extra"), extra_f)
        } else {
            Vec::new()
        },
        ext,
        t: one("t", ps),
        a: one("a", ps),
        b: one("b", ps),
        p: [one("px", ps), one("py", ps)],
    }
}

/// `true` when `y` is within `k eps scale` of `o`; the ratio goes into `worst`.
fn near<T: Float>(y: T, o: f64, k: f64, scale: f64, worst: &mut f64) -> bool {
    let y = y.to_f64();
    let bound = k * T::EPSILON.to_f64() * scale;
    let err = (y - o).abs();
    let ratio = if bound > 0.0 {
        err / bound
    } else if err == 0.0 {
        0.0
    } else {
        f64::INFINITY
    };
    if ratio > *worst {
        *worst = ratio;
    }
    y.is_finite() && err <= bound
}

/// Route P: `scaled` is within `4 eps scale` of `base * factor`.
fn scaled_ok<T: Float>(scaled: T, base: T, factor: f64, scale: f64) -> bool {
    let want = base.to_f64() * factor;
    (scaled.to_f64() - want).abs() <= 4.0 * T::EPSILON.to_f64() * scale * factor.max(1.0)
}

/// What a result column is: its fixture column, its scale column, and its power of the
/// position scale (0 for a value, -1 for a first derivative, -2 for a second derivative,
/// 1 for an integral).
struct Col {
    value: &'static str,
    scale: &'static str,
    power: i32,
}

fn replay<T: Float, const N: usize, F>(base: &str, item: &str, cols: &[Col; N], f: F) -> Report
where
    F: Fn(&Input<T>) -> Result<[T; N], Error>,
{
    let mut report = Report::default();
    let mut failed = Vec::new();
    for row in rows_of::<T>(base, item) {
        report.rows += 1;
        let case = row.get("case").to_string();
        let got = f(&input::<T>(&row, 1.0, 1.0));
        if let Some(e) = row.error() {
            report.error_rows += 1;
            match &got {
                Err(g) if code(g) == e => {}
                _ => failed.push(format!("{case}: want {e}, got {got:?}")),
            }
            continue;
        }
        let got = match got {
            Ok(v) => v,
            Err(g) => {
                failed.push(format!("{case}: want a value, got {g:?} ({row:?})"));
                continue;
            }
        };
        let k = row.num("k");
        let by_y = f(&input::<T>(&row, 2.0, 1.0));
        let by_x = f(&input::<T>(&row, 1.0, 2.0));
        for (c, col) in cols.iter().enumerate() {
            if row.get(col.value) == "-" {
                continue;
            }
            let o = row.num(col.value);
            let scale = row.num(col.scale);
            let gc = at(&got, c);
            if !near(gc, o, k, scale, &mut report.max_ratio) {
                failed.push(format!(
                    "{case}: {} = {:?}, fixture {o:?} (k {k}, scale {scale:e}) {row:?}",
                    col.value, gc
                ));
            }
            let px = 2.0_f64.powi(col.power);
            match (&by_y, &by_x) {
                (Ok(gy), Ok(gx))
                    if scaled_ok(at(gy, c), gc, 2.0, scale)
                        && scaled_ok(at(gx, c), gc, px, scale) => {}
                _ => failed.push(format!(
                    "{case}: route P scale rule of {}: {by_y:?} {by_x:?}",
                    col.value
                )),
            }
        }
    }
    assert!(
        failed.is_empty(),
        "{item} ({base}, {} bits): {} failed rows:\n{}",
        T::MANTISSA_DIGITS,
        failed.len(),
        failed.join("\n")
    );
    report
}

/// Replays the rows of `item` in `slopes*.tsv`. The closure returns the slopes.
pub(crate) fn replay_slopes<T: Float, F>(item: &str, f: F) -> Report
where
    F: Fn(&Input<T>) -> Result<Vec<T>, Error>,
{
    let mut report = Report::default();
    let mut failed = Vec::new();
    for row in rows_of::<T>("slopes", item) {
        report.rows += 1;
        let case = row.get("case").to_string();
        let got = f(&input::<T>(&row, 1.0, 1.0));
        if let Some(e) = row.error() {
            report.error_rows += 1;
            match &got {
                Err(g) if code(g) == e => {}
                _ => failed.push(format!("{case}: want {e}, got {got:?}")),
            }
            continue;
        }
        let o = row.list("slopes");
        let (k, scale) = (row.num("k"), row.num("scale"));
        match got {
            Ok(d) if d.len() == o.len() => {
                for (j, (&dj, &oj)) in d.iter().zip(&o).enumerate() {
                    if !near(dj, oj, k, scale, &mut report.max_ratio) {
                        failed.push(format!("{case}: d[{j}] = {dj:?}, fixture {oj:?} (k {k})"));
                    }
                }
                let by_y = f(&input::<T>(&row, 2.0, 1.0));
                let by_x = f(&input::<T>(&row, 1.0, 2.0));
                let ok = match (&by_y, &by_x) {
                    (Ok(a), Ok(b)) => (0..d.len()).all(|j| {
                        scaled_ok(at(a, j), at(&d, j), 2.0, scale)
                            && scaled_ok(at(b, j), at(&d, j), 0.5, scale)
                    }),
                    _ => false,
                };
                if !ok {
                    failed.push(format!("{case}: route P scale rule: {by_y:?} {by_x:?}"));
                }
            }
            other => failed.push(format!("{case}: want {} slopes, got {other:?}", o.len())),
        }
    }
    assert!(
        failed.is_empty(),
        "{item} (slopes, {} bits): {} failed rows:\n{}",
        T::MANTISSA_DIGITS,
        failed.len(),
        failed.join("\n")
    );
    report
}

/// Replays the rows of `item` in `points*.tsv`. The closure returns `[value, d1, d2]` (for
/// `linear` any `d2`: the column is `-`).
pub(crate) fn replay_points<T: Float, F>(item: &str, f: F) -> Report
where
    F: Fn(&Input<T>) -> Result<[T; 3], Error>,
{
    let cols = [
        Col {
            value: "value",
            scale: "s0",
            power: 0,
        },
        Col {
            value: "d1",
            scale: "s1",
            power: -1,
        },
        Col {
            value: "d2",
            scale: "s2",
            power: -2,
        },
    ];
    replay("points", item, &cols, f)
}

/// Replays the rows of `item` in `integrals*.tsv`. The closure returns the integral.
pub(crate) fn replay_integrals<T: Float, F>(item: &str, f: F) -> Report
where
    F: Fn(&Input<T>) -> Result<T, Error>,
{
    let cols = [Col {
        value: "integral",
        scale: "scale",
        power: 1,
    }];
    replay("integrals", item, &cols, |c| f(c).map(|v| [v]))
}

/// Replays the rows of `item` in `grid2d*.tsv`. The closure returns `[value, dz/dx, dz/dy]`.
pub(crate) fn replay_grid2d<T: Float, F>(item: &str, f: F) -> Report
where
    F: Fn(&Input<T>) -> Result<[T; 3], Error>,
{
    let cols = [
        Col {
            value: "value",
            scale: "s0",
            power: 0,
        },
        Col {
            value: "dx",
            scale: "sx",
            power: -1,
        },
        Col {
            value: "dy",
            scale: "sy",
            power: -1,
        },
    ];
    replay("grid2d", item, &cols, f)
}

// Given shared fixture routes, when replayed, then oracle and scale checks pass.
#[test]
fn given_fixture_routes_when_replayed_then_oracle_and_scale_checks_pass() {
    fn check<T: Float>() {
        let slopes = replay_slopes::<T, _>("pchip", |c| {
            let mut d = vec![T::ZERO; c.x.len()];
            ricemath_interp::pchip::pchip_slopes(&c.x, &c.y, &mut d)?;
            Ok(d)
        });
        let points = replay_points::<T, _>("hermite", |c| {
            ricemath_interp::PiecewiseCubic::new(&c.x, &c.y, &c.extra, c.ext)?.eval(c.t)
        });
        let integrals = replay_integrals::<T, _>("hermite", |c| {
            ricemath_interp::PiecewiseCubic::new(&c.x, &c.y, &c.extra, c.ext)?.integral(c.a, c.b)
        });
        let grid = replay_grid2d::<T, _>("bilinear", |c| {
            ricemath_interp::bilinear::bilinear(&c.x, &c.y, &c.z, c.p, c.ext)
        });
        for report in [slopes, points, integrals, grid] {
            assert!(report.rows > report.error_rows && report.error_rows > 0);
            assert!(report.max_ratio <= 1.0);
        }
    }
    check::<f64>();
    check::<f32>();
}
