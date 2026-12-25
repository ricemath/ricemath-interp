# Go library

The `go/` module is a pure Go port of every public function of the Rust crate.
It uses the Go standard library only.

## Status

| Part | Content | Status |
|---|---|---|
| 1 | module, `Float`, errors, grid checks | done |
| 2 | linear and bilinear | done |
| 3 | Akima, Makima and PCHIP slopes | done |
| 4 | cubic and periodic spline slopes | done |
| 5 | piecewise cubic | done |
| 6 | fixture replays | done |
| 7 | bicubic | done |
| 8 | this document, the example, the README line | done |
| 9 | cgo package | done |

## Use

- Module path: `ricemath.com/interp`. Package name: `interp`.
- Go 1.24 or newer. Standard library only: no `require`, no `go.sum`.
- Install from the module proxy: `go get ricemath.com/interp@latest`.
- More: [go/README.md](../go/README.md).

## API

Each function takes `float32` or `float64` through the type set `Float`.
Slices and results are in the units of the caller: x in one unit, y in another, slopes in y per x unit.

| Rust | Go |
|---|---|
| `check_grid` | `CheckGrid` |
| `check_values` | `CheckValues` |
| `find_interval` | `FindInterval` |
| `akima_slopes` | `AkimaSlopes` |
| `makima_slopes` | `MakimaSlopes` |
| `pchip_slopes` | `PchipSlopes` |
| `cubic_spline_slopes` | `CubicSplineSlopes` |
| `periodic_spline_slopes` | `PeriodicSplineSlopes` |
| `bilinear` | `Bilinear` |
| `bicubic_slopes` | `BicubicSlopes` |
| `bicubic` | `Bicubic` |
| `bspline_work_len` | `BsplineWorkLen` |
| `bspline_basis` | `BsplineBasis` |
| `bspline_basis_derivs` | `BsplineBasisDerivs` |
| `bspline_value` | `BsplineValue` |
| `bspline_derivative` | `BsplineDerivative` |
| `bspline_integral` | `BsplineIntegral` |
| `bspline_insert_knot` | `BsplineInsertKnot` |
| `bspline_interpolate_knots` | `BsplineInterpolateKnots` |
| `bspline_interpolate` | `BsplineInterpolate` |
| `bspline_interpolate_end` | `BsplineInterpolateEnd` |
| `bspline_least_squares` | `BsplineLeastSquares` |
| `BsplineEnd` | `BsplineEnd` with kind `BsplineEndNotAKnot`, `BsplineEndNatural`, `BsplineEndClamped` |
| `smoothing_spline_work_len` | `SmoothingSplineWorkLen` |
| `smoothing_spline_lambda` | `SmoothingSplineLambda` |
| `smoothing_spline_sse` | `SmoothingSplineSse` |
| `smoothing_spline_gcv` | `SmoothingSplineGcv` |
| `SmoothingFit` | `SmoothingFit` with fields `Lambda`, `Edf`, `Sse` |
| `ndgrid::linear_nd` | `LinearND` |
| `ndgrid::linear_nd_grad` | `LinearNDGrad` |
| `ndgrid::linear3` | `Linear3` |
| `ndgrid::nearest_nd` | `NearestND` |
| `ndgrid::tricubic_slopes_len` | `TricubicSlopesLen` |
| `ndgrid::tricubic_slopes` | `TricubicSlopes` |
| `ndgrid::tricubic` | `Tricubic` |
| `ndgrid::Outside` | `Outside` with `OutsideError`, `OutsideEdge`, `OutsideExtend` |
| `scattered::rbf_tail_len`, `rbf_coef_len`, `rbf_work_len` | `RBFTailLen`, `RBFCoefLen`, `RBFWorkLen` |
| `scattered::rbf_fit` | `RBFFit` |
| `scattered::rbf_value` | `RBFValue` |
| `scattered::idw_value` | `IDWValue` |
| `scattered::Kernel` | `Kernel` with `KernelThinPlate`, `KernelCubic`, `KernelGaussian`, `KernelMultiquadric` |
| `Linear` | `Linear` and `NewLinear` |
| `PiecewiseCubic` | `PiecewiseCubic` and `NewPiecewiseCubic` |
| `EndCondition` | `EndCondition` with `NotAKnot`, `Natural`, `Clamped`, `SecondDerivative` |
| `Extrapolate` | `Extrapolate` with `ExtrapolateError`, `ExtrapolateEndPiece` |
| `Error` | the 8 error types in the next section |

The batch and SIMD forms of `src/batch.rs` are not ported. Loop over the scalar functions.

## B-splines and smoothing splines

A B-spline has degree `k` from 0 to 7, knots `t` and `n = len(t) - k - 1` coefficients `c`.
`BsplineInterpolate` finds the knots and coefficients for your points, and `BsplineValue` then gives the curve at a point.
You give every output slice and a work slice of `BsplineWorkLen(n, k)` values; nothing is allocated inside.
For natural or clamped ends use `BsplineInterpolateEnd` (odd `k` only); for knots of your own use `BsplineInterpolateKnots` or `BsplineLeastSquares`.
`SmoothingSplineGcv` fits a smooth curve to noisy data and picks the smoothing for you; `SmoothingSplineSse` takes the squared error you accept, and `SmoothingSplineLambda` takes the smoothing itself.
Each returns a `SmoothingFit` with the smoothing `Lambda`, the effective degrees of freedom `Edf` and the squared error `Sse`. `x` is strictly increasing with at least 3 points, and the weights `w` are `nil` or above 0.
Errors are the pointer types of the Errors section. Every function of the Rust notes has a Go function; none is left out.

```go
x := []float64{0, 1, 2, 3, 4}
y := []float64{0, 1, 4, 9, 16}
t, c := make([]float64, 9), make([]float64, 5)
work := make([]float64, interp.BsplineWorkLen(5, 3))
if err := interp.BsplineInterpolate(x, y, 3, t, c, work); err != nil {
	fmt.Println(err)
	return
}
v, err := interp.BsplineValue(t, c, 3, 2.5)
if err != nil {
	fmt.Println(err)
	return
}
fmt.Printf("value at 2.5: %.4f\n", v)
fit, slopes := make([]float64, 5), make([]float64, 5)
res, err := interp.SmoothingSplineLambda(x, y, nil, 0, fit, slopes, make([]float64, interp.SmoothingSplineWorkLen(5)))
if err != nil {
	fmt.Println(err)
	return
}
fmt.Printf("degrees of freedom: %.3f\n", res.Edf)
```

```text
value at 2.5: 6.2500
degrees of freedom: 5.000
```

## Grids in 3 and more dimensions, and scattered points

`LinearND` gives the multilinear value of a table with 1 to 8 axes. You pass the axes as a slice of slices, the values `z` with the last axis varying fastest (`z[(i*ny+j)*nw+k]` for 3 axes), and the point `p` with one coordinate for each axis. The result has the units of `z`. `LinearNDGrad` also writes the slope for each axis (units of `z` per unit of the axis) into a slice you give. `Linear3` returns `[value, d/dx, d/dy, d/dw]` for 3 axes. `NearestND` returns the value at the nearest knot. For a smooth function on 3 axes call `TricubicSlopes` once (it needs `TricubicSlopesLen` values and a work slice of 3 times the longest axis), then `Tricubic` for each point.
`Outside` says what happens for a point outside the grid: `OutsideError` (the default, returns `OutsideGridError`), `OutsideEdge` (the value at the edge, slope 0 on that axis) or `OutsideExtend` (the end cell continues).

`RBFFit` fits a radial basis function model to scattered points in 1, 2 or 3 dimensions: you give `dim`, the points `pts` (`pts[i*dim+k]`), the values `y`, a `Kernel`, a `shape` (used by the Gaussian and multiquadric kernels) and a `smoothing` value (0 passes through every point). It needs a work slice of `RBFWorkLen` values and fills `coef` (`RBFCoefLen` values), and it returns the condition estimate. `RBFValue` then gives the value at a point. `IDWValue` is inverse-distance weighting with a whole-number `power` (2 is usual); it never goes outside the range of `y`.
Errors: `DuplicatePointsError` (two equal points, with both indices) and `IllConditionedError` (the system is too badly conditioned; no wrong result is returned) join the 8 error types, together with the usual `InvalidInputError`, `LengthMismatchError`, `NotFiniteError` and `BufferTooShortError`.

```go
a := []float64{0, 1}
z := []float64{0, 3, 2, 5, 1, 4, 3, 6} // z = x + 2y + 3w
r, _ := interp.Linear3(a, a, a, z, [3]float64{0.5, 0.5, 0.5}, interp.OutsideError)
fmt.Println(r) // [3 1 2 3]
pts := []float64{0, 1}
fmt.Println(interp.IDWValue(1, pts, []float64{10, 20}, 2, []float64{0.5})) // 15 <nil>
```

## Rational interpolation without poles

`FloaterHormannWeights(x, d, w)` writes the weights of the Floater-Hormann rational function into `w` (one for each node). `x` is strictly increasing; `d` is an integer from 0 to n-1, and 3 is a good start. `BarycentricRationalEval(x, y, w, t, outside)` gives the value at `t`, and `BarycentricRationalDerivative` gives the slope. `FloaterHormann(x, y, d, w, t, outside)` does the weights and the value in one call; `w` is a work slice of the length of `x`. The call is generic over `float32` and `float64`. `outside` is `OutsideError` or the extend rule. Errors are the same as for the Rust functions: too few nodes, nodes that do not increase, a value that is not finite, `d` above n-1, and a short `w`.

```go
x := []float64{0, 1, 2, 3, 4}
y := []float64{0, 1, 4, 9, 16}
w := make([]float64, len(x))
v, _ := interp.FloaterHormann(x, y, 4, w, 2.5, interp.OutsideError)
fmt.Printf("%.6f\n", v) // 6.250000
```

## Rational approximation (AAA)

`AaaWorkLen(n, maxDegree)` gives the length of the work slice. `AaaFit(z, f, tolerance, maxDegree, out, work)` fits a rational function to the samples and returns `m`, the number of support points. `z` are finite and all different (at least 2, any unit); `f` are finite values with the same length; `tolerance` is finite and 0 or more; `maxDegree` is 1 to 60. `out` has `3*maxDegree` entries and `work` has `AaaWorkLen(len(z), maxDegree)` entries. The result is `out[:3*m]`: the support points, their values, then the weights. `AaaEval(out[:3*m], x)` gives the value at `x`, in the unit of `f`. Both are generic over `float32` and `float64`. Errors: too few points, a value that is not finite, a length mismatch, equal points, a bad `tolerance` or `maxDegree`, a short `out` or `work` (all as for the Rust functions), and `ErrOutOfRange` for a pole. The test is `go/aaa_test.go`; it replays `tests/aaa_data/aaa.tsv`. `aaa_poles` does not exist in Rust, so it is not here.

```go
z := []float64{0, 1, 2, 3, 4, 5}
f := []float64{1, 1.0 / 2, 1.0 / 3, 1.0 / 4, 1.0 / 5, 1.0 / 6}
out := make([]float64, 3*5)
m, _ := interp.AaaFit(z, f, 1e-12, 5, out, make([]float64, interp.AaaWorkLen(len(z), 5)))
v, _ := interp.AaaEval(out[:3*m], 2.5)
fmt.Printf("%d %.6f\n", m, v) // 2 0.285714
```

The gate runs this example as `ExampleAaaFit` in `go/aaa_test.go`.
## Derivatives of sampled data and values with uncertainty

These functions are a port of `src/fd_weights.rs` and `src/uncertain.rs`. They work with `float32` and `float64`. Each one returns an `error`; no function panics. The plain call comes first in each line.

- `FdWeights (x0, nodes, order, out, work)`: the finite-difference weights for the nodes, in `out` (same length as `nodes`). A weight of order m is in 1/X^m. `work` has at least `len(nodes)` values. Example: `FdWeights(0, []float64{-1, 0, 1}, 1, out, work)` gives `-0.5, 0, 0.5`.
- `FdWeightsAllOrders (x0, nodes, maxOrder, out)`: a table of `(maxOrder+1)*n` weights, one row for each order.
- `FdStencilUniform (derivativeOrder, accuracyOrder, kind, out)`: the weights of a standard stencil for spacing 1. `kind` is `StencilCentral`, `StencilForward` or `StencilBackward`. The result is the number of points.
- `DerivativeSampled`, `DerivativeAt`, `DerivativeSampledU`, `DerivativeAtU`: the derivative of data on a grid, at each sample or at one point, and with the uncertainty of the samples. Units: Y/X^m.
- `NoiseGain (weights)`: `sqrt(sum c^2)`, the factor by which noise in the data grows in the derivative.
- `InfluenceWeightsLinear`, `InfluenceWeightsCubic`: how much each table point counts in an interpolated value.
- `LinearU`, `LinearUCov`, `LinearUXq`, `CovarianceBetweenLinear`, `CubicU`, `CubicUCov`, `CubicUXq`, `CovarianceBetweenCubic`: a linear or cubic spline value with its uncertainty (value and uncertainty are returned as two results, in Y), with a covariance matrix, or with an uncertain query point.
- `PchipU`, `PchipUXq`, `AkimaU`, `AkimaUXq`: the same for PCHIP and Akima; the third result `ruleSwitch` is true when the first-order result is not reliable.

Errors are the errors of the Rust functions (`TooFewPoints`, `NotFinite`, `DuplicatePoints`, `NotIncreasing`, `LengthMismatch`, `BufferTooShort`, `InvalidInput`, `OutsideGrid`, `OutOfRange`). The tests are `go/fdweights_test.go` and `go/uncertain_test.go`; they replay `tests/fd_weights_data/fd_weights.tsv` and `tests/uncertain_data/weights.tsv` with the tolerances of the Rust tests. The examples `ExampleFdWeights`, `ExampleLinearU` and `ExampleDerivativeAtU` in `go/fdweights_example_test.go` are checked by `go test`.

## Errors

Each Rust error variant is a Go sentinel and a pointer type. `errors.Is` matches the sentinel. `errors.As` gives the fields.

| Rust variant | Sentinel | Type | Text |
|---|---|---|---|
| `TooFewPoints` | `ErrTooFewPoints` | `TooFewPointsError` | `grid x has 1 points, needs at least 2` |
| `NotIncreasing` | `ErrNotIncreasing` | `NotIncreasingError` | `grid x is not strictly increasing at index 2` |
| `NotFinite` | `ErrNotFinite` | `NotFiniteError` | `y[1] is not finite` |
| `LengthMismatch` | `ErrLengthMismatch` | `LengthMismatchError` | `y has length 2, expected 3` |
| `BufferTooShort` | `ErrBufferTooShort` | `BufferTooShortError` | `work has length 3, needs at least 6` |
| `InvalidInput` | `ErrInvalidInput` | `InvalidInputError` | `invalid input y: endpoint values must be equal` |
| `OutsideGrid` | `ErrOutsideGrid` | `OutsideGridError` | `the point is outside the grid` |
| `OutOfRange` | `ErrOutOfRange` | `OutOfRangeError` | `d is out of the range of the float type` |

## Results and bits

The Go functions take the steps of the Rust code.
The transcendental functions of Go's `math` are not the libm algorithms, and Go computes the `float32` ones in `float64`.
So a Go result can differ from the Rust result in the last bits. Go results are within the fixture tolerances and are not bit-identical to the Rust results.
The Go tests hold every result within the tolerance of each fixture row, the same bounds as the Rust tests.
A product that feeds a sum is written `T(x*y) + z`. This is the FMA rule: no architecture fuses the product into a fused multiply-add.

## Tests

The Go tests replay the fixture files of `tests/fixtures/` and port the Rust tests.
The Go steps of `tools/gate.sh` run these commands in `go/`:

```text
gofumpt -l .
goimports -l .
go vet ./...
staticcheck ./...
golangci-lint run ./...   (with go/.golangci.yml)
go test -race ./...
GOOS=linux GOARCH=arm64 go build ./...
GOOS=darwin GOARCH=arm64 go build ./...
GOOS=windows GOARCH=amd64 go build ./...
GOOS=js GOARCH=wasm go build ./...
GOOS=linux GOARCH=s390x go build ./...   (big-endian)
```

## Example

The code parts below come from `go/example_test.go`. `go test` checks the code output, and `TestDocsGoHoldsTheExample` keeps this document equal to the file.

```go
x := []float64{0, 1, 3}
err := interp.CheckGrid("x", x, 2)
fmt.Printf("good grid: %v\n", err)
err = interp.CheckGrid("x", []float64{0, 1, 1}, 2)
fmt.Printf("bad grid: %v\n", err)
```

```go
err := interp.CheckGrid("x", []float64{0, 1, 1}, 2)
var bad *interp.NotIncreasingError
if errors.Is(err, interp.ErrNotIncreasing) && errors.As(err, &bad) {
	fmt.Printf("name %s, index %d\n", bad.Name, bad.Index)
}
err = interp.CheckGrid("x", []float64{0}, 2)
var few *interp.TooFewPointsError
if errors.As(err, &few) {
	fmt.Printf("%d points, needs %d\n", few.Count, few.Needed)
}
```

<!-- expected output of go/example_test.go -->

```text
good grid: <nil>
bad grid: grid x is not strictly increasing at index 2
name x, index 2
1 points, needs 2
```

## cgo package

Import `ricemath.com/interp/cgo` as `interpcgo` to call
Rust through the C library. Build the static library from the repository root first:

```sh
cargo build --release -p ricemath-interp-capi
```

This optional package needs cgo and a C compiler. Unsuffixed functions and types
use `float64`; the `F32` suffix selects `float32`. It covers grid checks, interval
lookup, linear and cubic curves, all five slope methods, and bilinear and bicubic
interpolation. Use `interp` end conditions and extrapolation rules. Returned
errors use the same `interp` pointer types and sentinels. Go checks storage lengths
before C calls and replays failures through pure Go to recover the fields absent
from C status codes. Successful numerical results come from Rust. Writable C
buffers use separate storage, so slope calls allocate internal scratch space.
With `CGO_ENABLED=0`, only the package documentation is built.

Choose pure Go `interp` by default for easy builds and cross compilation. Choose
`interpcgo` when Rust's exact result bits are required and the static library is
available. Benchmarks below are one run on the **11th Gen Intel Core i7-11850H**;
`ns/op` includes the wrapper costs. The inputs are the first good `points.tsv`
grid and the first good bicubic `grid2d.tsv` row (points has no 2-D rows).

| Benchmark | ns/op |
|---|---:|
| CheckGridGo | 6712 |
| CheckGridCgo | 1666 |
| BicubicSlopesGo | 1668 |
| BicubicSlopesCgo | 10639 |

Command: `cd go && go test -run '^$' -bench . -benchtime 1x ./cgo/`.
One iteration includes cold-call effects; these numbers are not a steady-state ranking.
