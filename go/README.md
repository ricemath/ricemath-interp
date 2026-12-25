# interp, for Go

**Languages:** [Rust](https://github.com/ricemath/ricemath-interp/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-interp/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-interp/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-interp/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-interp/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-interp/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-interp/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-interp/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-interp/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-interp/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-interp/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-interp/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-interp/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-interp/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-interp/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-interp/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-interp/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-interp/blob/main/docs/pages/under-construction.md#vb)

Sometimes you know a value at only a few places. For example, you measure the temperature at 8:00, 12:00 and 16:00. You want to know the temperature at 10:30. This library works out that missing value. This is called interpolation. It also tells you how fast the value changes, and the total amount that builds up over a range. Engineers, scientists and programmers use it for sensor data, tables and curves. Example: you have the speed of a car at every 10 seconds. You ask the library for the speed at 25 seconds, and for the distance that the car drove in the first minute. The library checks your numbers and gives you an error, not a wrong answer, when they are bad.

The Go package is `ricemath.com/interp` (package name `interp`). It is pure Go: it needs no cgo, no C compiler and no other module.

## Install

Install the module with `go get ricemath.com/interp@v0.1.2`. To build it from a checkout of the repository instead:

```text
git clone https://github.com/ricemath/ricemath-interp
cd ricemath-interp/go
go build ./...
go test ./...
```

To use it in your own program, point your module at the checkout:

```text
go mod init example
go mod edit -require=ricemath.com/interp@v0.0.0
go mod edit -replace=ricemath.com/interp=/path/to/ricemath-interp/go
```

- Supported Go version: 1.24 or newer (the `go` line of [go.mod](https://github.com/ricemath/ricemath-interp/blob/main/go/go.mod)).
- Supported platforms: all that Go builds for. The tests build for Linux, macOS, Windows, WebAssembly and big-endian s390x.
- Import line: `import interp "ricemath.com/interp"`

## Quick start

A program that gets a result:

```go
package main

import (
	"fmt"

	interp "ricemath.com/interp"
)

func main() {
	x := []float64{0, 1, 2, 3}
	y := []float64{0, 1, 4, 9}
	d := make([]float64, 4)
	if err := interp.PchipSlopes(x, y, d); err != nil {
		fmt.Println("error:", err)
		return
	}
	c, err := interp.NewPiecewiseCubic(x, y, d, interp.ExtrapolateError)
	if err != nil {
		fmt.Println("error:", err)
		return
	}
	v, err := c.Value(1.5)
	if err != nil {
		fmt.Println("error:", err)
		return
	}
	fmt.Printf("value at 1.5: %.4f\n", v)
}
```

```text
value at 1.5: 2.2188
```

A program that shows an error:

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
}
```

```text
name x, index 2
```

## Functions

Each name links to its section. A method of `Linear` or `PiecewiseCubic` is written `Type.Method`.

| Name | Use |
|---|---|
| [`CheckGrid`](#checkgrid) | Tells you if a list of knots is good to use. |
| [`CheckValues`](#checkvalues) | Tells you if a list of values is good to use with a list of knots. |
| [`FindInterval`](#findinterval) | Tells you which piece of the knot list holds your point. |
| [`NewLinear`](#newlinear) | Builds a broken line through your points. |
| [`Linear.Eval`](#lineareval) | Gives you the value and the steepness of the line at one point, in one call. |
| [`Linear.Value`](#linearvalue) | Tells you the height of the line at one point. |
| [`Linear.Derivative`](#linearderivative) | Tells you how steep the line is at one point (the slope). |
| [`Linear.Integral`](#linearintegral) | Tells you the area under the line between two points. |
| [`NewPiecewiseCubic`](#newpiecewisecubic) | Builds a smooth curve through your points with the slopes that you give. |
| [`PiecewiseCubic.Eval`](#piecewisecubiceval) | Gives you the value, the slope and the bend of the curve at one point, in one call. |
| [`PiecewiseCubic.Value`](#piecewisecubicvalue) | Tells you the height of the curve at one point. |
| [`PiecewiseCubic.Derivative`](#piecewisecubicderivative) | Tells you how steep the curve is at one point. |
| [`PiecewiseCubic.SecondDerivative`](#piecewisecubicsecondderivative) | Tells you how fast the steepness changes at one point. |
| [`PiecewiseCubic.Integral`](#piecewisecubicintegral) | Tells you the area under the curve between two points. |
| [`LinearValuesSorted`](#linearvaluessorted) | Gives you the values of a `Linear` curve at many points that are already in order. |
| [`CubicValuesSorted`](#cubicvaluessorted) | Gives you the values of a `PiecewiseCubic` curve at many points that are already in order. |
| [`PchipSlopes`](#pchipslopes) | Makes slopes that never let the curve overshoot your data. |
| [`AkimaSlopes`](#akimaslopes) | Makes slopes that follow local changes of the data and are not pulled by a far point. |
| [`MakimaSlopes`](#makimaslopes) | Makes slopes like Akima, with less overshoot on flat parts. |
| [`CubicSplineSlopes`](#cubicsplineslopes) | Makes the slopes of the smoothest curve through your points (a cubic spline: the curve bends without a jump in its slope or its bend). |
| [`PeriodicSplineSlopes`](#periodicsplineslopes) | Makes the slopes for data that repeat, such as the hour of the day or an angle. |
| [`Bilinear`](#bilinear) | Tells you the height of a surface at one point when you know the heights on a grid. |
| [`BicubicSlopes`](#bicubicslopes) | Makes the slopes that `bicubic` needs. |
| [`Bicubic`](#bicubic) | Tells you the height of a smooth surface at one point when you know the heights on a grid. |

For many sorted points, use `LinearValuesSorted` or `CubicValuesSorted`.

Each example below is the body of `func main`. Put it inside `main` with the imports `errors`, `fmt` and `interp "ricemath.com/interp"`. The text block after an example is its printed result.

### `CheckGrid`

- **In plain words:** Tells you if a list of knots is good to use. Use it when the list comes from a file or a user.

- **Call:** `func CheckGrid[T Float](name string, x []T, minPoints int) error`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `name` | `string` | none | the name that an error shows | any text |
| `x` | `[]T` | any unit | the knots to check | any length |
| `minPoints` | `int` | none | the least number of knots that you accept | a whole number |

- **Result:** `error`: `nil` when the grid is good.
- **Errors:**
  - `ErrTooFewPoints` (type `*TooFewPointsError`): A grid has fewer knots than the function needs. Give more knots.
  - `ErrNotIncreasing` (type `*NotIncreasingError`): A knot is not larger than the knot before it. Sort the knots and remove repeated knots.
  - `ErrNotFinite` (type `*NotFiniteError`): A number is NaN (not a number) or infinite. Replace or remove the number at the index that the error shows.
- **Single precision:** give `float32` slices and the same function computes in single precision.
- **Example:**

```go
x := []float64{0, 1, 2, 3}
err := interp.CheckGrid("x", x, 2)
fmt.Println("error:", err)
```

```text
error: <nil>
```

- **Method:** It counts the knots, then looks at each knot once.

### `CheckValues`

- **In plain words:** Tells you if a list of values is good to use with a list of knots. Use it before you give the values to a function.

- **Call:** `func CheckValues[T Float](name string, v []T, length int) error`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `name` | `string` | none | the name that an error shows | any text |
| `v` | `[]T` | any unit | the numbers to check | any numbers |
| `length` | `int` | none | the length that `v` must have | a whole number |

- **Result:** `error`: `nil` when the numbers are good.
- **Errors:**
  - `ErrLengthMismatch` (type `*LengthMismatchError`): A list has the wrong length. Give each list the length that the error shows.
  - `ErrNotFinite` (type `*NotFiniteError`): A number is NaN (not a number) or infinite. Replace or remove the number at the index that the error shows.
- **Single precision:** give `float32` slices and the same function computes in single precision.
- **Example:**

```go
y := []float64{0, 1, 4, 9}
err := interp.CheckValues("y", y, 4)
fmt.Println("error:", err)
```

```text
error: <nil>
```

- **Method:** It compares the length, then looks at each value once.

### `FindInterval`

- **In plain words:** Tells you which piece of the knot list holds your point. Use it when you write your own code to pick a piece.

- **Call:** `func FindInterval[T Float](x []T, t T) int`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `[]T` | any unit | the knots; the function does not check them | at least 2, increasing |
| `t` | `T` | x unit | the point | any number |

- **Result:** `int`: the number of the piece, counted from 0.
- **Errors:** none. This function never fails.
- **Single precision:** give `float32` slices and the same function computes in single precision.
- **Example:**

```go
x := []float64{0, 1, 2, 3}
i := interp.FindInterval(x, 1.5)
fmt.Println(i)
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
| `x` | `[]T` | any unit (the x unit) | the knots | at least 2, finite, increasing |
| `y` | `[]T` | any unit (the y unit) | the known values, one for each knot | finite, same length as `x` |
| `extrapolate` | `Extrapolate` | none | what to do for a point outside the knots | the error rule or the end piece rule |

- **Result:** `Linear[T]` and `error`. The object keeps your slices; it makes no copy.
- **Errors:**
  - `ErrTooFewPoints` (type `*TooFewPointsError`): A grid has fewer knots than the function needs. Give more knots.
  - `ErrNotIncreasing` (type `*NotIncreasingError`): A knot is not larger than the knot before it. Sort the knots and remove repeated knots.
  - `ErrNotFinite` (type `*NotFiniteError`): A number is NaN (not a number) or infinite. Replace or remove the number at the index that the error shows.
  - `ErrLengthMismatch` (type `*LengthMismatchError`): A list has the wrong length. Give each list the length that the error shows.
- **Single precision:** give `float32` slices and the same function computes in single precision.
- **Example:**

The rule `ExtrapolateError` gives an error for a point outside the knots. `ExtrapolateEndPiece` continues the end piece.

```go
line, err := interp.NewLinear([]float64{0, 1, 3}, []float64{0, 2, 4}, interp.ExtrapolateError)
fmt.Println(err)
fmt.Println(line.Knots())
```

```text
<nil>
[0 1 3]
```

- **Method:** It checks the data and keeps it.

### `Linear.Eval`

- **In plain words:** Gives you the value and the steepness of the line at one point, in one call.

- **Call:** `func (c Linear[T]) Eval(t T) ([2]T, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t` | `T` | x unit | the point | finite |

- **Result:** `[2]T` and `error`: the value, then the slope.
- **Errors:**
  - `ErrInvalidInput` (type `*InvalidInputError`): The point is NaN or infinite. Give a finite point.
  - `ErrOutsideGrid` (type `*OutsideGridError`): The point is outside the knots and the rule is the error rule. Move the point inside the knots, or use the end piece rule.
  - `ErrOutOfRange` (type `*OutOfRangeError`): A result is too large for the number type. Scale the data, or use double precision.
- **Single precision:** give `float32` slices and the same function computes in single precision.
- **Example:**

Build `line` with `NewLinear` first.

```go
line, _ := interp.NewLinear([]float64{0, 1, 3}, []float64{0, 2, 4}, interp.ExtrapolateError)
v, err := line.Eval(1.5)
fmt.Println(err)
fmt.Printf("%.4f\n", v)
```

```text
<nil>
[2.5000 1.0000]
```

- **Method:** It finds the piece, then uses the line of that piece.

### `Linear.Value`

- **In plain words:** Tells you the height of the line at one point.

- **Call:** `func (c Linear[T]) Value(t T) (T, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t` | `T` | x unit | the point | finite |

- **Result:** `T` and `error`: the value, in the y unit.
- **Errors:**
  - `ErrInvalidInput` (type `*InvalidInputError`): The point is NaN or infinite. Give a finite point.
  - `ErrOutsideGrid` (type `*OutsideGridError`): The point is outside the knots and the rule is the error rule. Move the point inside the knots, or use the end piece rule.
  - `ErrOutOfRange` (type `*OutOfRangeError`): A result is too large for the number type. Scale the data, or use double precision.
- **Single precision:** give `float32` slices and the same function computes in single precision.
- **Example:**

Build `line` with `NewLinear` first.

```go
line, _ := interp.NewLinear([]float64{0, 1, 3}, []float64{0, 2, 4}, interp.ExtrapolateError)
v, err := line.Value(1.5)
fmt.Println(err)
fmt.Printf("%.4f\n", v)
```

```text
<nil>
2.5000
```

- **Method:** It finds the piece, then adds the slope of the piece times the distance from its left knot.

### `Linear.Derivative`

- **In plain words:** Tells you how steep the line is at one point (the slope).

- **Call:** `func (c Linear[T]) Derivative(t T) (T, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t` | `T` | x unit | the point | finite |

- **Result:** `T` and `error`: the slope, in the y unit per x unit.
- **Errors:**
  - `ErrInvalidInput` (type `*InvalidInputError`): The point is NaN or infinite. Give a finite point.
  - `ErrOutsideGrid` (type `*OutsideGridError`): The point is outside the knots and the rule is the error rule. Move the point inside the knots, or use the end piece rule.
  - `ErrOutOfRange` (type `*OutOfRangeError`): A result is too large for the number type. Scale the data, or use double precision.
- **Single precision:** give `float32` slices and the same function computes in single precision.
- **Example:**

Build `line` with `NewLinear` first.

```go
line, _ := interp.NewLinear([]float64{0, 1, 3}, []float64{0, 2, 4}, interp.ExtrapolateError)
v, err := line.Derivative(1.5)
fmt.Println(err)
fmt.Printf("%.4f\n", v)
```

```text
<nil>
1.0000
```

- **Method:** It divides the rise of the piece by its width.

### `Linear.Integral`

- **In plain words:** Tells you the area under the line between two points. Use it for a total, such as the distance when you know the speed.

- **Call:** `func (c Linear[T]) Integral(a, b T) (T, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `T` | x unit | the start point | finite |
| `b` | `T` | x unit | the end point; a value smaller than `a` changes the sign | finite |

- **Result:** `T` and `error`: the area, in the y unit times the x unit.
- **Errors:**
  - `ErrInvalidInput` (type `*InvalidInputError`): The point is NaN or infinite. Give a finite point.
  - `ErrOutsideGrid` (type `*OutsideGridError`): The point is outside the knots and the rule is the error rule. Move the point inside the knots, or use the end piece rule.
  - `ErrOutOfRange` (type `*OutOfRangeError`): A result is too large for the number type. Scale the data, or use double precision.
- **Single precision:** give `float32` slices and the same function computes in single precision.
- **Example:**

Build `line` with `NewLinear` first.

```go
line, _ := interp.NewLinear([]float64{0, 1, 3}, []float64{0, 2, 4}, interp.ExtrapolateError)
v, err := line.Integral(0, 3)
fmt.Println(err)
fmt.Printf("%.4f\n", v)
```

```text
<nil>
7.0000
```

- **Method:** It adds the exact area of each piece (a trapezoid) between the two points.

### `NewPiecewiseCubic`

- **In plain words:** Builds a smooth curve through your points with the slopes that you give. Do this once, then ask the curve for values.

- **Call:** `func NewPiecewiseCubic[T Float](x, y, d []T, extrapolate Extrapolate) (PiecewiseCubic[T], error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `[]T` | any unit (the x unit) | the knots | at least 2, finite, increasing |
| `y` | `[]T` | any unit (the y unit) | the known values, one for each knot | finite, same length as `x` |
| `d` | `[]T` | y unit per x unit | the slope at each knot | finite, same length as `x` |
| `extrapolate` | `Extrapolate` | none | what to do for a point outside the knots | the error rule or the end piece rule |

- **Result:** `PiecewiseCubic[T]` and `error`. The object keeps your slices; it makes no copy.
- **Errors:**
  - `ErrTooFewPoints` (type `*TooFewPointsError`): A grid has fewer knots than the function needs. Give more knots.
  - `ErrNotIncreasing` (type `*NotIncreasingError`): A knot is not larger than the knot before it. Sort the knots and remove repeated knots.
  - `ErrNotFinite` (type `*NotFiniteError`): A number is NaN (not a number) or infinite. Replace or remove the number at the index that the error shows.
  - `ErrLengthMismatch` (type `*LengthMismatchError`): A list has the wrong length. Give each list the length that the error shows.
- **Single precision:** give `float32` slices and the same function computes in single precision.
- **Example:**

Use `PchipSlopes`, `AkimaSlopes`, `MakimaSlopes` or `CubicSplineSlopes` to make `d`.

```go
x := []float64{0, 1, 2, 3}
y := []float64{0, 1, 4, 9}
c, err := interp.NewPiecewiseCubic(x, y, []float64{0, 2, 4, 6}, interp.ExtrapolateError)
fmt.Println(err)
fmt.Println(c.Slopes())
```

```text
<nil>
[0 2 4 6]
```

- **Method:** It checks the data and keeps it.

### `PiecewiseCubic.Eval`

- **In plain words:** Gives you the value, the slope and the bend of the curve at one point, in one call.

- **Call:** `func (c PiecewiseCubic[T]) Eval(t T) ([3]T, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t` | `T` | x unit | the point | finite |

- **Result:** `[3]T` and `error`: the value, the slope, then the second derivative.
- **Errors:**
  - `ErrInvalidInput` (type `*InvalidInputError`): The point is NaN or infinite. Give a finite point.
  - `ErrOutsideGrid` (type `*OutsideGridError`): The point is outside the knots and the rule is the error rule. Move the point inside the knots, or use the end piece rule.
  - `ErrOutOfRange` (type `*OutOfRangeError`): A result is too large for the number type. Scale the data, or use double precision.
- **Single precision:** give `float32` slices and the same function computes in single precision.
- **Example:**

Build `c` with `NewPiecewiseCubic` first.

```go
x := []float64{0, 1, 2, 3}
y := []float64{0, 1, 4, 9}
c, _ := interp.NewPiecewiseCubic(x, y, []float64{0, 2, 4, 6}, interp.ExtrapolateError)
v, err := c.Eval(1.5)
fmt.Println(err)
fmt.Printf("%.4f\n", v)
```

```text
<nil>
[2.2500 3.0000 2.0000]
```

- **Method:** It finds the piece and evaluates its cubic and the derivatives of the cubic.

### `PiecewiseCubic.Value`

- **In plain words:** Tells you the height of the curve at one point.

- **Call:** `func (c PiecewiseCubic[T]) Value(t T) (T, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t` | `T` | x unit | the point | finite |

- **Result:** `T` and `error`: the value, in the y unit.
- **Errors:**
  - `ErrInvalidInput` (type `*InvalidInputError`): The point is NaN or infinite. Give a finite point.
  - `ErrOutsideGrid` (type `*OutsideGridError`): The point is outside the knots and the rule is the error rule. Move the point inside the knots, or use the end piece rule.
  - `ErrOutOfRange` (type `*OutOfRangeError`): A result is too large for the number type. Scale the data, or use double precision.
- **Single precision:** give `float32` slices and the same function computes in single precision.
- **Example:**

Build `c` with `NewPiecewiseCubic` first.

```go
x := []float64{0, 1, 2, 3}
y := []float64{0, 1, 4, 9}
c, _ := interp.NewPiecewiseCubic(x, y, []float64{0, 2, 4, 6}, interp.ExtrapolateError)
v, err := c.Value(1.5)
fmt.Println(err)
fmt.Printf("%.4f\n", v)
```

```text
<nil>
2.2500
```

- **Method:** It finds the piece and evaluates its cubic.

### `PiecewiseCubic.Derivative`

- **In plain words:** Tells you how steep the curve is at one point.

- **Call:** `func (c PiecewiseCubic[T]) Derivative(t T) (T, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t` | `T` | x unit | the point | finite |

- **Result:** `T` and `error`: the slope, in the y unit per x unit.
- **Errors:**
  - `ErrInvalidInput` (type `*InvalidInputError`): The point is NaN or infinite. Give a finite point.
  - `ErrOutsideGrid` (type `*OutsideGridError`): The point is outside the knots and the rule is the error rule. Move the point inside the knots, or use the end piece rule.
  - `ErrOutOfRange` (type `*OutOfRangeError`): A result is too large for the number type. Scale the data, or use double precision.
- **Single precision:** give `float32` slices and the same function computes in single precision.
- **Example:**

Build `c` with `NewPiecewiseCubic` first.

```go
x := []float64{0, 1, 2, 3}
y := []float64{0, 1, 4, 9}
c, _ := interp.NewPiecewiseCubic(x, y, []float64{0, 2, 4, 6}, interp.ExtrapolateError)
v, err := c.Derivative(1.5)
fmt.Println(err)
fmt.Printf("%.4f\n", v)
```

```text
<nil>
3.0000
```

- **Method:** It evaluates the first derivative of the cubic of the piece.

### `PiecewiseCubic.SecondDerivative`

- **In plain words:** Tells you how fast the steepness changes at one point. A large number means a sharp bend.

- **Call:** `func (c PiecewiseCubic[T]) SecondDerivative(t T) (T, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t` | `T` | x unit | the point | finite |

- **Result:** `T` and `error`: the second derivative, in the y unit per x unit, twice.
- **Errors:**
  - `ErrInvalidInput` (type `*InvalidInputError`): The point is NaN or infinite. Give a finite point.
  - `ErrOutsideGrid` (type `*OutsideGridError`): The point is outside the knots and the rule is the error rule. Move the point inside the knots, or use the end piece rule.
  - `ErrOutOfRange` (type `*OutOfRangeError`): A result is too large for the number type. Scale the data, or use double precision.
- **Single precision:** give `float32` slices and the same function computes in single precision.
- **Example:**

Build `c` with `NewPiecewiseCubic` first.

```go
x := []float64{0, 1, 2, 3}
y := []float64{0, 1, 4, 9}
c, _ := interp.NewPiecewiseCubic(x, y, []float64{0, 2, 4, 6}, interp.ExtrapolateError)
v, err := c.SecondDerivative(1.5)
fmt.Println(err)
fmt.Printf("%.4f\n", v)
```

```text
<nil>
2.0000
```

- **Method:** It evaluates the second derivative of the cubic of the piece.

### `PiecewiseCubic.Integral`

- **In plain words:** Tells you the area under the curve between two points.

- **Call:** `func (c PiecewiseCubic[T]) Integral(a, b T) (T, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `T` | x unit | the start point | finite |
| `b` | `T` | x unit | the end point; a value smaller than `a` changes the sign | finite |

- **Result:** `T` and `error`: the area, in the y unit times the x unit.
- **Errors:**
  - `ErrInvalidInput` (type `*InvalidInputError`): The point is NaN or infinite. Give a finite point.
  - `ErrOutsideGrid` (type `*OutsideGridError`): The point is outside the knots and the rule is the error rule. Move the point inside the knots, or use the end piece rule.
  - `ErrOutOfRange` (type `*OutOfRangeError`): A result is too large for the number type. Scale the data, or use double precision.
- **Single precision:** give `float32` slices and the same function computes in single precision.
- **Example:**

Build `c` with `NewPiecewiseCubic` first.

```go
x := []float64{0, 1, 2, 3}
y := []float64{0, 1, 4, 9}
c, _ := interp.NewPiecewiseCubic(x, y, []float64{0, 2, 4, 6}, interp.ExtrapolateError)
v, err := c.Integral(0, 3)
fmt.Println(err)
fmt.Printf("%.4f\n", v)
```

```text
<nil>
9.0000
```

- **Method:** It adds the exact integral of the cubic of each piece between the two points.

### `LinearValuesSorted`

- **In plain words:** Gives you the values of a `Linear` curve at many points that are already in order.

- **Call:** `func LinearValuesSorted[T Float](c Linear[T], t, out []T) error`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `c` | `Linear[T]` | none | the line | built with `NewLinear` |
| `t` | `[]T` | x unit | the points | finite, in order from small to large |
| `out` | `[]T` | y unit | the output list | the same length as `t` |

- **Result:** `error`; the values are in `out`. Each value is the value that `Linear.Value` gives, with the same bits.
- **Errors:**
  - `ErrLengthMismatch` (type `*LengthMismatchError`): `out` has a different length from `t`. Give an `out` of the length of `t`.
  - `ErrInvalidInput` (type `*InvalidInputError`): A point is NaN or infinite, or a point is smaller than the point before it. Give finite points in order.
  - `ErrOutsideGrid` (type `*OutsideGridError`): A point is outside the knots and the rule is the error rule. Move the point inside the knots, or use the end piece rule.
  - `ErrOutOfRange` (type `*OutOfRangeError`): A value is too large for the number type. Scale the data, or use double precision.
  - The values before the first bad point are written.
- **Single precision:** give `float32` slices and the same function computes in single precision.
- **Example:**

Build `line` with `NewLinear` first.

```go
line, _ := interp.NewLinear([]float64{0, 1, 3}, []float64{0, 2, 4}, interp.ExtrapolateError)
out := make([]float64, 3)
err := interp.LinearValuesSorted(line, []float64{0.5, 1, 1.5}, out)
fmt.Println(err)
fmt.Println(out)
```

```text
<nil>
[1 2 2.5]
```

- **Method:** It walks forward along the knots once, so it needs time in proportion to the knots plus the points.

### `CubicValuesSorted`

- **In plain words:** Gives you the values of a `PiecewiseCubic` curve at many points that are already in order.

- **Call:** `func CubicValuesSorted[T Float](c PiecewiseCubic[T], t, out []T) error`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `c` | `PiecewiseCubic[T]` | none | the curve | built with `NewPiecewiseCubic` |
| `t` | `[]T` | x unit | the points | finite, in order from small to large |
| `out` | `[]T` | y unit | the output list | the same length as `t` |

- **Result:** `error`; the values are in `out`. Each value is the value that `PiecewiseCubic.Value` gives, with the same bits.
- **Errors:**
  - `ErrLengthMismatch` (type `*LengthMismatchError`): `out` has a different length from `t`. Give an `out` of the length of `t`.
  - `ErrInvalidInput` (type `*InvalidInputError`): A point is NaN or infinite, or a point is smaller than the point before it. Give finite points in order.
  - `ErrOutsideGrid` (type `*OutsideGridError`): A point is outside the knots and the rule is the error rule. Move the point inside the knots, or use the end piece rule.
  - `ErrOutOfRange` (type `*OutOfRangeError`): A value is too large for the number type. Scale the data, or use double precision.
  - The values before the first bad point are written.
- **Single precision:** give `float32` slices and the same function computes in single precision.
- **Example:**

Build `curve` with `NewPiecewiseCubic` first.

```go
curve, _ := interp.NewPiecewiseCubic([]float64{0, 1}, []float64{0, 1}, []float64{1, 1}, interp.ExtrapolateError)
out := make([]float64, 3)
err := interp.CubicValuesSorted(curve, []float64{0, 0.5, 1}, out)
fmt.Println(err)
fmt.Println(out)
```

```text
<nil>
[0 0.5 1]
```

- **Method:** It walks forward along the knots once, so it needs time in proportion to the knots plus the points.

### `PchipSlopes`

- **In plain words:** Makes slopes that never let the curve overshoot your data. Use it when the data only go up or only go down, such as a running total.

- **Call:** `func PchipSlopes[T Float](x, y, d []T) error`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `[]T` | any unit (the x unit) | the knots | at least 2, finite, increasing |
| `y` | `[]T` | any unit (the y unit) | the known values, one for each knot | finite, same length as `x` |
| `d` | `[]T` | y unit per x unit | the slopes, one for each knot; an output list that the function fills | same length as `x` |

- **Result:** `error`: `nil` when it worked. The slopes are in `d`.
- **Errors:**
  - `ErrTooFewPoints` (type `*TooFewPointsError`): A grid has fewer knots than the function needs. Give more knots.
  - `ErrNotIncreasing` (type `*NotIncreasingError`): A knot is not larger than the knot before it. Sort the knots and remove repeated knots.
  - `ErrNotFinite` (type `*NotFiniteError`): A number is NaN (not a number) or infinite. Replace or remove the number at the index that the error shows.
  - `ErrLengthMismatch` (type `*LengthMismatchError`): A list has the wrong length. Give each list the length that the error shows.
  - `ErrOutOfRange` (type `*OutOfRangeError`): A result is too large for the number type. Scale the data, or use double precision.
- **Single precision:** give `float32` slices and the same function computes in single precision.
- **Example:**

```go
x := []float64{0, 1, 2, 3}
y := []float64{0, 1, 4, 9}
d := make([]float64, 4)
err := interp.PchipSlopes(x, y, d)
fmt.Println(err)
fmt.Printf("%.4f\n", d)
```

```text
<nil>
[0.0000 1.5000 3.7500 6.0000]
```

- **Method:** It uses a weighted mean of the neighbour secants (the lines between points), and it sets a slope to 0 where the data change direction.

### `AkimaSlopes`

- **In plain words:** Makes slopes that follow local changes of the data and are not pulled by a far point. Use it for data with a bump.

- **Call:** `func AkimaSlopes[T Float](x, y, d []T) error`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `[]T` | any unit (the x unit) | the knots | at least 2, finite, increasing |
| `y` | `[]T` | any unit (the y unit) | the known values, one for each knot | finite, same length as `x` |
| `d` | `[]T` | y unit per x unit | the slopes, one for each knot; an output list that the function fills | same length as `x` |

- **Result:** `error`: `nil` when it worked. The slopes are in `d`.
- **Errors:**
  - `ErrTooFewPoints` (type `*TooFewPointsError`): A grid has fewer knots than the function needs. Give more knots.
  - `ErrNotIncreasing` (type `*NotIncreasingError`): A knot is not larger than the knot before it. Sort the knots and remove repeated knots.
  - `ErrNotFinite` (type `*NotFiniteError`): A number is NaN (not a number) or infinite. Replace or remove the number at the index that the error shows.
  - `ErrLengthMismatch` (type `*LengthMismatchError`): A list has the wrong length. Give each list the length that the error shows.
  - `ErrOutOfRange` (type `*OutOfRangeError`): A result is too large for the number type. Scale the data, or use double precision.
- **Single precision:** give `float32` slices and the same function computes in single precision.
- **Example:**

```go
x := []float64{0, 1, 2, 3}
y := []float64{0, 1, 4, 9}
d := make([]float64, 4)
err := interp.AkimaSlopes(x, y, d)
fmt.Println(err)
fmt.Printf("%.4f\n", d)
```

```text
<nil>
[0.0000 2.0000 4.0000 6.0000]
```

- **Method:** It uses the Akima (1970) weighted mean of the nearby secants.

### `MakimaSlopes`

- **In plain words:** Makes slopes like Akima, with less overshoot on flat parts. Use it for data with flat parts and bumps.

- **Call:** `func MakimaSlopes[T Float](x, y, d []T) error`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `[]T` | any unit (the x unit) | the knots | at least 2, finite, increasing |
| `y` | `[]T` | any unit (the y unit) | the known values, one for each knot | finite, same length as `x` |
| `d` | `[]T` | y unit per x unit | the slopes, one for each knot; an output list that the function fills | same length as `x` |

- **Result:** `error`: `nil` when it worked. The slopes are in `d`.
- **Errors:**
  - `ErrTooFewPoints` (type `*TooFewPointsError`): A grid has fewer knots than the function needs. Give more knots.
  - `ErrNotIncreasing` (type `*NotIncreasingError`): A knot is not larger than the knot before it. Sort the knots and remove repeated knots.
  - `ErrNotFinite` (type `*NotFiniteError`): A number is NaN (not a number) or infinite. Replace or remove the number at the index that the error shows.
  - `ErrLengthMismatch` (type `*LengthMismatchError`): A list has the wrong length. Give each list the length that the error shows.
  - `ErrOutOfRange` (type `*OutOfRangeError`): A result is too large for the number type. Scale the data, or use double precision.
- **Single precision:** give `float32` slices and the same function computes in single precision.
- **Example:**

```go
x := []float64{0, 1, 2, 3}
y := []float64{0, 1, 4, 9}
d := make([]float64, 4)
err := interp.MakimaSlopes(x, y, d)
fmt.Println(err)
fmt.Printf("%.4f\n", d)
```

```text
<nil>
[0.0000 1.5000 3.6667 5.7500]
```

- **Method:** It uses the modified Akima weights.

### `CubicSplineSlopes`

- **In plain words:** Makes the slopes of the smoothest curve through your points (a cubic spline: the curve bends without a jump in its slope or its bend). Use it for smooth data without noise.

- **Call:** `func CubicSplineSlopes[T Float](x, y []T, end EndCondition[T], work, d []T) error`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `[]T` | any unit (the x unit) | the knots | at least 2, finite, increasing |
| `y` | `[]T` | any unit (the y unit) | the known values, one for each knot | finite, same length as `x` |
| `end` | `EndCondition[T]` | none | how the curve ends | Go: `NotAKnot`, `Natural`, `Clamped(left, right)` or `SecondDerivative(left, right)`. Perl: a hash with `kind` (0 not-a-knot, 1 natural, 2 clamped, 3 second derivative), `left` and `right`. End values are finite. |
| `work` | `[]T` | none | a buffer for temporary numbers | at least as long as `x` |
| `d` | `[]T` | y unit per x unit | the slopes, one for each knot; an output list that the function fills | same length as `x` |

- **Result:** `error`: `nil` when it worked. The slopes are in `d`.
- **Errors:**
  - `ErrTooFewPoints` (type `*TooFewPointsError`): A grid has fewer knots than the function needs. Give more knots.
  - `ErrNotIncreasing` (type `*NotIncreasingError`): A knot is not larger than the knot before it. Sort the knots and remove repeated knots.
  - `ErrNotFinite` (type `*NotFiniteError`): A number is NaN (not a number) or infinite. Replace or remove the number at the index that the error shows.
  - `ErrLengthMismatch` (type `*LengthMismatchError`): A list has the wrong length. Give each list the length that the error shows.
  - `ErrBufferTooShort` (type `*BufferTooShortError`): A buffer is shorter than the function needs. Make the buffer as long as the error shows.
  - `ErrOutOfRange` (type `*OutOfRangeError`): A result is too large for the number type. Scale the data, or use double precision.
  - `ErrInvalidInput` (type `*InvalidInputError`): An end value of `end` is NaN or infinite. Give finite end values.
- **Single precision:** give `float32` slices and the same function computes in single precision.
- **Example:**

```go
x := []float64{0, 1, 2, 3}
y := []float64{0, 1, 4, 9}
d := make([]float64, 4)
work := make([]float64, 4)
err := interp.CubicSplineSlopes(x, y, interp.Natural[float64](), work, d)
fmt.Println(err)
fmt.Printf("%.4f\n", d)
```

```text
<nil>
[0.6000 1.8000 4.2000 5.4000]
```

- **Method:** It solves a tridiagonal system of equations for the slopes (the Thomas method).

### `PeriodicSplineSlopes`

- **In plain words:** Makes the slopes for data that repeat, such as the hour of the day or an angle. The curve joins smoothly where the data wrap around.

- **Call:** `func PeriodicSplineSlopes[T Float](x, y, work, d []T) error`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `[]T` | any unit (the x unit) | the knots; the period is the last knot minus the first | at least 3, finite, increasing |
| `y` | `[]T` | any unit (the y unit) | the known values; the first and the last value must be equal | finite, same length as `x` |
| `work` | `[]T` | none | a buffer for temporary numbers | at least 2 times the length of `x` |
| `d` | `[]T` | y unit per x unit | the slopes, one for each knot; an output list that the function fills | same length as `x` |

- **Result:** `error`: `nil` when it worked. The slopes are in `d`.
- **Errors:**
  - `ErrTooFewPoints` (type `*TooFewPointsError`): A grid has fewer knots than the function needs. Give more knots.
  - `ErrNotIncreasing` (type `*NotIncreasingError`): A knot is not larger than the knot before it. Sort the knots and remove repeated knots.
  - `ErrNotFinite` (type `*NotFiniteError`): A number is NaN (not a number) or infinite. Replace or remove the number at the index that the error shows.
  - `ErrLengthMismatch` (type `*LengthMismatchError`): A list has the wrong length. Give each list the length that the error shows.
  - `ErrBufferTooShort` (type `*BufferTooShortError`): A buffer is shorter than the function needs. Make the buffer as long as the error shows.
  - `ErrOutOfRange` (type `*OutOfRangeError`): A result is too large for the number type. Scale the data, or use double precision.
  - `ErrInvalidInput` (type `*InvalidInputError`): The first and the last value of `y` differ. Make the last value equal to the first value.
- **Single precision:** give `float32` slices and the same function computes in single precision.
- **Example:**

```go
x := []float64{0, 1, 2, 3}
y := []float64{0, 1, 0, 0}
work := make([]float64, 8)
d := make([]float64, 4)
err := interp.PeriodicSplineSlopes(x, y, work, d)
fmt.Println(err)
fmt.Printf("%.4f\n", d)
```

```text
<nil>
[1.0000 0.0000 -1.0000 1.0000]
```

- **Method:** It solves a cyclic tridiagonal system of equations for the slopes.

### `Bilinear`

- **In plain words:** Tells you the height of a surface at one point when you know the heights on a grid. It is simple and fast, and the surface has creases.

- **Call:** `func Bilinear[T Float](x, y, z []T, p [2]T, extrapolate Extrapolate) ([3]T, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `[]T` | any unit | the knots in the first direction | at least 2, finite, increasing |
| `y` | `[]T` | any unit | the knots in the second direction | at least 2, finite, increasing |
| `z` | `[]T` | any unit | the values, row by row: entry `i*ny + j` is the value at x number i and y number j | `nx*ny` finite numbers |
| `p` | `[2]T` | grid units | the point: x, then y | finite |
| `extrapolate` | `Extrapolate` | none | what to do for a point outside the knots | the error rule or the end piece rule |

- **Result:** `[3]T` and `error`. The array holds the value, the slope in x and the slope in y.
- **Errors:**
  - `ErrTooFewPoints` (type `*TooFewPointsError`): A grid has fewer knots than the function needs. Give more knots.
  - `ErrNotIncreasing` (type `*NotIncreasingError`): A knot is not larger than the knot before it. Sort the knots and remove repeated knots.
  - `ErrNotFinite` (type `*NotFiniteError`): A number is NaN (not a number) or infinite. Replace or remove the number at the index that the error shows.
  - `ErrLengthMismatch` (type `*LengthMismatchError`): A list has the wrong length. Give each list the length that the error shows.
  - `ErrOutsideGrid` (type `*OutsideGridError`): The point is outside the knots and the rule is the error rule. Move the point inside the knots, or use the end piece rule.
  - `ErrOutOfRange` (type `*OutOfRangeError`): A result is too large for the number type. Scale the data, or use double precision.
  - `ErrInvalidInput` (type `*InvalidInputError`): The point `p` is NaN or infinite. Give a finite point.
- **Single precision:** give `float32` slices and the same function computes in single precision.
- **Example:**

```go
x := []float64{0, 1}
y := []float64{0, 1}
z := []float64{0, 1, 1, 2}
v, err := interp.Bilinear(x, y, z, [2]float64{0.5, 0.5}, interp.ExtrapolateError)
fmt.Println(err)
fmt.Printf("%.4f\n", v)
```

```text
<nil>
[1.0000 1.0000 1.0000]
```

- **Method:** It does linear interpolation in one direction, then in the other.

### `BicubicSlopes`

- **In plain words:** Makes the slopes that `bicubic` needs. Call it once for each grid.

- **Call:** `func BicubicSlopes[T Float](x, y, z, work, slopes []T) error`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `[]T` | any unit | the knots in the first direction | at least 2, finite, increasing |
| `y` | `[]T` | any unit | the knots in the second direction | at least 2, finite, increasing |
| `z` | `[]T` | any unit | the values, row by row: entry `i*ny + j` is the value at x number i and y number j | `nx*ny` finite numbers |
| `work` | `[]T` | none | a buffer for temporary numbers | at least 3 times the larger of `len(x)` and `len(y)` |
| `slopes` | `[]T` | z unit per grid unit | an output list that the function fills: all slopes in x, then all slopes in y, then all cross slopes | exactly 3*`nx`*`ny` numbers |

- **Result:** `error`: `nil` when it worked. The slopes are in `slopes`.
- **Errors:**
  - `ErrTooFewPoints` (type `*TooFewPointsError`): A grid has fewer knots than the function needs. Give more knots.
  - `ErrNotIncreasing` (type `*NotIncreasingError`): A knot is not larger than the knot before it. Sort the knots and remove repeated knots.
  - `ErrNotFinite` (type `*NotFiniteError`): A number is NaN (not a number) or infinite. Replace or remove the number at the index that the error shows.
  - `ErrLengthMismatch` (type `*LengthMismatchError`): A list has the wrong length. Give each list the length that the error shows.
  - `ErrBufferTooShort` (type `*BufferTooShortError`): A buffer is shorter than the function needs. Make the buffer as long as the error shows.
  - `ErrOutOfRange` (type `*OutOfRangeError`): A result is too large for the number type. Scale the data, or use double precision.
- **Single precision:** give `float32` slices and the same function computes in single precision.
- **Example:**

```go
x := []float64{0, 1, 2}
y := []float64{0, 1, 2}
z := []float64{0, 0, 0, 0, 1, 2, 0, 2, 4}
work := make([]float64, 9)
slopes := make([]float64, 27)
err := interp.BicubicSlopes(x, y, z, work, slopes)
fmt.Println(err)
fmt.Printf("%.4f\n", slopes[:9])
```

```text
<nil>
[0.0000 1.0000 2.0000 0.0000 1.0000 2.0000 0.0000 1.0000 2.0000]
```

- **Method:** It fits a not-a-knot cubic spline along each row and each column.

### `Bicubic`

- **In plain words:** Tells you the height of a smooth surface at one point when you know the heights on a grid. Use it when a surface with creases is not good enough.

- **Call:** `func Bicubic[T Float](x, y, z, slopes []T, p [2]T, extrapolate Extrapolate) ([3]T, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `[]T` | any unit | the knots in the first direction | at least 2, finite, increasing |
| `y` | `[]T` | any unit | the knots in the second direction | at least 2, finite, increasing |
| `z` | `[]T` | any unit | the values, row by row: entry `i*ny + j` is the value at x number i and y number j | `nx*ny` finite numbers |
| `slopes` | `[]T` | z unit per grid unit | the numbers that `bicubic_slopes` made for the same grid | 3*`nx`*`ny` numbers |
| `p` | `[2]T` | grid units | the point: x, then y | finite |
| `extrapolate` | `Extrapolate` | none | what to do for a point outside the knots | the error rule or the end piece rule |

- **Result:** `[3]T` and `error`. The array holds the value, the slope in x and the slope in y.
- **Errors:**
  - `ErrTooFewPoints` (type `*TooFewPointsError`): A grid has fewer knots than the function needs. Give more knots.
  - `ErrNotIncreasing` (type `*NotIncreasingError`): A knot is not larger than the knot before it. Sort the knots and remove repeated knots.
  - `ErrNotFinite` (type `*NotFiniteError`): A number is NaN (not a number) or infinite. Replace or remove the number at the index that the error shows.
  - `ErrLengthMismatch` (type `*LengthMismatchError`): A list has the wrong length. Give each list the length that the error shows.
  - `ErrOutsideGrid` (type `*OutsideGridError`): The point is outside the knots and the rule is the error rule. Move the point inside the knots, or use the end piece rule.
  - `ErrOutOfRange` (type `*OutOfRangeError`): A result is too large for the number type. Scale the data, or use double precision.
  - `ErrInvalidInput` (type `*InvalidInputError`): The point `p` is NaN or infinite. Give a finite point.
- **Single precision:** give `float32` slices and the same function computes in single precision.
- **Example:**

```go
x := []float64{0, 1, 2}
y := []float64{0, 1, 2}
z := []float64{0, 0, 0, 0, 1, 2, 0, 2, 4}
work := make([]float64, 9)
slopes := make([]float64, 27)
_ = interp.BicubicSlopes(x, y, z, work, slopes)
v, err := interp.Bicubic(x, y, z, slopes, [2]float64{0.5, 1.5}, interp.ExtrapolateError)
fmt.Println(err)
fmt.Printf("%.4f\n", v)
```

```text
<nil>
[0.7500 1.5000 0.5000]
```

- **Method:** It evaluates a cubic patch (a small surface piece) built from the values and the slopes at the four corners of the cell.

## Errors

Each error is a pointer type, and each type has a sentinel (a fixed error value).
`errors.Is` tests the sentinel. `errors.As` gives the fields.

| Sentinel | Type | Fields |
|---|---|---|
| `ErrTooFewPoints` | `*TooFewPointsError` | `Name`, `Count`, `Needed` |
| `ErrNotIncreasing` | `*NotIncreasingError` | `Name`, `Index` |
| `ErrNotFinite` | `*NotFiniteError` | `Name`, `Index` |
| `ErrLengthMismatch` | `*LengthMismatchError` | `Name`, `Expected`, `Got` |
| `ErrBufferTooShort` | `*BufferTooShortError` | `Name`, `Needed`, `Got` |
| `ErrInvalidInput` | `*InvalidInputError` | `Name`, `Reason` |
| `ErrOutsideGrid` | `*OutsideGridError` | none |
| `ErrOutOfRange` | `*OutOfRangeError` | `Name` |

Example:

```go
err := interp.CheckGrid("x", []float64{0, 1, 1}, 2)
var bad *interp.NotIncreasingError
if errors.Is(err, interp.ErrNotIncreasing) && errors.As(err, &bad) {
	fmt.Printf("name %s, index %d\n", bad.Name, bad.Index)
}
```

```text
name x, index 2
```

## Number types

- `T` is `float64` or `float32`: the type of your slices. `float64` has about 16 digits. `float32` has about 7 digits.
- Use `float64` unless your data are `float32`. Do not mix the two types in one call.
- `Extrapolate` is `ExtrapolateError` (give an error for a point outside the knots) or `ExtrapolateEndPiece` (continue the end piece).
- `EndCondition[T]` is made by `NotAKnot`, `Natural`, `Clamped` or `SecondDerivative`.

## Accuracy

The tests compare each result with a trusted answer. The trusted answers come from exact fractions and from a second calculation with 60 digits.
The comparison covers 5,872 test rows. About 940 of them must give an error.
The largest error that was measured is 0.1254 (double precision) and 0.1215 (single precision) of the allowed error. A value of 1 or less passes.
These numbers hold for the Rust code. The allowed error is set for each test row: it is not one limit for all inputs.
A Go result can differ from the Rust result in the last bits. The tests hold every Go result within the allowed error of each test row.

## Release notes

- Release 0.1.2 is on the Go module proxy: `go get ricemath.com/interp@v0.1.2` works. To build from a checkout of the repository instead: see Install.
- Release 0.1.2 of the Rust crate is the version of the Go code: the library has the same functions.
The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-interp/blob/main/CHANGELOG.md).

## Help

Ask a question or report a fault on the [issues page](https://github.com/ricemath/ricemath-interp/issues).

## Technical notes

- The module is a port of the Rust code. It uses the Go standard library only: no `require`, no `go.sum`.
- The batch forms of the Rust crate are not ported. Loop over the scalar functions.
- Go computes `float32` transcendental functions in `float64`, so Go results are not bit-identical to Rust results.
- A product that feeds a sum is written `T(x*y) + z`: no architecture fuses it into a fused multiply-add.
- A release is the git tag `go/vX.Y.Z`. Version v0 makes no stability promise. See [go/CHANGELOG.md](https://github.com/ricemath/ricemath-interp/blob/main/go/CHANGELOG.md).
- The tests replay the fixture files and port the Rust tests. The gate runs gofumpt, goimports, `go vet`, staticcheck, golangci-lint and `go test -race`, and builds for six targets.
- The optional package `ricemath.com/interp/cgo` calls the Rust C library. It needs cgo and `cargo build --release -p ricemath-interp-capi`. See [docs/go.md](https://github.com/ricemath/ricemath-interp/blob/main/docs/go.md).
- API reference: https://pkg.go.dev/ricemath.com/interp

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-interp/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-interp/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
