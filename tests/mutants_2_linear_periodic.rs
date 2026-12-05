//! Regression tests for integral signs, periodic scratch data, and spline origins.
mod common;

use ricemath_interp::grid::Extrapolate;
use ricemath_interp::linear::Linear;
use ricemath_interp::periodic::periodic_spline_slopes;
use ricemath_interp::spline::{EndCondition, cubic_spline_slopes};
use ricemath_interp::{Error, Float, PiecewiseCubic};

fn poisoned_clamped_slopes<T: Float>(c: &common::Input<T>) -> Result<Vec<T>, Error> {
    let mut d = vec![T::from_f64(f64::NAN); c.x.len()];
    cubic_spline_slopes(
        &c.x,
        &c.y,
        EndCondition::Clamped {
            left: c.extra[0],
            right: c.extra[1],
        },
        &mut vec![T::from_f64(f64::NAN); c.x.len()],
        &mut d,
    )?;
    Ok(d)
}

macro_rules! regressions {
    ($module:ident, $float:ty) => {
        mod $module {
            use super::*;

            #[test]
            fn equal_integral_bounds_return_positive_zero() {
                // Given equal finite limits, when integrated, then the zero has no sign bit.
                let x: [$float; 3] = [0.0, 1.0, 2.0];
                let y = [1.0, -1.0, 2.0];
                let zero: $float = 0.0;
                for rule in [Extrapolate::Error, Extrapolate::EndPiece] {
                    let line = Linear::new(&x, &y, rule).unwrap();
                    for t in [-0.0, 0.0, 0.5, 1.0, 2.0] {
                        assert_eq!(line.integral(t, t).unwrap().to_bits(), zero.to_bits());
                    }
                    if rule == Extrapolate::EndPiece {
                        for t in [-1.0, 3.0] {
                            assert_eq!(line.integral(t, t).unwrap().to_bits(), zero.to_bits());
                        }
                    }
                }
            }

            #[test]
            fn periodic_slopes_do_not_read_initial_buffer_contents() {
                // Given poisoned caller buffers, when solved, then fixture slopes still hold.
                for (work_seed, slope_seed) in [
                    (<$float>::NAN, 0.0),
                    (0.0, <$float>::NAN),
                    (<$float>::NAN, <$float>::NAN),
                    (<$float>::INFINITY, <$float>::NEG_INFINITY),
                ] {
                    let report = common::replay_slopes::<$float, _>("spline_periodic", |c| {
                        let mut work = vec![work_seed; 2 * c.x.len()];
                        let mut d = vec![slope_seed; c.x.len()];
                        periodic_spline_slopes(&c.x, &c.y, &mut work, &mut d)?;
                        Ok(d)
                    });
                    assert!(report.rows > report.error_rows);
                }
            }

            #[test]
            fn spline_consumers_do_not_read_initial_buffer_contents() {
                // Given poisoned spline buffers, when evaluated, then fixture results hold.
                let points = common::replay_points::<$float, _>("spline_clamped", |c| {
                    let d = poisoned_clamped_slopes(c)?;
                    PiecewiseCubic::new(&c.x, &c.y, &d, c.ext)?.eval(c.t)
                });
                let integrals = common::replay_integrals::<$float, _>("spline_clamped", |c| {
                    let d = poisoned_clamped_slopes(c)?;
                    PiecewiseCubic::new(&c.x, &c.y, &d, c.ext)?.integral(c.a, c.b)
                });
                // Bicubic interpolation calls the spline solver on both grid axes.
                let grid = common::replay_grid2d::<$float, _>("bicubic", |c| {
                    let mut d = vec![<$float>::NAN; 3 * c.x.len() * c.y.len()];
                    let mut work = vec![<$float>::NAN; 3 * c.x.len().max(c.y.len())];
                    ricemath_interp::bicubic::bicubic_slopes(&c.x, &c.y, &c.z, &mut work, &mut d)?;
                    ricemath_interp::bicubic::bicubic(&c.x, &c.y, &c.z, &d, c.p, c.ext)
                });
                for report in [points, integrals, grid] {
                    assert!(report.rows > report.error_rows);
                }
            }

            #[test]
            fn short_not_a_knot_splines_accept_translated_grids() {
                // Given nonzero grid origins, when solved, then exact line/parabola slopes hold.
                for origin in [-4.0, 2.0] {
                    let x: [$float; 3] = [origin, origin + 1.0, origin + 3.0];
                    let mut work = [0.0; 3];
                    let mut line_d = [0.0; 2];
                    // A line rising from 1 to 3 in one unit has slope 2 at both ends.
                    cubic_spline_slopes(
                        &x[..2],
                        &[1.0, 3.0],
                        EndCondition::NotAKnot,
                        &mut work,
                        &mut line_d,
                    )
                    .unwrap();
                    assert_eq!(line_d, [2.0; 2]);

                    // y = (x - origin)^2 has derivative 2(x - origin).
                    let mut parabola_d = [0.0; 3];
                    cubic_spline_slopes(
                        &x,
                        &[0.0, 1.0, 9.0],
                        EndCondition::NotAKnot,
                        &mut work,
                        &mut parabola_d,
                    )
                    .unwrap();
                    assert_eq!(parabola_d, [0.0, 2.0, 6.0]);
                }
            }
        }
    };
}

regressions!(f32, f32);
regressions!(f64, f64);
