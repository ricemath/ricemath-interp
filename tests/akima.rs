//! Replay of the fixture items `akima` and `makima` (f64 and f32) and the properties of
//! `spec/akima_slopes.yaml` and `spec/makima_slopes.yaml`.

mod common;

use ricemath_interp::akima::{akima_slopes, makima_slopes};
use ricemath_interp::{Error, Extrapolate, Float, PiecewiseCubic};

fn slope_rows<T, F>(item: &str, f: F) -> common::Report
where
    T: Float,
    F: Fn(&[T], &[T], &mut [T]) -> Result<(), Error>,
{
    common::replay_slopes::<T, _>(item, |c| {
        let mut d = vec![T::ZERO; c.x.len()];
        f(&c.x, &c.y, &mut d)?;
        Ok(d)
    })
}

fn point_rows<T, F>(item: &str, f: F) -> common::Report
where
    T: Float,
    F: Fn(&[T], &[T], &mut [T]) -> Result<(), Error>,
{
    common::replay_points::<T, _>(item, |c| {
        let mut d = vec![T::ZERO; c.x.len()];
        f(&c.x, &c.y, &mut d)?;
        PiecewiseCubic::new(&c.x, &c.y, &d, c.ext)?.eval(c.t)
    })
}

fn integral_rows<T, F>(item: &str, f: F) -> common::Report
where
    T: Float,
    F: Fn(&[T], &[T], &mut [T]) -> Result<(), Error>,
{
    common::replay_integrals::<T, _>(item, |c| {
        let mut d = vec![T::ZERO; c.x.len()];
        f(&c.x, &c.y, &mut d)?;
        PiecewiseCubic::new(&c.x, &c.y, &d, c.ext)?.integral(c.a, c.b)
    })
}

#[test]
fn akima_slopes_f64() {
    let r = slope_rows::<f64, _>("akima", akima_slopes::<f64>);
    assert_eq!((r.rows, r.error_rows), (17, 6));
}

#[test]
fn akima_slopes_f32() {
    let r = slope_rows::<f32, _>("akima", akima_slopes::<f32>);
    assert_eq!((r.rows, r.error_rows), (17, 7));
}

#[test]
fn akima_points_f64() {
    let r = point_rows::<f64, _>("akima", akima_slopes::<f64>);
    assert_eq!((r.rows, r.error_rows), (204, 23));
}

#[test]
fn akima_points_f32() {
    let r = point_rows::<f32, _>("akima", akima_slopes::<f32>);
    assert_eq!((r.rows, r.error_rows), (204, 36));
}

#[test]
fn akima_integrals_f64() {
    let r = integral_rows::<f64, _>("akima", akima_slopes::<f64>);
    assert_eq!((r.rows, r.error_rows), (66, 11));
}

#[test]
fn akima_integrals_f32() {
    let r = integral_rows::<f32, _>("akima", akima_slopes::<f32>);
    assert_eq!((r.rows, r.error_rows), (56, 11));
}

#[test]
fn makima_slopes_f64() {
    let r = slope_rows::<f64, _>("makima", makima_slopes::<f64>);
    assert_eq!((r.rows, r.error_rows), (17, 6));
}

#[test]
fn makima_slopes_f32() {
    let r = slope_rows::<f32, _>("makima", makima_slopes::<f32>);
    assert_eq!((r.rows, r.error_rows), (17, 7));
}

#[test]
fn makima_points_f64() {
    let r = point_rows::<f64, _>("makima", makima_slopes::<f64>);
    assert_eq!((r.rows, r.error_rows), (204, 23));
}

#[test]
fn makima_points_f32() {
    let r = point_rows::<f32, _>("makima", makima_slopes::<f32>);
    assert_eq!((r.rows, r.error_rows), (204, 36));
}

#[test]
fn makima_integrals_f64() {
    let r = integral_rows::<f64, _>("makima", makima_slopes::<f64>);
    assert_eq!((r.rows, r.error_rows), (66, 11));
}

#[test]
fn makima_integrals_f32() {
    let r = integral_rows::<f32, _>("makima", makima_slopes::<f32>);
    assert_eq!((r.rows, r.error_rows), (56, 11));
}

/// Knots of case `03-smooth` (`tools/oracle/gen_fixtures.py`).
const CASE_03_X: [f64; 8] = [0.0, 0.25, 0.5, 1.0, 1.5, 2.0, 3.0, 4.0];

type SlopeFn = fn(&[f64], &[f64], &mut [f64]) -> Result<(), Error>;

fn line_slopes(f: SlopeFn) {
    let y = CASE_03_X.map(|t| 3.0 * t - 1.0);
    let mut d = [0.0; 8];
    f(&CASE_03_X, &y, &mut d).unwrap();
    assert_eq!(d, [3.0; 8]);
    let c = PiecewiseCubic::new(&CASE_03_X, &y, &d, Extrapolate::Error).unwrap();
    for i in 0..CASE_03_X.len() - 1 {
        let t = f64::midpoint(CASE_03_X[i], CASE_03_X[i + 1]);
        let got = c.value(t).unwrap();
        let want = 3.0 * t - 1.0;
        assert!(
            (got - want).abs() <= 4.0 * f64::EPSILON * want.abs(),
            "midpoint {t}: {got} vs {want}"
        );
    }
}

#[test]
fn line_on_the_knots_of_case_03() {
    line_slopes(akima_slopes::<f64>);
    line_slopes(makima_slopes::<f64>);
}

#[test]
fn akima_slope_uses_two_knots_on_each_side() {
    let mut y = CASE_03_X.map(|t| 1.0 / (1.0 + t * t));
    let mut before = [0.0; 8];
    akima_slopes(&CASE_03_X, &y, &mut before).unwrap();
    y[6] += 1.0;
    let mut after = [0.0; 8];
    akima_slopes(&CASE_03_X, &y, &mut after).unwrap();
    assert_eq!(before[..4], after[..4]);
    assert_ne!(before, after);
}

#[test]
fn makima_flat_piece_of_case_05_is_one() {
    // Case `05-flat-and-sign-changes`: y is 1 on the knots 1, 2 and 3.
    let x = [0.0, 1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0];
    let y = [0.0, 1.0, 1.0, 1.0, 0.0, -1.0, -1.0, 2.0, 2.0];
    let mut d = [0.0; 9];
    makima_slopes(&x, &y, &mut d).unwrap();
    let c = PiecewiseCubic::new(&x, &y, &d, Extrapolate::Error).unwrap();
    for k in 0..16 {
        let t = if k == 15 {
            3.0
        } else {
            1.0 + 2.0 * f64::from(k) / 15.0
        };
        assert_eq!(c.value(t).unwrap(), 1.0, "t = {t}");
    }
}

#[test]
fn two_points_give_the_line() {
    let x = [0.0_f64, 2.0];
    let y = [-1.0, 5.0];
    let s = (y[1] - y[0]) / (x[1] - x[0]);
    let functions: [SlopeFn; 2] = [akima_slopes::<f64>, makima_slopes::<f64>];
    for f in functions {
        let mut d = [0.0; 2];
        f(&x, &y, &mut d).unwrap();
        assert_eq!(d, [s, s]);
        let c = PiecewiseCubic::new(&x, &y, &d, Extrapolate::EndPiece).unwrap();
        for t in [-1.0, 0.5, 2.0, 3.0] {
            assert_eq!(c.value(t).unwrap(), y[0] + s * (t - x[0]), "t = {t}");
        }
    }
}

#[test]
fn slope_slice_of_the_wrong_length() {
    let x = [0.0_f64, 1.0, 2.0];
    let y = [0.0, 1.0, 0.0];
    let mut d = [0.0; 2];
    let err = Error::LengthMismatch {
        name: "d",
        expected: 3,
        got: 2,
    };
    assert_eq!(akima_slopes(&x, &y, &mut d), Err(err));
    assert_eq!(makima_slopes(&x, &y, &mut d), Err(err));
}

// Given the shared replay routes, when run here, then oracle and scale checks pass.
#[test]
fn complementary_fixture_routes() {
    let report = common::replay_integrals::<f64, _>("hermite", |c| {
        PiecewiseCubic::new(&c.x, &c.y, &c.extra, c.ext)?.integral(c.a, c.b)
    });
    assert!(report.max_ratio <= 1.0);
    let report = common::replay_grid2d::<f64, _>("bilinear", |c| {
        ricemath_interp::bilinear::bilinear(&c.x, &c.y, &c.z, c.p, c.ext)
    });
    assert!(report.rows > report.error_rows && report.max_ratio <= 1.0);
}
