# interp, for Swift

**Languages:** [Rust](https://github.com/ricemath/ricemath-interp/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-interp/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-interp/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-interp/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-interp/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-interp/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-interp/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-interp/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-interp/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-interp/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-interp/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-interp/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-interp/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-interp/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-interp/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-interp/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-interp/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-interp/blob/main/vb/README.md)

Sometimes you know a value at only a few places. For example, you measure the temperature at 8:00, 12:00 and 16:00. You want to know the temperature at 10:30. This library works out that missing value. This is called interpolation. It also tells you how fast the value changes, and the total amount that builds up over a range. The library checks your numbers and gives you an error, not a wrong answer, when they are bad.

The Swift package is `RiceMathInterp`. It is a layer over the C library of this project. Each function takes Swift arrays, throws an `InterpError` when the input is bad, and gives back a number, an array or a small struct. The package is for Swift 6 on Linux. The parts for iPhone and Mac are not in this release.

## Install

You need Swift 6 or later and a Rust toolchain. The package is not on a package index. Build the C library with cargo, then use a path dependency on the folder `swift/`:

```text
git clone https://github.com/ricemath/ricemath-interp
cd ricemath-interp
cargo build --release -p ricemath-interp-capi
```

In the `Package.swift` of your program, add the dependency and the product:

```text
dependencies: [.package(path: "../ricemath-interp/swift")],
targets: [.executableTarget(name: "YourProgram", dependencies: [
    .product(name: "RiceMathInterp", package: "swift")])]
```

Give the linker the folder of the C library when you build and run:

```text
swift build \
    -Xlinker -L -Xlinker ../ricemath-interp/target/release \
    -Xlinker -rpath -Xlinker ../ricemath-interp/target/release
```

## Quick start

A program that gets a result, a result with a standard deviation, and an error:

```swift
import Foundation
import RiceMathInterp

let x = [0.0, 1.0, 2.0, 3.0]
let y = [0.0, 1.0, 4.0, 9.0]
let uY = [0.1, 0.1, 0.1, 0.1]
do {
    let d = try pchipSlopes(x: x, y: y)
    let e = try cubicEval(x: x, y: y, d: d, t: 1.5)
    print("value at 1.5: \(String(format: "%.4f", e.value))")
    let area = try cubicIntegral(x: x, y: y, d: d, a: 0.0, b: 3.0)
    print("area from 0 to 3: \(String(format: "%.4f", area))")
    let u = try pchipU(x: x, y: y, uY: uY, xq: 1.5)
    print("pchip at 1.5: \(String(format: "%.4f", u.result.value))")
    print("standard deviation: \(String(format: "%.4f", u.result.uncertainty))")
    print("slope rule switched: \(u.ruleSwitch)")
    _ = try cubicEval(x: x, y: y, d: d, t: 5.0)
} catch let error as InterpError {
    print("kind: \(error.kind)")
    print("is outside grid: \(error.kind == .outsideGrid)")
}
```

<!-- expected output of swift/Sources/RiceMathInterpExample/main.swift -->
```text
value at 1.5: 2.2188
area from 0 to 3: 9.0000
pchip at 1.5: 2.2188
standard deviation: 0.0865
slope rule switched: false
kind: outsideGrid
is outside grid: true
```

## How to read an error

A call that the library rejects throws an `InterpError`. It has these parts:

- `kind`: the reason, an `ErrorKind` value, for example `.tooFewPoints`, `.notIncreasing`, `.notFinite`, `.lengthMismatch`, `.invalidInput` or `.outsideGrid`.
- `field`: the name of the input at fault (for example `x`), or an empty text.
- `reason`: a short reason in words, or an empty text.
- `position`: the place of the argument in the C call, or `nil`.
- `index`, `expected`, `found`: whole numbers, or `nil` when the library gives none.
- `code`: the status code of the C library. It is 0 when the Swift layer found the fault, for example two arrays of different length.

The program does not stop. Use `do` and `catch`, look at `kind`, and go on.

## How to read a result with a standard deviation

The functions with `U` in the name (for example `linearU`, `cubicU`, `pchipU`, `akimaU`) give an `UncertainValue`. It has two fields: `value` and `uncertainty`. The field `uncertainty` is the standard deviation of the value, in the unit of y. The functions `pchipU`, `pchipUXq`, `akimaU` and `akimaUXq` also give a note: `ruleSwitch` is `true` when a small change in your data changes the slope rule, so the standard deviation is less sure. The result is a struct with the fields `result` and `ruleSwitch`.

## Words to know

- **Knot**: a place where you know the value.
- **Slope** (derivative): how fast the value changes.
- **Extrapolate**: `.error` gives an error outside the knots. `.endPiece` continues the end piece.
- **`Double` and `Float`**: every function has both forms. Use `[Double]` and `Double` unless your data are `[Float]`. A `[Float]` call gives a `Float` result.
- **bulk**: a call such as `linearValuesSorted` or `cubicValuesSorted` gives the values at many points in one call.
- **Work arrays**: the package makes the work arrays and the output arrays for you. You give only the input.

## Functions

Each function of the C library has a function of the same name in this package, in camel case. A function that the package does not have is named, with its reason, in `swift/not-in-this-package.tsv`. The results with more than one part are structs, for example `Eval2`, `Eval3`, `Surface` and `UncertainValue`.

<!-- swift-functions:begin (written by tools/gen_swift.py) -->

| Function | Forms | Inputs, with units | Result, with unit |
| --- | --- | --- | --- |
| `cubicSplineSlopes` | `Double` and `Float` | `x` (knots, unit of x); `y` (values, unit of y); `end` (choice, see the type) | `[Double]`: slopes (unit of y per unit of x) |
| `periodicSplineSlopes` | `Double` and `Float` | `x` (knots, unit of x); `y` (values, unit of y) | `[Double]`: slopes (unit of y per unit of x) |
| `pchipSlopes` | `Double` and `Float` | `x` (knots, unit of x); `y` (values, unit of y) | `[Double]`: slopes (unit of y per unit of x) |
| `akimaSlopes` | `Double` and `Float` | `x` (knots, unit of x); `y` (values, unit of y) | `[Double]`: slopes (unit of y per unit of x) |
| `makimaSlopes` | `Double` and `Float` | `x` (knots, unit of x); `y` (values, unit of y) | `[Double]`: slopes (unit of y per unit of x) |
| `checkGrid` | `Double` and `Float` | `x` (knots, unit of x); `minPoints` (whole number) | nothing (no result) |
| `checkValues` | `Double` and `Float` | `v` (values, no unit given) | nothing (no result) |
| `findInterval` | `Double` and `Float` | `x` (knots, unit of x); `t` (point, unit of x) | `Int`: out (no unit) |
| `linearEval` | `Double` and `Float` | `x` (knots, unit of x); `y` (values, unit of y); `extrapolate` (choice, see the type); `t` (point, unit of x) | `Eval2<Double>`: value, derivative (unit of y) |
| `linearIntegral` | `Double` and `Float` | `x` (knots, unit of x); `y` (values, unit of y); `extrapolate` (choice, see the type); `a` (start, unit of x); `b` (end, unit of x) | `Double`: value (unit of y times unit of x) |
| `cubicEval` | `Double` and `Float` | `x` (knots, unit of x); `y` (values, unit of y); `d` (slopes, unit of y per unit of x); `extrapolate` (choice, see the type); `t` (point, unit of x) | `Eval3<Double>`: value, derivative, secondDerivative (unit of y) |
| `cubicIntegral` | `Double` and `Float` | `x` (knots, unit of x); `y` (values, unit of y); `d` (slopes, unit of y per unit of x); `extrapolate` (choice, see the type); `a` (start, unit of x); `b` (end, unit of x) | `Double`: value (unit of y times unit of x) |
| `errorKind` | `Double` | `code` (whole number) | `Int32`: value (no unit) |
| `errorKindName` | `Double` | `code` (whole number) | `String`: value (no unit) |
| `statusName` | `Double` | `status` (whole number) | `String`: value (no unit) |
| `version` | `Double` | none | `String`: value (no unit) |
| `linearValuesSorted` | `Double` and `Float`, bulk | `x` (knots, unit of x); `y` (values, unit of y); `extrapolate` (choice, see the type); `t` (point, unit of x) | `[Double]`: values (unit of y) |
| `cubicValuesSorted` | `Double` and `Float`, bulk | `x` (knots, unit of x); `y` (values, unit of y); `d` (slopes, unit of y per unit of x); `extrapolate` (choice, see the type); `t` (point, unit of x) | `[Double]`: values (unit of y) |
| `bilinear` | `Double` and `Float` | `x` (knots, unit of x); `y` (values, unit of y); `z` (values, unit of z); `px` (x of the point, unit of x); `py` (y of the point, unit of y); `extrapolate` (choice, see the type) | `Surface<Double>`: value, dx, dy (unit of y) |
| `bicubicSlopes` | `Double` and `Float` | `x` (knots, unit of x); `y` (values, unit of y); `z` (values, unit of z) | `[Double]`: slopes (unit of y per unit of x) |
| `bicubic` | `Double` and `Float` | `x` (knots, unit of x); `y` (values, unit of y); `z` (values, unit of z); `slopes` (slopes, unit of y per unit of x); `px` (x of the point, unit of x); `py` (y of the point, unit of y); `extrapolate` (choice, see the type) | `Surface<Double>`: value, dx, dy (unit of y) |
| `bsplineWorkLen` | `Double` | `nCoef` (whole number); `k` (degree, whole number) | `Int?`: value (whole number) |
| `smoothingSplineWorkLen` | `Double` | `n` (whole number) | `Int?`: value (whole number) |
| `bsplineBasis` | `Double` and `Float` | `t` (point, unit of x); `k` (degree, whole number); `x` (knots, unit of x) | `BsplineBasisResult`: values, span (unit of y) |
| `bsplineBasisDerivs` | `Double` and `Float` | `t` (point, unit of x); `k` (degree, whole number); `x` (knots, unit of x); `order` (whole number) | `BsplineBasisDerivsResult`: values, span (unit of y) |
| `bsplineValue` | `Double` and `Float` | `t` (point, unit of x); `c` (coefficients, unit of y); `k` (degree, whole number); `x` (knots, unit of x) | `Double`: value (unit of y) |
| `bsplineDerivative` | `Double` and `Float` | `t` (point, unit of x); `c` (coefficients, unit of y); `k` (degree, whole number); `x` (knots, unit of x); `order` (whole number); `extrapolate` (choice, see the type) | `Double`: value (unit of y per unit of x) |
| `bsplineIntegral` | `Double` and `Float` | `t` (point, unit of x); `c` (coefficients, unit of y); `k` (degree, whole number); `a` (start, unit of x); `b` (end, unit of x) | `Double`: value (unit of y times unit of x) |
| `bsplineInsertKnot` | `Double` and `Float` | `t` (point, unit of x); `c` (coefficients, unit of y); `k` (degree, whole number); `x` (knots, unit of x) | `BsplineInsertKnotResult`: tOut, cOut (unit of y) |
| `bsplineInterpolateKnots` | `Double` and `Float` | `t` (point, unit of x); `x` (knots, unit of x); `y` (values, unit of y); `k` (degree, whole number) | `[Double]`: coef (unit of y) |
| `bsplineInterpolate` | `Double` and `Float` | `x` (knots, unit of x); `y` (values, unit of y); `k` (degree, whole number) | `BsplineInterpolateResult`: t, coef (unit of y) |
| `bsplineInterpolateEnd` | `Double` and `Float` | `x` (knots, unit of x); `y` (values, unit of y); `k` (degree, whole number); `end` (choice, see the type); `left` (numbers, no unit given); `right` (numbers, no unit given) | `BsplineInterpolateEndResult`: t, coef (unit of y) |
| `bsplineLeastSquares` | `Double` and `Float` | `t` (point, unit of x); `x` (knots, unit of x); `y` (values, unit of y); `k` (degree, whole number) | `[Double]`: coef (unit of y) |
| `smoothingSplineLambda` | `Double` and `Float` | `x` (knots, unit of x); `y` (values, unit of y); `w` (weights, no unit); `lambda` (smoothing, no unit) | `SmoothingSplineLambdaResult`: fit, slopes, info (unit of y) |
| `smoothingSplineSse` | `Double` and `Float` | `x` (knots, unit of x); `y` (values, unit of y); `w` (weights, no unit); `target` (squared error, unit of y squared) | `SmoothingSplineSseResult`: fit, slopes, info (unit of y) |
| `smoothingSplineGcv` | `Double` and `Float` | `x` (knots, unit of x); `y` (values, unit of y); `w` (weights, no unit); `ignored` (not used, give 0) | `SmoothingSplineGcvResult`: fit, slopes, info (unit of y) |
| `aaaWorkLen` | `Double` | `n` (whole number); `maxDegree` (whole number) | `Int?`: value (whole number) |
| `aaaFit` | `Double` and `Float` | `z` (values, unit of z); `f` (numbers, no unit given); `tolerance` (relative tolerance, no unit); `maxDegree` (whole number) | `AaaFitResult`: values, m (unit of y) |
| `aaaEval` | `Double` and `Float` | `fit` (fit from the fit call, no unit); `x` (knots, unit of x) | `Double`: value (unit of y) |
| `fdWeights` | `Double` and `Float` | `x0` (point, unit of x); `nodes` (nodes, unit of x); `derivativeOrder` (whole number) | `[Double]`: values (no unit) |
| `fdWeightsAllOrders` | `Double` and `Float` | `x0` (point, unit of x); `nodes` (nodes, unit of x); `maxOrder` (whole number) | `[Double]`: values (no unit) |
| `fdStencilUniform` | `Double` and `Float` | `derivativeOrder` (whole number); `accuracyOrder` (whole number); `kind` (choice, see the type) | `FdStencilUniformResult`: values, count (unit of y) |
| `derivativeSampled` | `Double` and `Float` | `x` (knots, unit of x); `y` (values, unit of y); `derivativeOrder` (whole number); `points` (whole number) | `[Double]`: values (unit of y per unit of x) |
| `derivativeAt` | `Double` and `Float` | `x` (knots, unit of x); `y` (values, unit of y); `xq` (point, unit of x); `derivativeOrder` (whole number); `points` (whole number) | `Double`: value (unit of y per unit of x) |
| `derivativeSampledU` | `Double` and `Float`, with uncertainty | `x` (knots, unit of x); `y` (values, unit of y); `uY` (standard uncertainties, unit of y); `derivativeOrder` (whole number); `points` (whole number) | `DerivativeSampledUResult`: values, uncertainties (unit of y per unit of x) |
| `derivativeAtU` | `Double` and `Float`, with uncertainty | `x` (knots, unit of x); `y` (values, unit of y); `uY` (standard uncertainties, unit of y); `xq` (point, unit of x); `derivativeOrder` (whole number); `points` (whole number) | `UncertainValue<Double>`: value, uncertainty (unit of y per unit of x) |
| `noiseGain` | `Double` and `Float` | `weights` (weights, no unit) | `Double`: value (unit of y) |
| `influenceWeightsLinear` | `Double` and `Float` | `x` (knots, unit of x); `xq` (point, unit of x) | `[Double]`: values (no unit) |
| `influenceWeightsCubic` | `Double` and `Float` | `x` (knots, unit of x); `end` (choice, see the type); `xq` (point, unit of x) | `[Double]`: values (no unit) |
| `linearU` | `Double` and `Float`, with uncertainty | `x` (knots, unit of x); `y` (values, unit of y); `uY` (standard uncertainties, unit of y); `xq` (point, unit of x) | `UncertainValue<Double>`: value, uncertainty (unit of y) |
| `linearUCov` | `Double` and `Float`, with uncertainty | `x` (knots, unit of x); `y` (values, unit of y); `cov` (covariance matrix, unit of y squared); `xq` (point, unit of x) | `UncertainValue<Double>`: value, uncertainty (unit of y) |
| `linearUXq` | `Double` and `Float`, with uncertainty | `x` (knots, unit of x); `y` (values, unit of y); `uY` (standard uncertainties, unit of y); `xq` (point, unit of x); `uXq` (standard uncertainty of the point, unit of x) | `UncertainValue<Double>`: value, uncertainty (unit of y) |
| `covarianceBetweenLinear` | `Double` and `Float` | `x` (knots, unit of x); `uY` (standard uncertainties, unit of y); `xq1` (first point, unit of x); `xq2` (second point, unit of x) | `Double`: value (unit of y) |
| `cubicU` | `Double` and `Float`, with uncertainty | `x` (knots, unit of x); `y` (values, unit of y); `uY` (standard uncertainties, unit of y); `end` (choice, see the type); `xq` (point, unit of x) | `UncertainValue<Double>`: value, uncertainty (unit of y) |
| `cubicUCov` | `Double` and `Float`, with uncertainty | `x` (knots, unit of x); `y` (values, unit of y); `cov` (covariance matrix, unit of y squared); `end` (choice, see the type); `xq` (point, unit of x) | `UncertainValue<Double>`: value, uncertainty (unit of y) |
| `cubicUXq` | `Double` and `Float`, with uncertainty | `x` (knots, unit of x); `y` (values, unit of y); `uY` (standard uncertainties, unit of y); `end` (choice, see the type); `xq` (point, unit of x); `uXq` (standard uncertainty of the point, unit of x) | `UncertainValue<Double>`: value, uncertainty (unit of y) |
| `covarianceBetweenCubic` | `Double` and `Float` | `x` (knots, unit of x); `uY` (standard uncertainties, unit of y); `end` (choice, see the type); `xq1` (first point, unit of x); `xq2` (second point, unit of x) | `Double`: value (unit of y) |
| `pchipU` | `Double` and `Float`, with uncertainty | `x` (knots, unit of x); `y` (values, unit of y); `uY` (standard uncertainties, unit of y); `xq` (point, unit of x) | `PchipUResult`: result, ruleSwitch (unit of y) |
| `pchipUXq` | `Double` and `Float`, with uncertainty | `x` (knots, unit of x); `y` (values, unit of y); `uY` (standard uncertainties, unit of y); `xq` (point, unit of x); `uXq` (standard uncertainty of the point, unit of x) | `PchipUXqResult`: result, ruleSwitch (unit of y) |
| `akimaU` | `Double` and `Float`, with uncertainty | `x` (knots, unit of x); `y` (values, unit of y); `uY` (standard uncertainties, unit of y); `xq` (point, unit of x) | `AkimaUResult`: result, ruleSwitch (unit of y) |
| `akimaUXq` | `Double` and `Float`, with uncertainty | `x` (knots, unit of x); `y` (values, unit of y); `uY` (standard uncertainties, unit of y); `xq` (point, unit of x); `uXq` (standard uncertainty of the point, unit of x) | `AkimaUXqResult`: result, ruleSwitch (unit of y) |
| `floaterHormannWeights` | `Double` and `Float` | `x` (knots, unit of x); `d` (slopes, unit of y per unit of x) | `[Double]`: weights (no unit) |
| `barycentricRationalEval` | `Double` and `Float` | `x` (knots, unit of x); `y` (values, unit of y); `w` (weights, no unit); `t` (point, unit of x); `extrapolate` (choice, see the type) | `Double`: value (unit of y) |
| `barycentricRationalDerivative` | `Double` and `Float` | `x` (knots, unit of x); `y` (values, unit of y); `w` (weights, no unit); `t` (point, unit of x); `extrapolate` (choice, see the type) | `Double`: value (unit of y per unit of x) |
| `floaterHormann` | `Double` and `Float` | `x` (knots, unit of x); `y` (values, unit of y); `d` (slopes, unit of y per unit of x); `t` (point, unit of x); `extrapolate` (choice, see the type) | `Double`: value (unit of y) |
| `tricubicSlopesLen` | `Double` | `nx` (whole number); `ny` (whole number); `nw` (whole number) | `Int?`: value (unit of y per unit of x) |
| `rbfTailLen` | `Double` | `kernel` (choice, see the type); `dim` (whole number) | `Int?`: value (whole number) |
| `rbfCoefLen` | `Double` | `kernel` (choice, see the type); `dim` (whole number); `n` (whole number) | `Int?`: value (whole number) |
| `rbfWorkLen` | `Double` | `kernel` (choice, see the type); `dim` (whole number); `n` (whole number) | `Int?`: value (whole number) |
| `linearNd` | `Double` and `Float` | `axes` (knots of each axis, unit of the axis); `axisLen` (length of each axis, whole number); `z` (values, unit of z); `p` (point, unit of the axes); `outside` (choice, see the type) | `Double`: value (unit of y) |
| `linearNdGrad` | `Double` and `Float` | `axes` (knots of each axis, unit of the axis); `axisLen` (length of each axis, whole number); `z` (values, unit of z); `p` (point, unit of the axes); `outside` (choice, see the type) | `LinearNdGradResult`: value, grad (unit of y) |
| `linear3` | `Double` and `Float` | `x` (knots, unit of x); `y` (values, unit of y); `w` (weights, no unit); `z` (values, unit of z); `p` (point, unit of the axes); `outside` (choice, see the type) | `Surface3<Double>`: value, dx, dy, dw (unit of y) |
| `nearestNd` | `Double` and `Float` | `axes` (knots of each axis, unit of the axis); `axisLen` (length of each axis, whole number); `z` (values, unit of z); `p` (point, unit of the axes); `outside` (choice, see the type) | `Double`: value (unit of y) |
| `tricubicSlopes` | `Double` and `Float` | `x` (knots, unit of x); `y` (values, unit of y); `w` (weights, no unit); `z` (values, unit of z) | `[Double]`: slopes (unit of y per unit of x) |
| `tricubic` | `Double` and `Float` | `x` (knots, unit of x); `y` (values, unit of y); `w` (weights, no unit); `z` (values, unit of z); `slopes` (slopes, unit of y per unit of x); `p` (point, unit of the axes); `outside` (choice, see the type) | `Surface3<Double>`: value, dx, dy, dw (unit of y) |
| `rbfFit` | `Double` and `Float` | `kernel` (choice, see the type); `dim` (whole number); `pts` (points, unit of the axes); `y` (values, unit of y); `shape` (shape, unit of the axes); `smoothing` (smoothing, no unit) | `RbfFitResult`: coef, cond (unit of y) |
| `rbfValue` | `Double` and `Float` | `kernel` (choice, see the type); `dim` (whole number); `pts` (points, unit of the axes); `coef` (coefficients, unit of y); `shape` (shape, unit of the axes); `p` (point, unit of the axes) | `Double`: value (unit of y) |
| `idwValue` | `Double` and `Float` | `dim` (whole number); `pts` (points, unit of the axes); `y` (values, unit of y); `power` (whole number); `p` (point, unit of the axes) | `Double`: value (unit of y) |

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

<!-- swift-functions:end -->

## Release notes

- 0.1.2: first Swift package, for Swift 6 on Linux. It has every function of the C library, and tests that replay the test files of the repository. The parts for iPhone and Mac are not in this release.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-interp/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-interp/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
