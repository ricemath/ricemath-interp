# Expansion plan after release 0.1

Status: draft plan, no code. Inputs: PLAN.md ("Later, not in 0.1" and "Cuts of the plan row NUM-5"), spec/, the
`pub use` lines of src/lib.rs. This crate is shelf row NUM-5.

SKIPPED: download of upstream sources. No network was tried. No upstream source was read; AGENTS.md forbids the
source of scipy's interpolators and FITPACK. Every upstream fact below is a public function name or a textbook topic
and has `read: none`. The row that does the work must read only the sources of PROVENANCE.md.

Oracle routes as in spec/: O exact rational arithmetic, S mpmath at 60 digits, X scipy 1.16 as a coarse check (it
runs the public function, it does not read its source), P properties. Size is in rows of size m. "+bind" means
each done-bar binding (C, wasm, Go, ctypes, pyo3) adds work: about 1 row per candidate for all five when the
function has the same shape as an existing one.

## Candidates

| # | Kind | Name and Rust sketch | Why a user wants it (source) | Source and licence | Route | Size | Needs |
|---|---|---|---|---|---|---|---|
| 1 | Convenience | `cubic_cumulative_integral<T>(x, y, d, out) -> Result<(), Error>` | The integral from `x_0` to every knot in one pass (scipy `CubicSpline.antiderivative` use; frequent: CDF from a density) | scipy 1.16.3, BSD-3-Clause; the formula is in I6 of PLAN.md | O, S, P | 1 + bind | none |
| 2 | Convenience | `linear_inverse_sorted<T>(x, y, v, out)`: the points `t` with `y(t) = v` on a monotone `y` | Table look-up backwards (`numpy.interp` with swapped arguments; frequent). PLAN.md deferred "the inverse problem" | numpy 2.3.5, BSD-3-Clause | O, P | 1 + bind | a rule for a flat piece and a non-monotone `y` |
| 3 | Convenience | `cubic_inverse_monotone<T>(x, y, d, v, out)` for PCHIP data | Invert a PCHIP interpolant (quantile function from a CDF); needs the monotone slopes | textbook (de Boor); scipy `PchipInterpolator` has no inverse | O, S, P | 2 + bind | root finder on a monotone cubic, a stop rule that is exact in IEEE |
| 4 | Convenience | `bilinear_values<T>(x, y, z, tx, ty, out)` and `bicubic_values`: a grid of points in one call | Resample an image or map (batch form, as `cubic_values_sorted` does in 1-D) | scipy 1.16.3 `RegularGridInterpolator`, BSD-3-Clause | O, X, P | 1 + bind (bicubic 2) | a checked grid type (PLAN.md: no benchmark) |
| 5 | Convenience | `cubic_derivative_sorted<T>(x, y, d, t, order, out)` | The derivatives at many sorted points; today only the values go through the sorted walk | scipy 1.16.3 `PPoly.__call__(nu=)`, BSD-3-Clause | O, S, P | 1 + bind | none |
| 6 | Convenience | `Extrapolate::{Nearest, Periodic, Constant(T)}` | Clamp, wrap or fill outside the grid (`interp1d` `fill_value`, `numpy.interp` clamp; frequent). PLAN.md I5 names the periodic rule of scipy as different | scipy 1.16.3, numpy 2.3.5, BSD-3-Clause | O, X, P | 1 + bind | owner decision: change of a public enum (it is not `#[non_exhaustive]` in the spec) |
| 7 | Sibling | `nearest_values_sorted`, `previous_values_sorted`, `next_values_sorted` (step kinds) | scipy `interp1d` kinds `nearest`, `previous`, `next`, `zero`. PLAN.md did not list them (the plan names smooth methods) | scipy 1.16.3, BSD-3-Clause | O, X, P | 1 + bind | a tie rule at the half point (scipy rounds half down for `nearest`: measure with route X) |
| 8 | Sibling | `cubic_roots<T>(x, y, d, level, out) -> Result<usize, Error>` | The points where the interpolant equals a level (`PPoly.roots`/`solve`); event times from a curve | scipy 1.16.3, BSD-3-Clause; closed form of a cubic | O, S, P | 2 + bind | a stable cubic solver without allocation; a rule for double roots and flat pieces |
| 9 | Sibling | `BSpline`: `bspline_basis<T>(knots, degree, t, out)` and `bspline_value` | B-splines of any degree (`make_interp_spline`, `BSpline`). Reason of PLAN.md: "later work", written from the papers. It still holds: it needs the de Boor recurrence, a banded solver and fixtures | de Boor (textbook, `read: none`); scipy 1.16.3, BSD-3-Clause | O, S, X, P | 4 + bind 2 | a banded solver; a knot-vector type; a research row to read de Boor |
| 10 | Sibling | Smoothing spline `smoothing_spline<T>(x, y, w, lambda, d, work)` | Noisy data (`make_smoothing_spline`, `UnivariateSpline`). Reason of PLAN.md: FITPACK methods, from the papers. It still holds | Reinsch (1967) paper; FITPACK (Dierckx, netlib) has no clear licence: owner check. scipy BSD-3-Clause but its FITPACK part is not read | O, S, P | 4 + bind 2 | owner check of the FITPACK terms; research of the papers; a banded Cholesky |
| 11 | Sibling | N-D regular grid `grid_linear<T, const N: usize>` (N above 2) | `RegularGridInterpolator` in 3-D and above (volumes, parameter tables). Reason of PLAN.md: 2-D only in 0.1. It still holds | scipy 1.16.3, BSD-3-Clause | O, X, P | 2 + bind 2 | a const-generic API decision (no allocation, 5 bindings) |
| 12 | Sibling | Scattered data: `rbf_fit` and `rbf_value` (thin plate, multiquadric, Gaussian) | `RBFInterpolator` for points off a grid. Reason of PLAN.md: later. It still holds | scipy 1.16.3, BSD-3-Clause; Buhmann or Wendland text | O, S, X, P | 4 + bind 2 | a dense linear solver: a crate for linear algebra should own the LU; no dependency on another ricemath crate (owner rule) |
| 13 | Adjacent | `barycentric_values<T>(x, w, y, t, out)` and `barycentric_weights` | Polynomial interpolation on few nodes, Chebyshev nodes (`BarycentricInterpolator`). Catalog owner: the polynomial crate, or this crate if none | Berrut and Trefethen (2004, SIAM Review, paper; `read: none`); scipy BSD-3-Clause | O, S, P | 1 + bind | decision of the owning crate; the weights for Chebyshev nodes of both kinds |
| 14 | Adjacent | `trapezoid_cumulative<T>(x, y, out)` and `simpson_samples<T>(x, y)` on sampled data | Integrate samples with no interpolant (`scipy.integrate.trapezoid`, `cumulative_trapezoid`, `simpson`). Catalog owner: the quadrature crate | scipy 1.16.3, BSD-3-Clause | O, X, P | 1 + bind | decision: owned by the quadrature crate; here only as the linear case of candidate 1 |
| 15 | Adjacent | `polyfit<T>(x, y, degree, c, work)` least squares fit | The next step after interpolation of noisy data. Catalog owner: the statistics or linear-algebra crate | textbook (QR least squares); numpy 2.3.5 BSD-3-Clause | O, S, X, P | 2 + bind | owned elsewhere; here only a pointer |

Data with its own terms: none. No candidate needs a data table.

## Ranked list (best use for size first)

Each line: the candidate, the draft file, and what must be decided before work starts.

1. Candidate 1, `proposed/cubic_cumulative_integral.yaml`: decide whether `out[0]` is 0 and the length is `n`
   (this draft says yes), and the `f32` overflow rule of I11.
2. Candidate 7, `proposed/nearest_values_sorted.yaml`: decide the tie rule at the half point after route X
   measures scipy, and whether `previous` and `next` come in this row.
3. Candidate 5, `proposed/cubic_derivative_sorted.yaml`: decide the name and whether `order` is 1 or 2 only
   (this draft: 1 or 2, else `InvalidInput order`).
4. Candidate 2, `proposed/linear_inverse_sorted.yaml`: decide the rule for a flat piece (this draft: the first
   point) and for a `y` that is not monotone (`InvalidInput y`).
5. Candidate 4, `proposed/bilinear_values.yaml`: decide whether a checked grid type comes first (PLAN.md,
   "not measured") and the output order (row-major as `z`).
6. Candidate 8, `proposed/cubic_roots.yaml`: decide the cubic solver (closed form or monotone bisection on the
   piece), the rule for double roots, and the output size bound (3 per piece, so the caller gives `3 (n-1)`).
7. Candidate 13, `proposed/barycentric_values.yaml`: decide the owning crate before any work.

Not drafted (need a decision first): 3 (needs 2 and a root rule), 6 (public enum change), 9 to 12 (large, need
research and owner checks listed in the table), 14 and 15 (owned by other crates).
