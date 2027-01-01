# interp, for Kotlin

**Languages:** [Rust](https://github.com/ricemath/ricemath-interp/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-interp/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-interp/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-interp/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-interp/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-interp/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-interp/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-interp/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-interp/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-interp/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-interp/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-interp/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-interp/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-interp/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-interp/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-interp/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-interp/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-interp/blob/main/vb/README.md)

Sometimes you know a value at only a few places. For example, you measure the temperature at 8:00, 12:00 and 16:00. You want to know the temperature at 10:30. This library works out that missing value. This is called interpolation. It also tells you how fast the value changes, and the total amount that builds up over a range. The library checks your numbers and gives you an error, not a wrong answer, when they are bad.

The Kotlin package is `com.ricemath.interp.kotlin`. It is a thin layer over the Java package `com.ricemath.interp`. Each function has named arguments, and a default value for the `ext`, `outside` and `end` rules. It does no calculation itself. It runs on the desktop and server JVM, with Java 22 or later. It does not run on Android.

## Install

Use Java 22 or later and a Kotlin compiler (`kotlinc`). The package is not on a package index. Build it from the source folder. You need a Rust toolchain:

```text
git clone https://github.com/ricemath/ricemath-interp
cd ricemath-interp
cargo build --release -p ricemath-interp-capi
mkdir -p out
javac --release 22 -d out $(find java/src/main -name '*.java')
kotlinc -jvm-target 22 -cp out -d out kotlin/src/main/kotlin
```

Run your program with the folder `out`, the Kotlin standard library, the library file and the native access switch:

```text
java --enable-native-access=ALL-UNNAMED \
     -Dricemath.interp.lib=target/release/libricemath_interp_capi.so \
     -cp out:kotlin-stdlib.jar:. YourProgramKt
```

## Quick start

A program that gets a result, and shows an error:

```kotlin
import com.ricemath.interp.kotlin.ErrorKind
import com.ricemath.interp.kotlin.InterpException
import com.ricemath.interp.kotlin.cubicEval
import com.ricemath.interp.kotlin.cubicIntegral
import com.ricemath.interp.kotlin.pchipSlopes

fun main() {
    val x = doubleArrayOf(0.0, 1.0, 2.0, 3.0)
    val y = doubleArrayOf(0.0, 1.0, 4.0, 9.0)
    val d = pchipSlopes(x, y)
    val e = cubicEval(x, y, d, t = 1.5)
    println("value at 1.5: %.4f".format(e.value))
    println("area from 0 to 3: %.4f".format(cubicIntegral(x, y, d, a = 0.0, b = 3.0)))
    try {
        cubicEval(x, y, d, t = 5.0)
    } catch (ex: InterpException) {
        println("kind: ${ex.kind()}")
        println("is outside grid: ${ex.kind() == ErrorKind.OUTSIDE_GRID}")
    }
}
```

<!-- expected output of kotlin/examples/Example.kt -->
```text
value at 1.5: 2.2188
area from 0 to 3: 9.0000
kind: OUTSIDE_GRID
is outside grid: true
```

## How to read an error

A call that the library rejects throws `InterpException`, an unchecked exception. It has these parts:

- `kind()`: the reason, an `ErrorKind` value, for example `TOO_FEW_POINTS`, `NOT_INCREASING`, `NOT_FINITE`, `LENGTH_MISMATCH`, `INVALID_INPUT` or `OUTSIDE_GRID`.
- `field()`: the name of the input at fault (for example `x`), or an empty text.
- `reason()`: a short reason in words.
- `position()`: the place of the argument in the C call, or -1.
- `index()`, `expected()`, `found()`: whole numbers, set when the library gives them. They are `OptionalLong` values.
- `expectedValue()`, `foundValue()`: numbers, set when the library gives them. They are `OptionalDouble` values.

The program does not stop. Catch the exception, look at `kind()`, and go on.

## How to read a result with a standard deviation

The functions with the letter `U` in the name (for example `linearU`, `cubicU`, `pchipU`, `akimaU`) give an `UncertainValue`. It has three fields: `value`, `uncertainty` and `ruleSwitch`. The field `uncertainty` is the standard deviation of the value, in the unit of `y`. The field `ruleSwitch` is `true` when the slope rule of PCHIP or Akima switches near the point. Then the note applies: the uncertainty is less sure there. It is `false` for the other methods.

## Words to know

- **Knot**: a place where you know the value.
- **Slope** (derivative): how fast the value changes.
- **Extrapolate**: `Extrapolate.ERROR` gives an error outside the knots. `Extrapolate.END_PIECE` continues the end piece.
- **`Double` and `Float`**: every function has both forms. Use `DoubleArray` and `Double` unless your data are `FloatArray`. A `FloatArray` call gives a `FloatArray` for a list.
- **bulk**: a call such as `linearValuesSorted` or `cubicValuesSorted` gives the values at many points in one call.

## Functions

Each function of the Java class `Interp` has a function of the same name in this package. A function of the C library that the Java package does not have is named, with its reason, in `kotlin/not-in-this-package.tsv`. The types of the results (`Eval2`, `Eval3`, `Surface`, `UncertainValue` and others) are the records of the Java package, with the same field names.

<!-- kotlin-functions:begin (written by tools/gen_kotlin.py) -->

| Function | Forms | Inputs, with units | Result, with unit |
| --- | --- | --- | --- |
| `version` | `Double` | none | `String`: the version text of the C library (no unit) |
| `errorKind` | `Double` | `code` (an error code from the C library, no unit given) | `ErrorKind`: the kind (units: see the fields of the type) |
| `errorKindName` | `Double` | `code` (an error code from the C library, no unit given) | `String`: the name of the kind (no unit) |
| `statusName` | `Double` | `status` (a status code from the C library, no unit given) | `String`: the name of the status (no unit) |
| `bsplineWorkLen` | `Double` | `nCoef` (the coefficient count, as an unsigned long, no unit given); `k` (degree, whole number) | `Long`: the unsigned C size as a long; -1 on overflow (no unit) |
| `smoothingSplineWorkLen` | `Double` | `n` (the point count, as an unsigned long, no unit given) | `Long`: the unsigned C size as a long; -1 on overflow (no unit) |
| `tricubicSlopesLen` | `Double` | `nx` (the x axis length, as an unsigned long, no unit given); `ny` (the y axis length, as an unsigned long, no unit given); `nw` (the third axis length, as an unsigned long, no unit given) | `Long`: the unsigned C size as a long; -1 on overflow (unit of y per unit of x) |
| `rbfTailLen` | `Double` | `kernel` (the kernel, no unit given); `dim` (dimensions, whole number) | `Long`: the unsigned C size as a long; -1 on overflow (no unit) |
| `rbfCoefLen` | `Double` | `kernel` (the kernel, no unit given); `dim` (dimensions, whole number); `n` (the point count, as an unsigned long, no unit given) | `Long`: the unsigned C size as a long; -1 on overflow (no unit) |
| `rbfWorkLen` | `Double` | `kernel` (the kernel, no unit given); `dim` (dimensions, whole number); `n` (the point count, as an unsigned long, no unit given) | `Long`: the unsigned C size as a long; -1 on overflow (no unit) |
| `cubicSplineSlopes` | `Double` and `Float` | `x` (knots, unit of x); `y` (values, unit of y); `end` (End rule) | `DoubleArray`: the slope at each knot (unit of y per unit of x) |
| `periodicSplineSlopes` | `Double` and `Float` | `x` (knots, unit of x); `y` (values, unit of y) | `DoubleArray`: the slope at each knot (unit of y per unit of x) |
| `pchipSlopes` | `Double` and `Float` | `x` (knots, unit of x); `y` (values, unit of y) | `DoubleArray`: the slope at each knot (unit of y per unit of x) |
| `akimaSlopes` | `Double` and `Float` | `x` (knots, unit of x); `y` (values, unit of y) | `DoubleArray`: the slope at each knot (unit of y per unit of x) |
| `makimaSlopes` | `Double` and `Float` | `x` (knots, unit of x); `y` (values, unit of y) | `DoubleArray`: the slope at each knot (unit of y per unit of x) |
| `checkGrid` | `Double` and `Float` | `x` (knots, unit of x); `minPoints` (the least number of knots that you accept, no unit given) | `Unit` (no unit) |
| `checkValues` | `Double` and `Float` | `v` (the values, no unit given) | `Unit` (no unit) |
| `findInterval` | `Double` and `Float` | `x` (knots, unit of x); `t` (point, unit of x) | `Long`: the index of the piece, counted from 0 (no unit) |
| `linearEval` | `Double` and `Float` | `x` (knots, unit of x); `y` (values, unit of y); `ext` (Extrapolate rule); `t` (point, unit of x) | `Eval2`: the value and the slope (units: see the fields of the type) |
| `linearIntegral` | `Double` and `Float` | `x` (knots, unit of x); `y` (values, unit of y); `ext` (Extrapolate rule); `a` (start, unit of x); `b` (end, unit of x) | `Double`: the integral from a to b (unit of y times unit of x) |
| `cubicEval` | `Double` and `Float` | `x` (knots, unit of x); `y` (values, unit of y); `d` (slopes, unit of y per unit of x); `ext` (Extrapolate rule); `t` (point, unit of x) | `Eval3`: the value, the slope and the second derivative (units: see the fields of the type) |
| `cubicIntegral` | `Double` and `Float` | `x` (knots, unit of x); `y` (values, unit of y); `d` (slopes, unit of y per unit of x); `ext` (Extrapolate rule); `a` (start, unit of x); `b` (end, unit of x) | `Double`: the integral from a to b (unit of y times unit of x) |
| `linearValuesSorted` | `Double` and `Float`, bulk | `x` (knots, unit of x); `y` (values, unit of y); `ext` (Extrapolate rule); `t` (point, unit of x) | `DoubleArray`: the value at each point (unit of y) |
| `cubicValuesSorted` | `Double` and `Float`, bulk | `x` (knots, unit of x); `y` (values, unit of y); `d` (slopes, unit of y per unit of x); `ext` (Extrapolate rule); `t` (point, unit of x) | `DoubleArray`: the value at each point (unit of y) |
| `bilinear` | `Double` and `Float` | `x` (knots, unit of x); `y` (values, unit of y); `z` (values, unit of z); `px` (x of the point, unit of x); `py` (y of the point, unit of y); `ext` (Extrapolate rule) | `Surface`: the height and the two slopes (units: see the fields of the type) |
| `bicubicSlopes` | `Double` and `Float` | `x` (knots, unit of x); `y` (values, unit of y); `z` (values, unit of z) | `DoubleArray`: the slopes, three blocks (unit of y per unit of x) |
| `bicubic` | `Double` and `Float` | `x` (knots, unit of x); `y` (values, unit of y); `z` (values, unit of z); `slopes` (slopes, unit of y per unit of x); `px` (x of the point, unit of x); `py` (y of the point, unit of y); `ext` (Extrapolate rule) | `Surface`: the height and the two slopes (units: see the fields of the type) |
| `bsplineBasis` | `Double` and `Float` | `t` (knots of the B-spline, unit of x); `k` (degree, whole number); `x` (point, unit of x) | `Basis`: the values and the span (units: see the fields of the type) |
| `bsplineBasisDerivs` | `Double` and `Float` | `t` (knots of the B-spline, unit of x); `k` (degree, whole number); `x` (point, unit of x); `order` (order, whole number) | `Basis`: the values (row r holds the derivative of order r) and the span (units: see the fields of the type) |
| `bsplineValue` | `Double` and `Float` | `t` (knots of the B-spline, unit of x); `c` (coefficients, unit of y); `k` (degree, whole number); `x` (point, unit of x) | `Double`: the value (unit of y) |
| `bsplineDerivative` | `Double` and `Float` | `t` (knots of the B-spline, unit of x); `c` (coefficients, unit of y); `k` (degree, whole number); `x` (point, unit of x); `order` (order, whole number); `ext` (Extrapolate rule) | `Double`: the derivative (unit of y per unit of x) |
| `bsplineIntegral` | `Double` and `Float` | `t` (knots of the B-spline, unit of x); `c` (coefficients, unit of y); `k` (degree, whole number); `a` (start, unit of x); `b` (end, unit of x) | `Double`: the integral (unit of y times unit of x) |
| `bsplineInsertKnot` | `Double` and `Float` | `t` (knots of the B-spline, unit of x); `c` (coefficients, unit of y); `k` (degree, whole number); `x` (point, unit of x) | `Knots`: the new knots and coefficients (units: see the fields of the type) |
| `bsplineInterpolateKnots` | `Double` and `Float` | `t` (knots of the B-spline, unit of x); `x` (knots, unit of x); `y` (values, unit of y); `k` (degree, whole number) | `DoubleArray`: the coefficients (unit of y) |
| `bsplineInterpolate` | `Double` and `Float` | `x` (knots, unit of x); `y` (values, unit of y); `k` (degree, whole number) | `Knots`: the knots and coefficients (units: see the fields of the type) |
| `bsplineInterpolateEnd` | `Double` and `Float` | `x` (knots, unit of x); `y` (values, unit of y); `k` (degree, whole number); `end` (End rule); `left` (for CLAMPED: (k-1)/2 end derivatives at the left; else empty, no unit given); `right` (for CLAMPED: (k-1)/2 end derivatives at the right; else empty, no unit given) | `Knots`: the knots and coefficients (units: see the fields of the type) |
| `bsplineLeastSquares` | `Double` and `Float` | `t` (knots of the B-spline, unit of x); `x` (knots, unit of x); `y` (values, unit of y); `k` (degree, whole number) | `DoubleArray`: the coefficients (unit of y) |
| `smoothingSplineLambda` | `Double` and `Float` | `x` (knots, unit of x); `y` (values, unit of y); `w` (weights, no unit); `lambda` (the smoothing parameter, 0 or more, no unit given) | `Smoothing`: the fitted values, the slopes, lambda, the effective degrees of freedom and the squared error (units: see the fields of the type) |
| `smoothingSplineSse` | `Double` and `Float` | `x` (knots, unit of x); `y` (values, unit of y); `w` (weights, no unit); `target` (the weighted squared error to reach, no unit given) | `Smoothing`: the fitted values, the slopes, lambda, the effective degrees of freedom and the squared error (units: see the fields of the type) |
| `smoothingSplineGcv` | `Double` and `Float` | `x` (knots, unit of x); `y` (values, unit of y); `w` (weights, no unit) | `Smoothing`: the fitted values, the slopes, lambda, the effective degrees of freedom and the squared error (units: see the fields of the type) |
| `fdWeights` | `Double` and `Float` | `x0` (a number, no unit given); `nodes` (nodes, unit of x); `derivativeOrder` (order, whole number) | `DoubleArray`: the table of numbers (unit of y) |
| `fdWeightsAllOrders` | `Double` and `Float` | `x0` (a number, no unit given); `nodes` (nodes, unit of x); `maxOrder` (a count or order, no unit given) | `DoubleArray`: the table of numbers (unit of y) |
| `fdStencilUniform` | `Double` | `derivativeOrder` (order, whole number); `accuracyOrder` (a count or order, no unit given); `kind` (the kind: 0 central, 1 forward, 2 backward, no unit given) | `DoubleArray`: the weights, one for each point (unit of y) |
| `derivativeSampled` | `Double` and `Float` | `x` (knots, unit of x); `y` (values, unit of y); `derivativeOrder` (order, whole number); `points` (stencil points, whole number) | `DoubleArray`: the table of numbers (unit of y) |
| `derivativeAt` | `Double` and `Float` | `x` (knots, unit of x); `y` (values, unit of y); `xq` (point, unit of x); `derivativeOrder` (order, whole number); `points` (stencil points, whole number) | `Double`: the number (unit of y) |
| `derivativeSampledU` | `Double` and `Float`, with uncertainty | `x` (knots, unit of x); `y` (values, unit of y); `uY` (standard uncertainties, unit of y); `derivativeOrder` (order, whole number); `points` (stencil points, whole number) | `Array<DoubleArray>`: the values and their uncertainties, two arrays (no unit) |
| `derivativeAtU` | `Double` and `Float`, with uncertainty | `x` (knots, unit of x); `y` (values, unit of y); `uY` (standard uncertainties, unit of y); `xq` (point, unit of x); `derivativeOrder` (order, whole number); `points` (stencil points, whole number) | `UncertainValue`: the value, its uncertainty and the rule switch (units: see the fields of the type) |
| `noiseGain` | `Double` and `Float` | `weights` (an array of numbers, no unit given) | `Double`: the number (unit of y) |
| `influenceWeightsLinear` | `Double` and `Float` | `x` (knots, unit of x); `xq` (point, unit of x) | `DoubleArray`: the table of numbers (unit of y) |
| `influenceWeightsCubic` | `Double` and `Float` | `x` (knots, unit of x); `end` (End rule); `xq` (point, unit of x) | `DoubleArray`: the table of numbers (unit of y) |
| `linearU` | `Double` and `Float`, with uncertainty | `x` (knots, unit of x); `y` (values, unit of y); `uY` (standard uncertainties, unit of y); `xq` (point, unit of x) | `UncertainValue`: the value, its uncertainty and the rule switch (units: see the fields of the type) |
| `linearUCov` | `Double` and `Float`, with uncertainty | `x` (knots, unit of x); `y` (values, unit of y); `cov` (covariance matrix, unit of y squared); `xq` (point, unit of x) | `UncertainValue`: the value, its uncertainty and the rule switch (units: see the fields of the type) |
| `linearUXq` | `Double` and `Float`, with uncertainty | `x` (knots, unit of x); `y` (values, unit of y); `uY` (standard uncertainties, unit of y); `xq` (point, unit of x); `uXq` (standard uncertainty of the point, unit of x) | `UncertainValue`: the value, its uncertainty and the rule switch (units: see the fields of the type) |
| `covarianceBetweenLinear` | `Double` and `Float` | `x` (knots, unit of x); `uY` (standard uncertainties, unit of y); `xq1` (a number, no unit given); `xq2` (a number, no unit given) | `Double`: the number (unit of y) |
| `cubicU` | `Double` and `Float`, with uncertainty | `x` (knots, unit of x); `y` (values, unit of y); `uY` (standard uncertainties, unit of y); `end` (End rule); `xq` (point, unit of x) | `UncertainValue`: the value, its uncertainty and the rule switch (units: see the fields of the type) |
| `cubicUCov` | `Double` and `Float`, with uncertainty | `x` (knots, unit of x); `y` (values, unit of y); `cov` (covariance matrix, unit of y squared); `end` (End rule); `xq` (point, unit of x) | `UncertainValue`: the value, its uncertainty and the rule switch (units: see the fields of the type) |
| `cubicUXq` | `Double` and `Float`, with uncertainty | `x` (knots, unit of x); `y` (values, unit of y); `uY` (standard uncertainties, unit of y); `end` (End rule); `xq` (point, unit of x); `uXq` (standard uncertainty of the point, unit of x) | `UncertainValue`: the value, its uncertainty and the rule switch (units: see the fields of the type) |
| `covarianceBetweenCubic` | `Double` and `Float` | `x` (knots, unit of x); `uY` (standard uncertainties, unit of y); `end` (End rule); `xq1` (a number, no unit given); `xq2` (a number, no unit given) | `Double`: the number (unit of y) |
| `pchipU` | `Double` and `Float`, with uncertainty | `x` (knots, unit of x); `y` (values, unit of y); `uY` (standard uncertainties, unit of y); `xq` (point, unit of x) | `UncertainValue`: the value, its uncertainty and the rule switch (units: see the fields of the type) |
| `pchipUXq` | `Double` and `Float`, with uncertainty | `x` (knots, unit of x); `y` (values, unit of y); `uY` (standard uncertainties, unit of y); `xq` (point, unit of x); `uXq` (standard uncertainty of the point, unit of x) | `UncertainValue`: the value, its uncertainty and the rule switch (units: see the fields of the type) |
| `akimaU` | `Double` and `Float`, with uncertainty | `x` (knots, unit of x); `y` (values, unit of y); `uY` (standard uncertainties, unit of y); `xq` (point, unit of x) | `UncertainValue`: the value, its uncertainty and the rule switch (units: see the fields of the type) |
| `akimaUXq` | `Double` and `Float`, with uncertainty | `x` (knots, unit of x); `y` (values, unit of y); `uY` (standard uncertainties, unit of y); `xq` (point, unit of x); `uXq` (standard uncertainty of the point, unit of x) | `UncertainValue`: the value, its uncertainty and the rule switch (units: see the fields of the type) |
| `floaterHormannWeights` | `Double` and `Float` | `x` (knots, unit of x); `d` (slopes, unit of y per unit of x) | `DoubleArray`: the weights, as many as x (unit of y) |
| `barycentricRationalEval` | `Double` and `Float` | `x` (knots, unit of x); `y` (values, unit of y); `w` (weights, no unit); `t` (point, unit of x); `ext` (Extrapolate rule) | `Double`: the value (unit of y) |
| `barycentricRationalDerivative` | `Double` and `Float` | `x` (knots, unit of x); `y` (values, unit of y); `w` (weights, no unit); `t` (point, unit of x); `ext` (Extrapolate rule) | `Double`: the derivative (unit of y per unit of x) |
| `floaterHormann` | `Double` and `Float` | `x` (knots, unit of x); `y` (values, unit of y); `d` (slopes, unit of y per unit of x); `t` (point, unit of x); `ext` (Extrapolate rule) | `Double`: the value (unit of y) |
| `linearNd` | `Double` and `Float` | `axes` (knots of each axis, unit of the axis); `z` (values, unit of z); `p` (point, unit of the axes); `outside` (Outside rule) | `Double`: the value (unit of y) |
| `linearNdGrad` | `Double` and `Float` | `axes` (knots of each axis, unit of the axis); `z` (values, unit of z); `p` (point, unit of the axes); `outside` (Outside rule) | `Gradient`: the value and the gradient (units: see the fields of the type) |
| `nearestNd` | `Double` and `Float` | `axes` (knots of each axis, unit of the axis); `z` (values, unit of z); `p` (point, unit of the axes); `outside` (Outside rule) | `Double`: the value (unit of y) |
| `linear3` | `Double` and `Float` | `x` (knots, unit of x); `y` (values, unit of y); `w` (weights, no unit); `z` (values, unit of z); `p` (point, unit of the axes); `outside` (Outside rule) | `DoubleArray`: value, d/dx, d/dy, d/dw (unit of y) |
| `tricubicSlopes` | `Double` and `Float` | `x` (knots, unit of x); `y` (values, unit of y); `w` (weights, no unit); `z` (values, unit of z) | `DoubleArray`: the slopes (unit of y per unit of x) |
| `tricubic` | `Double` and `Float` | `x` (knots, unit of x); `y` (values, unit of y); `w` (weights, no unit); `z` (values, unit of z); `slopes` (slopes, unit of y per unit of x); `p` (point, unit of the axes); `outside` (Outside rule) | `DoubleArray`: value, d/dx, d/dy, d/dw (unit of y) |
| `rbfFit` | `Double` and `Float` | `kernel` (the kernel, no unit given); `dim` (dimensions, whole number); `pts` (points, unit of the axes); `y` (values, unit of y); `shape` (the width of the Gaussian and multiquadric kernels, no unit given); `smoothing` (0 for a surface through every point, no unit given) | `RbfFit`: the weights, the tail and the condition estimate (units: see the fields of the type) |
| `rbfValue` | `Double` and `Float` | `kernel` (the kernel of the fit, no unit given); `dim` (dimensions, whole number); `pts` (points, unit of the axes); `coef` (coefficients, unit of y); `shape` (the shape of the fit, no unit given); `p` (point, unit of the axes) | `Double`: the value (unit of y) |
| `idwValue` | `Double` and `Float` | `dim` (dimensions, whole number); `pts` (points, unit of the axes); `y` (values, unit of y); `power` (1 or more, no unit given); `p` (point, unit of the axes) | `Double`: the value (unit of y) |
| `aaaFit` | `Double` and `Float` | `z` (values, unit of z); `f` (the values at the points, no unit given); `tolerance` (the relative error to reach, no unit given); `maxDegree` (the largest number of support points, 1 to 60, no unit given) | `DoubleArray`: the support points, their values and the weights, one after the other (3 * m numbers) (unit of y) |
| `aaaEval` | `Double` and `Float` | `fit` (the result of aaaFit, no unit given); `x` (knots, unit of x) | `Double`: the value (unit of y) |

### checkGrid

**In plain words:** Tells you if a list of knots is good to use. Use it when the list comes from a file or a user.

### checkValues

**In plain words:** Tells you if a list of values is good to use with a list of knots. Use it before you give the values to a function.

### findInterval

**In plain words:** Tells you which piece of the knot list holds your point. Use it when you write your own code to pick a piece.

### cubicSplineSlopes

**In plain words:** Makes the slopes of the smoothest curve through your points (a cubic spline: the curve bends without a jump in its slope or its bend). Use it for smooth data without noise.

### periodicSplineSlopes

**In plain words:** Makes the slopes for data that repeat, such as the hour of the day or an angle. The curve joins smoothly where the data wrap around.

### pchipSlopes

**In plain words:** Makes slopes that never let the curve overshoot your data. Use it when the data only go up or only go down, such as a running total.

### akimaSlopes

**In plain words:** Makes slopes that follow local changes of the data and are not pulled by a far point. Use it for data with a bump.

### makimaSlopes

**In plain words:** Makes slopes like Akima, with less overshoot on flat parts. Use it for data with flat parts and bumps.

### linearValuesSorted

**In plain words:** Gives you the values of a `Linear` curve at many points that are already in order.

### cubicValuesSorted

**In plain words:** Gives you the values of a `PiecewiseCubic` curve at many points that are already in order.

### bilinear

**In plain words:** Tells you the height of a surface at one point when you know the heights on a grid. It is simple and fast, and the surface has creases.

### bicubicSlopes

**In plain words:** Makes the slopes that `bicubic` needs. Call it once for each grid.

### bicubic

**In plain words:** Tells you the height of a smooth surface at one point when you know the heights on a grid. Use it when a surface with creases is not good enough.

Not in this language: Linear::new, Linear::eval, Linear::value, Linear::derivative, Linear::integral, PiecewiseCubic::new, PiecewiseCubic::eval, PiecewiseCubic::value, PiecewiseCubic::derivative, PiecewiseCubic::second_derivative, PiecewiseCubic::integral

<!-- kotlin-functions:end -->

## Release notes

- 0.1.2: first Kotlin package. It has every function of the Java package, with named and default arguments, and tests that replay the test files of the repository.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-interp/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-interp/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
