//! The replay helpers reject wrong results: each test gives them a broken function and expects
//! the panic with the list of failed rows.

mod common;

use ricemath_interp::{Error, Extrapolate, Linear, PiecewiseCubic, find_interval};

#[test]
#[should_panic(expected = "failed rows")]
fn a_value_off_by_a_small_factor_fails() {
    common::replay_points::<f64, _>("linear", |c| {
        let [v, d1] = Linear::new(&c.x, &c.y, c.ext)?.eval(c.t)?;
        Ok([v * (1.0 + 1e-12), d1, 0.0])
    });
}

#[test]
#[should_panic(expected = "failed rows")]
fn a_value_off_in_f32_fails() {
    common::replay_points::<f32, _>("hermite", |c| {
        let [v, d1, d2] = PiecewiseCubic::new(&c.x, &c.y, &c.extra, c.ext)?.eval(c.t)?;
        Ok([v, d1 * (1.0 + 1e-4), d2])
    });
}

#[test]
#[should_panic(expected = "failed rows")]
fn a_missing_check_fails() {
    // A value for every row: the error rows fail.
    common::replay_points::<f64, _>("linear", |c| {
        let line = Linear::new(&c.x, &c.y, c.ext)
            .or_else(|_| Linear::new(&[0.0, 1.0], &[0.0, 1.0], Extrapolate::EndPiece))?;
        let [v, d1] = line.eval(c.t).unwrap_or([0.0, 0.0]);
        Ok([v, d1, 0.0])
    });
}

#[test]
#[should_panic(expected = "failed rows")]
fn the_left_piece_at_a_knot_fails() {
    // The second derivative of the piece on the left at an interior knot breaks the rule.
    common::replay_points::<f64, _>("hermite", |c| {
        let cubic = PiecewiseCubic::new(&c.x, &c.y, &c.extra, c.ext)?;
        let r = cubic.eval(c.t)?;
        let i = find_interval(&c.x, c.t);
        if i > 0 && c.t.partial_cmp(&c.x[i]) == Some(core::cmp::Ordering::Equal) {
            let j = i - 1..i + 1;
            let left = PiecewiseCubic::new(&c.x[j.clone()], &c.y[j.clone()], &c.extra[j], c.ext)?;
            return Ok([r[0], r[1], left.eval(c.t)?[2]]);
        }
        Ok(r)
    });
}

#[test]
#[should_panic(expected = "failed rows")]
fn a_wrong_integral_fails() {
    common::replay_integrals::<f64, _>("hermite", |c| {
        let cubic = PiecewiseCubic::new(&c.x, &c.y, &c.extra, c.ext)?;
        // the trapezoid rule on the knots: not the integral of the cubic
        let lin = Linear::new(&c.x, &c.y, c.ext)?;
        cubic.integral(c.a, c.b)?;
        lin.integral(c.a, c.b)
    });
}

#[test]
#[should_panic(expected = "failed rows")]
fn a_fixed_threshold_fails_the_scale_rule() {
    // A slope set to 0 below a fixed size: wrong for the tiny data, and not scale-free.
    common::replay_points::<f64, _>("hermite", |c| {
        let d: Vec<f64> = c
            .extra
            .iter()
            .map(|&v| if v.abs() < 1e-9 { 0.0 } else { v })
            .collect();
        PiecewiseCubic::new(&c.x, &c.y, &d, c.ext)?.eval(c.t)
    });
}

#[test]
fn the_error_code_text() {
    assert_eq!(
        common::code(&Error::NotIncreasing {
            name: "x",
            index: 2
        }),
        "NotIncreasing:x:2"
    );
    assert_eq!(common::code(&Error::OutsideGrid), "OutsideGrid");
    assert_eq!(
        common::code(&Error::OutOfRange { name: "d" }),
        "OutOfRange:d"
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
    let report = common::replay_grid2d::<f64, _>("bilinear", |c| {
        ricemath_interp::bilinear::bilinear(&c.x, &c.y, &c.z, c.p, c.ext)
    });
    assert!(report.rows > report.error_rows && report.max_ratio <= 1.0);
}
