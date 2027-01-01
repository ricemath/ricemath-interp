# ricemath-interp

**Languages:** [Rust](https://github.com/ricemath/ricemath-interp/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-interp/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-interp/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-interp/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-interp/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-interp/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-interp/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-interp/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-interp/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-interp/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-interp/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-interp/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-interp/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-interp/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-interp/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-interp/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-interp/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-interp/blob/main/vb/README.md)

Sources and methods: the [bibliography](docs/pages/bibliography.md) names the source of each function.

Sometimes you know a value at only a few places. For example, you measure the temperature at 8:00, 12:00 and 16:00. You want to know the temperature at 10:30. This library works out that missing value. This is called interpolation. It also tells you how fast the value changes, and the total amount that builds up over a range. Engineers, scientists and programmers use it for sensor data, tables and curves. Example: you have the speed of a car at every 10 seconds. You ask the library for the speed at 25 seconds, and for the distance that the car drove in the first minute. The library checks your numbers and gives you an error, not a wrong answer, when they are bad.

This crate calculates interpolated values, derivatives and integrals from tabulated data.
It is for engineers and scientists who write Rust.
In one dimension, it gives linear, cubic spline, monotone PCHIP, Akima and modified Akima (makima) curves.
In two dimensions, it gives bilinear and bicubic values on rectilinear grids.

- `no_std`: the crate works without the standard library.
- No allocation: the caller supplies all slices.
- No unsafe code in the default build. The optional feature `simd` uses unsafe code for the processor instructions, in `src/simd/` only.
- `f32` and `f64`.
- The same bits on every platform: all math that is not exact in IEEE 754 goes through `libm`.
- An Ada 2022 port is in `ada/`. The package is not on the Alire index yet. To use it today, build it from a copy of this repository: see the [Ada page](https://github.com/ricemath/ricemath-interp/blob/main/docs/ada.md).

## Install

Release 0.1.2 is on [crates.io](https://crates.io/crates/ricemath-interp). Run this command in your project:

```sh
cargo add ricemath-interp
```

Or add this line to the `[dependencies]` section of Cargo.toml:

```toml
ricemath-interp = "0.1"
```

For `no_std`, use `ricemath-interp = { version = "0.1", default-features = false }`.
The minimum Rust version is 1.85.

For Perl, run `cpanm Math::RiceMath::Interp`. See [docs/perl.md](https://github.com/ricemath/ricemath-interp/blob/main/docs/perl.md) for the install steps.
The crate has no operating-system code and no allocation. It works on every platform that Rust supports, and it gives the same bits on each one.
It uses one dependency: `libm`.

The feature `simd` is off by default. To turn it on, run `cargo add ricemath-interp --features simd`.
It adds AVX2 (x86-64) and NEON (ARM64) kernels to `linear_values_sorted` and `cubic_values_sorted`.
Results do not change: each batch result has the same bits as the scalar function. On x86-64 no AVX2 kernel was faster than the scalar kernel, so the batch functions use the scalar kernel there; see `docs/benchmarks.md`.
See [docs/benchmarks.md](https://github.com/ricemath/ricemath-interp/blob/main/docs/benchmarks.md) for the measured table.

Import what you need from the crate root. For example:

```rust
use ricemath_interp::{Extrapolate, Linear};
```

See the [worked examples](docs/pages/examples.md) for interpolation in common measurement tasks.

## Quick start

This complete program gets a result. It interpolates distance in metres from time in seconds.

```rust
use ricemath_interp::{Extrapolate, Linear};

fn main() -> Result<(), ricemath_interp::Error> {
    let time_s = [0.0_f64, 1.0, 2.0];
    let distance_m = [0.0, 2.0, 4.0];
    let line = Linear::new(&time_s, &distance_m, Extrapolate::Error)?;
    let [distance, speed] = line.eval(0.5)?;
    println!("distance: {distance} m, speed: {speed} m/s");
    let area = line.integral(0.0, 2.0)?;
    println!("area: {area} m s");
    Ok(())
}
```

```text
distance: 1 m, speed: 2 m/s
area: 4 m s
```

This program shows an error. The point 3.0 is outside the knots, and the rule is `Extrapolate::Error`.

```rust
use ricemath_interp::{Extrapolate, Linear};

fn main() {
    let time_s = [0.0_f64, 1.0, 2.0];
    let distance_m = [0.0, 2.0, 4.0];
    let line = Linear::new(&time_s, &distance_m, Extrapolate::Error)
        .expect("good data");
    match line.value(3.0) {
        Ok(distance) => println!("distance: {distance} m"),
        Err(error) => println!("error: {error}"),
    }
}
```

```text
error: the point is outside the grid
```

## Functions

The first table lists the free functions that [the crate root](https://github.com/ricemath/ricemath-interp/blob/main/src/lib.rs) exports. The second table lists the curve methods. Each name links to its section below.

The API does not set or convert physical units. Use units that agree:
`U` is the 1-D coordinate unit and `V` is the value unit. In 2-D, `X` and `Y`
are the axis units and `Z` is the grid-value unit. Indices and lengths have no unit.
`n` is the knot count, `m` is the query count, and `N = nx * ny`.
All rows except `find_interval` return `Result<…, Error>`. The caller owns the output buffers.

- [`check_grid`](#check_grid): returns `()` after validation; inputs Grid (`U`), minimum count. Checks count, finiteness and strict increase, in that order.
- [`check_values`](#check_values): returns `()` after validation; inputs Values (`V`), expected count. Checks length, then finiteness.
- [`find_interval`](#find_interval): returns Piece index (no unit); inputs Knots and query (`U`). Needs a valid grid and a finite query; no validation. A point outside selects an end piece. Fewer than two knots give 0.
- [`cubic_spline_slopes`](#cubic_spline_slopes): returns `()`; writes `d` (`V/U`); inputs `x` (`U`), `y` (`V`), end condition. `d`: n; work: at least n. Not-a-knot, natural, clamped (`V/U`) or given second derivatives (`V/U²`).
- [`periodic_spline_slopes`](#periodic_spline_slopes): returns `()`; writes `d` (`V/U`); inputs `x` (`U`), periodic `y` (`V`). At least three knots, equal end values; `d`: n, work: at least 2n. Queries do not wrap.
- [`pchip_slopes`](#pchip_slopes): returns `()`; writes `d` (`V/U`); inputs `x` (`U`), `y` (`V`). Monotone piecewise cubic Hermite interpolation; `d`: n, no work slice.
- [`akima_slopes`](#akima_slopes): returns `()`; writes `d` (`V/U`); inputs `x` (`U`), `y` (`V`). Akima (1970) local slopes; `d`: n, no work slice.
- [`makima_slopes`](#makima_slopes): returns `()`; writes `d` (`V/U`); inputs `x` (`U`), `y` (`V`). Modified Akima weights (Moler, 2019); `d`: n, no work slice.
- [`cubic_values_sorted`](#cubic_values_sorted): returns `()`; writes values (`V`); inputs `PiecewiseCubic`, queries (`U`). Queries do not decrease; `out`: m. Empty batches and repeated points are accepted.
- [`linear_values_sorted`](#linear_values_sorted): returns `()`; writes values (`V`); inputs `Linear`, queries (`U`). Queries do not decrease; `out`: m. Empty batches and repeated points are accepted.
- [`bilinear`](#bilinear): returns `[value, ∂x, ∂y]` (`Z`, `Z/X`, `Z/Y`); inputs Axes (`X`, `Y`), `z` (`Z`), point (`X`, `Y`). At least two knots on each axis; `z`: N, row-major `z[i * ny + j]`.
- [`bicubic_slopes`](#bicubic_slopes): returns `()`; writes `zx`, `zy`, `zxy` (`Z/X`, `Z/Y`, `Z/(XY)`); inputs Axes (`X`, `Y`), `z` (`Z`). Not-a-knot tensor spline; slopes: 3N in three blocks, one after the other; work: at least 3 max(nx, ny).
- [`bicubic`](#bicubic): returns `[value, ∂x, ∂y]` (`Z`, `Z/X`, `Z/Y`); inputs Axes (`X`, `Y`), `z` (`Z`), slopes, point (`X`, `Y`). Uses the output of `bicubic_slopes`; slopes: 3N.

The root also exports `Linear`, `PiecewiseCubic`, `EndCondition`, `Extrapolate`, `Float`, `Error` and the `VERSION` string. These are the curve methods:

- [`PiecewiseCubic::new`](#piecewisecubicnew): returns Checked Hermite curve; inputs `x` (`U`), `y` (`V`), `d` (`V/U`), extrapolation rule. Borrows slices of equal length; n ≥ 2.
- [`Linear::eval`](#lineareval): returns `[value, derivative]` (`V`, `V/U`); inputs Query (`U`). Evaluates the piece that holds the query.
- [`PiecewiseCubic::eval`](#piecewisecubiceval): returns `[value, first, second]` (`V`, `V/U`, `V/U²`); inputs Query (`U`). At an interior knot, uses the piece on its right.
- [`Linear::value`](#linearvalue), [`PiecewiseCubic::value`](#piecewisecubicvalue): returns Value (`V`); inputs Query (`U`). Same errors as `eval`.
- [`Linear::derivative`](#linearderivative), [`PiecewiseCubic::derivative`](#piecewisecubicderivative): returns First derivative (`V/U`); inputs Query (`U`). Same errors as `eval`.
- [`PiecewiseCubic::second_derivative`](#piecewisecubicsecond_derivative): returns Second derivative (`V/U²`); inputs Query (`U`). Same errors as `eval`.
- [`Linear::integral`](#linearintegral), [`PiecewiseCubic::integral`](#piecewisecubicintegral): returns Definite integral (`VU`); inputs Limits (`U`). If you reverse the limits, the sign changes.
- `Linear::knots`, `PiecewiseCubic::knots`: returns Borrowed knots (`U`); inputs Curve. No calculation.
- `Linear::values`, `PiecewiseCubic::values`: returns Borrowed data (`V`); inputs Curve. No calculation.
- `PiecewiseCubic::slopes`: returns Borrowed knot slopes (`V/U`); inputs Curve. No calculation.
- `Linear::extrapolate`, `PiecewiseCubic::extrapolate`: returns Extrapolation rule (no unit); inputs Curve. No calculation.

Functions that can fail return the non-exhaustive `Error` enum.
It implements `Display` and `core::error::Error`. Match it with a fallback arm.
`Extrapolate::Error` is the default. `Extrapolate::EndPiece` extends the first or
last polynomial piece. This is also true for periodic splines: the query does not wrap.
Each slope function needs output length n.
Each 1-D slope method, except the periodic method, accepts two knots.
In 2-D, use row-major values and the slope layout of the bicubic functions.

Words to know:

- **Knot**: a place where you know the value (for example 8:00, 12:00 and 16:00).
- **Grid**: the list of all knots. A grid must increase: each knot is larger than the one before.
- **Interpolation**: finding the value between knots.
- **Extrapolation**: finding a value outside the knots. `Extrapolate::Error` gives an error. `Extrapolate::EndPiece` continues the last piece of the curve. Use the second with care.
- **Piece**: the part of the curve between two knots.
- **Slope** (derivative): how fast the value changes. It is the steepness of the curve.
- **Second derivative**: how fast the slope changes. It tells you how sharp a bend is.
- **Integral**: the area under the curve. It is the total amount that builds up over a range.
- **Cubic**: a curve that uses the third power of the distance. It bends smoothly.
- **Spline**: a smooth curve made of cubic pieces that join with no jump.
- **End condition** (`EndCondition`): the rule for how a spline ends: `NotAKnot`, `Natural` (no bend at the ends), `Clamped` (you give the slopes at the ends) or `SecondDerivative` (you give the bends at the ends).
- **Monotone**: only up or only down. PCHIP keeps data of this kind monotone.
- **Buffer**: a list of numbers that you give to a function so that it can write its result there. The library does not allocate memory.
- **`f32` and `f64`**: two kinds of number, with about 7 and 16 digits. Use `f64` unless your data are `f32`.
- **Error** (`Error`): the reason that a function gave no value. Examples are too few points, a number that is not finite, and a point outside the grid.

The guides show how to choose a function:

- The [guide index and the “Which function do I need?” map](https://github.com/ricemath/ricemath-interp/blob/main/docs/guide/index.md).
- [Numbers with an uncertainty](https://github.com/ricemath/ricemath-interp/blob/main/docs/guide/numbers-with-an-uncertainty.md): a standard deviation for each table value, and the interpolated value with its standard deviation.

Each example below is the body of a function that returns `Result<(), ricemath_interp::Error>`. Each text block shows the printed output of the example before it.

### `check_grid`

**In plain words:** Tells you if a list of knots is good to use. Use it when the list comes from a file or a user.

**Call:**

```rust
pub fn check_grid<T: Float>(
    name: &'static str,
    x: &[T],
    min_points: usize,
) -> Result<(), Error>
```

**Inputs:**

- `name`: type `&'static str`; unit none. The grid name that the error shows. Limits: For example `"x"`.
- `x`: type `&[T]`; unit U (any). The knots to check. Limits: Any length.
- `min_points`: type `usize`; unit count. The least number of knots that you accept. Limits: A whole number.

**Result:** `()` when the grid is good. It changes nothing.

**Errors:**

- `TooFewPoints`: A grid has fewer than `min_points` knots. Give at least `min_points` knots.
- `NotIncreasing`: A knot is not larger than the knot before it. Sort the knots and remove repeats. The error gives the grid name and the index.
- `NotFinite`: A knot or a value is NaN or infinite. Remove or replace it. The error gives the slice name and the index.

**Example:**

```rust
use ricemath_interp::check_grid;
let x = [0.0_f64, 1.0, 1.0];
match check_grid("x", &x, 2) {
    Ok(()) => println!("the grid is good"),
    Err(error) => println!("{error}"),
}
```

```text
grid x is not strictly increasing at index 2
```

**Method:** It counts the knots, then looks at each knot once.

### `check_values`

**In plain words:** Tells you if a list of values is good to use with a list of knots. Use it before you give the values to a function.

**Call:**

```rust
pub fn check_values<T: Float>(
    name: &'static str,
    v: &[T],
    len: usize,
) -> Result<(), Error>
```

**Inputs:**

- `name`: type `&'static str`; unit none. The slice name that the error shows. Limits: For example `"y"`.
- `v`: type `&[T]`; unit V (any). The values to check. Limits: Any length.
- `len`: type `usize`; unit count. The length that `v` must have. Limits: Normally the number of knots.

**Result:** `()` when the values are good. It changes nothing.

**Errors:**

- `LengthMismatch`: A values, slopes or output slice has the wrong length. Give the length that the error shows.
- `NotFinite`: A knot or a value is NaN or infinite. Remove or replace it. The error gives the slice name and the index.

**Example:**

```rust
use ricemath_interp::check_values;
let y = [1.0_f64, 2.0, f64::NAN];
match check_values("y", &y, 3) {
    Ok(()) => println!("the values are good"),
    Err(error) => println!("{error}"),
}
```

```text
y[2] is not finite
```

**Method:** It compares the length, then looks at each value once.

### `find_interval`

**In plain words:** Tells you which piece of the knot list holds your point. Use it when you write your own code to pick a piece.

**Call:**

```rust
pub fn find_interval<T: Float>(x: &[T], t: T) -> usize
```

**Inputs:**

- `x`: type `&[T]`; unit U (any). The knots. Limits: At least 2; strictly increasing. This function does not check them: call `check_grid` first.
- `t`: type `T`; unit U. The query point. Limits: Finite. A point outside the knots gives an end piece.

**Result:** `usize`, no unit: the number of the piece, counted from 0. A point on an inner knot belongs to the piece on its right. A point left of the first knot gives 0. A point at or right of the last knot gives the last piece. Fewer than two knots give 0.

**Errors:**

This function never fails and returns no `Result`. A point outside the knots, or a NaN, still gives an end piece. Do not use the answer as proof that the point is inside.

**Example:**

```rust
use ricemath_interp::find_interval;
let x = [0.0_f64, 1.0, 2.0, 4.0];
println!("{}", find_interval(&x, 2.5));
println!("{}", find_interval(&x, 1.0));
```

```text
2
1
```

**Method:** It does a binary search (it halves the search range again and again).

### `Linear::new`

**In plain words:** Builds a broken line through your points. Do this once, then ask the line for values as often as you like.

**Call:**

```rust
pub fn new(
    x: &'a [T],
    y: &'a [T],
    extrapolate: Extrapolate,
) -> Result<Linear<'a, T>, Error>
```

**Inputs:**

- `x`: type `&[T]`; unit U (any). The knots. Limits: At least 2; finite; strictly increasing.
- `y`: type `&[T]`; unit V (any). The known values, one for each knot. Limits: Same length as `x`; finite.
- `extrapolate`: type `Extrapolate`; unit none. What to do for a point outside the knots. Limits: `Extrapolate::Error` (default) or `Extrapolate::EndPiece`.

**Result:** A `Linear<'a, T>`: a checked broken line. It borrows `x` and `y` (no copy) and keeps the rule. Read them back with `knots()` (`&[T]`, unit `U`), `values()` (`&[T]`, unit `V`) and `extrapolate()` (`Extrapolate`). These three calls do no calculation.

`Extrapolate` is an enum with two variants. `Extrapolate::Error` (the default) makes a query outside the knots give `OutsideGrid`. `Extrapolate::EndPiece` continues the first piece to the left and the last piece to the right.

**Errors:**

- `TooFewPoints`: A grid has fewer than 2 knots. Give at least 2 knots.
- `NotIncreasing`: A knot is not larger than the knot before it. Sort the knots and remove repeats. The error gives the grid name and the index.
- `NotFinite`: A knot or a value is NaN or infinite. Remove or replace it. The error gives the slice name and the index.
- `LengthMismatch`: A values, slopes or output slice has the wrong length. Give the length that the error shows.

**Example:**

```rust
use ricemath_interp::{Extrapolate, Linear};
let x = [0.0_f64, 1.0, 2.0];
let y = [0.0, 2.0, 3.0];
let line = Linear::new(&x, &y, Extrapolate::Error)?;
println!("{:?}", line.knots());
println!("{:?}", line.values());
Ok(())
```

```text
[0.0, 1.0, 2.0]
[0.0, 2.0, 3.0]
```

**Method:** It checks the data and keeps it.

### `Linear::eval`

**In plain words:** Gives you the value and the steepness of the line at one point, in one call.

**Call:**

```rust
pub fn eval(&self, t: T) -> Result<[T; 2], Error>
```

**Inputs:**

- `t`: type `T`; unit U. The query point. Limits: Finite. Inside the knots, unless the rule is `Extrapolate::EndPiece`.

**Result:** `[value, slope]`: `[T; 2]`, units `V` and `V/U`. At an inner knot, the slope is the slope of the piece on the right.

**Errors:**

- `InvalidInput`: The query point is NaN or infinite. Give a finite point.
- `OutsideGrid`: The point is outside the knots and the rule is `Extrapolate::Error`. Use a point inside the knots, or build with `Extrapolate::EndPiece`.
- `OutOfRange`: The result is not finite in this number type (too large). Scale the data, or use `f64`.

**Example:**

```rust
use ricemath_interp::{Extrapolate, Linear};
let x = [0.0_f64, 1.0, 2.0];
let y = [0.0, 2.0, 3.0];
let line = Linear::new(&x, &y, Extrapolate::Error)?;
println!("{:?}", line.eval(1.5)?);
Ok(())
```

```text
[2.5, 1.0]
```

**Method:** It finds the piece, then uses the line of that piece.

### `Linear::value`

**In plain words:** Tells you the height of the line at one point.

**Call:**

```rust
pub fn value(&self, t: T) -> Result<T, Error>
```

**Inputs:**

- `t`: type `T`; unit U. The query point. Limits: Finite. Inside the knots, unless the rule is `Extrapolate::EndPiece`.

**Result:** The value, `T`, unit `V`.

**Errors:**

- `InvalidInput`: The query point is NaN or infinite. Give a finite point.
- `OutsideGrid`: The point is outside the knots and the rule is `Extrapolate::Error`. Use a point inside the knots, or build with `Extrapolate::EndPiece`.
- `OutOfRange`: The result is not finite in this number type (too large). Scale the data, or use `f64`.

**Example:**

```rust
use ricemath_interp::{Extrapolate, Linear};
let x = [0.0_f64, 1.0, 2.0];
let y = [0.0, 2.0, 3.0];
let line = Linear::new(&x, &y, Extrapolate::Error)?;
println!("{}", line.value(1.5)?);
Ok(())
```

```text
2.5
```

**Method:** It finds the piece, then adds the slope of the piece times the distance from its left knot.

### `Linear::derivative`

**In plain words:** Tells you how steep the line is at one point (the slope).

**Call:**

```rust
pub fn derivative(&self, t: T) -> Result<T, Error>
```

**Inputs:**

- `t`: type `T`; unit U. The query point. Limits: Finite. Inside the knots, unless the rule is `Extrapolate::EndPiece`.

**Result:** The slope, `T`, unit `V/U`. At an inner knot, you get the slope of the piece on the right.

**Errors:**

- `InvalidInput`: The query point is NaN or infinite. Give a finite point.
- `OutsideGrid`: The point is outside the knots and the rule is `Extrapolate::Error`. Use a point inside the knots, or build with `Extrapolate::EndPiece`.
- `OutOfRange`: The result is not finite in this number type (too large). Scale the data, or use `f64`.

**Example:**

```rust
use ricemath_interp::{Extrapolate, Linear};
let x = [0.0_f64, 1.0, 2.0];
let y = [0.0, 2.0, 3.0];
let line = Linear::new(&x, &y, Extrapolate::Error)?;
println!("{}", line.derivative(0.5)?);
Ok(())
```

```text
2
```

**Method:** It divides the rise of the piece by its width.

### `Linear::integral`

**In plain words:** Tells you the area under the line between two points. Use it for a total, such as the distance when you know the speed.

**Call:**

```rust
pub fn integral(&self, a: T, b: T) -> Result<T, Error>
```

**Inputs:**

- `a`: type `T`; unit U. The start point. Limits: Finite.
- `b`: type `T`; unit U. The end point. Limits: Finite. If `b` < `a`, the sign changes.

**Result:** The area, `T`, unit `V·U`. If `b` < `a`, the sign changes.

**Errors:**

- `InvalidInput`: A limit of the integral is NaN or infinite. Give finite limits.
- `OutsideGrid`: The point is outside the knots and the rule is `Extrapolate::Error`. Use a point inside the knots, or build with `Extrapolate::EndPiece`.
- `OutOfRange`: The result is not finite in this number type (too large). Scale the data, or use `f64`.

**Example:**

```rust
use ricemath_interp::{Extrapolate, Linear};
let x = [0.0_f64, 1.0, 2.0];
let y = [0.0, 2.0, 3.0];
let line = Linear::new(&x, &y, Extrapolate::Error)?;
println!("{}", line.integral(0.0, 2.0)?);
Ok(())
```

```text
3.5
```

**Method:** It adds the exact area of each piece (a trapezoid) between the two points.

### `PiecewiseCubic::new`

**In plain words:** Builds a smooth curve through your points with the slopes that you give. Do this once, then ask the curve for values.

**Call:**

```rust
pub fn new(
    x: &'a [T],
    y: &'a [T],
    d: &'a [T],
    extrapolate: Extrapolate,
) -> Result<PiecewiseCubic<'a, T>, Error>
```

**Inputs:**

- `x`: type `&[T]`; unit U (any). The knots. Limits: At least 2; finite; strictly increasing.
- `y`: type `&[T]`; unit V (any). The known values, one for each knot. Limits: Same length as `x`; finite.
- `d`: type `&[T]`; unit V/U. The slope at each knot. Limits: Same length as `x`; finite.
- `extrapolate`: type `Extrapolate`; unit none. What to do for a point outside the knots. Limits: `Extrapolate::Error` (default) or `Extrapolate::EndPiece`.

**Result:** A `PiecewiseCubic<'a, T>`: a checked cubic Hermite curve. It borrows `x`, `y` and `d` (no copy) and keeps the rule. Read them back with `knots()` (unit `U`), `values()` (unit `V`), `slopes()` (unit `V/U`) and `extrapolate()`. These calls do no calculation.

**Errors:**

- `TooFewPoints`: A grid has fewer than 2 knots. Give at least 2 knots.
- `NotIncreasing`: A knot is not larger than the knot before it. Sort the knots and remove repeats. The error gives the grid name and the index.
- `NotFinite`: A knot or a value is NaN or infinite. Remove or replace it. The error gives the slice name and the index.
- `LengthMismatch`: A values, slopes or output slice has the wrong length. Give the length that the error shows.

**Example:**

```rust
use ricemath_interp::{Extrapolate, PiecewiseCubic};
let x = [0.0_f64, 1.0, 2.0];
let y = [0.0, 1.0, 4.0];
let d = [0.0, 2.0, 4.0];
let curve = PiecewiseCubic::new(&x, &y, &d, Extrapolate::Error)?;
println!("{:?}", curve.slopes());
Ok(())
```

```text
[0.0, 2.0, 4.0]
```

**Method:** It checks the data and keeps it.

### `PiecewiseCubic::eval`

**In plain words:** Gives you the value, the slope and the bend of the curve at one point, in one call.

**Call:**

```rust
pub fn eval(&self, t: T) -> Result<[T; 3], Error>
```

**Inputs:**

- `t`: type `T`; unit U. The query point. Limits: Finite. Inside the knots, unless the rule is `Extrapolate::EndPiece`.

**Result:** `[value, first derivative, second derivative]`: `[T; 3]`, units `V`, `V/U` and `V/U²`. At an inner knot, the piece on the right is used.

**Errors:**

- `InvalidInput`: The query point is NaN or infinite. Give a finite point.
- `OutsideGrid`: The point is outside the knots and the rule is `Extrapolate::Error`. Use a point inside the knots, or build with `Extrapolate::EndPiece`.
- `OutOfRange`: The result is not finite in this number type (too large). Scale the data, or use `f64`.

**Example:**

```rust
use ricemath_interp::{Extrapolate, PiecewiseCubic};
let x = [0.0_f64, 1.0, 2.0];
let y = [0.0, 1.0, 4.0];
let d = [0.0, 2.0, 4.0];
let curve = PiecewiseCubic::new(&x, &y, &d, Extrapolate::Error)?;
println!("{:?}", curve.eval(1.5)?);
Ok(())
```

```text
[2.25, 3.0, 2.0]
```

**Method:** It finds the piece and evaluates its cubic and the derivatives of the cubic.

### `PiecewiseCubic::value`

**In plain words:** Tells you the height of the curve at one point.

**Call:**

```rust
pub fn value(&self, t: T) -> Result<T, Error>
```

**Inputs:**

- `t`: type `T`; unit U. The query point. Limits: Finite. Inside the knots, unless the rule is `Extrapolate::EndPiece`.

**Result:** The value, `T`, unit `V`.

**Errors:**

- `InvalidInput`: The query point is NaN or infinite. Give a finite point.
- `OutsideGrid`: The point is outside the knots and the rule is `Extrapolate::Error`. Use a point inside the knots, or build with `Extrapolate::EndPiece`.
- `OutOfRange`: The result is not finite in this number type (too large). Scale the data, or use `f64`.

**Example:**

```rust
use ricemath_interp::{Extrapolate, PiecewiseCubic};
let x = [0.0_f64, 1.0, 2.0];
let y = [0.0, 1.0, 4.0];
let d = [0.0, 2.0, 4.0];
let curve = PiecewiseCubic::new(&x, &y, &d, Extrapolate::Error)?;
println!("{}", curve.value(1.5)?);
Ok(())
```

```text
2.25
```

**Method:** It finds the piece and evaluates its cubic.

### `PiecewiseCubic::derivative`

**In plain words:** Tells you how steep the curve is at one point.

**Call:**

```rust
pub fn derivative(&self, t: T) -> Result<T, Error>
```

**Inputs:**

- `t`: type `T`; unit U. The query point. Limits: Finite. Inside the knots, unless the rule is `Extrapolate::EndPiece`.

**Result:** The first derivative, `T`, unit `V/U`.

**Errors:**

- `InvalidInput`: The query point is NaN or infinite. Give a finite point.
- `OutsideGrid`: The point is outside the knots and the rule is `Extrapolate::Error`. Use a point inside the knots, or build with `Extrapolate::EndPiece`.
- `OutOfRange`: The result is not finite in this number type (too large). Scale the data, or use `f64`.

**Example:**

```rust
use ricemath_interp::{Extrapolate, PiecewiseCubic};
let x = [0.0_f64, 1.0, 2.0];
let y = [0.0, 1.0, 4.0];
let d = [0.0, 2.0, 4.0];
let curve = PiecewiseCubic::new(&x, &y, &d, Extrapolate::Error)?;
println!("{}", curve.derivative(1.5)?);
Ok(())
```

```text
3
```

**Method:** It evaluates the first derivative of the cubic of the piece.

### `PiecewiseCubic::second_derivative`

**In plain words:** Tells you how fast the steepness changes at one point. A large number means a sharp bend.

**Call:**

```rust
pub fn second_derivative(&self, t: T) -> Result<T, Error>
```

**Inputs:**

- `t`: type `T`; unit U. The query point. Limits: Finite. Inside the knots, unless the rule is `Extrapolate::EndPiece`.

**Result:** The second derivative, `T`, unit `V/U²`.

**Errors:**

- `InvalidInput`: The query point is NaN or infinite. Give a finite point.
- `OutsideGrid`: The point is outside the knots and the rule is `Extrapolate::Error`. Use a point inside the knots, or build with `Extrapolate::EndPiece`.
- `OutOfRange`: The result is not finite in this number type (too large). Scale the data, or use `f64`.

**Example:**

```rust
use ricemath_interp::{Extrapolate, PiecewiseCubic};
let x = [0.0_f64, 1.0, 2.0];
let y = [0.0, 1.0, 4.0];
let d = [0.0, 2.0, 4.0];
let curve = PiecewiseCubic::new(&x, &y, &d, Extrapolate::Error)?;
println!("{}", curve.second_derivative(1.5)?);
Ok(())
```

```text
2
```

**Method:** It evaluates the second derivative of the cubic of the piece.

### `PiecewiseCubic::integral`

**In plain words:** Tells you the area under the curve between two points.

**Call:**

```rust
pub fn integral(&self, a: T, b: T) -> Result<T, Error>
```

**Inputs:**

- `a`: type `T`; unit U. The start point. Limits: Finite.
- `b`: type `T`; unit U. The end point. Limits: Finite. If `b` < `a`, the sign changes.

**Result:** The area, `T`, unit `V·U`. If `b` < `a`, the sign changes.

**Errors:**

- `InvalidInput`: A limit of the integral is NaN or infinite. Give finite limits.
- `OutsideGrid`: The point is outside the knots and the rule is `Extrapolate::Error`. Use a point inside the knots, or build with `Extrapolate::EndPiece`.
- `OutOfRange`: The result is not finite in this number type (too large). Scale the data, or use `f64`.

**Example:**

```rust
use ricemath_interp::{Extrapolate, PiecewiseCubic};
let x = [0.0_f64, 1.0, 2.0];
let y = [0.0, 1.0, 4.0];
let d = [0.0, 2.0, 4.0];
let curve = PiecewiseCubic::new(&x, &y, &d, Extrapolate::Error)?;
println!("{}", curve.integral(0.0, 2.0)?);
Ok(())
```

```text
2.6666666666666665
```

**Method:** It adds the exact integral of the cubic of each piece between the two points.

### `cubic_spline_slopes`

**In plain words:** Makes the slopes of the smoothest curve through your points (a cubic spline: the curve bends without a jump in its slope or its bend). Use it for smooth data without noise.

**Call:**

```rust
pub fn cubic_spline_slopes<T: Float>(
    x: &[T],
    y: &[T],
    end: EndCondition<T>,
    work: &mut [T],
    d: &mut [T],
) -> Result<(), Error>
```

**Inputs:**

- `x`: type `&[T]`; unit U (any). The knots. Limits: At least 2; finite; strictly increasing.
- `y`: type `&[T]`; unit V (any). The known values, one for each knot. Limits: Same length as `x`; finite.
- `end`: type `EndCondition<T>`; unit see below. How the spline ends. Limits: See the variants below.
- `work`: type `&mut [T]`; unit none. Buffer for temporary numbers. Limits: At least `x` long.
- `d`: type `&mut [T]`; unit V/U. Output buffer for the slope at each knot. Limits: Length n, the length of `x`.

**Result:** `()`. The slopes are in `d`, unit `V/U`. Give `x`, `y` and `d` to `PiecewiseCubic::new`.

`EndCondition<T>` has four variants: `NotAKnot` (the third derivative is continuous at the second and the second-last knot; with 2 points the spline is the line, with 3 points it is the parabola), `Natural` (the second derivative is 0 at both ends), `Clamped { left, right }` (the slopes at the ends, unit `V/U`) and `SecondDerivative { left, right }` (the second derivatives at the ends, unit `V/U²`). The enum is `#[non_exhaustive]`.

**Errors:**

- `TooFewPoints`: A grid has fewer than 2 knots. Give at least 2 knots.
- `NotIncreasing`: A knot is not larger than the knot before it. Sort the knots and remove repeats. The error gives the grid name and the index.
- `NotFinite`: A knot or a value is NaN or infinite. Remove or replace it. The error gives the slice name and the index.
- `LengthMismatch`: A values, slopes or output slice has the wrong length. Give the length that the error shows.
- `BufferTooShort`: `work` is shorter than `x`. Give a longer `work` slice. The error shows the length that is needed.
- `InvalidInput`: An end value (`left` or `right`) is NaN or infinite. Give finite end values.
- `OutOfRange`: The result is not finite in this number type (too large). Scale the data, or use `f64`.

**Example:**

```rust
use ricemath_interp::{EndCondition, cubic_spline_slopes};
let x = [0.0_f64, 1.0, 2.0, 3.0];
let y = [0.0, 1.0, 8.0, 27.0];
let mut work = [0.0; 4];
let mut d = [0.0; 4];
cubic_spline_slopes(&x, &y, EndCondition::NotAKnot, &mut work, &mut d)?;
println!("{:?}", d);
Ok(())
```

```text
[3.552713678800501e-15, 2.9999999999999982, 12.000000000000004, 26.999999999999993]
```

**Method:** It solves a tridiagonal system of equations for the slopes (the Thomas method).

### `periodic_spline_slopes`

**In plain words:** Makes the slopes for data that repeat, such as the hour of the day or an angle. The curve joins smoothly where the data wrap around.

**Call:**

```rust
pub fn periodic_spline_slopes<T: Float>(
    x: &[T],
    y: &[T],
    work: &mut [T],
    d: &mut [T],
) -> Result<(), Error>
```

**Inputs:**

- `x`: type `&[T]`; unit U (any). The knots. The period is the last knot minus the first. Limits: At least 3; finite; strictly increasing.
- `y`: type `&[T]`; unit V (any). The known values, one for each knot. Limits: Same length as `x`; finite; first value equals last value.
- `work`: type `&mut [T]`; unit none. Buffer for temporary numbers. Limits: At least twice the length of `x` long.
- `d`: type `&mut [T]`; unit V/U. Output buffer for the slope at each knot. Limits: Length n, the length of `x`.

**Result:** `()`. The slopes are in `d`, unit `V/U`. Queries do not wrap: a point outside the knots follows the `Extrapolate` rule.

**Errors:**

- `TooFewPoints`: A grid has fewer than 3 knots. Give at least 3 knots.
- `NotIncreasing`: A knot is not larger than the knot before it. Sort the knots and remove repeats. The error gives the grid name and the index.
- `NotFinite`: A knot or a value is NaN or infinite. Remove or replace it. The error gives the slice name and the index.
- `LengthMismatch`: A values, slopes or output slice has the wrong length. Give the length that the error shows.
- `InvalidInput`: The first and the last value are different. Make `y[0]` equal to `y[n - 1]`.
- `BufferTooShort`: `work` is shorter than twice the length of `x`. Give a longer `work` slice. The error shows the length that is needed.
- `OutOfRange`: The result is not finite in this number type (too large). Scale the data, or use `f64`.

**Example:**

```rust
use ricemath_interp::periodic_spline_slopes;
let x = [0.0_f64, 1.0, 2.0, 3.0, 4.0];
let y = [0.0, 1.0, 0.0, -1.0, 0.0];
let mut work = [0.0; 10];
let mut d = [0.0; 5];
periodic_spline_slopes(&x, &y, &mut work, &mut d)?;
println!("{:?}", d);
Ok(())
```

```text
[1.4999999999999998, 5.551115123125783e-17, -1.5, 0.0, 1.4999999999999998]
```

**Method:** It solves a cyclic tridiagonal system of equations for the slopes.

### `pchip_slopes`

**In plain words:** Makes slopes that never let the curve overshoot your data. Use it when the data only go up or only go down, such as a running total.

**Call:**

```rust
pub fn pchip_slopes<T: Float>(
    x: &[T],
    y: &[T],
    d: &mut [T],
) -> Result<(), Error>
```

**Inputs:**

- `x`: type `&[T]`; unit U (any). The knots. Limits: At least 2; finite; strictly increasing.
- `y`: type `&[T]`; unit V (any). The known values, one for each knot. Limits: Same length as `x`; finite.
- `d`: type `&mut [T]`; unit V/U. Output buffer for the slope at each knot. Limits: Length n, the length of `x`.

**Result:** `()`. The slopes are in `d`, unit `V/U`. This function needs no `work` slice.

**Errors:**

- `TooFewPoints`: A grid has fewer than 2 knots. Give at least 2 knots.
- `NotIncreasing`: A knot is not larger than the knot before it. Sort the knots and remove repeats. The error gives the grid name and the index.
- `NotFinite`: A knot or a value is NaN or infinite. Remove or replace it. The error gives the slice name and the index.
- `LengthMismatch`: A values, slopes or output slice has the wrong length. Give the length that the error shows.
- `OutOfRange`: The result is not finite in this number type (too large). Scale the data, or use `f64`.

**Example:**

```rust
use ricemath_interp::pchip_slopes;
let x = [0.0_f64, 1.0, 2.0, 3.0];
let y = [0.0, 1.0, 1.5, 1.6];
let mut d = [0.0; 4];
pchip_slopes(&x, &y, &mut d)?;
println!("{:?}", d);
Ok(())
```

```text
[1.25, 0.6666666666666666, 0.1666666666666668, 0.0]
```

**Method:** It uses a weighted mean of the neighbour secants (the lines between points), and it sets a slope to 0 where the data change direction.

### `akima_slopes`

**In plain words:** Makes slopes that follow local changes of the data and are not pulled by a far point. Use it for data with a bump.

**Call:**

```rust
pub fn akima_slopes<T: Float>(
    x: &[T],
    y: &[T],
    d: &mut [T],
) -> Result<(), Error>
```

**Inputs:**

- `x`: type `&[T]`; unit U (any). The knots. Limits: At least 2; finite; strictly increasing.
- `y`: type `&[T]`; unit V (any). The known values, one for each knot. Limits: Same length as `x`; finite.
- `d`: type `&mut [T]`; unit V/U. Output buffer for the slope at each knot. Limits: Length n, the length of `x`.

**Result:** `()`. The slopes are in `d`, unit `V/U`. This function needs no `work` slice.

**Errors:**

- `TooFewPoints`: A grid has fewer than 2 knots. Give at least 2 knots.
- `NotIncreasing`: A knot is not larger than the knot before it. Sort the knots and remove repeats. The error gives the grid name and the index.
- `NotFinite`: A knot or a value is NaN or infinite. Remove or replace it. The error gives the slice name and the index.
- `LengthMismatch`: A values, slopes or output slice has the wrong length. Give the length that the error shows.
- `OutOfRange`: The result is not finite in this number type (too large). Scale the data, or use `f64`.

**Example:**

```rust
use ricemath_interp::akima_slopes;
let x = [0.0_f64, 1.0, 2.0, 3.0, 4.0];
let y = [0.0, 1.0, 2.0, 2.0, 2.5];
let mut d = [0.0; 5];
akima_slopes(&x, &y, &mut d)?;
println!("{:?}", d);
Ok(())
```

```text
[1.0, 1.0, 1.0, 0.3333333333333333, 0.75]
```

**Method:** It uses the Akima (1970) weighted mean of the nearby secants.

### `makima_slopes`

**In plain words:** Makes slopes like Akima, with less overshoot on flat parts. Use it for data with flat parts and bumps.

**Call:**

```rust
pub fn makima_slopes<T: Float>(
    x: &[T],
    y: &[T],
    d: &mut [T],
) -> Result<(), Error>
```

**Inputs:**

- `x`: type `&[T]`; unit U (any). The knots. Limits: At least 2; finite; strictly increasing.
- `y`: type `&[T]`; unit V (any). The known values, one for each knot. Limits: Same length as `x`; finite.
- `d`: type `&mut [T]`; unit V/U. Output buffer for the slope at each knot. Limits: Length n, the length of `x`.

**Result:** `()`. The slopes are in `d`, unit `V/U`. This function needs no `work` slice.

**Errors:**

- `TooFewPoints`: A grid has fewer than 2 knots. Give at least 2 knots.
- `NotIncreasing`: A knot is not larger than the knot before it. Sort the knots and remove repeats. The error gives the grid name and the index.
- `NotFinite`: A knot or a value is NaN or infinite. Remove or replace it. The error gives the slice name and the index.
- `LengthMismatch`: A values, slopes or output slice has the wrong length. Give the length that the error shows.
- `OutOfRange`: The result is not finite in this number type (too large). Scale the data, or use `f64`.

**Example:**

```rust
use ricemath_interp::makima_slopes;
let x = [0.0_f64, 1.0, 2.0, 3.0, 4.0];
let y = [0.0, 1.0, 2.0, 2.0, 2.5];
let mut d = [0.0; 5];
makima_slopes(&x, &y, &mut d)?;
println!("{:?}", d);
Ok(())
```

```text
[1.0, 1.0, 0.4285714285714286, 0.2727272727272727, 0.65]
```

**Method:** It uses the modified Akima weights.

### `linear_values_sorted`

**In plain words:** Gives you the values of a `Linear` curve at many points that are already in order.

**Call:**

```rust
pub fn linear_values_sorted<T: Float>(
    line: &Linear<'_, T>,
    t: &[T],
    out: &mut [T],
) -> Result<(), Error>
```

**Inputs:**

- `line`: type `&Linear<'_, T>`; unit none. The checked line. Limits: From `Linear::new`.
- `t`: type `&[T]`; unit U. The query points. Limits: Finite; not decreasing (repeats are fine); may be empty.
- `out`: type `&mut [T]`; unit V. Output buffer for the values. Limits: Same length as `t`.

**Result:** `()`. The values are in `out`, unit `V`. After an error, the entries before the bad point stay written.

**Errors:**

- `LengthMismatch`: A values, slopes or output slice has the wrong length. Give the length that the error shows.
- `InvalidInput`: A query point is NaN or infinite, or the points decrease. Sort the points and give finite points.
- `OutsideGrid`: The point is outside the knots and the rule is `Extrapolate::Error`. Use a point inside the knots, or build with `Extrapolate::EndPiece`.
- `OutOfRange`: The result is not finite in this number type (too large). Scale the data, or use `f64`.

**Example:**

```rust
use ricemath_interp::{Extrapolate, Linear, linear_values_sorted};
let x = [0.0_f64, 1.0, 2.0];
let y = [0.0, 2.0, 3.0];
let line = Linear::new(&x, &y, Extrapolate::Error)?;
let t = [0.0, 0.5, 1.5];
let mut out = [0.0; 3];
linear_values_sorted(&line, &t, &mut out)?;
println!("{:?}", out);
Ok(())
```

```text
[0.0, 1.0, 2.5]
```

**Method:** It walks forward along the knots once, so it needs time in proportion to the knots plus the points.

### `cubic_values_sorted`

**In plain words:** Gives you the values of a `PiecewiseCubic` curve at many points that are already in order.

**Call:**

```rust
pub fn cubic_values_sorted<T: Float>(
    c: &PiecewiseCubic<'_, T>,
    t: &[T],
    out: &mut [T],
) -> Result<(), Error>
```

**Inputs:**

- `c`: type `&PiecewiseCubic<'_, T>`; unit none. The checked cubic curve. Limits: From `PiecewiseCubic::new`.
- `t`: type `&[T]`; unit U. The query points. Limits: Finite; not decreasing (repeats are fine); may be empty.
- `out`: type `&mut [T]`; unit V. Output buffer for the values. Limits: Same length as `t`.

**Result:** `()`. The values are in `out`, unit `V`. After an error, the entries before the bad point stay written.

**Errors:**

- `LengthMismatch`: A values, slopes or output slice has the wrong length. Give the length that the error shows.
- `InvalidInput`: A query point is NaN or infinite, or the points decrease. Sort the points and give finite points.
- `OutsideGrid`: The point is outside the knots and the rule is `Extrapolate::Error`. Use a point inside the knots, or build with `Extrapolate::EndPiece`.
- `OutOfRange`: The result is not finite in this number type (too large). Scale the data, or use `f64`.

**Example:**

```rust
use ricemath_interp::{
    Extrapolate, PiecewiseCubic, cubic_values_sorted, pchip_slopes,
};
let x = [0.0_f64, 1.0, 2.0, 3.0];
let y = [0.0, 1.0, 1.5, 1.6];
let mut d = [0.0; 4];
pchip_slopes(&x, &y, &mut d)?;
let curve = PiecewiseCubic::new(&x, &y, &d, Extrapolate::Error)?;
let t = [0.5, 1.5, 2.5];
let mut out = [0.0; 3];
cubic_values_sorted(&curve, &t, &mut out)?;
println!("{:?}", out);
Ok(())
```

```text
[0.5729166666666666, 1.3125, 1.5708333333333333]
```

**Method:** It walks forward along the knots once, so it needs time in proportion to the knots plus the points.

### `bilinear`

**In plain words:** Tells you the height of a surface at one point when you know the heights on a grid. It is simple and fast, and the surface has creases.

**Call:**

```rust
pub fn bilinear<T: Float>(
    x: &[T],
    y: &[T],
    z: &[T],
    p: [T; 2],
    extrapolate: Extrapolate,
) -> Result<[T; 3], Error>
```

**Inputs:**

- `x`: type `&[T]`; unit X (any). The knots in the first direction. Limits: At least 2; finite; strictly increasing.
- `y`: type `&[T]`; unit Y (any). The knots in the second direction. Limits: At least 2; finite; strictly increasing.
- `z`: type `&[T]`; unit Z (any). The grid values, row-major: `z[i * ny + j]` is at `(x[i], y[j])`. Limits: Length `nx * ny`; finite.
- `p`: type `[T; 2]`; unit X, Y. The query point `[x, y]`. Limits: Finite.
- `extrapolate`: type `Extrapolate`; unit none. What to do for a point outside the knots. Limits: `Extrapolate::Error` (default) or `Extrapolate::EndPiece`.

**Result:** `[value, ∂z/∂x, ∂z/∂y]`: `[T; 3]`, units `Z`, `Z/X` and `Z/Y`.

**Errors:**

- `TooFewPoints`: A grid has fewer than 2 knots. Give at least 2 knots.
- `NotIncreasing`: A knot is not larger than the knot before it. Sort the knots and remove repeats. The error gives the grid name and the index.
- `NotFinite`: A knot or a value is NaN or infinite. Remove or replace it. The error gives the slice name and the index.
- `LengthMismatch`: A values, slopes or output slice has the wrong length. Give the length that the error shows.
- `InvalidInput`: The point has a NaN or infinite part. Give a finite point.
- `OutsideGrid`: The point is outside the knots and the rule is `Extrapolate::Error`. Use a point inside the knots, or build with `Extrapolate::EndPiece`.
- `OutOfRange`: The result is not finite in this number type (too large). Scale the data, or use `f64`.

**Example:**

```rust
use ricemath_interp::{Extrapolate, bilinear};
let x = [0.0_f64, 1.0];
let y = [0.0, 1.0, 2.0];
let z = [0.0, 1.0, 2.0, 1.0, 2.0, 3.0];
let r = bilinear(&x, &y, &z, [0.5, 0.5], Extrapolate::Error)?;
println!("{:?}", r);
Ok(())
```

```text
[1.0, 1.0, 1.0]
```

**Method:** It does linear interpolation in one direction, then in the other.

### `bicubic_slopes`

**In plain words:** Makes the slopes that `bicubic` needs. Call it once for each grid.

**Call:**

```rust
pub fn bicubic_slopes<T: Float>(
    x: &[T],
    y: &[T],
    z: &[T],
    work: &mut [T],
    slopes: &mut [T],
) -> Result<(), Error>
```

**Inputs:**

- `x`: type `&[T]`; unit X (any). The knots in the first direction. Limits: At least 2; finite; strictly increasing.
- `y`: type `&[T]`; unit Y (any). The knots in the second direction. Limits: At least 2; finite; strictly increasing.
- `z`: type `&[T]`; unit Z (any). The grid values, row-major: `z[i * ny + j]` is at `(x[i], y[j])`. Limits: Length `nx * ny`; finite.
- `work`: type `&mut [T]`; unit none. Buffer for temporary numbers. Limits: At least 3 times the larger of `nx` and `ny`.
- `slopes`: type `&mut [T]`; unit Z/X, Z/Y, Z/(X·Y). Output buffer: first the `nx * ny` slopes `∂z/∂x`, then `∂z/∂y`, then the cross slopes `∂²z/∂x∂y`. Limits: Exactly `3 * nx * ny` long.

**Result:** `()`. The slopes are in `slopes`. Give them to `bicubic`.

**Errors:**

- `TooFewPoints`: A grid has fewer than 2 knots. Give at least 2 knots.
- `NotIncreasing`: A knot is not larger than the knot before it. Sort the knots and remove repeats. The error gives the grid name and the index.
- `NotFinite`: A knot or a value is NaN or infinite. Remove or replace it. The error gives the slice name and the index.
- `LengthMismatch`: A values, slopes or output slice has the wrong length. Give the length that the error shows.
- `BufferTooShort`: `work` is shorter than 3 times the larger of `nx` and `ny`. Give a longer `work` slice. The error shows the length that is needed.
- `OutOfRange`: The result is not finite in this number type (too large). Scale the data, or use `f64`.

**Example:**

```rust
use ricemath_interp::bicubic_slopes;
let x = [0.0_f64, 1.0, 2.0];
let y = [0.0, 1.0, 2.0];
let z = [0.0, 0.0, 0.0, 0.0, 1.0, 2.0, 0.0, 2.0, 4.0];
let mut work = [0.0; 9];
let mut slopes = [0.0; 27];
bicubic_slopes(&x, &y, &z, &mut work, &mut slopes)?;
println!("{:?}", &slopes[..9]);
Ok(())
```

```text
[0.0, 1.0, 2.0, 0.0, 1.0, 2.0, 0.0, 1.0, 2.0]
```

**Method:** It fits a not-a-knot cubic spline along each row and each column.

### `bicubic`

**In plain words:** Tells you the height of a smooth surface at one point when you know the heights on a grid. Use it when a surface with creases is not good enough.

**Call:**

```rust
pub fn bicubic<T: Float>(
    x: &[T],
    y: &[T],
    z: &[T],
    slopes: &[T],
    p: [T; 2],
    extrapolate: Extrapolate,
) -> Result<[T; 3], Error>
```

**Inputs:**

- `x`: type `&[T]`; unit X (any). The knots in the first direction. Limits: At least 2; finite; strictly increasing.
- `y`: type `&[T]`; unit Y (any). The knots in the second direction. Limits: At least 2; finite; strictly increasing.
- `z`: type `&[T]`; unit Z (any). The grid values, row-major: `z[i * ny + j]` is at `(x[i], y[j])`. Limits: Length `nx * ny`; finite.
- `slopes`: type `&[T]`; unit Z/X, Z/Y, Z/(X·Y). The numbers that `bicubic_slopes` wrote for the same grid. Limits: Exactly `3 * nx * ny` long; finite.
- `p`: type `[T; 2]`; unit X, Y. The query point `[x, y]`. Limits: Finite.
- `extrapolate`: type `Extrapolate`; unit none. What to do for a point outside the knots. Limits: `Extrapolate::Error` (default) or `Extrapolate::EndPiece`.

**Result:** `[value, ∂z/∂x, ∂z/∂y]`: `[T; 3]`, units `Z`, `Z/X` and `Z/Y`.

**Errors:**

- `TooFewPoints`: A grid has fewer than 2 knots. Give at least 2 knots.
- `NotIncreasing`: A knot is not larger than the knot before it. Sort the knots and remove repeats. The error gives the grid name and the index.
- `NotFinite`: A knot or a value is NaN or infinite. Remove or replace it. The error gives the slice name and the index.
- `LengthMismatch`: A values, slopes or output slice has the wrong length. Give the length that the error shows.
- `InvalidInput`: The point has a NaN or infinite part. Give a finite point.
- `OutsideGrid`: The point is outside the knots and the rule is `Extrapolate::Error`. Use a point inside the knots, or build with `Extrapolate::EndPiece`.
- `OutOfRange`: The result is not finite in this number type (too large). Scale the data, or use `f64`.

**Example:**

```rust
use ricemath_interp::{Extrapolate, bicubic, bicubic_slopes};
let x = [0.0_f64, 1.0, 2.0];
let y = [0.0, 1.0, 2.0];
let z = [0.0, 0.0, 0.0, 0.0, 1.0, 2.0, 0.0, 2.0, 4.0];
let mut work = [0.0; 9];
let mut slopes = [0.0; 27];
bicubic_slopes(&x, &y, &z, &mut work, &mut slopes)?;
let r = bicubic(&x, &y, &z, &slopes, [0.5, 1.5], Extrapolate::Error)?;
println!("{:?}", r);
Ok(())
```

```text
[0.75, 1.5, 0.5]
```

**Method:** It evaluates a cubic patch (a small surface piece) built from the values and the slopes at the four corners of the cell.

## Errors

Functions that can fail return the non-exhaustive `Error` enum.
It implements `Display` and `core::error::Error`. Match it with a fallback arm.


## Number types

The sealed `Float` trait supports only `f32` and `f64`.
`f32` has about 7 digits. `f64` has about 16 digits. Use `f64` unless your data are `f32`.
To select the type, write a knot or a buffer with `_f32` or `_f64`.
All inputs to a call use that type. Every function on this page works for both types.

Each function `name` takes `f64`. The form `name_f32` takes `f32` and rounds the result one time. The form `name_u` takes measured numbers, each with its standard deviation. The form `name_ratio` takes integers and exact ratios. When the function has an exact formula in the list, `name_ratio` gives an exact `Fraction`; otherwise it gives the `f64` result. A 64-bit integer that `f64` cannot hold is an error, not a rounded number. The file `docs/number-forms.tsv` has the list of the forms of each function.

Examples, with their output: `bspline_value(&[0.0, 0.0, 1.0, 1.0], &[1.0, 3.0], 1, 0.5)` gives `2.0`. `bspline_value_f32` with the same numbers gives `2.0`. `bspline_value_ratio(&[0, 0, 1, 1], &[1, 3], 1, (1, 2), &mut work)` gives `2.0`, where `work` is an `f64` buffer that you give.

## Accuracy

The [validation report](https://github.com/ricemath/ricemath-interp/blob/main/docs/validation-report.json) has 60 entries: 5,872 replayed test rows, with 939 rows that expect an error.
Each result was compared with an exact calculation with rational numbers and with a second calculation at 60 digits (mpmath).
A third, coarse check used scipy in double precision. Properties such as interpolation at the knots, scale, monotonicity and periodic ends were also tested.
Batch values were compared with scalar evaluation.
The largest error ratios in the report are 0.1254 (`f64`) and 0.1215 (`f32`), where ratio = `abs(result - exact) / (k * eps * scale)`. A ratio of at most 1 passes.
These are measurements with a scale and a tolerance for each row. They are not a uniform relative-error guarantee.

## Sources

The code was written new from the formulas of the methods. It uses no code of another interpolation library.
The methods are:

- Linear and cubic Hermite curves, cubic spline end conditions and tensor products: textbooks by de Boor and Moler.
- Monotone PCHIP slopes: Fritsch and Carlson (1980), and Fritsch and Butland (1984).
- Akima slopes: Akima (1970). Makima slopes: Moler (2019).
- Binary search for the piece, and bilinear interpolation: standard methods.

The authors did not read these sources for the first release. [PROVENANCE.md](https://github.com/ricemath/ricemath-interp/blob/main/PROVENANCE.md) has the table with the Read column, the tools used to check the results, and the licences.

## Release notes

**0.1.2 (2026-12-14)**

- New pages. Each function has a section in plain words with its inputs, its result, its errors and an example.
- New feature `simd`, off by default. With it, `linear_values_sorted` and `cubic_values_sorted` use AVX2 (x86-64) or NEON (ARM64) kernels. Each result has the same bits as before. The new module `simd` has `batch_kernel`, which names the kernel in use, and `force_scalar`, a test hook.
- No change to the other functions or their results.

**0.1.1 (2026-12-08)**

- A fix release of 0.1.0. The functions are the same.

**0.1.0 (2026-12-08)**

- First release of the crate `ricemath-interp` on crates.io.
- Interpolation for `f32` and `f64`, with `no_std` support and no memory allocation. Bad inputs give an `Error`.
- Grid helpers `check_grid`, `check_values` and `find_interval`, and the outside-grid rule `Extrapolate`.
- `Linear` and `PiecewiseCubic`: values, derivatives (also second derivatives for cubics) and integrals.
- Spline slopes: `EndCondition` and `cubic_spline_slopes` (not-a-knot, natural, clamped, second derivative given) and `periodic_spline_slopes` for repeating data.
- Monotone `pchip_slopes`, and `akima_slopes` and `makima_slopes`.
- Sorted batch evaluation with `cubic_values_sorted` and `linear_values_sorted`.
- Grid surfaces: `bilinear`, and the smooth `bicubic_slopes` and `bicubic`.
- A [validation report](https://github.com/ricemath/ricemath-interp/blob/main/docs/validation-report.json) with measured errors for both number types.

The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-interp/blob/main/CHANGELOG.md).

## Help

Ask a question or report a problem on the [issues page](https://github.com/ricemath/ricemath-interp/issues).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-interp/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-interp/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
