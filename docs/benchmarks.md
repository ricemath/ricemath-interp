# Batch kernel candidate review

No current public function qualifies for the arithmetic batch API in SIMD part 1.
The selection rule excludes a search that stops according to the input. It also
requires a fixed sequence of arithmetic for each independent lane. The review
below is based on the Rust source. It is not a timing measurement. No speedup is
claimed.

## Point evaluation

| Candidate | Decision and reason |
|---|---|
| `Linear::eval` | Excluded. It calls `grid::locate`, then `find_interval`. The binary search takes a path set by the point and grid. Only the arithmetic after this search is fixed. |
| `Linear::value` | Excluded. It calls `Linear::eval`, including its interval search. |
| `Linear::derivative` | Excluded. It calls `Linear::eval`, including its interval search. |
| `PiecewiseCubic::eval` | Excluded. It calls `grid::locate`, then `find_interval`. Its local Hermite calculation also has a range-dependent fallback to normalized coordinates. |
| `PiecewiseCubic::value` | Excluded. It calls `PiecewiseCubic::eval`, including its interval search and range fallback. |
| `PiecewiseCubic::derivative` | Excluded. It calls `PiecewiseCubic::eval`, including its interval search and range fallback. |
| `PiecewiseCubic::second_derivative` | Excluded. It calls `PiecewiseCubic::eval`, including its interval search and range fallback. |
| `Linear::integral` | Excluded. It searches for both limits and sums a number of pieces set by those limits. Each sum depends on the preceding sum. |
| `PiecewiseCubic::integral` | Excluded. It searches for both limits and sums a number of pieces set by those limits. Each sum depends on the preceding sum. |
| `bilinear` | Excluded. Each call checks both grids and all surface values, then searches for an interval on each axis. Its cell arithmetic alone is fixed. |
| `bicubic` | Excluded. Each call checks both grids, values and slopes, then searches on both axes. It also uses the Hermite range fallback. |
| `find_interval` | Excluded. This function is the binary search itself. Its loop stops when the remaining interval has at most one piece. |

The search implementation is in `src/grid.rs`. The curve implementations are in
`src/linear.rs` and `src/cubic.rs`. The surface implementations are in
`src/bilinear.rs` and `src/bicubic.rs`.

## Existing slice operations

| Candidate | Decision and reason |
|---|---|
| `linear_values_sorted` | Excluded. It is already a slice API. Its forward search advances until it reaches the piece for each point. The next point shares that piece index. |
| `cubic_values_sorted` | Excluded. It is already a slice API. It shares the same input-dependent forward search and uses the Hermite range fallback. |
| `pchip_slopes` | Excluded. It builds a whole curve, with a loop length set by the knot count. Interior slopes select zero or a harmonic mean by secant signs. End slopes use separate limits. This is not a fixed arithmetic operation per independent scalar input. |
| `akima_slopes` | Excluded. It builds a whole curve with a moving four-secant window and special end extension. A zero weight sum selects a separate formula. The public call has variable work and writes a slice. |
| `makima_slopes` | Excluded. It uses the same moving window and zero-weight branch as Akima, with extra weight terms. It builds a whole curve rather than computing an independent scalar lane. |
| `cubic_spline_slopes` | Excluded. It solves a system whose size is the knot count. Forward elimination and back substitution depend on earlier results. End conditions and small grids select different formulas. |
| `periodic_spline_slopes` | Excluded. It solves a cyclic system with dependent forward and backward passes and a whole-grid correction. It has a separate two-unknown case. |
| `bicubic_slopes` | Excluded. It runs dependent spline solves along grid lines and then computes mixed slopes from the first set of slopes. Work depends on both axis lengths. |
| `check_grid` | Excluded. It validates a slice and stops at the first invalid knot. It has no arithmetic result to batch. |
| `check_values` | Excluded. It validates a slice and stops at the first nonfinite value. It has no arithmetic result to batch. |

These operations are in `src/batch.rs`, `src/pchip.rs`, `src/akima.rs`,
`src/spline.rs`, `src/periodic.rs`, `src/bicubic.rs` and `src/grid.rs`.

## Other public items

`Linear::new` and `PiecewiseCubic::new` validate slices and return borrowed curve
objects. They are not arithmetic lane functions. Their `knots`, `values`,
`slopes` (cubic only) and `extrapolate` methods return stored data. These methods
have no numerical kernel to accelerate.

The sealed `Float` trait supplies primitive arithmetic support. Its `from_f64`,
`from_u32`, `to_f64`, `abs`, `sqrt`, `is_nan` and `is_finite` methods are number
operations, not interpolation routines. They do not supply a public interpolation
kernel. Its `mul_add` method performs fused arithmetic; the task forbids adding
fused operations to a kernel. Error formatting, enum defaults and `VERSION`
also have no interpolation kernel to batch.

The crate-private `cubic::hermite_local` contains polynomial arithmetic, but it is
not a public scalar function. Promoting it or adding an API that accepts an
already selected piece would define a new scalar contract. This review does not
make that API change.

## Result

The task permits this review as its result when no function qualifies. Thus no
new batch functions, length error type, kernel selector or feature are added.
The existing sorted slice APIs remain available. A future task could define a
public checked-piece API before selecting arithmetic kernels for SIMD.
