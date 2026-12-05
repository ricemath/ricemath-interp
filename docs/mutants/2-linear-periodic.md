Previously not caught: 3; killed by this row: 3; equivalent: 0.

The regression tests are in `tests/mutants_2_linear_periodic.rs`, for both `f32` and `f64`.
Locations below name the current source lines; the original report used lines 299, 120, and 118.

| Location | Mutation | Observable difference and regression test |
|---|---|---|
| `src/linear.rs:306`, `Linear::integral` | `b < a` to `b <= a` | For equal finite bounds the extra negation changes positive zero to negative zero, detected by `equal_integral_bounds_return_positive_zero` through its result bits. |
| `src/periodic.rs:124`, `periodic_spline_slopes` | `m - 1` to `m / 1` | The extra back-substitution iteration multiplies the zero final super-diagonal by an unused caller buffer entry, so NaN there contaminates the slopes and changes success to `OutOfRange`, detected by `periodic_slopes_do_not_read_initial_buffer_contents`. |
| `src/spline.rs:122`, `cubic_spline_slopes` | `x[1] - x[0]` to `x[1] + x[0]` | A nonzero grid origin changes the short not-a-knot interval width and the exact line or parabola slopes, detected by `short_not_a_knot_splines_accept_translated_grids`. |

No equivalent mutations among the three reported cases. Production code is unchanged.

Additional poisoned-buffer fixture tests exercise clamped spline evaluation, integrals, and the spline solver through bicubic interpolation.

Validation: cargo-mutants 27.1.0, filtered to the three mutations and the new test target, reported **3 caught, 0 missed**; the unmutated eight tests passed in 0.42 seconds.
