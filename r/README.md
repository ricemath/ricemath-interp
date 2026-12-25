# ricemathinterp, for R

**Languages:** [Rust](https://github.com/ricemath/ricemath-interp/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-interp/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-interp/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-interp/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-interp/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-interp/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-interp/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-interp/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-interp/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-interp/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-interp/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-interp/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-interp/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-interp/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-interp/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-interp/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-interp/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-interp/blob/main/docs/pages/under-construction.md#vb)
Sometimes you know a value at only a few places. For example, you measure the temperature at 8:00, 12:00 and 16:00, and you want the temperature at 10:30. This library works out that missing value from the known ones. It also gives slopes and areas.

The R package is `ricemathinterp`. It calls the C library of this repository, so a result is the result of the Rust code. All numbers are double precision.

## Install

The package is not on CRAN. Build it from a checkout of the repository. You need Rust (`cargo`), a C compiler and R:

```text
git clone https://github.com/ricemath/ricemath-interp
cd ricemath-interp
cargo build --release -p ricemath-interp-capi
R CMD INSTALL r
```

- The build links the static C library from `target/release`. To use another place, set `RICEMATH_INTERP_LIBDIR` (the folder of `libricemath_interp_capi.a`) and `RICEMATH_INTERP_INCLUDE` (the folder of the C headers) before `R CMD INSTALL`.
- Load the package with `library(ricemathinterp)`.
- `interp_version()` gives the version of the C library as text.

## Quick start

One program that gets a result, and shows an error:

```r
library(ricemathinterp)
x <- c(0, 1, 2, 3)
y <- c(1, 3, 2, 5)
d <- pchip_slopes(x, y)
print(d)
print(cubic_eval(x, y, d, 1.5))
r <- tryCatch(linear_eval(x, y, 5), error = function(e) e)
print(class(r)[1])
print(conditionMessage(r))
```
```text
[1] 3.5 0.0 0.0 5.0
[1] 2.5
[1] "ricemath_interp_outside_grid"
[1] "outside_grid: "
```
The slopes are 3.5, 0, 0 and 5. `cubic_eval` gives the value at 1.5 on the second line. The point 5 is outside the knots, so the last two lines show the error. The next section tells you how to read it.
## Functions

Vectors are plain numeric vectors. Use one unit for all the knots (U) and one unit for all the values (V). A function returns a number or a numeric vector, and a rejected input stops with an error.

| Function | What it does |
|---|---|
| [`check_grid`](#checkgrid) | Tells you if a list of knots is good to use. Use it when the list comes from a file or a user. |
| [`check_values`](#checkvalues) | Tells you if a list of values is good to use with a list of knots. Use it before you give the values to a function. |
| [`find_interval`](#findinterval) | Tells you which piece of the knot list holds your point. Use it when you write your own code to pick a piece. |
| [`linear_eval`](#lineareval) | Gives you the value and the steepness of the line at one point, in one call. |
| [`linear_integral`](#linearintegral) | Tells you the area under the line between two points. Use it for a total, such as the distance when you know the speed. |
| [`cubic_eval`](#piecewisecubiceval) | Gives you the value, the slope and the bend of the curve at one point, in one call. |
| [`cubic_integral`](#piecewisecubicintegral) | Tells you the area under the curve between two points. |
| [`cubic_spline_slopes`](#cubicsplineslopes) | Makes the slopes of the smoothest curve through your points (a cubic spline: the curve bends without a jump in its slope or its bend). Use it for smooth data without noise. |
| [`periodic_spline_slopes`](#periodicsplineslopes) | Makes the slopes for data that repeat, such as the hour of the day or an angle. The curve joins smoothly where the data wrap around. |
| [`pchip_slopes`](#pchipslopes) | Makes slopes that never let the curve overshoot your data. Use it when the data only go up or only go down, such as a running total. |
| [`akima_slopes`](#akimaslopes) | Makes slopes that follow local changes of the data and are not pulled by a far point. Use it for data with a bump. |
| [`makima_slopes`](#makimaslopes) | Makes slopes like Akima, with less overshoot on flat parts. Use it for data with flat parts and bumps. |
| [`linear_values_sorted`](#linearvaluessorted) | Gives you the values of a `Linear` curve at many points that are already in order. |
| [`cubic_values_sorted`](#cubicvaluessorted) | Gives you the values of a `PiecewiseCubic` curve at many points that are already in order. |
| [`bilinear`](#bilinear) | Tells you the height of a surface at one point when you know the heights on a grid. It is simple and fast, and the surface has creases. |
| [`bicubic_slopes`](#bicubicslopes) | Makes the slopes that `bicubic` needs. Call it once for each grid. |
| [`bicubic`](#bicubic) | Tells you the height of a smooth surface at one point when you know the heights on a grid. Use it when a surface with creases is not good enough. |

### check_grid

**In plain words:** Tells you if a list of knots is good to use. Use it when the list comes from a file or a user.

- **Call:** `check_grid(x, min_points = 2)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | numeric vector | any unit U | the knots | at least `min_points`, finite, increasing |
| `min_points` | whole number | none | the least count of knots | 0 or more |

- **Result:** `TRUE` when the knots are good.
- **Errors:** an error of class `ricemath_interp_<kind>`; these kinds can happen:
  - `ricemath_interp_too_few_points`: There are fewer knots than the function needs. Give more knots.
  - `ricemath_interp_not_increasing`: A knot is not larger than the knot before it. Sort the knots and remove repeats.
  - `ricemath_interp_not_finite`: A number is NaN (not a number) or infinite. Replace or remove it.
- **Example:**

```r
x <- c(0, 1, 2, 3)
y <- c(1, 3, 2, 5)
check_grid(x)
```

```text

```

- **Method:** It checks the count, then that each knot is finite, then that the knots increase.

### check_values

**In plain words:** Tells you if a list of values is good to use with a list of knots. Use it before you give the values to a function.

- **Call:** `check_values(v)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `v` | numeric vector | any unit | the values to check | finite |

- **Result:** `TRUE` when every value is finite.
- **Errors:** an error of class `ricemath_interp_<kind>`; these kinds can happen:
  - `ricemath_interp_not_finite`: A number is NaN (not a number) or infinite. Replace or remove it.
- **Example:**

```r
x <- c(0, 1, 2, 3)
y <- c(1, 3, 2, 5)
check_values(y)
```

```text

```

- **Method:** It checks that each value is finite.

### find_interval

**In plain words:** Tells you which piece of the knot list holds your point. Use it when you write your own code to pick a piece.

- **Call:** `find_interval(x, t)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | numeric vector | any unit U | the knots | at least 2, finite, increasing |
| `t` | number | U | the point | finite |

- **Result:** The piece number, counted from zero (a whole number).
- **Errors:** an error of class `ricemath_interp_<kind>`; these kinds can happen:
  - `ricemath_interp_too_few_points`: There are fewer knots than the function needs. Give more knots.
  - `ricemath_interp_not_increasing`: A knot is not larger than the knot before it. Sort the knots and remove repeats.
  - `ricemath_interp_not_finite`: A number is NaN (not a number) or infinite. Replace or remove it.
- **Example:**

```r
x <- c(0, 1, 2, 3)
y <- c(1, 3, 2, 5)
find_interval(x, 1.5)
```

```text
[1] 1
```

- **Method:** A knot inside the list belongs to the piece on its right. A point outside the knots gets the first or last piece.

### Linear::eval

**In plain words:** Gives you the value and the steepness of the line at one point, in one call.

- **Call:** `linear_eval(x, y, t, extrapolate = "error")`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | numeric vector | any unit U | the knots | at least 2, finite, increasing |
| `y` | numeric vector | any unit V | the value at each knot | same length as `x`, finite |
| `t` | number | U | the point | finite |
| `extrapolate` | text | none | `"error"` or `"end_piece"` | default `"error"`: a point outside the knots is an error; `"end_piece"` continues the end piece |

- **Result:** One number in the unit of `y`: the value of the broken line at `t`. R gives the value only, not the slope.
- **Errors:** an error of class `ricemath_interp_<kind>`; these kinds can happen:
  - `ricemath_interp_too_few_points`: There are fewer knots than the function needs. Give more knots.
  - `ricemath_interp_not_increasing`: A knot is not larger than the knot before it. Sort the knots and remove repeats.
  - `ricemath_interp_not_finite`: A number is NaN (not a number) or infinite. Replace or remove it.
  - `ricemath_interp_length_mismatch`: Two vectors have different lengths, or `z` has the wrong size. Give matching sizes.
  - `ricemath_interp_invalid_input`: An input is not a number vector, or points are not in increasing order, or a point is NaN.
  - `ricemath_interp_outside_grid`: A point is outside the knots and `extrapolate` is "error". Move the point, or use "end_piece".
  - `ricemath_interp_out_of_range`: A result is too large for a double. Scale the data.
- **Example:**

```r
x <- c(0, 1, 2, 3)
y <- c(1, 3, 2, 5)
linear_eval(x, y, 1.5)
```

```text
[1] 2.5
```

- **Method:** It finds the piece of the point and walks along the straight line of that piece.

### Linear::integral

**In plain words:** Tells you the area under the line between two points. Use it for a total, such as the distance when you know the speed.

- **Call:** `linear_integral(x, y, a, b, extrapolate = "error")`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | numeric vector | any unit U | the knots | at least 2, finite, increasing |
| `y` | numeric vector | any unit V | the value at each knot | same length as `x`, finite |
| `a`, `b` | numbers | U | the limits of the integral | finite |
| `extrapolate` | text | none | `"error"` or `"end_piece"` | default `"error"`: a point outside the knots is an error; `"end_piece"` continues the end piece |

- **Result:** One number in the unit of `y` times the unit of `x`: the area under the broken line from `a` to `b`.
- **Errors:** an error of class `ricemath_interp_<kind>`; these kinds can happen:
  - `ricemath_interp_too_few_points`: There are fewer knots than the function needs. Give more knots.
  - `ricemath_interp_not_increasing`: A knot is not larger than the knot before it. Sort the knots and remove repeats.
  - `ricemath_interp_not_finite`: A number is NaN (not a number) or infinite. Replace or remove it.
  - `ricemath_interp_length_mismatch`: Two vectors have different lengths, or `z` has the wrong size. Give matching sizes.
  - `ricemath_interp_invalid_input`: An input is not a number vector, or points are not in increasing order, or a point is NaN.
  - `ricemath_interp_outside_grid`: A point is outside the knots and `extrapolate` is "error". Move the point, or use "end_piece".
  - `ricemath_interp_out_of_range`: A result is too large for a double. Scale the data.
- **Example:**

```r
x <- c(0, 1, 2, 3)
y <- c(1, 3, 2, 5)
linear_integral(x, y, 0, 3)
```

```text
[1] 8
```

- **Method:** It adds the area of each trapezoid between `a` and `b`.

### PiecewiseCubic::eval

**In plain words:** Gives you the value, the slope and the bend of the curve at one point, in one call.

- **Call:** `cubic_eval(x, y, d, t, extrapolate = "error")`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | numeric vector | any unit U | the knots | at least 2, finite, increasing |
| `y` | numeric vector | any unit V | the value at each knot | same length as `x`, finite |
| `d` | numeric vector | V per U | the slope at each knot | same length as `x`, finite |
| `t` | number | U | the point | finite |
| `extrapolate` | text | none | `"error"` or `"end_piece"` | default `"error"`: a point outside the knots is an error; `"end_piece"` continues the end piece |

- **Result:** One number in the unit of `y`: the value of the cubic curve at `t`. R gives the value only, not the slopes.
- **Errors:** an error of class `ricemath_interp_<kind>`; these kinds can happen:
  - `ricemath_interp_too_few_points`: There are fewer knots than the function needs. Give more knots.
  - `ricemath_interp_not_increasing`: A knot is not larger than the knot before it. Sort the knots and remove repeats.
  - `ricemath_interp_not_finite`: A number is NaN (not a number) or infinite. Replace or remove it.
  - `ricemath_interp_length_mismatch`: Two vectors have different lengths, or `z` has the wrong size. Give matching sizes.
  - `ricemath_interp_invalid_input`: An input is not a number vector, or points are not in increasing order, or a point is NaN.
  - `ricemath_interp_outside_grid`: A point is outside the knots and `extrapolate` is "error". Move the point, or use "end_piece".
  - `ricemath_interp_out_of_range`: A result is too large for a double. Scale the data.
- **Example:**

```r
x <- c(0, 1, 2, 3)
y <- c(1, 3, 2, 5)
d <- pchip_slopes(x, y)
cubic_eval(x, y, d, 1.5)
```

```text
[1] 2.5
```

- **Method:** It uses the cubic piece that matches the values and the slopes at the two ends of the piece.

### PiecewiseCubic::integral

**In plain words:** Tells you the area under the curve between two points.

- **Call:** `cubic_integral(x, y, d, a, b, extrapolate = "error")`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | numeric vector | any unit U | the knots | at least 2, finite, increasing |
| `y` | numeric vector | any unit V | the value at each knot | same length as `x`, finite |
| `d` | numeric vector | V per U | the slope at each knot | same length as `x`, finite |
| `a`, `b` | numbers | U | the limits of the integral | finite |
| `extrapolate` | text | none | `"error"` or `"end_piece"` | default `"error"`: a point outside the knots is an error; `"end_piece"` continues the end piece |

- **Result:** One number in the unit of `y` times the unit of `x`: the area under the cubic curve from `a` to `b`.
- **Errors:** an error of class `ricemath_interp_<kind>`; these kinds can happen:
  - `ricemath_interp_too_few_points`: There are fewer knots than the function needs. Give more knots.
  - `ricemath_interp_not_increasing`: A knot is not larger than the knot before it. Sort the knots and remove repeats.
  - `ricemath_interp_not_finite`: A number is NaN (not a number) or infinite. Replace or remove it.
  - `ricemath_interp_length_mismatch`: Two vectors have different lengths, or `z` has the wrong size. Give matching sizes.
  - `ricemath_interp_invalid_input`: An input is not a number vector, or points are not in increasing order, or a point is NaN.
  - `ricemath_interp_outside_grid`: A point is outside the knots and `extrapolate` is "error". Move the point, or use "end_piece".
  - `ricemath_interp_out_of_range`: A result is too large for a double. Scale the data.
- **Example:**

```r
x <- c(0, 1, 2, 3)
y <- c(1, 3, 2, 5)
d <- pchip_slopes(x, y)
cubic_integral(x, y, d, 0, 3)
```

```text
[1] 7.875
```

- **Method:** It integrates each cubic piece exactly.

### cubic_spline_slopes

**In plain words:** Makes the slopes of the smoothest curve through your points (a cubic spline: the curve bends without a jump in its slope or its bend). Use it for smooth data without noise.

- **Call:** `cubic_spline_slopes(x, y, end = "not_a_knot", left = 0, right = 0)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | numeric vector | any unit U | the knots | at least 2, finite, increasing |
| `y` | numeric vector | any unit V | the value at each knot | same length as `x`, finite |
| `end` | text | none | the rule at the ends: `"not_a_knot"`, `"natural"`, `"clamped"` or `"second_derivative"` | one of the four |
| `left`, `right` | numbers | V per U (clamped) or V per U squared (second_derivative) | the end values for the rules that need them | finite |

- **Result:** A numeric vector of `n` slopes in V per U, one for each knot.
- **Errors:** an error of class `ricemath_interp_<kind>`; these kinds can happen:
  - `ricemath_interp_too_few_points`: There are fewer knots than the function needs. Give more knots.
  - `ricemath_interp_not_increasing`: A knot is not larger than the knot before it. Sort the knots and remove repeats.
  - `ricemath_interp_not_finite`: A number is NaN (not a number) or infinite. Replace or remove it.
  - `ricemath_interp_length_mismatch`: Two vectors have different lengths, or `z` has the wrong size. Give matching sizes.
  - `ricemath_interp_out_of_range`: A result is too large for a double. Scale the data.
- **Example:**

```r
x <- c(0, 1, 2, 3)
y <- c(1, 3, 2, 5)
cubic_spline_slopes(x, y)
```

```text
[1]  5.8333333 -0.6666667 -0.1666667  7.3333333
```

- **Method:** It solves for the one smooth curve whose slope and bend have no jump at a knot.

### periodic_spline_slopes

**In plain words:** Makes the slopes for data that repeat, such as the hour of the day or an angle. The curve joins smoothly where the data wrap around.

- **Call:** `periodic_spline_slopes(x, y)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | numeric vector | any unit U | the knots | at least 2, finite, increasing |
| `y` | numeric vector | any unit V | the value at each knot | same length as `x`, finite; the first and the last value must be equal |

- **Result:** A numeric vector of `n` slopes in V per U, one for each knot.
- **Errors:** an error of class `ricemath_interp_<kind>`; these kinds can happen:
  - `ricemath_interp_too_few_points`: There are fewer knots than the function needs. Give more knots.
  - `ricemath_interp_not_increasing`: A knot is not larger than the knot before it. Sort the knots and remove repeats.
  - `ricemath_interp_not_finite`: A number is NaN (not a number) or infinite. Replace or remove it.
  - `ricemath_interp_length_mismatch`: Two vectors have different lengths, or `z` has the wrong size. Give matching sizes.
  - `ricemath_interp_out_of_range`: A result is too large for a double. Scale the data.
- **Example:**

```r
x <- c(0, 1, 2, 3)
y <- c(1, 3, 2, 1)
periodic_spline_slopes(x, y)
```

```text
[1]  1  1 -2  1
```

- **Method:** It solves for the smooth curve that repeats after the last knot.

### pchip_slopes

**In plain words:** Makes slopes that never let the curve overshoot your data. Use it when the data only go up or only go down, such as a running total.

- **Call:** `pchip_slopes(x, y)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | numeric vector | any unit U | the knots | at least 2, finite, increasing |
| `y` | numeric vector | any unit V | the value at each knot | same length as `x`, finite |

- **Result:** A numeric vector of `n` slopes in V per U, one for each knot.
- **Errors:** an error of class `ricemath_interp_<kind>`; these kinds can happen:
  - `ricemath_interp_too_few_points`: There are fewer knots than the function needs. Give more knots.
  - `ricemath_interp_not_increasing`: A knot is not larger than the knot before it. Sort the knots and remove repeats.
  - `ricemath_interp_not_finite`: A number is NaN (not a number) or infinite. Replace or remove it.
  - `ricemath_interp_length_mismatch`: Two vectors have different lengths, or `z` has the wrong size. Give matching sizes.
  - `ricemath_interp_out_of_range`: A result is too large for a double. Scale the data.
- **Example:**

```r
x <- c(0, 1, 2, 3)
y <- c(1, 3, 2, 5)
pchip_slopes(x, y)
```

```text
[1] 3.5 0.0 0.0 5.0
```

- **Method:** It picks slopes that never let the curve rise or fall where the data do not.

### akima_slopes

**In plain words:** Makes slopes that follow local changes of the data and are not pulled by a far point. Use it for data with a bump.

- **Call:** `akima_slopes(x, y)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | numeric vector | any unit U | the knots | at least 2, finite, increasing |
| `y` | numeric vector | any unit V | the value at each knot | same length as `x`, finite |

- **Result:** A numeric vector of `n` slopes in V per U, one for each knot.
- **Errors:** an error of class `ricemath_interp_<kind>`; these kinds can happen:
  - `ricemath_interp_too_few_points`: There are fewer knots than the function needs. Give more knots.
  - `ricemath_interp_not_increasing`: A knot is not larger than the knot before it. Sort the knots and remove repeats.
  - `ricemath_interp_not_finite`: A number is NaN (not a number) or infinite. Replace or remove it.
  - `ricemath_interp_length_mismatch`: Two vectors have different lengths, or `z` has the wrong size. Give matching sizes.
  - `ricemath_interp_out_of_range`: A result is too large for a double. Scale the data.
- **Example:**

```r
x <- c(0, 1, 2, 3)
y <- c(1, 3, 2, 5)
akima_slopes(x, y)
```

```text
[1] 3.5000000 0.7142857 0.7142857 5.0000000
```

- **Method:** It weighs the nearby secant slopes, so a far point does not pull the curve.

### makima_slopes

**In plain words:** Makes slopes like Akima, with less overshoot on flat parts. Use it for data with flat parts and bumps.

- **Call:** `makima_slopes(x, y)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | numeric vector | any unit U | the knots | at least 2, finite, increasing |
| `y` | numeric vector | any unit V | the value at each knot | same length as `x`, finite |

- **Result:** A numeric vector of `n` slopes in V per U, one for each knot.
- **Errors:** an error of class `ricemath_interp_<kind>`; these kinds can happen:
  - `ricemath_interp_too_few_points`: There are fewer knots than the function needs. Give more knots.
  - `ricemath_interp_not_increasing`: A knot is not larger than the knot before it. Sort the knots and remove repeats.
  - `ricemath_interp_not_finite`: A number is NaN (not a number) or infinite. Replace or remove it.
  - `ricemath_interp_length_mismatch`: Two vectors have different lengths, or `z` has the wrong size. Give matching sizes.
  - `ricemath_interp_out_of_range`: A result is too large for a double. Scale the data.
- **Example:**

```r
x <- c(0, 1, 2, 3)
y <- c(1, 3, 2, 5)
makima_slopes(x, y)
```

```text
[1] 2.8076923 0.3043478 0.1200000 4.1111111
```

- **Method:** It is the Akima rule with a change that gives less overshoot on flat parts.

### linear_values_sorted

**In plain words:** Gives you the values of a `Linear` curve at many points that are already in order.

- **Call:** `linear_values_sorted(x, y, t, extrapolate = "error")`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | numeric vector | any unit U | the knots | at least 2, finite, increasing |
| `y` | numeric vector | any unit V | the value at each knot | same length as `x`, finite |
| `t` | numeric vector | U | the points | finite, in increasing order (repeats are allowed) |
| `extrapolate` | text | none | `"error"` or `"end_piece"` | default `"error"`: a point outside the knots is an error; `"end_piece"` continues the end piece |

- **Result:** A numeric vector with one value for each point of `t`, in the unit of `y`.
- **Errors:** an error of class `ricemath_interp_<kind>`; these kinds can happen:
  - `ricemath_interp_too_few_points`: There are fewer knots than the function needs. Give more knots.
  - `ricemath_interp_not_increasing`: A knot is not larger than the knot before it. Sort the knots and remove repeats.
  - `ricemath_interp_not_finite`: A number is NaN (not a number) or infinite. Replace or remove it.
  - `ricemath_interp_length_mismatch`: Two vectors have different lengths, or `z` has the wrong size. Give matching sizes.
  - `ricemath_interp_invalid_input`: An input is not a number vector, or points are not in increasing order, or a point is NaN.
  - `ricemath_interp_outside_grid`: A point is outside the knots and `extrapolate` is "error". Move the point, or use "end_piece".
  - `ricemath_interp_out_of_range`: A result is too large for a double. Scale the data.
- **Example:**

```r
x <- c(0, 1, 2, 3)
y <- c(1, 3, 2, 5)
linear_values_sorted(x, y, c(0.5, 1.5, 2.5))
```

```text
[1] 2.0 2.5 3.5
```

- **Method:** It walks along the knots once, so the time grows with the knots plus the points.

### cubic_values_sorted

**In plain words:** Gives you the values of a `PiecewiseCubic` curve at many points that are already in order.

- **Call:** `cubic_values_sorted(x, y, d, t, extrapolate = "error")`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | numeric vector | any unit U | the knots | at least 2, finite, increasing |
| `y` | numeric vector | any unit V | the value at each knot | same length as `x`, finite |
| `d` | numeric vector | V per U | the slope at each knot | same length as `x`, finite |
| `t` | numeric vector | U | the points | finite, in increasing order (repeats are allowed) |
| `extrapolate` | text | none | `"error"` or `"end_piece"` | default `"error"`: a point outside the knots is an error; `"end_piece"` continues the end piece |

- **Result:** A numeric vector with one value for each point of `t`, in the unit of `y`.
- **Errors:** an error of class `ricemath_interp_<kind>`; these kinds can happen:
  - `ricemath_interp_too_few_points`: There are fewer knots than the function needs. Give more knots.
  - `ricemath_interp_not_increasing`: A knot is not larger than the knot before it. Sort the knots and remove repeats.
  - `ricemath_interp_not_finite`: A number is NaN (not a number) or infinite. Replace or remove it.
  - `ricemath_interp_length_mismatch`: Two vectors have different lengths, or `z` has the wrong size. Give matching sizes.
  - `ricemath_interp_invalid_input`: An input is not a number vector, or points are not in increasing order, or a point is NaN.
  - `ricemath_interp_outside_grid`: A point is outside the knots and `extrapolate` is "error". Move the point, or use "end_piece".
  - `ricemath_interp_out_of_range`: A result is too large for a double. Scale the data.
- **Example:**

```r
x <- c(0, 1, 2, 3)
y <- c(1, 3, 2, 5)
d <- pchip_slopes(x, y)
cubic_values_sorted(x, y, d, c(0.5, 1.5, 2.5))
```

```text
[1] 2.4375 2.5000 2.8750
```

- **Method:** It walks along the knots once, so the time grows with the knots plus the points.

### bilinear

**In plain words:** Tells you the height of a surface at one point when you know the heights on a grid. It is simple and fast, and the surface has creases.

- **Call:** `bilinear(x, y, z, px, py, extrapolate = "error")`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | numeric vector | any unit U | the knots of the first direction | at least 2, finite, increasing |
| `y` | numeric vector | any unit | the knots of the second direction | at least 2, finite, increasing |
| `z` | numeric matrix | any unit Z | the values: row i is x number i, column j is y number j | `length(x)` rows, `length(y)` columns, finite |
| `px`, `py` | numbers | grid units | the point: x, then y | finite |
| `extrapolate` | text | none | `"error"` or `"end_piece"` | default `"error"`: a point outside the knots is an error; `"end_piece"` continues the end piece |

- **Result:** One number in the unit of `z`: the value at the point. R gives the value only, not the slopes.
- **Errors:** an error of class `ricemath_interp_<kind>`; these kinds can happen:
  - `ricemath_interp_too_few_points`: There are fewer knots than the function needs. Give more knots.
  - `ricemath_interp_not_increasing`: A knot is not larger than the knot before it. Sort the knots and remove repeats.
  - `ricemath_interp_not_finite`: A number is NaN (not a number) or infinite. Replace or remove it.
  - `ricemath_interp_length_mismatch`: Two vectors have different lengths, or `z` has the wrong size. Give matching sizes.
  - `ricemath_interp_invalid_input`: An input is not a number vector, or points are not in increasing order, or a point is NaN.
  - `ricemath_interp_outside_grid`: A point is outside the knots and `extrapolate` is "error". Move the point, or use "end_piece".
  - `ricemath_interp_out_of_range`: A result is too large for a double. Scale the data.
- **Example:**

```r
x <- c(0, 1, 2)
y <- c(0, 1, 2)
z <- outer(x, y)
bilinear(x, y, z, 0.5, 1.5)
```

```text
[1] 0.75
```

- **Method:** It mixes the four corner values of the cell of the point with straight-line weights.

### bicubic_slopes

**In plain words:** Makes the slopes that `bicubic` needs. Call it once for each grid.

- **Call:** `bicubic_slopes(x, y, z)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | numeric vector | any unit U | the knots of the first direction | at least 2, finite, increasing |
| `y` | numeric vector | any unit | the knots of the second direction | at least 2, finite, increasing |
| `z` | numeric matrix | any unit Z | the values: row i is x number i, column j is y number j | `length(x)` rows, `length(y)` columns, finite |

- **Result:** A numeric vector of `3*nx*ny` slopes. Give it to `bicubic`.
- **Errors:** an error of class `ricemath_interp_<kind>`; these kinds can happen:
  - `ricemath_interp_too_few_points`: There are fewer knots than the function needs. Give more knots.
  - `ricemath_interp_not_increasing`: A knot is not larger than the knot before it. Sort the knots and remove repeats.
  - `ricemath_interp_not_finite`: A number is NaN (not a number) or infinite. Replace or remove it.
  - `ricemath_interp_length_mismatch`: Two vectors have different lengths, or `z` has the wrong size. Give matching sizes.
  - `ricemath_interp_out_of_range`: A result is too large for a double. Scale the data.
- **Example:**

```r
x <- c(0, 1, 2)
y <- c(0, 1, 2)
z <- outer(x, y)
length(bicubic_slopes(x, y, z))
```

```text
[1] 27
```

- **Method:** It makes the slopes in x, in y, and the cross slope at every grid point.

### bicubic

**In plain words:** Tells you the height of a smooth surface at one point when you know the heights on a grid. Use it when a surface with creases is not good enough.

- **Call:** `bicubic(x, y, z, slopes, px, py, extrapolate = "error")`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | numeric vector | any unit U | the knots of the first direction | at least 2, finite, increasing |
| `y` | numeric vector | any unit | the knots of the second direction | at least 2, finite, increasing |
| `z` | numeric matrix | any unit Z | the values: row i is x number i, column j is y number j | `length(x)` rows, `length(y)` columns, finite |
| `slopes` | numeric vector | Z per grid unit | the result of `bicubic_slopes` for the same grid | `3*nx*ny` numbers |
| `px`, `py` | numbers | grid units | the point: x, then y | finite |
| `extrapolate` | text | none | `"error"` or `"end_piece"` | default `"error"`: a point outside the knots is an error; `"end_piece"` continues the end piece |

- **Result:** One number in the unit of `z`: the value at the point. R gives the value only, not the slopes.
- **Errors:** an error of class `ricemath_interp_<kind>`; these kinds can happen:
  - `ricemath_interp_too_few_points`: There are fewer knots than the function needs. Give more knots.
  - `ricemath_interp_not_increasing`: A knot is not larger than the knot before it. Sort the knots and remove repeats.
  - `ricemath_interp_not_finite`: A number is NaN (not a number) or infinite. Replace or remove it.
  - `ricemath_interp_length_mismatch`: Two vectors have different lengths, or `z` has the wrong size. Give matching sizes.
  - `ricemath_interp_invalid_input`: An input is not a number vector, or points are not in increasing order, or a point is NaN.
  - `ricemath_interp_outside_grid`: A point is outside the knots and `extrapolate` is "error". Move the point, or use "end_piece".
  - `ricemath_interp_out_of_range`: A result is too large for a double. Scale the data.
- **Example:**

```r
x <- c(0, 1, 2)
y <- c(0, 1, 2)
z <- outer(x, y)
s <- bicubic_slopes(x, y, z)
bicubic(x, y, z, s, 0.5, 1.5)
```

```text
[1] 0.75
```

- **Method:** It builds a cubic patch from the values and the slopes at the four corners of the cell.

Not in this language: Linear::new, Linear::value, Linear::derivative, PiecewiseCubic::new, PiecewiseCubic::value, PiecewiseCubic::derivative, PiecewiseCubic::second_derivative

R has no curve object and no function that returns a value with its slopes. Use `linear_eval`, `cubic_eval` and the `*_values_sorted` functions for values, and compute a slope from `cubic_spline_slopes`, `pchip_slopes`, `akima_slopes` or `makima_slopes`. Single precision is not offered: all numbers are double precision.

## Rational interpolation without poles

**In plain words:** A Floater-Hormann curve passes through your points and has no pole, for any spacing of the points. Make the weights once from the knots `x` (strictly increasing, in one unit) and the degree `d` (a whole number from 0 to n - 1; 3 is a good start). Then read the value or the first derivative at a point `t` (the unit of `x`). The value has the unit of `y`; the derivative has the unit of `y` per unit of `x`; the weights have no unit. A point `t` outside the knots is an `outside_grid` error unless you ask to extrapolate; `d` above n - 1 or vectors of different length are errors too.

| Call | Result |
|---|---|
| `floater_hormann_weights(x, d)` | numeric vector of n weights |
| `barycentric_rational_eval(x, y, w, t, extrapolate = "error")` | the value at `t` |
| `barycentric_rational_derivative(x, y, w, t, extrapolate = "error")` | the first derivative at `t` |
| `floater_hormann(x, y, d, t, extrapolate = "error")` | the value at `t`, weights made inside |

[1] 6.25
```r
library(ricemathinterp)
print(round(floater_hormann(0:4, c(0, 1, 4, 9, 16), 4, 2.5), 9))
```

**Example:**

`extrapolate` is `"error"` or `"end_piece"` as in the other R functions. Doubles only; a single-precision call is not offered in R, which has no single type.

```text
Errors are R conditions of the classes `ricemath_interp_outside_grid` and `ricemath_interp_error`. The tests are in `r/tests/testthat/test-rational.R`.
```

## More functions in plain words

All of these stop with an error of class `ricemath_interp_error` when an input is not valid (see Errors).

- **AAA rational approximation:** `aaa_fit(z, f, tolerance, max_degree)` gives a `fit`; `aaa_eval(fit, x)` gives the value.
- **Finite-difference weights:** `fd_weights(x0, nodes, order)`, `fd_weights_all_orders(x0, nodes, max_order)` (one row for each order), `fd_stencil_uniform(order, accuracy, kind)`, `noise_gain(weights)`.
- **Derivatives of sampled data:** `derivative_sampled(x, y, order, points)` and `derivative_at(x, y, xq, order, points)`. With an uncertainty for each `y`: `derivative_sampled_u` and `derivative_at_u`.
- **Values with an uncertainty:** `linear_u`, `cubic_u`, `pchip_u` and `akima_u` give `c(value, uncertainty)`. `linear_u_cov` and `cubic_u_cov` take a covariance matrix. `linear_u_xq`, `cubic_u_xq`, `pchip_u_xq` and `akima_u_xq` also take the uncertainty of the point. `pchip_u` and `akima_u` set the attribute `rule_switch`.
- **Covariance and influence:** `covariance_between_linear`, `covariance_between_cubic`, `influence_weights_linear`, `influence_weights_cubic`.
- **Grids in 3 and more dimensions:** `linear_nd`, `linear_nd_grad`, `nearest_nd` (axes as a list, `z` as an array), `linear3`, `tricubic_slopes`, `tricubic`. `outside` is "error", "edge" or "extend".
- **Scattered points:** `rbf_fit`, `rbf_value` (kernel "thin_plate", "cubic", "gaussian" or "multiquadric") and `idw_value`. Points are a matrix with one row for each point.
- The `_f32` forms of the C library are not in R, because R numbers are double precision.

## Errors

A rejected input stops with a condition of class `c("ricemath_interp_<kind>", "ricemath_interp_error", "error", "condition")`. Catch it with `tryCatch`. The condition has these fields:

- `code`: the number of the C status.
- `kind`: the number of the kind.
- `name`: the name of the kind, the same as the end of the first class.
- `field`: the input that caused the error, such as `x` or `t`. It can be empty.
- `reason`: a short sentence.

The kinds are `too_few_points`, `not_increasing`, `not_finite`, `length_mismatch`, `buffer_too_short`, `invalid_input`, `outside_grid`, `out_of_range`, `null_pointer`, `panic` and `unknown_error`. This program catches one and reads its fields:

```r
library(ricemathinterp)
r <- tryCatch(check_grid(c(0, 0, 1)), error = function(e) e)
print(class(r)[1])
print(r$field)
print(inherits(r, "ricemath_interp_error"))
```

```text
[1] "ricemath_interp_not_increasing"
[1] "x"
[1] TRUE
```

## Release notes

- Version 0.1.1 has this page. The functions and their results did not change.

## Help

Open an issue at [https://github.com/ricemath/ricemath-interp/issues](https://github.com/ricemath/ricemath-interp/issues).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-interp/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-interp/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
