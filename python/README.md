# pyrmathinterp

**Languages:** [Rust](https://github.com/ricemath/ricemath-interp/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-interp/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-interp/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-interp/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-interp/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-interp/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-interp/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-interp/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-interp/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-interp/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-interp/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-interp/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-interp/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-interp/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-interp/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-interp/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-interp/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-interp/blob/main/docs/pages/under-construction.md#vb)

Sometimes you know a value at only a few places. For example, you measure the temperature at 8:00, 12:00 and 16:00. You want the temperature at 10:30. `pyrmathinterp` works out that missing value. This is called interpolation. It also tells you how fast the value changes, and the total amount that builds up over a range.
It is for scientists and engineers who write Python and need results that are the same on every platform.
It does linear and cubic splines, monotone PCHIP, Akima, makima, bilinear and bicubic grids.
It works in `f64` (double precision, about 16 digits) and in `f32` (single precision, about 7 digits).
It checks your numbers and raises an error, not a wrong answer, when they are bad.
A compiled Rust core does the calculation, so the results have the same bits as the Rust crate. You need no knowledge of Rust.

## Install

```sh
pip install pyrmathinterp
```

- The package supports CPython 3.11 and later versions.
- One abi3 wheel (a compiled file for one platform) works for all these Python versions.
- Wheels exist for Linux x86_64 and aarch64 (manylinux and musllinux), macOS x86_64 and arm64, and Windows amd64.
- A wheel has no runtime dependency. It needs no build step and no environment variable.

| Platform | Package | State |
| --- | --- | --- |
| Linux, macOS and Windows (CPython 3.11 and later) | abi3 wheel | On PyPI |
| Other platforms with Rust (for example FreeBSD, riscv64 or ppc64le) | Source package | Not on PyPI yet |
| Free-threaded Python 3.14t on Linux, macOS and Windows | Wheel for 3.14t | Built by the workflow, not on PyPI yet |

Import the package like this:

```python
import pyrmathinterp as rm
```

More help: the [install guide](https://github.com/ricemath/ricemath-interp/blob/main/docs/python-install.md), the [wheel notes](https://github.com/ricemath/ricemath-interp/blob/main/docs/python-wheels.md) and the [notes for Python users](https://github.com/ricemath/ricemath-interp/blob/main/docs/python-notes.md). The [Python documentation](https://github.com/ricemath/ricemath-interp/blob/main/docs/python.md) holds the details of how the package works.

## Quick start

This program gets a value, a slope and an integral from four known points.

```python
import pyrmathinterp as rm

x = [0.0, 1.0, 2.0, 4.0]
y = [1.0, 3.0, 2.0, 5.0]
d = rm.cubic_spline_slopes(x, y, (rm.EndKind.NOT_A_KNOT, 0.0, 0.0))
value, slope, bend = rm.cubic_eval(x, y, d, 3.0)
print(f"value {value:.6g}, slope {slope:.6g}, second derivative {bend:.6g}")
print(f"integral on [0, 4]: {rm.cubic_integral(x, y, d, 0.0, 4.0):.6g}")
```

Output:

```text
value 1.5, slope 0.916667, second derivative 4
integral on [0, 4]: 9.33333
```

This program asks for a point outside the knots. The call raises an error.

```python
import pyrmathinterp as rm

x = [0.0, 1.0, 2.0, 4.0]
y = [1.0, 3.0, 2.0, 5.0]
try:
    rm.linear_eval(x, y, 5.0)
except rm.OutsideGridError as error:
    print("error:", error.kind_name)
```

Output:

```text
error: outside_grid
```

## Functions

Each name has a double precision form. It also has a single precision form with the suffix `_f32`, for example `pchip_slopes_f32`. The `_f32` form takes the same arguments and gives the same kind of result.

Words to know: a **knot** is a place where the value is known. A **grid** is the list of all knots. A **slope** (derivative) is how fast the value changes. A **second derivative** is how fast the slope changes. An **integral** is the area under the curve.

| Function | What it does |
| --- | --- |
| [`check_grid`](#check_grid) | Tells you if a list of knots is good to use. |
| [`check_values`](#check_values) | Tells you if a list of values is good to use with a list of knots. |
| [`find_interval`](#find_interval) | Tells you which piece of the knot list holds your point. |
| [`linear_eval`](#linear_eval) | Gives you the value and the steepness of the line at one point, in one call. |
| [`linear_integral`](#linear_integral) | Tells you the area under the line between two points. |
| [`cubic_eval`](#cubic_eval) | Gives you the value, the slope and the bend of the curve at one point, in one call. |
| [`cubic_integral`](#cubic_integral) | Tells you the area under the curve between two points. |
| [`cubic_spline_slopes`](#cubic_spline_slopes) | Makes the slopes of the smoothest curve through your points (a cubic spline: the curve bends without a jump in its slope or its bend). |
| [`periodic_spline_slopes`](#periodic_spline_slopes) | Makes the slopes for data that repeat, such as the hour of the day or an angle. |
| [`pchip_slopes`](#pchip_slopes) | Makes slopes that never let the curve overshoot your data. |
| [`akima_slopes`](#akima_slopes) | Makes slopes that follow local changes of the data and are not pulled by a far point. |
| [`makima_slopes`](#makima_slopes) | Makes slopes like Akima, with less overshoot on flat parts. |
| [`linear_values_sorted`](#linear_values_sorted) | Gives you the values of a `Linear` curve at many points that are already in order. |
| [`cubic_values_sorted`](#cubic_values_sorted) | Gives you the values of a `PiecewiseCubic` curve at many points that are already in order. |
| [`bilinear`](#bilinear) | Tells you the height of a surface at one point when you know the heights on a grid. |
| [`bicubic_slopes`](#bicubic_slopes) | Makes the slopes that `bicubic` needs. |
| [`bicubic`](#bicubic) | Tells you the height of a smooth surface at one point when you know the heights on a grid. |

Python has no `Linear` or `PiecewiseCubic` object. The functions `linear_eval`, `linear_integral`, `cubic_eval` and `cubic_integral` take the arrays in each call.

The next line lists the functions of the Rust crate that have no Python name of their own. `cubic_eval` and `cubic_integral` do the work of `PiecewiseCubic::eval` and `PiecewiseCubic::integral`, and the value, derivative and second derivative are parts of the result of `linear_eval` and `cubic_eval`.

Not in this language: Linear::new, PiecewiseCubic::eval, PiecewiseCubic::integral, Linear::value, Linear::derivative, PiecewiseCubic::new, PiecewiseCubic::value, PiecewiseCubic::derivative, PiecewiseCubic::second_derivative

These types control the calls and hold the results:

- `Gradient`: a frozen dataclass with the fields `value`, `dx` and `dy`. `bilinear` and `bicubic` return it.
- `EndKind`: how a spline ends. The values are `NOT_A_KNOT`, `NATURAL` (no bend at the ends), `CLAMPED` (you give the end slopes) and `SECOND_DERIVATIVE` (you give the end bends).
- `Extrapolate`: what to do for a point outside the knots. `ERROR` (the default) raises `OutsideGridError`. `END_PIECE` continues the end piece of the curve. Use `END_PIECE` with care.

### `check_grid`

- **In plain words:** Tells you if a list of knots is good to use. Use it when the list comes from a file or a user.

- **Call:** `check_grid(x: Sequence[float], min_points: int) -> None`
- **Single precision:** `check_grid_f32` takes the same arguments.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | `Sequence[float]` | any unit | the knots (places where the values are known) | at least 2 numbers; finite; increasing |
| `min_points` | `int` | count | the fewest knots that you accept | 0 or more |

**Result:** `None`. The call returns nothing when the knots are good.

**Errors:**

| Exception | Built-in base class | Cause | What to correct |
| --- | --- | --- | --- |
| `TooFewPointsError` | `ValueError` | `x` has fewer than 2 numbers | Give at least 2 knots. |
| `NotIncreasingError` | `ValueError` | a knot is not larger than the knot before it | Sort the knots and remove repeats. |
| `NotFiniteError` | `ValueError` | a number is `nan` or infinite | Remove or replace that number. |

**Example:**

```python
import pyrmathinterp as rm

x = [0.0, 1.0, 2.0, 4.0]
y = [1.0, 3.0, 2.0, 5.0]
print(rm.check_grid(x, 2))
```

Output:

```text
None
```

**Method:** It counts the knots, then looks at each knot once.

### `check_values`

- **In plain words:** Tells you if a list of values is good to use with a list of knots. Use it before you give the values to a function.

- **Call:** `check_values(v: Sequence[float]) -> None`
- **Single precision:** `check_values_f32` takes the same arguments.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `v` | `Sequence[float]` | any unit | the values to check | none |

**Result:** `None`. The call returns nothing when the values are good.

**Errors:**

| Exception | Built-in base class | Cause | What to correct |
| --- | --- | --- | --- |
| `NotFiniteError` | `ValueError` | a number is `nan` or infinite | Remove or replace that number. |

**Example:**

```python
import pyrmathinterp as rm

x = [0.0, 1.0, 2.0, 4.0]
y = [1.0, 3.0, 2.0, 5.0]
print(rm.check_values(y))
```

Output:

```text
None
```

**Method:** It compares the length, then looks at each value once.

### `find_interval`

- **In plain words:** Tells you which piece of the knot list holds your point. Use it when you write your own code to pick a piece.

- **Call:** `find_interval(x: Sequence[float], t: float) -> int`
- **Single precision:** `find_interval_f32` takes the same arguments.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | `Sequence[float]` | any unit | the knots (places where the values are known) | at least 2 numbers; finite; increasing |
| `t` | `float` | unit of `x` | the point | finite |

**Result:** `int`, a piece index from 0 to `len(x) - 2`. A point outside the knots gives the first or the last piece.

**Errors:**

This function raises no error for numbers. A point outside the knots, or a point that is not a number, still gives a piece index, so do not use the answer as proof that the point is inside.

**Example:**

```python
import pyrmathinterp as rm

x = [0.0, 1.0, 2.0, 4.0]
y = [1.0, 3.0, 2.0, 5.0]
print(rm.find_interval(x, 3.0))
```

Output:

```text
2
```

**Method:** It does a binary search (it halves the search range again and again).

### `linear_eval`

- **In plain words:** Gives you the value and the steepness of the line at one point, in one call.

- **Call:** `linear_eval(x: Sequence[float], y: Sequence[float], t: float, extrapolate: Extrapolate = ...) -> tuple[float, ...]`
- **Single precision:** `linear_eval_f32` takes the same arguments.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | `Sequence[float]` | any unit | the knots (places where the values are known) | at least 2 numbers; finite; increasing |
| `y` | `Sequence[float]` | any unit | the known values, one for each knot | same length as `x`; finite |
| `t` | `float` | unit of `x` | the point | finite |
| `extrapolate` | `Extrapolate` | none | what to do for a point outside the knots | `ERROR` (default) or `END_PIECE` |

**Result:** `tuple[float, ...]` with 2 numbers: the value (unit of `y`), then the slope (unit of `y` / unit of `x`).

**Errors:**

| Exception | Built-in base class | Cause | What to correct |
| --- | --- | --- | --- |
| `LengthMismatchError` | `ValueError` | two sequences have different lengths | Give one value for each knot. |
| `TooFewPointsError` | `ValueError` | `x` has fewer than 2 numbers | Give at least 2 knots. |
| `NotIncreasingError` | `ValueError` | a knot is not larger than the knot before it | Sort the knots and remove repeats. |
| `NotFiniteError` | `ValueError` | a number is `nan` or infinite | Remove or replace that number. |
| `InvalidInputError` | `ValueError` | a point is `nan` or infinite | Give a finite number. |
| `OutsideGridError` | `ValueError` | the point is outside the knots and `extrapolate` is `ERROR` | Use a point inside the knots, or pass `Extrapolate.END_PIECE`. |
| `OutOfRangeError` | `ArithmeticError` | the result is too large for the number type | Use smaller values, or use the `f64` function. |

**Example:**

```python
import pyrmathinterp as rm

x = [0.0, 1.0, 2.0, 4.0]
y = [1.0, 3.0, 2.0, 5.0]
print(rm.linear_eval(x, y, 3.0))
```

Output:

```text
(3.5, 1.5)
```

**Method:** It finds the piece, then uses the line of that piece.

### `linear_integral`

- **In plain words:** Tells you the area under the line between two points. Use it for a total, such as the distance when you know the speed.

- **Call:** `linear_integral(x: Sequence[float], y: Sequence[float], a: float, b: float, extrapolate: Extrapolate = ...) -> float`
- **Single precision:** `linear_integral_f32` takes the same arguments.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | `Sequence[float]` | any unit | the knots (places where the values are known) | at least 2 numbers; finite; increasing |
| `y` | `Sequence[float]` | any unit | the known values, one for each knot | same length as `x`; finite |
| `a` | `float` | unit of `x` | the start point | finite |
| `b` | `float` | unit of `x` | the end point; if it is smaller than `a`, the sign changes | finite |
| `extrapolate` | `Extrapolate` | none | what to do for a point outside the knots | `ERROR` (default) or `END_PIECE` |

**Result:** `float`: the area, in the unit of `y` times the unit of `x`.

**Errors:**

| Exception | Built-in base class | Cause | What to correct |
| --- | --- | --- | --- |
| `LengthMismatchError` | `ValueError` | two sequences have different lengths | Give one value for each knot. |
| `TooFewPointsError` | `ValueError` | `x` has fewer than 2 numbers | Give at least 2 knots. |
| `NotIncreasingError` | `ValueError` | a knot is not larger than the knot before it | Sort the knots and remove repeats. |
| `NotFiniteError` | `ValueError` | a number is `nan` or infinite | Remove or replace that number. |
| `InvalidInputError` | `ValueError` | a point is `nan` or infinite | Give a finite number. |
| `OutsideGridError` | `ValueError` | the point is outside the knots and `extrapolate` is `ERROR` | Use a point inside the knots, or pass `Extrapolate.END_PIECE`. |
| `OutOfRangeError` | `ArithmeticError` | the result is too large for the number type | Use smaller values, or use the `f64` function. |

**Example:**

```python
import pyrmathinterp as rm

x = [0.0, 1.0, 2.0, 4.0]
y = [1.0, 3.0, 2.0, 5.0]
print(rm.linear_integral(x, y, 0.0, 4.0))
```

Output:

```text
11.5
```

**Method:** It adds the exact area of each piece (a trapezoid) between the two points.

### `cubic_eval`

- **In plain words:** Gives you the value, the slope and the bend of the curve at one point, in one call.

- **Call:** `cubic_eval(x: Sequence[float], y: Sequence[float], d: Sequence[float], t: float, extrapolate: Extrapolate = ...) -> tuple[float, ...]`
- **Single precision:** `cubic_eval_f32` takes the same arguments.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | `Sequence[float]` | any unit | the knots (places where the values are known) | at least 2 numbers; finite; increasing |
| `y` | `Sequence[float]` | any unit | the known values, one for each knot | same length as `x`; finite |
| `d` | `Sequence[float]` | unit of `y` / unit of `x` | the slopes, one for each knot, from a `..._slopes` function | same length as `x` |
| `t` | `float` | unit of `x` | the point | finite |
| `extrapolate` | `Extrapolate` | none | what to do for a point outside the knots | `ERROR` (default) or `END_PIECE` |

**Result:** `tuple[float, ...]` with 3 numbers: the value (unit of `y`), the slope and the second derivative (the bend).

**Errors:**

| Exception | Built-in base class | Cause | What to correct |
| --- | --- | --- | --- |
| `LengthMismatchError` | `ValueError` | two sequences have different lengths | Give one value for each knot. |
| `TooFewPointsError` | `ValueError` | `x` has fewer than 2 numbers | Give at least 2 knots. |
| `NotIncreasingError` | `ValueError` | a knot is not larger than the knot before it | Sort the knots and remove repeats. |
| `NotFiniteError` | `ValueError` | a number is `nan` or infinite | Remove or replace that number. |
| `InvalidInputError` | `ValueError` | a point is `nan` or infinite | Give a finite number. |
| `OutsideGridError` | `ValueError` | the point is outside the knots and `extrapolate` is `ERROR` | Use a point inside the knots, or pass `Extrapolate.END_PIECE`. |
| `OutOfRangeError` | `ArithmeticError` | the result is too large for the number type | Use smaller values, or use the `f64` function. |

**Example:**

```python
import pyrmathinterp as rm

x = [0.0, 1.0, 2.0, 4.0]
y = [1.0, 3.0, 2.0, 5.0]
d = rm.pchip_slopes(x, y)
print(rm.cubic_eval(x, y, d, 3.0))
```

Output:

```text
(2.7083333333333335, 1.4583333333333335, 1.5833333333333333)
```

**Method:** It finds the piece and evaluates its cubic and the derivatives of the cubic.

### `cubic_integral`

- **In plain words:** Tells you the area under the curve between two points.

- **Call:** `cubic_integral(x: Sequence[float], y: Sequence[float], d: Sequence[float], a: float, b: float, extrapolate: Extrapolate = ...) -> float`
- **Single precision:** `cubic_integral_f32` takes the same arguments.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | `Sequence[float]` | any unit | the knots (places where the values are known) | at least 2 numbers; finite; increasing |
| `y` | `Sequence[float]` | any unit | the known values, one for each knot | same length as `x`; finite |
| `d` | `Sequence[float]` | unit of `y` / unit of `x` | the slopes, one for each knot, from a `..._slopes` function | same length as `x` |
| `a` | `float` | unit of `x` | the start point | finite |
| `b` | `float` | unit of `x` | the end point; if it is smaller than `a`, the sign changes | finite |
| `extrapolate` | `Extrapolate` | none | what to do for a point outside the knots | `ERROR` (default) or `END_PIECE` |

**Result:** `float`: the area, in the unit of `y` times the unit of `x`.

**Errors:**

| Exception | Built-in base class | Cause | What to correct |
| --- | --- | --- | --- |
| `LengthMismatchError` | `ValueError` | two sequences have different lengths | Give one value for each knot. |
| `TooFewPointsError` | `ValueError` | `x` has fewer than 2 numbers | Give at least 2 knots. |
| `NotIncreasingError` | `ValueError` | a knot is not larger than the knot before it | Sort the knots and remove repeats. |
| `NotFiniteError` | `ValueError` | a number is `nan` or infinite | Remove or replace that number. |
| `InvalidInputError` | `ValueError` | a point is `nan` or infinite | Give a finite number. |
| `OutsideGridError` | `ValueError` | the point is outside the knots and `extrapolate` is `ERROR` | Use a point inside the knots, or pass `Extrapolate.END_PIECE`. |
| `OutOfRangeError` | `ArithmeticError` | the result is too large for the number type | Use smaller values, or use the `f64` function. |

**Example:**

```python
import pyrmathinterp as rm

x = [0.0, 1.0, 2.0, 4.0]
y = [1.0, 3.0, 2.0, 5.0]
d = rm.pchip_slopes(x, y)
print(rm.cubic_integral(x, y, d, 0.0, 4.0))
```

Output:

```text
10.73611111111111
```

**Method:** It adds the exact integral of the cubic of each piece between the two points.

### `cubic_spline_slopes`

- **In plain words:** Makes the slopes of the smoothest curve through your points (a cubic spline: the curve bends without a jump in its slope or its bend). Use it for smooth data without noise.

- **Call:** `cubic_spline_slopes(x: Sequence[float], y: Sequence[float], end: EndKind | int | tuple[int, float, float]) -> list[float]`
- **Single precision:** `cubic_spline_slopes_f32` takes the same arguments.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | `Sequence[float]` | any unit | the knots (places where the values are known) | at least 2 numbers; finite; increasing |
| `y` | `Sequence[float]` | any unit | the known values, one for each knot | same length as `x`; finite |
| `end` | `EndKind, int or tuple` | none | how the spline ends: an `EndKind`, or a tuple `(kind, left, right)` | kind 0 to 3; `left` and `right` finite. `CLAMPED` reads them as end slopes, `SECOND_DERIVATIVE` as end bends |

**Result:** `list[float]`: the slopes, one for each knot (unit of `y` / unit of `x`).

**Errors:**

| Exception | Built-in base class | Cause | What to correct |
| --- | --- | --- | --- |
| `LengthMismatchError` | `ValueError` | two sequences have different lengths | Give one value for each knot. |
| `TooFewPointsError` | `ValueError` | `x` has fewer than 2 numbers | Give at least 2 knots. |
| `NotIncreasingError` | `ValueError` | a knot is not larger than the knot before it | Sort the knots and remove repeats. |
| `NotFiniteError` | `ValueError` | a number is `nan` or infinite | Remove or replace that number. |
| `InvalidInputError` | `ValueError` | the end kind is not 0 to 3, or an end value is `nan` or infinite | Use an `EndKind` and finite end values. |
| `OutOfRangeError` | `ArithmeticError` | the result is too large for the number type | Use smaller values, or use the `f64` function. |

**Example:**

```python
import pyrmathinterp as rm

x = [0.0, 1.0, 2.0, 4.0]
y = [1.0, 3.0, 2.0, 5.0]
end = (rm.EndKind.CLAMPED, 0.0, 0.0)
print(rm.cubic_spline_slopes(x, y, end))
```

Output:

```text
[0.0, 0.8863636363636364, -0.5454545454545454, 0.0]
```

**Method:** It solves a tridiagonal system of equations for the slopes (the Thomas method).

### `periodic_spline_slopes`

- **In plain words:** Makes the slopes for data that repeat, such as the hour of the day or an angle. The curve joins smoothly where the data wrap around.

- **Call:** `periodic_spline_slopes(x: Sequence[float], y: Sequence[float]) -> list[float]`
- **Single precision:** `periodic_spline_slopes_f32` takes the same arguments.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | `Sequence[float]` | any unit | the knots (places where the values are known) | at least 2 numbers; finite; increasing |
| `y` | `Sequence[float]` | any unit | the known values, one for each knot | same length as `x`; finite |

**Result:** `list[float]`: the slopes, one for each knot (unit of `y` / unit of `x`).

**Errors:**

| Exception | Built-in base class | Cause | What to correct |
| --- | --- | --- | --- |
| `LengthMismatchError` | `ValueError` | two sequences have different lengths | Give one value for each knot. |
| `TooFewPointsError` | `ValueError` | `x` has fewer than 2 numbers | Give at least 2 knots. |
| `NotIncreasingError` | `ValueError` | a knot is not larger than the knot before it | Sort the knots and remove repeats. |
| `NotFiniteError` | `ValueError` | a number is `nan` or infinite | Remove or replace that number. |
| `OutOfRangeError` | `ArithmeticError` | the result is too large for the number type | Use smaller values, or use the `f64` function. |

**Example:**

```python
import pyrmathinterp as rm

x = [0.0, 1.0, 2.0, 3.0]
y = [0.0, 1.0, 0.0, 0.0]
print(rm.periodic_spline_slopes(x, y))
```

Output:

```text
[0.9999999999999998, 2.7755575615628914e-17, -1.0, 0.9999999999999998]
```

**Method:** It solves a cyclic tridiagonal system of equations for the slopes.

### `pchip_slopes`

- **In plain words:** Makes slopes that never let the curve overshoot your data. Use it when the data only go up or only go down, such as a running total.

- **Call:** `pchip_slopes(x: Sequence[float], y: Sequence[float]) -> list[float]`
- **Single precision:** `pchip_slopes_f32` takes the same arguments.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | `Sequence[float]` | any unit | the knots (places where the values are known) | at least 2 numbers; finite; increasing |
| `y` | `Sequence[float]` | any unit | the known values, one for each knot | same length as `x`; finite |

**Result:** `list[float]`: the slopes, one for each knot (unit of `y` / unit of `x`).

**Errors:**

| Exception | Built-in base class | Cause | What to correct |
| --- | --- | --- | --- |
| `LengthMismatchError` | `ValueError` | two sequences have different lengths | Give one value for each knot. |
| `TooFewPointsError` | `ValueError` | `x` has fewer than 2 numbers | Give at least 2 knots. |
| `NotIncreasingError` | `ValueError` | a knot is not larger than the knot before it | Sort the knots and remove repeats. |
| `NotFiniteError` | `ValueError` | a number is `nan` or infinite | Remove or replace that number. |
| `OutOfRangeError` | `ArithmeticError` | the result is too large for the number type | Use smaller values, or use the `f64` function. |

**Example:**

```python
import pyrmathinterp as rm

x = [0.0, 1.0, 2.0, 4.0]
y = [1.0, 3.0, 2.0, 5.0]
print(rm.pchip_slopes(x, y))
```

Output:

```text
[3.5, 0.0, 0.0, 3.1666666666666665]
```

**Method:** It uses a weighted mean of the neighbour secants (the lines between points), and it sets a slope to 0 where the data change direction.

### `akima_slopes`

- **In plain words:** Makes slopes that follow local changes of the data and are not pulled by a far point. Use it for data with a bump.

- **Call:** `akima_slopes(x: Sequence[float], y: Sequence[float]) -> list[float]`
- **Single precision:** `akima_slopes_f32` takes the same arguments.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | `Sequence[float]` | any unit | the knots (places where the values are known) | at least 2 numbers; finite; increasing |
| `y` | `Sequence[float]` | any unit | the known values, one for each knot | same length as `x`; finite |

**Result:** `list[float]`: the slopes, one for each knot (unit of `y` / unit of `x`).

**Errors:**

| Exception | Built-in base class | Cause | What to correct |
| --- | --- | --- | --- |
| `LengthMismatchError` | `ValueError` | two sequences have different lengths | Give one value for each knot. |
| `TooFewPointsError` | `ValueError` | `x` has fewer than 2 numbers | Give at least 2 knots. |
| `NotIncreasingError` | `ValueError` | a knot is not larger than the knot before it | Sort the knots and remove repeats. |
| `NotFiniteError` | `ValueError` | a number is `nan` or infinite | Remove or replace that number. |
| `OutOfRangeError` | `ArithmeticError` | the result is too large for the number type | Use smaller values, or use the `f64` function. |

**Example:**

```python
import pyrmathinterp as rm

x = [0.0, 1.0, 2.0, 4.0]
y = [1.0, 3.0, 2.0, 5.0]
print(rm.akima_slopes(x, y))
```

Output:

```text
[3.5, 0.36363636363636376, 0.36363636363636354, 2.75]
```

**Method:** It uses the Akima (1970) weighted mean of the nearby secants.

### `makima_slopes`

- **In plain words:** Makes slopes like Akima, with less overshoot on flat parts. Use it for data with flat parts and bumps.

- **Call:** `makima_slopes(x: Sequence[float], y: Sequence[float]) -> list[float]`
- **Single precision:** `makima_slopes_f32` takes the same arguments.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | `Sequence[float]` | any unit | the knots (places where the values are known) | at least 2 numbers; finite; increasing |
| `y` | `Sequence[float]` | any unit | the known values, one for each knot | same length as `x`; finite |

**Result:** `list[float]`: the slopes, one for each knot (unit of `y` / unit of `x`).

**Errors:**

| Exception | Built-in base class | Cause | What to correct |
| --- | --- | --- | --- |
| `LengthMismatchError` | `ValueError` | two sequences have different lengths | Give one value for each knot. |
| `TooFewPointsError` | `ValueError` | `x` has fewer than 2 numbers | Give at least 2 knots. |
| `NotIncreasingError` | `ValueError` | a knot is not larger than the knot before it | Sort the knots and remove repeats. |
| `NotFiniteError` | `ValueError` | a number is `nan` or infinite | Remove or replace that number. |
| `OutOfRangeError` | `ArithmeticError` | the result is too large for the number type | Use smaller values, or use the `f64` function. |

**Example:**

```python
import pyrmathinterp as rm

x = [0.0, 1.0, 2.0, 4.0]
y = [1.0, 3.0, 2.0, 5.0]
print(rm.makima_slopes(x, y))
```

Output:

```text
[2.807692307692308, -0.10810810810810834, 0.0, 2.1547619047619047]
```

**Method:** It uses the modified Akima weights.

### `linear_values_sorted`

- **In plain words:** Gives you the values of a `Linear` curve at many points that are already in order.

- **Call:** `linear_values_sorted(x: Sequence[float], y: Sequence[float], t: Sequence[float], extrapolate: Extrapolate = ...) -> list[float]`
- **Single precision:** `linear_values_sorted_f32` takes the same arguments.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | `Sequence[float]` | any unit | the knots (places where the values are known) | at least 2 numbers; finite; increasing |
| `y` | `Sequence[float]` | any unit | the known values, one for each knot | same length as `x`; finite |
| `t` | `Sequence[float]` | unit of `x` | the points, in order from small to large | finite; not decreasing |
| `extrapolate` | `Extrapolate` | none | what to do for a point outside the knots | `ERROR` (default) or `END_PIECE` |

**Result:** `list[float]`: one value for each point of `t` (unit of `y`).

**Errors:**

| Exception | Built-in base class | Cause | What to correct |
| --- | --- | --- | --- |
| `LengthMismatchError` | `ValueError` | two sequences have different lengths | Give one value for each knot. |
| `TooFewPointsError` | `ValueError` | `x` has fewer than 2 numbers | Give at least 2 knots. |
| `NotIncreasingError` | `ValueError` | a knot is not larger than the knot before it | Sort the knots and remove repeats. |
| `NotFiniteError` | `ValueError` | a number is `nan` or infinite | Remove or replace that number. |
| `InvalidInputError` | `ValueError` | the points in `t` are not in order, or one is `nan` or infinite | Sort `t` from small to large and give finite numbers. |
| `OutsideGridError` | `ValueError` | the point is outside the knots and `extrapolate` is `ERROR` | Use a point inside the knots, or pass `Extrapolate.END_PIECE`. |
| `OutOfRangeError` | `ArithmeticError` | the result is too large for the number type | Use smaller values, or use the `f64` function. |

**Example:**

```python
import pyrmathinterp as rm

x = [0.0, 1.0, 2.0, 4.0]
y = [1.0, 3.0, 2.0, 5.0]
print(rm.linear_values_sorted(x, y, [0.5, 1.5, 3.0]))
```

Output:

```text
[2.0, 2.5, 3.5]
```

**Method:** It walks forward along the knots once, so it needs time in proportion to the knots plus the points.

### `cubic_values_sorted`

- **In plain words:** Gives you the values of a `PiecewiseCubic` curve at many points that are already in order.

- **Call:** `cubic_values_sorted(x: Sequence[float], y: Sequence[float], d: Sequence[float], t: Sequence[float], extrapolate: Extrapolate = ...) -> list[float]`
- **Single precision:** `cubic_values_sorted_f32` takes the same arguments.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | `Sequence[float]` | any unit | the knots (places where the values are known) | at least 2 numbers; finite; increasing |
| `y` | `Sequence[float]` | any unit | the known values, one for each knot | same length as `x`; finite |
| `d` | `Sequence[float]` | unit of `y` / unit of `x` | the slopes, one for each knot, from a `..._slopes` function | same length as `x` |
| `t` | `Sequence[float]` | unit of `x` | the points, in order from small to large | finite; not decreasing |
| `extrapolate` | `Extrapolate` | none | what to do for a point outside the knots | `ERROR` (default) or `END_PIECE` |

**Result:** `list[float]`: one value for each point of `t` (unit of `y`).

**Errors:**

| Exception | Built-in base class | Cause | What to correct |
| --- | --- | --- | --- |
| `LengthMismatchError` | `ValueError` | two sequences have different lengths | Give one value for each knot. |
| `TooFewPointsError` | `ValueError` | `x` has fewer than 2 numbers | Give at least 2 knots. |
| `NotIncreasingError` | `ValueError` | a knot is not larger than the knot before it | Sort the knots and remove repeats. |
| `NotFiniteError` | `ValueError` | a number is `nan` or infinite | Remove or replace that number. |
| `InvalidInputError` | `ValueError` | the points in `t` are not in order, or one is `nan` or infinite | Sort `t` from small to large and give finite numbers. |
| `OutsideGridError` | `ValueError` | the point is outside the knots and `extrapolate` is `ERROR` | Use a point inside the knots, or pass `Extrapolate.END_PIECE`. |
| `OutOfRangeError` | `ArithmeticError` | the result is too large for the number type | Use smaller values, or use the `f64` function. |

**Example:**

```python
import pyrmathinterp as rm

x = [0.0, 1.0, 2.0, 4.0]
y = [1.0, 3.0, 2.0, 5.0]
d = rm.pchip_slopes(x, y)
print(rm.cubic_values_sorted(x, y, d, [0.5, 1.5, 3.0]))
```

Output:

```text
[2.4375, 2.5, 2.7083333333333335]
```

**Method:** It walks forward along the knots once, so it needs time in proportion to the knots plus the points.

### `bilinear`

- **In plain words:** Tells you the height of a surface at one point when you know the heights on a grid. It is simple and fast, and the surface has creases.

- **Call:** `bilinear(x: Sequence[float], y: Sequence[float], z: Sequence[float], p: Sequence[float], extrapolate: Extrapolate = ...) -> Gradient`
- **Single precision:** `bilinear_f32` takes the same arguments.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | `Sequence[float]` | any unit | the knots in the first direction | at least 2; finite; increasing |
| `y` | `Sequence[float]` | any unit | the knots in the second direction | at least 2; finite; increasing |
| `z` | `Sequence[float]` | any unit | the values on the grid, row by row: `len(x) * len(y)` numbers, with `y` changing fastest | finite |
| `p` | `Sequence[float]` | unit of `x`, unit of `y` | the point, as `[px, py]` | 2 finite numbers; another length gives a plain `ValueError` |
| `extrapolate` | `Extrapolate` | none | what to do for a point outside the knots | `ERROR` (default) or `END_PIECE` |

**Result:** `Gradient`: a frozen dataclass with `value` (unit of `z`), `dx` (the slope in the `x` direction) and `dy` (the slope in the `y` direction).

**Errors:**

| Exception | Built-in base class | Cause | What to correct |
| --- | --- | --- | --- |
| `LengthMismatchError` | `ValueError` | two sequences have different lengths | Give one value for each knot. |
| `TooFewPointsError` | `ValueError` | `x` has fewer than 2 numbers | Give at least 2 knots. |
| `NotIncreasingError` | `ValueError` | a knot is not larger than the knot before it | Sort the knots and remove repeats. |
| `NotFiniteError` | `ValueError` | a number is `nan` or infinite | Remove or replace that number. |
| `InvalidInputError` | `ValueError` | a point is `nan` or infinite | Give a finite number. |
| `OutsideGridError` | `ValueError` | the point is outside the knots and `extrapolate` is `ERROR` | Use a point inside the knots, or pass `Extrapolate.END_PIECE`. |
| `OutOfRangeError` | `ArithmeticError` | the result is too large for the number type | Use smaller values, or use the `f64` function. |

**Example:**

```python
import pyrmathinterp as rm

gx = [0.0, 1.0, 2.0]
gy = [0.0, 1.0]
gz = [0.0, 1.0, 1.0, 2.0, 2.0, 3.0]
print(rm.bilinear(gx, gy, gz, [0.5, 0.5]))
```

Output:

```text
Gradient(value=1.0, dx=1.0, dy=1.0)
```

**Method:** It does linear interpolation in one direction, then in the other.

### `bicubic_slopes`

- **In plain words:** Makes the slopes that `bicubic` needs. Call it once for each grid.

- **Call:** `bicubic_slopes(x: Sequence[float], y: Sequence[float], z: Sequence[float]) -> list[float]`
- **Single precision:** `bicubic_slopes_f32` takes the same arguments.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | `Sequence[float]` | any unit | the knots in the first direction | at least 2; finite; increasing |
| `y` | `Sequence[float]` | any unit | the knots in the second direction | at least 2; finite; increasing |
| `z` | `Sequence[float]` | any unit | the values on the grid, row by row | `len(x) * len(y)` numbers; finite |

**Result:** `list[float]`: `3 * len(x) * len(y)` numbers. First come the slopes in `x`, then the slopes in `y`, then the cross slopes. Give this list to `bicubic`.

**Errors:**

| Exception | Built-in base class | Cause | What to correct |
| --- | --- | --- | --- |
| `LengthMismatchError` | `ValueError` | two sequences have different lengths | Give one value for each knot. |
| `TooFewPointsError` | `ValueError` | `x` has fewer than 2 numbers | Give at least 2 knots. |
| `NotIncreasingError` | `ValueError` | a knot is not larger than the knot before it | Sort the knots and remove repeats. |
| `NotFiniteError` | `ValueError` | a number is `nan` or infinite | Remove or replace that number. |
| `OutOfRangeError` | `ArithmeticError` | the result is too large for the number type | Use smaller values, or use the `f64` function. |

**Example:**

```python
import pyrmathinterp as rm

gx = [0.0, 1.0, 2.0]
gy = [0.0, 1.0]
gz = [0.0, 1.0, 1.0, 2.0, 2.0, 3.0]
print(rm.bicubic_slopes(gx, gy, gz))
```

Output:

```text
[1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]
```

**Method:** It fits a not-a-knot cubic spline along each row and each column.

### `bicubic`

- **In plain words:** Tells you the height of a smooth surface at one point when you know the heights on a grid. Use it when a surface with creases is not good enough.

- **Call:** `bicubic(x: Sequence[float], y: Sequence[float], z: Sequence[float], slopes: Sequence[float], p: Sequence[float], extrapolate: Extrapolate = ...) -> Gradient`
- **Single precision:** `bicubic_f32` takes the same arguments.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | `Sequence[float]` | any unit | the knots in the first direction | at least 2; finite; increasing |
| `y` | `Sequence[float]` | any unit | the knots in the second direction | at least 2; finite; increasing |
| `z` | `Sequence[float]` | any unit | the values on the grid, row by row | `len(x) * len(y)` numbers; finite |
| `slopes` | `Sequence[float]` | none | the list from `bicubic_slopes` for the same grid | `3 * len(x) * len(y)` numbers |
| `p` | `Sequence[float]` | unit of `x`, unit of `y` | the point, as `[px, py]` | 2 finite numbers; another length gives a plain `ValueError` |
| `extrapolate` | `Extrapolate` | none | what to do for a point outside the knots | `ERROR` (default) or `END_PIECE` |

**Result:** `Gradient`: a frozen dataclass with `value` (unit of `z`), `dx` and `dy` (the slopes in the `x` and `y` directions).

**Errors:**

| Exception | Built-in base class | Cause | What to correct |
| --- | --- | --- | --- |
| `LengthMismatchError` | `ValueError` | two sequences have different lengths | Give one value for each knot. |
| `TooFewPointsError` | `ValueError` | `x` has fewer than 2 numbers | Give at least 2 knots. |
| `NotIncreasingError` | `ValueError` | a knot is not larger than the knot before it | Sort the knots and remove repeats. |
| `NotFiniteError` | `ValueError` | a number is `nan` or infinite | Remove or replace that number. |
| `InvalidInputError` | `ValueError` | a point is `nan` or infinite | Give a finite number. |
| `OutsideGridError` | `ValueError` | the point is outside the knots and `extrapolate` is `ERROR` | Use a point inside the knots, or pass `Extrapolate.END_PIECE`. |
| `OutOfRangeError` | `ArithmeticError` | the result is too large for the number type | Use smaller values, or use the `f64` function. |

**Example:**

```python
import pyrmathinterp as rm

gx = [0.0, 1.0, 2.0]
gy = [0.0, 1.0]
gz = [0.0, 1.0, 1.0, 2.0, 2.0, 3.0]
s = rm.bicubic_slopes(gx, gy, gz)
print(rm.bicubic(gx, gy, gz, s, [0.5, 0.5]))
```

Output:

```text
Gradient(value=1.0, dx=1.0, dy=1.0)
```

**Method:** It evaluates a cubic patch (a small surface piece) built from the values and the slopes at the four corners of the cell.

## Rational interpolation without poles

**In plain words:** A Floater-Hormann curve passes through your points and has no pole, for any spacing of the points. Make the weights once from the knots `x` (strictly increasing, in one unit) and the degree `d` (a whole number from 0 to n - 1; 3 is a good start). Then read the value or the first derivative at a point `t` (the unit of `x`). The value has the unit of `y`; the derivative has the unit of `y` per unit of `x`; the weights have no unit. A point `t` outside the knots is an `outside_grid` error unless you ask to extrapolate; `d` above n - 1 or vectors of different length are errors too.

| Call | Result |
|---|---|
| `floater_hormann_weights(x, d)` | list of n weights |
| `barycentric_rational_eval(x, y, w, t, extrapolate=0)` | the value at `t` |
| `barycentric_rational_derivative(x, y, w, t, extrapolate=0)` | the first derivative at `t` |
| `floater_hormann(x, y, d, t, extrapolate=0)` | the value at `t`, weights made inside |

6.25
```python
import pyrmathinterp as rm
print(round(rm.floater_hormann([0, 1, 2, 3, 4], [0, 1, 4, 9, 16], 4, 2.5), 9))
```

**Example:**

Each name has a `_f32` version for single precision. `extrapolate` is 0 (error outside the knots) or 1 (continue the formula).

```text
Errors: `OutsideGridError`, `InvalidInputError`. The tests are in `python/tests/test_rational.py`: an exact cubic (value 1e-11, derivative 1e-9), single precision and two invalid inputs.
```

## Errors

Every calculation error is an `InterpError`. A failed call raises the class of its kind. Catch `InterpError`, or one subclass, or a built-in base class:

```python
import pyrmathinterp as rm

x = [0.0, 1.0, 1.0, 2.0]
y = [1.0, 3.0, 2.0, 5.0]
try:
    rm.pchip_slopes(x, y)
except rm.InterpError as error:
    print(type(error).__name__, error.kind_name)
    print("input at fault:", error.name)
    print("position:", error.position, "index:", error.index)
    print(isinstance(error, ValueError))
```

Output:

```text
NotIncreasingError not_increasing
input at fault: x
position: 0 index: 2
True
```

These classes are also a `ValueError`: `TooFewPointsError`, `NotIncreasingError`, `NotFiniteError`, `LengthMismatchError`, `BufferTooShortError`, `InvalidInputError`, `OutsideGridError` and `NullPointerError`.
`OutOfRangeError` is also an `ArithmeticError`. `PanicError` is also a `RuntimeError`. `UnknownError` is only an `InterpError`.

An error has these attributes:

- `status`: the number code of the error.
- `kind` and `kind_name`: the kind as a number and as a word, for example `outside_grid`.
- `name`: the input at fault, for example `x`.
- `reason`: a short text, when the call gives one.
- `position`, `expected`, `found`, `index`, `expected_value` and `found_value`: details. An attribute is `None` when the call did not set it.

`LibraryNotFoundError` (an `OSError`) occurs at import only when the compiled module and the C library are both missing.

## Number types

- An argument that is a sequence of numbers (for example a `list` of `float`) is copied to an array. A tuple works too.
- A result array is a `list` of `float`. A value is a `float`.
- A `_f32` function calculates in single precision, so it has about 7 digits. The numbers that it returns are Python `float` values.
- A function without `_f32` calculates in double precision, with about 16 digits. Use it unless your data are single precision.
- `EndKind` and `Extrapolate` are `IntEnum` classes. A plain `int` with the same value works too.

## Accuracy

Each result was compared with a calculation in exact fractions, and with a second calculation at 60 digits (mpmath, a Python library).
The comparison used 5,872 test cases, and 939 of them expect an error.
The largest error was 0.1254 of the allowed error for `f64` and 0.1215 for `f32`. The allowed error is `k * eps * scale`, and a ratio of at most 1 passes.
These numbers are measurements on the test cases. They are not a promise of the same relative error for all inputs.
The Python package gives the same 64 bits as the Rust core for every test case.
See [the validation report](https://github.com/ricemath/ricemath-interp/blob/main/docs/validation-report.json) and [the Python documentation](https://github.com/ricemath/ricemath-interp/blob/main/docs/python.md).

## Release notes

Newest first. The [full CHANGELOG.md](https://github.com/ricemath/ricemath-interp/blob/main/CHANGELOG.md) has every release.

- **Python 0.1.2 (2026-12-14):** New pages. Each function has a section in plain words with its inputs, its result, its errors and an example. No change to the functions or their results.
- **Python 0.1.1 (2026-12-13):** the first release of `pyrmathinterp` on PyPI. A checked example is in the [Python documentation](https://github.com/ricemath/ricemath-interp/blob/main/docs/python.md).
- **Core library 0.1.1 (2026-12-08):** a fix release of 0.1.0. The functions are the same.
- **Core library 0.1.0 (2026-12-08):** the first release of the Rust core on crates.io. It has interpolation for `f32` and `f64`, grid checks, linear and cubic evaluation with integrals, spline slopes (not-a-knot, natural, clamped, second derivative given, periodic), PCHIP, Akima and makima slopes, sorted batch evaluation, and bilinear and bicubic grids.

## Help

Report a problem or ask a question at [the issues page](https://github.com/ricemath/ricemath-interp/issues).


---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-interp/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-interp/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
