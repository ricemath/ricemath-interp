//! AAA exports through the C boundary: replay of `tests/aaa_data/aaa.tsv` with the tolerance of the
//! Rust tests, and invalid inputs.
use core::ptr::{addr_of_mut, null_mut};
use ricemath_interp_capi::*;

type Res<T> = Result<T, Box<dyn core::error::Error>>;

fn list(s: &str) -> Res<Vec<f64>> {
    Ok(s.split(';').map(str::parse).collect::<Result<_, _>>()?)
}
fn detail() -> RmInterpErrorDetail {
    // SAFETY: the struct is plain data; all-zero is a valid value.
    unsafe { core::mem::zeroed() }
}
/// Fit with the double functions; returns the status and the support point count.
fn fit(
    z: &[f64],
    f: &[f64],
    tol: f64,
    deg: usize,
    out: &mut [f64],
    d: *mut RmInterpErrorDetail,
) -> (i32, usize) {
    let mut work = vec![0.0; rm_interp_aaa_work_len(z.len(), deg)];
    let mut m = 0usize;
    // SAFETY: all buffers have the lengths passed; d is null or writable.
    let st = unsafe {
        rm_interp_aaa_fit(
            z.as_ptr(),
            f.as_ptr(),
            z.len(),
            tol,
            deg,
            out.as_mut_ptr(),
            out.len(),
            work.as_mut_ptr(),
            work.len(),
            addr_of_mut!(m),
            d,
        )
    };
    (st, m)
}
fn eval(out: &[f64], x: f64, d: *mut RmInterpErrorDetail) -> (i32, f64) {
    let mut v = 0.0;
    // SAFETY: out is readable for its length; v and d are writable.
    let st = unsafe { rm_interp_aaa_eval(out.as_ptr(), out.len(), x, addr_of_mut!(v), d) };
    (st, v)
}

#[test]
fn given_reference_rows_when_fitted_through_c_then_error_is_within_bound() -> Res<()> {
    let path = format!("{}/../tests/aaa_data/aaa.tsv", env!("CARGO_MANIFEST_DIR"));
    let text = std::fs::read_to_string(path)?;
    let mut seen = 0;
    for l in text.lines().filter(|l| !l.starts_with('#')) {
        let c: Vec<&str> = l.split('\t').collect();
        let (tol, deg): (f64, usize) = (c[1].parse()?, c[2].parse()?);
        let (z, f, q, e) = (list(c[3])?, list(c[4])?, list(c[5])?, list(c[6])?);
        let bound = match c[0] {
            "rational33" => 1e-12,
            "exp" => 1e-14,
            _ => 1e-8,
        };
        let mut out = vec![0.0; 3 * deg];
        let mut d = detail();
        let (st, m) = fit(&z, &f, tol, deg, &mut out, addr_of_mut!(d));
        assert_eq!(st, 0);
        for (x, ex) in q.iter().zip(&e) {
            let (st, v) = eval(&out[..3 * m], *x, addr_of_mut!(d));
            assert_eq!(st, 0);
            assert!(
                (v - ex).abs() / ex.abs().max(1.0) < bound,
                "{} {v} {ex}",
                c[0]
            );
        }
        seen += 1;
    }
    assert!(seen >= 3);
    Ok(())
}

#[test]
fn given_f32_data_when_fitted_then_value_is_close() {
    let z: Vec<f32> = (0..30u8).map(|i| f32::from(i) / 29.0).collect();
    let f: Vec<f32> = z.iter().map(|x| x.exp()).collect();
    let mut out = vec![0f32; 24];
    let mut work = vec![0f32; rm_interp_aaa_work_len(30, 8)];
    let (mut m, mut d, mut v) = (0usize, detail(), 0f32);
    // SAFETY: all buffers have the lengths passed.
    let st = unsafe {
        rm_interp_aaa_fit_f32(
            z.as_ptr(),
            f.as_ptr(),
            30,
            1e-5,
            8,
            out.as_mut_ptr(),
            24,
            work.as_mut_ptr(),
            work.len(),
            addr_of_mut!(m),
            addr_of_mut!(d),
        )
    };
    assert_eq!(st, 0);
    // SAFETY: out holds 3 * m values.
    let st = unsafe {
        rm_interp_aaa_eval_f32(out.as_ptr(), 3 * m, 0.5, addr_of_mut!(v), addr_of_mut!(d))
    };
    assert_eq!(st, 0);
    assert!((v - 0.5f32.exp()).abs() < 1e-3);
}

#[test]
fn given_equal_points_or_null_when_called_then_status_is_not_ok() {
    let z = [0.0, 1.0, 1.0, 2.0];
    let mut out = [0.0; 12];
    let mut d = detail();
    assert_ne!(fit(&z, &[0.0; 4], 1e-8, 4, &mut out, addr_of_mut!(d)).0, 0);
    assert_ne!(d.code, 0);
    assert_ne!(fit(&z, &[0.0; 4], 1e-8, 4, &mut out, null_mut()).0, 0);
    assert_ne!(eval(&out[..4], 0.5, addr_of_mut!(d)).0, 0);
}
