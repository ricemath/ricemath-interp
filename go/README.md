# interp

[![Go Reference](https://pkg.go.dev/badge/ricemath.com/interp.svg)](https://pkg.go.dev/ricemath.com/interp)

This package calculates linear, cubic, spline, PCHIP, Akima and makima interpolation, and bilinear and bicubic interpolation on 2-D grids.
It is a port of the Rust crate of this repository.

## Install

```text
go get ricemath.com/interp@latest
```

Use the Go version of the `go` line of [go.mod](go.mod).
The package needs no cgo and no other module.

## Example

```go
package main

import (
	"fmt"

	interp "ricemath.com/interp"
)

func main() {
	x := []float64{0, 1, 3}
	err := interp.CheckGrid("x", x, 2)
	fmt.Printf("good grid: %v\n", err)
	err = interp.CheckGrid("x", []float64{0, 1, 1}, 2)
	fmt.Printf("bad grid: %v\n", err)
}
```

```text
good grid: <nil>
bad grid: grid x is not strictly increasing at index 2
```

## Functions

| Name | Use |
|---|---|
| `CheckGrid` | Check a grid of x values. |
| `CheckValues` | Check that values are finite. |
| `FindInterval` | Find the interval of a point. |
| `AkimaSlopes` | Akima slopes. |
| `MakimaSlopes` | Makima slopes. |
| `PchipSlopes` | PCHIP slopes. |
| `CubicSplineSlopes` | Cubic spline slopes. |
| `PeriodicSplineSlopes` | Periodic spline slopes. |
| `Bilinear` | Bilinear interpolation. |
| `BicubicSlopes` | Slopes for bicubic interpolation. |
| `Bicubic` | Bicubic interpolation. |
| `Linear`, `NewLinear` | Linear curve. |
| `PiecewiseCubic`, `NewPiecewiseCubic` | Piecewise cubic curve. |
| `EndCondition` | `NotAKnot`, `Natural`, `Clamped`, `SecondDerivative`. |
| `Extrapolate` | `ExtrapolateError`, `ExtrapolateEndPiece`. |

## Errors

Each error is a sentinel and a pointer type.
`errors.Is` matches the sentinel. `errors.As` gives the fields.
The sentinels are `ErrTooFewPoints`, `ErrNotIncreasing`, `ErrNotFinite`, `ErrLengthMismatch`, `ErrBufferTooShort`, `ErrInvalidInput`, `ErrOutsideGrid` and `ErrOutOfRange`.

## Accuracy

A Go result can differ from the Rust result in the last bits.
Go results are not bit-identical to the Rust results.
The tests hold every result within the tolerance of each fixture row.

## Versions

A release is the git tag `go/vX.Y.Z`.
The version is the version of the Rust crate.
Version v0 makes no stability promise.
See [CHANGELOG.md](CHANGELOG.md).

## Documentation

- https://pkg.go.dev/ricemath.com/interp
- https://github.com/ricemath/ricemath-interp/blob/HEAD/docs/go.md

## Licence

MIT OR Apache-2.0. See [LICENSE-MIT](LICENSE-MIT) and [LICENSE-APACHE](LICENSE-APACHE).
