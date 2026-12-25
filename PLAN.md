# PLAN: ricemath-interp

Status 2026-11-30: all rows of release 0.1 are done; the owner resolves the release decisions and publishes.
Row keys below use their tails (the service adds the project prefix `INTERP-`).
Nothing is published. Plan source: the owner's `ricemathplan` directory (domains/num-numerics-core.md row
NUM-5, 04-licensing-and-provenance.md, 14-citations-and-validation.md, 10-catalog-strategy.md).

## Scope of release 0.1

Interpolation for `f32` and `f64` through a sealed `Float` trait, with no allocation:

- 1-D on a strictly increasing grid: linear (`Linear`, seed); the cubic in Hermite form (`PiecewiseCubic`,
  seed: value, first and second derivative, definite integral); the slopes of the cubic spline with the end
  conditions not-a-knot, natural, clamped and second derivative given (`cubic_spline_slopes`) and periodic
  (`periodic_spline_slopes`); PCHIP (`pchip_slopes`); Akima 1970 and makima (`akima_slopes`,
  `makima_slopes`); evaluation at many sorted points (`cubic_values_sorted`, `linear_values_sorted`).
- A rule for points outside the grid: `Extrapolate::Error` (the default) or `Extrapolate::EndPiece`.
- 2-D on a rectilinear grid: `bilinear`; `bicubic_slopes` and `bicubic` (the tensor product of the
  not-a-knot cubic spline).

Owner rules: licence `MIT OR Apache-2.0`, copyright holder Kevin J. Rice; all math that is not exact in IEEE
754 arithmetic through `libm`; `no_std` with the default feature `std`; no allocation; no unsafe code;
`publish = false` until the owner publishes; no dependency on another ricemath crate.

Cuts of the plan row NUM-5, written here as the plan asks:

- NUM-5 names B-splines and smoothing splines (Dierckx/FITPACK methods). They are later work. FITPACK and de
  Boor were not read (`read: none`).
- NUM-5 names N-D regular grids. Release 0.1 has 2-D only (bilinear, bicubic). The Rust crate has linear and nearest lookup for 1 to 8 axes and tricubic for 3 axes (`docs/expansion/grids-in-3-and-more-dimensions-rs.md`); the other languages are later.
- NUM-5 names scattered data (RBF, natural neighbour). The Rust crate has RBF and inverse-distance weighting (`docs/expansion/scattered-points-rs.md`); natural neighbour and the other languages are later.
- AAA rational approximation (fit and evaluation) is in the Rust crate (`docs/expansion/aaa-rational-approximation.md`); its poles function and the other languages are later.
- Added (not in NUM-5): evaluation at many sorted points with one forward walk (the batch API that
  15-hardware-targets.md asks for, scalar only).

Later, not in 0.1: AAA rational approximation (poles function and other languages; fit and evaluation are in the Rust crate: `ricemath_interp::aaa`); periodic B-spline interpolation (B-splines of degree 0 to 7 are in the Rust crate: `docs/expansion/b-splines-rs.md`; the cubic smoothing splines are in the Rust crate too: `docs/expansion/smoothing-splines-rs.md`); natural-neighbour interpolation (RBF and inverse-distance weighting are in the Rust crate); monotone 2-D
methods; the upstream families Krogh and Lagrange interpolators, the barycentric class FloaterHormannInterpolator (its functions are in the Rust crate: `docs/expansion/floater-hormann-rational.md`; no class added), approximate_taylor_polynomial and pade (rational and polynomial interpolation; classified later, not in 0.1, no function added); 2-D integrals; the inverse problem (the point for a given value); SIMD batch paths; the Python package
(its own repository), other languages; the platform matrix of the owner decision of 2026-11-28 (a
row of its own after 0.1).

## Design points

| # | Point |
|---|---|
| I1 | A sealed trait `Float`, implemented for `f32` and `f64` only: constants (`ZERO`, `ONE`, `TWO`, `THREE`, `HALF`, `EPSILON`, `MIN_POSITIVE`, `MAX`, `MANTISSA_DIGITS`), conversions (`from_f64`, `from_u32`, `to_f64`), `abs`, `sqrt` and `mul_add` (libm), `is_nan`, `is_finite`. The methods of 0.1 need only `+ - * /`, `abs` and comparisons. |
| I2 | No allocation. The caller gives every slice. A slope routine writes the slopes `d` (length `n`) and takes a work slice: `cubic_spline_slopes` `work.len() >= n`, `periodic_spline_slopes` `>= 2 n`, `bicubic_slopes` `>= 3 max(nx, ny)` and `slopes.len() == 3 nx ny`; PCHIP, Akima and makima need no work slice. `PiecewiseCubic` and `Linear` borrow the slices. |
| I3 | `Error` (`#[non_exhaustive]`, `Display`, `core::error::Error`, `Copy`, `Eq`): `TooFewPoints { name, count, needed }`, `NotIncreasing { name, index }`, `NotFinite { name, index }`, `LengthMismatch { name, expected, got }`, `BufferTooShort { name, needed, got }`, `InvalidInput { name, reason }`, `OutsideGrid`, `OutOfRange { name }`. The fixtures write an error as `Kind:name[:index]` (see `tests/common/mod.rs`, `code`). |
| I4 | The order of the checks: the grid (`check_grid`: count, then for each index from 0 finite and greater than the point before), the values (`check_values`: length, then finite), the given slopes or end values, the output slice length, the work slice length, then the method. The first bad input names the error. |
| I5 | The piece of a point (`find_interval`, binary search): `x_i <= t < x_(i+1)` gives `i`, so an interior knot belongs to the piece on its right (it gives the second derivative there); `t >= x_(n-1)` gives the last piece; `t < x_0` the first. A point is checked first (finite, else `InvalidInput` with the name `t`, `a`, `b` or `p`), then the outside rule (`Extrapolate::Error`: `OutsideGrid` for a point outside `[x_0, x_(n-1)]`; `EndPiece`: the end polynomial continues). The periodic spline also continues its end piece outside (scipy continues a periodic spline periodically by default: a different rule). |
| I6 | Every 1-D cubic method computes only the slopes `d_i`; `PiecewiseCubic` evaluates. On a piece, `h = x_(i+1) - x_i`, `u = t - x_i`, `delta = (y_(i+1) - y_i)/h`, `c2 = (3 delta - 2 d_i - d_(i+1))/h`, `c3 = (d_i + d_(i+1) - 2 delta)/(h h)`; value `y_i + u (d_i + u (c2 + u c3))` (the local form keeps its accuracy far from the origin: the generator proves that the cubic in powers of `t` about 0 misses the tolerance of 20 rows); the integral of a whole piece `h (y_i + y_(i+1))/2 + h h (d_i - d_(i+1))/12`, of a part the antiderivative in Horner form. `eval`, `value`, `derivative` and `second_derivative` share one calculation, so each gives `OutOfRange` when one of the three results is not finite. |
| I7 | Cubic splines: the slopes solve a tridiagonal system (C2 at each interior knot) with the end rows of the spec, by the Thomas algorithm without pivots. not-a-knot: 2 points give the line, 3 points the parabola through the points; 4 or more use the end rows in the scaled form `(h_0 + 2 hs) (h_1/hs) s_0 + h_0 (h_0/hs) s_1` (the form `(..) h_1 s_0/hs` overflows in `f32` for case 07). Periodic: `y_0 == y_(n-1)` exactly (else `InvalidInput` y), at least 3 points, `d_(n-1) = d_0`, the cyclic system by Cramer's rule (2 unknowns) or Sherman-Morrison (3 or more). |
| I8 | PCHIP: the Fritsch-Carlson monotone slopes with the weighted harmonic mean of Fritsch and Butland at interior knots (0 where the secants change sign or one is 0), and the three-point end formula with two limits (0 when its sign differs from the end secant; `3 m_0` when the first two secants change sign and it is larger than `3 |m_0|`). This is the end rule of scipy `PchipInterpolator`; route X found no difference. |
| I9 | Akima and makima: both are in 0.1. The two extra secants at each end by linear extension; the weights as in the specs; `d_i = m_(i-1) + (w2/(w1 + w2)) (m_i - m_(i-1))` (the form `(w1 m_(i-1) + w2 m_i)/(w1 + w2)` overflows in `f32` for case 07); `w1 + w2 = 0` exactly gives the mean of the two secants. scipy uses a relative threshold `1e-9` for "zero" instead: a different rule that no fixture case meets. |
| I10 | 2-D: `z[i * ny + j]` is the value at `(x_i, y_j)` (row-major). Bilinear: the closed form of the spec. Bicubic: the tensor product of the not-a-knot cubic spline (not Catmull-Rom): node slopes `zx`, `zy`, `zxy` from 1-D splines, then the bicubic Hermite patch by the 1-D Hermite form along x on two edges and along y between them. The result of both is `[value, dz/dx, dz/dy]`. scipy `RegularGridInterpolator(method='cubic')` differs from this tensor spline (measured on case 06); route X uses `RectBivariateSpline(kx=3, ky=3, s=0)`, which agrees. |
| I11 | Range rule: a computed slope that is not finite gives `OutOfRange` with the name `d` (`slopes` for bicubic); a result that is not finite gives `OutOfRange` with the name `value`. The `f32` case 11 (values 1e36 on a step of 1e-5) makes every slope method give `OutOfRange` d; the `f32` case 07 gives one integral `OutOfRange` value. The generator leaves out (and counts: 49) each row within a factor 100 of the largest finite value, and refuses a scale below 1024 times the smallest normal value of the type. |
| I12 | Fixtures (`tests/fixtures/`): `slopes.tsv` (the slopes of each slope method), `points.tsv` (value, d1, d2 at points, both outside rules), `integrals.tsv`, `grid2d.tsv`, and the `_f32` files (inputs rounded to `f32` first). Routes. O: exact rational arithmetic of the defining equations (`fractions.Fraction`; the splines by dense elimination of the C2 and end conditions, not by the tridiagonal rows). S: mpmath at 60 digits by other equations (the moment form of the spline systems with `lu_solve`, the Hermite basis, a 3-point Gauss-Legendre rule on each piece, nested 1-D splines for bicubic); the generator fails when O and S differ by more than 1e-40 times the scale. X: scipy 1.16 in double, a coarse check (1e-9) inside the generator; 2,342 checks agreed, none differed (bicubic grids with fewer than 4 points on an axis are not run). P: properties, checked by `tests/common/mod.rs` on every row (the scale rule for values and for positions, the error rows) and by the property of each spec in the test file of its row. |
| I13 | Tolerance: a row checks `|y - o| <= k eps scale` with the scales of the fixture header (`s0` covers the size of the terms of the local form, `max(h, |t - x_i|) max(|d_i|, |d_(i+1)|)`). `k` is a power of two, at least 64 and 8 times the largest error of the float mirror (numpy, same type) of `tools/oracle/methods.py`. The largest `k` is 8192 (periodic, f64, far outside the grid). A trial implementation written from the stub docs (outside this repository) replayed every fixture row of every planned item with f64 and f32; the largest error was 0.13 of the tolerance. A row may NOT change a fixture: see `AGENTS.md` section 2 item 3 for the line that the commit message holds when a tolerance cannot be reached. |
| I14 | One public module per row, declared in the seed. A stub holds only its doc (row, signatures, spec names, input checks, the Python function to follow). Only the seed items are re-exported at the crate root now; the report row adds the other re-exports, so no item row edits `src/lib.rs`. `crate::error::all_finite` allows dead code until the slope rows use it; the report row removes that attribute. No dev-dependency. `tests/common/mod.rs` switches off `dead_code` for itself only. |

## Input rules

| # | Rule | Error |
|---|---|---|
| R1 | A 1-D grid has at least 2 points (periodic: 3); a 2-D grid at least 2 on each axis. | `TooFewPoints` with `x` or `y` |
| R2 | Every knot is finite and greater than the knot before it. | `NotFinite`, `NotIncreasing` with the index |
| R3 | `y` (and the given slopes `d`, and `z`) have the length of the grid and are finite. | `LengthMismatch`, `NotFinite` |
| R4 | The end values of `Clamped` and `SecondDerivative` are finite. | `InvalidInput` end |
| R5 | Periodic: `y_0 == y_(n-1)` exactly. | `InvalidInput` y |
| R6 | An output slice has the stated length; a work slice at least the stated length. | `LengthMismatch` d, slopes, out; `BufferTooShort` work |
| R7 | A point is finite; with `Extrapolate::Error` it is inside the grid. | `InvalidInput` t, a, b, p; `OutsideGrid` |

## Rows

| Row (key tail) | Content | Depends on |
|---|---|---|
| seed | Shared API, `PiecewiseCubic`, `Linear`, `EndCondition`, oracle, fixtures, stubs, specs, gate | - |
| CUBIC-SPLINE-SLOPES-FOUR-END-CONDITIONS | `spline`: cubic_spline_slopes | - |
| PERIODIC-CUBIC-SPLINE-SLOPES | `periodic`: periodic_spline_slopes | - |
| PCHIP-MONOTONE-SLOPES | `pchip`: pchip_slopes | - |
| AKIMA-AND-MAKIMA-SLOPES | `akima`: akima_slopes, makima_slopes | - |
| SORTED-BATCH-EVALUATION | `batch`: cubic_values_sorted, linear_values_sorted | - |
| BILINEAR-ON-A-RECTILINEAR-GRID | `bilinear`: bilinear | - |
| BICUBIC-TENSOR-SPLINE-ON-A-GRID | `bicubic`: bicubic_slopes, bicubic | spline row |
| ROOT-RE-EXPORTS-AND-VALIDATION-REPORT | Root re-exports, the dead-code attribute, `examples/validation_report.rs`, `docs/validation-report.json`, gate step | the seven rows above |
| RELEASE-0-1-DRY-RUN | README item table, CHANGELOG, PLAN status, version 0.1.0, `docs/release-checklist-0.1.md` (the owner publishes) | report row |
| C-LIBRARY-1 to -7 | C library `capi/`: C functions for every public function in f64 and f32, header, C test, fixture replay through C, thread test, docs/c-api.md | RELEASE-0-1-DRY-RUN |
| WASM-1 to -5 | WebAssembly module `wasm/` with a plain C ABI, JavaScript wrapper `wasm/js/` with `.d.ts`, types check, fixture replay under Node with equal bits, docs/wasm.md | C-LIBRARY-1 to -7 |
| INTERP-PYTHON-1 to -3 | Python package `python/ricemath_interp` over the C library with ctypes, fixture replay with equal bits, thread test, docs/python.md | C-LIBRARY-1 to -7 |

Each item row edits only its own module file and spec files and creates its own test file, so the six rows
with no dependency run in parallel without conflicts.

## Measured, not measured and not done in the seed

- The no_std build for `thumbv7em-none-eabihf` is a SKIPPED line in the gate when the target is not
  installed. `cargo test --no-default-features` runs the no_std mode on the host.
- The MSRV (1.85) is declared and kept by clippy's `incompatible_msrv` lint; the seed was not built with the
  1.85.0 toolchain.
- No CI workflow file: adding one is an owner step.
- Route X runs inside the generator only. The fixtures hold no route X column.
- No paper or textbook was read for the seed: every citation is `read: none`, with no locator.
- No benchmark: the 2-D functions check the whole grid on each call (a cost of order `nx ny`); a checked grid
  type is later work.
