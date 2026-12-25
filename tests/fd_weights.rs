//! Tests of the finite-difference weights against `tests/fd_weights_data/fd_weights.tsv` (route O,
//! exact fractions, moment equations), against known stencils, polynomials and the error rules.

use ricemath_interp::Error;
use ricemath_interp::fd_weights::{
    StencilKind, derivative_at, derivative_at_u, derivative_sampled, derivative_sampled_u,
    fd_stencil_uniform, fd_weights, fd_weights_all_orders, noise_gain,
};

struct Case {
    x0: f64,
    nodes: Vec<f64>,
    m: usize,
    c: Vec<f64>,
}

fn list(s: &str) -> Vec<f64> {
    s.split(';').map(|v| v.parse().unwrap()).collect()
}

fn cases() -> Vec<Case> {
    let path = format!(
        "{}/tests/fd_weights_data/fd_weights.tsv",
        env!("CARGO_MANIFEST_DIR")
    );
    std::fs::read_to_string(path)
        .unwrap()
        .lines()
        .filter(|l| !l.starts_with('#'))
        .map(|l| {
            let f: Vec<&str> = l.split('\t').collect();
            Case {
                x0: f[1].parse().unwrap(),
                nodes: list(f[2]),
                m: f[3].parse().unwrap(),
                c: list(f[4]),
            }
        })
        .collect()
}

fn weights(x0: f64, nodes: &[f64], m: usize) -> Vec<f64> {
    let mut out = vec![0.0; nodes.len()];
    let mut work = vec![0.0; nodes.len()];
    fd_weights(x0, nodes, m, &mut out, &mut work).unwrap();
    out
}

fn max_abs(v: &[f64]) -> f64 {
    v.iter().fold(0.0, |a, b| f64::max(a, b.abs()))
}

#[test]
fn given_100_exact_cases_when_weights_computed_then_within_1e12_of_largest_weight() {
    let all = cases();
    assert_eq!(all.len(), 100);
    for (i, c) in all.iter().enumerate() {
        let got = weights(c.x0, &c.nodes, c.m);
        let scale = max_abs(&c.c);
        for (g, w) in got.iter().zip(&c.c) {
            assert!((g - w).abs() <= 1e-12 * scale, "case {i}: {g} vs {w}");
        }
    }
}

#[test]
fn given_standard_stencils_when_computed_then_textbook_numbers() {
    let t = 1e-15;
    let cases: [(usize, usize, StencilKind, &[f64]); 5] = [
        (1, 2, StencilKind::Central, &[-0.5, 0.0, 0.5]),
        (2, 2, StencilKind::Central, &[1.0, -2.0, 1.0]),
        (
            1,
            4,
            StencilKind::Central,
            &[1.0 / 12.0, -2.0 / 3.0, 0.0, 2.0 / 3.0, -1.0 / 12.0],
        ),
        (
            2,
            4,
            StencilKind::Central,
            &[-1.0 / 12.0, 4.0 / 3.0, -2.5, 4.0 / 3.0, -1.0 / 12.0],
        ),
        (1, 2, StencilKind::Forward, &[-1.5, 2.0, -0.5]),
    ];
    for (m, a, kind, want) in cases {
        let mut out = [0.0_f64; 8];
        let count = fd_stencil_uniform(m, a, kind, &mut out).unwrap();
        assert_eq!(count, want.len(), "{m} {a} {kind:?}");
        for (g, w) in out.iter().zip(want) {
            assert!((g - w).abs() <= t, "{m} {a} {kind:?}: {g} vs {w}");
        }
    }
}

#[test]
fn given_stencil_kinds_when_counted_then_rule_of_the_docs_and_backward_mirrors_forward() {
    let mut f = [0.0_f64; 12];
    let mut b = [0.0_f64; 12];
    assert_eq!(
        fd_stencil_uniform(1, 3, StencilKind::Forward, &mut f),
        Ok(4)
    );
    assert_eq!(
        fd_stencil_uniform(1, 3, StencilKind::Backward, &mut b),
        Ok(4)
    );
    for k in 0..4 {
        assert!(
            (f[k] + b[3 - k]).abs() < 1e-14,
            "first derivative changes sign"
        );
    }
    assert_eq!(
        fd_stencil_uniform(2, 3, StencilKind::Central, &mut f),
        Ok(5)
    );
    assert_eq!(
        fd_stencil_uniform(3, 2, StencilKind::Central, &mut f),
        Ok(5)
    );
    assert_eq!(
        fd_stencil_uniform(3, 3, StencilKind::Forward, &mut f),
        Ok(6)
    );
}

#[test]
fn given_polynomial_of_degree_n_minus_1_when_differentiated_then_exact_within_1e10() {
    for (i, c) in cases().iter().enumerate() {
        let n = u32::try_from(c.nodes.len()).unwrap();
        let m = u32::try_from(c.m).unwrap();
        let w = weights(c.x0, &c.nodes, c.m);
        // p(x) = sum_k (x - x0)^k / (k + 1): its m-th derivative at x0 is m! / (m + 1).
        let mut total = 0.0;
        let mut scale: f64 = 1.0;
        for (wj, xj) in w.iter().zip(&c.nodes) {
            let p: f64 = (0..n)
                .map(|k| (xj - c.x0).powi(i32::try_from(k).unwrap()) / f64::from(k + 1))
                .sum();
            total += wj * p;
            scale = scale.max((wj * p).abs());
        }
        let want = (1..=m).map(f64::from).product::<f64>() / f64::from(m + 1);
        assert!(
            (total - want).abs() <= 1e-10 * scale.max(want),
            "case {i}: {total} vs {want}"
        );
    }
}

#[test]
fn given_cubic_on_uneven_grid_when_sampled_with_4_points_then_exact_at_every_sample() {
    let x = [0.0_f64, 0.3, 0.9, 1.1, 2.0, 2.25, 3.5];
    let y: Vec<f64> = x.iter().map(|v| v * v * v).collect();
    let mut d = [0.0; 7];
    derivative_sampled(&x, &y, 1, 4, &mut d).unwrap();
    for (g, v) in d.iter().zip(&x) {
        assert!((g - 3.0 * v * v).abs() <= 1e-10, "{g} vs {}", 3.0 * v * v);
    }
    derivative_sampled(&x, &y, 2, 4, &mut d).unwrap();
    for (g, v) in d.iter().zip(&x) {
        assert!((g - 6.0 * v).abs() <= 1e-10);
    }
    // Between samples, the window of 4 points is exact too.
    let q = derivative_at(&x, &y, 1.5, 1, 4).unwrap();
    assert!((q - 3.0 * 1.5 * 1.5).abs() <= 1e-10);
}

#[test]
fn given_all_orders_when_computed_then_rows_equal_single_orders_and_order_0_sums_to_1() {
    let nodes = [-1.0_f64, 0.25, 0.5, 2.0];
    let x0 = 0.75;
    let mut table = [0.0; 16];
    fd_weights_all_orders(x0, &nodes, 3, &mut table).unwrap();
    for m in 0..4 {
        let single = weights(x0, &nodes, m);
        assert_eq!(&table[m * 4..m * 4 + 4], single.as_slice(), "order {m}");
    }
    let s: f64 = table[..4].iter().sum();
    assert!((s - 1.0).abs() < 1e-14);
}

#[test]
fn given_samples_with_uncertainty_when_derived_then_root_sum_of_squares_of_weights() {
    let x = [0.0_f64, 0.5, 1.5, 2.0, 3.5];
    let y = [1.0, 0.5, 4.0, 3.0, 9.0];
    let u = [0.1, 0.2, 0.3, 0.4, 0.5];
    let (mut d, mut du) = ([0.0; 5], [0.0; 5]);
    derivative_sampled_u(&x, &y, &u, 1, 3, &mut d, &mut du).unwrap();
    let mut plain = [0.0; 5];
    derivative_sampled(&x, &y, 1, 3, &mut plain).unwrap();
    assert_eq!(d, plain);
    // The window of sample 2 is samples 1..4.
    let w = weights(x[2], &x[1..4], 1);
    let want: f64 = w
        .iter()
        .zip(&u[1..4])
        .map(|(c, s)| (c * s).powi(2))
        .sum::<f64>()
        .sqrt();
    assert!((du[2] - want).abs() <= 1e-14);
    let (v, s) = derivative_at_u(&x, &y, &u, x[2], 1, 3).unwrap();
    assert!((v - d[2]).abs() <= 1e-13 && (s - du[2]).abs() <= 1e-13);
}

#[test]
fn given_noise_gain_when_spacing_halves_then_grows_by_2_to_the_order() {
    for m in 1..=3_i32 {
        let order = usize::try_from(m).unwrap();
        let nodes = |h: f64| (0..5).map(|k| h * f64::from(k)).collect::<Vec<_>>();
        let g1 = noise_gain(&weights(0.0, &nodes(1.0), order));
        let g2 = noise_gain(&weights(0.0, &nodes(0.5), order));
        assert!((g2 / g1 - 2.0_f64.powi(m)).abs() < 1e-10, "order {m}");
    }
    assert_eq!(noise_gain::<f64>(&[]), 0.0);
    assert_eq!(noise_gain(&[3.0_f64, -4.0]), 5.0);
}

#[test]
fn given_f32_when_computed_then_close_to_f64() {
    let mut c = [0.0_f32; 5];
    let count = fd_stencil_uniform(1, 4, StencilKind::Central, &mut c).unwrap();
    assert_eq!(count, 5);
    assert!((c[0] - 1.0 / 12.0).abs() < 1e-6 && (c[1] + 2.0 / 3.0).abs() < 1e-6);
    let x = [0.0_f32, 1.0, 2.5, 3.0];
    let y = [0.0_f32, 1.0, 6.25, 9.0];
    let mut d = [0.0_f32; 4];
    derivative_sampled(&x, &y, 1, 3, &mut d).unwrap();
    assert!((d[1] - 2.0).abs() < 1e-5);
}

#[test]
fn given_invalid_input_for_each_limited_argument_then_error() {
    let mut out = [0.0_f64; 3];
    let mut work = [0.0_f64; 3];
    let n3 = [0.0_f64, 1.0, 2.0];
    // equal nodes
    assert_eq!(
        fd_weights(0.0, &[0.0, 1.0, 1.0], 1, &mut out, &mut work),
        Err(Error::DuplicatePoints {
            first: 1,
            second: 2
        })
    );
    // derivative order at or above the number of nodes
    assert!(matches!(
        fd_weights(0.0, &n3, 3, &mut out, &mut work),
        Err(Error::InvalidInput {
            name: "derivative_order",
            ..
        })
    ));
    assert!(matches!(
        fd_weights_all_orders(0.0, &n3, 3, &mut [0.0; 12]),
        Err(Error::InvalidInput {
            name: "max_order",
            ..
        })
    ));
    // x0 and nodes not finite; no nodes; too many nodes
    assert!(matches!(
        fd_weights(f64::NAN, &n3, 1, &mut out, &mut work),
        Err(Error::InvalidInput { name: "x0", .. })
    ));
    assert!(matches!(
        fd_weights(0.0, &[0.0, f64::INFINITY, 2.0], 1, &mut out, &mut work),
        Err(Error::NotFinite {
            name: "nodes",
            index: 1
        })
    ));
    assert!(matches!(
        fd_weights(0.0, &[], 0, &mut [], &mut []),
        Err(Error::TooFewPoints { .. })
    ));
    let many: Vec<f64> = (0..33).map(f64::from).collect();
    assert!(matches!(
        fd_weights(0.0, &many, 1, &mut [0.0; 33], &mut [0.0; 33]),
        Err(Error::InvalidInput { name: "nodes", .. })
    ));
}

#[test]
fn given_wrong_slice_lengths_then_error() {
    let mut out = [0.0_f64; 3];
    let mut work = [0.0_f64; 3];
    let n3 = [0.0_f64, 1.0, 2.0];
    assert!(matches!(
        fd_weights(0.0, &n3, 1, &mut [0.0; 2], &mut work),
        Err(Error::LengthMismatch { name: "out", .. })
    ));
    assert!(matches!(
        fd_weights(0.0, &n3, 1, &mut out, &mut [0.0; 2]),
        Err(Error::BufferTooShort {
            name: "work",
            needed: 3,
            got: 2
        })
    ));
    // stencil arguments
    let mut s = [0.0_f64; 8];
    for (m, a) in [(0, 2), (1, 0), (1, 40)] {
        assert!(matches!(
            fd_stencil_uniform(m, a, StencilKind::Central, &mut s),
            Err(Error::InvalidInput { .. })
        ));
    }
    assert!(matches!(
        fd_stencil_uniform(1, 2, StencilKind::Central, &mut s[..2]),
        Err(Error::BufferTooShort {
            name: "out",
            needed: 3,
            got: 2
        })
    ));
}

#[test]
fn given_invalid_sampled_input_then_error() {
    let x = [0.0_f64, 1.0, 2.0, 3.0];
    let y = [0.0_f64, 1.0, 4.0, 9.0];
    let mut d = [0.0; 4];
    // x not strictly rising
    assert!(matches!(
        derivative_sampled(&[0.0, 1.0, 1.0, 3.0], &y, 1, 3, &mut d),
        Err(Error::NotIncreasing { name: "x", .. })
    ));
    // more points than samples
    assert!(matches!(
        derivative_sampled(&x, &y, 1, 5, &mut d),
        Err(Error::InvalidInput { name: "points", .. })
    ));
    // derivative order not below points
    assert!(matches!(
        derivative_sampled(&x, &y, 3, 3, &mut d),
        Err(Error::InvalidInput {
            name: "derivative_order",
            ..
        })
    ));
    // lengths
    assert!(matches!(
        derivative_sampled(&x, &y[..3], 1, 3, &mut d),
        Err(Error::LengthMismatch { name: "y", .. })
    ));
    assert!(matches!(
        derivative_sampled(&x, &y, 1, 3, &mut d[..3]),
        Err(Error::LengthMismatch { name: "out", .. })
    ));
}

#[test]
fn given_invalid_uncertainty_or_query_point_then_error() {
    let x = [0.0_f64, 1.0, 2.0, 3.0];
    let y = [0.0_f64, 1.0, 4.0, 9.0];
    let mut d = [0.0; 4];
    let mut du = [0.0; 4];
    assert!(matches!(
        derivative_sampled_u(&x, &y, &[0.1, -0.1, 0.1, 0.1], 1, 3, &mut d, &mut du),
        Err(Error::InvalidInput { name: "u_y", .. })
    ));
    assert!(matches!(
        derivative_sampled_u(&x, &y, &[0.1; 3], 1, 3, &mut d, &mut du),
        Err(Error::LengthMismatch { name: "u_y", .. })
    ));
    assert!(matches!(
        derivative_sampled_u(&x, &y, &[0.1; 4], 1, 3, &mut d, &mut du[..2]),
        Err(Error::LengthMismatch { name: "out_u", .. })
    ));
    // point outside the data or not finite
    assert_eq!(derivative_at(&x, &y, 3.5, 1, 3), Err(Error::OutsideGrid));
    assert_eq!(derivative_at(&x, &y, -0.5, 1, 3), Err(Error::OutsideGrid));
    assert!(matches!(
        derivative_at(&x, &y, f64::NAN, 1, 3),
        Err(Error::InvalidInput { name: "xq", .. })
    ));
}

#[test]
fn given_two_samples_when_differentiated_then_secant_slope_and_end_points_work() {
    let mut d = [0.0_f64; 2];
    derivative_sampled(&[1.0, 3.0], &[2.0, 6.0], 1, 2, &mut d).unwrap();
    assert_eq!(d, [2.0, 2.0]);
    assert_eq!(derivative_at(&[1.0, 3.0], &[2.0, 6.0], 3.0, 1, 2), Ok(2.0));
}
