# interp, for Go

**Languages:** [Rust](https://github.com/ricemath/ricemath-interp/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-interp/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-interp/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-interp/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-interp/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-interp/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-interp/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-interp/blob/main/docs/pages/under-construction.md#java) | [Ada (under construction)](https://github.com/ricemath/ricemath-interp/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-interp/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-interp/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-interp/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-interp/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-interp/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-interp/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-interp/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-interp/blob/main/docs/pages/under-construction.md#vb)

Interpolation in Go: find a value between the points that you know, with checked inputs.

[![Go Reference](https://pkg.go.dev/badge/ricemath.com/interp.svg)](https://pkg.go.dev/ricemath.com/interp)

Sometimes you know a value at only a few places. For example, you measure the temperature at 8:00, 12:00 and 16:00. You want to know the temperature at 10:30. This library works out that missing value. This is called interpolation. It also tells you how fast the value changes, and the total amount that builds up over a range. Engineers, scientists and programmers use it for sensor data, tables and curves. Example: you have the speed of a car at every 10 seconds. You ask the library for the speed at 25 seconds, and for the distance that the car drove in the first minute. The library checks your numbers and gives you an error, not a wrong answer, when they are bad.

The Go package `interp` is a port of the Rust crate `ricemath-interp`. It uses the Go standard library only.

## Install

The Go package is not released yet, so `go get` does not work. Build it from a checkout of the repository:

```text
git clone https://github.com/ricemath/ricemath-interp.git
cd ricemath-interp/go
go test ./...
```

To use the package in your own module, make a Go workspace (a `go.work` file) that holds your module and the checkout:

```text
cd your-module
go work init . ../ricemath-interp/go
```

- Go version: the `go` line of [go.mod](https://github.com/ricemath/ricemath-interp/blob/main/go/go.mod) (Go 1.24 or newer).
- Platforms: any platform that Go supports. The package needs no cgo and no other module.
- Import line: `import interp "ricemath.com/interp"`.

## Quick start

This program checks two grids. A good grid gives `nil`. A bad grid gives an error.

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

This program shows how to test an error with `errors.Is` and `errors.As`:

```go
package main

import (
	"errors"
	"fmt"

	interp "ricemath.com/interp"
)

func main() {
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
}
```

```text
name x, index 2
1 points, needs 2
```

## Functions

Words to know:

- **Knot**: a place where you know the value. The list of all knots is the **grid**. A grid must increase: each knot is larger than the one before.
- **Slope** (derivative): how fast the value changes. The **second derivative** tells how fast the slope changes (how sharp a bend is).
- **Integral**: the area under the curve. It is the total amount that builds up over a range.
- **Spline**: a smooth curve made of cubic pieces that join with no jump.
- **Extrapolation**: finding a value outside the knots.

Each section shows the Go call. `T` stands for `float32` or `float64`. The batch functions of the Rust crate are not in Go: loop over the scalar functions.

Not in this language: linear_values_sorted, cubic_values_sorted

| Name | Use |
|---|---|
| [`CheckGrid`](#checkgrid) | Check a grid of knots. |
| [`CheckValues`](#checkvalues) | Check that values are finite and have the right length. |
| [`FindInterval`](#findinterval) | Find the piece of a point. |
| [`NewLinear`](#newlinear) | Build a broken line. |
| [`Linear.Eval`](#lineareval) | Value and slope of a broken line. |
| [`Linear.Value`](#linearvalue) | Value of a broken line. |
| [`Linear.Derivative`](#linearderivative) | Slope of a broken line. |
| [`Linear.Integral`](#linearintegral) | Area under a broken line. |
| [`NewPiecewiseCubic`](#newpiecewisecubic) | Build a smooth curve. |
| [`PiecewiseCubic.Eval`](#piecewisecubiceval) | Value, slope and bend. |
| [`PiecewiseCubic.Value`](#piecewisecubicvalue) | Value. |
| [`PiecewiseCubic.Derivative`](#piecewisecubicderivative) | Slope. |
| [`PiecewiseCubic.SecondDerivative`](#piecewisecubicsecondderivative) | Bend. |
| [`PiecewiseCubic.Integral`](#piecewisecubicintegral) | Area under the curve. |
| [`CubicSplineSlopes`](#cubicsplineslopes) | Slopes of a cubic spline. |
| [`PeriodicSplineSlopes`](#periodicsplineslopes) | Slopes for repeating data. |
| [`PchipSlopes`](#pchipslopes) | Slopes that do not overshoot. |
| [`AkimaSlopes`](#akimaslopes) | Akima slopes. |
| [`MakimaSlopes`](#makimaslopes) | Makima slopes. |
| [`Bilinear`](#bilinear) | Surface with creases. |
| [`BicubicSlopes`](#bicubicslopes) | Slopes for a smooth surface. |
| [`Bicubic`](#bicubic) | Smooth surface. |

### `CheckGrid`

- **In plain words:** Tells you if a list of knots is good to use. Use it when the list comes from a file or a user.

- **Call:** `func CheckGrid[T Float](name string, x []T, minPoints int) error`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `name` | `string` | none | the name that the error shows | any text |
  | `x` | `[]T` | any unit | the knots to check | any length |
  | `minPoints` | `int` | count | the least number of knots that you accept | a whole number |

- **Result:** `error`: `nil` when the grid is good.
- **Errors:**
  - `ErrTooFewPoints` (type `*TooFewPointsError`): A grid has fewer knots than needed. Correct it: Give more knots.
  - `ErrNotIncreasing` (type `*NotIncreasingError`): A knot is not larger than the knot before it. Correct it: Sort the knots and remove repeats.
  - `ErrNotFinite` (type `*NotFiniteError`): A knot or value is NaN or infinite. Correct it: Remove the bad number.
- **Single precision:** pass `[]float32` slices and `float32` points. The same function takes them, and the result has the type `float32`.
- **Example:**

```go
err := interp.CheckGrid("x", []float64{0, 1, 3}, 2)
fmt.Println(err)
```

```text
<nil>
```

- **Method:** It counts the knots, then looks at each knot once.

### `CheckValues`

- **In plain words:** Tells you if a list of values is good to use with a list of knots. Use it before you give the values to a function.

- **Call:** `func CheckValues[T Float](name string, v []T, length int) error`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `name` | `string` | none | the name that the error shows | any text |
  | `v` | `[]T` | any unit | the values to check | any length |
  | `length` | `int` | count | the length that `v` must have | normally the number of knots |

- **Result:** `error`: `nil` when the values are good.
- **Errors:**
  - `ErrLengthMismatch` (type `*LengthMismatchError`): A slice has the wrong length. Correct it: Give each slice the length that the Inputs table shows.
  - `ErrNotFinite` (type `*NotFiniteError`): A knot or value is NaN or infinite. Correct it: Remove the bad number.
- **Single precision:** pass `[]float32` slices and `float32` points. The same function takes them, and the result has the type `float32`.
- **Example:**

```go
err := interp.CheckValues("y", []float64{1, 2}, 3)
fmt.Println(err)
```

```text
y has length 2, expected 3
```

- **Method:** It compares the length, then looks at each value once.

### `FindInterval`

- **In plain words:** Tells you which piece of the knot list holds your point. Use it when you write your own code to pick a piece.

- **Call:** `func FindInterval[T Float](x []T, t T) int`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `[]T` | any unit | the knots | 2 or more, increasing. The function does not check them: call `CheckGrid` first |
  | `t` | `T` | same as `x` | the point | finite |

- **Result:** `int`: the number of the piece, counted from 0. A point on an inner knot belongs to the piece on its right. A point left of the first knot gives 0. A point at or right of the last knot gives the last piece.
- **Errors:** none. The function never fails. A point outside the knots, or a NaN, still gives an end piece, so do not use the answer as proof that the point is inside.
- **Single precision:** pass `[]float32` slices and `float32` points. The same function takes them, and the result has the type `float32`.
- **Example:**

```go
fmt.Println(interp.FindInterval([]float64{0, 1, 3}, 2.5))
```

```text
1
```

- **Method:** It does a binary search (it halves the search range again and again).

### `NewLinear`

- **In plain words:** Builds a broken line through your points. Do this once, then ask the line for values as often as you like.

- **Call:** `func NewLinear[T Float](x, y []T, extrapolate Extrapolate) (Linear[T], error)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `[]T` | any unit | the knots | 2 or more, finite, strictly increasing |
  | `y` | `[]T` | any unit | the known values, one for each knot | same length as `x`, all finite |
  | `extrapolate` | `Extrapolate` | none | what to do for a point outside the knots: `ExtrapolateError` gives an error, `ExtrapolateEndPiece` continues the end piece | one of the two constants |

- **Result:** `Linear[T]`: a broken line that keeps your slices (no copy). `Knots()`, `Values()` and `Extrapolate()` give back what you passed. The second result is an `error`.
- **Errors:**
  - `ErrTooFewPoints` (type `*TooFewPointsError`): A grid has fewer knots than needed. Correct it: Give more knots.
  - `ErrNotIncreasing` (type `*NotIncreasingError`): A knot is not larger than the knot before it. Correct it: Sort the knots and remove repeats.
  - `ErrNotFinite` (type `*NotFiniteError`): A knot or value is NaN or infinite. Correct it: Remove the bad number.
  - `ErrLengthMismatch` (type `*LengthMismatchError`): A slice has the wrong length. Correct it: Give each slice the length that the Inputs table shows.
- **Single precision:** pass `[]float32` slices and `float32` points. The same function takes them, and the result has the type `float32`.
- **Example:**

```go
line, err := interp.NewLinear([]float64{0, 10, 20}, []float64{0, 5, 15}, interp.ExtrapolateError)
if err != nil {
	panic(err)
}
fmt.Println(line.Knots(), line.Values())
```

```text
[0 10 20] [0 5 15]
```

- **Method:** It checks the data and keeps it.

### `Linear.Eval`

- **In plain words:** Gives you the value and the steepness of the line at one point, in one call.

- **Call:** `func (c Linear[T]) Eval(t T) ([2]T, error)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `t` | `T` | same as `x` | the point | finite |

- **Result:** `[2]T`: the value (unit of `y`), then the slope (unit of `y` per unit of `x`). The second result is an `error`.
- **Errors:**
  - `ErrNotFinite` (type `*NotFiniteError`): A knot or value is NaN or infinite. Correct it: Remove the bad number.
  - `ErrOutsideGrid` (type `*OutsideGridError`): The point is outside the knots and the rule is `ExtrapolateError`. Correct it: Use a point inside the knots, or use `ExtrapolateEndPiece`.
  - `ErrOutOfRange` (type `*OutOfRangeError`): The result is too large for the number type. Correct it: Scale your data, or use `float64`.
- **Single precision:** pass `[]float32` slices and `float32` points. The same function takes them, and the result has the type `float32`.
- **Example:**

```go
line, err := interp.NewLinear([]float64{0, 10, 20}, []float64{0, 5, 15}, interp.ExtrapolateError)
if err != nil {
	panic(err)
}
v, err := line.Eval(15)
if err != nil {
	panic(err)
}
fmt.Println(v)
```

```text
[10 1]
```

- **Method:** It finds the piece, then uses the line of that piece.

### `Linear.Value`

- **In plain words:** Tells you the height of the line at one point.

- **Call:** `func (c Linear[T]) Value(t T) (T, error)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `t` | `T` | same as `x` | the point | finite |

- **Result:** `T`: the value; unit of `y`. The second result is an `error`.
- **Errors:**
  - `ErrNotFinite` (type `*NotFiniteError`): A knot or value is NaN or infinite. Correct it: Remove the bad number.
  - `ErrOutsideGrid` (type `*OutsideGridError`): The point is outside the knots and the rule is `ExtrapolateError`. Correct it: Use a point inside the knots, or use `ExtrapolateEndPiece`.
  - `ErrOutOfRange` (type `*OutOfRangeError`): The result is too large for the number type. Correct it: Scale your data, or use `float64`.
- **Single precision:** pass `[]float32` slices and `float32` points. The same function takes them, and the result has the type `float32`.
- **Example:**

```go
line, err := interp.NewLinear([]float64{0, 10, 20}, []float64{0, 5, 15}, interp.ExtrapolateError)
if err != nil {
	panic(err)
}
v, err := line.Value(15)
if err != nil {
	panic(err)
}
fmt.Println(v)
```

```text
10
```

- **Method:** It finds the piece, then adds the slope of the piece times the distance from its left knot.

### `Linear.Derivative`

- **In plain words:** Tells you how steep the line is at one point (the slope).

- **Call:** `func (c Linear[T]) Derivative(t T) (T, error)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `t` | `T` | same as `x` | the point | finite |

- **Result:** `T`: the slope; unit of `y` per unit of `x`. At a knot you get the slope of the piece on its right. The second result is an `error`.
- **Errors:**
  - `ErrNotFinite` (type `*NotFiniteError`): A knot or value is NaN or infinite. Correct it: Remove the bad number.
  - `ErrOutsideGrid` (type `*OutsideGridError`): The point is outside the knots and the rule is `ExtrapolateError`. Correct it: Use a point inside the knots, or use `ExtrapolateEndPiece`.
  - `ErrOutOfRange` (type `*OutOfRangeError`): The result is too large for the number type. Correct it: Scale your data, or use `float64`.
- **Single precision:** pass `[]float32` slices and `float32` points. The same function takes them, and the result has the type `float32`.
- **Example:**

```go
line, err := interp.NewLinear([]float64{0, 10, 20}, []float64{0, 5, 15}, interp.ExtrapolateError)
if err != nil {
	panic(err)
}
v, err := line.Derivative(15)
if err != nil {
	panic(err)
}
fmt.Println(v)
```

```text
1
```

- **Method:** It divides the rise of the piece by its width.

### `Linear.Integral`

- **In plain words:** Tells you the area under the line between two points. Use it for a total, such as the distance when you know the speed.

- **Call:** `func (c Linear[T]) Integral(a, b T) (T, error)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `a` | `T` | same as `x` | the point | finite |
  | `b` | `T` | same as `x` | the end point; it may be smaller than `a`, then the sign changes | finite |

- **Result:** `T`: the area; unit of `y` times unit of `x`. The second result is an `error`.
- **Errors:**
  - `ErrNotFinite` (type `*NotFiniteError`): A knot or value is NaN or infinite. Correct it: Remove the bad number.
  - `ErrOutsideGrid` (type `*OutsideGridError`): The point is outside the knots and the rule is `ExtrapolateError`. Correct it: Use a point inside the knots, or use `ExtrapolateEndPiece`.
  - `ErrOutOfRange` (type `*OutOfRangeError`): The result is too large for the number type. Correct it: Scale your data, or use `float64`.
- **Single precision:** pass `[]float32` slices and `float32` points. The same function takes them, and the result has the type `float32`.
- **Example:**

```go
line, err := interp.NewLinear([]float64{0, 10, 20}, []float64{0, 5, 15}, interp.ExtrapolateError)
if err != nil {
	panic(err)
}
v, err := line.Integral(0, 20)
if err != nil {
	panic(err)
}
fmt.Println(v)
```

```text
125
```

- **Method:** It adds the exact area of each piece (a trapezoid) between the two points.

### `NewPiecewiseCubic`

- **In plain words:** Builds a smooth curve through your points with the slopes that you give. Do this once, then ask the curve for values.

- **Call:** `func NewPiecewiseCubic[T Float](x, y, d []T, extrapolate Extrapolate) (PiecewiseCubic[T], error)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `[]T` | any unit | the knots | 2 or more, finite, strictly increasing |
  | `y` | `[]T` | any unit | the known values, one for each knot | same length as `x`, all finite |
  | `d` | `[]T` | unit of `y` per unit of `x` | the slope at each knot | same length as `x`, finite |
  | `extrapolate` | `Extrapolate` | none | what to do for a point outside the knots: `ExtrapolateError` gives an error, `ExtrapolateEndPiece` continues the end piece | one of the two constants |

- **Result:** `PiecewiseCubic[T]`: a smooth curve that keeps your slices (no copy). `Knots()`, `Values()`, `Slopes()` and `Extrapolate()` give back what you passed. The second result is an `error`.
- **Errors:**
  - `ErrTooFewPoints` (type `*TooFewPointsError`): A grid has fewer knots than needed. Correct it: Give more knots.
  - `ErrNotIncreasing` (type `*NotIncreasingError`): A knot is not larger than the knot before it. Correct it: Sort the knots and remove repeats.
  - `ErrNotFinite` (type `*NotFiniteError`): A knot or value is NaN or infinite. Correct it: Remove the bad number.
  - `ErrLengthMismatch` (type `*LengthMismatchError`): A slice has the wrong length. Correct it: Give each slice the length that the Inputs table shows.
- **Single precision:** pass `[]float32` slices and `float32` points. The same function takes them, and the result has the type `float32`.
- **Example:**

```go
c, err := interp.NewPiecewiseCubic([]float64{0, 1, 2, 3}, []float64{0, 1, 8, 27}, []float64{0, 3, 12, 27}, interp.ExtrapolateError)
if err != nil {
	panic(err)
}
fmt.Println(c.Knots(), c.Slopes())
```

```text
[0 1 2 3] [0 3 12 27]
```

- **Method:** It checks the data and keeps it.

### `PiecewiseCubic.Eval`

- **In plain words:** Gives you the value, the slope and the bend of the curve at one point, in one call.

- **Call:** `func (c PiecewiseCubic[T]) Eval(t T) ([3]T, error)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `t` | `T` | same as `x` | the point | finite |

- **Result:** `[3]T`: the value, the slope and the second derivative (how fast the slope changes). The second result is an `error`.
- **Errors:**
  - `ErrNotFinite` (type `*NotFiniteError`): A knot or value is NaN or infinite. Correct it: Remove the bad number.
  - `ErrOutsideGrid` (type `*OutsideGridError`): The point is outside the knots and the rule is `ExtrapolateError`. Correct it: Use a point inside the knots, or use `ExtrapolateEndPiece`.
  - `ErrOutOfRange` (type `*OutOfRangeError`): The result is too large for the number type. Correct it: Scale your data, or use `float64`.
- **Single precision:** pass `[]float32` slices and `float32` points. The same function takes them, and the result has the type `float32`.
- **Example:**

```go
c, err := interp.NewPiecewiseCubic([]float64{0, 1, 2, 3}, []float64{0, 1, 8, 27}, []float64{0, 3, 12, 27}, interp.ExtrapolateError)
if err != nil {
	panic(err)
}
v, err := c.Eval(1.5)
if err != nil {
	panic(err)
}
fmt.Println(v)
```

```text
[3.375 6.75 9]
```

- **Method:** It finds the piece and evaluates its cubic and the derivatives of the cubic.

### `PiecewiseCubic.Value`

- **In plain words:** Tells you the height of the curve at one point.

- **Call:** `func (c PiecewiseCubic[T]) Value(t T) (T, error)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `t` | `T` | same as `x` | the point | finite |

- **Result:** `T`: the value; unit of `y`. The second result is an `error`.
- **Errors:**
  - `ErrNotFinite` (type `*NotFiniteError`): A knot or value is NaN or infinite. Correct it: Remove the bad number.
  - `ErrOutsideGrid` (type `*OutsideGridError`): The point is outside the knots and the rule is `ExtrapolateError`. Correct it: Use a point inside the knots, or use `ExtrapolateEndPiece`.
  - `ErrOutOfRange` (type `*OutOfRangeError`): The result is too large for the number type. Correct it: Scale your data, or use `float64`.
- **Single precision:** pass `[]float32` slices and `float32` points. The same function takes them, and the result has the type `float32`.
- **Example:**

```go
c, err := interp.NewPiecewiseCubic([]float64{0, 1, 2, 3}, []float64{0, 1, 8, 27}, []float64{0, 3, 12, 27}, interp.ExtrapolateError)
if err != nil {
	panic(err)
}
v, err := c.Value(1.5)
if err != nil {
	panic(err)
}
fmt.Println(v)
```

```text
3.375
```

- **Method:** It finds the piece and evaluates its cubic.

### `PiecewiseCubic.Derivative`

- **In plain words:** Tells you how steep the curve is at one point.

- **Call:** `func (c PiecewiseCubic[T]) Derivative(t T) (T, error)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `t` | `T` | same as `x` | the point | finite |

- **Result:** `T`: the slope; unit of `y` per unit of `x`. The second result is an `error`.
- **Errors:**
  - `ErrNotFinite` (type `*NotFiniteError`): A knot or value is NaN or infinite. Correct it: Remove the bad number.
  - `ErrOutsideGrid` (type `*OutsideGridError`): The point is outside the knots and the rule is `ExtrapolateError`. Correct it: Use a point inside the knots, or use `ExtrapolateEndPiece`.
  - `ErrOutOfRange` (type `*OutOfRangeError`): The result is too large for the number type. Correct it: Scale your data, or use `float64`.
- **Single precision:** pass `[]float32` slices and `float32` points. The same function takes them, and the result has the type `float32`.
- **Example:**

```go
c, err := interp.NewPiecewiseCubic([]float64{0, 1, 2, 3}, []float64{0, 1, 8, 27}, []float64{0, 3, 12, 27}, interp.ExtrapolateError)
if err != nil {
	panic(err)
}
v, err := c.Derivative(1.5)
if err != nil {
	panic(err)
}
fmt.Println(v)
```

```text
6.75
```

- **Method:** It evaluates the first derivative of the cubic of the piece.

### `PiecewiseCubic.SecondDerivative`

- **In plain words:** Tells you how fast the steepness changes at one point. A large number means a sharp bend.

- **Call:** `func (c PiecewiseCubic[T]) SecondDerivative(t T) (T, error)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `t` | `T` | same as `x` | the point | finite |

- **Result:** `T`: the second derivative; unit of `y` per unit of `x` twice. The second result is an `error`.
- **Errors:**
  - `ErrNotFinite` (type `*NotFiniteError`): A knot or value is NaN or infinite. Correct it: Remove the bad number.
  - `ErrOutsideGrid` (type `*OutsideGridError`): The point is outside the knots and the rule is `ExtrapolateError`. Correct it: Use a point inside the knots, or use `ExtrapolateEndPiece`.
  - `ErrOutOfRange` (type `*OutOfRangeError`): The result is too large for the number type. Correct it: Scale your data, or use `float64`.
- **Single precision:** pass `[]float32` slices and `float32` points. The same function takes them, and the result has the type `float32`.
- **Example:**

```go
c, err := interp.NewPiecewiseCubic([]float64{0, 1, 2, 3}, []float64{0, 1, 8, 27}, []float64{0, 3, 12, 27}, interp.ExtrapolateError)
if err != nil {
	panic(err)
}
v, err := c.SecondDerivative(1.5)
if err != nil {
	panic(err)
}
fmt.Println(v)
```

```text
9
```

- **Method:** It evaluates the second derivative of the cubic of the piece.

### `PiecewiseCubic.Integral`

- **In plain words:** Tells you the area under the curve between two points.

- **Call:** `func (c PiecewiseCubic[T]) Integral(a, b T) (T, error)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `a` | `T` | same as `x` | the point | finite |
  | `b` | `T` | same as `x` | the end point; it may be smaller than `a`, then the sign changes | finite |

- **Result:** `T`: the area; unit of `y` times unit of `x`. The second result is an `error`.
- **Errors:**
  - `ErrNotFinite` (type `*NotFiniteError`): A knot or value is NaN or infinite. Correct it: Remove the bad number.
  - `ErrOutsideGrid` (type `*OutsideGridError`): The point is outside the knots and the rule is `ExtrapolateError`. Correct it: Use a point inside the knots, or use `ExtrapolateEndPiece`.
  - `ErrOutOfRange` (type `*OutOfRangeError`): The result is too large for the number type. Correct it: Scale your data, or use `float64`.
- **Single precision:** pass `[]float32` slices and `float32` points. The same function takes them, and the result has the type `float32`.
- **Example:**

```go
c, err := interp.NewPiecewiseCubic([]float64{0, 1, 2, 3}, []float64{0, 1, 8, 27}, []float64{0, 3, 12, 27}, interp.ExtrapolateError)
if err != nil {
	panic(err)
}
v, err := c.Integral(0, 3)
if err != nil {
	panic(err)
}
fmt.Println(v)
```

```text
20.25
```

- **Method:** It adds the exact integral of the cubic of each piece between the two points.

### `CubicSplineSlopes`

- **In plain words:** Makes the slopes of the smoothest curve through your points (a cubic spline: the curve bends without a jump in its slope or its bend). Use it for smooth data without noise.

- **Call:** `func CubicSplineSlopes[T Float](x, y []T, end EndCondition[T], work, d []T) error`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `[]T` | any unit | the knots | 2 or more, finite, strictly increasing |
  | `y` | `[]T` | any unit | the known values, one for each knot | same length as `x`, all finite |
  | `end` | `EndCondition[T]` | see meaning | how the curve ends. Make it with `NotAKnot[T]()`, `Natural[T]()`, `Clamped(left, right)` or `SecondDerivative(left, right)` | end values finite |
  | `work` | `[]T` | none | scratch numbers for the function | at least `len(x)` |
  | `d` | `[]T` | unit of `y` per unit of `x` | output slice that the function fills with one slope for each knot | same length as `x` |

- **Result:** `error`: `nil` when the slopes are in `d`.
- **Errors:**
  - `ErrTooFewPoints` (type `*TooFewPointsError`): A grid has fewer knots than needed. Correct it: Give more knots.
  - `ErrNotIncreasing` (type `*NotIncreasingError`): A knot is not larger than the knot before it. Correct it: Sort the knots and remove repeats.
  - `ErrNotFinite` (type `*NotFiniteError`): A knot or value is NaN or infinite. Correct it: Remove the bad number.
  - `ErrLengthMismatch` (type `*LengthMismatchError`): A slice has the wrong length. Correct it: Give each slice the length that the Inputs table shows.
  - `ErrBufferTooShort` (type `*BufferTooShortError`): A work slice is too short. Correct it: Make the work slice as long as the Inputs table says.
  - `ErrInvalidInput` (type `*InvalidInputError`): An end value of the spline is not finite, or the first and last value of periodic data differ. Correct it: Give finite end values, or make the first and last value equal.
  - `ErrOutOfRange` (type `*OutOfRangeError`): The result is too large for the number type. Correct it: Scale your data, or use `float64`.
- **Single precision:** pass `[]float32` slices and `float32` points. The same function takes them, and the result has the type `float32`.
- **Example:**

```go
d := make([]float64, 4)
work := make([]float64, 4)
err := interp.CubicSplineSlopes([]float64{0, 1, 2, 4}, []float64{0, 1, 4, 9}, interp.Natural[float64](), work, d)
if err != nil {
	panic(err)
}
fmt.Printf("%.4f\n", d)
```

```text
[0.4565 2.0870 3.1957 2.1522]
```

- **Method:** It solves a tridiagonal system of equations for the slopes (the Thomas method).

### `PeriodicSplineSlopes`

- **In plain words:** Makes the slopes for data that repeat, such as the hour of the day or an angle. The curve joins smoothly where the data wrap around.

- **Call:** `func PeriodicSplineSlopes[T Float](x, y, work, d []T) error`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `[]T` | any unit | the knots; the period is the last knot minus the first | 3 or more, finite, increasing |
  | `y` | `[]T` | any unit | the known values | same length as `x`; first and last value equal |
  | `work` | `[]T` | none | scratch numbers for the function | at least `2*len(x)` |
  | `d` | `[]T` | unit of `y` per unit of `x` | output slice that the function fills with one slope for each knot | same length as `x` |

- **Result:** `error`: `nil` when the slopes are in `d`.
- **Errors:**
  - `ErrTooFewPoints` (type `*TooFewPointsError`): A grid has fewer knots than needed. Correct it: Give more knots.
  - `ErrNotIncreasing` (type `*NotIncreasingError`): A knot is not larger than the knot before it. Correct it: Sort the knots and remove repeats.
  - `ErrNotFinite` (type `*NotFiniteError`): A knot or value is NaN or infinite. Correct it: Remove the bad number.
  - `ErrLengthMismatch` (type `*LengthMismatchError`): A slice has the wrong length. Correct it: Give each slice the length that the Inputs table shows.
  - `ErrBufferTooShort` (type `*BufferTooShortError`): A work slice is too short. Correct it: Make the work slice as long as the Inputs table says.
  - `ErrInvalidInput` (type `*InvalidInputError`): An end value of the spline is not finite, or the first and last value of periodic data differ. Correct it: Give finite end values, or make the first and last value equal.
  - `ErrOutOfRange` (type `*OutOfRangeError`): The result is too large for the number type. Correct it: Scale your data, or use `float64`.
- **Single precision:** pass `[]float32` slices and `float32` points. The same function takes them, and the result has the type `float32`.
- **Example:**

```go
d := make([]float64, 4)
work := make([]float64, 8)
err := interp.PeriodicSplineSlopes([]float64{0, 1, 2, 3}, []float64{0, 1, 0, 0}, work, d)
if err != nil {
	panic(err)
}
fmt.Printf("%.4f\n", d)
```

```text
[1.0000 0.0000 -1.0000 1.0000]
```

- **Method:** It solves a cyclic tridiagonal system of equations for the slopes.

### `PchipSlopes`

- **In plain words:** Makes slopes that never let the curve overshoot your data. Use it when the data only go up or only go down, such as a running total.

- **Call:** `func PchipSlopes[T Float](x, y, d []T) error`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `[]T` | any unit | the knots | 2 or more, finite, strictly increasing |
  | `y` | `[]T` | any unit | the known values, one for each knot | same length as `x`, all finite |
  | `d` | `[]T` | unit of `y` per unit of `x` | output slice that the function fills with one slope for each knot | same length as `x` |

- **Result:** `error`: `nil` when the slopes are in `d`.
- **Errors:**
  - `ErrTooFewPoints` (type `*TooFewPointsError`): A grid has fewer knots than needed. Correct it: Give more knots.
  - `ErrNotIncreasing` (type `*NotIncreasingError`): A knot is not larger than the knot before it. Correct it: Sort the knots and remove repeats.
  - `ErrNotFinite` (type `*NotFiniteError`): A knot or value is NaN or infinite. Correct it: Remove the bad number.
  - `ErrLengthMismatch` (type `*LengthMismatchError`): A slice has the wrong length. Correct it: Give each slice the length that the Inputs table shows.
  - `ErrOutOfRange` (type `*OutOfRangeError`): The result is too large for the number type. Correct it: Scale your data, or use `float64`.
- **Single precision:** pass `[]float32` slices and `float32` points. The same function takes them, and the result has the type `float32`.
- **Example:**

```go
d := make([]float64, 4)
err := interp.PchipSlopes([]float64{0, 1, 2, 4}, []float64{0, 1, 4, 9}, d)
if err != nil {
	panic(err)
}
fmt.Printf("%.4f\n", d)
```

```text
[0.0000 1.5000 2.7551 2.1667]
```

- **Method:** It uses a weighted mean of the neighbour secants (the lines between points), and it sets a slope to 0 where the data change direction.

### `AkimaSlopes`

- **In plain words:** Makes slopes that follow local changes of the data and are not pulled by a far point. Use it for data with a bump.

- **Call:** `func AkimaSlopes[T Float](x, y, d []T) error`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `[]T` | any unit | the knots | 2 or more, finite, strictly increasing |
  | `y` | `[]T` | any unit | the known values, one for each knot | same length as `x`, all finite |
  | `d` | `[]T` | unit of `y` per unit of `x` | output slice that the function fills with one slope for each knot | same length as `x` |

- **Result:** `error`: `nil` when the slopes are in `d`.
- **Errors:**
  - `ErrTooFewPoints` (type `*TooFewPointsError`): A grid has fewer knots than needed. Correct it: Give more knots.
  - `ErrNotIncreasing` (type `*NotIncreasingError`): A knot is not larger than the knot before it. Correct it: Sort the knots and remove repeats.
  - `ErrNotFinite` (type `*NotFiniteError`): A knot or value is NaN or infinite. Correct it: Remove the bad number.
  - `ErrLengthMismatch` (type `*LengthMismatchError`): A slice has the wrong length. Correct it: Give each slice the length that the Inputs table shows.
  - `ErrOutOfRange` (type `*OutOfRangeError`): The result is too large for the number type. Correct it: Scale your data, or use `float64`.
- **Single precision:** pass `[]float32` slices and `float32` points. The same function takes them, and the result has the type `float32`.
- **Example:**

```go
d := make([]float64, 4)
err := interp.AkimaSlopes([]float64{0, 1, 2, 4}, []float64{0, 1, 4, 9}, d)
if err != nil {
	panic(err)
}
fmt.Printf("%.4f\n", d)
```

```text
[0.0000 2.6000 2.6000 2.2500]
```

- **Method:** It uses the Akima (1970) weighted mean of the nearby secants.

### `MakimaSlopes`

- **In plain words:** Makes slopes like Akima, with less overshoot on flat parts. Use it for data with flat parts and bumps.

- **Call:** `func MakimaSlopes[T Float](x, y, d []T) error`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `[]T` | any unit | the knots | 2 or more, finite, strictly increasing |
  | `y` | `[]T` | any unit | the known values, one for each knot | same length as `x`, all finite |
  | `d` | `[]T` | unit of `y` per unit of `x` | output slice that the function fills with one slope for each knot | same length as `x` |

- **Result:** `error`: `nil` when the slopes are in `d`.
- **Errors:**
  - `ErrTooFewPoints` (type `*TooFewPointsError`): A grid has fewer knots than needed. Correct it: Give more knots.
  - `ErrNotIncreasing` (type `*NotIncreasingError`): A knot is not larger than the knot before it. Correct it: Sort the knots and remove repeats.
  - `ErrNotFinite` (type `*NotFiniteError`): A knot or value is NaN or infinite. Correct it: Remove the bad number.
  - `ErrLengthMismatch` (type `*LengthMismatchError`): A slice has the wrong length. Correct it: Give each slice the length that the Inputs table shows.
  - `ErrOutOfRange` (type `*OutOfRangeError`): The result is too large for the number type. Correct it: Scale your data, or use `float64`.
- **Single precision:** pass `[]float32` slices and `float32` points. The same function takes them, and the result has the type `float32`.
- **Example:**

```go
d := make([]float64, 4)
err := interp.MakimaSlopes([]float64{0, 1, 2, 4}, []float64{0, 1, 4, 9}, d)
if err != nil {
	panic(err)
}
fmt.Printf("%.4f\n", d)
```

```text
[0.0000 1.7619 2.7037 2.2045]
```

- **Method:** It uses the modified Akima weights.

### `Bilinear`

- **In plain words:** Tells you the height of a surface at one point when you know the heights on a grid. It is simple and fast, and the surface has creases.

- **Call:** `func Bilinear[T Float](x, y, z []T, p [2]T, extrapolate Extrapolate) ([3]T, error)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `[]T` | any unit | the knots in the first direction | 2 or more, finite, increasing |
  | `y` | `[]T` | any unit | the knots in the second direction | 2 or more, finite, increasing |
  | `z` | `[]T` | unit of the surface | the values on the grid, row by row: `z[i*len(y)+j]` is the value at `(x[i], y[j])` | `len(x)*len(y)` numbers, all finite |
  | `p` | `[2]T` | same as `x` and `y` | the point, as `{x, y}` | finite |
  | `extrapolate` | `Extrapolate` | none | what to do for a point outside the knots: `ExtrapolateError` gives an error, `ExtrapolateEndPiece` continues the end piece | one of the two constants |

- **Result:** `[3]T`: the value, the slope in the `x` direction, the slope in the `y` direction. The second result is an `error`.
- **Errors:**
  - `ErrTooFewPoints` (type `*TooFewPointsError`): A grid has fewer knots than needed. Correct it: Give more knots.
  - `ErrNotIncreasing` (type `*NotIncreasingError`): A knot is not larger than the knot before it. Correct it: Sort the knots and remove repeats.
  - `ErrNotFinite` (type `*NotFiniteError`): A knot or value is NaN or infinite. Correct it: Remove the bad number.
  - `ErrLengthMismatch` (type `*LengthMismatchError`): A slice has the wrong length. Correct it: Give each slice the length that the Inputs table shows.
  - `ErrOutsideGrid` (type `*OutsideGridError`): The point is outside the knots and the rule is `ExtrapolateError`. Correct it: Use a point inside the knots, or use `ExtrapolateEndPiece`.
  - `ErrOutOfRange` (type `*OutOfRangeError`): The result is too large for the number type. Correct it: Scale your data, or use `float64`.
- **Single precision:** pass `[]float32` slices and `float32` points. The same function takes them, and the result has the type `float32`.
- **Example:**

```go
v, err := interp.Bilinear([]float64{0, 1, 2}, []float64{0, 1, 2}, []float64{0, 1, 2, 1, 2, 3, 4, 5, 6}, [2]float64{0.5, 1.5}, interp.ExtrapolateError)
if err != nil {
	panic(err)
}
fmt.Printf("%.4f\n", v)
```

```text
[2.0000 1.0000 1.0000]
```

- **Method:** It does linear interpolation in one direction, then in the other.

### `BicubicSlopes`

- **In plain words:** Makes the slopes that `bicubic` needs. Call it once for each grid.

- **Call:** `func BicubicSlopes[T Float](x, y, z, work, slopes []T) error`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `[]T` | any unit | the knots in the first direction | 2 or more, finite, increasing |
  | `y` | `[]T` | any unit | the knots in the second direction | 2 or more, finite, increasing |
  | `z` | `[]T` | unit of the surface | the values on the grid, row by row: `z[i*len(y)+j]` is the value at `(x[i], y[j])` | `len(x)*len(y)` numbers, all finite |
  | `work` | `[]T` | none | scratch numbers for the function | at least `3*max(len(x), len(y))` |
  | `slopes` | `[]T` | unit of `z` per unit of `x` or `y` | output: first the slope in `x`, then in `y`, then the cross slope | exactly `3*len(x)*len(y)` numbers |

- **Result:** `error`: `nil` when the slopes are in `slopes`.
- **Errors:**
  - `ErrTooFewPoints` (type `*TooFewPointsError`): A grid has fewer knots than needed. Correct it: Give more knots.
  - `ErrNotIncreasing` (type `*NotIncreasingError`): A knot is not larger than the knot before it. Correct it: Sort the knots and remove repeats.
  - `ErrNotFinite` (type `*NotFiniteError`): A knot or value is NaN or infinite. Correct it: Remove the bad number.
  - `ErrLengthMismatch` (type `*LengthMismatchError`): A slice has the wrong length. Correct it: Give each slice the length that the Inputs table shows.
  - `ErrBufferTooShort` (type `*BufferTooShortError`): A work slice is too short. Correct it: Make the work slice as long as the Inputs table says.
  - `ErrOutOfRange` (type `*OutOfRangeError`): The result is too large for the number type. Correct it: Scale your data, or use `float64`.
- **Single precision:** pass `[]float32` slices and `float32` points. The same function takes them, and the result has the type `float32`.
- **Example:**

```go
slopes := make([]float64, 27)
work := make([]float64, 9)
err := interp.BicubicSlopes([]float64{0, 1, 2}, []float64{0, 1, 2}, []float64{0, 1, 2, 1, 2, 3, 4, 5, 6}, work, slopes)
if err != nil {
	panic(err)
}
fmt.Printf("%.4f\n", slopes[:3])
```

```text
[0.0000 0.0000 0.0000]
```

- **Method:** It fits a not-a-knot cubic spline along each row and each column.

### `Bicubic`

- **In plain words:** Tells you the height of a smooth surface at one point when you know the heights on a grid. Use it when a surface with creases is not good enough.

- **Call:** `func Bicubic[T Float](x, y, z, slopes []T, p [2]T, extrapolate Extrapolate) ([3]T, error)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `[]T` | any unit | the knots in the first direction | 2 or more, finite, increasing |
  | `y` | `[]T` | any unit | the knots in the second direction | 2 or more, finite, increasing |
  | `z` | `[]T` | unit of the surface | the values on the grid, row by row: `z[i*len(y)+j]` is the value at `(x[i], y[j])` | `len(x)*len(y)` numbers, all finite |
  | `slopes` | `[]T` | see `BicubicSlopes` | the numbers that `BicubicSlopes` made for the same grid | `3*len(x)*len(y)` numbers |
  | `p` | `[2]T` | same as `x` and `y` | the point, as `{x, y}` | finite |
  | `extrapolate` | `Extrapolate` | none | what to do for a point outside the knots: `ExtrapolateError` gives an error, `ExtrapolateEndPiece` continues the end piece | one of the two constants |

- **Result:** `[3]T`: the value, the slope in the `x` direction, the slope in the `y` direction. The second result is an `error`.
- **Errors:**
  - `ErrTooFewPoints` (type `*TooFewPointsError`): A grid has fewer knots than needed. Correct it: Give more knots.
  - `ErrNotIncreasing` (type `*NotIncreasingError`): A knot is not larger than the knot before it. Correct it: Sort the knots and remove repeats.
  - `ErrNotFinite` (type `*NotFiniteError`): A knot or value is NaN or infinite. Correct it: Remove the bad number.
  - `ErrLengthMismatch` (type `*LengthMismatchError`): A slice has the wrong length. Correct it: Give each slice the length that the Inputs table shows.
  - `ErrOutsideGrid` (type `*OutsideGridError`): The point is outside the knots and the rule is `ExtrapolateError`. Correct it: Use a point inside the knots, or use `ExtrapolateEndPiece`.
  - `ErrOutOfRange` (type `*OutOfRangeError`): The result is too large for the number type. Correct it: Scale your data, or use `float64`.
- **Single precision:** pass `[]float32` slices and `float32` points. The same function takes them, and the result has the type `float32`.
- **Example:**

```go
slopes := make([]float64, 27)
work := make([]float64, 9)
err := interp.BicubicSlopes([]float64{0, 1, 2}, []float64{0, 1, 2}, []float64{0, 1, 2, 1, 2, 3, 4, 5, 6}, work, slopes)
if err != nil {
	panic(err)
}
v, err := interp.Bicubic([]float64{0, 1, 2}, []float64{0, 1, 2}, []float64{0, 1, 2, 1, 2, 3, 4, 5, 6}, slopes, [2]float64{0.5, 1.5}, interp.ExtrapolateError)
if err != nil {
	panic(err)
}
fmt.Printf("%.4f\n", v)
```

```text
[1.7500 1.0000 1.0000]
```

- **Method:** It evaluates a cubic patch (a small surface piece) built from the values and the slopes at the four corners of the cell.

## Errors

Each error is a sentinel (a value that you compare with) and a pointer type (a type that holds the details).
`errors.Is` matches the sentinel. `errors.As` gives the fields.
A function does not panic on bad input. It returns an error.

| Sentinel | Type | Fields | Text |
|---|---|---|---|
| `ErrTooFewPoints` | `*TooFewPointsError` | `Name`, `Count`, `Needed` | `grid x has 1 points, needs at least 2` |
| `ErrNotIncreasing` | `*NotIncreasingError` | `Name`, `Index` | `grid x is not strictly increasing at index 2` |
| `ErrNotFinite` | `*NotFiniteError` | `Name`, `Index` | `y[1] is not finite` |
| `ErrLengthMismatch` | `*LengthMismatchError` | `Name`, `Expected`, `Got` | `y has length 2, expected 3` |
| `ErrBufferTooShort` | `*BufferTooShortError` | `Name`, `Needed`, `Got` | `work has length 3, needs at least 6` |
| `ErrInvalidInput` | `*InvalidInputError` | `Name`, `Reason` | `invalid input y: endpoint values must be equal` |
| `ErrOutsideGrid` | `*OutsideGridError` | none | `the point is outside the grid` |
| `ErrOutOfRange` | `*OutOfRangeError` | `Name` | `d is out of the range of the float type` |

## Number types

- Every function takes `float32` or `float64` through the type set `Float`. All slices of one call have the same type.
- Counts and indexes are `int`.
- A point of a surface is `[2]T`. A result of `Eval`, `Bilinear` or `Bicubic` is an array of `T`.
- `float32` results are computed in `float32`, with the same function names.
- The units are yours. Slopes have the unit of the value per unit of the coordinate. Integrals have the unit of the value times the unit of the coordinate.

## Accuracy

A Go result can differ from the Rust result in the last bits. Go results are not bit-identical to the Rust results.
The tests compare each Go result with an exact answer and hold it within the allowed error of each case.
The allowed error is a few units of the rounding step of the number type, scaled to the size of the data.
In the Rust validation report, the largest error is 0.1254 of the allowed error for `float64` and 0.1215 for `float32`. A value of 1 or less passes.
The Go tests hold the same bounds.

## Release notes

Newest first. See the [full change log](https://github.com/ricemath/ricemath-interp/blob/main/CHANGELOG.md).

- **Unreleased**: this page, with a section for every function.
- **Go 0.1.1**: the Go package is not released. It builds from a checkout. See [the Go change log](https://github.com/ricemath/ricemath-interp/blob/main/go/CHANGELOG.md).

## Help

Ask a question or report a fault on the [issues page](https://github.com/ricemath/ricemath-interp/issues).

## Technical notes

- Version: the version of the Go package follows the Rust crate. A release will be the git tag `go/vX.Y.Z`. Version v0 makes no stability promise.
- Go follows the steps of the Rust code, with the standard library only. The `math` functions of Go are not the `libm` ones, and Go computes `float32` ones in `float64`, so the last bits can differ.
- A product that feeds a sum is written `T(x*y) + z`. No architecture fuses the product into a fused multiply-add.
- The optional package `ricemath.com/interp/cgo` (import as `interpcgo`) calls the Rust C library. It needs cgo, a C compiler and `cargo build --release -p ricemath-interp-capi`. Its results come from Rust. See [docs/go.md](https://github.com/ricemath/ricemath-interp/blob/main/docs/go.md).
- Documents: [package documentation](https://pkg.go.dev/ricemath.com/interp), [docs/go.md](https://github.com/ricemath/ricemath-interp/blob/main/docs/go.md), [INSTALL.md](https://github.com/ricemath/ricemath-interp/blob/main/go/INSTALL.md), [CONTRIBUTING.md](https://github.com/ricemath/ricemath-interp/blob/main/go/CONTRIBUTING.md).
- Licence files: [LICENSE-MIT](https://github.com/ricemath/ricemath-interp/blob/main/go/LICENSE-MIT) and [LICENSE-APACHE](https://github.com/ricemath/ricemath-interp/blob/main/go/LICENSE-APACHE).
- The Go test `go/readme_examples_test.go` runs the examples of this page and compares the printed output with the page.
- The Go steps of `tools/gate.sh` run `gofumpt`, `goimports`, `go vet`, `staticcheck`, `golangci-lint` and `go test -race`, and build for `linux/arm64`, `darwin/arm64`, `windows/amd64`, `js/wasm` and `linux/s390x`.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-interp/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-interp/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
