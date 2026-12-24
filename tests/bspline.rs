//! Tests of the B-spline module against `tests/bspline_data/bspline.tsv` (route O and S of
//! `tools/oracle/gen_bspline.py`) and the properties of a B-spline.
mod common;

use ricemath_interp::bspline::{
    BsplineEnd, bspline_basis, bspline_basis_derivs, bspline_derivative, bspline_insert_knot,
    bspline_integral, bspline_interpolate, bspline_interpolate_end, bspline_interpolate_knots,
    bspline_least_squares, bspline_value, bspline_work_len,
};
use ricemath_interp::{EndCondition, Error, Extrapolate, PiecewiseCubic, cubic_spline_slopes};

fn list(s: &str) -> Vec<f64> {
    if s.is_empty() {
        return Vec::new();
    }
    s.split(';').map(|v| v.parse().unwrap()).collect()
}

fn pair(s: &str) -> (Vec<f64>, Vec<f64>) {
    let (a, b) = s.split_once('|').unwrap_or((s, ""));
    (list(a), list(b))
}

fn rows() -> Vec<Vec<String>> {
    let path = format!(
        "{}/tests/bspline_data/bspline.tsv",
        env!("CARGO_MANIFEST_DIR")
    );
    std::fs::read_to_string(path)
        .unwrap()
        .lines()
        .filter(|l| !l.starts_with('#'))
        .map(|l| l.split('\t').map(str::to_string).collect())
        .collect()
}

fn close(got: f64, want: f64, scale: f64, k_eps: f64, what: &str) -> f64 {
    let ratio = (got - want).abs() / (k_eps * f64::EPSILON * scale.max(1.0));
    assert!(
        ratio <= 1.0,
        "{what}: got {got}, want {want}, ratio {ratio}"
    );
    ratio
}

#[test]
fn given_reference_rows_when_evaluated_then_agree_within_tolerance() {
    let mut worst = [0.0_f64; 5];
    for r in rows() {
        let k: usize = r[1].parse().unwrap();
        match r[0].as_str() {
            "basis" => {
                let (t, x) = (list(&r[2]), r[4].parse::<f64>().unwrap());
                let want = list(&r[6]);
                let mut out = [0.0; 8];
                let i = bspline_basis(&t, k, x, &mut out).unwrap();
                let mut full = vec![0.0; want.len()];
                for m in 0..=k {
                    full[i - k + m] = out[m];
                }
                for (g, w) in full.iter().zip(&want) {
                    worst[0] = worst[0].max(close(*g, *w, 1.0, 16.0, "basis"));
                }
            }
            "value" => {
                let (t, c) = (list(&r[2]), list(&r[3]));
                let x: f64 = r[4].parse().unwrap();
                let order: usize = r[5].parse().unwrap();
                let want: f64 = r[6].parse().unwrap();
                let scale = c.iter().fold(0.0_f64, |a, v| a.max(v.abs()))
                    * (0..order).fold(1.0, |a, _| a * 16.0);
                let got = bspline_derivative(&t, &c, k, x, order, Extrapolate::Error).unwrap();
                worst[1] = worst[1].max(close(got, want, scale, 256.0, "value"));
            }
            "integral" => {
                let (t, c) = (list(&r[2]), list(&r[3]));
                let ab = list(&r[4]);
                let want: f64 = r[6].parse().unwrap();
                let scale = c.iter().fold(0.0_f64, |a, v| a.max(v.abs()));
                let got = bspline_integral(&t, &c, k, ab[0], ab[1]).unwrap();
                worst[2] = worst[2].max(close(got, want, scale, 256.0, "integral"));
            }
            "interp" => {
                let (x, y) = (list(&r[3]), list(&r[4]));
                let (left, right) = pair(&r[5]);
                let (q, want) = pair(&r[6]);
                let n = x.len();
                let h = (k.max(1) - 1) / 2;
                let (nt, nc) = if r[2] == "nak" {
                    (n + k + 1, n)
                } else {
                    (n + 2 * h + k + 1, n + 2 * h)
                };
                let (mut t, mut c) = (vec![0.0; nt], vec![0.0; nc]);
                let mut work = vec![0.0; bspline_work_len(nc, k)];
                let end = match r[2].as_str() {
                    "nak" => BsplineEnd::NotAKnot,
                    "natural" => BsplineEnd::Natural,
                    _ => BsplineEnd::Clamped {
                        left: &left,
                        right: &right,
                    },
                };
                bspline_interpolate_end(&x, &y, k, end, &mut t, &mut c, &mut work).unwrap();
                for (qq, w) in q.iter().zip(&want) {
                    let got = bspline_value(&t, &c, k, *qq).unwrap();
                    worst[3] = worst[3].max(close(got, *w, 9.0, 4096.0, "interp"));
                }
            }
            _ => {
                let (t, xs, ys) = (list(&r[2]), list(&r[3]), list(&r[4]));
                let (q, want) = pair(&r[6]);
                let n = t.len() - k - 1;
                let mut c = vec![0.0; n];
                let mut work = vec![0.0; bspline_work_len(n, k)];
                bspline_least_squares(&t, &xs, &ys, k, &mut c, &mut work).unwrap();
                for (qq, w) in q.iter().zip(&want) {
                    let got = bspline_value(&t, &c, k, *qq).unwrap();
                    worst[4] = worst[4].max(close(got, *w, 2.0, 1.0e6, "lsq"));
                }
            }
        }
    }
    println!("largest ratio error/tolerance per route: {worst:?}");
}

#[test]
fn given_any_point_when_basis_computed_then_values_sum_to_one() {
    let t = [0.0_f64, 0.0, 0.0, 0.0, 0.3, 0.3, 0.5, 1.0, 1.0, 1.0, 1.0];
    let mut out = [0.0; 4];
    for j in 0..=100 {
        bspline_basis(&t, 3, f64::from(j) / 100.0, &mut out).unwrap();
        assert!((out.iter().sum::<f64>() - 1.0).abs() < 1e-15);
        assert!(out.iter().all(|v| *v >= 0.0));
    }
}

#[test]
fn given_basis_derivatives_when_summed_then_they_vanish() {
    let t = [0.0_f64, 0.0, 0.0, 0.0, 0.5, 1.0, 1.0, 1.0, 1.0];
    let mut out = [0.0; 12];
    bspline_basis_derivs(&t, 3, 0.7, 2, &mut out).unwrap();
    for r in 1..3 {
        assert!(out[r * 4..r * 4 + 4].iter().sum::<f64>().abs() < 1e-12);
    }
}

#[test]
fn given_polynomial_data_when_interpolated_then_polynomial_is_returned() {
    for k in 1..=7_usize {
        let x: Vec<f64> = (0..12)
            .map(|j| f64::from(j) * 0.25 + f64::from(j * j) * 0.01)
            .collect();
        let coef: Vec<f64> = (0..=k)
            .map(|p| f64::from(u32::try_from(p).unwrap() + 1) / 7.0)
            .collect();
        let f = |v: f64| coef.iter().rev().fold(0.0, |a, &cf| a * v + cf);
        let y: Vec<f64> = x.iter().map(|&v| f(v)).collect();
        let n = x.len();
        let (mut t, mut c) = (vec![0.0; n + k + 1], vec![0.0; n]);
        let mut work = vec![0.0; bspline_work_len(n, k)];
        bspline_interpolate(&x, &y, k, &mut t, &mut c, &mut work).unwrap();
        for q in [0.1, 1.3, 2.2, 3.1] {
            let got = bspline_value(&t, &c, k, q).unwrap();
            assert!(
                (got - f(q)).abs() <= 1e-9 * f(q).abs().max(1.0),
                "k={k} q={q}"
            );
        }
    }
}

#[test]
fn given_cubic_data_when_interpolated_then_equals_present_cubic_spline() {
    let x = [0.0_f64, 0.5, 1.5, 2.0, 3.5, 4.0, 5.5];
    let y = [1.0, -2.0, 0.5, 3.0, 2.0, -1.0, 0.25];
    let n = x.len();
    let (mut t, mut c) = (vec![0.0; n + 4], vec![0.0; n]);
    let mut work = vec![0.0; bspline_work_len(n, 3)];
    bspline_interpolate(&x, &y, 3, &mut t, &mut c, &mut work).unwrap();
    let mut d = vec![0.0; n];
    cubic_spline_slopes(&x, &y, EndCondition::NotAKnot, &mut vec![0.0; n], &mut d).unwrap();
    let cubic = PiecewiseCubic::new(&x, &y, &d, Extrapolate::Error).unwrap();
    for q in [0.1, 0.7, 1.9, 2.5, 3.9, 5.0] {
        let got = bspline_value(&t, &c, 3, q).unwrap();
        assert!((got - cubic.value(q).unwrap()).abs() < 1e-12, "q={q}");
    }
}

#[test]
fn given_a_knot_inserted_when_evaluated_then_curve_is_unchanged() {
    let t = [0.0_f64, 0.0, 0.0, 0.0, 0.4, 1.0, 1.0, 1.0, 1.0];
    let c = [1.0, -2.0, 0.5, 3.0, 2.0];
    for x in [0.2, 0.4, 0.7] {
        let (mut t2, mut c2) = ([0.0; 10], [0.0; 6]);
        bspline_insert_knot(&t, &c, 3, x, &mut t2, &mut c2).unwrap();
        for q in [0.0, 0.1, 0.4, 0.55, 0.9, 1.0] {
            let a = bspline_value(&t, &c, 3, q).unwrap();
            let b = bspline_value(&t2, &c2, 3, q).unwrap();
            assert!((a - b).abs() < 1e-14, "x={x} q={q}");
        }
    }
}

#[test]
fn given_natural_and_clamped_ends_when_interpolated_then_end_conditions_hold() {
    let x = [0.0_f64, 1.0, 2.5, 3.0, 4.5, 5.0];
    let y = [1.0, 3.0, -1.0, 0.0, 2.0, 1.5];
    let k = 5;
    let (mut t, mut c) = (vec![0.0; 6 + 8 + 6 - 4 + 4 - 4], vec![0.0; 10]);
    t.resize(16, 0.0);
    let mut work = vec![0.0; bspline_work_len(10, k)];
    bspline_interpolate_end(&x, &y, k, BsplineEnd::Natural, &mut t, &mut c, &mut work).unwrap();
    for e in [0.0, 5.0] {
        for order in [3, 4] {
            let v = bspline_derivative(&t, &c, k, e, order, Extrapolate::Error).unwrap();
            assert!(v.abs() < 1e-9, "order {order} at {e}: {v}");
        }
    }
    let (l, r) = ([0.5, -1.0], [2.0, 0.25]);
    let end = BsplineEnd::Clamped {
        left: &l,
        right: &r,
    };
    bspline_interpolate_end(&x, &y, k, end, &mut t, &mut c, &mut work).unwrap();
    let got = |e: f64, o: usize| bspline_derivative(&t, &c, k, e, o, Extrapolate::Error).unwrap();
    assert!((got(0.0, 1) - 0.5).abs() < 1e-9 && (got(0.0, 2) + 1.0).abs() < 1e-9);
    assert!((got(5.0, 1) - 2.0).abs() < 1e-9 && (got(5.0, 2) - 0.25).abs() < 1e-9);
}

#[test]
fn given_integral_limits_reversed_when_computed_then_sign_changes() {
    let t = [0.0_f64, 0.0, 0.0, 1.0, 1.0, 1.0];
    let c = [0.0, 0.0, 1.0];
    let up = bspline_integral(&t, &c, 2, 0.2, 0.9).unwrap();
    let down = bspline_integral(&t, &c, 2, 0.9, 0.2).unwrap();
    assert_eq!(up, -down);
    assert!((up - (0.9_f64.powi(3) - 0.2_f64.powi(3)) / 3.0).abs() < 1e-15);
}

#[test]
fn given_extrapolation_rule_when_point_outside_then_error_or_end_piece() {
    let t = [0.0_f64, 0.0, 0.0, 1.0, 1.0, 1.0];
    let c = [0.0, 0.0, 1.0];
    assert_eq!(bspline_value(&t, &c, 2, 1.5), Err(Error::OutsideGrid));
    let v = bspline_derivative(&t, &c, 2, 1.5, 0, Extrapolate::EndPiece).unwrap();
    assert!((v - 2.25).abs() < 1e-15);
    assert_eq!(
        bspline_derivative(&t, &c, 2, 0.5, 3, Extrapolate::Error),
        Ok(0.0)
    );
}

#[test]
fn given_schoenberg_whitney_violation_when_interpolated_then_error() {
    // The point 0.1 is the only one in the support of the last two functions' left part.
    let t = [0.0_f64, 0.0, 0.0, 0.0, 0.5, 0.6, 1.0, 1.0, 1.0, 1.0];
    let x = [0.0_f64, 0.1, 0.2, 0.3, 0.4, 1.0];
    let y = [0.0; 6];
    let (mut c, mut work) = ([0.0; 6], [0.0; 6 * 11]);
    let e = bspline_interpolate_knots(&t, &x, &y, 3, &mut c, &mut work).unwrap_err();
    assert!(matches!(e, Error::InvalidInput { name: "x", .. }), "{e:?}");
}

#[test]
fn given_one_invalid_input_per_limited_argument_when_called_then_error() {
    let t = [0.0_f64, 0.0, 1.0, 1.0];
    let c = [1.0, 2.0];
    let mut out = [0.0; 4];
    // degree above 7
    assert!(matches!(
        bspline_basis(&t, 8, 0.5, &mut out),
        Err(Error::InvalidInput { name: "k", .. })
    ));
    // too few knots for the degree
    assert!(matches!(
        bspline_basis(&t, 2, 0.5, &mut out),
        Err(Error::TooFewPoints { name: "t", .. })
    ));
    // knots that decrease
    assert!(matches!(
        bspline_basis(&[0.0, 1.0, 0.5, 1.0], 1, 0.5, &mut out),
        Err(Error::NotIncreasing { name: "t", .. })
    ));
    // x not finite, x outside the domain
    assert!(matches!(
        bspline_basis(&t, 1, f64::NAN, &mut out),
        Err(Error::InvalidInput { name: "x", .. })
    ));
    assert_eq!(
        bspline_basis(&t, 1, -0.1, &mut out),
        Err(Error::OutsideGrid)
    );
    // out too short; order above the degree
    assert!(matches!(
        bspline_basis(&t, 1, 0.5, &mut out[..1]),
        Err(Error::BufferTooShort { name: "out", .. })
    ));
    assert!(matches!(
        bspline_basis_derivs(&t, 1, 0.5, 2, &mut out),
        Err(Error::InvalidInput { name: "order", .. })
    ));
    // coefficient count, coefficient not finite
    assert!(matches!(
        bspline_value(&t, &[1.0], 1, 0.5),
        Err(Error::LengthMismatch { name: "c", .. })
    ));
    assert!(matches!(
        bspline_value(&t, &[1.0, f64::NAN], 1, 0.5),
        Err(Error::NotFinite { name: "c", .. })
    ));
}

#[test]
fn given_invalid_integral_or_insertion_inputs_when_called_then_error() {
    let t = [0.0_f64, 0.0, 1.0, 1.0];
    let c = [1.0, 2.0];
    // integral limit outside
    assert_eq!(
        bspline_integral(&t, &c, 1, 0.0, 2.0),
        Err(Error::OutsideGrid)
    );
    // knot insertion: lengths of the outputs
    let (mut t2, mut c2) = ([0.0; 4], [0.0; 3]);
    assert!(matches!(
        bspline_insert_knot(&t, &c, 1, 0.5, &mut t2, &mut c2),
        Err(Error::LengthMismatch { name: "t_out", .. })
    ));
}

#[test]
fn given_invalid_interpolation_inputs_when_called_then_error() {
    let y = [0.0, 1.0, 0.0, 1.0];
    let x = [0.0_f64, 1.0, 2.0, 3.0];
    let (mut tt, mut cc, mut w) = ([0.0; 8], [0.0; 4], [0.0; 44]);
    assert!(matches!(
        bspline_interpolate(&x, &y, 8, &mut tt, &mut cc, &mut w),
        Err(Error::InvalidInput { name: "k", .. })
    ));
    assert!(matches!(
        bspline_interpolate_end(&x, &y, 2, BsplineEnd::Natural, &mut tt, &mut cc, &mut w),
        Err(Error::InvalidInput { name: "end", .. })
    ));
    assert!(matches!(
        bspline_interpolate(&x, &y, 3, &mut tt[..7], &mut cc, &mut w),
        Err(Error::LengthMismatch { name: "t", .. })
    ));
    assert!(matches!(
        bspline_interpolate(&x, &y, 3, &mut tt, &mut cc[..3], &mut w),
        Err(Error::LengthMismatch { name: "c", .. })
    ));
    assert!(matches!(
        bspline_interpolate(&x, &y, 3, &mut tt, &mut cc, &mut w[..43]),
        Err(Error::BufferTooShort { name: "work", .. })
    ));
    assert!(matches!(
        bspline_interpolate(&[0.0, 2.0, 1.0, 3.0], &y, 3, &mut tt, &mut cc, &mut w),
        Err(Error::NotIncreasing { name: "x", .. })
    ));
    assert!(matches!(
        bspline_interpolate(&x[..3], &y[..3], 3, &mut tt, &mut cc, &mut w),
        Err(Error::TooFewPoints { name: "x", .. })
    ));
    // clamped: wrong number of end values
    let end = BsplineEnd::Clamped {
        left: &[],
        right: &[],
    };
    let (mut t5, mut c5, mut w5) = ([0.0; 9], [0.0; 5], [0.0; 55]);
    assert!(matches!(
        bspline_interpolate_end(&x[..3], &y[..3], 3, end, &mut t5, &mut c5, &mut w5),
        Err(Error::LengthMismatch { name: "left", .. })
    ));
    // least squares: fewer points than coefficients
    let tl = [0.0, 0.0, 1.0, 2.0, 2.0];
    let (mut cl, mut wl) = ([0.0; 3], [0.0; 24]);
    assert!(matches!(
        bspline_least_squares(&tl, &[0.0, 2.0], &[0.0, 1.0], 1, &mut cl, &mut wl),
        Err(Error::TooFewPoints { name: "x", .. })
    ));
}
