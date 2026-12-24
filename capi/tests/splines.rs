//! B-spline and smoothing-spline exports through the C boundary: replay of the reference files
//! with the tolerance of the Rust tests, and one invalid input for each group.
use core::ptr::{null, null_mut};
use ricemath_interp_capi::*;

type Res<T> = Result<T, Box<dyn core::error::Error>>;

fn list(s: &str) -> Res<Vec<f64>> {
    if s.is_empty() {
        return Ok(Vec::new());
    }
    Ok(s.split(';').map(str::parse).collect::<Result<_, _>>()?)
}
fn rows(file: &str, kind: &str) -> Res<Vec<Vec<String>>> {
    let path = format!("{}/../tests/{file}", env!("CARGO_MANIFEST_DIR"));
    Ok(std::fs::read_to_string(path)?
        .lines()
        .filter(|l| !l.starts_with('#'))
        .map(|l| l.split('\t').map(str::to_string).collect::<Vec<_>>())
        .filter(|r| r.first().is_some_and(|k| k == kind))
        .collect())
}
fn detail() -> RmInterpErrorDetail {
    // SAFETY: the struct is plain data; all-zero is a valid value.
    unsafe { core::mem::zeroed() }
}

#[test]
fn given_value_rows_when_called_through_c_then_agree_within_tolerance() -> Res<()> {
    for r in rows("bspline_data/bspline.tsv", "value")? {
        let k: usize = r[1].parse().unwrap();
        let (t, c) = (list(&r[2])?, list(&r[3])?);
        let x: f64 = r[4].parse().unwrap();
        let order: usize = r[5].parse().unwrap();
        let want: f64 = r[6].parse().unwrap();
        let scale =
            c.iter().fold(0.0_f64, |a, v| a.max(v.abs())) * 16f64.powi(i32::try_from(order)?);
        let mut out = 0.0;
        let mut d = detail();
        // SAFETY: arrays are live for the call; out and d are writable and disjoint.
        let code = unsafe {
            rm_interp_bspline_derivative(
                t.as_ptr(),
                t.len(),
                c.as_ptr(),
                c.len(),
                k,
                x,
                order,
                0,
                &raw mut out,
                &raw mut d,
            )
        };
        assert_eq!(code, 0);
        assert!(
            (out - want).abs() <= 256.0 * f64::EPSILON * scale.max(1.0),
            "{out} {want}"
        );
    }
    Ok(())
}

#[test]
fn given_interpolation_when_called_through_c_then_spline_passes_through_data() {
    let x = [0.0, 1.0, 2.0, 3.0, 4.0];
    let y = [1.0, 3.0, 2.0, 5.0, 4.0];
    let k = 3;
    let (mut t, mut c) = (vec![0.0; 9], vec![0.0; 5]);
    let mut work = vec![0.0; rm_interp_bspline_work_len(5, k)];
    let mut d = detail();
    // SAFETY: arrays are live for the call and disjoint.
    let code = unsafe {
        rm_interp_bspline_interpolate(
            x.as_ptr(),
            y.as_ptr(),
            5,
            k,
            t.as_mut_ptr(),
            9,
            c.as_mut_ptr(),
            5,
            work.as_mut_ptr(),
            work.len(),
            &raw mut d,
        )
    };
    assert_eq!(code, 0);
    for (xi, yi) in x.iter().zip(&y) {
        let mut v = 0.0;
        // SAFETY: arrays are live for the call.
        let code = unsafe {
            rm_interp_bspline_value(t.as_ptr(), 9, c.as_ptr(), 5, k, *xi, &raw mut v, null_mut())
        };
        assert_eq!(code, 0);
        assert!((v - yi).abs() < 1e-12);
    }
}

#[test]
fn given_lambda_rows_when_called_through_c_then_agree_within_tolerance() -> Res<()> {
    for r in rows("smoothing_data/smoothing.tsv", "lam")? {
        let (x, y) = (list(&r[2])?, list(&r[3])?);
        let w = list(&r[4])?;
        let lambda: f64 = r[5].parse().unwrap();
        let n = x.len();
        let (mut fit, mut slopes, mut info) = (vec![0.0; n], vec![0.0; n], [0.0; 3]);
        let mut work = vec![0.0; rm_interp_smoothing_spline_work_len(n)];
        let mut d = detail();
        let wp = if w.is_empty() { null() } else { w.as_ptr() };
        // SAFETY: arrays are live for the call and disjoint.
        let code = unsafe {
            rm_interp_smoothing_spline_lambda(
                x.as_ptr(),
                y.as_ptr(),
                wp,
                n,
                lambda,
                fit.as_mut_ptr(),
                slopes.as_mut_ptr(),
                work.as_mut_ptr(),
                work.len(),
                info.as_mut_ptr(),
                &raw mut d,
            )
        };
        assert_eq!(code, 0);
        let scale = y.iter().fold(1.0_f64, |a, v| a.max(v.abs()));
        for (g, e) in fit.iter().zip(list(&r[6])?) {
            assert!(
                (g - e).abs() <= 4096.0 * f64::EPSILON * scale,
                "fit {g} {e}"
            );
        }
        let edf: f64 = r[7].parse().unwrap();
        assert!((info[1] - edf).abs() <= 4096.0 * f64::EPSILON * f64::from(u32::try_from(n)?));
    }
    Ok(())
}

#[test]
fn given_invalid_input_when_called_through_c_then_status_and_detail_report_it() {
    let t = [0.0, 0.0, 1.0, 1.0];
    let c = [0.0, 1.0];
    let mut out = 0.0;
    let mut d = detail();
    // SAFETY: arrays are live; x = 5 lies outside the domain.
    let code = unsafe {
        rm_interp_bspline_value(
            t.as_ptr(),
            4,
            c.as_ptr(),
            2,
            1,
            5.0,
            &raw mut out,
            &raw mut d,
        )
    };
    assert_eq!(rm_interp_error_kind(code), 7);
    assert_eq!(d.code, code);
    // SAFETY: a null required pointer returns kind 9.
    let code = unsafe {
        rm_interp_bspline_value(null(), 4, c.as_ptr(), 2, 1, 0.5, &raw mut out, null_mut())
    };
    assert_eq!(rm_interp_error_kind(code), 9);
    let x = [0.0, 1.0, 2.0];
    let (mut fit, mut slopes, mut info, mut work) = ([0.0; 3], [0.0; 3], [0.0; 3], [0.0; 21]);
    // SAFETY: arrays are live; lambda below 0 is invalid.
    let code = unsafe {
        rm_interp_smoothing_spline_lambda(
            x.as_ptr(),
            x.as_ptr(),
            null(),
            3,
            -1.0,
            fit.as_mut_ptr(),
            slopes.as_mut_ptr(),
            work.as_mut_ptr(),
            21,
            info.as_mut_ptr(),
            &raw mut d,
        )
    };
    assert_eq!(rm_interp_error_kind(code), 6);
}
