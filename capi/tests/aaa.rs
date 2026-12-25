//! AAA exports through the C boundary: replay of `tests/aaa_data/aaa.tsv` with the tolerance of the
//! Rust tests, and invalid inputs.
use core::ptr::null_mut;
use ricemath_interp_capi::*;

type Res<T> = Result<T, Box<dyn core::error::Error>>;

fn list(s: &str) -> Res<Vec<f64>> {
    Ok(s.split(';').map(str::parse).collect::<Result<_, _>>()?)
}
fn detail() -> RmInterpErrorDetail {
    // SAFETY: the struct is plain data; all-zero is a valid value.
    unsafe { core::mem::zeroed() }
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
        let mut work = vec![0.0; rm_interp_aaa_work_len(z.len(), deg)];
        let (mut m, mut d) = (0usize, detail());
        // SAFETY: all buffers have the lengths passed.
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
                &mut m,
                &mut d,
            )
        };
        assert_eq!(st, 0);
        for (x, ex) in q.iter().zip(&e) {
            let mut v = 0.0;
            // SAFETY: out holds 3*m values.
            let st = unsafe { rm_interp_aaa_eval(out.as_ptr(), 3 * m, *x, &mut v, &mut d) };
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
    let z: Vec<f32> = (0..30).map(|i| i as f32 / 29.0).collect();
    let f: Vec<f32> = z.iter().map(|x| x.exp()).collect();
    let (mut out, mut work) = (vec![0f32; 24], vec![0f32; rm_interp_aaa_work_len(30, 8)]);
    let (mut m, mut d, mut v) = (0usize, detail(), 0f32);
    // SAFETY: all buffers have the lengths passed.
    unsafe {
        assert_eq!(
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
                &mut m,
                &mut d
            ),
            0
        );
        assert_eq!(
            rm_interp_aaa_eval_f32(out.as_ptr(), 3 * m, 0.5, &mut v, &mut d),
            0
        );
    }
    assert!((v - 0.5f32.exp()).abs() < 1e-3);
}

#[test]
fn given_equal_points_or_null_when_called_then_status_is_not_ok() {
    let z = [0.0, 1.0, 1.0, 2.0];
    let f = [0.0; 4];
    let (mut out, mut work) = ([0.0; 12], vec![0.0; rm_interp_aaa_work_len(4, 4)]);
    let (mut m, mut d) = (0usize, detail());
    // SAFETY: all buffers have the lengths passed; null detail is allowed.
    unsafe {
        assert_ne!(
            rm_interp_aaa_fit(
                z.as_ptr(),
                f.as_ptr(),
                4,
                1e-8,
                4,
                out.as_mut_ptr(),
                12,
                work.as_mut_ptr(),
                work.len(),
                &mut m,
                &mut d
            ),
            0
        );
        assert_ne!(d.code, 0);
        assert_ne!(
            rm_interp_aaa_fit(
                z.as_ptr(),
                f.as_ptr(),
                4,
                1e-8,
                4,
                out.as_mut_ptr(),
                12,
                work.as_mut_ptr(),
                work.len(),
                null_mut(),
                null_mut()
            ),
            0
        );
        assert_ne!(
            rm_interp_aaa_eval(out.as_ptr(), 4, 0.5, &mut 0.0, &mut d),
            0
        );
    }
}
