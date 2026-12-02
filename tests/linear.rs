//! The tests of `Linear`: the replay of every fixture row of the item `linear` (f64 and
//! f32: route O, the error rows and the scale rule of route P) and the properties of
//! `spec/linear.yaml`.

#[expect(dead_code, reason = "lint standard v1 baseline: refactory clears it")]
mod common;

use ricemath_interp::{Error, Extrapolate, Float, Linear};

fn points<T: Float>() -> common::Report {
    common::replay_points::<T, _>("linear", |c| {
        let [v, d1] = Linear::new(&c.x, &c.y, c.ext)?.eval(c.t)?;
        Ok([v, d1, T::ZERO])
    })
}

fn integrals<T: Float>() -> common::Report {
    common::replay_integrals::<T, _>("linear", |c| {
        Linear::new(&c.x, &c.y, c.ext)?.integral(c.a, c.b)
    })
}

#[test]
fn points_f64() {
    let r = points::<f64>();
    assert_eq!((r.rows, r.error_rows), (195, 27));
}

#[test]
fn points_f32() {
    let r = points::<f32>();
    assert_eq!((r.rows, r.error_rows), (195, 27));
}

#[test]
fn integrals_f64() {
    let r = integrals::<f64>();
    assert_eq!((r.rows, r.error_rows), (60, 10));
}

#[test]
fn integrals_f32() {
    let r = integrals::<f32>();
    assert_eq!((r.rows, r.error_rows), (55, 10));
}

const X: [f64; 6] = [-1.0, -0.25, 0.5, 2.0, 2.125, 7.0];
const Y: [f64; 6] = [3.0, -1.5, 0.25, 0.25, 9.0, -4.0];

#[test]
fn passes_through_the_points() {
    let line = Linear::new(&X, &Y, Extrapolate::Error).unwrap();
    for i in 0..X.len() - 1 {
        assert_eq!(line.value(X[i]), Ok(Y[i]), "knot {i}");
    }
    let last = line.value(X[5]).unwrap();
    assert!((last - Y[5]).abs() <= 2.0 * f64::EPSILON * 9.0);
}

#[test]
fn integral_is_additive_and_changes_sign() {
    let line = Linear::new(&X, &Y, Extrapolate::EndPiece).unwrap();
    let cuts = [-2.0, -1.0, -0.5, 0.5, 1.75, 2.0, 6.0, 8.0];
    for &a in &cuts {
        for &b in &cuts {
            let ab = line.integral(a, b).unwrap();
            assert_eq!(line.integral(b, a), Ok(-ab));
            for &c in &cuts {
                let (bc, ac) = (line.integral(b, c).unwrap(), line.integral(a, c).unwrap());
                assert!(
                    (ab + bc - ac).abs() <= 64.0 * f64::EPSILON * 200.0,
                    "{a} {b} {c}"
                );
            }
        }
    }
}

#[test]
fn the_derivative_is_the_secant_of_the_piece_on_the_right() {
    let line = Linear::new(&X, &Y, Extrapolate::Error).unwrap();
    for i in 0..X.len() - 1 {
        let secant = (Y[i + 1] - Y[i]) / (X[i + 1] - X[i]);
        assert_eq!(line.derivative(X[i]), Ok(secant), "knot {i}");
    }
    assert_eq!(line.derivative(X[5]), Ok((Y[5] - Y[4]) / (X[5] - X[4])));
    assert_eq!(line.value(7.5), Err(Error::OutsideGrid));
}
