# interp, for Kotlin

**Languages:** [Rust](https://github.com/ricemath/ricemath-interp/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-interp/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-interp/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-interp/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-interp/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-interp/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-interp/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-interp/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-interp/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-interp/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-interp/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-interp/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-interp/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-interp/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-interp/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-interp/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-interp/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-interp/blob/main/vb/README.md)

<!-- kotlin-functions:begin (written by tools/gen_kotlin.py) -->

| Function | Forms | Inputs, with units | Result, with unit |
| --- | --- | --- | --- |
| `version` | `Double` | none | `String`: the version text of the C library (see the fields of the type) |
| `errorKind` | `Double` | `code` (an error code from the C library, no unit given) | `ErrorKind`: the kind (see the fields of the type) |
| `errorKindName` | `Double` | `code` (an error code from the C library, no unit given) | `String`: the name of the kind (see the fields of the type) |
| `statusName` | `Double` | `status` (a status code from the C library, no unit given) | `String`: the name of the status (see the fields of the type) |
| `cubicSplineSlopes` | `Double` and `Float` | `x` (knots, unit of x); `y` (values, unit of y); `end` (End rule) | `DoubleArray`: the slope at each knot (unit of y per unit of x) |
| `periodicSplineSlopes` | `Double` and `Float` | `x` (knots, unit of x); `y` (values, unit of y) | `DoubleArray`: the slope at each knot (unit of y per unit of x) |
| `pchipSlopes` | `Double` and `Float` | `x` (knots, unit of x); `y` (values, unit of y) | `DoubleArray`: the slope at each knot (unit of y per unit of x) |
| `akimaSlopes` | `Double` and `Float` | `x` (knots, unit of x); `y` (values, unit of y) | `DoubleArray`: the slope at each knot (unit of y per unit of x) |
| `makimaSlopes` | `Double` and `Float` | `x` (knots, unit of x); `y` (values, unit of y) | `DoubleArray`: the slope at each knot (unit of y per unit of x) |
| `checkGrid` | `Double` and `Float` | `x` (knots, unit of x); `minPoints` (the least number of knots that you accept, no unit given) | `Unit` (see the fields of the type) |
| `checkValues` | `Double` and `Float` | `v` (the values, no unit given) | `Unit` (see the fields of the type) |
| `findInterval` | `Double` and `Float` | `x` (knots, unit of x); `t` (point, unit of x) | `Long`: the index of the piece, counted from 0 (see the fields of the type) |
| `linearEval` | `Double` and `Float` | `x` (knots, unit of x); `y` (values, unit of y); `ext` (Extrapolate rule); `t` (point, unit of x) | `Eval2`: the value and the slope (see the fields of the type) |
| `linearIntegral` | `Double` and `Float` | `x` (knots, unit of x); `y` (values, unit of y); `ext` (Extrapolate rule); `a` (start, unit of x); `b` (end, unit of x) | `Double`: the integral from a to b (unit of y times unit of x) |
| `cubicEval` | `Double` and `Float` | `x` (knots, unit of x); `y` (values, unit of y); `d` (slopes, unit of y per unit of x); `ext` (Extrapolate rule); `t` (point, unit of x) | `Eval3`: the value, the slope and the second derivative (see the fields of the type) |
| `cubicIntegral` | `Double` and `Float` | `x` (knots, unit of x); `y` (values, unit of y); `d` (slopes, unit of y per unit of x); `ext` (Extrapolate rule); `a` (start, unit of x); `b` (end, unit of x) | `Double`: the integral from a to b (unit of y times unit of x) |
| `linearValuesSorted` | `Double` and `Float`, bulk | `x` (knots, unit of x); `y` (values, unit of y); `ext` (Extrapolate rule); `t` (point, unit of x) | `DoubleArray`: the value at each point (unit of y) |
| `cubicValuesSorted` | `Double` and `Float`, bulk | `x` (knots, unit of x); `y` (values, unit of y); `d` (slopes, unit of y per unit of x); `ext` (Extrapolate rule); `t` (point, unit of x) | `DoubleArray`: the value at each point (unit of y) |
| `bilinear` | `Double` and `Float` | `x` (knots, unit of x); `y` (values, unit of y); `z` (values, unit of z); `px` (x of the point, unit of x); `py` (y of the point, unit of y); `ext` (Extrapolate rule) | `Surface`: the height and the two slopes (see the fields of the type) |
| `bicubicSlopes` | `Double` and `Float` | `x` (knots, unit of x); `y` (values, unit of y); `z` (values, unit of z) | `DoubleArray`: the slopes, three blocks (unit of y per unit of x) |
| `bicubic` | `Double` and `Float` | `x` (knots, unit of x); `y` (values, unit of y); `z` (values, unit of z); `slopes` (slopes, unit of y per unit of x); `px` (x of the point, unit of x); `py` (y of the point, unit of y); `ext` (Extrapolate rule) | `Surface`: the height and the two slopes (see the fields of the type) |
| `bsplineBasis` | `Double` and `Float` | `t` (knots of the B-spline, unit of x); `k` (degree, whole number); `x` (point, unit of x) | `Basis`: the values and the span (see the fields of the type) |
| `bsplineBasisDerivs` | `Double` and `Float` | `t` (knots of the B-spline, unit of x); `k` (degree, whole number); `x` (point, unit of x); `order` (order, whole number) | `Basis`: the values (row r holds the derivative of order r) and the span (see the fields of the type) |
| `bsplineValue` | `Double` and `Float` | `t` (knots of the B-spline, unit of x); `c` (coefficients, unit of y); `k` (degree, whole number); `x` (point, unit of x) | `Double`: the value (unit of y) |
| `bsplineDerivative` | `Double` and `Float` | `t` (knots of the B-spline, unit of x); `c` (coefficients, unit of y); `k` (degree, whole number); `x` (point, unit of x); `order` (order, whole number); `ext` (Extrapolate rule) | `Double`: the derivative (unit of y per unit of x) |
| `bsplineIntegral` | `Double` and `Float` | `t` (knots of the B-spline, unit of x); `c` (coefficients, unit of y); `k` (degree, whole number); `a` (start, unit of x); `b` (end, unit of x) | `Double`: the integral (unit of y times unit of x) |
| `bsplineInsertKnot` | `Double` and `Float` | `t` (knots of the B-spline, unit of x); `c` (coefficients, unit of y); `k` (degree, whole number); `x` (point, unit of x) | `Knots`: the new knots and coefficients (see the fields of the type) |
| `bsplineInterpolateKnots` | `Double` and `Float` | `t` (knots of the B-spline, unit of x); `x` (knots, unit of x); `y` (values, unit of y); `k` (degree, whole number) | `DoubleArray`: the coefficients (unit of y) |
| `bsplineInterpolate` | `Double` and `Float` | `x` (knots, unit of x); `y` (values, unit of y); `k` (degree, whole number) | `Knots`: the knots and coefficients (see the fields of the type) |
| `bsplineInterpolateEnd` | `Double` and `Float` | `x` (knots, unit of x); `y` (values, unit of y); `k` (degree, whole number); `end` (End rule); `left` (for CLAMPED: (k-1)/2 end derivatives at the left; else empty, no unit given); `right` (for CLAMPED: (k-1)/2 end derivatives at the right; else empty, no unit given) | `Knots`: the knots and coefficients (see the fields of the type) |
| `bsplineLeastSquares` | `Double` and `Float` | `t` (knots of the B-spline, unit of x); `x` (knots, unit of x); `y` (values, unit of y); `k` (degree, whole number) | `DoubleArray`: the coefficients (unit of y) |
| `smoothingSplineLambda` | `Double` and `Float` | `x` (knots, unit of x); `y` (values, unit of y); `w` (weights, no unit); `lambda` (the smoothing parameter, 0 or more, no unit given) | `Smoothing`: the fitted values, the slopes, lambda, the effective degrees of freedom and the squared error (see the fields of the type) |
| `smoothingSplineSse` | `Double` and `Float` | `x` (knots, unit of x); `y` (values, unit of y); `w` (weights, no unit); `target` (the weighted squared error to reach, no unit given) | `Smoothing`: the fitted values, the slopes, lambda, the effective degrees of freedom and the squared error (see the fields of the type) |
| `smoothingSplineGcv` | `Double` and `Float` | `x` (knots, unit of x); `y` (values, unit of y); `w` (weights, no unit) | `Smoothing`: the fitted values, the slopes, lambda, the effective degrees of freedom and the squared error (see the fields of the type) |
| `fdWeights` | `Double` and `Float` | `x0` (a number, no unit given); `nodes` (nodes, unit of x); `derivativeOrder` (order, whole number) | `DoubleArray`: the table of numbers (unit of y) |
| `fdWeightsAllOrders` | `Double` and `Float` | `x0` (a number, no unit given); `nodes` (nodes, unit of x); `maxOrder` (a count or order, no unit given) | `DoubleArray`: the table of numbers (unit of y) |
| `fdStencilUniform` | `Double` | `derivativeOrder` (order, whole number); `accuracyOrder` (a count or order, no unit given); `kind` (the kind: 0 central, 1 forward, 2 backward, no unit given) | `DoubleArray`: the weights, one for each point (unit of y) |
| `derivativeSampled` | `Double` and `Float` | `x` (knots, unit of x); `y` (values, unit of y); `derivativeOrder` (order, whole number); `points` (stencil points, whole number) | `DoubleArray`: the table of numbers (unit of y) |
| `derivativeAt` | `Double` and `Float` | `x` (knots, unit of x); `y` (values, unit of y); `xq` (point, unit of x); `derivativeOrder` (order, whole number); `points` (stencil points, whole number) | `Double`: the number (unit of y) |
| `derivativeSampledU` | `Double` and `Float`, with uncertainty | `x` (knots, unit of x); `y` (values, unit of y); `uY` (standard uncertainties, unit of y); `derivativeOrder` (order, whole number); `points` (stencil points, whole number) | `Array<DoubleArray>`: the values and their uncertainties, two arrays (see the fields of the type) |
| `derivativeAtU` | `Double` and `Float`, with uncertainty | `x` (knots, unit of x); `y` (values, unit of y); `uY` (standard uncertainties, unit of y); `xq` (point, unit of x); `derivativeOrder` (order, whole number); `points` (stencil points, whole number) | `UncertainValue`: the value, its uncertainty and the rule switch (see the fields of the type) |
| `noiseGain` | `Double` and `Float` | `weights` (an array of numbers, no unit given) | `Double`: the number (unit of y) |
| `influenceWeightsLinear` | `Double` and `Float` | `x` (knots, unit of x); `xq` (point, unit of x) | `DoubleArray`: the table of numbers (unit of y) |
| `influenceWeightsCubic` | `Double` and `Float` | `x` (knots, unit of x); `end` (End rule); `xq` (point, unit of x) | `DoubleArray`: the table of numbers (unit of y) |
| `linearU` | `Double` and `Float`, with uncertainty | `x` (knots, unit of x); `y` (values, unit of y); `uY` (standard uncertainties, unit of y); `xq` (point, unit of x) | `UncertainValue`: the value, its uncertainty and the rule switch (see the fields of the type) |
| `linearUCov` | `Double` and `Float`, with uncertainty | `x` (knots, unit of x); `y` (values, unit of y); `cov` (covariance matrix, unit of y squared); `xq` (point, unit of x) | `UncertainValue`: the value, its uncertainty and the rule switch (see the fields of the type) |
| `linearUXq` | `Double` and `Float`, with uncertainty | `x` (knots, unit of x); `y` (values, unit of y); `uY` (standard uncertainties, unit of y); `xq` (point, unit of x); `uXq` (standard uncertainty of the point, unit of x) | `UncertainValue`: the value, its uncertainty and the rule switch (see the fields of the type) |
| `covarianceBetweenLinear` | `Double` and `Float` | `x` (knots, unit of x); `uY` (standard uncertainties, unit of y); `xq1` (a number, no unit given); `xq2` (a number, no unit given) | `Double`: the number (unit of y) |
| `cubicU` | `Double` and `Float`, with uncertainty | `x` (knots, unit of x); `y` (values, unit of y); `uY` (standard uncertainties, unit of y); `end` (End rule); `xq` (point, unit of x) | `UncertainValue`: the value, its uncertainty and the rule switch (see the fields of the type) |
| `cubicUCov` | `Double` and `Float`, with uncertainty | `x` (knots, unit of x); `y` (values, unit of y); `cov` (covariance matrix, unit of y squared); `end` (End rule); `xq` (point, unit of x) | `UncertainValue`: the value, its uncertainty and the rule switch (see the fields of the type) |
| `cubicUXq` | `Double` and `Float`, with uncertainty | `x` (knots, unit of x); `y` (values, unit of y); `uY` (standard uncertainties, unit of y); `end` (End rule); `xq` (point, unit of x); `uXq` (standard uncertainty of the point, unit of x) | `UncertainValue`: the value, its uncertainty and the rule switch (see the fields of the type) |
| `covarianceBetweenCubic` | `Double` and `Float` | `x` (knots, unit of x); `uY` (standard uncertainties, unit of y); `end` (End rule); `xq1` (a number, no unit given); `xq2` (a number, no unit given) | `Double`: the number (unit of y) |
| `pchipU` | `Double` and `Float`, with uncertainty | `x` (knots, unit of x); `y` (values, unit of y); `uY` (standard uncertainties, unit of y); `xq` (point, unit of x) | `UncertainValue`: the value, its uncertainty and the rule switch (see the fields of the type) |
| `pchipUXq` | `Double` and `Float`, with uncertainty | `x` (knots, unit of x); `y` (values, unit of y); `uY` (standard uncertainties, unit of y); `xq` (point, unit of x); `uXq` (standard uncertainty of the point, unit of x) | `UncertainValue`: the value, its uncertainty and the rule switch (see the fields of the type) |
| `akimaU` | `Double` and `Float`, with uncertainty | `x` (knots, unit of x); `y` (values, unit of y); `uY` (standard uncertainties, unit of y); `xq` (point, unit of x) | `UncertainValue`: the value, its uncertainty and the rule switch (see the fields of the type) |
| `akimaUXq` | `Double` and `Float`, with uncertainty | `x` (knots, unit of x); `y` (values, unit of y); `uY` (standard uncertainties, unit of y); `xq` (point, unit of x); `uXq` (standard uncertainty of the point, unit of x) | `UncertainValue`: the value, its uncertainty and the rule switch (see the fields of the type) |
| `floaterHormannWeights` | `Double` and `Float` | `x` (knots, unit of x); `d` (slopes, unit of y per unit of x) | `DoubleArray`: the weights, as many as x (unit of y) |
| `barycentricRationalEval` | `Double` and `Float` | `x` (knots, unit of x); `y` (values, unit of y); `w` (weights, no unit); `t` (point, unit of x); `ext` (Extrapolate rule) | `Double`: the value (unit of y) |
| `barycentricRationalDerivative` | `Double` and `Float` | `x` (knots, unit of x); `y` (values, unit of y); `w` (weights, no unit); `t` (point, unit of x); `ext` (Extrapolate rule) | `Double`: the derivative (unit of y per unit of x) |
| `floaterHormann` | `Double` and `Float` | `x` (knots, unit of x); `y` (values, unit of y); `d` (slopes, unit of y per unit of x); `t` (point, unit of x); `ext` (Extrapolate rule) | `Double`: the value (unit of y) |
| `linearNd` | `Double` and `Float` | `axes` (knots of each axis, unit of the axis); `z` (values, unit of z); `p` (point, unit of the axes); `outside` (Outside rule) | `Double`: the value (unit of y) |
| `linearNdGrad` | `Double` and `Float` | `axes` (knots of each axis, unit of the axis); `z` (values, unit of z); `p` (point, unit of the axes); `outside` (Outside rule) | `Gradient`: the value and the gradient (see the fields of the type) |
| `nearestNd` | `Double` and `Float` | `axes` (knots of each axis, unit of the axis); `z` (values, unit of z); `p` (point, unit of the axes); `outside` (Outside rule) | `Double`: the value (unit of y) |
| `linear3` | `Double` and `Float` | `x` (knots, unit of x); `y` (values, unit of y); `w` (weights, no unit); `z` (values, unit of z); `p` (point, unit of the axes); `outside` (Outside rule) | `DoubleArray`: value, d/dx, d/dy, d/dw (unit of y) |
| `tricubicSlopes` | `Double` and `Float` | `x` (knots, unit of x); `y` (values, unit of y); `w` (weights, no unit); `z` (values, unit of z) | `DoubleArray`: the slopes (unit of y per unit of x) |
| `tricubic` | `Double` and `Float` | `x` (knots, unit of x); `y` (values, unit of y); `w` (weights, no unit); `z` (values, unit of z); `slopes` (slopes, unit of y per unit of x); `p` (point, unit of the axes); `outside` (Outside rule) | `DoubleArray`: value, d/dx, d/dy, d/dw (unit of y) |
| `rbfFit` | `Double` and `Float` | `kernel` (the kernel, no unit given); `dim` (dimensions, whole number); `pts` (points, unit of the axes); `y` (values, unit of y); `shape` (the width of the Gaussian and multiquadric kernels, no unit given); `smoothing` (0 for a surface through every point, no unit given) | `RbfFit`: the weights, the tail and the condition estimate (see the fields of the type) |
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

No release yet.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-interp/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-interp/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
