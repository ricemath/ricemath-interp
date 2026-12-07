//! The tests of `PiecewiseCubic`: the replay of every fixture row of the item `hermite` (the
//! slopes are given in the column `extra`; f64 and f32: route O, the error rows and the scale
//! rule of route P) and the properties of `spec/piecewise_cubic.yaml`.

mod common;

use ricemath_interp::cubic::PiecewiseCubic;
use ricemath_interp::{Error, Extrapolate, Float};

fn points<T: Float>() -> common::Report {
    common::replay_points::<T, _>("hermite", |c| {
        PiecewiseCubic::new(&c.x, &c.y, &c.extra, c.ext)?.eval(c.t)
    })
}

fn integrals<T: Float>() -> common::Report {
    common::replay_integrals::<T, _>("hermite", |c| {
        PiecewiseCubic::new(&c.x, &c.y, &c.extra, c.ext)?.integral(c.a, c.b)
    })
}

#[test]
fn points_f64() {
    let r = points::<f64>();
    assert_eq!((r.rows, r.error_rows), (196, 28));
}

#[test]
fn points_f32() {
    let r = points::<f32>();
    assert_eq!((r.rows, r.error_rows), (196, 28));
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

const X: [f64; 5] = [-1.0, -0.25, 0.5, 2.0, 2.125];
const Y: [f64; 5] = [3.0, -1.5, 0.25, 0.25, 9.0];
const D: [f64; 5] = [1.0, -2.0, 0.0, 4.5, -3.0];

#[test]
fn value_and_slope_at_each_knot() {
    let c = PiecewiseCubic::new(&X, &Y, &D, Extrapolate::Error).unwrap();
    for i in 0..X.len() - 1 {
        let [v, d1, _] = c.eval(X[i]).unwrap();
        assert_eq!((v, d1), (Y[i], D[i]), "knot {i}");
    }
    let [v, d1, _] = c.eval(X[4]).unwrap();
    assert!((v - Y[4]).abs() <= 64.0 * f64::EPSILON * 9.0);
    assert!((d1 - D[4]).abs() <= 64.0 * f64::EPSILON * 80.0);
    assert_eq!(c.value(2.25), Err(Error::OutsideGrid));
}

#[test]
fn integral_is_additive_and_changes_sign() {
    let c = PiecewiseCubic::new(&X, &Y, &D, Extrapolate::EndPiece).unwrap();
    let cuts = [-2.0, -1.0, -0.5, 0.5, 1.75, 2.0, 2.125, 2.5];
    for &a in &cuts {
        for &b in &cuts {
            let ab = c.integral(a, b).unwrap();
            assert_eq!(c.integral(b, a), Ok(-ab));
            for &e in &cuts {
                let (be, ae) = (c.integral(b, e).unwrap(), c.integral(a, e).unwrap());
                assert!(
                    (ab + be - ae).abs() <= 64.0 * f64::EPSILON * 4000.0,
                    "{a} {b} {e}"
                );
            }
        }
    }
}

#[test]
fn a_cubic_with_its_own_slopes_is_reproduced() {
    // p(t) = 2 - t + t^2/2 - t^3/8 with exact slopes; binary points keep every step exact
    // enough for 16 eps.
    let p = |t: f64| 2.0 - t + 0.5 * t * t - 0.125 * t * t * t;
    let dp = |t: f64| -1.0 + t - 0.375 * t * t;
    let x = [-2.0, -0.5, 0.0, 1.0, 3.0];
    let y = x.map(p);
    let d = x.map(dp);
    let c = PiecewiseCubic::new(&x, &y, &d, Extrapolate::EndPiece).unwrap();
    for k in 0..=40 {
        let t = -3.0 + 0.15625 * f64::from(k);
        let [v, d1, d2] = c.eval(t).unwrap();
        assert!((v - p(t)).abs() <= 16.0 * f64::EPSILON * 40.0, "t = {t}");
        assert!((d1 - dp(t)).abs() <= 16.0 * f64::EPSILON * 40.0, "t = {t}");
        assert!(
            (d2 - (1.0 - 0.75 * t)).abs() <= 16.0 * f64::EPSILON * 40.0,
            "t = {t}"
        );
    }
}

fn scaled_cubic<T: Float>(width: T) {
    // Given q(s) = 2 - s + s^2/2 - s^3/8 on a scaled interval,
    // when evaluated inside and outside it, then q and its derivatives agree.
    let x = [T::ZERO, width];
    let y = [T::TWO, T::from_f64(1.375)];
    let d = [-T::ONE / width, -T::from_f64(0.375) / width];
    let c = PiecewiseCubic::new(&x, &y, &d, Extrapolate::EndPiece).unwrap();
    for s in [-0.5, 0.0, 0.25, 0.5, 0.75, 1.0, 1.5] {
        let t = T::from_f64(s) * width;
        let expected = [
            2.0 - s + 0.5 * s * s - 0.125 * s * s * s,
            (-1.0 + s - 0.375 * s * s) / width.to_f64(),
            ((1.0 - 0.75 * s) / width.to_f64()) / width.to_f64(),
        ];
        let got = c.eval(t).unwrap();
        assert_eq!(c.value(t), Ok(got[0]));
        assert_eq!(c.derivative(t), Ok(got[1]));
        assert_eq!(c.second_derivative(t), Ok(got[2]));
        for (actual, reference) in got.into_iter().zip(expected) {
            let rounded = T::from_f64(reference).to_f64();
            let tolerance = 64.0 * T::EPSILON.to_f64() * rounded.abs()
                + T::MIN_POSITIVE.to_f64() * T::EPSILON.to_f64();
            assert!(
                (actual.to_f64() - rounded).abs() <= tolerance,
                "width={width}, s={s}: {actual} vs {rounded}"
            );
        }
    }
}

#[test]
fn ordinary_and_extreme_cubic_formulas() {
    for width in [1.0_f64, 1e-110, 1e110, 1e200] {
        scaled_cubic(width);
    }
    for width in [1.0_f32, 1e-10, 1e-18, 1e10, 1e20] {
        scaled_cubic(width);
    }
}

fn cubic_errors<T: Float>() {
    // Given finite data with unrepresentable curvature, when evaluated,
    // then every scalar accessor keeps the shared OutOfRange:value error.
    let x = [T::ZERO, T::MIN_POSITIVE];
    let y = [T::ZERO, T::ONE];
    let d = [T::ZERO; 2];
    let c = PiecewiseCubic::new(&x, &y, &d, Extrapolate::Error).unwrap();
    let error = Err(Error::OutOfRange { name: "value" });
    assert_eq!(c.value(T::ZERO), error);
    assert_eq!(c.derivative(T::ZERO), error);
    assert_eq!(c.second_derivative(T::ZERO), error);
    assert_eq!(c.eval(-T::ONE), Err(Error::OutsideGrid));
    assert!(matches!(
        c.eval(T::from_f64(f64::NAN)),
        Err(Error::InvalidInput { name: "t", .. })
    ));
}

#[test]
fn extreme_cubic_error_names() {
    cubic_errors::<f64>();
    cubic_errors::<f32>();
}

fn overflowing_span<T: Float>() {
    // Given finite opposite endpoints whose difference overflows, when sampled
    // at the midpoint, then the smoothstep value and derivatives stay finite.
    let x = [-T::MAX, T::MAX];
    let y = [T::ZERO, T::ONE];
    let d = [T::ZERO; 2];
    let c = PiecewiseCubic::new(&x, &y, &d, Extrapolate::Error).unwrap();
    let [value, slope, curvature] = c.eval(T::ZERO).unwrap();
    assert_eq!(value, T::HALF);
    let expected = (T::from_f64(0.75) / T::MAX).to_f64();
    let tolerance = T::EPSILON.to_f64() * T::MIN_POSITIVE.to_f64();
    assert!((slope.to_f64() - expected).abs() <= tolerance);
    assert_eq!(curvature, T::ZERO);
    assert_eq!(c.eval(x[0]), Ok([T::ZERO, T::ZERO, T::ZERO]));
    assert_eq!(c.eval(x[1]), Ok([T::ONE, T::ZERO, T::ZERO]));

    // Given a large constant on that span, when evaluated, then cancellation
    // in the basis derivatives cannot introduce an overflow.
    let y = [T::MAX; 2];
    let c = PiecewiseCubic::new(&x, &y, &d, Extrapolate::Error).unwrap();
    for t in [x[0], -T::MAX * T::HALF, T::ZERO, T::MAX * T::HALF, x[1]] {
        assert_eq!(c.eval(t), Ok([T::MAX, T::ZERO, T::ZERO]));
    }
}

#[test]
fn finite_endpoints_with_overflowing_span() {
    overflowing_span::<f64>();
    overflowing_span::<f32>();
}

fn tiny_values<T: Float>(width: T, height: T) {
    // Given a secant below the representable range, when evaluated halfway,
    // then the representable value is retained even though derivatives round to zero.
    let x = [T::ZERO, width];
    let y = [T::ZERO, height];
    let d = [T::ZERO; 2];
    let c = PiecewiseCubic::new(&x, &y, &d, Extrapolate::Error).unwrap();
    assert_eq!(
        c.eval(width * T::HALF),
        Ok([height * T::HALF, T::ZERO, T::ZERO])
    );
}

#[test]
fn underflowing_secant_keeps_the_value() {
    tiny_values(1e100_f64, 1e-300);
    tiny_values(1e10_f32, 1e-40);
}

fn large_endpoint_slopes<T: Float>(width: T) {
    // Given a wide interval with large finite endpoint slopes, when evaluated
    // at either endpoint, then the value, slope and finite curvature survive.
    let x = [T::ZERO, width];
    let y = [T::ZERO; 2];
    let slope = T::MAX * T::HALF;
    let d = [slope, -slope];
    let c = PiecewiseCubic::new(&x, &y, &d, Extrapolate::Error).unwrap();
    let curvature = -(slope / width) * T::TWO;
    for (t, expected_slope) in [(T::ZERO, slope), (width, -slope)] {
        assert_eq!(c.eval(t), Ok([T::ZERO, expected_slope, curvature]));
    }
}

#[test]
fn wide_interval_preserves_large_endpoint_slopes() {
    large_endpoint_slopes(1e200_f64);
    large_endpoint_slopes(1e20_f32);
}
