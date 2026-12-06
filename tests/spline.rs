//! Spline fixture replays and polynomial, C2, boundary and buffer properties.
mod common;

use ricemath_interp::spline::{EndCondition, cubic_spline_slopes};
use ricemath_interp::{Error, Extrapolate, Float, PiecewiseCubic};

fn end<T: Float>(item: &str, c: &common::Input<T>) -> Result<EndCondition<T>, Error> {
    Ok(match item {
        "spline_not_a_knot" => EndCondition::NotAKnot,
        "spline_natural" => EndCondition::Natural,
        "spline_clamped" => EndCondition::Clamped {
            left: c.extra[0],
            right: c.extra[1],
        },
        "spline_second" => EndCondition::SecondDerivative {
            left: c.extra[0],
            right: c.extra[1],
        },
        _ => {
            return Err(Error::InvalidInput {
                name: "item",
                reason: "unknown spline item",
            });
        }
    })
}

fn slopes<T: Float>(item: &str, c: &common::Input<T>) -> Result<Vec<T>, Error> {
    let mut d = vec![T::ZERO; c.x.len()];
    cubic_spline_slopes(
        &c.x,
        &c.y,
        end(item, c)?,
        &mut vec![T::ZERO; c.x.len()],
        &mut d,
    )?;
    Ok(d)
}

fn replay_slopes<T: Float>(item: &str) -> common::Report {
    common::replay_slopes::<T, _>(item, |c| slopes(item, c))
}

fn points<T: Float>(item: &str) -> common::Report {
    common::replay_points::<T, _>(item, |c| {
        let d = slopes(item, c)?;
        PiecewiseCubic::new(&c.x, &c.y, &d, c.ext)?.eval(c.t)
    })
}

fn integrals<T: Float>(item: &str) -> common::Report {
    common::replay_integrals::<T, _>(item, |c| {
        let d = slopes(item, c)?;
        PiecewiseCubic::new(&c.x, &c.y, &d, c.ext)?.integral(c.a, c.b)
    })
}

macro_rules! replays {
    ($module:ident, $item:literal, $s64:expr, $s32:expr, $i32:expr) => {
        mod $module {
            use super::*;
            #[test]
            fn slopes_f64() {
                let r = replay_slopes::<f64>($item);
                assert_eq!((r.rows, r.error_rows), $s64);
            }
            #[test]
            fn slopes_f32() {
                let r = replay_slopes::<f32>($item);
                assert_eq!((r.rows, r.error_rows), $s32);
            }
            #[test]
            fn points_f64() {
                let r = points::<f64>($item);
                assert_eq!((r.rows, r.error_rows), (204, 23));
            }
            #[test]
            fn points_f32() {
                let r = points::<f32>($item);
                assert_eq!((r.rows, r.error_rows), (204, 36));
            }
            #[test]
            fn integrals_f64() {
                let r = integrals::<f64>($item);
                assert_eq!((r.rows, r.error_rows), (66, 11));
            }
            #[test]
            fn integrals_f32() {
                let r = integrals::<f32>($item);
                assert_eq!((r.rows, r.error_rows), $i32);
            }
        }
    };
}

replays!(not_a_knot, "spline_not_a_knot", (17, 6), (17, 7), (57, 12));
replays!(natural, "spline_natural", (17, 6), (17, 7), (56, 11));
replays!(clamped, "spline_clamped", (18, 7), (18, 8), (56, 11));
replays!(second, "spline_second", (18, 7), (18, 8), (56, 11));

#[test]
fn cubic_polynomial_is_reproduced() {
    let p = |t: f64| 1.0 - t + t * t / 2.0 + t * t * t / 4.0;
    let dp = |t: f64| -1.0 + t + 0.75 * t * t;
    let ddp = |t: f64| 1.0 + 1.5 * t;
    let x = [-1.0, -0.5, 0.0, 0.25, 1.0, 2.0];
    let y = x.map(p);
    for end in [
        EndCondition::NotAKnot,
        EndCondition::Clamped {
            left: dp(x[0]),
            right: dp(x[5]),
        },
        EndCondition::SecondDerivative {
            left: ddp(x[0]),
            right: ddp(x[5]),
        },
    ] {
        let mut d = [0.0; 6];
        cubic_spline_slopes(&x, &y, end, &mut [0.0; 6], &mut d).unwrap();
        for (&t, &slope) in x.iter().zip(&d) {
            assert!((slope - dp(t)).abs() <= 64.0 * f64::EPSILON * 4.0);
        }
        let c = PiecewiseCubic::new(&x, &y, &d, Extrapolate::Error).unwrap();
        for k in 0..=32 {
            let t = -1.0 + 3.0 * f64::from(k) / 32.0;
            assert!((c.value(t).unwrap() - p(t)).abs() <= 64.0 * f64::EPSILON * 4.0);
        }
    }
}

#[test]
fn second_derivatives_are_continuous_and_natural_ends_vanish() {
    for item in [
        "spline_not_a_knot",
        "spline_natural",
        "spline_clamped",
        "spline_second",
    ] {
        let rows = common::rows_of::<f64>("slopes", item);
        let row = rows
            .iter()
            .find(|r| r.get("case").starts_with("04-"))
            .unwrap();
        let c = common::Input {
            x: row.list("x"),
            y: row.list("y"),
            extra: row.list("extra"),
            z: vec![],
            ext: Extrapolate::Error,
            t: 0.0,
            a: 0.0,
            b: 0.0,
            p: [0.0; 2],
        };
        let d = slopes(item, &c).unwrap();
        let pieces: Vec<_> = (0..c.x.len() - 1)
            .map(|i| {
                PiecewiseCubic::new(&c.x[i..=i + 1], &c.y[i..=i + 1], &d[i..=i + 1], c.ext).unwrap()
            })
            .collect();
        for i in 1..c.x.len() - 1 {
            let left = pieces[i - 1].eval(c.x[i]).unwrap()[2];
            let right = pieces[i].eval(c.x[i]).unwrap()[2];
            assert!((left - right).abs() <= 2.0_f64.powi(-30) * left.abs().max(right.abs()));
        }
        if item == "spline_natural" {
            let min_h =
                c.x.windows(2)
                    .map(|w| w[1] - w[0])
                    .fold(f64::INFINITY, f64::min);
            let scale = d.iter().map(|v| v.abs()).fold(0.0, f64::max) / min_h;
            for (piece, t) in [(0, c.x[0]), (pieces.len() - 1, *c.x.last().unwrap())] {
                assert!(pieces[piece].eval(t).unwrap()[2].abs() <= 2.0_f64.powi(-40) * scale);
            }
        }
    }
}

#[test]
fn buffer_lengths_are_checked_in_order() {
    let x = [0.0, 1.0];
    let y = [1.0, 2.0];
    assert_eq!(
        cubic_spline_slopes(&x, &y, EndCondition::Natural, &mut [], &mut [0.0]),
        Err(Error::LengthMismatch {
            name: "d",
            expected: 2,
            got: 1
        })
    );
    assert_eq!(
        cubic_spline_slopes(&x, &y, EndCondition::Natural, &mut [0.0], &mut [0.0; 2]),
        Err(Error::BufferTooShort {
            name: "work",
            needed: 2,
            got: 1
        })
    );
}

// Given the shared replay routes, when run here, then oracle and scale checks pass.
#[test]
fn complementary_fixture_routes() {
    let report = common::replay_grid2d::<f64, _>("bilinear", |c| {
        ricemath_interp::bilinear::bilinear(&c.x, &c.y, &c.z, c.p, c.ext)
    });
    assert!(report.rows > report.error_rows && report.max_ratio <= 1.0);
}
