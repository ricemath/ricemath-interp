//! Equation checks for the spline derivations and their bibliography entries.
mod common;

#[test]
fn given_spline_register_when_read_then_derivations_are_complete() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    // The published crate omits the repository bibliography.
    if !root
        .join("docs/bibliography/functions.d/_frame.toml")
        .exists()
    {
        return;
    }
    // The register is a joined file: it is read at run time, not from a file that may be absent.
    let shown = std::process::Command::new("python3")
        .args([
            "-I",
            "tools/parts.py",
            "--show",
            "docs/bibliography/functions.toml",
        ])
        .current_dir(root)
        .output()
        .unwrap();
    assert!(shown.status.success(), "tools/parts.py --show failed");
    let register = String::from_utf8(shown.stdout).unwrap();
    for (module, names) in [
        (
            "bspline",
            &[
                "bspline_basis",
                "bspline_value",
                "bspline_basis_derivs",
                "bspline_derivative",
                "bspline_integral",
                "bspline_insert_knot",
                "bspline_interpolate_knots",
                "bspline_interpolate",
                "bspline_interpolate_end",
                "bspline_least_squares",
            ][..],
        ),
        ("periodic", &["periodic_spline_slopes"][..]),
        ("bicubic", &["bicubic", "bicubic_slopes"][..]),
        ("ndgrid", &["tricubic", "tricubic_slopes"][..]),
    ] {
        let method =
            std::fs::read_to_string(root.join(format!("docs/methods/{module}.md"))).unwrap();
        for name in names {
            let entry = register
                .split(&format!("[\"{name}\"]"))
                .nth(1)
                .unwrap()
                .split("\n[")
                .next()
                .unwrap();
            assert!(entry.contains("kind = \"derived\""), "{name}");
            let section = method
                .split(&format!("## {name}\n"))
                .nth(1)
                .unwrap()
                .split("\n## ")
                .next()
                .unwrap();
            assert!(section.contains("Derivation:"), "{name}");
        }
    }
}

use ricemath_interp::bspline::{
    BsplineEnd, bspline_basis, bspline_basis_derivs, bspline_derivative, bspline_insert_knot,
    bspline_integral, bspline_interpolate, bspline_interpolate_end, bspline_interpolate_knots,
    bspline_least_squares, bspline_value, bspline_work_len,
};
use ricemath_interp::ndgrid::{Outside, tricubic, tricubic_slopes};
use ricemath_interp::{Extrapolate, bicubic, bicubic_slopes, periodic_spline_slopes};

fn close(got: f64, want: f64, tolerance: f64) {
    assert!(
        (got - want).abs() <= tolerance * (1.0 + want.abs()),
        "{got} != {want}"
    );
}

// Direct defining recurrence, independent of the local triangular algorithm.
fn basis(t: &[f64], j: usize, p: usize, x: f64) -> f64 {
    if p == 0 {
        return if t[j] <= x && x < t[j + 1] { 1.0 } else { 0.0 };
    }
    let term = |numerator: f64, denominator: f64, index| {
        if denominator == 0.0 {
            0.0
        } else {
            numerator / denominator * basis(t, index, p - 1, x)
        }
    };
    term(x - t[j], t[j + p] - t[j], j) + term(t[j + p + 1] - x, t[j + p + 1] - t[j + 1], j + 1)
}

#[test]
fn given_repeated_knots_when_evaluated_then_recurrence_and_calculus_hold() {
    for k in 0..=7 {
        let mut t = vec![0.0; k + 1];
        t.extend([0.3, 0.3, 0.7]);
        t.extend(vec![1.0; k + 1]);
        let c: Vec<f64> = (0..t.len() - k - 1)
            .map(|j| {
                let v = f64::from(u32::try_from(j).unwrap());
                v * v / (1.0 + v)
            })
            .collect();
        let x = 0.52;
        let mut out = vec![0.0; 2 * (k + 1)];
        let span = bspline_basis(&t, k, x, &mut out).unwrap();
        for (m, &value) in out.iter().take(k + 1).enumerate() {
            close(value, basis(&t, span - k + m, k, x), 1e-13);
        }
        let expected: f64 = c
            .iter()
            .enumerate()
            .map(|(j, v)| v * basis(&t, j, k, x))
            .sum();
        close(bspline_value(&t, &c, k, x).unwrap(), expected, 1e-13);
        let step = 1e-5;
        let finite_difference = (bspline_value(&t, &c, k, x + step).unwrap()
            - bspline_value(&t, &c, k, x - step).unwrap())
            / (2.0 * step);
        let derivative = bspline_derivative(&t, &c, k, x, 1, Extrapolate::Error).unwrap();
        close(derivative, finite_difference, 2e-8);
        if k > 0 {
            bspline_basis_derivs(&t, k, x, 1, &mut out).unwrap();
            for m in 0..=k {
                let j = span - k + m;
                close(
                    out[k + 1 + m],
                    (basis(&t, j, k, x + step) - basis(&t, j, k, x - step)) / (2.0 * step),
                    2e-8,
                );
            }
        }
        let integral_difference = (bspline_integral(&t, &c, k, 0.1, x + step).unwrap()
            - bspline_integral(&t, &c, k, 0.1, x - step).unwrap())
            / (2.0 * step);
        close(integral_difference, expected, 2e-8);
        close(
            bspline_integral(&t, &c, k, 0.1, 0.9).unwrap(),
            -bspline_integral(&t, &c, k, 0.9, 0.1).unwrap(),
            1e-13,
        );
        let (mut nt, mut nc) = (vec![0.0; t.len() + 1], vec![0.0; c.len() + 1]);
        bspline_insert_knot(&t, &c, k, x, &mut nt, &mut nc).unwrap();
        for q in [0.0, 0.2, 0.3, x, 0.8, 1.0] {
            close(
                bspline_value(&nt, &nc, k, q).unwrap(),
                bspline_value(&t, &c, k, q).unwrap(),
                1e-12,
            );
        }
    }
}

#[test]
fn given_fitting_conditions_when_solved_then_interpolation_and_normal_equations_hold() {
    let x = [0.0, 0.2, 0.8, 1.4, 2.0];
    let y = [1.0, -0.5, 0.7, 1.8, 0.3];
    let (mut t, mut c, mut work) = ([0.0; 9], [0.0; 5], [0.0; 55]);
    bspline_interpolate(&x, &y, 3, &mut t, &mut c, &mut work).unwrap();
    assert_eq!(&t[4..5], &x[2..3]); // Cubic not-a-knot omits x[1] and x[3].
    let mut explicit = [0.0; 5];
    bspline_interpolate_knots(&t, &x, &y, 3, &mut explicit, &mut work).unwrap();
    for (&q, &v) in x.iter().zip(&y) {
        close(bspline_value(&t, &c, 3, q).unwrap(), v, 1e-12);
        close(bspline_value(&t, &explicit, 3, q).unwrap(), v, 1e-12);
    }
    for end in [
        BsplineEnd::Natural,
        BsplineEnd::Clamped {
            left: &[0.4],
            right: &[-0.2],
        },
    ] {
        let (mut knots, mut coef) = ([0.0; 11], [0.0; 7]);
        let mut scratch = vec![0.0; bspline_work_len(7, 3)];
        bspline_interpolate_end(&x, &y, 3, end, &mut knots, &mut coef, &mut scratch).unwrap();
        for (&q, &v) in x.iter().zip(&y) {
            close(bspline_value(&knots, &coef, 3, q).unwrap(), v, 1e-12);
        }
        let (order, left, right) = match end {
            BsplineEnd::Natural => (2, 0.0, 0.0),
            _ => (1, 0.4, -0.2),
        };
        for (q, v) in [(x[0], left), (x[4], right)] {
            close(
                bspline_derivative(&knots, &coef, 3, q, order, Extrapolate::Error).unwrap(),
                v,
                1e-11,
            );
        }
    }
    let knots = [0.0, 0.0, 0.0, 1.0, 1.0, 1.0];
    let sites = [0.0, 0.2, 0.2, 0.6, 0.8, 1.0];
    let values = [1.0, 0.4, 0.6, -0.2, 0.7, 1.5];
    let mut coef = [0.0; 3];
    bspline_least_squares(&knots, &sites, &values, 2, &mut coef, &mut [0.0; 24]).unwrap();
    for j in 0..3 {
        let residual: f64 = sites
            .iter()
            .zip(values)
            .map(|(&q, v)| {
                let b = match j {
                    0 => (1.0 - q) * (1.0 - q),
                    1 => 2.0 * q * (1.0 - q),
                    _ => q * q,
                };
                b * (bspline_value(&knots, &coef, 2, q).unwrap() - v)
            })
            .sum();
        close(residual, 0.0, 1e-12);
    }
}

#[test]
fn given_periodic_data_when_slopes_solved_then_every_cyclic_row_holds() {
    for (x, y) in [
        (&[0.0, 0.3, 1.7][..], &[0.4, 1.2, 0.4][..]),
        (&[0.0, 0.3, 0.9, 1.7][..], &[0.4, 1.2, -0.7, 0.4][..]),
        (
            &[0.0, 0.3, 0.9, 1.7, 2.8][..],
            &[0.4, 1.2, -0.7, 0.8, 0.4][..],
        ),
    ] {
        let mut d = vec![0.0; x.len()];
        periodic_spline_slopes(x, y, &mut vec![0.0; 2 * x.len()], &mut d).unwrap();
        let m = x.len() - 1;
        close(d[m], d[0], 0.0);
        for i in 0..m {
            let l = (i + m - 1) % m;
            let (hl, h) = (x[l + 1] - x[l], x[i + 1] - x[i]);
            let (sl, s) = ((y[l + 1] - y[l]) / hl, (y[i + 1] - y[i]) / h);
            close(
                d[l] / hl + 2.0 * (1.0 / hl + 1.0 / h) * d[i] + d[(i + 1) % m] / h,
                3.0 * (sl / hl + s / h),
                1e-12,
            );
        }
    }
}

#[test]
fn given_tensor_polynomial_when_folded_then_value_and_partials_match() {
    let x = [-0.5_f64, 0.2, 1.1, 2.0];
    let y = [-1.0_f64, 0.1, 0.8, 1.5];
    let w = [-0.7_f64, 0.0, 0.6, 1.8];
    let f = |q: f64| 1.0 + q * q * q;
    let g = |q: f64| 2.0 - q * q;
    let h = |q: f64| 0.5 + q * q * q;
    let mut z2 = Vec::new();
    let mut z3 = Vec::new();
    for &a in &x {
        for &b in &y {
            z2.push(f(a) * g(b));
            for &c in &w {
                z3.push(f(a) * g(b) * h(c));
            }
        }
    }
    let (mut s2, mut s3) = (vec![0.0; 3 * z2.len()], vec![0.0; 7 * z3.len()]);
    bicubic_slopes(&x, &y, &z2, &mut [0.0; 12], &mut s2).unwrap();
    tricubic_slopes(&x, &y, &w, &z3, &mut [0.0; 12], &mut s3).unwrap();
    for a in [x[0], x[1] - 1e-8, x[1], x[1] + 1e-8, 0.5, x[3]] {
        let (b, c) = (0.4, 0.2);
        let two = bicubic(&x, &y, &z2, &s2, [a, b], Extrapolate::Error).unwrap();
        let want = [f(a) * g(b), 3.0 * a * a * g(b), f(a) * (-2.0 * b)];
        for (got, expected) in two.iter().zip(want) {
            close(*got, expected, 1e-12);
        }
        let three = tricubic(&x, &y, &w, &z3, &s3, [a, b, c], Outside::Error).unwrap();
        let want = [
            f(a) * g(b) * h(c),
            3.0 * a * a * g(b) * h(c),
            f(a) * (-2.0 * b) * h(c),
            f(a) * g(b) * 3.0 * c * c,
        ];
        for (got, expected) in three.iter().zip(want) {
            close(*got, expected, 1e-12);
        }
    }
}

// ---- Part 2: rational, AAA, monotone slopes, smoothing and radial functions ----

/// Solves a small dense system by Gaussian elimination with row pivoting (test helper).
fn solve_dense(mut a: Vec<Vec<f64>>, mut b: Vec<f64>) -> Vec<f64> {
    let n = b.len();
    for c in 0..n {
        let p = (c..n)
            .max_by(|&i, &j| a[i][c].abs().total_cmp(&a[j][c].abs()))
            .unwrap();
        a.swap(c, p);
        b.swap(c, p);
        for r in c + 1..n {
            let f = a[r][c] / a[c][c];
            for k in c..n {
                a[r][k] -= f * a[c][k];
            }
            b[r] -= f * b[c];
        }
    }
    let mut x = vec![0.0; n];
    for r in (0..n).rev() {
        let s: f64 = (r + 1..n).map(|k| a[r][k] * x[k]).sum();
        x[r] = (b[r] - s) / a[r][r];
    }
    x
}

#[test]
fn given_degree_one_nodes_when_weights_and_rational_evaluated_then_derivation_holds() {
    use ricemath_interp::rational::{
        barycentric_rational_derivative, barycentric_rational_eval, floater_hormann,
        floater_hormann_weights,
    };
    let x = [0.0, 1.0, 2.0, 4.0];
    let mut w = [0.0; 4];
    floater_hormann_weights(&x, 1, &mut w).unwrap();
    // The derivation gives w = (-1, 2, -1.5, 0.5) up to one common factor.
    for (g, e) in w.iter().zip([-1.0, 2.0, -1.5, 0.5]) {
        close(g / w[0], e / -1.0, 1e-13);
    }
    // Degree 1 reproduces a line: r(t) = 2 t + 1.
    let y: Vec<f64> = x.iter().map(|v| 2.0 * v + 1.0).collect();
    let e = Extrapolate::Error;
    close(
        barycentric_rational_eval(&x, &y, &w, 3.0, e).unwrap(),
        7.0,
        1e-12,
    );
    close(
        floater_hormann(&x, &y, 1, &mut [0.0; 4], 3.0, e).unwrap(),
        7.0,
        1e-12,
    );
    close(
        barycentric_rational_eval(&x, &y, &w, 2.0, e).unwrap(),
        5.0,
        0.0,
    );
    // The derivative of a line is 2, away from a node and at a node.
    close(
        barycentric_rational_derivative(&x, &y, &w, 3.0, e).unwrap(),
        2.0,
        1e-11,
    );
    close(
        barycentric_rational_derivative(&x, &y, &w, 1.0, e).unwrap(),
        2.0,
        1e-11,
    );
    // Non-polynomial data: the derivative equals a central difference of the value.
    let v = [0.3, -1.0, 2.0, 0.5];
    let r = |t: f64| barycentric_rational_eval(&x, &v, &w, t, e).unwrap();
    let h = 1e-5;
    for t in [0.5, 1.0, 3.0] {
        let fd = (r(t + h) - r(t - h)) / (2.0 * h);
        close(
            barycentric_rational_derivative(&x, &v, &w, t, e).unwrap(),
            fd,
            1e-6,
        );
    }
}

#[test]
fn given_samples_when_aaa_fitted_then_linearised_error_equals_loewner_product() {
    use ricemath_interp::aaa::{aaa_eval, aaa_fit, aaa_work_len};
    let z: Vec<f64> = (0..25).map(|i| -1.0 + f64::from(i) / 12.0).collect();
    let f: Vec<f64> = z.iter().map(|v| v * v / (1.0 + v * v) + 0.5 * v).collect();
    let mut out = [0.0; 18];
    let mut work = vec![0.0; aaa_work_len(25, 6)];
    let m = aaa_fit(&z, &f, 1e-10, 6, &mut out, &mut work).unwrap();
    let (zs, fs, ws) = (&out[..m], &out[m..2 * m], &out[2 * m..3 * m]);
    for j in 0..m {
        assert_eq!(aaa_eval(&out[..3 * m], zs[j]).unwrap(), fs[j]);
    }
    let norm: f64 = ws.iter().map(|v| v * v).sum::<f64>().sqrt();
    close(norm, 1.0, 1e-10);
    let mut used = 0;
    for (&x, &fx) in z.iter().zip(&f) {
        if zs.contains(&x) {
            continue;
        }
        used += 1;
        // (A w)_i = sum_j w_j (f_i - f_j)/(x_i - z_j) = D(x_i) (f_i - r(x_i)).
        let aw: f64 = (0..m).map(|j| ws[j] * (fx - fs[j]) / (x - zs[j])).sum();
        let den: f64 = (0..m).map(|j| ws[j] / (x - zs[j])).sum();
        let r = aaa_eval(&out[..3 * m], x).unwrap();
        close(aw, den * (fx - r), 1e-12);
    }
    assert!(used > 0);
}

#[test]
fn given_monotone_data_when_pchip_slopes_taken_then_bound_and_bernstein_criterion_hold() {
    use ricemath_interp::{makima_slopes, pchip_slopes};
    let x = [0.0, 1.0, 3.0];
    let mut d = [0.0; 3];
    pchip_slopes(&x, &[0.0, 1.0, 2.0], &mut d).unwrap();
    // h = (1, 2), m = (1, 0.5): w1 = 5, w2 = 4, d_1 = 9/(5/1 + 4/0.5) = 9/13.
    close(d[1], 9.0 / 13.0, 1e-14);
    let x = [0.0, 0.5, 1.7, 2.0, 3.5, 4.0, 6.0];
    let y = [0.0, 1.0, 1.2, 5.0, 5.1, 9.0, 9.5];
    let mut d = [0.0; 7];
    pchip_slopes(&x, &y, &mut d).unwrap();
    let m: Vec<f64> = (0..6)
        .map(|k| (y[k + 1] - y[k]) / (x[k + 1] - x[k]))
        .collect();
    for k in 1..6 {
        assert!(d[k] >= 0.0 && d[k] <= 3.0 * m[k - 1].min(m[k]) + 1e-12);
    }
    // Interior intervals 1..=4: the derivative quadratic has the Bernstein coefficients
    // d0, 3 m - d0 - d1, d1 and is not negative.
    for k in 1..5 {
        let (b0, b1, b2) = (d[k], 3.0 * m[k] - d[k] - d[k + 1], d[k + 1]);
        for i in 0..=100 {
            let s = f64::from(i) / 100.0;
            let dv = b0 * (1.0 - s) * (1.0 - s) + b1 * 2.0 * s * (1.0 - s) + b2 * s * s;
            assert!(dv >= -1e-12, "interval {k} s {s}");
        }
    }
    // makima: window (1, 2, 1, 0.5) gives w1 = 1.25, w2 = 2.5 and d = (1.25 * 2 + 2.5 * 1)/3.75.
    let mut e = [0.0; 6];
    makima_slopes(
        &[0.0, 1.0, 2.0, 3.0, 4.0, 5.0],
        &[0.0, 1.0, 3.0, 4.0, 4.5, 7.0],
        &mut e,
    )
    .unwrap();
    close(e[2], 4.0 / 3.0, 1e-14);
    // Linear data and flat data.
    makima_slopes(
        &[0.0, 1.0, 2.5, 3.0, 4.0],
        &[1.0, 3.0, 6.0, 7.0, 9.0],
        &mut [0.0; 5],
    )
    .unwrap();
    let mut g = [9.0; 5];
    makima_slopes(
        &[0.0, 1.0, 2.5, 3.0, 4.0],
        &[1.0, 3.0, 6.0, 7.0, 9.0],
        &mut g,
    )
    .unwrap();
    for v in g {
        close(v, 2.0, 1e-13);
    }
    makima_slopes(&[0.0, 1.0, 2.0, 3.0, 4.0], &[2.0; 5], &mut g).unwrap();
    assert_eq!(g, [0.0; 5]);
}

#[test]
fn given_smoothing_fit_when_checked_then_stationarity_error_and_trace_formulas_hold() {
    use ricemath_interp::smoothing::{
        smoothing_spline_gcv, smoothing_spline_lambda, smoothing_spline_sse,
        smoothing_spline_work_len,
    };
    let x = [0.0, 0.7, 1.1, 2.0, 2.4, 3.5];
    let y = [1.0, 0.2, 0.9, -0.4, 0.5, 0.1];
    let w = [1.0, 2.0, 0.5, 1.5, 1.0, 3.0];
    let (n, lambda) = (6_usize, 0.3);
    let nf = 6.0_f64;
    let (mut g, mut s, mut work) = ([0.0; 6], [0.0; 6], vec![0.0; smoothing_spline_work_len(n)]);
    let fit = smoothing_spline_lambda(&x, &y, Some(&w), lambda, &mut g, &mut s, &mut work).unwrap();
    // Q (n x (n-2)) and R ((n-2) x (n-2)) of the derivation.
    let h: Vec<f64> = (0..n - 1).map(|i| x[i + 1] - x[i]).collect();
    let q = |r: usize, c: usize| -> f64 {
        let i = c + 1;
        if r + 1 == i {
            1.0 / h[i - 1]
        } else if r == i {
            -1.0 / h[i - 1] - 1.0 / h[i]
        } else if r == i + 1 {
            1.0 / h[i]
        } else {
            0.0
        }
    };
    let m = n - 2;
    let mut r = vec![vec![0.0; m]; m];
    for i in 0..m {
        r[i][i] = (h[i] + h[i + 1]) / 3.0;
        if i + 1 < m {
            r[i][i + 1] = h[i + 1] / 6.0;
            r[i + 1][i] = h[i + 1] / 6.0;
        }
    }
    let qtg: Vec<f64> = (0..m)
        .map(|c| (0..n).map(|k| q(k, c) * g[k]).sum())
        .collect();
    let gamma = solve_dense(r.clone(), qtg);
    // W (g - y) + lambda Q gamma = 0 for every node.
    for k in 0..n {
        let qg: f64 = (0..m).map(|c| q(k, c) * gamma[c]).sum();
        close(w[k] * (g[k] - y[k]) + lambda * qg, 0.0, 1e-10);
    }
    // sse = sum w (y - g)^2 and the normal equations (R + lambda Q^T W^-1 Q) gamma = Q^T y.
    let sse: f64 = (0..n).map(|k| w[k] * (y[k] - g[k]).powi(2)).sum();
    close(fit.sse(), sse, 1e-12);
    let mut mm = r;
    for (a, row) in mm.iter_mut().enumerate() {
        for (b, v) in row.iter_mut().enumerate() {
            *v += lambda * (0..n).map(|k| q(k, a) * q(k, b) / w[k]).sum::<f64>();
        }
    }
    for (a, row) in mm.iter().enumerate() {
        let lhs: f64 = row.iter().zip(&gamma).map(|(p, g)| p * g).sum();
        let rhs: f64 = (0..n).map(|k| q(k, a) * y[k]).sum();
        close(lhs, rhs, 1e-10);
    }
    // n - edf = lambda trace(M^-1 Q^T W^-1 Q).
    let mut tr = 0.0;
    for b in 0..m {
        let col: Vec<f64> = (0..m)
            .map(|a| (0..n).map(|k| q(k, a) * q(k, b) / w[k]).sum())
            .collect();
        tr += solve_dense(mm.clone(), col)[b];
    }
    close(nf - fit.edf(), lambda * tr, 1e-10);
    // The error target is reached, and the GCV score of the chosen fit is not above the score at 3 lambda.
    let target = 0.5 * sse;
    let t = smoothing_spline_sse(&x, &y, Some(&w), target, &mut g, &mut s, &mut work).unwrap();
    close(t.sse(), target, 1e-9);
    let b = smoothing_spline_gcv(&x, &y, Some(&w), &mut g, &mut s, &mut work).unwrap();
    let score =
        |f: &ricemath_interp::smoothing::SmoothingFit<f64>| nf * f.sse() / (nf - f.edf()).powi(2);
    let other = smoothing_spline_lambda(
        &x,
        &y,
        Some(&w),
        3.0 * b.lambda(),
        &mut g,
        &mut s,
        &mut work,
    )
    .unwrap();
    assert!(score(&b) <= score(&other) * (1.0 + 1e-9));
}

#[test]
fn given_cubic_kernel_when_rbf_fitted_then_conditions_of_the_system_hold() {
    use ricemath_interp::scattered::{Kernel, rbf_coef_len, rbf_fit, rbf_work_len};
    let pts: [f64; 10] = [0.0, 0.0, 1.0, 0.1, 0.3, 1.2, 1.5, 1.4, 0.8, 0.6];
    let y = [1.0, -0.5, 0.25, 2.0, 0.7];
    let (n, dim) = (5, 2);
    let mut work = vec![0.0; rbf_work_len(Kernel::Cubic, dim, n)];
    let mut coef = vec![0.0; rbf_coef_len(Kernel::Cubic, dim, n)];
    rbf_fit(Kernel::Cubic, dim, &pts, &y, 1.0, 0.0, &mut work, &mut coef).unwrap();
    let (c, b) = coef.split_at(n);
    let dist = |i: usize, j: usize| {
        ((pts[2 * i] - pts[2 * j]).powi(2) + (pts[2 * i + 1] - pts[2 * j + 1]).powi(2)).sqrt()
    };
    // s(x_j) = y_j with the tail 1, x, y; and the side conditions P^T c = 0.
    for j in 0..n {
        let s: f64 = (0..n).map(|i| c[i] * dist(i, j).powi(3)).sum::<f64>()
            + b[0]
            + b[1] * pts[2 * j]
            + b[2] * pts[2 * j + 1];
        close(s, y[j], 1e-10);
    }
    close(c.iter().sum::<f64>(), 0.0, 1e-10);
    close((0..n).map(|i| c[i] * pts[2 * i]).sum::<f64>(), 0.0, 1e-10);
    close(
        (0..n).map(|i| c[i] * pts[2 * i + 1]).sum::<f64>(),
        0.0,
        1e-10,
    );
    // The null-space argument: c^T A c > 0 for the solved c (it is not zero here).
    let cac: f64 = (0..n)
        .map(|i| {
            (0..n)
                .map(|j| c[i] * c[j] * dist(i, j).powi(3))
                .sum::<f64>()
        })
        .sum();
    assert!(cac != 0.0);
}
