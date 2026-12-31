# interp, for Visual Basic

**Languages:** [Rust](https://github.com/ricemath/ricemath-interp/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-interp/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-interp/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-interp/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-interp/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-interp/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-interp/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-interp/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-interp/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-interp/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-interp/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-interp/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-interp/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-interp/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-interp/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-interp/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-interp/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-interp/blob/main/vb/README.md)

Sometimes you know a value at only a few places. For example, you measure the temperature at 8:00, 12:00 and 16:00. You want to know the temperature at 10:30. This library works out that missing value. This is called interpolation. It also tells you how fast the value changes (the slope), and the total amount under the curve (the area).

This page is for Visual Basic (VB.NET) on .NET 10 or newer. A Visual Basic program calls the C# assembly `RiceMath.Interp`. There is no second package. VBA in Office (Excel macros) is not covered here: for Excel, use the page [Excel](https://github.com/ricemath/ricemath-interp/blob/main/docs/excel.md).

## Install

```text
dotnet add package RiceMath.Interp --version 0.1.2
```

If the registry does not have this version, build it from the source:

```text
git clone https://github.com/ricemath/ricemath-interp
cd ricemath-interp
cargo build --release -p ricemath-interp-capi
export RICEMATH_INTERP_LIB=$PWD/target/release/libricemath_interp_capi.so
```

Then add a project reference to `csharp/src/RiceMath.Interp.csproj` in your `.vbproj` file:

```xml
<ItemGroup>
  <ProjectReference Include="csharp/src/RiceMath.Interp.csproj" />
</ItemGroup>
```

The environment variable `RICEMATH_INTERP_LIB` names the C library file. On macOS the file is `libricemath_interp_capi.dylib`. On Windows it is `ricemath_interp_capi.dll`.

## Example

This program builds a smooth curve through five points of `y = x * x * x`, reads it at 2.5, and finds the area from 1 to 3. It reads a value with a standard deviation. Then it shows an error. The file is `vb/example/Program.vb`.

```vb
Imports RiceMath.Interp

Module Program
    Sub Main()
        Dim x As Double() = {0.0, 1.0, 2.0, 3.0, 4.0}
        Dim y As Double() = {0.0, 1.0, 8.0, 27.0, 64.0}

        ' Slopes of a not-a-knot cubic spline, then the value, slope and curvature at 2.5.
        Dim d As Double() = Interp.CubicSplineSlopes(x, y, [End].NotAKnot())
        Dim e As Eval3 = Interp.CubicEval(x, y, d, Extrapolate.Error, 2.5)
        Console.WriteLine($"value {e.Value}, slope {e.Derivative}, curvature {e.SecondDerivative}")

        ' The area under the curve from 1 to 3.
        Console.WriteLine($"area {Interp.CubicIntegral(x, y, d, Extrapolate.Error, 1.0, 3.0)}")

        ' A value with a standard deviation: two points, each with a standard deviation of 0.2.
        Dim m = Interp.LinearU({0.0, 1.0}, {10.0, 20.0}, {0.2, 0.2}, 0.5)
        Console.WriteLine($"measured {m.Value} +/- {Math.Round(m.Uncertainty, 6)}")

        ' Points that do not increase: the call throws, and the program goes on.
        Try
            Interp.PchipSlopes({0.0, 1.0, 1.0}, {1.0, 2.0, 3.0})
        Catch ex As InterpException
            Console.WriteLine($"error {ex.Kind} in {ex.Field} at index {ex.Index}")
        End Try
    End Sub
End Module
```

<!-- expected output of vb/example/Program.vb -->
```text
value 15.625000000000002, slope 18.750000000000004, curvature 15
area 20
measured 15 +/- 0.141421
error NotIncreasing in x at index 2
```

`End` is a word of Visual Basic, so write `[End]` for the end condition of a spline.

## How to read an error

A call that the C library rejects throws one `InterpException`. The program does not stop. Use `Try` and `Catch`. The exception has these members:

- `Kind`: the kind of error, as the enum `ErrorKind`, for example `NotIncreasing` or `LengthMismatch`.
- `Field`: the name of the bad input (for example `x`). It is empty when there is none.
- `Index`: the place of the bad value in the list, or `Nothing`.
- `Expected` and `Found`: counts, or `Nothing`. `ExpectedValue` and `FoundValue`: numbers, or `Nothing`.
- `Reason`: a short text from the library.

A list with a wrong length throws `LengthMismatch` before the C call, with `Field` set to the name of the short list.

## How to read a result with a standard deviation

The functions that end in `U` give a value and its standard deviation (the uncertainty). You give the standard deviation of each `y` value. The result is a tuple: `Value` is the answer and `Uncertainty` is its standard deviation. In the example, `measured 15 +/- 0.141421` means that the value at 0.5 is 15, and that it can be wrong by about 0.14. Some functions also give a note about the result in a third item of the tuple. Read the note of each function in the table of `csharp/README.md`.

## Functions

Each function is a static method of the class `Interp`, with the same name and the same arguments as in C#. Each method has a `Double` form and a `Single` form. A list is an array: pass `New Double() {...}` or `{...}`. The full text for each function is on the page [C# and .NET](https://github.com/ricemath/ricemath-interp/blob/main/csharp/README.md).

| Function | What it does |
|---|---|
| `CheckGrid` | Tells you if a list of knots is good to use. Use it when the list comes from a file or a user. |
| `CheckValues` | Tells you if a list of values is good to use with a list of knots. Use it before you give the values to a function. |
| `FindInterval` | Tells you which piece of the knot list holds your point. Use it when you write your own code to pick a piece. |
| `LinearEval` | Gives you the value and the steepness of the line at one point, in one call. |
| `LinearIntegral` | Tells you the area under the line between two points. Use it for a total, such as the distance when you know the speed. |
| `LinearValuesSorted` | Gives you the values of a `Linear` curve at many points that are already in order. |
| `CubicEval` | Gives you the value, the slope and the bend of the curve at one point, in one call. |
| `CubicIntegral` | Tells you the area under the curve between two points. |
| `CubicValuesSorted` | Gives you the values of a `PiecewiseCubic` curve at many points that are already in order. |
| `CubicSplineSlopes` | Makes the slopes of the smoothest curve through your points (a cubic spline: the curve bends without a jump in its slope or its bend). Use it for smooth data without noise. |
| `PeriodicSplineSlopes` | Makes the slopes for data that repeat, such as the hour of the day or an angle. The curve joins smoothly where the data wrap around. |
| `PchipSlopes` | Makes slopes that never let the curve overshoot your data. Use it when the data only go up or only go down, such as a running total. |
| `AkimaSlopes` | Makes slopes that follow local changes of the data and are not pulled by a far point. Use it for data with a bump. |
| `MakimaSlopes` | Makes slopes like Akima, with less overshoot on flat parts. Use it for data with flat parts and bumps. |
| `Bilinear` | Tells you the height of a surface at one point when you know the heights on a grid. It is simple and fast, and the surface has creases. |
| `BicubicSlopes` | Makes the slopes that `bicubic` needs. Call it once for each grid. |
| `Bicubic` | Tells you the height of a smooth surface at one point when you know the heights on a grid. Use it when a surface with creases is not good enough. |
| `BsplineInterpolate` | Draws a smooth curve of degree `k` through your points. Call it first; the options come after. |
| `BsplineValue` | Reads the curve at one point. |
| `FloaterHormann` | Draws a rational curve through your points and reads it at one point. Call this first; the others come after. |
| `FloaterHormannWeights` | Result: one weight for each node. |
| `BarycentricRationalEval` | Reads the curve with the weights `w` of `FloaterHormannWeights`. |
| `BarycentricRationalDerivative` | Like `BarycentricRationalEval`. |
| `SmoothingSplineLambda` | Draws a smooth curve near noisy points. A larger `lambda` gives a smoother curve. |
| `BsplineInterpolateEnd` | Like `BsplineInterpolate`, with the ends `BsplineEnd.NotAKnot`, `Natural` or `Clamped` (odd `k`; `left` and `right` hold `(k - 1) / 2` slopes for `Clamped`). |
| `BsplineInterpolateKnots` | Interpolates with knots that you give. |
| `BsplineLeastSquares` | Fits a curve with the knots `t` to more points than coefficients. |
| `BsplineDerivative` | The slope of the given order at `x`. |
| `BsplineIntegral` | The area under the curve from `a` to `b`. |
| `BsplineBasis` | The `k + 1` basis values that are not 0 at `x`, and the span index. |
| `BsplineBasisDerivs` | The basis values and their derivatives up to `order`, row by row, and the span index. |
| `BsplineInsertKnot` | Adds a knot and keeps the curve. |
| `SmoothingSplineSse` | Finds the `lambda` that gives the weighted squared error `target`. |
| `SmoothingSplineGcv` | Picks `lambda` by generalized cross-validation. |
| `LinearNd` | Reads a straight-line blend of the grid values at one point, for any number of axes. Call it first; the options come after. |
| `LinearNdGrad` | Like `LinearNd`; the tuple `(Value, Gradient)` has one slope for each axis. |
| `NearestNd` | The value of the knot nearest to `p`. |
| `Linear3` | The same for 3 axes. It gives the value and the 3 slopes. |
| `TricubicSlopes` | Prepares a smooth 3-axis surface. Call it once, then call `Tricubic` as often as you like. |
| `Tricubic` | See `TricubicSlopes`. |
| `RbfFit` | Fits a smooth surface through scattered points. Call it once, then read the surface with `RbfValue`. |
| `RbfValue` | `coef` comes from `RbfFit`. |
| `IdwValue` | Averages the values of the points, with the near points counting more. |
| `Version` | The version text of the C library, as a `string`. |

## Text of each function

The text below is the same as on the page for C#.

### `CheckGrid`

**In plain words:** Tells you if a list of knots is good to use. Use it when the list comes from a file or a user.

### `CheckValues`

**In plain words:** Tells you if a list of values is good to use with a list of knots. Use it before you give the values to a function.

### `FindInterval`

**In plain words:** Tells you which piece of the knot list holds your point. Use it when you write your own code to pick a piece.

### `LinearEval`

**In plain words:** Gives you the value and the steepness of the line at one point, in one call.

### `LinearIntegral`

**In plain words:** Tells you the area under the line between two points. Use it for a total, such as the distance when you know the speed.

### `LinearValuesSorted`

**In plain words:** Gives you the values of a `Linear` curve at many points that are already in order.

### `PiecewiseCubicEval`

**In plain words:** Gives you the value, the slope and the bend of the curve at one point, in one call.

### `PiecewiseCubicIntegral`

**In plain words:** Tells you the area under the curve between two points.

### `CubicValuesSorted`

**In plain words:** Gives you the values of a `PiecewiseCubic` curve at many points that are already in order.

### `CubicSplineSlopes`

**In plain words:** Makes the slopes of the smoothest curve through your points (a cubic spline: the curve bends without a jump in its slope or its bend). Use it for smooth data without noise.

### `PeriodicSplineSlopes`

**In plain words:** Makes the slopes for data that repeat, such as the hour of the day or an angle. The curve joins smoothly where the data wrap around.

### `PchipSlopes`

**In plain words:** Makes slopes that never let the curve overshoot your data. Use it when the data only go up or only go down, such as a running total.

### `AkimaSlopes`

**In plain words:** Makes slopes that follow local changes of the data and are not pulled by a far point. Use it for data with a bump.

### `MakimaSlopes`

**In plain words:** Makes slopes like Akima, with less overshoot on flat parts. Use it for data with flat parts and bumps.

### `Bilinear`

**In plain words:** Tells you the height of a surface at one point when you know the heights on a grid. It is simple and fast, and the surface has creases.

### `BicubicSlopes`

**In plain words:** Makes the slopes that `bicubic` needs. Call it once for each grid.

### `Bicubic`

**In plain words:** Tells you the height of a smooth surface at one point when you know the heights on a grid. Use it when a surface with creases is not good enough.

### `BsplineInterpolate`

**In plain words:** Draws a smooth curve of degree `k` through your points. Call it first; the options come after.

### `BsplineValue`

**In plain words:** Reads the curve at one point.

### `FloaterHormann`

**In plain words:** Draws a rational curve through your points and reads it at one point. Call this first; the others come after.

### `SmoothingSplineLambda`

**In plain words:** Draws a smooth curve near noisy points. A larger `lambda` gives a smoother curve.

### `LinearNd`

**In plain words:** Reads a straight-line blend of the grid values at one point, for any number of axes. Call it first; the options come after.

### `Linear3`

**In plain words:** The same for 3 axes. It gives the value and the 3 slopes.

### `TricubicSlopes`

**In plain words:** Prepares a smooth 3-axis surface. Call it once, then call `Tricubic` as often as you like.

### `RbfFit`

**In plain words:** Fits a smooth surface through scattered points. Call it once, then read the surface with `RbfValue`.

### `IdwValue`

**In plain words:** Averages the values of the points, with the near points counting more.

### `Derivatives and uncertainty`

**In plain words:** Finds the weights of a finite-difference derivative, the derivative of sampled data, and an interpolated value together with its uncertainty.

Not in this language: Linear::new, Linear::value, Linear::derivative, PiecewiseCubic::new, PiecewiseCubic::value, PiecewiseCubic::derivative, PiecewiseCubic::second_derivative

## Release notes

No release yet.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-interp/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-interp/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
