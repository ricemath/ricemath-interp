//! PCHIP fixture replays and monotonicity properties for both float types.
#[expect(dead_code, reason = "lint standard v1 baseline: refactory clears it")]
mod common;

use ricemath_interp::pchip::pchip_slopes;
use ricemath_interp::{Error, Extrapolate, Float, Linear, PiecewiseCubic};

fn slopes<T: Float>() -> common::Report {
    common::replay_slopes::<T, _>("pchip", |c| {
        let mut d = vec![T::ZERO; c.x.len()];
        pchip_slopes(&c.x, &c.y, &mut d)?;
        Ok(d)
    })
}

fn points<T: Float>() -> common::Report {
    common::replay_points::<T, _>("pchip", |c| {
        let mut d = vec![T::ZERO; c.x.len()];
        pchip_slopes(&c.x, &c.y, &mut d)?;
        PiecewiseCubic::new(&c.x, &c.y, &d, c.ext)?.eval(c.t)
    })
}

fn integrals<T: Float>() -> common::Report {
    common::replay_integrals::<T, _>("pchip", |c| {
        let mut d = vec![T::ZERO; c.x.len()];
        pchip_slopes(&c.x, &c.y, &mut d)?;
        PiecewiseCubic::new(&c.x, &c.y, &d, c.ext)?.integral(c.a, c.b)
    })
}

#[test]
fn slopes_f64() {
    let r = slopes::<f64>();
    assert_eq!((r.rows, r.error_rows), (17, 6));
}

#[test]
fn slopes_f32() {
    let r = slopes::<f32>();
    assert_eq!((r.rows, r.error_rows), (17, 7));
}

#[test]
fn points_f64() {
    let r = points::<f64>();
    assert_eq!((r.rows, r.error_rows), (204, 23));
}

#[test]
fn points_f32() {
    let r = points::<f32>();
    assert_eq!((r.rows, r.error_rows), (204, 36));
}

#[test]
fn integrals_f64() {
    let r = integrals::<f64>();
    assert_eq!((r.rows, r.error_rows), (66, 11));
}

#[test]
fn integrals_f32() {
    let r = integrals::<f32>();
    assert_eq!((r.rows, r.error_rows), (56, 11));
}

fn case<T: Float>(name: &str) -> (Vec<T>, Vec<T>) {
    let row = common::rows_of::<T>("slopes", "pchip")
        .into_iter()
        .find(|r| r.get("case") == name)
        .unwrap();
    let convert = |col| row.list(col).into_iter().map(T::from_f64).collect();
    (convert("x"), convert("y"))
}

fn monotone<T: Float>() {
    let (x, y) = case::<T>("06-monotone-steep");
    let mut d = vec![T::ZERO; x.len()];
    pchip_slopes(&x, &y, &mut d).unwrap();
    let c = PiecewiseCubic::new(&x, &y, &d, Extrapolate::Error).unwrap();
    let mut previous = y[0];
    for i in 0..x.len() - 1 {
        for j in 1..=64 {
            let t = x[i] + (x[i + 1] - x[i]) * T::from_u32(j) / T::from_u32(64);
            let v = c.value(t).unwrap();
            assert!(v >= previous, "piece {i}, sample {j}: {v} < {previous}");
            previous = v;
        }
    }
}

fn flat_and_sign_changes<T: Float>() {
    let (x, y) = case::<T>("05-flat-and-sign-changes");
    let mut d = vec![T::ZERO; x.len()];
    pchip_slopes(&x, &y, &mut d).unwrap();
    let c = PiecewiseCubic::new(&x, &y, &d, Extrapolate::Error).unwrap();
    for j in 0..16 {
        let t = T::ONE + T::TWO * T::from_u32(j) / T::from_u32(15);
        assert_eq!(c.value(t).unwrap(), T::ONE);
    }
    for i in 1..x.len() - 1 {
        let left = (y[i] - y[i - 1]) / (x[i] - x[i - 1]);
        let right = (y[i + 1] - y[i]) / (x[i + 1] - x[i]);
        if left == T::ZERO || right == T::ZERO || (left > T::ZERO) != (right > T::ZERO) {
            assert_eq!(d[i], T::ZERO, "knot {i}");
        }
    }
}

fn two_points_and_length<T: Float>() {
    let x = [T::ZERO, T::TWO];
    let y = [T::ONE, T::from_u32(5)];
    let mut d = [T::ZERO; 2];
    pchip_slopes(&x, &y, &mut d).unwrap();
    assert_eq!(d, [T::TWO; 2]);
    let c = PiecewiseCubic::new(&x, &y, &d, Extrapolate::EndPiece).unwrap();
    let line = Linear::new(&x, &y, Extrapolate::EndPiece).unwrap();
    for j in 0..=32 {
        let t = T::from_u32(j) / T::from_u32(8) - T::ONE;
        assert_eq!(c.value(t), line.value(t));
        assert_eq!(c.eval(t).unwrap()[1], T::TWO);
        assert_eq!(c.eval(t).unwrap()[2], T::ZERO);
    }
    for len in [0, 1, 3] {
        assert_eq!(
            pchip_slopes(&x, &y, &mut vec![T::ZERO; len]),
            Err(Error::LengthMismatch {
                name: "d",
                expected: 2,
                got: len
            })
        );
    }
}

#[test]
fn monotone_f64() {
    monotone::<f64>();
}
#[test]
fn monotone_f32() {
    monotone::<f32>();
}
#[test]
fn flat_and_sign_changes_f64() {
    flat_and_sign_changes::<f64>();
}
#[test]
fn flat_and_sign_changes_f32() {
    flat_and_sign_changes::<f32>();
}
#[test]
fn two_points_and_length_f64() {
    two_points_and_length::<f64>();
}
#[test]
fn two_points_and_length_f32() {
    two_points_and_length::<f32>();
}
