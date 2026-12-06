//! Bilinear fixture replay and rectilinear grid properties.
mod common;

use ricemath_interp::bilinear::bilinear;
use ricemath_interp::{Error, Extrapolate, Float, Linear};

fn replay<T: Float>() -> common::Report {
    common::replay_grid2d::<T, _>("bilinear", |c| bilinear(&c.x, &c.y, &c.z, c.p, c.ext))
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

// Axes of fixture case 03-uneven; values below are constructed for the properties.
const X: [f64; 5] = [0.0, 0.1, 0.35, 1.0, 1.5];
const Y: [f64; 6] = [0.0, 0.25, 0.5, 2.0, 2.25, 4.0];

fn values() -> [f64; 30] {
    let mut z = [0.0; 30];
    for (i, row) in z.chunks_exact_mut(Y.len()).enumerate() {
        for (j, v) in row.iter_mut().enumerate() {
            let (i, j) = (
                f64::from(u32::try_from(i).unwrap()),
                f64::from(u32::try_from(j).unwrap()),
            );
            *v = i * i - 3.0 * j * j + i * j;
        }
    }
    z
}

#[test]
fn every_node_has_its_exact_value() {
    let z = values();
    for (i, &x) in X.iter().enumerate() {
        for (j, &y) in Y.iter().enumerate() {
            let v = bilinear(&X, &Y, &z, [x, y], Extrapolate::Error).unwrap();
            assert_eq!(v[0], z[i * Y.len() + j], "node {i}, {j}");
        }
    }
}

#[test]
fn reproduces_a_plane_and_its_gradient_at_twenty_points() {
    let mut z = [0.0; 30];
    for (i, &x) in X.iter().enumerate() {
        for (j, &y) in Y.iter().enumerate() {
            z[i * Y.len() + j] = 2.0 - x + 3.0 * y;
        }
    }
    for k in 0..20 {
        let x = X[4] * f64::from(k) / 19.0;
        let y = Y[5] * f64::from((k * 7) % 20) / 19.0;
        let [v, dx, dy] = bilinear(&X, &Y, &z, [x, y], Extrapolate::Error).unwrap();
        let expected = 2.0 - x + 3.0 * y;
        assert!((v - expected).abs() <= 16.0 * f64::EPSILON * expected.abs());
        assert!((dx + 1.0).abs() <= 16.0 * f64::EPSILON * 3.0);
        assert!((dy - 3.0).abs() <= 16.0 * f64::EPSILON * 3.0);
    }
}

#[test]
fn grid_line_matches_linear_at_ten_points() {
    let z = values();
    let row: [f64; 5] = core::array::from_fn(|i| z[i * Y.len() + 2]);
    let line = Linear::new(&X, &row, Extrapolate::Error).unwrap();
    for k in 0..10 {
        let x = X[4] * f64::from(k) / 9.0;
        let v = bilinear(&X, &Y, &z, [x, Y[2]], Extrapolate::Error).unwrap()[0];
        let expected = line.value(x).unwrap();
        assert!((v - expected).abs() <= 4.0 * f64::EPSILON * expected.abs());
    }
}

#[test]
fn nan_in_either_coordinate_is_invalid_p() {
    for p in [[f64::NAN, 0.0], [0.0, f64::NAN], [-1.0, f64::NAN]] {
        for ext in [Extrapolate::Error, Extrapolate::EndPiece] {
            assert_eq!(
                bilinear(&X, &Y, &values(), p, ext),
                Err(Error::InvalidInput {
                    name: "p",
                    reason: "must be finite",
                })
            );
        }
    }
}

#[test]
fn nonfinite_value_or_either_partial_is_out_of_range() {
    let tiny = [0.0_f64, f64::MIN_POSITIVE];
    let unit = [0.0_f64, 1.0];
    let err = Err(Error::OutOfRange { name: "value" });
    // The value is finite at the origin while the x partial overflows.
    assert_eq!(
        bilinear(
            &tiny,
            &unit,
            &[0.0, 0.0, 8.0, 8.0],
            [0.0; 2],
            Extrapolate::Error
        ),
        err
    );
    // The value and x partial are finite while the y partial overflows.
    assert_eq!(
        bilinear(
            &unit,
            &tiny,
            &[0.0, 8.0, 0.0, 8.0],
            [0.0; 2],
            Extrapolate::Error
        ),
        err
    );
    assert_eq!(
        bilinear(
            &unit,
            &unit,
            &[0.0, 0.0, 2.0, 2.0],
            [f64::MAX, 0.0],
            Extrapolate::EndPiece
        ),
        err
    );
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
    let report = common::replay_points::<f64, _>("hermite", |c| {
        ricemath_interp::PiecewiseCubic::new(&c.x, &c.y, &c.extra, c.ext)?.eval(c.t)
    });
    assert!(report.rows > report.error_rows && report.max_ratio <= 1.0);
    let report = common::replay_integrals::<f64, _>("hermite", |c| {
        ricemath_interp::PiecewiseCubic::new(&c.x, &c.y, &c.extra, c.ext)?.integral(c.a, c.b)
    });
    assert!(report.rows > report.error_rows && report.max_ratio <= 1.0);
}
