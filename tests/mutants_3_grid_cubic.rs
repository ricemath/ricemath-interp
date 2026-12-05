//! Boundary regressions for grid lookup and exact cubic integration.
mod common;

use ricemath_interp::cubic::PiecewiseCubic;
use ricemath_interp::grid::{Extrapolate, find_interval};

#[test]
fn short_grids_and_first_knot_have_piece_zero() {
    // Given zero, one or two knots, when queried at or around the ends, then the
    // documented fallback and the only possible piece both have index zero.
    for t in [
        f64::NEG_INFINITY,
        -1.0,
        -0.0,
        0.0,
        0.5,
        1.0,
        f64::INFINITY,
        f64::NAN,
    ] {
        assert_eq!(find_interval::<f64>(&[], t), 0);
        assert_eq!(find_interval(&[0.0_f64], t), 0);
        assert_eq!(find_interval(&[0.0_f64, 1.0], t), 0);
    }
    let x = [0.0_f32, 1.0, 2.0, 4.0];
    for t in [f32::NEG_INFINITY, -1.0, -0.0, 0.0, f32::NAN] {
        assert_eq!(find_interval(&x, t), 0);
    }
}

#[test]
fn binary_search_returns_each_piece_at_knots_and_between_them() {
    // Given increasing grids of odd and even lengths, when queried at knots or
    // inside pieces, then lookup returns the piece on the right of each knot.
    for len in 2..=65 {
        let x: Vec<f64> = (0..len).map(f64::from).collect();
        assert_eq!(find_interval(&x, -1.0), 0);
        for (i, pair) in x.windows(2).enumerate() {
            let &[left, right] = pair else { continue };
            assert_eq!(find_interval(&x, left), i);
            assert_eq!(find_interval(&x, f64::midpoint(left, right)), i);
            assert_eq!(find_interval(&x, f64::from_bits(right.to_bits() - 1)), i);
        }
        let last_piece = x.len() - 2;
        assert_eq!(find_interval(&x, f64::from(len - 1)), last_piece);
        assert_eq!(find_interval(&x, f64::INFINITY), last_piece);
    }
}

#[test]
fn cubic_integral_retains_nonzero_fourth_degree_term() {
    // Given p(t) = t^3 on [0, 2], when integrated over [0, 1], then the exact
    // area is 1/4; reversing the limits negates it. All numbers are dyadic.
    let x = [0.0_f64, 2.0];
    let y = [0.0, 8.0];
    let d = [0.0, 12.0];
    let c = PiecewiseCubic::new(&x, &y, &d, Extrapolate::Error).unwrap();
    assert_eq!(c.integral(0.0, 1.0).unwrap().to_bits(), 0.25_f64.to_bits());
    assert_eq!(
        c.integral(1.0, 0.0).unwrap().to_bits(),
        (-0.25_f64).to_bits()
    );
    assert_eq!(c.integral(1.0, 1.0).unwrap().to_bits(), 0.0_f64.to_bits());

    let x = [0.0_f32, 2.0];
    let y = [0.0_f32, 8.0];
    let d = [0.0_f32, 12.0];
    let c = PiecewiseCubic::new(&x, &y, &d, Extrapolate::Error).unwrap();
    assert_eq!(c.integral(0.0, 1.0).unwrap().to_bits(), 0.25_f32.to_bits());
    assert_eq!(
        c.integral(1.0, 0.0).unwrap().to_bits(),
        (-0.25_f32).to_bits()
    );
}

#[test]
fn fixture_routes_cover_grid_consumers_without_lint_exceptions() {
    // Given the generated references, when grid consumers evaluate them, then
    // every numeric and error row passes the shared oracle and scaling checks.
    fixture_routes::<f64>();
    fixture_routes::<f32>();
}

fn fixture_routes<T: ricemath_interp::Float>() {
    let points = common::replay_points::<T, _>("hermite", |c| {
        PiecewiseCubic::new(&c.x, &c.y, &c.extra, c.ext)?.eval(c.t)
    });
    let integrals = common::replay_integrals::<T, _>("hermite", |c| {
        PiecewiseCubic::new(&c.x, &c.y, &c.extra, c.ext)?.integral(c.a, c.b)
    });
    let slopes = common::replay_slopes::<T, _>("pchip", |c| {
        let mut d = vec![T::ZERO; c.x.len()];
        ricemath_interp::pchip::pchip_slopes(&c.x, &c.y, &mut d)?;
        Ok(d)
    });
    let grid = common::replay_grid2d::<T, _>("bilinear", |c| {
        ricemath_interp::bilinear::bilinear(&c.x, &c.y, &c.z, c.p, c.ext)
    });
    for report in [points, integrals, slopes, grid] {
        assert!(report.rows > report.error_rows);
        assert!(report.error_rows > 0);
        assert!(report.max_ratio <= 1.0);
    }
}
