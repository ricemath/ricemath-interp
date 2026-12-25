//! Tests of the uncertainty functions: hand cases, the influence weights against
//! `tests/uncertain_data/weights.tsv` (route S of `tools/oracle/gen_interp_u.py`), properties,
//! invalid inputs and a Monte Carlo check of PCHIP and Akima.
mod common;

use ricemath_interp::uncertain::{
    akima_u, akima_u_xq, covariance_between_cubic, covariance_between_linear, cubic_u, cubic_u_cov,
    cubic_u_xq, influence_weights_cubic, influence_weights_linear, linear_u, linear_u_cov,
    linear_u_xq, pchip_u, pchip_u_xq,
};
use ricemath_interp::{
    EndCondition, Error, Extrapolate, PiecewiseCubic, akima_slopes, pchip_slopes,
};

fn list(s: &str) -> Vec<f64> {
    s.split(';').map(|v| v.parse().unwrap()).collect()
}

#[test]
fn linear_hand_cases() {
    let (x, y, u) = ([0.0_f64, 1.0], [10.0_f64, 20.0], [0.2_f64, 0.2]);
    let (v, s) = linear_u(&x, &y, &u, 0.5).unwrap();
    assert_eq!(v, 15.0);
    assert!((s - 0.141_421_356_237_309_5).abs() < 1e-15);
    assert_eq!(linear_u(&x, &y, &u, 0.0).unwrap(), (10.0, 0.2));
    let c = covariance_between_linear(&x, &u, 0.25, 0.75).unwrap();
    assert!((c - 0.015).abs() < 1e-15);
    let (_, sc) = linear_u_cov(&x, &y, &[0.04, 0.0, 0.0, 0.04], 0.5).unwrap();
    assert!((sc - s).abs() < 1e-15);
    let (_, sx) = linear_u_xq(&x, &y, &[0.0; 2], 0.5, 0.1).unwrap();
    assert!((sx - 1.0).abs() < 1e-14);
}

fn ends() -> Vec<EndCondition<f64>> {
    vec![
        EndCondition::NotAKnot,
        EndCondition::Natural,
        EndCondition::Clamped {
            left: 0.5,
            right: -0.25,
        },
        EndCondition::SecondDerivative {
            left: 0.25,
            right: -0.5,
        },
    ]
}

#[test]
fn weights_replay_reference() {
    let path = format!(
        "{}/tests/uncertain_data/weights.tsv",
        env!("CARGO_MANIFEST_DIR")
    );
    let text = std::fs::read_to_string(path).unwrap();
    let mut rows = 0;
    for line in text.lines().filter(|l| !l.starts_with('#')) {
        let c: Vec<&str> = line.split('\t').collect();
        let vals = if c[1] == "-" { vec![] } else { list(c[1]) };
        let x = list(c[2]);
        let xq: f64 = c[3].parse().unwrap();
        let want = list(c[4]);
        let mut got = vec![0.0; x.len()];
        let mut work = vec![0.0; 3 * x.len()];
        match c[0] {
            "linear" => influence_weights_linear(&x, xq, &mut got).unwrap(),
            m => {
                let end = match m {
                    "not_a_knot" => EndCondition::NotAKnot,
                    "natural" => EndCondition::Natural,
                    "clamped" => EndCondition::Clamped {
                        left: vals[0],
                        right: vals[1],
                    },
                    _ => EndCondition::SecondDerivative {
                        left: vals[0],
                        right: vals[1],
                    },
                };
                influence_weights_cubic(&x, end, xq, &mut got, &mut work).unwrap();
            }
        }
        for (g, w) in got.iter().zip(&want) {
            assert!(
                (g - w).abs() <= 1e-12 * (1.0 + w.abs()),
                "{line}: {g} vs {w}"
            );
        }
        rows += 1;
    }
    assert_eq!(rows, 60);
}

const X: [f64; 7] = [0.0, 0.5, 1.25, 2.0, 3.0, 3.5, 5.0];

#[test]
fn weights_sum_to_one_and_unit_at_nodes() {
    let mut w = [0.0; 7];
    let mut work = [0.0; 21];
    for end in ends() {
        for xq in [0.3, 1.9, 2.6, 4.2] {
            influence_weights_cubic(&X, end, xq, &mut w, &mut work).unwrap();
            assert!((w.iter().sum::<f64>() - 1.0).abs() < 1e-13);
        }
        for (k, &xk) in X.iter().enumerate() {
            influence_weights_cubic(&X, end, xk, &mut w, &mut work).unwrap();
            for (i, &wi) in w.iter().enumerate() {
                assert!((wi - f64::from(u8::from(i == k))).abs() < 1e-13, "{k} {i}");
            }
            let u = [0.1 + 0.01 * f64::from(u8::try_from(k).unwrap()); 7];
            let mut big = [0.0; 28];
            let (_, s) = cubic_u(&X, &X, &u, end, xk, &mut big).unwrap();
            assert!((s - u[k]).abs() < 1e-13);
        }
    }
    influence_weights_linear(&X, 2.0, &mut w).unwrap();
    assert_eq!(w, [0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0]);
}

#[test]
fn straight_line_is_reproduced_by_every_method() {
    let y: Vec<f64> = X.iter().map(|v| 3.0 * v - 2.0).collect();
    let u = [0.01; 7];
    let mut work = [0.0; 35];
    for xq in [0.2, 2.5, 4.4] {
        let want = 3.0 * xq - 2.0;
        assert!((linear_u(&X, &y, &u, xq).unwrap().0 - want).abs() < 1e-12);
        let end = EndCondition::Clamped {
            left: 3.0,
            right: 3.0,
        };
        for e in [EndCondition::NotAKnot, EndCondition::Natural, end] {
            if matches!(e, EndCondition::Natural) {
                continue; // the natural end condition bends a line
            }
            assert!((cubic_u(&X, &y, &u, e, xq, &mut work).unwrap().0 - want).abs() < 1e-12);
        }
        assert!((pchip_u(&X, &y, &u, xq, &mut work).unwrap().0 - want).abs() < 1e-12);
        assert!((akima_u(&X, &y, &u, xq, &mut work).unwrap().0 - want).abs() < 1e-12);
    }
}

#[test]
fn covariance_matches_variance_and_matrix_form() {
    let u = [0.1, 0.2, 0.15, 0.3, 0.1, 0.2, 0.05];
    let y = [1.0, 2.0, 0.5, 3.0, 2.5, 1.0, 0.0];
    let mut work = [0.0; 35];
    let end = EndCondition::NotAKnot;
    let (_, s) = cubic_u(&X, &y, &u, end, 1.7, &mut work).unwrap();
    let c = covariance_between_cubic(&X, &u, end, 1.7, 1.7, &mut work).unwrap();
    assert!((s * s - c).abs() < 1e-14);
    let mut cov = [0.0; 49];
    for (k, v) in u.iter().enumerate() {
        cov[8 * k] = v * v;
    }
    let (_, sc) = cubic_u_cov(&X, &y, &cov, end, 1.7, &mut work).unwrap();
    assert!((sc - s).abs() < 1e-14);
    let (_, sl) = linear_u(&X, &y, &u, 1.7).unwrap();
    let (_, slc) = linear_u_cov(&X, &y, &cov, 1.7).unwrap();
    assert!((sl - slc).abs() < 1e-14);
    let (_, sx) = cubic_u_xq(&X, &y, &[0.0; 7], end, 1.7, 0.1, &mut work).unwrap();
    let mut d = [0.0; 7];
    ricemath_interp::cubic_spline_slopes(&X, &y, end, &mut [0.0; 7], &mut d).unwrap();
    let slope = PiecewiseCubic::new(&X, &y, &d, Extrapolate::Error)
        .unwrap()
        .derivative(1.7)
        .unwrap();
    assert!((sx - slope.abs() * 0.1).abs() < 1e-13);
}

#[test]
fn invalid_inputs_give_errors() {
    invalid_table_inputs();
    invalid_other_inputs();
}

fn invalid_table_inputs() {
    let (x, y) = ([0.0, 1.0, 2.0], [0.0, 1.0, 4.0]);
    let mut work = [0.0; 12];
    let end = EndCondition::NotAKnot;
    assert!(matches!(
        linear_u(&x, &y, &[0.1, -0.1, 0.1], 0.5),
        Err(Error::InvalidInput { name: "u_y", .. })
    ));
    assert!(matches!(
        linear_u(&x, &y, &[0.1; 2], 0.5),
        Err(Error::LengthMismatch { name: "u_y", .. })
    ));
    assert_eq!(linear_u(&x, &y, &[0.1; 3], 2.5), Err(Error::OutsideGrid));
    assert!(linear_u(&x, &y, &[0.1; 3], f64::NAN).is_err());
    assert!(matches!(
        linear_u_xq(&x, &y, &[0.1; 3], 0.5, -1.0),
        Err(Error::InvalidInput { name: "u_xq", .. })
    ));
    assert!(matches!(
        linear_u_cov(&x, &y, &[0.0; 8], 0.5),
        Err(Error::LengthMismatch { name: "cov", .. })
    ));
    assert!(matches!(
        cubic_u_cov(&x, &y, &[0.0; 8], end, 0.5, &mut work),
        Err(Error::LengthMismatch { name: "cov", .. })
    ));
    let mut neg = [0.0; 9];
    neg[0] = -1.0;
    assert!(matches!(
        linear_u_cov(&x, &y, &neg, 0.5),
        Err(Error::InvalidInput { name: "cov", .. })
    ));
}

fn invalid_other_inputs() {
    let (x, y) = ([0.0, 1.0, 2.0], [0.0, 1.0, 4.0]);
    let mut work = [0.0; 12];
    let end = EndCondition::NotAKnot;
    assert!(matches!(
        cubic_u(&x, &y, &[0.1; 3], end, 0.5, &mut work[..11]),
        Err(Error::BufferTooShort { name: "work", .. })
    ));
    assert!(matches!(
        pchip_u(&x, &y, &[0.1; 3], 0.5, &mut work[..8]),
        Err(Error::BufferTooShort { .. })
    ));
    assert!(matches!(
        akima_u(&x, &y, &[-0.1; 3], 0.5, &mut work),
        Err(Error::InvalidInput { .. })
    ));
    assert!(pchip_u_xq(&x, &y, &[0.1; 3], 0.5, f64::NAN, &mut work).is_err());
    assert!(akima_u_xq(&x, &y, &[0.1; 3], 0.5, -0.1, &mut work).is_err());
    let mut w = [0.0; 2];
    assert!(matches!(
        influence_weights_linear(&x, 0.5, &mut w),
        Err(Error::LengthMismatch { name: "out", .. })
    ));
    assert!(covariance_between_linear(&[1.0, 1.0], &[0.1; 2], 1.0, 1.0).is_err());
    assert!(covariance_between_cubic(&x, &[0.1; 3], end, 0.5, 0.6, &mut work).is_err());
    assert!(linear_u_xq(&x, &y, &[0.1; 3], 0.5, 0.1).is_ok());
    assert!(matches!(
        cubic_u(
            &x,
            &y,
            &[0.1; 3],
            EndCondition::Clamped {
                left: f64::NAN,
                right: 0.0
            },
            0.5,
            &mut work
        ),
        Err(Error::InvalidInput { .. })
    ));
}

struct Rng(u64);

impl Rng {
    fn next(&mut self) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (f64::from(u32::try_from(self.0 >> 32).unwrap()) + 0.5) / 4_294_967_296.0
    }
    fn normal(&mut self) -> f64 {
        (-2.0 * self.next().ln()).sqrt() * (core::f64::consts::TAU * self.next()).cos()
    }
}

fn monte_carlo(akima: bool, x: &[f64], y: &[f64], u: &[f64], xq: f64, seed: u64) {
    let n = x.len();
    let mut work = vec![0.0; 3 * n];
    let (v, s, switch) = if akima {
        akima_u(x, y, u, xq, &mut work).unwrap()
    } else {
        pchip_u(x, y, u, xq, &mut work).unwrap()
    };
    assert!(!switch, "rule switch in a smooth case");
    let mut rng = Rng(seed);
    let (mut yy, mut d) = (vec![0.0; n], vec![0.0; n]);
    let (mut sum, mut sum2, count) = (0.0, 0.0, 200_000);
    for _ in 0..count {
        for i in 0..n {
            yy[i] = y[i] + u[i] * rng.normal();
        }
        if akima {
            akima_slopes(x, &yy, &mut d).unwrap();
        } else {
            pchip_slopes(x, &yy, &mut d).unwrap();
        }
        let s = PiecewiseCubic::new(x, &yy, &d, Extrapolate::Error)
            .unwrap()
            .value(xq)
            .unwrap();
        sum += s;
        sum2 += s * s;
    }
    let mean = sum / f64::from(count);
    let sd = (sum2 / f64::from(count) - mean * mean).sqrt();
    assert!((mean - v).abs() < 0.02 * s + 1e-3, "mean {mean} vs {v}");
    assert!((sd - s).abs() <= 0.02 * s, "sd {sd} vs {s}");
}

#[test]
fn monte_carlo_agrees_with_pchip_and_akima() {
    let x = [0.0, 1.0, 2.5, 3.0, 4.5, 5.0, 6.5, 7.0];
    let y = [0.0, 1.0, 3.0, 3.5, 6.0, 7.0, 9.5, 10.0];
    let u = [0.05, 0.04, 0.06, 0.05, 0.05, 0.04, 0.06, 0.05];
    monte_carlo(false, &x, &y, &u, 2.0, 1);
    monte_carlo(false, &x, &y, &u, 5.6, 2);
    let ya: Vec<f64> = x.iter().map(|v| v + 0.3 * v * v).collect();
    monte_carlo(true, &x, &ya, &[0.01; 8], 3.7, 3);
}

#[test]
fn rule_switch_is_set_at_a_slope_rule_switch() {
    // The PCHIP slope at the middle point is 0 for a peak and not 0 for a ramp: a step of the size
    // of the uncertainty crosses the switch.
    let x = [0.0, 1.0, 2.0, 3.0];
    let y = [0.0, 1.0, 1.0, 2.0];
    let mut work = [0.0; 12];
    let (_, _, switch) = pchip_u(&x, &y, &[0.9; 4], 1.5, &mut work).unwrap();
    assert!(switch);
    let (_, _, quiet) = pchip_u(&x, &y, &[0.0; 4], 1.5, &mut work).unwrap();
    assert!(!quiet);
}
