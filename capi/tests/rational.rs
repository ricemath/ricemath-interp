//! Floater-Hormann exports through the C boundary: the exact cubic of the Rust tests
//! (tolerance 1e-11 for values, 1e-9 for derivatives), the f32 path, and invalid inputs.
use core::ptr::{null, null_mut};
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

fn narrow(t: f64) -> f32 {
    #[expect(
        clippy::cast_possible_truncation,
        reason = "the f32 path needs the narrowed grid"
    )]
    let r = t as f32;
    r
}
type Det = RmInterpErrorDetail;

fn weights(x: &[f64], d: usize, w: &mut [f64], det: &mut Det) -> i32 {
    // SAFETY: the slices are live for the call; det is a live struct.
    unsafe { rm_interp_floater_hormann_weights(x.as_ptr(), x.len(), d, w.as_mut_ptr(), det) }
}
fn fh(x: &[f64], y: &[f64], d: usize, t: f64, extra: i32, out: &mut f64, det: &mut Det) -> i32 {
    let mut w = [0.0; 7];
    // SAFETY: the slices are live for the call; w has 7 elements; out and det are writable.
    unsafe {
        rm_interp_floater_hormann(
            x.as_ptr(),
            y.as_ptr(),
            x.len(),
            d,
            w.as_mut_ptr(),
            t,
            extra,
            out,
            det,
        )
    }
}
fn bary(x: &[f64], y: &[f64], w: &[f64], t: f64, out: &mut f64, det: &mut Det) -> i32 {
    // SAFETY: the slices are live for the call; out and det are writable.
    unsafe {
        rm_interp_barycentric_rational_eval(
            x.as_ptr(),
            y.as_ptr(),
            w.as_ptr(),
            x.len(),
            t,
            0,
            out,
            det,
        )
    }
}
fn bary_d(x: &[f64], y: &[f64], w: &[f64], t: f64, out: &mut f64, det: &mut Det) -> i32 {
    // SAFETY: the slices are live for the call; out and det are writable.
    unsafe {
        rm_interp_barycentric_rational_derivative(
            x.as_ptr(),
            y.as_ptr(),
            w.as_ptr(),
            x.len(),
            t,
            0,
            out,
            det,
        )
    }
}

#[test]
fn given_a_cubic_when_called_through_c_then_value_and_derivative_are_exact() {
    let y: Vec<f64> = X.iter().map(|&t| p(t)).collect();
    let mut w = [0.0; 7];
    let mut d = detail();
    assert_eq!(weights(&X, 3, &mut w, &mut d), 0);
    for t in [0.1, 0.77, 1.25, 1.9, 2.4] {
        let (mut v, mut dv, mut v2) = (0.0, 0.0, 0.0);
        assert_eq!(bary(&X, &y, &w, t, &mut v, &mut d), 0);
        assert_eq!(bary_d(&X, &y, &w, t, &mut dv, &mut d), 0);
        assert_eq!(fh(&X, &y, 3, t, 0, &mut v2, &mut d), 0);
        assert!(
            (v - p(t)).abs() < 1e-11 && (v2 - p(t)).abs() < 1e-11,
            "t = {t}"
        );
        assert!((dv - dp(t)).abs() < 1e-9, "t = {t}");
    }
}

#[test]
fn given_a_cubic_when_called_in_f32_then_value_is_close() {
    let x: Vec<f32> = X.iter().map(|&t| narrow(t)).collect();
    let y: Vec<f32> = X.iter().map(|&t| narrow(p(t))).collect();
    let mut w = [0.0_f32; 7];
    let (mut v, mut dv) = (0.0_f32, 0.0_f32);
    let mut d = detail();
    // SAFETY: arrays have 7 elements; v and d are writable.
    let c1 = unsafe {
        rm_interp_floater_hormann_f32(
            x.as_ptr(),
            y.as_ptr(),
            7,
            3,
            w.as_mut_ptr(),
            1.25,
            0,
            &raw mut v,
            &raw mut d,
        )
    };
    // SAFETY: arrays have 7 elements; dv and d are writable.
    let c2 = unsafe {
        rm_interp_barycentric_rational_derivative_f32(
            x.as_ptr(),
            y.as_ptr(),
            w.as_ptr(),
            7,
            1.25,
            0,
            &raw mut dv,
            &raw mut d,
        )
    };
    assert_eq!((c1, c2), (0, 0));
    assert!((f64::from(v) - p(1.25)).abs() < 1e-3);
    assert!((f64::from(dv) - dp(1.25)).abs() < 1e-2);
}

#[test]
fn given_invalid_input_when_called_then_status_and_position_are_reported() {
    let y: Vec<f64> = X.iter().map(|&t| p(t)).collect();
    let mut w = [0.0; 7];
    let mut v = 0.0;
    let mut d = detail();
    // t outside the grid with extrapolate 0
    let c = fh(&X, &y, 3, 9.0, 0, &mut v, &mut d);
    assert_eq!(rm_interp_error_kind(c), RM_INTERP_OUTSIDE_GRID);
    // the same t with the formula past the ends is fine
    assert_eq!(fh(&X, &y, 3, 9.0, 1, &mut v, &mut d), 0);
    // d too large
    assert_ne!(weights(&X, 7, &mut w, &mut d), 0);
    // bad extrapolate code
    let c = fh(&X, &y, 3, 1.0, 5, &mut v, &mut d);
    assert_eq!(rm_interp_error_kind(c), RM_INTERP_INVALID_INPUT);
    // null pointer, with detail omitted
    // SAFETY: the null pointer is the case under test; w has 7 elements.
    let c = unsafe { rm_interp_floater_hormann_weights(null(), 7, 3, w.as_mut_ptr(), null_mut()) };
    assert_eq!(rm_interp_error_kind(c), RM_INTERP_NULL_POINTER);
}
