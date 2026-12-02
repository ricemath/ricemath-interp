//! Bicubic fixture replays, tensor polynomial, node, slope, and buffer properties.
#[expect(dead_code, reason = "lint standard v1 baseline: refactory clears it")]
mod common;

use ricemath_interp::bicubic::{bicubic, bicubic_slopes};
use ricemath_interp::spline::cubic_spline_slopes;
use ricemath_interp::{EndCondition, Error, Extrapolate, Float};

fn replay<T: Float>() -> common::Report {
    common::replay_grid2d::<T, _>("bicubic", |c| {
        let mut slopes = vec![T::ZERO; 3 * c.x.len() * c.y.len()];
        let mut work = vec![T::ZERO; 3 * c.x.len().max(c.y.len())];
        bicubic_slopes(&c.x, &c.y, &c.z, &mut work, &mut slopes)?;
        bicubic(&c.x, &c.y, &c.z, &slopes, c.p, c.ext)
    })
}

#[test]
fn replay_f64() {
    let r = replay::<f64>();
    assert_eq!((r.rows, r.error_rows), (140, 17));
}

#[test]
fn replay_f32() {
    let r = replay::<f32>();
    assert_eq!((r.rows, r.error_rows), (140, 17));
}

fn case(name: &str) -> (Vec<f64>, Vec<f64>, Vec<f64>) {
    let line = include_str!("fixtures/grid2d.tsv")
        .lines()
        .find(|line| line.starts_with(&format!("bicubic\t{name}\t")))
        .unwrap();
    let mut fields = line.split('\t').skip(2);
    let mut values = || {
        fields
            .next()
            .unwrap()
            .split(',')
            .map(|s| s.parse::<f64>().unwrap())
            .collect::<Vec<_>>()
    };
    (values(), values(), values())
}

fn slopes(x: &[f64], y: &[f64], z: &[f64]) -> Vec<f64> {
    let mut out = vec![0.0; 3 * x.len() * y.len()];
    bicubic_slopes(x, y, z, &mut vec![0.0; 3 * x.len().max(y.len())], &mut out).unwrap();
    out
}

#[test]
fn cubic_tensor_is_reproduced_at_twenty_points() {
    let (x, y, _) = case("06-cubic-tensor");
    let p = |t: f64| 1.0 - t + t * t / 2.0 + t * t * t / 4.0;
    let q = |s: f64| 1.0 - s + s * s * s;
    let dp = |t: f64| -1.0 + t + 0.75 * t * t;
    let dq = |s: f64| -1.0 + 3.0 * s * s;
    let z: Vec<_> = x
        .iter()
        .flat_map(|&t| y.iter().map(move |&s| p(t) * q(s)))
        .collect();
    let d = slopes(&x, &y, &z);
    for i in 0..5 {
        for j in 0..4 {
            let t = x[0] + (x[x.len() - 1] - x[0]) * (f64::from(i) + 0.5) / 5.0;
            let s = y[0] + (y[y.len() - 1] - y[0]) * (f64::from(j) + 0.5) / 4.0;
            let got = bicubic(&x, &y, &z, &d, [t, s], Extrapolate::Error).unwrap();
            let expected = [p(t) * q(s), dp(t) * q(s), p(t) * dq(s)];
            for (a, b) in got.into_iter().zip(expected) {
                assert!((a - b).abs() <= 256.0 * f64::EPSILON * b.abs().max(1.0));
            }
        }
    }
}

#[test]
fn x_slopes_match_each_one_dimensional_spline_bit_for_bit() {
    let (x, y, z) = case("03-uneven");
    let d = slopes(&x, &y, &z);
    for j in 0..y.len() {
        let line: Vec<_> = (0..x.len()).map(|i| z[i * y.len() + j]).collect();
        let mut expected = vec![0.0; x.len()];
        cubic_spline_slopes(
            &x,
            &line,
            EndCondition::NotAKnot,
            &mut vec![0.0; x.len()],
            &mut expected,
        )
        .unwrap();
        for i in 0..x.len() {
            assert_eq!(d[i * y.len() + j].to_bits(), expected[i].to_bits());
        }
    }
}

#[test]
fn every_node_reproduces_its_value() {
    let (x, y, z) = case("03-uneven");
    let d = slopes(&x, &y, &z);
    let scale = z.iter().fold(0.0_f64, |a, b| a.max(b.abs()));
    for (i, &t) in x.iter().enumerate() {
        for (j, &s) in y.iter().enumerate() {
            let got = bicubic(&x, &y, &z, &d, [t, s], Extrapolate::Error).unwrap()[0];
            assert!((got - z[i * y.len() + j]).abs() <= 64.0 * f64::EPSILON * scale);
        }
    }
}

#[test]
fn output_and_work_lengths_are_checked_in_order() {
    let x = [0.0_f64, 1.0];
    let z = [0.0; 4];
    assert_eq!(
        bicubic_slopes(&x, &x, &z, &mut [], &mut [0.0; 11]),
        Err(Error::LengthMismatch {
            name: "slopes",
            expected: 12,
            got: 11
        })
    );
    assert_eq!(
        bicubic_slopes(&x, &x, &z, &mut [0.0; 5], &mut [0.0; 12]),
        Err(Error::BufferTooShort {
            name: "work",
            needed: 6,
            got: 5
        })
    );
    assert_eq!(
        bicubic(&x, &x, &z, &[0.0; 11], [0.5, 0.5], Extrapolate::Error),
        Err(Error::LengthMismatch {
            name: "slopes",
            expected: 12,
            got: 11
        })
    );
}
