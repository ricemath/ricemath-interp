//! Fixture replay and continuity properties of the periodic cubic spline.
#[expect(dead_code, reason = "lint standard v1 baseline: refactory clears it")]
mod common;

use ricemath_interp::periodic::periodic_spline_slopes;
use ricemath_interp::{Error, Extrapolate, Float, PiecewiseCubic};

fn solve<T: Float>(x: &[T], y: &[T]) -> Result<Vec<T>, Error> {
    let mut d = vec![T::ZERO; x.len()];
    let mut work = vec![T::ZERO; 2 * x.len()];
    periodic_spline_slopes(x, y, &mut work, &mut d)?;
    Ok(d)
}

fn slopes<T: Float>() -> common::Report {
    common::replay_slopes::<T, _>("spline_periodic", |c| solve(&c.x, &c.y))
}

fn points<T: Float>() -> common::Report {
    common::replay_points::<T, _>("spline_periodic", |c| {
        let d = solve(&c.x, &c.y)?;
        PiecewiseCubic::new(&c.x, &c.y, &d, c.ext)?.eval(c.t)
    })
}

fn integrals<T: Float>() -> common::Report {
    common::replay_integrals::<T, _>("spline_periodic", |c| {
        let d = solve(&c.x, &c.y)?;
        PiecewiseCubic::new(&c.x, &c.y, &d, c.ext)?.integral(c.a, c.b)
    })
}

#[test]
fn slopes_f64() {
    let r = slopes::<f64>();
    assert_eq!((r.rows, r.error_rows), (14, 7));
}

#[test]
fn slopes_f32() {
    let r = slopes::<f32>();
    assert_eq!((r.rows, r.error_rows), (14, 7));
}

#[test]
fn points_f64() {
    let r = points::<f64>();
    assert_eq!((r.rows, r.error_rows), (120, 15));
}

#[test]
fn points_f32() {
    let r = points::<f32>();
    assert_eq!((r.rows, r.error_rows), (120, 15));
}

#[test]
fn integrals_f64() {
    let r = integrals::<f64>();
    assert_eq!((r.rows, r.error_rows), (42, 7));
}

#[test]
fn integrals_f32() {
    let r = integrals::<f32>();
    assert_eq!((r.rows, r.error_rows), (37, 7));
}

fn case(name: &str) -> (Vec<f64>, Vec<f64>) {
    let row = common::rows_of::<f64>("slopes", "spline_periodic")
        .into_iter()
        .find(|r| r.get("case") == name)
        .unwrap();
    (row.list("x"), row.list("y"))
}

#[test]
fn periodic_first_and_second_derivatives() {
    for name in ["02-sine", "03-uneven"] {
        let (x, y) = case(name);
        let d = solve(&x, &y).unwrap();
        assert_eq!(d[x.len() - 1], d[0]);
        let c = PiecewiseCubic::new(&x, &y, &d, Extrapolate::Error).unwrap();
        let left = c.eval(x[0]).unwrap()[2];
        let right = c.eval(x[x.len() - 1]).unwrap()[2];
        assert!((left - right).abs() <= 2.0_f64.powi(-30) * left.abs().max(right.abs()));
    }
}

#[test]
fn constant_data_have_zero_slopes() {
    let (x, y) = case("07-constant");
    assert!(solve(&x, &y).unwrap().iter().all(|&v| v == 0.0));
}

#[test]
fn three_points_solve_two_unknowns() {
    let (x, y) = case("01-three-points");
    let d = solve(&x, &y).unwrap();
    let expected = (y[1] - y[0]) / (x[1] - x[0]) + (y[2] - y[1]) / (x[2] - x[1]);
    assert_eq!(d, vec![expected; 3]);
}

#[test]
fn buffer_lengths_and_check_order() {
    let (x, y) = case("01-three-points");
    let mut d = [0.0; 3];
    let mut work = [0.0; 7];
    assert_eq!(
        periodic_spline_slopes(&x, &y, &mut work[..5], &mut d),
        Err(Error::BufferTooShort {
            name: "work",
            needed: 6,
            got: 5
        })
    );
    for len in [2, 4] {
        let mut wrong = vec![0.0; len];
        assert_eq!(
            periodic_spline_slopes(&x, &y, &mut [], &mut wrong),
            Err(Error::LengthMismatch {
                name: "d",
                expected: 3,
                got: len
            })
        );
    }
    periodic_spline_slopes(&x, &y, &mut work, &mut d).unwrap();
    let mut nonperiodic = y;
    nonperiodic[2] += 1.0;
    assert!(matches!(
        periodic_spline_slopes(&x, &nonperiodic, &mut [], &mut []),
        Err(Error::InvalidInput { name: "y", .. })
    ));
}
