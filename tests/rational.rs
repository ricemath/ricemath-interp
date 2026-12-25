//! Tests of the Floater-Hormann rational interpolation. The references are exact: polynomials
//! of degree up to d are reproduced exactly, their derivatives are the derivatives of the
//! polynomial, and the invalid inputs give the named errors.

use ricemath_interp::rational::{
    barycentric_rational_derivative, barycentric_rational_eval, floater_hormann,
    floater_hormann_weights,
};
use ricemath_interp::{Error, Extrapolate};

// Exact conversion of a small count to f64 (the tests use counts far below 2^32).
fn f(k: usize) -> f64 {
    f64::from(u32::try_from(k).unwrap())
}

// The cubic p(t) = 1 - 2 t + t^2/2 - t^3 and its derivative.
fn p(t: f64) -> f64 {
    1.0 - 2.0 * t + 0.5 * t * t - t * t * t
}

fn dp(t: f64) -> f64 {
    -2.0 + t - 3.0 * t * t
}

const UNEVEN: [f64; 7] = [0.0, 0.3, 0.5, 1.1, 1.4, 2.0, 2.7];

#[test]
fn cubic_on_seven_uneven_points_is_exact_for_d3() {
    let y: Vec<f64> = UNEVEN.iter().map(|&t| p(t)).collect();
    let mut w = [0.0; 7];
    for t in [0.1, 0.77, 1.25, 1.9, 2.4] {
        let v = floater_hormann(&UNEVEN, &y, 3, &mut w, t, Extrapolate::Error).unwrap();
        assert!((v - p(t)).abs() < 1e-11, "t = {t}: {v} vs {}", p(t));
    }
}

#[test]
fn node_values_are_returned_exactly() {
    let y: Vec<f64> = UNEVEN.iter().map(|&t| p(t)).collect();
    let mut w = [0.0; 7];
    floater_hormann_weights(&UNEVEN, 3, &mut w).unwrap();
    for k in 0..7 {
        let v = barycentric_rational_eval(&UNEVEN, &y, &w, UNEVEN[k], Extrapolate::Error).unwrap();
        assert_eq!(v, y[k]);
    }
}

#[test]
fn degree_n_is_the_polynomial_interpolant() {
    // Three points and d = 2: any quadratic is reproduced exactly, here t^2 + 1.
    let x = [0.0, 0.5, 2.0];
    let y = [1.0, 1.25, 5.0];
    let mut w = [0.0; 3];
    for t in [0.25_f64, 1.0, 1.75] {
        let v = floater_hormann(&x, &y, 2, &mut w, t, Extrapolate::Error).unwrap();
        assert!((v - (t * t + 1.0)).abs() < 1e-12);
    }
}

#[test]
fn derivative_of_the_cubic_is_exact() {
    let y: Vec<f64> = UNEVEN.iter().map(|&t| p(t)).collect();
    let mut w = [0.0; 7];
    floater_hormann_weights(&UNEVEN, 3, &mut w).unwrap();
    for t in [0.1, 0.77, 1.25, 1.9] {
        let d = barycentric_rational_derivative(&UNEVEN, &y, &w, t, Extrapolate::Error).unwrap();
        assert!((d - dp(t)).abs() < 1e-9, "t = {t}: {d} vs {}", dp(t));
    }
    // At the knots the node formula must give the polynomial derivative too.
    for &t in &UNEVEN {
        let d = barycentric_rational_derivative(&UNEVEN, &y, &w, t, Extrapolate::Error).unwrap();
        assert!((d - dp(t)).abs() < 1e-9, "knot {t}: {d} vs {}", dp(t));
    }
}

#[test]
fn smooth_function_error_falls_with_order_when_step_is_halved() {
    // exp on [0, 1] with d = 3: the error should fall roughly with order 4 in the step.
    let err = |n: usize| {
        let x: Vec<f64> = (0..=n).map(|k| f(k) / f(n)).collect();
        let y: Vec<f64> = x.iter().map(|&t| t.exp()).collect();
        let mut w = vec![0.0; n + 1];
        let v = floater_hormann(&x, &y, 3, &mut w, 0.37, Extrapolate::Error).unwrap();
        (v - 0.37_f64.exp()).abs()
    };
    // Measured ratios: 6.9 (8 to 16), 7.7 (16 to 32), 8.8 (32 to 64), 14.7 (64 to 128)
    // before the order is reached; the finest pair here must already be close to 16.
    let e64 = err(64);
    let e128 = err(128);
    assert!(e64 > 0.0 && e128 > 0.0);
    assert!(e64 / e128 > 12.0, "ratio {}", e64 / e128);
}

#[test]
fn runge_function_with_equal_steps_has_no_swing_at_the_ends() {
    // 1/(1 + 25 x^2) on [-1, 1] with 21 equal points and d = 3: a polynomial through the same
    // points swings near the ends; the rational interpolant must stay close to the function.
    let n = 20;
    let x: Vec<f64> = (0..=n).map(|k| -1.0 + 2.0 * f(k) / f(n)).collect();
    let y: Vec<f64> = x.iter().map(|&t| 1.0 / (1.0 + 25.0 * t * t)).collect();
    let mut w = vec![0.0; n + 1];
    floater_hormann_weights(&x, 3, &mut w).unwrap();
    let mut worst = 0.0_f64;
    for j in 0..=400 {
        let t = -1.0 + 2.0 * f(j) / 400.0;
        let v = barycentric_rational_eval(&x, &y, &w, t, Extrapolate::Error).unwrap();
        worst = worst.max((v - 1.0 / (1.0 + 25.0 * t * t)).abs());
    }
    assert!(worst < 0.1, "worst error {worst}");
}

#[test]
fn constant_data_is_reproduced_for_tiny_and_huge_steps() {
    for scale in [1e-200_f64, 1e150] {
        let x: Vec<f64> = (0..6).map(|k| f(k) * scale).collect();
        let y = [1.0; 6];
        let mut w = [0.0; 6];
        let v = floater_hormann(&x, &y, 3, &mut w, 2.5 * scale, Extrapolate::Error).unwrap();
        assert!(v.is_finite());
        assert!((v - 1.0).abs() < 1e-12, "scale {scale}: {v}");
    }
}

#[test]
fn derivative_of_a_constant_is_zero() {
    let x = [0.0, 1.0, 2.5];
    let y = [4.0; 3];
    let mut w = [0.0; 3];
    floater_hormann_weights(&x, 1, &mut w).unwrap();
    let d: f64 = barycentric_rational_derivative(&x, &y, &w, 0.7, Extrapolate::Error).unwrap();
    assert!(d.abs() < 1e-14);
}

#[test]
fn f32_path_agrees_with_f64_for_a_cubic() {
    let x = [0.0_f32, 1.0, 2.0, 3.0, 4.0];
    let y: Vec<f32> = x.iter().map(|&t| t * t * t).collect();
    let mut w = [0.0_f32; 5];
    let v = floater_hormann(&x, &y, 3, &mut w, 1.5, Extrapolate::Error).unwrap();
    assert!((v - 3.375).abs() < 1e-4, "{v}");
}

#[test]
fn invalid_degree_is_an_error() {
    let mut w = [0.0; 3];
    let err = floater_hormann_weights(&[0.0, 1.0, 2.0], 3, &mut w).unwrap_err();
    assert!(matches!(err, Error::InvalidInput { name: "d", .. }));
}

#[test]
fn short_weight_buffer_is_an_error() {
    let mut w = [0.0; 2];
    let err = floater_hormann_weights(&[0.0, 1.0, 2.0], 1, &mut w).unwrap_err();
    assert!(matches!(
        err,
        Error::BufferTooShort {
            name: "w",
            needed: 3,
            got: 2
        }
    ));
}

#[test]
fn non_increasing_points_are_an_error() {
    let mut w = [0.0; 3];
    let err = floater_hormann_weights(&[0.0, 2.0, 1.0], 1, &mut w).unwrap_err();
    assert!(matches!(err, Error::NotIncreasing { .. }));
}

#[test]
fn mismatched_values_are_an_error() {
    let x = [0.0, 1.0, 2.0];
    let w = [1.0, -1.0, 1.0];
    let err = barycentric_rational_eval(&x, &[1.0, 2.0], &w, 0.5, Extrapolate::Error).unwrap_err();
    assert!(matches!(err, Error::LengthMismatch { .. }));
}

#[test]
fn non_finite_point_is_an_error() {
    let x = [0.0, 1.0, 2.0];
    let y = [0.0, 1.0, 4.0];
    let mut w = [0.0; 3];
    floater_hormann_weights(&x, 1, &mut w).unwrap();
    let err = barycentric_rational_eval(&x, &y, &w, f64::NAN, Extrapolate::Error).unwrap_err();
    assert!(matches!(err, Error::NotFinite { name: "t", .. }));
}

#[test]
fn outside_the_grid_is_an_error_only_with_extrapolate_error() {
    let x = [0.0, 1.0, 2.0];
    let y = [0.0, 1.0, 4.0];
    let mut w = [0.0; 3];
    floater_hormann_weights(&x, 2, &mut w).unwrap();
    let err = barycentric_rational_eval(&x, &y, &w, 2.5, Extrapolate::Error).unwrap_err();
    assert_eq!(err, Error::OutsideGrid);
    let v: f64 = barycentric_rational_eval(&x, &y, &w, 2.5, Extrapolate::EndPiece).unwrap();
    assert!((v - 6.25).abs() < 1e-12);
}

#[test]
fn derivative_at_a_zero_weight_knot_is_an_error() {
    let x = [0.0, 1.0];
    let y = [0.0, 1.0];
    let w = [1.0, 0.0];
    let err = barycentric_rational_derivative(&x, &y, &w, 1.0, Extrapolate::Error).unwrap_err();
    assert!(matches!(err, Error::InvalidInput { name: "w", .. }));
}

// Route S: a second calculation. The weights are summed here straight from the defining
// equation (no call to floater_hormann_weights), and r(t) is the quotient of the two sums.
#[test]
fn second_calculation_from_the_defining_sums_agrees() {
    let n = UNEVEN.len() - 1;
    let d = 3;
    let y: Vec<f64> = UNEVEN.iter().map(|&t| p(t)).collect();
    let mut w = [0.0; 7];
    floater_hormann_weights(&UNEVEN, d, &mut w).unwrap();
    let mut direct = [0.0; 7];
    for (k, wk) in direct.iter_mut().enumerate() {
        let lo = k.saturating_sub(d);
        let hi = k.min(n - d);
        for i in lo..=hi {
            let mut prod = 1.0;
            for (j, xj) in UNEVEN.iter().enumerate().skip(i).take(d + 1) {
                if j != k {
                    prod /= UNEVEN[k] - xj;
                }
            }
            let sign = if i % 2 == 0 { 1.0 } else { -1.0 };
            *wk += sign * prod;
        }
    }
    for (a, b) in w.iter().zip(direct.iter()) {
        // Both sets of weights are scaled differently; compare the normalized ratios.
        assert!((a / w[0] - b / direct[0]).abs() < 1e-12);
    }
    for t in [0.1, 0.77, 1.25, 1.9, 2.4] {
        let (mut num, mut den) = (0.0, 0.0);
        for k in 0..7 {
            num += direct[k] * y[k] / (t - UNEVEN[k]);
            den += direct[k] / (t - UNEVEN[k]);
        }
        let v = barycentric_rational_eval(&UNEVEN, &y, &w, t, Extrapolate::Error).unwrap();
        assert!(
            (v - num / den).abs() < 1e-11,
            "t = {t}: {v} vs {}",
            num / den
        );
    }
}
