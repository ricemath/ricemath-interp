# interp, for C# and .NET

**Languages:** [Rust](https://github.com/ricemath/ricemath-interp/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-interp/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-interp/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-interp/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-interp/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-interp/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-interp/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-interp/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-interp/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-interp/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-interp/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-interp/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-interp/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-interp/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-interp/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-interp/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-interp/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-interp/blob/main/vb/README.md)

Sometimes you know a value at only a few places. For example, you measure the temperature at 8:00, 12:00 and 16:00. You want to know the temperature at 10:30. This library works out that missing value. This is called interpolation. It also tells you how fast the value changes (the slope), and the total amount under the curve (the area).

The assembly is `RiceMath.Interp`. It targets `net10.0`. It calls the C library `ricemath_interp_capi` with `LibraryImport` and needs no other package. Use it from C#, F# or Visual Basic.

## Install

```text
dotnet add package RiceMath.Interp --version 0.1.2
```

If the registry does not have this version, build it from the source:

```text
git clone https://github.com/ricemath/ricemath-interp
cd ricemath-interp
cargo build --release -p ricemath-interp-capi
dotnet build csharp/src/RiceMath.Interp.csproj -c Release
dotnet add <your project>.csproj reference csharp/src/RiceMath.Interp.csproj
export RICEMATH_INTERP_LIB=$PWD/target/release/libricemath_interp_capi.so
```

The environment variable `RICEMATH_INTERP_LIB` names the C library file. On macOS the file is `libricemath_interp_capi.dylib`. On Windows it is `ricemath_interp_capi.dll`.

The NuGet package `RiceMath.Interp` holds the C library, so you install no C library. It has no package dependency. The package has the C library in `runtimes/<platform>/native` for these platforms: `linux-x64`, `linux-arm64`, `osx-x64`, `osx-arm64` and `win-x64`.

`win-arm64` is not built (the release workflows do not build it), so the package has no library for Windows on Arm. On that platform, build the C library yourself and set `RICEMATH_INTERP_LIB`.

You can also add a reference to `RiceMath.Interp.dll` (or to its project) and put the C library `ricemath_interp_capi` where the program finds it. The file is `libricemath_interp_capi.so` on Linux, `libricemath_interp_capi.dylib` on macOS and `ricemath_interp_capi.dll` on Windows.

The assembly looks for the library in this order:

1. The file named by the environment variable `RICEMATH_INTERP_LIB`.
2. The library of the package: the folder `runtimes/<platform>/native` or the folder of the program.
3. The system search (for example `LD_LIBRARY_PATH` or the `PATH`).

When none works, the call throws a `DllNotFoundException`. Its message names `RICEMATH_INTERP_LIB` and the file name that it expects.

## Example

This program builds a smooth curve through five points of `y = x * x * x`, reads it at 2.5, and finds the area from 1 to 3. Then it shows an error.

```csharp
using RiceMath.Interp;

double[] x = [0.0, 1.0, 2.0, 3.0, 4.0];
double[] y = [0.0, 1.0, 8.0, 27.0, 64.0];

// Slopes of a not-a-knot cubic spline, then the value, slope and curvature at 2.5.
double[] d = Interp.CubicSplineSlopes(x, y, End.NotAKnot());
Eval3 e = Interp.CubicEval(x, y, d, Extrapolate.Error, 2.5);
Console.WriteLine($"value {e.Value}, slope {e.Derivative}, curvature {e.SecondDerivative}");

// The area under the curve from 1 to 3.
Console.WriteLine($"area {Interp.CubicIntegral(x, y, d, Extrapolate.Error, 1.0, 3.0)}");

// Points that do not increase: the call throws, and the program goes on.
try
{
    Interp.PchipSlopes([0.0, 1.0, 1.0], [1.0, 2.0, 3.0]);
}
catch (InterpException ex)
{
    Console.WriteLine($"error {ex.Kind} in {ex.Field} at index {ex.Index}");
}
```

<!-- expected output of csharp/examples/Example/Program.cs -->
```text
value 15.625000000000002, slope 18.750000000000004, curvature 15
area 20
rational 15.625
error NotIncreasing in x at index 2
```

### F# example

```fsharp
open RiceMath.Interp

let x = [| 0.0; 1.0; 2.0; 3.0; 4.0 |]
let y = [| 0.0; 1.0; 8.0; 27.0; 64.0 |]
let d = Interp.CubicSplineSlopes(x, y, End.NotAKnot())
let e = Interp.CubicEval(x, y, d, Extrapolate.Error, 2.5)
printfn "value %g, slope %g" e.Value e.Derivative
```

### Visual Basic example

```vb
Imports RiceMath.Interp

Module Example
    Sub Main()
        Dim x As Double() = {0.0, 1.0, 2.0, 3.0, 4.0}
        Dim y As Double() = {0.0, 1.0, 8.0, 27.0, 64.0}
        Dim d As Double() = Interp.CubicSplineSlopes(x, y, [End].NotAKnot())
        Dim e As Eval3 = Interp.CubicEval(x, y, d, Extrapolate.Error, 2.5)
        Console.WriteLine("value " & e.Value & ", slope " & e.Derivative)
    End Sub
End Module
```

## How to read an error

A call that the C library rejects throws one `InterpException`. The process does not stop. A status number of the C library never reaches you. The exception has these members:

- `Kind`: the kind of error, as the enum `ErrorKind`: `TooFewPoints`, `NotIncreasing`, `NotFinite`, `LengthMismatch`, `BufferTooShort`, `InvalidInput`, `OutsideGrid`, `OutOfRange`, `NullPointer`, `Panic` or `UnknownError`.
- `Field`: the name of the bad input (for example `x`). It is empty when there is none.
- `Index`: the place of the bad value in the list, or `null`.
- `Expected` and `Found`: counts, or `null`. `ExpectedValue` and `FoundValue`: numbers, or `null`.
- `Reason`: a short text from the library.
- `ArgumentPosition`: the position of the argument in the C call, or -1.

A list with a wrong length throws `LengthMismatch` before the C call, with `Field` set to the name of the short list.

## The functions

Every method is a static method of the class `Interp`. Each method that has two forms takes `double` for the 64-bit form, and an overload takes `float` for the 32-bit form. A list is a `ReadOnlySpan<double>` or a `ReadOnlySpan<float>`: pass an array, a `Span` or a collection expression. The result is a new array, or a `readonly record struct`: `Eval2` (value, derivative), `Eval3` (value, derivative, second derivative) or `Surface` (value, dx, dy). The knots `x` must be finite and must increase. Units are yours: the slope has the unit of `y` divided by the unit of `x`, and the area has the unit of `y` times the unit of `x`. `Extrapolate.Error` gives an error outside the knots. `Extrapolate.EndPiece` continues the end piece. No function of the library takes a callback.

### Check your data

### `CheckGrid`

**In plain words:** Tells you if a list of knots is good to use. Use it when the list comes from a file or a user.

`CheckGrid(x, minPoints)`. Tells you if a list of knots is good to use: enough points, every point finite, every point larger than the one before. Use it for data from a file or a user. Result: nothing. It throws `TooFewPoints`, `NotFinite` or `NotIncreasing`.

### `CheckValues`

**In plain words:** Tells you if a list of values is good to use with a list of knots. Use it before you give the values to a function.

`CheckValues(v)`. Tells you if every value in a list is a finite number. Result: nothing. It throws `NotFinite` with the index of the first bad value.

### `FindInterval`

**In plain words:** Tells you which piece of the knot list holds your point. Use it when you write your own code to pick a piece.

`FindInterval(x, t)`. Finds the piece of the grid that holds the point `t`. Inputs: the knots `x` and the point `t`. Result: the index of the piece, an `int`. It throws when `t` is not a number or is outside the knots.

### Straight lines between points

### `LinearEval`

**In plain words:** Gives you the value and the steepness of the line at one point, in one call.

`LinearEval(x, y, extrapolate, t)`. The value of the broken line through the points, and its slope, at `t`. Result: an `Eval2`.

### `LinearIntegral`

**In plain words:** Tells you the area under the line between two points. Use it for a total, such as the distance when you know the speed.

`LinearIntegral(x, y, extrapolate, a, b)`. The area under the broken line from `a` to `b`. A `b` smaller than `a` gives a negative number. Result: a `double` (or `float`).

### `LinearValuesSorted`

**In plain words:** Gives you the values of a `Linear` curve at many points that are already in order.

`LinearValuesSorted(x, y, extrapolate, t)`. The values of the broken line at a sorted list of points `t`, in one pass. Result: an array with one value for each point in `t`.

### Smooth curves from points and slopes

### `PiecewiseCubicEval`

**In plain words:** Gives you the value, the slope and the bend of the curve at one point, in one call.

`CubicEval(x, y, d, extrapolate, t)`. The value, the slope and the second derivative at `t` of the smooth curve made from the points `x`, `y` and the slopes `d`. Result: an `Eval3`.

### `PiecewiseCubicIntegral`

**In plain words:** Tells you the area under the curve between two points.

`CubicIntegral(x, y, d, extrapolate, a, b)`. The area under the smooth curve from `a` to `b`. Result: a number.

### `CubicValuesSorted`

**In plain words:** Gives you the values of a `PiecewiseCubic` curve at many points that are already in order.

`CubicValuesSorted(x, y, d, extrapolate, t)`. The values of the smooth curve at a sorted list of points `t`, in one pass. Result: an array with one value for each point in `t`.

### Slopes for smooth curves

Each of these takes the knots `x` and the values `y` (at least 2 points, one value for each knot) and gives an array of slopes, one for each knot. Pass the slopes to `CubicEval`, `CubicIntegral` or `CubicValuesSorted`.

### `CubicSplineSlopes`

**In plain words:** Makes the slopes of the smoothest curve through your points (a cubic spline: the curve bends without a jump in its slope or its bend). Use it for smooth data without noise.

`CubicSplineSlopes(x, y, end)`. The slopes of the smoothest curve through your points (a cubic spline). The `End` says how the curve ends: `End.NotAKnot()`, `End.Natural()`, `End.Clamped(left, right)` (you give the end slopes) or `End.SecondDerivative(left, right)` (you give the end bends).

### `PeriodicSplineSlopes`

**In plain words:** Makes the slopes for data that repeat, such as the hour of the day or an angle. The curve joins smoothly where the data wrap around.

`PeriodicSplineSlopes(x, y)`. The slopes of a spline for data that repeats, such as a wave or the hour of the day. The first and last value must agree; the curve joins smoothly at the wrap-around. It needs at least 3 points.

### `PchipSlopes`

**In plain words:** Makes slopes that never let the curve overshoot your data. Use it when the data only go up or only go down, such as a running total.

`PchipSlopes(x, y)`. The slopes of a curve that does not overshoot data that only rises or only falls (PCHIP).

### `AkimaSlopes`

**In plain words:** Makes slopes that follow local changes of the data and are not pulled by a far point. Use it for data with a bump.

`AkimaSlopes(x, y)`. The slopes of an Akima spline: slopes that follow the local data, so a bump does not shake the whole curve.

### `MakimaSlopes`

**In plain words:** Makes slopes like Akima, with less overshoot on flat parts. Use it for data with flat parts and bumps.

`MakimaSlopes(x, y)`. The slopes of the modified Akima spline (makima): like Akima, with less swing at flat parts.

### Surfaces on a grid

The values `z` are a list of `x.Length * y.Length` numbers; `z[i * y.Length + j]` is the value at `(x[i], y[j])`.

### `Bilinear`

**In plain words:** Tells you the height of a surface at one point when you know the heights on a grid. It is simple and fast, and the surface has creases.

`Bilinear(x, y, z, px, py, extrapolate)`. Reads a value from a table on a rectangular grid at the point `(px, py)`, with flat patches joined by straight lines. Result: a `Surface`: the value, the slope in x and the slope in y.

### `BicubicSlopes`

**In plain words:** Makes the slopes that `bicubic` needs. Call it once for each grid.

`BicubicSlopes(x, y, z)`. Makes the slopes that the smooth surface needs. Result: an array of `3 * x.Length * y.Length` numbers. Pass it to `Bicubic`.

### `Bicubic`

**In plain words:** Tells you the height of a smooth surface at one point when you know the heights on a grid. Use it when a surface with creases is not good enough.

`Bicubic(x, y, z, slopes, px, py, extrapolate)`. Reads a smooth value from the table at `(px, py)`. Result: a `Surface`.

### B-splines and smoothing splines

A B-spline of degree `k` (0 to 7) has the knots `t` and the coefficients `c`; it has `c.Length + k + 1` knots. Each method comes in a `double` form and a `float` form.

### `BsplineInterpolate`

**In plain words:** Draws a smooth curve of degree `k` through your points. Call it first; the options come after.

`BsplineInterpolate(x, y, k)`. The `x` values rise. Result: the knots and the coefficients, as a tuple `(T, C)`. `BsplineInterpolateEnd(x, y, k, end, left, right)` picks the ends: `BsplineEnd.NotAKnot`, `Natural` or `Clamped` (odd `k`). `BsplineInterpolateKnots(t, x, y, k)` uses knots that you give. `BsplineLeastSquares(t, x, y, k)` fits a curve to more points than coefficients.

### `BsplineValue`

**In plain words:** Reads the curve at one point.

`BsplineValue(t, c, k, x)`. `x` is inside the knots. `BsplineDerivative(t, c, k, x, order, extrapolate)` gives a slope, and `BsplineIntegral(t, c, k, a, b)` gives the area under the curve. `BsplineBasis(t, k, x)` and `BsplineBasisDerivs(t, k, x, order)` give the `k + 1` basis values that are not 0 and the span index. `BsplineInsertKnot(t, c, k, x)` adds a knot and keeps the curve.

```csharp
double[] t = [0.0, 0.0, 1.0, 1.0];
double[] c = [0.0, 1.0];
Console.WriteLine(Interp.BsplineValue(t, c, 1, 0.25));
```

The output is `0.25`.

### Rational interpolation without poles (Floater-Hormann)

A rational curve through your points that has no poles for any real `t`. Use it when a polynomial swings at the ends. The blending degree `d` is 0 to `x.Length - 1`; 3 is a good start. Each method has a `double` form and a `float` form.

### `FloaterHormann`

**In plain words:** Draws a rational curve through your points and reads it at one point. Call this first; the others come after.

`FloaterHormann(x, y, d, t, extrapolate)`. The `x` values rise (at least 2 values); `y` has the same length. Result: the value at `t`, in the unit of `y`. `Extrapolate.Error` throws `OutsideGrid` when `t` is outside `x`; `Extrapolate.EndPiece` continues the formula. It throws `InvalidInput` when `d` is too large.

### `FloaterHormannWeights`

`FloaterHormannWeights(x, d)`. Result: one weight for each node. Keep them to read many points.

### `BarycentricRationalEval`

`BarycentricRationalEval(x, y, w, t, extrapolate)`. Reads the curve with the weights `w` of `FloaterHormannWeights`. Result: the value at `t`.

### `BarycentricRationalDerivative`

`BarycentricRationalDerivative(x, y, w, t, extrapolate)`. Like `BarycentricRationalEval`. Result: the slope at `t`, in the unit of `y` per unit of `x`.

### `SmoothingSplineLambda`

**In plain words:** Draws a smooth curve near noisy points. A larger `lambda` gives a smoother curve.

`SmoothingSplineLambda(x, y, w, lambda)`. `x` rises and has at least 3 values; `w` is `null` for equal weights, or one weight above 0 for each point. Result: a `SmoothingFit` with `Fit` and `Slopes` at the points (give them to `CubicEval`), `Lambda`, `Edf` (effective degrees of freedom) and `Sse` (weighted squared error). `SmoothingSplineSse(x, y, w, target)` finds the `lambda` that gives the squared error `target`. `SmoothingSplineGcv(x, y, w)` picks `lambda` by cross-validation.

### `BsplineInterpolateEnd`

`BsplineInterpolateEnd(x, y, k, end, left, right)`. Like `BsplineInterpolate`, with the ends `BsplineEnd.NotAKnot`, `Natural` or `Clamped` (odd `k`; `left` and `right` hold `(k - 1) / 2` slopes for `Clamped`).

### `BsplineInterpolateKnots`

`BsplineInterpolateKnots(t, x, y, k)`. Interpolates with knots that you give. Result: the coefficients.

### `BsplineLeastSquares`

`BsplineLeastSquares(t, x, y, k)`. Fits a curve with the knots `t` to more points than coefficients. Result: the coefficients.

### `BsplineDerivative`

`BsplineDerivative(t, c, k, x, order, extrapolate)`. The slope of the given order at `x`.

### `BsplineIntegral`

`BsplineIntegral(t, c, k, a, b)`. The area under the curve from `a` to `b`.

### `BsplineBasis`

`BsplineBasis(t, k, x)`. The `k + 1` basis values that are not 0 at `x`, and the span index.

### `BsplineBasisDerivs`

`BsplineBasisDerivs(t, k, x, order)`. The basis values and their derivatives up to `order`, row by row, and the span index.

### `BsplineInsertKnot`

`BsplineInsertKnot(t, c, k, x)`. Adds a knot and keeps the curve. Result: the new knots and coefficients.

### `SmoothingSplineSse`

`SmoothingSplineSse(x, y, w, target)`. Finds the `lambda` that gives the weighted squared error `target`. Result: a `SmoothingFit`.

### `SmoothingSplineGcv`

`SmoothingSplineGcv(x, y, w)`. Picks `lambda` by generalized cross-validation. Result: a `SmoothingFit`.

### Grids in 3 and more dimensions

A grid has 1 to 8 axes. Each axis rises and has at least 2 knots. `z` holds the values row by row, with the last axis changing fastest: for axes of 2, 3 and 2 knots, `z[(i * 3 + j) * 2 + k]`. `outside` is `Outside.Error` (the default), `Edge` (the nearest edge value) or `Extend` (the end cell goes on). Each method comes in a `double` form and a `float` form.

### `LinearNd`

**In plain words:** Reads a straight-line blend of the grid values at one point, for any number of axes. Call it first; the options come after.

`LinearNd(axes, z, p)`. `axes` is an array with one array of knots for each axis, and `p` has one coordinate for each axis. Result: the value. The method `LinearNdGrad` also gives the slope along each axis, as a tuple `(Value, Gradient)`. The method `NearestNd` gives the value of the nearest knot. A point outside the grid throws `InterpException` with the kind `OutsideGrid`, unless `outside` says otherwise.

```csharp
double[][] axes = [[0.0, 1.0], [0.0, 2.0]];
Console.WriteLine(Interp.LinearNd(axes, [0.0, 1.0, 2.0, 3.0], [0.5, 1.0]));
```

The output is `1.5`.

### `LinearNdGrad`

`LinearNdGrad(axes, z, p)`. Like `LinearNd`; the tuple `(Value, Gradient)` has one slope for each axis.

### `NearestNd`

`NearestNd(axes, z, p)`. The value of the knot nearest to `p`. At a tie the lower knot is taken.

### `Linear3`

**In plain words:** The same for 3 axes. It gives the value and the 3 slopes.

`Linear3(x, y, w, z, p)`. Result: `[value, d/dx, d/dy, d/dw]`.

### `TricubicSlopes`

**In plain words:** Prepares a smooth 3-axis surface. Call it once, then call `Tricubic` as often as you like.

`TricubicSlopes(x, y, w, z)`. Each axis needs at least 4 knots to reproduce a cubic exactly. Result: `7 * nx * ny * nw` slopes. `Tricubic(x, y, w, z, slopes, p)` gives `[value, d/dx, d/dy, d/dw]`.

### `Tricubic`

`Tricubic(x, y, w, z, slopes, p)`. See `TricubicSlopes`.

### Scattered points

Points are given one after the other: `pts[i * dim + k]`, for `dim` 1, 2 or 3. `RbfKernel` is `ThinPlate`, `Cubic`, `Gaussian` or `Multiquadric`.

### `RbfFit`

**In plain words:** Fits a smooth surface through scattered points. Call it once, then read the surface with `RbfValue`.

`RbfFit(kernel, dim, pts, y, shape, smoothing)`. `shape` sets the width of the `Gaussian` and `Multiquadric` kernels; the other kernels ignore it. `smoothing` is 0 for a surface through every point. Result: the tuple `(Coefficients, Condition)`. A very large `Condition` means the answer is not reliable; the library then throws `InterpException`. Two equal points also throw. About 1000 points is the largest sensible size for `double`.

### `RbfValue`

`RbfValue(kernel, dim, pts, coef, shape, p)`. `coef` comes from `RbfFit`. Result: the value at `p`.

### `IdwValue`

**In plain words:** Averages the values of the points, with the near points counting more.

`IdwValue(dim, pts, y, power, p)`. `power` is 1 or more; a larger value favours the nearest points. At a given point the result is its own value.

### Derivatives and uncertainty

**In plain words:** Finds the weights of a finite-difference derivative, the derivative of sampled data, and an interpolated value together with its uncertainty.

The class `Interp` has a method for each function of the modules `fd_weights` and `uncertain` of the C library: `FdWeights`, `FdWeightsAllOrders`, `FdStencilUniform`, `DerivativeSampled`, `DerivativeAt`, `DerivativeSampledU`, `DerivativeAtU`, `NoiseGain`, `InfluenceWeightsLinear`, `InfluenceWeightsCubic`, `LinearU`, `LinearUCov`, `LinearUXq`, `CovarianceBetweenLinear`, `CubicU`, `CubicUCov`, `CubicUXq`, `CovarianceBetweenCubic`, `PchipU`, `PchipUXq`, `AkimaU` and `AkimaUXq`. Each has a `double` form and a `float` form. The `float` form of `FdStencilUniform` takes a `Span<float>` for the weights and returns the number of points.

Inputs are spans of knots `x`, values `y` and uncertainties `uY` (units of `y`), or a covariance matrix `cov` of n*n values, row-major. `xq` is the query point in the units of `x`. A result with an uncertainty is a tuple `(Value, Uncertainty)`; `PchipU` and `AkimaU` add `RuleSwitch`, true when the slope rule switches. `DerivativeSampledU` gives two arrays. A bad input throws `InterpException`. The test mode `derivs` replays `tests/fd_weights_data` and `tests/uncertain_data`.

### The version

#### `Version`

`Version()`. The version text of the C library, as a `string`.

## Functions without a method

Not in this language: Linear::new, Linear::value, Linear::derivative, PiecewiseCubic::new, PiecewiseCubic::value, PiecewiseCubic::derivative, PiecewiseCubic::second_derivative

The C library has no function for these. The knots, values and slopes go to each call as spans, so there is no curve object to build. `LinearEval`, `CubicEval` and the `...ValuesSorted` methods give the value and the slopes.

The AAA rational approximation has two methods, each in the `double` and the `float` form. `AaaFit` takes `z`, `f`, a tolerance and a largest number of support points. It gives the support points, their values and the weights in one array of 3 * m numbers. `AaaEval` takes such an array and `x`, and gives the value at `x`.

These functions of the C library have no method. Each has a reason.

- `rm_interp_check_grid_ratio`: the number forms of this language come with their own task.
- `rm_interp_check_grid_i64`: the number forms of this language come with their own task.
- `rm_interp_check_values_ratio`: the number forms of this language come with their own task.
- `rm_interp_check_values_i64`: the number forms of this language come with their own task.
- `rm_interp_find_interval_ratio`: the number forms of this language come with their own task.
- `rm_interp_find_interval_i64`: the number forms of this language come with their own task.

- `rm_interp_bspline_work_len`: each B-spline method sizes and allocates its own work array; the caller passes no work buffer.
- `rm_interp_rbf_tail_len`: `RbfFit` allocates the complete coefficient array with `rbf_coef_len`; the caller supplies no separate polynomial tail.
- `rm_interp_smoothing_spline_work_len`: each smoothing-spline method sizes and allocates its own work array; the caller passes no work buffer.

- `rm_interp_error_kind`: it turns a status number into an error kind; the library does it for you and throws `InterpException`, so no number reaches you.
- `rm_interp_error_kind_name`: it names an error kind from a status number; `ErrorKind` and `InterpException.Kind` give the name.
- `rm_interp_status_name`: it names a status number; no status number reaches you, because every failure is an `InterpException`.

## Release notes

- 0.1.0: first C# package. It has every function of the C library that does not give a status number, in the `double` form and the `float` form, and tests that replay the test files of the repository.

The page of the C# files is at https://github.com/ricemath/ricemath-interp/tree/main/csharp .

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-interp/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-interp/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
