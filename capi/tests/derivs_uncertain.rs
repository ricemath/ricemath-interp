//! Derivative and uncertainty exports through the C boundary: replay of the reference files with the
//! tolerance of the Rust tests, f32 smoke checks, value checks of the pair results and invalid inputs.
use core::ptr::null_mut;
use ricemath_interp_capi::*;

#[cfg(test)]
mod helpers {
    pub(super) fn list(s: &str) -> Vec<f64> {
        s.split(';').map(|v| v.parse().expect("number")).collect()
    }
    pub(super) fn rows(file: &str) -> Vec<Vec<String>> {
        let path = format!("{}/../tests/{file}", env!("CARGO_MANIFEST_DIR"));
        std::fs::read_to_string(&path)
            .unwrap()
            .lines()
            .filter(|l| !l.starts_with('#'))
            .map(|l| l.split('\t').map(str::to_owned).collect())
            .collect()
    }
}
use helpers::{list, rows};
fn detail() -> RmInterpErrorDetail {
    // SAFETY: the struct holds integers, floats and byte arrays; all-zero is valid.
    unsafe { core::mem::zeroed() }
}

#[test]
fn given_fd_reference_when_exported_weights_computed_then_within_1e12() {
    let all = rows("fd_weights_data/fd_weights.tsv");
    assert_eq!(all.len(), 100);
    for r in &all {
        let (x0, nodes, m, want): (f64, _, usize, _) = (
            r[1].parse().unwrap(),
            list(&r[2]),
            r[3].parse().unwrap(),
            list(&r[4]),
        );
        let n = nodes.len();
        let (mut out, mut work) = (vec![0.0; n], vec![0.0; n]);
        // SAFETY: arrays are live with the lengths given; detail may be null.
        let s = unsafe {
            rm_interp_fd_weights(
                x0,
                nodes.as_ptr(),
                n,
                m,
                out.as_mut_ptr(),
                n,
                work.as_mut_ptr(),
                n,
                null_mut(),
            )
        };
        assert_eq!(s, 0);
        let scale = want.iter().fold(0.0_f64, |a, b| a.max(b.abs()));
        for (g, w) in out.iter().zip(&want) {
            assert!((g - w).abs() <= 1e-12 * scale, "{g} vs {w}");
        }
        // all orders: row m equals the single-order result
        let mut table = vec![0.0; (m + 1) * n];
        // SAFETY: as above.
        let s = unsafe {
            rm_interp_fd_weights_all_orders(
                x0,
                nodes.as_ptr(),
                n,
                m,
                table.as_mut_ptr(),
                table.len(),
                null_mut(),
            )
        };
        assert_eq!(s, 0);
        for (g, w) in table[m * n..].iter().zip(&want) {
            assert!((g - w).abs() <= 1e-12 * scale);
        }
    }
}

#[test]
fn given_uncertain_reference_when_exported_influence_weights_computed_then_within_1e12() {
    let all = rows("uncertain_data/weights.tsv");
    assert_eq!(all.len(), 60);
    for c in &all {
        let vals = if c[1] == "-" { vec![] } else { list(&c[1]) };
        let x = list(&c[2]);
        let xq: f64 = c[3].parse().unwrap();
        let want = list(&c[4]);
        let n = x.len();
        let mut got = vec![0.0; n];
        let mut work = vec![0.0; 3 * n];
        let status = if c[0] == "linear" {
            // SAFETY: arrays are live with the lengths given.
            unsafe {
                rm_interp_influence_weights_linear(
                    x.as_ptr(),
                    n,
                    xq,
                    got.as_mut_ptr(),
                    n,
                    null_mut(),
                )
            }
        } else {
            let kind = match c[0].as_str() {
                "not_a_knot" => 0,
                "natural" => 1,
                "clamped" => 2,
                _ => 3,
            };
            let end = RmInterpEnd {
                kind,
                left: vals.first().copied().unwrap_or(0.0),
                right: vals.get(1).copied().unwrap_or(0.0),
            };
            // SAFETY: as above.
            unsafe {
                rm_interp_influence_weights_cubic(
                    x.as_ptr(),
                    n,
                    end,
                    xq,
                    got.as_mut_ptr(),
                    n,
                    work.as_mut_ptr(),
                    3 * n,
                    null_mut(),
                )
            }
        };
        assert_eq!(status, 0);
        for (g, w) in got.iter().zip(&want) {
            assert!((g - w).abs() <= 1e-12 * (1.0 + w.abs()), "{g} vs {w}");
        }
    }
}

#[test]
fn given_hand_cases_when_pair_exports_called_then_values_match_the_rust_tests() {
    let (x, y, u) = ([0.0_f64, 1.0], [10.0_f64, 20.0], [0.2_f64, 0.2]);
    let mut out = [0.0; 2];
    // SAFETY: arrays are live with the lengths given.
    let s = unsafe {
        rm_interp_linear_u(
            x.as_ptr(),
            2,
            y.as_ptr(),
            2,
            u.as_ptr(),
            2,
            0.5,
            out.as_mut_ptr(),
            null_mut(),
        )
    };
    assert_eq!(s, 0);
    assert_eq!(out[0], 15.0);
    assert!((out[1] - 0.141_421_356_237_309_5).abs() < 1e-15);
    let mut cov = 0.0;
    // SAFETY: as above.
    let s = unsafe {
        rm_interp_covariance_between_linear(
            x.as_ptr(),
            2,
            u.as_ptr(),
            2,
            0.25,
            0.75,
            &raw mut cov,
            null_mut(),
        )
    };
    assert_eq!(s, 0);
    assert!((cov - 0.015).abs() < 1e-15);
    // derivative of x^2 at 1.5 from 5 samples (3 points): exact for a parabola
    let xs = [0.0_f64, 1.0, 2.0, 3.0, 4.0];
    let ys: Vec<f64> = xs.iter().map(|v| v * v).collect();
    let us = [0.1_f64; 5];
    let mut d = [0.0; 2];
    // SAFETY: as above.
    let s = unsafe {
        rm_interp_derivative_at_u(
            xs.as_ptr(),
            5,
            ys.as_ptr(),
            5,
            us.as_ptr(),
            5,
            1.5,
            1,
            3,
            d.as_mut_ptr(),
            null_mut(),
        )
    };
    assert_eq!(s, 0);
    assert!((d[0] - 3.0).abs() < 1e-12 && d[1] > 0.0);
    // PCHIP with a flag
    let mut flag = 7;
    let mut w = [0.0; 15];
    let ys2 = [0.0_f64, 1.0, 2.0, 3.0, 4.0];
    // SAFETY: as above.
    let s = unsafe {
        rm_interp_pchip_u(
            xs.as_ptr(),
            5,
            ys2.as_ptr(),
            5,
            us.as_ptr(),
            5,
            1.5,
            w.as_mut_ptr(),
            15,
            d.as_mut_ptr(),
            &raw mut flag,
            null_mut(),
        )
    };
    assert_eq!(s, 0);
    assert!((d[0] - 1.5).abs() < 1e-12);
    assert_eq!(flag, 0);
}

#[test]
fn given_f32_when_exports_called_then_results_agree_with_f64() {
    let (x, y, u) = ([0.0_f32, 1.0, 2.0], [0.0_f32, 1.0, 4.0], [0.1_f32; 3]);
    let mut out = [0.0_f32; 2];
    // SAFETY: arrays are live with the lengths given.
    let s = unsafe {
        rm_interp_derivative_at_u_f32(
            x.as_ptr(),
            3,
            y.as_ptr(),
            3,
            u.as_ptr(),
            3,
            1.0,
            1,
            3,
            out.as_mut_ptr(),
            null_mut(),
        )
    };
    assert_eq!(s, 0);
    assert!((out[0] - 2.0).abs() < 1e-5);
    let mut g = 0.0_f32;
    let w = [1.0_f32, -2.0, 2.0];
    // SAFETY: as above.
    assert_eq!(
        // SAFETY: the pointers are live and `g` is writable.
        unsafe { rm_interp_noise_gain_f32(w.as_ptr(), 3, &raw mut g, null_mut()) },
        0
    );
    assert!((g - 3.0).abs() < 1e-6);
}

#[test]
fn given_invalid_input_when_exports_called_then_status_and_detail_are_set_and_outputs_kept() {
    let x = [0.0_f64, 1.0, 1.0];
    let y = [0.0_f64, 1.0, 2.0];
    let mut out = [99.0_f64; 3];
    let mut d = detail();
    // SAFETY: arrays are live; detail is exclusive.
    let s = unsafe {
        rm_interp_derivative_sampled(
            x.as_ptr(),
            3,
            y.as_ptr(),
            3,
            1,
            2,
            out.as_mut_ptr(),
            3,
            &raw mut d,
        )
    };
    assert_eq!(s & 0xff, 2); // not increasing
    assert_eq!(d.code, s);
    assert_eq!(out, [99.0; 3]);
    // null pointer: kind 9
    let mut v = 0.0;
    // SAFETY: a null array is rejected before use.
    let s = unsafe { rm_interp_noise_gain(core::ptr::null(), 0, &raw mut v, null_mut()) };
    assert_eq!(s & 0xff, 9);
    // bad stencil kind
    let mut st = [0.0; 8];
    let mut count = 0;
    // SAFETY: arrays are live.
    let s = unsafe {
        rm_interp_fd_stencil_uniform(1, 2, 7, st.as_mut_ptr(), 8, &raw mut count, null_mut())
    };
    assert_eq!(s & 0xff, 6);
    // SAFETY: arrays are live.
    let s = unsafe {
        rm_interp_fd_stencil_uniform(1, 2, 0, st.as_mut_ptr(), 8, &raw mut count, null_mut())
    };
    assert_eq!((s, count), (0, 3));
}
