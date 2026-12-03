//! Tests that kill mutants of the grid, PCHIP, cubic, Akima, bicubic and bilinear code.

mod common;

use ricemath_interp::akima::{akima_slopes, makima_slopes};
use ricemath_interp::bicubic::bicubic;
use ricemath_interp::bilinear::bilinear;
use ricemath_interp::cubic::PiecewiseCubic;
use ricemath_interp::pchip::pchip_slopes;
use ricemath_interp::{Error, Extrapolate};

#[test]
fn boundary_regressions_also_replay_reference_routes() {
    let reports = [
        common::replay_slopes::<f64, _>("pchip", |input| {
            let mut slopes = vec![0.0; input.x.len()];
            pchip_slopes(&input.x, &input.y, &mut slopes)?;
            Ok(slopes)
        }),
        common::replay_points::<f64, _>("hermite", |input| {
            PiecewiseCubic::new(&input.x, &input.y, &input.extra, input.ext)?.eval(input.t)
        }),
        common::replay_integrals::<f64, _>("hermite", |input| {
            PiecewiseCubic::new(&input.x, &input.y, &input.extra, input.ext)?
                .integral(input.a, input.b)
        }),
        common::replay_grid2d::<f64, _>("bilinear", |input| {
            bilinear(&input.x, &input.y, &input.z, input.p, input.ext)
        }),
    ];
    for report in reports {
        assert!(report.rows > 0);
        assert!(report.error_rows > 0);
        assert!(report.max_ratio <= 1.0);
    }
}

#[test]
fn akima_two_points_slope_uses_the_knot_difference() {
    // Knots not centred on 0: the slope is 4 / 2 = 2; a sum of knots would give 1.
    let (x, y) = ([1.0_f64, 3.0], [0.0, 4.0]);
    let mut d = [0.0_f64; 2];
    akima_slopes(&x, &y, &mut d).unwrap();
    assert_eq!(d, [2.0, 2.0]);
    makima_slopes(&x, &y, &mut d).unwrap();
    assert_eq!(d, [2.0, 2.0]);
}

#[test]
fn bilinear_point_right_of_grid_is_outside() {
    let (x, y, z) = ([0.0_f64, 1.0], [0.0_f64, 1.0], [0.0_f64; 4]);
    assert_eq!(
        bilinear(&x, &y, &z, [2.0, 0.5], Extrapolate::Error),
        Err(Error::OutsideGrid)
    );
    assert_eq!(
        bilinear(&x, &y, &z, [-1.0, 0.5], Extrapolate::Error),
        Err(Error::OutsideGrid)
    );
}

#[test]
fn bicubic_point_right_of_grid_is_outside() {
    let (x, y, z, s) = ([0.0_f64, 1.0], [0.0_f64, 1.0], [0.0_f64; 4], [0.0_f64; 12]);
    assert_eq!(
        bicubic(&x, &y, &z, &s, [2.0, 0.5], Extrapolate::Error),
        Err(Error::OutsideGrid)
    );
    assert_eq!(
        bicubic(&x, &y, &z, &s, [-1.0, 0.5], Extrapolate::Error),
        Err(Error::OutsideGrid)
    );
}

#[test]
fn integral_of_empty_range_is_positive_zero() {
    let (x, y, d) = ([0.0_f64, 1.0, 2.0], [0.0, 1.0, 0.0], [1.0, 0.0, -1.0]);
    let c = PiecewiseCubic::new(&x, &y, &d, Extrapolate::Error).unwrap();
    assert_eq!(c.integral(1.0, 1.0).unwrap().to_bits(), 0);
    assert_eq!(c.integral(0.5, 0.5).unwrap().to_bits(), 0);
}

#[test]
fn integral_inside_one_piece_matches_exact_value() {
    // p(u) = 1 + u + u^2 - u^3 on [0, 1]: y = [1, 2], d = [1, 0].
    let (x, y, d) = ([0.0_f64, 1.0], [1.0, 2.0], [1.0, 0.0]);
    let c = PiecewiseCubic::new(&x, &y, &d, Extrapolate::Error).unwrap();
    // exact: 0.5 + 1/8 + 1/24 - 1/64 = 125/192
    assert!((c.integral(0.0, 0.5).unwrap() - 125.0 / 192.0).abs() < 1e-15);
    // exact: 1 + 1/2 + 1/3 - 1/4 = 19/12
    assert!((c.integral(0.0, 1.0).unwrap() - 19.0 / 12.0).abs() < 1e-15);
}

#[test]
fn pchip_negative_zero_secants_give_positive_zero_slopes() {
    // Every secant underflows to -0.0; the sign of zero is 0, so each slope is +0.0.
    let x = [0.0_f64, 1e300, 2e300, 3e300];
    let y = [0.0_f64, -1e-300, -2e-300, -3e-300];
    let mut d = [1.0_f64; 4];
    pchip_slopes(&x, &y, &mut d).unwrap();
    for v in d {
        assert_eq!(v.to_bits(), 0);
    }
    // mixed zero signs: -0.0 then +0.0
    let y2 = [0.0_f64, -1e-300, -1e-300, -1e-300];
    pchip_slopes(&x, &y2, &mut d).unwrap();
    // interior slopes only: an end slope keeps the sign of its zero
    assert_eq!([d[1].to_bits(), d[2].to_bits()], [0, 0]);
}

#[test]
fn pchip_underflow_at_end_limiter_preserves_positive_zero() {
    // With equal widths of 2, the first secant rounds to -0, the next to
    // -MIN_SUBNORMAL, and the positive end estimate rounds to +0.
    let tiny = f64::from_bits(1);
    let mut d = [1.0_f64; 3];
    pchip_slopes(&[0.0, 2.0, 4.0], &[0.0, -tiny, -3.0 * tiny], &mut d).unwrap();
    assert_eq!(d[0].to_bits(), 0);

    let tiny = f32::from_bits(1);
    let mut d = [1.0_f32; 3];
    pchip_slopes(&[0.0, 2.0, 4.0], &[0.0, -tiny, -3.0 * tiny], &mut d).unwrap();
    assert_eq!(d[0].to_bits(), 0);
}
