# ricemath-interp

<!-- factory-progress:start -->
## Factory progress

Updated: 2026-12-07 07:30:54 UTC
Development branch: `dev-002`
Commits main..dev-002: 35
Commits to the 500 close: 465

| Done | Ready | Blocked | In work |
| ---: | ---: | ---: | ---: |
| 99 | 2 | 0 | 3 |

Last 10 merged tasks:
- None recorded.

In work now:
- `INTERP-MUTANTS-4-FLOAT-GRID-CUBIC`
- `INTERP-SVERIF-FIX-R3-1-ITEM-DOC-CITATIONS`
- `INTERP-SVERIF-FIX-R3-2-BINDING-NULL-LENGTH-PROBES`

Last cycle close: dev-001 → dev-002 at 2026-12-05 01:54:42 UTC
<!-- factory-progress:end -->

Rust interpolation for engineers and scientists: linear, cubic splines, monotone PCHIP, Akima and modified Akima (makima), with derivatives and integrals, plus bilinear and bicubic interpolation on rectilinear grids.

## What you can compute

Browse the [guide index and “Which function do I need?” map](docs/guide/index.md).

- [Interpolate values, derivatives and integrals in one dimension](docs/guide/interpolate-values-derivatives-and-integrals.md): linear and cubic Hermite curves.
- [Fit cubic splines with end conditions](docs/guide/fit-cubic-splines-with-end-conditions.md): not-a-knot, natural, clamped, given second derivatives and periodic ends.
- [Interpolate monotone data with PCHIP](docs/guide/interpolate-monotone-data-with-pchip.md): Fritsch–Carlson and Fritsch–Butland slopes.
- [Interpolate with Akima and makima](docs/guide/interpolate-with-akima-and-makima.md): Akima's local method and Moler's modified Akima method.
- [Evaluate interpolation at sorted points](docs/guide/evaluate-interpolation-at-sorted-points.md): batch values from a line or cubic curve.
- [Interpolate a rectilinear grid](docs/guide/interpolate-a-rectilinear-grid.md): bilinear or tensor-product bicubic values and first partial derivatives.

## Install and interpolate a value

Add this dependency to your Cargo manifest once the crate is published:

```toml
[dependencies]
ricemath-interp = "0.1.0"
```

Nothing is published yet. For a local checkout, use a path dependency such as
`ricemath-interp = { path = "../ricemath-interp-rust" }` instead.
The declared minimum Rust version is 1.85.

This ten-line example interpolates distance in metres from time in seconds.
Copy the body into a function returning `Result<(), ricemath_interp::Error>`.

```rust
use ricemath_interp::{Extrapolate, Linear};
let time_s = [0.0_f64, 1.0, 2.0];
let distance_m = [0.0, 2.0, 4.0];
let line = Linear::new(&time_s, &distance_m, Extrapolate::Error)?;
let [distance, speed] = line.eval(0.5)?;
assert_eq!(distance, 1.0); // metres
assert_eq!(speed, 2.0); // metres per second
let area = line.integral(0.0, 2.0)?;
assert_eq!(area, 4.0); // metre-seconds
Ok(())
```

Cubic methods first write knot slopes into your output slice. Pass those slopes,
the knots and values to `PiecewiseCubic::new`, then evaluate or integrate the curve.

## Function index

Every free function re-exported by [the crate root](src/lib.rs) appears below.
The API does not assign physical units or convert them. Use consistent units:
`U` is the 1-D coordinate unit and `V` the value unit. In 2-D, `X` and `Y`
are axis units and `Z` is the grid-value unit. Indices and lengths are dimensionless.
Here `n` is the knot count, `m` the query count, and `N = nx * ny`.
All rows except `find_interval` return `Result<…, Error>`; output buffers are caller-owned.

| Function | Returns or writes (units) | Main inputs (units) | Note |
|---|---|---|---|
| `check_grid` | `()` after validation | Grid (`U`), minimum count | Checks count, finiteness and strict increase, in that order. |
| `check_values` | `()` after validation | Values (`V`), expected count | Checks length, then finiteness. |
| `find_interval` | Piece index (dimensionless) | Knots and query (`U`) | Requires a valid grid and finite query; no validation. Outside points select an end piece; fewer than two knots returns 0. |
| `cubic_spline_slopes` | `()`; writes `d` (`V/U`) | `x` (`U`), `y` (`V`), end condition | `d`: n; work: at least n. Not-a-knot, natural, clamped (`V/U`) or given second derivatives (`V/U²`). |
| `periodic_spline_slopes` | `()`; writes `d` (`V/U`) | `x` (`U`), periodic `y` (`V`) | At least three knots, equal end values; `d`: n, work: at least 2n. Queries do not wrap. |
| `pchip_slopes` | `()`; writes `d` (`V/U`) | `x` (`U`), `y` (`V`) | Monotone piecewise cubic Hermite interpolation; `d`: n, no work slice. |
| `akima_slopes` | `()`; writes `d` (`V/U`) | `x` (`U`), `y` (`V`) | Akima (1970) local slopes; `d`: n, no work slice. |
| `makima_slopes` | `()`; writes `d` (`V/U`) | `x` (`U`), `y` (`V`) | Modified Akima weights (Moler, 2019); `d`: n, no work slice. |
| `cubic_values_sorted` | `()`; writes values (`V`) | `PiecewiseCubic`, queries (`U`) | Nondecreasing queries; `out`: m; empty batches and repeated points accepted. |
| `linear_values_sorted` | `()`; writes values (`V`) | `Linear`, queries (`U`) | Nondecreasing queries; `out`: m; empty batches and repeated points accepted. |
| `bilinear` | `[value, ∂x, ∂y]` (`Z`, `Z/X`, `Z/Y`) | Axes (`X`, `Y`), `z` (`Z`), point (`X`, `Y`) | At least two knots per axis; `z`: N, row-major `z[i * ny + j]`. |
| `bicubic_slopes` | `()`; writes `zx`, `zy`, `zxy` (`Z/X`, `Z/Y`, `Z/(XY)`) | Axes (`X`, `Y`), `z` (`Z`) | Not-a-knot tensor spline; slopes: 3N in three consecutive blocks; work: at least 3 max(nx, ny). |
| `bicubic` | `[value, ∂x, ∂y]` (`Z`, `Z/X`, `Z/Y`) | Axes (`X`, `Y`), `z` (`Z`), slopes, point (`X`, `Y`) | Uses `bicubic_slopes` output; slopes: 3N. |

The root also exports `Linear`, `PiecewiseCubic`, `EndCondition`, `Extrapolate`,
`Float`, `Error` and the `VERSION` string. The curve methods are:

| Method | Returns (units) | Main inputs (units) | Note |
|---|---|---|---|
| `Linear::new` | Checked line | `x` (`U`), `y` (`V`), extrapolation rule | Borrows slices; n ≥ 2. |
| `PiecewiseCubic::new` | Checked Hermite curve | `x` (`U`), `y` (`V`), `d` (`V/U`), extrapolation rule | Borrows slices of equal length; n ≥ 2. |
| `Linear::eval` | `[value, derivative]` (`V`, `V/U`) | Query (`U`) | Evaluates the containing piece. |
| `PiecewiseCubic::eval` | `[value, first, second]` (`V`, `V/U`, `V/U²`) | Query (`U`) | At an interior knot, uses the piece on its right. |
| `Linear::value`, `PiecewiseCubic::value` | Value (`V`) | Query (`U`) | Same errors as `eval`. |
| `Linear::derivative`, `PiecewiseCubic::derivative` | First derivative (`V/U`) | Query (`U`) | Same errors as `eval`. |
| `PiecewiseCubic::second_derivative` | Second derivative (`V/U²`) | Query (`U`) | Same errors as `eval`. |
| `Linear::integral`, `PiecewiseCubic::integral` | Definite integral (`VU`) | Limits (`U`) | Reversing the limits reverses the sign. |
| `Linear::knots`, `PiecewiseCubic::knots` | Borrowed knots (`U`) | Curve | No calculation. |
| `Linear::values`, `PiecewiseCubic::values` | Borrowed data (`V`) | Curve | No calculation. |
| `PiecewiseCubic::slopes` | Borrowed knot slopes (`V/U`) | Curve | No calculation. |
| `Linear::extrapolate`, `PiecewiseCubic::extrapolate` | Extrapolation rule (unitless) | Curve | No calculation. |

## Errors and input rules

Fallible routines use the non-exhaustive `Error` enum. It implements `Display`
and `core::error::Error`. Match it with a fallback arm.

| Condition | Error |
|---|---|
| Too few grid points: 1-D needs two, periodic needs three, 2-D needs two per axis | `TooFewPoints` |
| A knot or data/slope slice element is NaN or infinite | `NotFinite`, with slice name and index |
| Knots repeat or decrease | `NotIncreasing`, with grid name and index |
| Values, slopes or output slices have the wrong exact length | `LengthMismatch` |
| Work slice is shorter than required | `BufferTooShort` |
| Query or integral limit is not finite; clamped or second-derivative end value is not finite; periodic end values differ | `InvalidInput` |
| Batch queries decrease | `InvalidInput` |
| A query or integral limit is outside the grid with `Extrapolate::Error` | `OutsideGrid` |
| A computed slope or result is not finite in the chosen float type | `OutOfRange` |

Checks proceed through grids, values, supplied slopes or end values, output length,
then work length. `check_grid`, `check_values` and unchecked `find_interval` have
only the behavior stated in the index. Batch routines check output length first;
an error at a query can leave earlier output entries written.

`Extrapolate::Error` is the default. `Extrapolate::EndPiece` extends the first or
last polynomial piece, including for periodic splines; it does not wrap the query.
Every slope routine needs output length n. Except for the periodic method, each
1-D slope method accepts two knots. In 2-D, use row-major values and the slope
layout in the index.

The sealed `Float` trait supports only `f32` and `f64`. Annotate a knot or buffer
with `_f32` or `_f64` to select the type; all inputs to a call use that type.
The caller supplies all slices: the core crate allocates nothing and forbids unsafe code.
For `no_std`, use `ricemath-interp = { version = "0.1.0", default-features = false }`
(or add `default-features = false` to the local path dependency).

## Accuracy and validation

[The validation report](docs/validation-report.json) records 60 item/file/type entries: 5,872 replayed rows, including 939 expected-error rows.
Route O uses exact rational defining equations; route S independently checks at 60 digits with mpmath.
Route X is a coarse scipy double-precision check inside the fixture generator; it has no report column.
Route P tests properties such as interpolation, scale, monotonicity and periodic ends; batch values are checked against scalar evaluation.
The report's largest route O ratios are 0.1254 (`f64`) and 0.1215 (`f32`), where ratio = `abs(result - oracle) / (k * eps * scale)`; at most 1 passes.
These are fixture measurements with row-specific scales and tolerances, not a uniform relative-error guarantee; see [the design and tolerance rules](PLAN.md).

## Other languages

- [C ABI](capi/): the [C header](capi/include/ricemath_interp.h) and [C99 smoke test](capi/tests/smoke.c) show the available interface.
- [WebAssembly](wasm/): see [the WebAssembly interface and JavaScript examples](docs/wasm.md).
- [Excel add-in](docs/excel.md)
- [Excel XLL](docs/excel-xll.md)
- MATLAB/Octave functions: see [docs/matlab.md](docs/matlab.md).

## C library

The C library `capi/` gives every function to C with the bits of the Rust result.
It uses `unsafe` only at the C boundary; the Rust crate has no unsafe code.
It is not published; see [docs/c-api.md](docs/c-api.md).

A pure Go port of every function is in `go/` (package `interp`, standard library only, `float32` and `float64`); see [docs/go.md](docs/go.md).

## JavaScript and WebAssembly

The WebAssembly module `wasm/` and the wrapper `wasm/js/` give the library to JavaScript.
The JavaScript wrapper is not published; see [docs/wasm.md](docs/wasm.md).

## Python

The package `ricemath_interp` in `python/` calls the C library through `ctypes` (standard library only).
It is not published; see [docs/python.md](docs/python.md).

The dist `Math::RiceMath::Interp` in `perl/` calls the C library through `FFI::Platypus`; it is not on CPAN, see [docs/perl.md](docs/perl.md).

## Citations and licence

The [item specs](spec/) record the sources below with `read: none` and
`locator: missing`: no source text was read for those citations.

- de Boor, *A Practical Guide to Splines*; Moler, *Numerical Computing with MATLAB*: piecewise polynomial interpolation, cubic Hermite curves, cubic spline end conditions and tensor products.
- Fritsch and Carlson (1980), *Monotone piecewise cubic interpolation*: monotone PCHIP.
- Fritsch and Butland (1984), *A method for constructing local monotone piecewise cubic interpolants*: local PCHIP slopes.
- Akima (1970), *A new method of interpolation and smooth curve fitting based on local procedures*: Akima slopes.
- Moler (2019), *Makima piecewise cubic interpolation*: modified Akima weights.
- The input checks cite [PLAN.md](PLAN.md); interval search cites textbook binary search; batch evaluation cites `Linear` or `PiecewiseCubic`. These entries also record `read: none`, `locator: missing`.

[Provenance](PROVENANCE.md) records the validation tools: Python `fractions`,
mpmath, numpy and scipy. [NOTICE](NOTICE) records their use and licences.

## Licence

Licence: MIT OR Apache-2.0, as declared in [Cargo.toml](Cargo.toml).
See [LICENSE-MIT](LICENSE-MIT) and [LICENSE-APACHE](LICENSE-APACHE).
Development cycle dev-002 starts from main commit 958c6777169f730c1dbac5e7fc3071ac7e140b94.
