Not caught before this row: 13; killed by this row: 7; listed as equivalent: 6.

## Assigned mutants

Locations below use the current source lines; the work packet used earlier line numbers.
Tests are in `tests/mutants_1_grid_pchip.rs`.

| Location | Mutation | Outcome and checkable reason |
|---|---|---|
| `src/akima.rs:132`, two-point `slopes` denominator | `-` to `+` | Killed by `akima_two_points_slope_uses_the_knot_difference`: the line through (1, 0) and (3, 4) has slope 2. |
| `src/bicubic.rs:177:50`, `bicubic` range check | `||` to `&&` | Killed by `bicubic_point_right_of_grid_is_outside`: a point outside x alone must return `OutsideGrid`. |
| `src/bilinear.rs:68:50`, `bilinear` range check | `||` to `&&` | Killed by `bilinear_point_right_of_grid_is_outside`: a point outside x alone must return `OutsideGrid`. |
| `src/cubic.rs:377`, `integral`, `b < a` | `<` to `<=` | Killed by `integral_of_empty_range_is_positive_zero`: equal finite limits subtract identical antiderivative values to give +0, whereas negation gives -0. |
| `src/pchip.rs:96`, `sign`, `v > ZERO` | `>` to `>=` | Killed by `pchip_negative_zero_secants_give_positive_zero_slopes`: treating zero secants as positive bypasses the interior zero-slope branch. |
| `src/pchip.rs:98`, `sign`, `v < ZERO` | `<` to `<=` | Killed by `pchip_negative_zero_secants_give_positive_zero_slopes`: treating negative zero secants as negative bypasses the interior zero-slope branch. |
| `src/pchip.rs:109`, `end_slope` magnitude limit | `>` to `>=` | Killed by `pchip_underflow_at_end_limiter_preserves_positive_zero`: an end estimate that rounds to +0 differs in bits from `3 * m0` when `m0` is -0. |

The endpoint regression uses equal interval widths of 2 and values 0, -q, -3q,
where q is the least positive subnormal of the float type. The first secant
rounds to -0, the second is -q, and the end estimate rounds to +0.
Both f32 and f64 are checked. Equality of magnitudes does not establish equality
of signed-zero bits.

## Equivalent mutants

| Location | Mutation | Code fact that makes it equivalent |
|---|---|---|
| `src/cubic.rs:405`, `part`, `TWO + TWO` | `+` to `*` | Both 2 + 2 and 2 * 2 are exactly 4 for both sealed float types. |
| `src/grid.rs:156:10`, `find_interval`, `n < 2` | `<` to `<=` | For a two-point increasing grid every return path also returns interval 0. |
| `src/grid.rs:156:19`, `find_interval`, `t < x[0]` | `<` to `<=` | At the first knot every searched midpoint is to its right, leaving `lo` at 0. |
| `src/grid.rs:156:19`, `find_interval`, `t < x[0]` | `<` to `==` | Below the first knot every searched midpoint is to its right, leaving `lo` at 0 even without the early return. |
| `src/grid.rs:162`, `find_interval`, `hi = n - 1` | `-` to `+` | Starting at `hi = n + 1` still gives a valid first midpoint for n >= 2, and the last knot is an upper sentinel because the preceding guard excludes `t >= x[n-1]`. |
| `src/grid.rs:162`, `find_interval`, `hi = n - 1` | `-` to `/` | Starting at `hi = n / 1 = n` preserves the same upper sentinel and hence the same interval. |

For either enlarged upper bound, NaN comparisons are false and the upper bound
shrinks to 1 with `lo = 0`, preserving the documented NaN result.
The empty and singleton grids return before any indexing.

## Timeouts

| Current location | Mutation | Iteration limit and nontermination witness |
|---|---|---|
| `src/grid.rs:163`, `while hi - lo > 1` | `-` to `+` | No iteration limit: for grid [0, 1] and t = 0, midpoint 0 repeatedly sets `lo` to itself. |
| `src/grid.rs:163`, `while hi - lo > 1` | `>` to `>=` | No iteration limit: the same two-point input repeats with `hi - lo == 1`. |
| `src/grid.rs:164`, midpoint | `+` to `*` | No iteration limit: for grid [0, 1, 2] and t = 0, `lo = 0` makes every midpoint 0. |
| `src/grid.rs:164`, midpoint | `/` to `%` | No iteration limit: the same three-point input gives midpoint `0 + 2 % 2 = 0` repeatedly. |

These are mutation-induced unbounded loops; production code remains unchanged.

## Validation

The six-file sweep was attempted twice and found 601 mutants; the initial
unmutated baseline passed. Both sweeps were interrupted because their observed
build/test cost would exceed the session budget. A complete six-file sweep
remains unverified.

A filtered cargo-mutants 27.1.0 run tested all thirteen assigned mutations with
the full default test suite in four minutes: **7 caught, 6 missed**, with no
timeouts or unviable mutations. Every missed mutation is in the equivalent
table above. In particular, the endpoint limiter mutation is caught, while
the `TWO + TWO` mutation survives. The filtered run exits 2 because equivalents
are reported as missed.

The eight regression tests pass in under one second together, including fixture
replays. The endpoint signed-zero regression checks both f32 and f64.

`tools/gate.sh` exits 0 with last line `GATE GREEN`. The run sets
`XDG_CACHE_HOME` and `GOLANGCI_LINT_CACHE` to directories under `target/`
because the default staticcheck cache is read-only in this checkout.
No production source, fixture, dependency, or lint exception is changed.
