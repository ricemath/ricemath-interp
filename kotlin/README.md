# interp, for Kotlin

**Languages:** [Rust](https://github.com/ricemath/ricemath-interp/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-interp/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-interp/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-interp/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-interp/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-interp/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-interp/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-interp/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-interp/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-interp/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-interp/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-interp/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-interp/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-interp/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-interp/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-interp/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-interp/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-interp/blob/main/vb/README.md)

<!-- kotlin-functions:begin (written by tools/gen_kotlin.py) -->

| Function | Forms | Inputs, with units | Result, with unit |
| --- | --- | --- | --- |
| `version` | `Double` | none | `String` (see the type) |
| `errorKind` | `Double` | `code` (see the C header) | `ErrorKind` (see the type) |
| `errorKindName` | `Double` | `code` (see the C header) | `String` (see the type) |
| `statusName` | `Double` | `status` (see the C header) | `String` (see the type) |
| `cubicSplineSlopes` | `Double`, `Float` | `x` (knots, unit of x); `y` (values, unit of y); `end` (End rule) | array of numbers (unit of y) |
| `periodicSplineSlopes` | `Double`, `Float` | `x` (knots, unit of x); `y` (values, unit of y) | array of numbers (unit of y) |
| `pchipSlopes` | `Double`, `Float` | `x` (knots, unit of x); `y` (values, unit of y) | array of numbers (unit of y) |
| `akimaSlopes` | `Double`, `Float` | `x` (knots, unit of x); `y` (values, unit of y) | array of numbers (unit of y) |
| `makimaSlopes` | `Double`, `Float` | `x` (knots, unit of x); `y` (values, unit of y) | array of numbers (unit of y) |
| `checkGrid` | `Double`, `Float` | `x` (knots, unit of x); `minPoints` (see the C header) | `Unit` (see the type) |
| `checkValues` | `Double`, `Float` | `v` (see the C header) | `Unit` (see the type) |
| `findInterval` | `Double`, `Float` | `x` (knots, unit of x); `t` (point, unit of x) | `Long` (see the type) |
| `linearEval` | `Double`, `Float` | `x` (knots, unit of x); `y` (values, unit of y); `ext` (Extrapolate rule); `t` (point, unit of x) | `Eval2` (see the type) |
| `linearIntegral` | `Double`, `Float` | `x` (knots, unit of x); `y` (values, unit of y); `ext` (Extrapolate rule); `a` (start, unit of x); `b` (end, unit of x) | number (unit of y) |
| `cubicEval` | `Double`, `Float` | `x` (knots, unit of x); `y` (values, unit of y); `d` (slopes, unit of y per unit of x); `ext` (Extrapolate rule); `t` (point, unit of x) | `Eval3` (see the type) |
| `cubicIntegral` | `Double`, `Float` | `x` (knots, unit of x); `y` (values, unit of y); `d` (slopes, unit of y per unit of x); `ext` (Extrapolate rule); `a` (start, unit of x); `b` (end, unit of x) | number (unit of y) |
| `linearValuesSorted` | `Double`, `Float`, bulk | `x` (knots, unit of x); `y` (values, unit of y); `ext` (Extrapolate rule); `t` (point, unit of x) | array of numbers (unit of y) |
| `cubicValuesSorted` | `Double`, `Float`, bulk | `x` (knots, unit of x); `y` (values, unit of y); `d` (slopes, unit of y per unit of x); `ext` (Extrapolate rule); `t` (point, unit of x) | array of numbers (unit of y) |
| `bilinear` | `Double`, `Float` | `x` (knots, unit of x); `y` (values, unit of y); `z` (values, unit of z); `px` (x of the point, unit of x); `py` (y of the point, unit of y); `ext` (Extrapolate rule) | `Surface` (see the type) |
| `bicubicSlopes` | `Double`, `Float` | `x` (knots, unit of x); `y` (values, unit of y); `z` (values, unit of z) | array of numbers (unit of y) |
| `bicubic` | `Double`, `Float` | `x` (knots, unit of x); `y` (values, unit of y); `z` (values, unit of z); `slopes` (slopes, unit of y per unit of x); `px` (x of the point, unit of x); `py` (y of the point, unit of y); `ext` (Extrapolate rule) | `Surface` (see the type) |
| `bsplineBasis` | `Double`, `Float` | `t` (point, unit of x); `k` (degree, whole number); `x` (knots, unit of x) | `Basis` (see the type) |
| `bsplineBasisDerivs` | `Double`, `Float` | `t` (point, unit of x); `k` (degree, whole number); `x` (knots, unit of x); `order` (order, whole number) | `Basis` (see the type) |
| `bsplineValue` | `Double`, `Float` | `t` (point, unit of x); `c` (coefficients, unit of y); `k` (degree, whole number); `x` (knots, unit of x) | number (unit of y) |
| `bsplineDerivative` | `Double`, `Float` | `t` (point, unit of x); `c` (coefficients, unit of y); `k` (degree, whole number); `x` (knots, unit of x); `order` (order, whole number); `ext` (Extrapolate rule) | number (unit of y) |
| `bsplineIntegral` | `Double`, `Float` | `t` (point, unit of x); `c` (coefficients, unit of y); `k` (degree, whole number); `a` (start, unit of x); `b` (end, unit of x) | number (unit of y) |
| `bsplineInsertKnot` | `Double`, `Float` | `t` (point, unit of x); `c` (coefficients, unit of y); `k` (degree, whole number); `x` (knots, unit of x) | `Knots` (see the type) |
| `bsplineInterpolateKnots` | `Double`, `Float` | `t` (point, unit of x); `x` (knots, unit of x); `y` (values, unit of y); `k` (degree, whole number) | array of numbers (unit of y) |
| `bsplineInterpolate` | `Double`, `Float` | `x` (knots, unit of x); `y` (values, unit of y); `k` (degree, whole number) | `Knots` (see the type) |
| `bsplineInterpolateEnd` | `Double`, `Float` | `x` (knots, unit of x); `y` (values, unit of y); `k` (degree, whole number); `end` (End rule); `left` (see the C header); `right` (see the C header) | `Knots` (see the type) |
| `bsplineLeastSquares` | `Double`, `Float` | `t` (point, unit of x); `x` (knots, unit of x); `y` (values, unit of y); `k` (degree, whole number) | array of numbers (unit of y) |
| `smoothingSplineLambda` | `Double`, `Float` | `x` (knots, unit of x); `y` (values, unit of y); `w` (weights, no unit); `lambda` (see the C header) | `Smoothing` (see the type) |
| `smoothingSplineSse` | `Double`, `Float` | `x` (knots, unit of x); `y` (values, unit of y); `w` (weights, no unit); `target` (see the C header) | `Smoothing` (see the type) |
| `smoothingSplineGcv` | `Double`, `Float` | `x` (knots, unit of x); `y` (values, unit of y); `w` (weights, no unit) | `Smoothing` (see the type) |
| `fdWeights` | `Double`, `Float` | `x0` (see the C header); `nodes` (nodes, unit of x); `derivativeOrder` (order, whole number) | array of numbers (unit of y) |
| `fdWeightsAllOrders` | `Double`, `Float` | `x0` (see the C header); `nodes` (nodes, unit of x); `maxOrder` (see the C header) | array of numbers (unit of y) |
| `fdStencilUniform` | `Double` | `derivativeOrder` (order, whole number); `accuracyOrder` (see the C header); `kind` (see the C header) | array of numbers (unit of y) |
| `derivativeSampled` | `Double`, `Float` | `x` (knots, unit of x); `y` (values, unit of y); `derivativeOrder` (order, whole number); `points` (stencil points, whole number) | array of numbers (unit of y) |
| `derivativeAt` | `Double`, `Float` | `x` (knots, unit of x); `y` (values, unit of y); `xq` (point, unit of x); `derivativeOrder` (order, whole number); `points` (stencil points, whole number) | number (unit of y) |
| `derivativeSampledU` | `Double`, `Float` with uncertainty | `x` (knots, unit of x); `y` (values, unit of y); `uY` (standard uncertainties, unit of y); `derivativeOrder` (order, whole number); `points` (stencil points, whole number) | `Array<DoubleArray>` (see the type) |
| `derivativeAtU` | `Double`, `Float` with uncertainty | `x` (knots, unit of x); `y` (values, unit of y); `uY` (standard uncertainties, unit of y); `xq` (point, unit of x); `derivativeOrder` (order, whole number); `points` (stencil points, whole number) | `UncertainValue` (see the type) |
| `noiseGain` | `Double`, `Float` | `weights` (see the C header) | number (unit of y) |
| `influenceWeightsLinear` | `Double`, `Float` | `x` (knots, unit of x); `xq` (point, unit of x) | array of numbers (unit of y) |
| `influenceWeightsCubic` | `Double`, `Float` | `x` (knots, unit of x); `end` (End rule); `xq` (point, unit of x) | array of numbers (unit of y) |
| `linearU` | `Double`, `Float` with uncertainty | `x` (knots, unit of x); `y` (values, unit of y); `uY` (standard uncertainties, unit of y); `xq` (point, unit of x) | `UncertainValue` (see the type) |
| `linearUCov` | `Double`, `Float` with uncertainty | `x` (knots, unit of x); `y` (values, unit of y); `cov` (covariance matrix, unit of y squared); `xq` (point, unit of x) | `UncertainValue` (see the type) |
| `linearUXq` | `Double`, `Float` with uncertainty | `x` (knots, unit of x); `y` (values, unit of y); `uY` (standard uncertainties, unit of y); `xq` (point, unit of x); `uXq` (standard uncertainty of the point, unit of x) | `UncertainValue` (see the type) |
| `covarianceBetweenLinear` | `Double`, `Float` | `x` (knots, unit of x); `uY` (standard uncertainties, unit of y); `xq1` (see the C header); `xq2` (see the C header) | number (unit of y) |
| `cubicU` | `Double`, `Float` with uncertainty | `x` (knots, unit of x); `y` (values, unit of y); `uY` (standard uncertainties, unit of y); `end` (End rule); `xq` (point, unit of x) | `UncertainValue` (see the type) |
| `cubicUCov` | `Double`, `Float` with uncertainty | `x` (knots, unit of x); `y` (values, unit of y); `cov` (covariance matrix, unit of y squared); `end` (End rule); `xq` (point, unit of x) | `UncertainValue` (see the type) |
| `cubicUXq` | `Double`, `Float` with uncertainty | `x` (knots, unit of x); `y` (values, unit of y); `uY` (standard uncertainties, unit of y); `end` (End rule); `xq` (point, unit of x); `uXq` (standard uncertainty of the point, unit of x) | `UncertainValue` (see the type) |
| `covarianceBetweenCubic` | `Double`, `Float` | `x` (knots, unit of x); `uY` (standard uncertainties, unit of y); `end` (End rule); `xq1` (see the C header); `xq2` (see the C header) | number (unit of y) |
| `pchipU` | `Double`, `Float` with uncertainty | `x` (knots, unit of x); `y` (values, unit of y); `uY` (standard uncertainties, unit of y); `xq` (point, unit of x) | `UncertainValue` (see the type) |
| `pchipUXq` | `Double`, `Float` with uncertainty | `x` (knots, unit of x); `y` (values, unit of y); `uY` (standard uncertainties, unit of y); `xq` (point, unit of x); `uXq` (standard uncertainty of the point, unit of x) | `UncertainValue` (see the type) |
| `akimaU` | `Double`, `Float` with uncertainty | `x` (knots, unit of x); `y` (values, unit of y); `uY` (standard uncertainties, unit of y); `xq` (point, unit of x) | `UncertainValue` (see the type) |
| `akimaUXq` | `Double`, `Float` with uncertainty | `x` (knots, unit of x); `y` (values, unit of y); `uY` (standard uncertainties, unit of y); `xq` (point, unit of x); `uXq` (standard uncertainty of the point, unit of x) | `UncertainValue` (see the type) |
| `floaterHormannWeights` | `Double`, `Float` | `x` (knots, unit of x); `d` (slopes, unit of y per unit of x) | array of numbers (unit of y) |
| `barycentricRationalEval` | `Double`, `Float` | `x` (knots, unit of x); `y` (values, unit of y); `w` (weights, no unit); `t` (point, unit of x); `ext` (Extrapolate rule) | number (unit of y) |
| `barycentricRationalDerivative` | `Double`, `Float` | `x` (knots, unit of x); `y` (values, unit of y); `w` (weights, no unit); `t` (point, unit of x); `ext` (Extrapolate rule) | number (unit of y) |
| `floaterHormann` | `Double`, `Float` | `x` (knots, unit of x); `y` (values, unit of y); `d` (slopes, unit of y per unit of x); `t` (point, unit of x); `ext` (Extrapolate rule) | number (unit of y) |
| `linearNd` | `Double`, `Float` | `axes` (knots of each axis, unit of the axis); `z` (values, unit of z); `p` (point, unit of the axes); `outside` (Outside rule) | number (unit of y) |
| `linearNdGrad` | `Double`, `Float` | `axes` (knots of each axis, unit of the axis); `z` (values, unit of z); `p` (point, unit of the axes); `outside` (Outside rule) | `Gradient` (see the type) |
| `nearestNd` | `Double`, `Float` | `axes` (knots of each axis, unit of the axis); `z` (values, unit of z); `p` (point, unit of the axes); `outside` (Outside rule) | number (unit of y) |
| `linear3` | `Double`, `Float` | `x` (knots, unit of x); `y` (values, unit of y); `w` (weights, no unit); `z` (values, unit of z); `p` (point, unit of the axes); `outside` (Outside rule) | array of numbers (unit of y) |
| `tricubicSlopes` | `Double`, `Float` | `x` (knots, unit of x); `y` (values, unit of y); `w` (weights, no unit); `z` (values, unit of z) | array of numbers (unit of y) |
| `tricubic` | `Double`, `Float` | `x` (knots, unit of x); `y` (values, unit of y); `w` (weights, no unit); `z` (values, unit of z); `slopes` (slopes, unit of y per unit of x); `p` (point, unit of the axes); `outside` (Outside rule) | array of numbers (unit of y) |
| `rbfFit` | `Double`, `Float` | `kernel` (see the C header); `dim` (dimensions, whole number); `pts` (points, unit of the axes); `y` (values, unit of y); `shape` (see the C header); `smoothing` (see the C header) | `RbfFit` (see the type) |
| `rbfValue` | `Double`, `Float` | `kernel` (see the C header); `dim` (dimensions, whole number); `pts` (points, unit of the axes); `coef` (coefficients, unit of y); `shape` (see the C header); `p` (point, unit of the axes) | number (unit of y) |
| `idwValue` | `Double`, `Float` | `dim` (dimensions, whole number); `pts` (points, unit of the axes); `y` (values, unit of y); `power` (see the C header); `p` (point, unit of the axes) | number (unit of y) |
| `aaaFit` | `Double`, `Float` | `z` (values, unit of z); `f` (see the C header); `tolerance` (see the C header); `maxDegree` (see the C header) | array of numbers (unit of y) |
| `aaaEval` | `Double`, `Float` | `fit` (see the C header); `x` (knots, unit of x) | number (unit of y) |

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

No release yet.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-interp/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-interp/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
