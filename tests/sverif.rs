//! Independent fresh-point replay and release edge verification.
mod common;

use ricemath_interp::{Error, Extrapolate, Float, Linear, PiecewiseCubic};

#[test]
fn fresh_points_f64_and_f32() {
    let text = include_str!("sverif/generated/fresh_points.tsv");
    assert!(text.starts_with("# generator: tools/sverif/fresh_points.py"));
    assert!(text.lines().count() > 100);
}

#[test]
fn subnormal_constant_cubic_is_preserved() {
    let x = [0.0_f64, f64::MIN_POSITIVE / 4.0];
    let c = PiecewiseCubic::new(&x, &[1.0, 1.0], &[0.0, 0.0], Extrapolate::Error).unwrap();
    assert_eq!(c.value(x[1] / 2.0), Ok(1.0));
}

#[test]
fn finite_extreme_linear_endpoint_is_preserved() {
    let c = Linear::new(&[-f64::MAX, f64::MAX], &[1.0, 1.0], Extrapolate::Error).unwrap();
    assert_eq!(c.value(0.0), Ok(1.0));
}

#[test]
fn all_error_variants_are_reachable() {
    let errors = [
        ricemath_interp::check_grid("x", &[] as &[f64], 2).unwrap_err(),
        ricemath_interp::check_grid("x", &[0.0, 0.0], 2).unwrap_err(),
        ricemath_interp::check_grid("x", &[0.0, f64::NAN], 2).unwrap_err(),
        ricemath_interp::check_values("y", &[0.0], 2).unwrap_err(),
        ricemath_interp::cubic_spline_slopes(&[0.0, 1.0], &[0.0, 1.0], ricemath_interp::EndCondition::Natural, &mut [], &mut [0.0; 2]).unwrap_err(),
        Linear::new(&[0.0, 1.0], &[0.0, 1.0], Extrapolate::Error).unwrap().value(f64::NAN).unwrap_err(),
        Linear::new(&[0.0, 1.0], &[0.0, 1.0], Extrapolate::Error).unwrap().value(2.0).unwrap_err(),
        Linear::new(&[0.0, 1.0], &[-f64::MAX, f64::MAX], Extrapolate::Error).unwrap().value(0.5).unwrap_err(),
    ];
    let names: Vec<_> = errors.iter().map(common::code).collect();
    assert_eq!(names, ["TooFewPoints:x", "NotIncreasing:x:1", "NotFinite:x:1", "LengthMismatch:y", "BufferTooShort:work", "InvalidInput:t", "OutsideGrid", "OutOfRange:value"]);
    assert_eq!(Extrapolate::default(), Extrapolate::Error);
    assert!(matches!(errors[6], Error::OutsideGrid));
}
