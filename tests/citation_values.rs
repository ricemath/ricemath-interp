//! Equation checks for the spline derivations and their bibliography entries.
mod common;

#[test]
fn given_spline_register_when_read_then_derivations_are_complete() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let path = root.join("docs/bibliography/functions.toml");
    // The published crate omits the repository bibliography.
    if !path.exists() {
        return;
    }
    let register = std::fs::read_to_string(path).unwrap();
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
