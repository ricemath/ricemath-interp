Not caught before this row: 13; killed by this row: 7; listed as equivalent: 6 (the mutation run was not repeated here, so the kills come from reading the code and from tests that pass on the real code).

## Equivalent mutants

| Location | Mutation | Why no test can tell it apart |
|---|---|---|
| src/grid.rs `find_interval`, `n < 2` | `<` to `<=` | For `n == 2` the real code also returns 0 (`n - 2`, or the loop leaves `lo = 0`). |
| src/grid.rs `find_interval`, `t < x[0]` | `<` to `<=` | For `t == x[0]` the loop never moves `lo` (every `x[mid] > t`), so it returns 0 as well. |
| src/grid.rs `find_interval`, `t < x[0]` | `<` to `==` | For `t < x[0]` the loop also ends with `lo = 0` because every `x[mid] > t`. |
| src/grid.rs `find_interval`, `hi = n - 1` | `-` to `+` | Here `t < x[n-1]`, so `lo <= n - 2` and the search reaches `hi = n - 1` before `mid` can be `n`. |
| src/grid.rs `find_interval`, `hi = n - 1` | `-` to `/` | Same reason: the start value of `hi` is not read as a bound for `t < x[n-1]`. |
| src/pchip.rs `end_slope`, `e.abs() > 3 * m0.abs()` | `>` to `>=` | When `|e| == 3 |m0|` and the signs are equal (checked just before), `3 * m0` is the same number as `e`. |

## Killed

- akima.rs two-point slope: `akima_two_points_slope_uses_the_knot_difference`.
- bicubic.rs and bilinear.rs second `||`: `bicubic_point_right_of_grid_is_outside`, `bilinear_point_right_of_grid_is_outside`.
- cubic.rs `integral` `b < a`: `integral_of_empty_range_is_positive_zero` (the sign of zero).
- cubic.rs `part` `+` to `*`: `integral_inside_one_piece_matches_exact_value`.
- pchip.rs `sign` (both): `pchip_negative_zero_secants_give_positive_zero_slopes` (a `-0.0` secant gives `-0.0` or NaN with a wrong sign of zero).

## Timeouts

All four lines are in the `while hi - lo > 1` loop of `find_interval`. The loop has no iteration limit; only the condition `hi - lo > 1` and the move of `lo` or `hi` stop it.

- Line `while hi - lo > 1`, `-` to `+` and `>` to `>=`: when `hi == lo + 1`, `mid == lo`, `x[lo] <= t` sets `lo = lo` and the loop never ends.
- Line `let mid = lo + (hi - lo) / 2`, `+` to `*` and `/` to `%`: `mid` can equal `lo` (for example `lo = 0`), so `lo` does not move and the loop never ends.

No code is changed in this row. Location to report: src/grid.rs, `find_interval`, the `while` loop and the `mid` line (an unbounded loop if either line changes).
