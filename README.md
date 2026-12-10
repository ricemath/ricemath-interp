# ricemath-interp

This crate calculates interpolated values, derivatives and integrals from tabulated data.
It is for engineers and scientists who write Rust.
In one dimension, it gives linear, cubic spline, monotone PCHIP, Akima and modified Akima (makima) curves.
In two dimensions, it gives bilinear and bicubic values on rectilinear grids.
The methods come from de Boor, Fritsch and Carlson, Fritsch and Butland, Akima (1970) and Moler (2019).

- `no_std`: the crate works without the standard library.
- No allocation: the caller supplies all slices.
- No unsafe code.
- `f32` and `f64`.
- The same bits on every platform: all math that is not exact in IEEE 754 goes through `libm`.

## Install

```sh
cargo add ricemath-interp
```

Or add this line to the `[dependencies]` section of Cargo.toml:

```toml
ricemath-interp = "0.1"
```

For `no_std`, use `ricemath-interp = { version = "0.1", default-features = false }`.
The minimum Rust version is 1.85.

## Example

This example interpolates distance in metres from time in seconds.
Put the body in a function that returns `Result<(), ricemath_interp::Error>`.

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

The cubic methods first write the knot slopes into your output slice.
Give these slopes, the knots and the values to `PiecewiseCubic::new`.
Then evaluate or integrate the curve.

## What you can calculate

See the [guide index and the “Which function do I need?” map](docs/guide/index.md).

- [Interpolate values, derivatives and integrals in one dimension](docs/guide/interpolate-values-derivatives-and-integrals.md): linear and cubic Hermite curves.
- [Fit cubic splines with end conditions](docs/guide/fit-cubic-splines-with-end-conditions.md): not-a-knot, natural, clamped, given second derivatives and periodic ends.
- [Interpolate monotone data with PCHIP](docs/guide/interpolate-monotone-data-with-pchip.md): Fritsch–Carlson and Fritsch–Butland slopes.
- [Interpolate with Akima and makima](docs/guide/interpolate-with-akima-and-makima.md): the local method of Akima and the modified Akima method of Moler.
- [Evaluate interpolation at sorted points](docs/guide/evaluate-interpolation-at-sorted-points.md): batch values from a line or a cubic curve.
- [Interpolate a rectilinear grid](docs/guide/interpolate-a-rectilinear-grid.md): bilinear or tensor-product bicubic values and first partial derivatives.

## Function index

The table shows each free function that [the crate root](src/lib.rs) exports.
The API does not set or convert physical units. Use units that agree:
`U` is the 1-D coordinate unit and `V` is the value unit. In 2-D, `X` and `Y`
are the axis units and `Z` is the grid-value unit. Indices and lengths have no unit.
`n` is the knot count, `m` is the query count, and `N = nx * ny`.
All rows except `find_interval` return `Result<…, Error>`. The caller owns the output buffers.

| Function | Returns or writes (units) | Main inputs (units) | Note |
|---|---|---|---|
| `check_grid` | `()` after validation | Grid (`U`), minimum count | Checks count, finiteness and strict increase, in that order. |
| `check_values` | `()` after validation | Values (`V`), expected count | Checks length, then finiteness. |
| `find_interval` | Piece index (no unit) | Knots and query (`U`) | Needs a valid grid and a finite query; no validation. A point outside selects an end piece. Fewer than two knots give 0. |
| `cubic_spline_slopes` | `()`; writes `d` (`V/U`) | `x` (`U`), `y` (`V`), end condition | `d`: n; work: at least n. Not-a-knot, natural, clamped (`V/U`) or given second derivatives (`V/U²`). |
| `periodic_spline_slopes` | `()`; writes `d` (`V/U`) | `x` (`U`), periodic `y` (`V`) | At least three knots, equal end values; `d`: n, work: at least 2n. Queries do not wrap. |
| `pchip_slopes` | `()`; writes `d` (`V/U`) | `x` (`U`), `y` (`V`) | Monotone piecewise cubic Hermite interpolation; `d`: n, no work slice. |
| `akima_slopes` | `()`; writes `d` (`V/U`) | `x` (`U`), `y` (`V`) | Akima (1970) local slopes; `d`: n, no work slice. |
| `makima_slopes` | `()`; writes `d` (`V/U`) | `x` (`U`), `y` (`V`) | Modified Akima weights (Moler, 2019); `d`: n, no work slice. |
| `cubic_values_sorted` | `()`; writes values (`V`) | `PiecewiseCubic`, queries (`U`) | Queries do not decrease; `out`: m. Empty batches and repeated points are accepted. |
| `linear_values_sorted` | `()`; writes values (`V`) | `Linear`, queries (`U`) | Queries do not decrease; `out`: m. Empty batches and repeated points are accepted. |
| `bilinear` | `[value, ∂x, ∂y]` (`Z`, `Z/X`, `Z/Y`) | Axes (`X`, `Y`), `z` (`Z`), point (`X`, `Y`) | At least two knots on each axis; `z`: N, row-major `z[i * ny + j]`. |
| `bicubic_slopes` | `()`; writes `zx`, `zy`, `zxy` (`Z/X`, `Z/Y`, `Z/(XY)`) | Axes (`X`, `Y`), `z` (`Z`) | Not-a-knot tensor spline; slopes: 3N in three blocks, one after the other; work: at least 3 max(nx, ny). |
| `bicubic` | `[value, ∂x, ∂y]` (`Z`, `Z/X`, `Z/Y`) | Axes (`X`, `Y`), `z` (`Z`), slopes, point (`X`, `Y`) | Uses the output of `bicubic_slopes`; slopes: 3N. |

The root also exports `Linear`, `PiecewiseCubic`, `EndCondition`, `Extrapolate`,
`Float`, `Error` and the `VERSION` string. These are the curve methods:

| Method | Returns (units) | Main inputs (units) | Note |
|---|---|---|---|
| `Linear::new` | Checked line | `x` (`U`), `y` (`V`), extrapolation rule | Borrows the slices; n ≥ 2. |
| `PiecewiseCubic::new` | Checked Hermite curve | `x` (`U`), `y` (`V`), `d` (`V/U`), extrapolation rule | Borrows slices of equal length; n ≥ 2. |
| `Linear::eval` | `[value, derivative]` (`V`, `V/U`) | Query (`U`) | Evaluates the piece that holds the query. |
| `PiecewiseCubic::eval` | `[value, first, second]` (`V`, `V/U`, `V/U²`) | Query (`U`) | At an interior knot, uses the piece on its right. |
| `Linear::value`, `PiecewiseCubic::value` | Value (`V`) | Query (`U`) | Same errors as `eval`. |
| `Linear::derivative`, `PiecewiseCubic::derivative` | First derivative (`V/U`) | Query (`U`) | Same errors as `eval`. |
| `PiecewiseCubic::second_derivative` | Second derivative (`V/U²`) | Query (`U`) | Same errors as `eval`. |
| `Linear::integral`, `PiecewiseCubic::integral` | Definite integral (`VU`) | Limits (`U`) | If you reverse the limits, the sign changes. |
| `Linear::knots`, `PiecewiseCubic::knots` | Borrowed knots (`U`) | Curve | No calculation. |
| `Linear::values`, `PiecewiseCubic::values` | Borrowed data (`V`) | Curve | No calculation. |
| `PiecewiseCubic::slopes` | Borrowed knot slopes (`V/U`) | Curve | No calculation. |
| `Linear::extrapolate`, `PiecewiseCubic::extrapolate` | Extrapolation rule (no unit) | Curve | No calculation. |

## Errors and input rules

Functions that can fail return the non-exhaustive `Error` enum.
It implements `Display` and `core::error::Error`. Match it with a fallback arm.

| Condition | Error |
|---|---|
| Too few grid points: 1-D needs two, periodic needs three, 2-D needs two on each axis | `TooFewPoints` |
| A knot or an element of a data or slope slice is NaN or infinite | `NotFinite`, with slice name and index |
| Knots repeat or decrease | `NotIncreasing`, with grid name and index |
| A values, slopes or output slice has the wrong exact length | `LengthMismatch` |
| The work slice is shorter than necessary | `BufferTooShort` |
| A query or integral limit is not finite; a clamped or second-derivative end value is not finite; periodic end values are different | `InvalidInput` |
| Batch queries decrease | `InvalidInput` |
| A query or integral limit is outside the grid with `Extrapolate::Error` | `OutsideGrid` |
| A calculated slope or result is not finite in the selected float type | `OutOfRange` |

The checks run in this order: grids, values, given slopes or end values, output length, work length.
`check_grid`, `check_values` and unchecked `find_interval` do only what the index says.
Batch functions check the output length first.
An error at a query can leave earlier output entries written.

`Extrapolate::Error` is the default. `Extrapolate::EndPiece` extends the first or
last polynomial piece. This is also true for periodic splines: the query does not wrap.
Each slope function needs output length n.
Each 1-D slope method, except the periodic method, accepts two knots.
In 2-D, use row-major values and the slope layout of the index.

The sealed `Float` trait supports only `f32` and `f64`.
To select the type, write a knot or a buffer with `_f32` or `_f64`.
All inputs to a call use that type.

## Accuracy and validation

[The validation report](docs/validation-report.json) has 60 item/file/type entries: 5,872 replayed rows, with 939 expected-error rows.
Route O uses exact rational defining equations. Route S checks again at 60 digits with mpmath.
Route X is a coarse scipy double-precision check in the fixture generator. It has no report column.
Route P tests properties such as interpolation, scale, monotonicity and periodic ends. Batch values are checked against scalar evaluation.
The largest route O ratios in the report are 0.1254 (`f64`) and 0.1215 (`f32`), where ratio = `abs(result - oracle) / (k * eps * scale)`. A ratio of at most 1 passes.
These are fixture measurements with scales and tolerances for each row. They are not a uniform relative-error guarantee. See [the design and tolerance rules](PLAN.md).

## Other languages

### Python

The repository of this crate also contains a binding for Python (`pyrmathinterp` in `python/`, wheels for CPython 3.11 or later).
Status: complete, not yet published. See [docs/python.md](docs/python.md).

### C

The repository of this crate also contains a C library over the Rust crate (`capi/`), with the bits of the Rust result.
Status: complete, not yet published. See [docs/c-api.md](docs/c-api.md).

### WebAssembly and JavaScript

The repository of this crate also contains a WebAssembly module (`wasm/`) and a JavaScript wrapper (`wasm/js/`).
Install from npm:

```sh
npm install @ricemath/interp
```

Status: complete, not yet published. See [docs/wasm.md](docs/wasm.md).

### Go

The repository of this crate also contains a complete port for Go (`go/`, package `interp`, standard library only).
Status: complete, not yet published.
Install: `go get ricemath.com/interp@latest`. Documentation: https://pkg.go.dev/ricemath.com/interp.
See also [docs/go.md](docs/go.md).

### Perl

The repository of this crate also contains a binding over the C library for Perl (`Math::RiceMath::Interp` in `perl/`).
Status: complete, not yet published. See [docs/perl.md](docs/perl.md).

### Excel (Office add-in)

The repository of this crate also contains an Office.js add-in for Excel over the WebAssembly wrapper.
Status: complete, not yet published. See the document:

- [Excel add-in](docs/excel.md)

### Excel (XLL add-in)

The repository of this crate also contains a binding over the C library for 64-bit Excel for Windows.
Status: partial. See [docs/excel-xll.md](docs/excel-xll.md).

### MATLAB and Octave

The repository of this crate also contains a binding over the C library for MATLAB and Octave (`ricemath.interp`).
Status: complete, not yet published. See [docs/matlab.md](docs/matlab.md).

## Citations and licence

The [item specs](spec/) record the sources below with `read: none` and
`locator: missing`: no source text was read for these citations.

- de Boor, *A Practical Guide to Splines*; Moler, *Numerical Computing with MATLAB*: piecewise polynomial interpolation, cubic Hermite curves, cubic spline end conditions and tensor products.
- Fritsch and Carlson (1980), *Monotone piecewise cubic interpolation*: monotone PCHIP.
- Fritsch and Butland (1984), *A method for constructing local monotone piecewise cubic interpolants*: local PCHIP slopes.
- Akima (1970), *A new method of interpolation and smooth curve fitting based on local procedures*: Akima slopes.
- Moler (2019), *Makima piecewise cubic interpolation*: modified Akima weights.
- The input checks cite [PLAN.md](PLAN.md). Interval search cites textbook binary search. Batch evaluation cites `Linear` or `PiecewiseCubic`. These entries also record `read: none`, `locator: missing`.

[Provenance](PROVENANCE.md) records the validation tools: Python `fractions`,
mpmath, numpy and scipy. [NOTICE](NOTICE) records their use and licences.

Licence: MIT OR Apache-2.0, as declared in [Cargo.toml](Cargo.toml).
See [LICENSE-MIT](LICENSE-MIT) and [LICENSE-APACHE](LICENSE-APACHE).
