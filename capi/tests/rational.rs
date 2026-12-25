//! Floater-Hormann exports through the C boundary: the exact cubic of the Rust tests
//! (tolerance 1e-11 for values, 1e-9 for derivatives), the f32 path, and invalid inputs.
#![allow(
    clippy::borrow_as_ptr,
    clippy::multiple_unsafe_ops_per_block,
    clippy::cast_possible_truncation,
    reason = "C-boundary test: raw pointers and f32 narrowing are the point"
)]
use core::ptr::null_mut;
use ricemath_interp_capi::*;

const X: [f64; 7] = [0.0, 0.3, 0.5, 1.1, 1.4, 2.0, 2.7];
fn p(t: f64) -> f64 {
    1.0 - 2.0 * t + 0.5 * t * t - t * t * t
}
fn dp(t: f64) -> f64 {
    -2.0 + t - 3.0 * t * t
}
fn detail() -> RmInterpErrorDetail {
    // SAFETY: the struct is plain data; all-zero is a valid value.
    unsafe { core::mem::zeroed() }
}

#[test]
fn given_a_cubic_when_called_through_c_then_value_and_derivative_are_exact() {
    let y: Vec<f64> = X.iter().map(|&t| p(t)).collect();
    let mut w = [0.0; 7];
    let mut d = detail();
    // SAFETY: arrays have 7 elements; detail is a live struct.
    unsafe {
        assert_eq!(
            rm_interp_floater_hormann_weights(X.as_ptr(), 7, 3, w.as_mut_ptr(), &mut d),
            0
        );
        for t in [0.1, 0.77, 1.25, 1.9, 2.4] {
            let (mut v, mut dv, mut v2) = (0.0, 0.0, 0.0);
            let (px, py, pw) = (X.as_ptr(), y.as_ptr(), w.as_ptr());
            assert_eq!(
                rm_interp_barycentric_rational_eval(px, py, pw, 7, t, 0, &mut v, &mut d),
                0
            );
            assert_eq!(
                rm_interp_barycentric_rational_derivative(px, py, pw, 7, t, 0, &mut dv, &mut d),
                0
            );
            let mut w2 = [0.0; 7];
            assert_eq!(
                rm_interp_floater_hormann(px, py, 7, 3, w2.as_mut_ptr(), t, 0, &mut v2, &mut d),
                0
            );
            assert!(
                (v - p(t)).abs() < 1e-11 && (v2 - p(t)).abs() < 1e-11,
                "t = {t}"
            );
            assert!((dv - dp(t)).abs() < 1e-9, "t = {t}");
        }
    }
}

#[test]
fn given_a_cubic_when_called_in_f32_then_value_is_close() {
    let x: Vec<f32> = X.iter().map(|&t| t as f32).collect();
    let y: Vec<f32> = X.iter().map(|&t| p(t) as f32).collect();
    let mut w = [0.0_f32; 7];
    let (mut v, mut dv) = (0.0_f32, 0.0_f32);
    let mut d = detail();
    // SAFETY: arrays have 7 elements; detail is a live struct.
    unsafe {
        assert_eq!(
            rm_interp_floater_hormann_f32(
                x.as_ptr(),
                y.as_ptr(),
                7,
                3,
                w.as_mut_ptr(),
                1.25,
                0,
                &mut v,
                &mut d
            ),
            0
        );
        assert_eq!(
            rm_interp_barycentric_rational_derivative_f32(
                x.as_ptr(),
                y.as_ptr(),
                w.as_ptr(),
                7,
                1.25,
                0,
                &mut dv,
                &mut d
            ),
            0
        );
    }
    assert!((f64::from(v) - p(1.25)).abs() < 1e-3);
    assert!((f64::from(dv) - dp(1.25)).abs() < 1e-2);
}

#[test]
fn given_invalid_input_when_called_then_status_and_position_are_reported() {
    let y: Vec<f64> = X.iter().map(|&t| p(t)).collect();
    let mut w = [0.0; 7];
    let mut v = 0.0;
    let mut d = detail();
    // SAFETY: arrays have 7 elements; null pointers are the case under test.
    unsafe {
        // t outside the grid with extrapolate 0
        let c = rm_interp_floater_hormann(
            X.as_ptr(),
            y.as_ptr(),
            7,
            3,
            w.as_mut_ptr(),
            9.0,
            0,
            &mut v,
            &mut d,
        );
        assert_eq!(rm_interp_error_kind(c), RM_INTERP_OUTSIDE_GRID);
        // the same t with the formula past the ends is fine
        assert_eq!(
            rm_interp_floater_hormann(
                X.as_ptr(),
                y.as_ptr(),
                7,
                3,
                w.as_mut_ptr(),
                9.0,
                1,
                &mut v,
                &mut d
            ),
            0
        );
        // d too large
        let c = rm_interp_floater_hormann_weights(X.as_ptr(), 7, 7, w.as_mut_ptr(), &mut d);
        assert_ne!(c, 0);
        // bad extrapolate code
        let c = rm_interp_floater_hormann(
            X.as_ptr(),
            y.as_ptr(),
            7,
            3,
            w.as_mut_ptr(),
            1.0,
            5,
            &mut v,
            &mut d,
        );
        assert_eq!(rm_interp_error_kind(c), RM_INTERP_INVALID_INPUT);
        // null pointer, with detail omitted
        let c =
            rm_interp_floater_hormann_weights(core::ptr::null(), 7, 3, w.as_mut_ptr(), null_mut());
        assert_eq!(rm_interp_error_kind(c), RM_INTERP_NULL_POINTER);
    }
}
