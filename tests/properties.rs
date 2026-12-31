//! Property tests with a fixed seed: laws, symmetry and round trips. A failure gives the seed case.

use ricemath_interp::aaa::*;
use ricemath_interp::akima::*;
use ricemath_interp::batch::*;
use ricemath_interp::bicubic::*;
use ricemath_interp::bilinear::*;
use ricemath_interp::bspline::*;
use ricemath_interp::cubic::*;
use ricemath_interp::fd_weights::*;
use ricemath_interp::grid::*;
use ricemath_interp::linear::*;
use ricemath_interp::ndgrid::*;
use ricemath_interp::pchip::*;
use ricemath_interp::periodic::*;
use ricemath_interp::rational::*;
use ricemath_interp::scattered::*;
use ricemath_interp::smoothing::*;
use ricemath_interp::spline::*;
use ricemath_interp::uncertain::*;

const CASES: u32 = 2000;

/// The xorshift64 generator. Each test has its own fixed seed.
struct Random(u64);

impl Random {
    /// A number in `low..high`.
    fn number(&mut self, low: f64, high: f64) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        let top = u32::try_from(self.0 >> 32).unwrap();
        low + (high - low) * f64::from(top) / 4_294_967_296.0
    }
}

/// Runs a law with `N` random numbers in the given limits.
fn law<const N: usize>(seed: u64, limits: [(f64, f64); N], check: impl Fn([f64; N])) {
    let mut random = Random(seed);
    for _ in 0..CASES {
        check(limits.map(|(low, high)| random.number(low, high)));
    }
}

fn close(what: &str, got: f64, want: f64, tolerance: f64) {
    assert!(
        (got - want).abs() <= tolerance * want.abs().max(1.0),
        "{what}: {got:e}, not {want:e}"
    );
}

/// Six knots with the steps `0.4 .. 1.2` from the six numbers `r`.
fn knots(r: [f64; 6]) -> [f64; 6] {
    let mut x = [0.0; 6];
    let mut at = 0.0;
    for (v, step) in x.iter_mut().zip(r) {
        *v = at;
        at += step;
    }
    x
}

const STEPS: (f64, f64) = (0.4, 1.2);

#[test]
fn the_interval_holds_the_point() {
    law(11, [STEPS; 6].map(|s| s), |r| {
        let x = knots(r);
        let t = x[0] + (x[5] - x[0]) * r[0] / 1.2;
        let i = find_interval(&x, t);
        assert!(x[i] <= t && (t < x[i + 1] || i == 4), "interval {i} of {t}");
    });
}

#[test]
fn linear_interpolation_keeps_the_nodes_and_the_scale_law() {
    law(12, [STEPS, STEPS, STEPS, STEPS, STEPS, STEPS], |r| {
        let x = knots(r);
        let y = x.map(|v| (v * 1.7).sin() * 3.0);
        let line = Linear::new(&x, &y, Extrapolate::Error).unwrap();
        let scaled = y.map(|v| 2.5 * v);
        let line2 = Linear::new(&x, &scaled, Extrapolate::Error).unwrap();
        for k in 0..6 {
            close("node", line.value(x[k]).unwrap(), y[k], 1e-13);
        }
        let t = f64::midpoint(x[2], x[3]);
        close(
            "scale",
            line2.value(t).unwrap(),
            2.5 * line.value(t).unwrap(),
            1e-13,
        );
    });
}

#[test]
fn cubic_spline_reproduces_a_cubic_polynomial_and_adds_integrals() {
    law(13, [STEPS; 6], |r| {
        let x = knots(r);
        let p = |v: f64| 0.3 * v * v * v - 0.7 * v * v + 0.2 * v + 1.1;
        let y = x.map(p);
        let mut d = [0.0; 6];
        cubic_spline_slopes(&x, &y, EndCondition::NotAKnot, &mut [0.0; 64], &mut d).unwrap();
        let c = PiecewiseCubic::new(&x, &y, &d, Extrapolate::Error).unwrap();
        let t = f64::midpoint(x[1], x[2]);
        close("value", c.value(t).unwrap(), p(t), 1e-9);
        let (a, m, b) = (x[0], t, x[5]);
        close(
            "integral",
            c.integral(a, b).unwrap(),
            c.integral(a, m).unwrap() + c.integral(m, b).unwrap(),
            1e-12,
        );
    });
}

#[test]
fn pchip_keeps_the_order_of_the_data() {
    law(14, [STEPS; 6], |r| {
        let x = knots(r);
        let mut y = [0.0; 6];
        let mut at = 0.0;
        for (k, v) in y.iter_mut().enumerate() {
            at += r[k] * r[(k + 1) % 6];
            *v = at;
        }
        let mut d = [0.0; 6];
        pchip_slopes(&x, &y, &mut d).unwrap();
        let c = PiecewiseCubic::new(&x, &y, &d, Extrapolate::Error).unwrap();
        let mut last = f64::NEG_INFINITY;
        for k in 0..=50 {
            let t = (x[0] + (x[5] - x[0]) * f64::from(k) / 50.0).min(x[5]);
            let v = c.value(t).unwrap();
            assert!(v >= last - 1e-12, "not monotone at {t}");
            last = v;
        }
    });
}

#[test]
fn akima_reproduces_a_line() {
    law(15, [STEPS, STEPS, STEPS, STEPS, STEPS, STEPS], |r| {
        let x = knots(r);
        let y = x.map(|v| 1.5 * v - 0.25);
        for slopes in [akima_slopes, makima_slopes] {
            let mut d = [0.0; 6];
            slopes(&x, &y, &mut d).unwrap();
            for v in d {
                close("slope", v, 1.5, 1e-12);
            }
        }
    });
}

#[test]
fn periodic_spline_has_equal_end_slopes() {
    law(16, [STEPS, STEPS, STEPS, STEPS, STEPS, STEPS], |r| {
        let x = knots(r);
        let y = [r[0], r[1] * 2.0, r[2], r[3] * 3.0, r[4], r[0]];
        let mut d = [0.0; 6];
        periodic_spline_slopes(&x, &y, &mut [0.0; 64], &mut d).unwrap();
        close("slope", d[0], d[5], 1e-10);
    });
}

#[test]
fn bilinear_and_bicubic_reproduce_a_plane() {
    law(
        17,
        [(0.5, 1.5), (0.5, 1.5), (0.0, 1.0), (0.0, 1.0), (-2.0, 2.0)],
        |[hx, hy, p, q, a]| {
            let x = [0.0, hx, 2.0 * hx];
            let y = [0.0, hy, 2.0 * hy];
            let plane = |u: f64, v: f64| a * u - 0.5 * v + 0.75;
            let mut z = [0.0; 9];
            for (i, u) in x.iter().enumerate() {
                for (j, v) in y.iter().enumerate() {
                    z[i * 3 + j] = plane(*u, *v);
                }
            }
            let point = [p * 2.0 * hx, q * 2.0 * hy];
            let want = plane(point[0], point[1]);
            let got = bilinear(&x, &y, &z, point, Extrapolate::Error).unwrap();
            close("bilinear", got[0], want, 1e-12);
            let mut s = [0.0; 27];
            bicubic_slopes(&x, &y, &z, &mut [0.0; 256], &mut s).unwrap();
            let got = bicubic(&x, &y, &z, &s, point, Extrapolate::Error).unwrap();
            close("bicubic", got[0], want, 1e-11);
        },
    );
}

#[test]
fn the_b_spline_basis_sums_to_one() {
    law(18, [(0.2, 1.8), (2.2, 2.9), (0.0, 5.0)], |[a, b, x]| {
        let t = [0.0, 0.0, 0.0, 0.0, a, b, 5.0, 5.0, 5.0, 5.0];
        let mut out = [0.0; 4];
        bspline_basis(&t, 3, x, &mut out).unwrap();
        close("sum", out.iter().sum(), 1.0, 1e-13);
        let mut o = [0.0; 8];
        bspline_basis_derivs(&t, 3, x, 1, &mut o).unwrap();
        close("derivative sum", o[4..].iter().sum::<f64>(), 0.0, 1e-11);
    });
}

#[test]
fn finite_difference_weights_have_the_moments_of_the_derivative() {
    law(19, [(0.0, 1.0); 5], |r| {
        let nodes = [r[0] - 2.0, r[1] - 1.0, r[2], r[3] + 1.0, r[4] + 2.0];
        let mut w = [0.0; 5];
        fd_weights(0.3, &nodes, 1, &mut w, &mut [0.0; 64]).unwrap();
        close("sum", w.iter().sum(), 0.0, 1e-9);
        let moment: f64 = w.iter().zip(nodes).map(|(w, x)| w * (x - 0.3)).sum();
        close("first moment", moment, 1.0, 1e-9);
    });
}

#[test]
fn rational_interpolation_keeps_the_nodes_and_a_constant() {
    law(20, [STEPS; 6], |r| {
        let x = knots(r);
        let y = x.map(|v| (v * 0.9).cos());
        let mut w = [0.0; 6];
        for k in 0..6 {
            let v = floater_hormann(&x, &y, 2, &mut w, x[k], Extrapolate::Error).unwrap();
            close("node", v, y[k], 1e-12);
        }
        let t = f64::midpoint(x[1], x[2]);
        let v = floater_hormann(&x, &[0.75; 6], 2, &mut w, t, Extrapolate::Error).unwrap();
        close("constant", v, 0.75, 1e-12);
    });
}

#[test]
fn scattered_values_keep_the_data_and_idw_stays_between_the_data() {
    law(21, [(0.0, 1.0); 10], |r| {
        let pts = [
            0.0,
            0.0,
            3.0 + r[0],
            0.1,
            0.2,
            3.0 + r[1],
            3.0 + r[2],
            3.0 + r[3],
            1.5 + r[4],
            1.5 + r[5],
        ];
        let y = [r[6], r[7] + 1.0, r[8] - 1.0, r[9], r[0] * 2.0];
        let mut coef = [0.0; 8];
        rbf_fit(
            Kernel::Cubic,
            2,
            &pts,
            &y,
            1.0,
            0.0,
            &mut [0.0; 256],
            &mut coef,
        )
        .unwrap();
        for k in 0..5 {
            let v = rbf_value(Kernel::Cubic, 2, &pts, &coef, 1.0, &pts[2 * k..2 * k + 2]).unwrap();
            close("node", v, y[k], 1e-7);
        }
        let v = idw_value(2, &pts, &y, 2, &[r[4] + 1.0, r[5] + 1.0]).unwrap();
        let (low, high) = y
            .iter()
            .fold((f64::MAX, f64::MIN), |(l, h), &v| (l.min(v), h.max(v)));
        assert!(
            v >= low - 1e-12 && v <= high + 1e-12,
            "idw {v} outside {low}..{high}"
        );
    });
}

#[test]
fn a_larger_smoothing_value_does_not_lower_the_error() {
    law(22, [STEPS, STEPS, STEPS, STEPS, STEPS, STEPS], |r| {
        let x = knots(r);
        let y = x.map(|v| (v * 2.1).sin() + r[1]);
        let mut sse = f64::NEG_INFINITY;
        for lambda in [0.001, 0.01, 0.1, 1.0, 10.0] {
            let (mut f, mut s) = ([0.0; 6], [0.0; 6]);
            let fit =
                smoothing_spline_lambda(&x, &y, None, lambda, &mut f, &mut s, &mut [0.0; 128])
                    .unwrap();
            assert!(fit.sse() >= sse - 1e-12, "sse fell at lambda {lambda}");
            assert!(fit.edf() > 1.99 && fit.edf() < 6.01, "edf {}", fit.edf());
            sse = fit.sse();
        }
    });
}

#[test]
fn the_grid_of_one_axis_equals_the_line_and_a_node_is_its_own_nearest() {
    law(23, [STEPS, STEPS, STEPS, STEPS, STEPS, STEPS], |r| {
        let x = knots(r);
        let y = x.map(|v| v.sin() * r[2]);
        let line = Linear::new(&x, &y, Extrapolate::Error).unwrap();
        let t = f64::midpoint(x[3], x[4]);
        let v = linear_nd(&[&x], &y, &[t], Outside::Error).unwrap();
        close("1-D", v, line.value(t).unwrap(), 1e-12);
        let n = nearest_nd(&[&x], &y, &[x[2] + 1e-9], Outside::Error).unwrap();
        assert_eq!(n, y[2]);
    });
}

#[test]
fn the_uncertainty_has_the_scale_of_the_input_uncertainty() {
    law(
        24,
        [
            STEPS,
            STEPS,
            STEPS,
            STEPS,
            STEPS,
            STEPS,
            (0.01, 0.2),
            (1.5, 4.0),
        ],
        |[a, b, c, d, e, f, u, s]| {
            let x = knots([a, b, c, d, e, f]);
            let y = x.map(f64::cos);
            let t = f64::midpoint(x[2], x[3]);
            let (v1, u1) = linear_u(&x, &y, &[u; 6], t).unwrap();
            let (v2, u2) = linear_u(&x, &y, &[s * u; 6], t).unwrap();
            close("value", v1, v2, 1e-14);
            close("scale", u2, s * u1, 1e-12);
            let (_, zero) = linear_u(&x, &y, &[0.0; 6], t).unwrap();
            assert_eq!(zero, 0.0);
            let (_, uc) =
                cubic_u(&x, &y, &[u; 6], EndCondition::NotAKnot, t, &mut [0.0; 256]).unwrap();
            let (_, uc2) = cubic_u(
                &x,
                &y,
                &[s * u; 6],
                EndCondition::NotAKnot,
                t,
                &mut [0.0; 256],
            )
            .unwrap();
            close("cubic scale", uc2, s * uc, 1e-12);
        },
    );
}

#[test]
fn sorted_batch_values_equal_the_single_values() {
    law(25, [STEPS, STEPS, STEPS, STEPS, STEPS, STEPS], |r| {
        let x = knots(r);
        let y = x.map(f64::sin);
        let mut d = [0.0; 6];
        pchip_slopes(&x, &y, &mut d).unwrap();
        let c = PiecewiseCubic::new(&x, &y, &d, Extrapolate::Error).unwrap();
        let t = [x[0], x[1] + 0.1 * r[0], x[3], x[4] + 0.2 * r[1], x[5]];
        let mut out = [0.0; 5];
        cubic_values_sorted(&c, &t, &mut out).unwrap();
        for k in 0..5 {
            close("cubic", out[k], c.value(t[k]).unwrap(), 1e-13);
        }
        let line = Linear::new(&x, &y, Extrapolate::Error).unwrap();
        linear_values_sorted(&line, &t, &mut out).unwrap();
        for k in 0..5 {
            close("linear", out[k], line.value(t[k]).unwrap(), 1e-13);
        }
    });
}

#[test]
fn aaa_keeps_a_constant_function() {
    law(26, [(0.5, 2.0), (-3.0, 3.0)], |[h, level]| {
        let z: Vec<f64> = (0..8).map(|k| f64::from(k) * h).collect();
        let f = vec![level; 8];
        let mut out = [0.0; 96];
        let m = aaa_fit(&z, &f, 1e-10, 4, &mut out, &mut [0.0; 1024]).unwrap();
        let v = aaa_eval(&out[..3 * m], 0.37 * h).unwrap();
        close("constant", v, level, 1e-9);
    });
}
