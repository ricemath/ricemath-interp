//! Sorted batch fixture replay, scalar bit equality, scaling and input rules.
mod common;

use ricemath_interp::batch::{cubic_values_sorted, linear_values_sorted};
use ricemath_interp::{Error, Extrapolate, Float, Linear, PiecewiseCubic};
use std::collections::BTreeMap;

fn evaluate<T: Float>(
    c: &common::Input<T>,
    t: &[T],
    out: &mut [T],
    cubic: bool,
) -> Result<(), Error> {
    if cubic {
        cubic_values_sorted(&PiecewiseCubic::new(&c.x, &c.y, &c.extra, c.ext)?, t, out)
    } else {
        linear_values_sorted(&Linear::new(&c.x, &c.y, c.ext)?, t, out)
    }
}

fn fixtures<T: Float>(cubic: bool) {
    let item = if cubic { "hermite" } else { "linear" };
    // Given every fixture row, when evaluated as a singleton batch, then the shared
    // replay checks oracle values, error rows and both scaling properties.
    let r = common::replay_points::<T, _>(item, |c| {
        let mut out = [T::ZERO];
        evaluate(c, &[c.t], &mut out, cubic)?;
        let mut scalar = if cubic {
            PiecewiseCubic::new(&c.x, &c.y, &c.extra, c.ext)?.eval(c.t)?
        } else {
            let [v, d] = Linear::new(&c.x, &c.y, c.ext)?.eval(c.t)?;
            [v, d, T::ZERO]
        };
        scalar[0] = out[0];
        Ok(scalar)
    });
    assert_eq!(
        (r.rows, r.error_rows),
        if cubic { (196, 28) } else { (195, 27) }
    );

    // Given each case's sorted points, when evaluated together, then every value
    // meets the oracle tolerance and has the scalar result's bits.
    let mut cases = BTreeMap::<String, Vec<common::Row>>::new();
    for row in common::rows_of::<T>("points", item) {
        if row.get("ext") == "end" && row.error().is_none() {
            cases
                .entry(row.get("case").to_owned())
                .or_default()
                .push(row);
        }
    }
    let mut r = common::Report::default();
    for rows in cases.values_mut() {
        rows.sort_by(|a, b| a.num("t").total_cmp(&b.num("t")));
        let c = common::input::<T>(&rows[0], 1.0, 1.0);
        let t: Vec<T> = rows
            .iter()
            .map(|r| common::input::<T>(r, 1.0, 1.0).t)
            .collect();
        let mut out = vec![T::ZERO; t.len()];
        evaluate(&c, &t, &mut out, cubic).unwrap();
        for ((row, &t), &v) in rows.iter().zip(&t).zip(&out) {
            let scalar = if cubic {
                PiecewiseCubic::new(&c.x, &c.y, &c.extra, c.ext)
                    .unwrap()
                    .value(t)
            } else {
                Linear::new(&c.x, &c.y, c.ext).unwrap().value(t)
            }
            .unwrap();
            assert_eq!(v.to_f64().to_bits(), scalar.to_f64().to_bits());
            let bound = row.num("k") * T::EPSILON.to_f64() * row.num("s0");
            assert!(
                (v.to_f64() - row.num("value")).abs() <= bound,
                "{item} {row:?}"
            );
            r.rows += 1;
        }
    }
    assert_eq!((r.rows, r.error_rows), (168, 0));
}

#[test]
fn cubic_f64() {
    fixtures::<f64>(true);
}
#[test]
fn cubic_f32() {
    fixtures::<f32>(true);
}
#[test]
fn linear_f64() {
    fixtures::<f64>(false);
}
#[test]
fn linear_f32() {
    fixtures::<f32>(false);
}

fn rules<T: Float>(cubic: bool) {
    let x = [T::ZERO, T::ONE, T::TWO];
    let y = [T::ZERO, T::ONE, T::ZERO];
    let d = [T::ONE, T::ZERO, -T::ONE];
    let c = PiecewiseCubic::new(&x, &y, &d, Extrapolate::Error).unwrap();
    let line = Linear::new(&x, &y, Extrapolate::Error).unwrap();
    let run = |t: &[T], out: &mut [T]| {
        if cubic {
            cubic_values_sorted(&c, t, out)
        } else {
            linear_values_sorted(&line, t, out)
        }
    };
    let sentinel = T::from_f64(99.0);
    // Given a bad point, when the walk stops, then only earlier outputs are written.
    for bad in [
        T::from_f64(-1.0),
        T::from_f64(f64::NAN),
        T::from_f64(f64::INFINITY),
    ] {
        let mut out = [sentinel; 3];
        assert!(matches!(
            run(&[T::ZERO, bad, T::TWO], &mut out),
            Err(Error::InvalidInput { name: "t", .. })
        ));
        assert_eq!(out, [T::ZERO, sentinel, sentinel]);
    }
    for points in [[T::ZERO, T::ONE, T::THREE], [-T::ONE, T::ZERO, T::ONE]] {
        let mut out = [sentinel; 3];
        assert_eq!(run(&points, &mut out), Err(Error::OutsideGrid));
        assert_eq!(
            out,
            if points[0] < T::ZERO {
                [sentinel; 3]
            } else {
                [T::ZERO, T::ONE, sentinel]
            }
        );
    }
    // Given wrong output lengths and an invalid point, length is checked first.
    for len in [0, 2] {
        let mut out = vec![sentinel; len];
        assert_eq!(
            run(&[T::from_f64(f64::NAN)], &mut out),
            Err(Error::LengthMismatch {
                name: "out",
                expected: 1,
                got: len
            })
        );
        assert!(out.iter().all(|&v| v == sentinel));
    }
    let mut out = [sentinel; 6];
    run(
        &[T::ZERO, T::ZERO, T::ONE, T::ONE, T::TWO, T::TWO],
        &mut out,
    )
    .unwrap();
    assert_eq!(out, [T::ZERO, T::ZERO, T::ONE, T::ONE, T::ZERO, T::ZERO]);
    run(&[], &mut []).unwrap();
}

#[test]
fn input_rules_and_partial_writes() {
    for cubic in [true, false] {
        rules::<f64>(cubic);
        rules::<f32>(cubic);
    }
}

#[test]
fn nonfinite_results_leave_the_current_output_unwritten() {
    for cubic in [true, false] {
        let x = [0.0_f64, 1.0];
        let y = [0.0, f64::MAX / 4.0];
        let d = [0.0, 0.0];
        let c = PiecewiseCubic::new(&x, &y, &d, Extrapolate::EndPiece).unwrap();
        let line = Linear::new(&x, &y, Extrapolate::EndPiece).unwrap();
        let mut out = [99.0; 2];
        let t = [0.0, f64::MAX];
        let result = if cubic {
            cubic_values_sorted(&c, &t, &mut out)
        } else {
            linear_values_sorted(&line, &t, &mut out)
        };
        assert_eq!(result, Err(Error::OutOfRange { name: "value" }));
        assert_eq!(out, [0.0, 99.0]);
    }
}

// Given the shared replay routes, when run here, then oracle and scale checks pass.
#[test]
fn complementary_fixture_routes() {
    let report = common::replay_slopes::<f64, _>("pchip", |c| {
        let mut d = vec![0.0; c.x.len()];
        ricemath_interp::pchip::pchip_slopes(&c.x, &c.y, &mut d)?;
        Ok(d)
    });
    assert!(report.rows > report.error_rows && report.max_ratio <= 1.0);
    let report = common::replay_integrals::<f64, _>("hermite", |c| {
        PiecewiseCubic::new(&c.x, &c.y, &c.extra, c.ext)?.integral(c.a, c.b)
    });
    assert!(report.rows > report.error_rows && report.max_ratio <= 1.0);
    let report = common::replay_grid2d::<f64, _>("bilinear", |c| {
        ricemath_interp::bilinear::bilinear(&c.x, &c.y, &c.z, c.p, c.ext)
    });
    assert!(report.rows > report.error_rows && report.max_ratio <= 1.0);
}

fn kernel_bits<T: Float>(cubic: bool) -> (Vec<T>, Vec<T>) {
    // A grid with wide, tiny and huge pieces, so the vector kernels meet the lanes that
    // fall back to the scalar code, and 37 points so the last chunk is partial.
    let conv = |v: &[f64]| -> Vec<T> { v.iter().map(|&a| T::from_f64(a)).collect() };
    let x = conv(&[0.0, 1.0, 1.5, 4.0, 4.000_001, 9.0, 1e30, 3e30]);
    let y = conv(&[0.3, -1.0, 2.5, 2.5, 7.0, -3.0, 1e3, 0.1]);
    let d = conv(&[1.0, 0.5, -2.0, 0.0, 3.0, 0.25, 1e-3, 1.0]);
    let t: Vec<T> = (0..37)
        .map(|k| T::from_f64(f64::from(k) * 0.25 - 0.5))
        .collect();
    let run = |scalar: bool| {
        ricemath_interp::simd::force_scalar(scalar);
        let mut out = vec![T::ZERO; t.len()];
        let r = if cubic {
            let c = PiecewiseCubic::new(&x, &y, &d, Extrapolate::EndPiece).unwrap();
            cubic_values_sorted(&c, &t, &mut out)
        } else {
            let line = Linear::new(&x, &y, Extrapolate::EndPiece).unwrap();
            linear_values_sorted(&line, &t, &mut out)
        };
        ricemath_interp::simd::force_scalar(false);
        r.unwrap();
        out
    };
    (run(false), run(true))
}

// Given the vector kernel (when present) and the forced scalar kernel, when the same points
// are evaluated, then every result has the same bits.
#[test]
fn kernels_have_equal_bits() {
    #[cfg(all(feature = "simd", feature = "std", target_arch = "x86_64"))]
    if std::is_x86_feature_detected!("avx2") {
        assert_eq!(ricemath_interp::simd::batch_kernel(), "avx2");
    }
    ricemath_interp::simd::force_scalar(true);
    assert_eq!(ricemath_interp::simd::batch_kernel(), "scalar");
    ricemath_interp::simd::force_scalar(false);
    for cubic in [false, true] {
        let (a, b) = kernel_bits::<f64>(cubic);
        assert!(a.iter().zip(&b).all(|(p, q)| p.to_bits() == q.to_bits()));
        let (a, b) = kernel_bits::<f32>(cubic);
        assert!(a.iter().zip(&b).all(|(p, q)| p.to_bits() == q.to_bits()));
    }
}

#[cfg(all(feature = "simd", target_arch = "aarch64"))]
#[test]
fn neon_kernel_is_chosen() {
    // Given an ARM64 build with the feature, when no hook forces scalar, then NEON runs.
    ricemath_interp::simd::force_scalar(false);
    assert_eq!(ricemath_interp::simd::batch_kernel(), "neon");
}
