# pyrmathinterp

**Languages:** [Rust](https://github.com/ricemath/ricemath-interp/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-interp/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-interp/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-interp/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-interp/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-interp/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-interp/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-interp/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-interp/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-interp/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-interp/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-interp/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-interp/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-interp/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-interp/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-interp/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-interp/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-interp/blob/main/vb/README.md)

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
| Other platforms with Rust (for example FreeBSD, riscv64 or ppc64le) | Source package | Install with `pip install pyrmathinterp`; build from source if this version has no wheel |
| Free-threaded Python 3.14t on Linux, macOS and Windows | Wheel for 3.14t | Install with `pip install pyrmathinterp`; build from source if this version has no wheel |

Import the package like this:

```python
import pyrmathinterp as rm
```

More help: the [install guide](https://github.com/ricemath/ricemath-interp/blob/main/docs/python-install.md), the [wheel notes](https://github.com/ricemath/ricemath-interp/blob/main/docs/python-wheels.md) and the [notes for Python users](https://github.com/ricemath/ricemath-interp/blob/main/docs/python-notes.md). The [Python documentation](https://github.com/ricemath/ricemath-interp/blob/main/docs/python.md) holds the details of how the package works.

Try it in a notebook: [first steps](https://colab.research.google.com/github/ricemath/ricemath-interp/blob/main/notebooks/first_steps.ipynb).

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

Each name has a `_f32` version for single precision. `extrapolate` is 0 (error outside the knots) or 1 (continue the formula).

**Example:**

```python
import pyrmathinterp as rm
print(round(rm.floater_hormann([0, 1, 2, 3, 4], [0, 1, 4, 9, 16], 4, 2.5), 9))
```

```text
6.25
```

Errors: `OutsideGridError`, `InvalidInputError`. The tests are in `python/tests/test_rational.py`: an exact cubic (value 1e-11, derivative 1e-9), single precision and two invalid inputs.

### `bspline_interpolate`

**In plain words:** Fits a smooth curve of any degree 0 to 7 through your points and gives the knots and the coefficients of the curve.

**Call:** `bspline_interpolate(x: _Floats, y: _Floats, k: int) -> tuple[list[float], list[float]]`

**Inputs:**

- `x`: the points, at least `k + 1`, finite, increasing; any unit.
- `y`: the known values, one for each point.
- `k`: the degree, 0 to 7.
- `t`: output, `n + k + 1` knots.
- `c`: output, `n` coefficients, in the unit of `y`.

**Result:** Returns `tuple[list[float], list[float]]`.

**Errors:** The call fails, with the error of the Errors section of this page, when the data are wrong, `k` is above 7, a slice has the wrong length, or the system is singular.

### `bspline_interpolate_end`

**In plain words:** Like [bspline_interpolate](#bspline_interpolate), with the end rule of your choice: not-a-knot, natural or clamped.

**Call:** `bspline_interpolate_end(x: _Floats, y: _Floats, k: int, end: int = ..., left: _Floats = ..., right: _Floats = ...) -> tuple[list[float], list[float]]`

**Inputs:**

- `end`: `BsplineEnd::NotAKnot`, `Natural` or `Clamped { left, right }`.
- `t`: output, `n + k + 1` knots (not-a-knot) or `n + 2k`.
- `c`: output, `n` or `n + k - 1` coefficients.

**Result:** Returns `tuple[list[float], list[float]]`.

**Errors:** The call fails, with the error of the Errors section of this page, when as [bspline_interpolate](#bspline_interpolate), the degree is even with natural or clamped ends, or `left` or `right` has the wrong length.

### `bspline_interpolate_knots`

**In plain words:** Fits a curve through your points when you choose the knots.

**Call:** `bspline_interpolate_knots(t: _Floats, x: _Floats, y: _Floats, k: int) -> list[float]`

**Inputs:**

- The arguments are in the call above.

**Result:** Returns `list[float]`.

**Errors:** The call fails, with the error of the Errors section of this page, when the knots or points are wrong, a slice has the wrong length, or the conditions fail.

### `bspline_least_squares`

**In plain words:** Fits a curve with the knots that you give to many noisy points, with no need to pass through them.

**Call:** `bspline_least_squares(t: _Floats, x: _Floats, y: _Floats, k: int) -> list[float]`

**Inputs:**

- `t`: the knots; `x`, `y`: at least `n` points and values; `k`.

**Result:** Returns `list[float]`.

**Errors:** The call fails, with the error of the Errors section of this page, when there are fewer points than coefficients, the data are wrong or do not meet the Schoenberg-Whitney conditions.

### `bspline_value`

**In plain words:** Gives the value of a B-spline curve at a point.

**Call:** `bspline_value(t: _Floats, c: _Floats, k: int, x: float) -> float`

**Inputs:**

- `t`: the knots, `n + k + 1`, never decreasing.
- `c`: `n` coefficients.
- `k`: the degree, 0 to 7.
- `x`: the point, inside `[t_k, t_n]`.

**Result:** Returns `float`. The value, in the unit of `c`.

**Errors:** The call fails, with the error of the Errors section of this page, when the knots, the coefficients or the point are wrong, or the point is outside the knots.

### `bspline_derivative`

**In plain words:** Gives the value or a derivative of any order of a B-spline curve, and can go outside the knots.

**Call:** `bspline_derivative(t: _Floats, c: _Floats, k: int, x: float, order: int, extrapolate: Extrapolate = ...) -> float`

**Inputs:**

- `t`, `c`, `k`, `x`: as for [bspline_value](#bspline_value).
- `order`: the order of the derivative.
- `ext`: `Extrapolate::Error` or `EndPiece`.

**Result:** Returns `float`. The derivative, in the unit of `c` divided by the unit of `x` to the power `order`.

**Errors:** The call fails, with the error of the Errors section of this page, when as [bspline_value](#bspline_value); the point is outside only with `Extrapolate::Error`.

### `bspline_integral`

**In plain words:** Gives the area under a B-spline curve between two points.

**Call:** `bspline_integral(t: _Floats, c: _Floats, k: int, a: float, b: float) -> float`

**Inputs:**

- `t`, `c`, `k`: as for [bspline_value](#bspline_value).
- `a`, `b`: the limits, inside `[t_k, t_n]`.

**Result:** Returns `float`. The integral, in the unit of `c` times the unit of `x`.

**Errors:** The call fails, with the error of the Errors section of this page, when the knots, the coefficients or a limit are wrong, or a limit is outside the knots.

### `bspline_insert_knot`

**In plain words:** Adds one knot to a curve without changing the curve.

**Call:** `bspline_insert_knot(t: _Floats, c: _Floats, k: int, x: float) -> tuple[list[float], list[float]]`

**Inputs:**

- `t`, `c`, `k`: the curve.
- `x`: the new knot, inside `[t_k, t_n]`, at most `k` times in `t` already.
- `t_out`, `c_out`: outputs, one longer than `t` and `c`.

**Result:** Returns `tuple[list[float], list[float]]`.

**Errors:** The call fails, with the error of the Errors section of this page, when an input is wrong, a length is wrong, or the knot occurs `k + 1` times already.

### `bspline_basis`

**In plain words:** Gives the `k + 1` basis functions that are not zero at a point.

**Call:** `bspline_basis(t: _Floats, k: int, x: float) -> tuple[list[float], int]`

**Inputs:**

- The arguments are in the call above.

**Result:** Returns `tuple[list[float], int]`. The span index.

**Errors:** The call fails, with the error of the Errors section of this page, when the knots or the point are wrong, the point is outside, or `out` is too short.

### `bspline_basis_derivs`

**In plain words:** Gives the derivatives of the basis functions that are not zero at a point.

**Call:** `bspline_basis_derivs(t: _Floats, k: int, x: float, order: int) -> tuple[list[float], int]`

**Inputs:**

- The arguments are in the call above.

**Result:** Returns `tuple[list[float], int]`. The span index.

**Errors:** The call fails, with the error of the Errors section of this page, when as [bspline_basis](#bspline_basis), or `order` is above `k`.

### `smoothing_spline_lambda`

**In plain words:** Fits a smooth curve to noisy points for a smoothing number `lambda` that you give.

**Call:** `smoothing_spline_lambda(x: _Floats, y: _Floats, lam: float, w: _Floats | None = ...) -> SmoothingFit`

**Inputs:**

- The arguments are in the call above.

**Result:** Returns `SmoothingFit`. `lambda`, the effective degrees of freedom `edf` (between 2 and `n`) and the weighted squared error `sse`, read with `.lambda()`, `.edf()` and `.sse()`.

**Errors:** The call fails, with the error of the Errors section of this page, when there are fewer than 3 points, the points are not in order or not finite, a length is wrong, a weight is 0 or less, `lambda` is negative or not finite, the work buffer is too short, or the number is too large for the number type.

### `smoothing_spline_sse`

**In plain words:** Fits a smooth curve whose squared error from the points is a size that you give.

**Call:** `smoothing_spline_sse(x: _Floats, y: _Floats, target: float, w: _Floats | None = ...) -> SmoothingFit`

**Inputs:**

- The same as [smoothing_spline_lambda](#smoothing_spline_lambda), but `target` instead of `lambda`: the weighted squared error, above 0 and below that of the least-squares line.

**Result:** Returns `SmoothingFit`. The same as [smoothing_spline_lambda](#smoothing_spline_lambda); `sse` equals `target` to about 9 digits.

**Errors:** The call fails, with the error of the Errors section of this page, when the same as [smoothing_spline_lambda](#smoothing_spline_lambda), or `target` is 0 or less, not finite, as large as the error of a straight line, or smaller than the error at the smallest `lambda` of the search.

### `smoothing_spline_gcv`

**In plain words:** Fits a smooth curve and picks the smoothing number `lambda` for you from the data.

**Call:** `smoothing_spline_gcv(x: _Floats, y: _Floats, w: _Floats | None = ...) -> SmoothingFit`

**Inputs:**

- The same as [smoothing_spline_lambda](#smoothing_spline_lambda) without `lambda`.

**Result:** Returns `SmoothingFit`. The same as [smoothing_spline_lambda](#smoothing_spline_lambda), with the `lambda` found.

**Errors:** The call fails, with the error of the Errors section of this page, when the same as [smoothing_spline_lambda](#smoothing_spline_lambda), apart from `lambda`.

### `linear_nd`

**In plain words:** Tells you the value of a table with 1 to 8 axes at one point, with straight-line steps.

**Call:** `linear_nd(axes: Sequence[_Floats], z: _Floats, p: _Floats, outside: Outside = ...) -> float`

**Inputs:**

- `axes`: one list of knots for each axis (1 to 8 axes), each with at least 2 finite, increasing knots; any unit.
- `z`: the values, one for each grid point, all finite. The last axis varies fastest: with 3 axes, `z[(i * n1 + j) * n2 + k]` is the value at `(axes[0][i], axes[1][j], axes[2][k])`.
- `p`: the point, one coordinate for each axis, finite.
- `outside`: what to do for a point outside the grid: `Outside::Error` (give an error), `Outside::Edge` (use the edge value) or `Outside::Extend` (continue the end cell).

**Result:** Returns `float`. One number: the value, in the unit of `z`.

**Errors:** The call fails, with the error of the Errors section of this page, when the number of axes is not 1 to 8, `axes` or `z` is wrong, `p` has the wrong length or is not finite, `p` is outside the grid and the rule is `Outside::Error`, or the result is too large for the number type.

### `linear_nd_grad`

**In plain words:** The same as `linear_nd`, and it also gives the slope along each axis.

**Call:** `linear_nd_grad(axes: Sequence[_Floats], z: _Floats, p: _Floats, outside: Outside = ...) -> tuple[float, list[float]]`

**Inputs:**

- `axes`: one list of knots for each axis (1 to 8 axes), each with at least 2 finite, increasing knots; any unit.
- `z`: the values, one for each grid point, all finite. The last axis varies fastest: with 3 axes, `z[(i * n1 + j) * n2 + k]` is the value at `(axes[0][i], axes[1][j], axes[2][k])`.
- `p`: the point, one coordinate for each axis, finite.
- `outside`: what to do for a point outside the grid: `Outside::Error` (give an error), `Outside::Edge` (use the edge value) or `Outside::Extend` (continue the end cell).
- `grad`: the output, one number for each axis.

**Result:** Returns `tuple[float, list[float]]`.

**Errors:** The call fails, with the error of the Errors section of this page, when `grad` has the wrong length, or `axes` or `z` is wrong, `p` has the wrong length or is not finite, `p` is outside the grid and the rule is `Outside::Error`, or the result is too large for the number type.

### `linear3`

**In plain words:** Tells you the value of a 3-D table at one point, with the three slopes.

**Call:** `linear3(x: _Floats, y: _Floats, w: _Floats, z: _Floats, p: _Floats, outside: Outside = ...) -> list[float]`

**Inputs:**

- `x`, `y`, `w`: the knots of the three axes.
- `z`: the values, one for each grid point, all finite. The last axis varies fastest: with 3 axes, `z[(i * n1 + j) * n2 + k]` is the value at `(axes[0][i], axes[1][j], axes[2][k])`.
- `p`: the point `[x, y, w]`.
- `outside`: what to do for a point outside the grid: `Outside::Error` (give an error), `Outside::Edge` (use the edge value) or `Outside::Extend` (continue the end cell).

**Result:** Returns `list[float]`. Four numbers: the value, then the slopes along `x`, `y` and `w`.

**Errors:** The call fails, with the error of the Errors section of this page, when `axes` or `z` is wrong, `p` has the wrong length or is not finite, `p` is outside the grid and the rule is `Outside::Error`, or the result is too large for the number type.

### `nearest_nd`

**In plain words:** Gives the value of the grid point that is nearest to your point.

**Call:** `nearest_nd(axes: Sequence[_Floats], z: _Floats, p: _Floats, outside: Outside = ...) -> float`

**Inputs:**

- `axes`: one list of knots for each axis (1 to 8 axes), each with at least 2 finite, increasing knots; any unit.
- `z`: the values, one for each grid point, all finite. The last axis varies fastest: with 3 axes, `z[(i * n1 + j) * n2 + k]` is the value at `(axes[0][i], axes[1][j], axes[2][k])`.
- `p`: the point, one coordinate for each axis, finite.
- `outside`: what to do for a point outside the grid: `Outside::Error` (give an error), `Outside::Edge` (use the edge value) or `Outside::Extend` (continue the end cell). With `Edge` and `Extend` the edge knot is used.

**Result:** Returns `float`. One number: a value of `z`.

**Errors:** The call fails, with the error of the Errors section of this page, when the number of axes is not 1 to 8, `axes` or `z` is wrong, `p` has the wrong length or is not finite, `p` is outside the grid and the rule is `Outside::Error`, or the result is too large for the number type.

### `tricubic_slopes`

**In plain words:** Makes the slopes that `tricubic` needs. Call it once for each grid.

**Call:** `tricubic_slopes(x: _Floats, y: _Floats, w: _Floats, z: _Floats) -> list[float]`

**Inputs:**

- `x`, `y`, `w`: the knots of the three axes, at least 2 each.
- `z`: the values, one for each grid point, all finite. The last axis varies fastest: with 3 axes, `z[(i * n1 + j) * n2 + k]` is the value at `(axes[0][i], axes[1][j], axes[2][k])`.
- `slopes`: the output, exactly `tricubic_slopes_len(nx, ny, nw)` numbers, 7 blocks in the order above.

**Result:** Returns `list[float]`.

**Errors:** The call fails, with the error of the Errors section of this page, when an axis or `z` is wrong, `work` is too short, `slopes` has the wrong length, or a slope is too large for the number type.

### `tricubic`

**In plain words:** Tells you the value of a smooth 3-D function at one point, with the three slopes.

**Call:** `tricubic(x: _Floats, y: _Floats, w: _Floats, z: _Floats, slopes: _Floats, p: _Floats, outside: Outside = ...) -> list[float]`

**Inputs:**

- `x`, `y`, `w`: the knots of the three axes.
- `z`: the values, one for each grid point, all finite. The last axis varies fastest: with 3 axes, `z[(i * n1 + j) * n2 + k]` is the value at `(axes[0][i], axes[1][j], axes[2][k])`.
- `slopes`: the numbers made by `tricubic_slopes` for the same grid.
- `p`: the point `[x, y, w]`.
- `outside`: what to do for a point outside the grid: `Outside::Error` (give an error), `Outside::Edge` (use the edge value) or `Outside::Extend` (continue the end cell).

**Result:** Returns `list[float]`. Four numbers: the value, then the slopes along `x`, `y` and `w`.

**Errors:** The call fails, with the error of the Errors section of this page, when `axes` or `z` is wrong, `p` has the wrong length or is not finite, `p` is outside the grid and the rule is `Outside::Error`, or the result is too large for the number type. It also fails when `slopes` has the wrong length.

### `rbf_fit`

**In plain words:** Fits a smooth surface to scattered points and stores its numbers in `coef`.

**Call:** `rbf_fit(kernel: Kernel, dim: int, pts: _Floats, y: _Floats, shape: float = ..., smoothing: float = ...) -> RbfFit`

**Inputs:**

- `kernel`: the kernel.
- `dim`: 1, 2 or 3.
- `pts`: the coordinates, `n * dim` numbers, one point after the other.
- `y`: the `n` values.
- `shape`: for `Gaussian` and `Multiquadric`, a number above 0 (1 / length). The other kernels ignore it.
- `smoothing`: 0 or more. 0 makes the surface pass through every point; a larger number smooths it.
- `coef`: the output, `rbf_coef_len` numbers.

**Result:** Returns `RbfFit`. An estimate of the condition number. A large number means the result is less exact.

**Errors:** The call fails, with the error of the Errors section of this page, when `dim`, `shape` or `smoothing` is out of range, a number is not finite, a slice has the wrong length, two points are equal (the error names both), or the system is too badly conditioned for a safe answer.

### `rbf_value`

**In plain words:** Tells you the value of a fitted surface at one point.

**Call:** `rbf_value(kernel: Kernel, dim: int, pts: _Floats, coef: _Floats, shape: float, p: _Floats) -> float`

**Inputs:**

- `kernel`, `dim`, `pts`, `shape`: the same as for `rbf_fit`.
- `coef`: the numbers that `rbf_fit` made.
- `p`: the point, `dim` numbers.

**Result:** Returns `float`. One number, in the unit of `y`. Outside the points the surface is extended and can be far from the truth.

**Errors:** The call fails, with the error of the Errors section of this page, when `dim`, `shape`, `p` or `coef` is wrong, a number is not finite, or the result is too large for the number type.

### `idw_value`

**In plain words:** Tells you a value between scattered points by averaging them, near points counting more.

**Call:** `idw_value(dim: int, pts: _Floats, y: _Floats, power: int, p: _Floats) -> float`

**Inputs:**

- `dim`: 1, 2 or 3.
- `pts`, `y`: the points and values.
- `power`: a whole number of 1 or more; 2 is usual.
- `p`: the point.

**Result:** Returns `float`. One number between the smallest and the largest `y`. At a data point it is that value.

**Errors:** The call fails, with the error of the Errors section of this page, when `dim`, `power` or `p` is wrong, there is no point, a number is not finite, or a slice has the wrong length.

### `influence_weights_linear`

**In plain words:** Tells you how much each table point counts in a linearly interpolated value.

**Call:** `influence_weights_linear(x: _Floats, xq: float) -> list[float]`

**Inputs:**

- The arguments are in the call above.

**Result:** Returns `list[float]`.

**Errors:** The call fails, with the error of the Errors section of this page, when the grid is wrong, a slice has the wrong length or is too short, a number is not finite, an uncertainty is negative, or `xq` is outside the grid.

### `influence_weights_cubic`

**In plain words:** Tells you how much each table point counts in a cubic spline value.

**Call:** `influence_weights_cubic(x: _Floats, end: int | tuple[int, float, float], xq: float) -> list[float]`

**Inputs:**

- The arguments are in the call above.

**Result:** Returns `list[float]`.

**Errors:** The call fails, with the error of the Errors section of this page, when the grid is wrong, a slice has the wrong length or is too short, a number is not finite, an uncertainty is negative, or `xq` is outside the grid.

### `linear_u`

**In plain words:** Gives the linearly interpolated value and its uncertainty from the uncertainty of each table point.

**Call:** `linear_u(x: _Floats, y: _Floats, u_y: _Floats, xq: float | _Floats) -> Any`

**Inputs:**

- The arguments are in the call above.

**Result:** Returns `Any`. A pair `(value, u)` in the unit of `y`.

**Errors:** The call fails, with the error of the Errors section of this page, when the grid is wrong, a slice has the wrong length or is too short, a number is not finite, an uncertainty is negative, or `xq` is outside the grid.

### `linear_u_cov`

**In plain words:** The same as `linear_u`, for table points whose errors are correlated.

**Call:** `linear_u_cov(x: _Floats, y: _Floats, cov: _Floats, xq: float | _Floats) -> Any`

**Inputs:**

- The arguments are in the call above.

**Result:** Returns `Any`. A pair `(value, u)` in the unit of `y`.

**Errors:** The call fails, with the error of the Errors section of this page, when the grid is wrong, a slice has the wrong length or is too short, a number is not finite, an uncertainty is negative, or `xq` is outside the grid.

### `linear_u_xq`

**In plain words:** The same as `linear_u`, when the query point has an uncertainty too.

**Call:** `linear_u_xq(x: _Floats, y: _Floats, u_y: _Floats, xq: float | _Floats, u_xq: float) -> Any`

**Inputs:**

- The arguments are in the call above.

**Result:** Returns `Any`. A pair `(value, u)` in the unit of `y`.

**Errors:** The call fails, with the error of the Errors section of this page, when the grid is wrong, a slice has the wrong length or is too short, a number is not finite, an uncertainty is negative, or `xq` is outside the grid.

### `covariance_between_linear`

**In plain words:** Gives the covariance of two linearly interpolated values from one table.

**Call:** `covariance_between_linear(x: _Floats, u_y: _Floats, xq1: float, xq2: float) -> float`

**Inputs:**

- The arguments are in the call above.

**Result:** Returns `float`. One number: the covariance (unit of `y` squared).

**Errors:** The call fails, with the error of the Errors section of this page, when the grid is wrong, a slice has the wrong length or is too short, a number is not finite, an uncertainty is negative, or `xq` is outside the grid.

### `cubic_u`

**In plain words:** Gives the cubic spline value and its uncertainty from the uncertainty of each table point.

**Call:** `cubic_u(x: _Floats, y: _Floats, u_y: _Floats, end: int | tuple[int, float, float], xq: float | _Floats) -> Any`

**Inputs:**

- The arguments are in the call above.

**Result:** Returns `Any`. A pair `(value, u)` in the unit of `y`.

**Errors:** The call fails, with the error of the Errors section of this page, when the grid is wrong, a slice has the wrong length or is too short, a number is not finite, an uncertainty is negative, or `xq` is outside the grid.

### `cubic_u_cov`

**In plain words:** The same as `cubic_u`, for correlated table points.

**Call:** `cubic_u_cov(x: _Floats, y: _Floats, cov: _Floats, end: int | tuple[int, float, float], xq: float | _Floats) -> Any`

**Inputs:**

- The arguments are in the call above.

**Result:** Returns `Any`. A pair `(value, u)` in the unit of `y`.

**Errors:** The call fails, with the error of the Errors section of this page, when the grid is wrong, a slice has the wrong length or is too short, a number is not finite, an uncertainty is negative, or `xq` is outside the grid.

### `cubic_u_xq`

**In plain words:** The same as `cubic_u`, when the query point has an uncertainty too.

**Call:** `cubic_u_xq(x: _Floats, y: _Floats, u_y: _Floats, end: int | tuple[int, float, float], xq: float | _Floats, u_xq: float) -> Any`

**Inputs:**

- The arguments are in the call above.

**Result:** Returns `Any`. A pair `(value, u)` in the unit of `y`.

**Errors:** The call fails, with the error of the Errors section of this page, when the grid is wrong, a slice has the wrong length or is too short, a number is not finite, an uncertainty is negative, or `xq` is outside the grid.

### `covariance_between_cubic`

**In plain words:** Gives the covariance of two cubic spline values from one table.

**Call:** `covariance_between_cubic(x: _Floats, u_y: _Floats, end: int | tuple[int, float, float], xq1: float, xq2: float) -> float`

**Inputs:**

- The arguments are in the call above.

**Result:** Returns `float`. One number: the covariance (unit of `y` squared).

**Errors:** The call fails, with the error of the Errors section of this page, when the grid is wrong, a slice has the wrong length or is too short, a number is not finite, an uncertainty is negative, or `xq` is outside the grid.

### `pchip_u`

**In plain words:** Gives the PCHIP value, its uncertainty and a flag that tells when the result is not reliable.

**Call:** `pchip_u(x: _Floats, y: _Floats, u_y: _Floats, xq: float | _Floats) -> Any`

**Inputs:**

- The arguments are in the call above.

**Result:** Returns `Any`. A triple `(value, u, rule_switch)`.

**Errors:** The call fails, with the error of the Errors section of this page, when the grid is wrong, a slice has the wrong length or is too short, a number is not finite, an uncertainty is negative, or `xq` is outside the grid.

### `pchip_u_xq`

**In plain words:** The same as `pchip_u`, when the query point has an uncertainty too.

**Call:** `pchip_u_xq(x: _Floats, y: _Floats, u_y: _Floats, xq: float | _Floats, u_xq: float) -> Any`

**Inputs:**

- The arguments are in the call above.

**Result:** Returns `Any`. A triple `(value, u, rule_switch)`.

**Errors:** The call fails, with the error of the Errors section of this page, when the grid is wrong, a slice has the wrong length or is too short, a number is not finite, an uncertainty is negative, or `xq` is outside the grid.

### `akima_u`

**In plain words:** Gives the Akima value, its uncertainty and a flag that tells when the result is not reliable.

**Call:** `akima_u(x: _Floats, y: _Floats, u_y: _Floats, xq: float | _Floats) -> Any`

**Inputs:**

- The arguments are in the call above.

**Result:** Returns `Any`. A triple `(value, u, rule_switch)`.

**Errors:** The call fails, with the error of the Errors section of this page, when the grid is wrong, a slice has the wrong length or is too short, a number is not finite, an uncertainty is negative, or `xq` is outside the grid.

### `akima_u_xq`

**In plain words:** The same as `akima_u`, when the query point has an uncertainty too.

**Call:** `akima_u_xq(x: _Floats, y: _Floats, u_y: _Floats, xq: float | _Floats, u_xq: float) -> Any`

**Inputs:**

- The arguments are in the call above.

**Result:** Returns `Any`. A triple `(value, u, rule_switch)`.

**Errors:** The call fails, with the error of the Errors section of this page, when the grid is wrong, a slice has the wrong length or is too short, a number is not finite, an uncertainty is negative, or `xq` is outside the grid.

### `aaa_work_len`

**In plain words:** Tells you how long the `work` slice must be for the fit.

**Call:** `aaa_work_len(n: int, max_degree: int) -> int`

**Inputs:**

- `n`: the number of samples.
- `max_degree`: the largest number of support points, 1 to 60.

**Result:** Returns `int`. A count of numbers. It stops at the largest `usize` for a huge `n`.

**Errors:** The call fails, with the error of the Errors section of this page, when it never fails.

### `aaa_fit`

**In plain words:** Fits a rational function to your samples and stores its numbers in `out`.

**Call:** `aaa_fit(z: _Floats, f: _Floats, tolerance: float, max_degree: int) -> list[float]`

**Inputs:**

- `z`: the sample points, all different, at least 2 (same unit as your x values).
- `f`: the values at the points, same length as `z`.
- `tolerance`: 0 or more. The fit stops when the largest error is at or below `tolerance` times the largest `|f|`. Do not go below the noise of the data.
- `max_degree`: 1 to 60. The largest number of support points.
- `out`: the output, at least `3 * max_degree` numbers.

**Result:** Returns `list[float]`.

**Errors:** The call fails, with the error of the Errors section of this page, when `f` has the wrong length, there are fewer than 2 samples, a number is not finite, two sample points are equal, `tolerance` is below 0, `max_degree` is 0 or above 60, `out` or `work` is too short, or a fitted value is not finite.

### `aaa_eval`

**In plain words:** Tells you the value of the fitted rational function at one point.

**Call:** `aaa_eval(fit: _Floats, x: float) -> float`

**Inputs:**

- The arguments are in the call above.

**Result:** Returns `float`. The value. At a support point it is the stored value.

**Errors:** The call fails, with the error of the Errors section of this page, when `out` is empty or its length is not a multiple of 3, `x` is not finite, or `x` is at a pole so that the value is not finite.

### `floater_hormann_weights`

**In plain words:** Computes the weights that make a smooth rational curve pass through your points without any pole on the real line.

**Call:** `floater_hormann_weights(x: _Floats, d: int) -> list[float]`

**Inputs:**

- `x`: strictly increasing points (any unit), at least 2.
- `d`: the degree, from 0 to `x.len() - 1`. 3 is a good first choice; a large `d` with equal steps is dangerous.
- `w`: a slice of at least `x.len()` entries, which receives the weights.

**Result:** Returns `list[float]`.

**Errors:** The call fails, with the error of the Errors section of this page, when `x` is not finite or not increasing, `d` is above `x.len() - 1`, or `w` is too short.

### `barycentric_rational_eval`

**In plain words:** Gives the value of the rational interpolant at one point.

**Call:** `barycentric_rational_eval(x: _Floats, y: _Floats, w: _Floats, t: float, extrapolate: Extrapolate = ...) -> float`

**Inputs:**

- `x`, `y`: the points and the values (same length).
- `w`: the weights from `floater_hormann_weights`.
- `t`: the point, finite.
- `extrapolate`: `Extrapolate::Error` or `Extrapolate::EndPiece`.

**Result:** Returns `float`. The value in the unit of `y`. At a point `t = x_k` the result is `y_k` exactly.

**Errors:** The call fails, with the error of the Errors section of this page, when `x` is not valid, `y` or `w` has the wrong length, `t` is not finite, `t` is outside `[x_0, x_n]` with `Extrapolate::Error` (`OutsideGrid`), or the weights sum to zero at `t`.

### `barycentric_rational_derivative`

**In plain words:** Gives the slope of the rational interpolant at one point.

**Call:** `barycentric_rational_derivative(x: _Floats, y: _Floats, w: _Floats, t: float, extrapolate: Extrapolate = ...) -> float`

**Inputs:**

- The same arguments as `barycentric_rational_eval`.

**Result:** Returns `float`. The slope in the unit of `y` divided by the unit of `x`.

**Errors:** The call fails, with the error of the Errors section of this page, when the same cases as `barycentric_rational_eval`, and when `t` is a knot whose weight is zero (`InvalidInput`).

### `floater_hormann`

**In plain words:** Gives the value of the rational interpolant at one point, computing the weights for you.

**Call:** `floater_hormann(x: _Floats, y: _Floats, d: int, t: float, extrapolate: Extrapolate = ...) -> float`

**Inputs:**

- `x`, `y`: the points and the values.
- `d`: the degree, from 0 to `x.len() - 1`; 3 is a good first choice.
- `w`: a work slice of at least `x.len()` entries.
- `t`: the point.
- `extrapolate`: `Extrapolate::Error` or `Extrapolate::EndPiece`.

**Result:** Returns `float`. The value in the unit of `y`.

**Errors:** The call fails, with the error of the Errors section of this page, when any of the cases of `floater_hormann_weights` and `barycentric_rational_eval`.

### `fd_weights`

**In plain words:** Gives the weights that turn values at your points into a slope (or a higher derivative) at a place that you choose.

**Call:** `fd_weights(x0: float, nodes: _Floats, derivative_order: int) -> list[float]`

**Inputs:**

- `x0`: the place, finite, in the unit of `nodes`.
- `nodes`: 1 to 32 different points, in any order.
- `derivative_order`: 0 for the value, 1 for the slope; the unit is 1 over the unit of `nodes` to the power `derivative_order`.

**Result:** Returns `list[float]`.

**Errors:** The call fails, with the error of the Errors section of this page, when there are no points or more than 32, two points are equal, a value is not finite, `derivative_order` is too large, a slice has the wrong length, or a weight is too large for the number type.

### `fd_weights_all_orders`

**In plain words:** Gives the weights for every order from 0 up to the order that you choose, in one table.

**Call:** `fd_weights_all_orders(x0: float, nodes: _Floats, max_order: int) -> list[float]`

**Inputs:**

- The arguments are in the call above.

**Result:** Returns `list[float]`.

**Errors:** The call fails, with the error of the Errors section of this page, when the points are wrong as for [fd_weights](#fd_weights), `max_order` is too large, or `out` has the wrong length.

### `fd_stencil_uniform`

**In plain words:** Gives the standard weights for equally spaced points, centred, or looking forward or backward.

**Call:** `fd_stencil_uniform(derivative_order: int, accuracy_order: int, kind: int) -> list[float]`

**Inputs:**

- The arguments are in the call above.

**Result:** Returns `list[float]`.

**Errors:** The call fails, with the error of the Errors section of this page, when an order is 0, the stencil needs more than 32 points, or `out` is too short.

### `derivative_sampled`

**In plain words:** Gives the slope of your data at every sample, for example the speed from measured positions.

**Call:** `derivative_sampled(x: _Floats, y: _Floats, derivative_order: int, points: int) -> list[float]`

**Inputs:**

- the unit is the unit of `y` over the unit of `x` to the power `derivative_order`.

**Result:** Returns `list[float]`.

**Errors:** The call fails, with the error of the Errors section of this page, when `x` does not increase, a value is not finite, `points` is more than the number of samples or more than 32, `derivative_order` is not less than `points`, or a slice has the wrong length.

### `derivative_sampled_u`

**In plain words:** Gives the slope at every sample, and how uncertain each slope is.

**Call:** `derivative_sampled_u(x: _Floats, y: _Floats, u_y: _Floats, derivative_order: int, points: int) -> tuple[list[float], list[float]]`

**Inputs:**

- The arguments are in the call above.

**Result:** Returns `tuple[list[float], list[float]]`.

**Errors:** The call fails, with the error of the Errors section of this page, when the inputs of [derivative_sampled](#derivative_sampled) are wrong, an uncertainty is negative or not finite, or a slice has the wrong length.

### `derivative_at`

**In plain words:** Gives the slope of your data at a place between samples.

**Call:** `derivative_at(x: _Floats, y: _Floats, xq: float, derivative_order: int, points: int) -> float`

**Inputs:**

- `x`, `y`, `derivative_order`, `points`: as for [derivative_sampled](#derivative_sampled).
- `xq`: the place, finite, from the first to the last of `x`.

**Result:** Returns `float`. The derivative at `xq`.

**Errors:** The call fails, with the error of the Errors section of this page, when the inputs of [derivative_sampled](#derivative_sampled) are wrong, `xq` is not finite, or `xq` is outside the data.

### `derivative_at_u`

**In plain words:** Gives the slope at a place between samples, and how uncertain it is.

**Call:** `derivative_at_u(x: _Floats, y: _Floats, u_y: _Floats, xq: float | _Floats, derivative_order: int, points: int) -> Any`

**Inputs:**

- `x`, `y`, `u_y`, `xq`, `derivative_order`, `points`: as for [derivative_at](#derivative_at) and [derivative_sampled_u](#derivative_sampled_u).

**Result:** Returns `Any`. The derivative and its uncertainty, as a pair.

**Errors:** The call fails, with the error of the Errors section of this page, when the inputs of [derivative_at](#derivative_at) are wrong, or an uncertainty is negative or not finite.

### `noise_gain`

**In plain words:** Tells how much random noise in the values grows in the slope.

**Call:** `noise_gain(weights: _Floats) -> float`

**Inputs:**

- `weights`: any number of weights; an empty list gives 0.

**Result:** Returns `float`. The factor, in the unit of the weights.

**Errors:** The call fails, with the error of the Errors section of this page, when it never fails.

Not in this language: `bspline_work_len`, `smoothing_spline_work_len`, `tricubic_slopes_len`, `rbf_tail_len`, `rbf_coef_len`, `rbf_work_len`.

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

The usual name also chooses precision from the real inputs. All Python `float`
inputs keep the double precision calculation and its existing bits. If every real
input is a `numpy.float32`, the name calls its single precision form. The package
does not import NumPy for you. Existing names ending in `_f32` still work.
Counts, end-condition tags and other control values do not choose precision.
For a function with only control arguments, such as `fd_stencil_uniform`, use
its existing `_f32` name to request single precision.
Finite inputs above the single precision range raise `OverflowError` in that form.
Single precision results remain Python `float` values.

Integers and `fractions.Fraction` values use the C ratio form for `check_grid`,
`check_values` and `find_interval` when no floating input is present. These forms
round to double precision with checks; they return `None` or an integer index,
not a new real number. The current list has no exact real-result form for Python.
An exact real result, if such a form is added, must be a `Fraction`.
With a floating input beside an integer or Fraction, the usual double precision
form runs. Every integer must fit a Python float exactly: `2**53 + 1` raises
`ValueError`, while exactly representable larger integers remain valid.
Ratio numerators and denominators must fit signed 64-bit integers; their
denominators must be positive. `Fraction(1, 0)` raises `ZeroDivisionError` before
the function can run. A `bool` in a real input raises `TypeError`.

```python
from fractions import Fraction
import pyrmathinterp as rm

print(rm.find_interval([0.0, 1.0, 3.0], 1.5))
print(rm.find_interval([0, 1, 3], 1))
print(rm.find_interval([Fraction(0), Fraction(1), Fraction(3)], Fraction(3, 2)))
```

Output:

```text
1
1
1
```

With NumPy already imported, this calls the single precision calculation:

```python
import numpy as np
import pyrmathinterp as rm

print(rm.find_interval([np.float32(0), np.float32(1), np.float32(3)], np.float32(1.5)))
```

Output:

```text
1
```

Other functions with list, array or structure inputs have no C ratio form:
their C signatures provide no caller-owned buffer for converting those inputs.
Python does not add allocation inside the library to provide those forms.
The precise unavailable names follow; forms marked `-` in the shared list
are not promised by this package.

<!-- BEGIN GENERATED PYTHON NUMBER FORMS -->

These listed forms are unavailable:

- `aaa_eval_ratio`: not in the C library.
- `aaa_eval_i64`: not in the C library.
- `bspline_value_ratio`: not in the C library.
- `bspline_value_i64`: not in the C library.
- `bspline_derivative_ratio`: not in the C library.
- `bspline_derivative_i64`: not in the C library.
- `bspline_integral_ratio`: not in the C library.
- `bspline_integral_i64`: not in the C library.
- `derivative_at_ratio`: not in the C library.
- `derivative_at_i64`: not in the C library.
- `noise_gain_ratio`: not in the C library.
- `noise_gain_i64`: not in the C library.
- `linear_nd_ratio`: not in the C library.
- `linear_nd_i64`: not in the C library.
- `linear3_ratio`: not in the C library.
- `linear3_i64`: not in the C library.
- `nearest_nd_ratio`: not in the C library.
- `nearest_nd_i64`: not in the C library.
- `barycentric_rational_eval_ratio`: not in the C library.
- `barycentric_rational_eval_i64`: not in the C library.
- `barycentric_rational_derivative_ratio`: not in the C library.
- `barycentric_rational_derivative_i64`: not in the C library.
- `rbf_value_ratio`: not in the C library.
- `rbf_value_i64`: not in the C library.
- `idw_value_ratio`: not in the C library.
- `idw_value_i64`: not in the C library.
- `linear_u_ratio`: not in the C library.
- `linear_u_i64`: not in the C library.
- `linear_u_cov_ratio`: not in the C library.
- `linear_u_cov_i64`: not in the C library.
- `linear_u_xq_ratio`: not in the C library.
- `linear_u_xq_i64`: not in the C library.
- `covariance_between_linear_ratio`: not in the C library.
- `covariance_between_linear_i64`: not in the C library.

<!-- END GENERATED PYTHON NUMBER FORMS -->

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
