//! Grid and scattered-point exports through the C boundary: replay of the reference files with the
//! tolerance of the Rust tests, f32 smoke, and one invalid input for each group.
#![expect(
    clippy::too_many_lines,
    clippy::multiple_unsafe_ops_per_block,
    clippy::cast_possible_truncation,
    clippy::indexing_slicing,
    clippy::unwrap_used,
    clippy::cast_possible_wrap,
    clippy::too_many_arguments,
    reason = "test file: long replay bodies, fixed-size fixtures and direct indexing"
)]
use core::ptr::null_mut;
use ricemath_interp_capi::*;

type Res<T> = Result<T, Box<dyn core::error::Error>>;

fn list(s: &str) -> Res<Vec<f64>> {
    Ok(s.split(';').map(str::parse).collect::<Result<_, _>>()?)
}
fn rows(file: &str) -> Res<Vec<Vec<String>>> {
    let path = format!("{}/../tests/{file}", env!("CARGO_MANIFEST_DIR"));
    Ok(std::fs::read_to_string(path)?
        .lines()
        .filter(|l| !l.starts_with('#'))
        .map(|l| l.split('\t').map(str::to_string).collect::<Vec<_>>())
        .collect())
}
fn detail() -> RmInterpErrorDetail {
    // SAFETY: the struct is plain data; all-zero is a valid value.
    unsafe { core::mem::zeroed() }
}
fn scale(z: &[f64]) -> f64 {
    1.0 + z.iter().fold(0.0_f64, |m, v| m.max(v.abs())) * 16.0
}
fn pack(axes: &[Vec<f64>]) -> (Vec<f64>, Vec<usize>) {
    (axes.concat(), axes.iter().map(Vec::len).collect())
}

#[test]
fn given_nd_rows_when_called_through_c_then_agree_within_tolerance() -> Res<()> {
    let (mut lin, mut near, mut cub) = (0, 0, 0);
    for r in rows("ndgrid_data/ndgrid.tsv")? {
        let axes = r[1].split('|').map(list).collect::<Res<Vec<_>>>()?;
        let (z, p, want) = (list(&r[2])?, list(&r[3])?, list(&r[4])?);
        let (flat, lens) = pack(&axes);
        let tol = 1e-13 * scale(&z);
        let mut out = [0.0_f64; 1];
        let mut g = vec![0.0; axes.len()];
        let mut d = detail();
        // SAFETY: every pointer is valid for its count.
        unsafe {
            match r[0].as_str() {
                "linear" => {
                    let s = rm_interp_linear_nd_grad(
                        flat.as_ptr(),
                        lens.as_ptr(),
                        lens.len(),
                        z.as_ptr(),
                        z.len(),
                        p.as_ptr(),
                        p.len(),
                        0,
                        out.as_mut_ptr(),
                        g.as_mut_ptr(),
                        g.len(),
                        &raw mut d,
                    );
                    assert_eq!(s, 0);
                    assert!((out[0] - want[0]).abs() <= tol);
                    for k in 0..g.len() {
                        assert!((g[k] - want[1 + k]).abs() <= tol * 8.0);
                    }
                    let s = rm_interp_linear_nd(
                        flat.as_ptr(),
                        lens.as_ptr(),
                        lens.len(),
                        z.as_ptr(),
                        z.len(),
                        p.as_ptr(),
                        p.len(),
                        0,
                        out.as_mut_ptr(),
                        null_mut(),
                    );
                    assert_eq!(s, 0);
                    assert!((out[0] - want[0]).abs() <= tol);
                    lin += 1;
                }
                "nearest" => {
                    let s = rm_interp_nearest_nd(
                        flat.as_ptr(),
                        lens.as_ptr(),
                        lens.len(),
                        z.as_ptr(),
                        z.len(),
                        p.as_ptr(),
                        p.len(),
                        0,
                        out.as_mut_ptr(),
                        &raw mut d,
                    );
                    assert_eq!(s, 0);
                    assert_eq!(out[0], want[0]);
                    near += 1;
                }
                "cubic3" => {
                    let n =
                        rm_interp_tricubic_slopes_len(axes[0].len(), axes[1].len(), axes[2].len());
                    let mut slopes = vec![0.0; n];
                    let mut work = vec![0.0; 3 * 8];
                    let s = rm_interp_tricubic_slopes(
                        axes[0].as_ptr(),
                        axes[0].len(),
                        axes[1].as_ptr(),
                        axes[1].len(),
                        axes[2].as_ptr(),
                        axes[2].len(),
                        z.as_ptr(),
                        z.len(),
                        work.as_mut_ptr(),
                        work.len(),
                        slopes.as_mut_ptr(),
                        n,
                        &raw mut d,
                    );
                    assert_eq!(s, 0);
                    let mut o4 = [0.0_f64; 4];
                    let s = rm_interp_tricubic(
                        axes[0].as_ptr(),
                        axes[0].len(),
                        axes[1].as_ptr(),
                        axes[1].len(),
                        axes[2].as_ptr(),
                        axes[2].len(),
                        z.as_ptr(),
                        z.len(),
                        slopes.as_ptr(),
                        n,
                        p.as_ptr(),
                        0,
                        o4.as_mut_ptr(),
                        &raw mut d,
                    );
                    assert_eq!(s, 0);
                    for k in 0..4 {
                        assert!((o4[k] - want[k]).abs() <= 1e-11 * scale(&z));
                    }
                    cub += 1;
                }
                _ => {}
            }
        }
    }
    assert!(lin >= 10 && near >= 10 && cub == 4);
    Ok(())
}

#[test]
fn given_linear3_when_called_through_c_then_plane_and_gradient() {
    let (x, y, w) = ([0.0, 1.0, 3.0], [0.0, 2.0], [0.0, 1.0]);
    let mut z = Vec::new();
    for &a in &x {
        for &b in &y {
            for &c in &w {
                z.push(1.0 + 2.0 * a + 3.0 * b - c);
            }
        }
    }
    let mut out = [0.0_f64; 4];
    // SAFETY: every pointer is valid for its count.
    let s = unsafe {
        rm_interp_linear3(
            x.as_ptr(),
            3,
            y.as_ptr(),
            2,
            w.as_ptr(),
            2,
            z.as_ptr(),
            z.len(),
            [2.0, 1.0, 0.5].as_ptr(),
            0,
            out.as_mut_ptr(),
            null_mut(),
        )
    };
    assert_eq!(s, 0);
    for (g, e) in out.iter().zip([7.5, 2.0, 3.0, -1.0]) {
        assert!((g - e).abs() < 1e-12);
    }
    let mut o32 = [0.0_f32; 4];
    let (x, y, w, z): (Vec<f32>, Vec<f32>, Vec<f32>, Vec<f32>) = (
        x.iter().map(|&v| v as f32).collect(),
        y.iter().map(|&v| v as f32).collect(),
        w.iter().map(|&v| v as f32).collect(),
        z.iter().map(|&v| v as f32).collect(),
    );
    // SAFETY: every pointer is valid for its count.
    let s = unsafe {
        rm_interp_linear3_f32(
            x.as_ptr(),
            3,
            y.as_ptr(),
            2,
            w.as_ptr(),
            2,
            z.as_ptr(),
            z.len(),
            [2.0f32, 1.0, 0.5].as_ptr(),
            0,
            o32.as_mut_ptr(),
            null_mut(),
        )
    };
    assert_eq!(s, 0);
    assert!((o32[0] - 7.5).abs() < 1e-5);
}

#[test]
fn given_invalid_nd_input_when_called_then_status_and_detail() {
    let (x, y) = ([0.0, 1.0], [0.0, 1.0]);
    let flat = [x[0], x[1], y[0], y[1]];
    let lens = [2usize, 2];
    let z = [0.0; 4];
    let mut out = 0.0_f64;
    let mut d = detail();
    // SAFETY: every pointer is valid for its count.
    let s = unsafe {
        rm_interp_linear_nd(
            flat.as_ptr(),
            lens.as_ptr(),
            2,
            z.as_ptr(),
            4,
            [5.0, 0.5].as_ptr(),
            2,
            0,
            &raw mut out,
            &raw mut d,
        )
    };
    assert_eq!(rm_interp_error_kind(s), 7);
    // SAFETY: as above; the outside code is bad.
    let s = unsafe {
        rm_interp_linear_nd(
            flat.as_ptr(),
            lens.as_ptr(),
            2,
            z.as_ptr(),
            4,
            [0.5, 0.5].as_ptr(),
            2,
            9,
            &raw mut out,
            null_mut(),
        )
    };
    assert_eq!(rm_interp_error_kind(s), 6);
    // SAFETY: a null axes pointer is reported, not read.
    let s = unsafe {
        rm_interp_linear_nd(
            core::ptr::null(),
            lens.as_ptr(),
            2,
            z.as_ptr(),
            4,
            [0.5, 0.5].as_ptr(),
            2,
            0,
            &raw mut out,
            null_mut(),
        )
    };
    assert_eq!(rm_interp_error_kind(s), 9);
}

#[test]
fn given_scattered_rows_when_called_through_c_then_agree_within_tolerance() -> Res<()> {
    let (mut rbf, mut idw) = (0, 0);
    for r in rows("scattered_data/scattered.tsv")? {
        let dim: usize = r[2].parse()?;
        let pts = r[5].split('|').map(list).collect::<Res<Vec<_>>>()?.concat();
        let (y, q) = (list(&r[6])?, list(&r[7])?);
        let want: f64 = r[8].parse()?;
        let mut out = 0.0_f64;
        let mut d = detail();
        if r[0] == "rbf" {
            let kernel = ["thin_plate", "cubic", "gaussian", "multiquadric"]
                .iter()
                .position(|k| *k == r[1])
                .unwrap() as i32;
            let (shape, smooth): (f64, f64) = (r[3].parse()?, r[4].parse()?);
            let n = y.len();
            let mut work = vec![0.0; rm_interp_rbf_work_len(kernel, dim, n)];
            let mut coef = vec![0.0; rm_interp_rbf_coef_len(kernel, dim, n)];
            let mut cond = 0.0_f64;
            // SAFETY: every pointer is valid for its count.
            unsafe {
                let s = rm_interp_rbf_fit(
                    kernel,
                    dim,
                    pts.as_ptr(),
                    y.as_ptr(),
                    n,
                    shape,
                    smooth,
                    work.as_mut_ptr(),
                    work.len(),
                    coef.as_mut_ptr(),
                    coef.len(),
                    &raw mut cond,
                    &raw mut d,
                );
                assert_eq!(s, 0);
                let s = rm_interp_rbf_value(
                    kernel,
                    dim,
                    pts.as_ptr(),
                    n,
                    coef.as_ptr(),
                    coef.len(),
                    shape,
                    q.as_ptr(),
                    &raw mut out,
                    &raw mut d,
                );
                assert_eq!(s, 0);
            }
            assert!((out - want).abs() / (1.0 + want.abs()) < 1e-8);
            rbf += 1;
        } else {
            let power: u32 = r[4].parse()?;
            // SAFETY: every pointer is valid for its count.
            let s = unsafe {
                rm_interp_idw_value(
                    dim,
                    pts.as_ptr(),
                    y.as_ptr(),
                    y.len(),
                    power,
                    q.as_ptr(),
                    &raw mut out,
                    &raw mut d,
                )
            };
            assert_eq!(s, 0);
            assert!((out - want).abs() <= 1e-13 * (1.0 + want.abs()));
            idw += 1;
        }
    }
    assert_eq!((rbf, idw), (72, 27));
    Ok(())
}

#[test]
fn given_invalid_scattered_input_when_called_then_status() {
    let pts = [0.0, 1.0, 1.0];
    let y = [1.0, 2.0, 3.0];
    let mut out = 0.0_f64;
    // SAFETY: every pointer is valid for its count; power 0 is invalid.
    let s = unsafe {
        rm_interp_idw_value(
            1,
            pts.as_ptr(),
            y.as_ptr(),
            3,
            0,
            [0.5].as_ptr(),
            &raw mut out,
            null_mut(),
        )
    };
    assert_eq!(rm_interp_error_kind(s), 6);
    let mut work = vec![0.0; rm_interp_rbf_work_len(1, 1, 3)];
    let mut coef = vec![0.0; rm_interp_rbf_coef_len(1, 1, 3)];
    let mut cond = 0.0_f64;
    // SAFETY: as above; the points 1 and 2 are equal.
    let s = unsafe {
        rm_interp_rbf_fit(
            1,
            1,
            pts.as_ptr(),
            y.as_ptr(),
            3,
            1.0,
            0.0,
            work.as_mut_ptr(),
            work.len(),
            coef.as_mut_ptr(),
            coef.len(),
            &raw mut cond,
            null_mut(),
        )
    };
    assert_ne!(s, 0);
    // SAFETY: a kernel code of 7 is invalid.
    let s = unsafe {
        rm_interp_rbf_fit(
            7,
            1,
            pts.as_ptr(),
            y.as_ptr(),
            3,
            1.0,
            0.0,
            work.as_mut_ptr(),
            work.len(),
            coef.as_mut_ptr(),
            coef.len(),
            &raw mut cond,
            null_mut(),
        )
    };
    assert_eq!(rm_interp_error_kind(s), 6);
}
