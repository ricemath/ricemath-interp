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

### `bspline_interpolate`

**In plain words:** Fits a smooth curve of any degree 0 to 7 through your points and gives the knots and the coefficients of the curve.

**Call:** `bspline_interpolate(x, y, k)`

**Inputs:**

- `x`: the points, at least `k + 1`, finite, increasing; any unit.
- `y`: the known values, one for each point.
- `k`: the degree, 0 to 7.
- `t`: output, `n + k + 1` knots.
- `c`: output, `n` coefficients, in the unit of `y`.

**Result:** Returns a numeric result or a list of numeric vectors (see the call and the text below).

**Errors:** The call fails, with the error of the Errors section of this page, when the data are wrong, `k` is above 7, a slice has the wrong length, or the system is singular.

### `bspline_interpolate_end`

**In plain words:** Like [bspline_interpolate](#bspline_interpolate), with the end rule of your choice: not-a-knot, natural or clamped.

**Call:** `bspline_interpolate_end(x, y, k, end = "not_a_knot", left = numeric(0)`

**Inputs:**

- `end`: `BsplineEnd::NotAKnot`, `Natural` or `Clamped { left, right }`.
- `t`: output, `n + k + 1` knots (not-a-knot) or `n + 2k`.
- `c`: output, `n` or `n + k - 1` coefficients.

**Result:** Returns a numeric result or a list of numeric vectors (see the call and the text below).

**Errors:** The call fails, with the error of the Errors section of this page, when as [bspline_interpolate](#bspline_interpolate), the degree is even with natural or clamped ends, or `left` or `right` has the wrong length.

### `bspline_interpolate_knots`

**In plain words:** Fits a curve through your points when you choose the knots.

**Call:** `bspline_interpolate_knots(t, x, y, k)`

**Inputs:**

- The arguments are in the call above.

**Result:** Returns a numeric result or a list of numeric vectors (see the call and the text below).

**Errors:** The call fails, with the error of the Errors section of this page, when the knots or points are wrong, a slice has the wrong length, or the conditions fail.

### `bspline_least_squares`

**In plain words:** Fits a curve with the knots that you give to many noisy points, with no need to pass through them.

**Call:** `bspline_least_squares(t, x, y, k)`

**Inputs:**

- `t`: the knots; `x`, `y`: at least `n` points and values; `k`.

**Result:** Returns a numeric result or a list of numeric vectors (see the call and the text below).

**Errors:** The call fails, with the error of the Errors section of this page, when there are fewer points than coefficients, the data are wrong or do not meet the Schoenberg-Whitney conditions.

### `bspline_value`

**In plain words:** Gives the value of a B-spline curve at a point.

**Call:** `bspline_value(t, c, k, x)`

**Inputs:**

- `t`: the knots, `n + k + 1`, never decreasing.
- `c`: `n` coefficients.
- `k`: the degree, 0 to 7.
- `x`: the point, inside `[t_k, t_n]`.

**Result:** Returns a numeric result or a list of numeric vectors (see the call and the text below). The value, in the unit of `c`.

**Errors:** The call fails, with the error of the Errors section of this page, when the knots, the coefficients or the point are wrong, or the point is outside the knots.

### `bspline_derivative`

**In plain words:** Gives the value or a derivative of any order of a B-spline curve, and can go outside the knots.

**Call:** `bspline_derivative(t, c, k, x, order, extrapolate = "error")`

**Inputs:**

- `t`, `c`, `k`, `x`: as for [bspline_value](#bspline_value).
- `order`: the order of the derivative.
- `ext`: `Extrapolate::Error` or `EndPiece`.

**Result:** Returns a numeric result or a list of numeric vectors (see the call and the text below). The derivative, in the unit of `c` divided by the unit of `x` to the power `order`.

**Errors:** The call fails, with the error of the Errors section of this page, when as [bspline_value](#bspline_value); the point is outside only with `Extrapolate::Error`.

### `bspline_integral`

**In plain words:** Gives the area under a B-spline curve between two points.

**Call:** `bspline_integral(t, c, k, a, b)`

**Inputs:**

- `t`, `c`, `k`: as for [bspline_value](#bspline_value).
- `a`, `b`: the limits, inside `[t_k, t_n]`.

**Result:** Returns a numeric result or a list of numeric vectors (see the call and the text below). The integral, in the unit of `c` times the unit of `x`.

**Errors:** The call fails, with the error of the Errors section of this page, when the knots, the coefficients or a limit are wrong, or a limit is outside the knots.

### `bspline_insert_knot`

**In plain words:** Adds one knot to a curve without changing the curve.

**Call:** `bspline_insert_knot(t, c, k, x)`

**Inputs:**

- `t`, `c`, `k`: the curve.
- `x`: the new knot, inside `[t_k, t_n]`, at most `k` times in `t` already.
- `t_out`, `c_out`: outputs, one longer than `t` and `c`.

**Result:** Returns a numeric result or a list of numeric vectors (see the call and the text below).

**Errors:** The call fails, with the error of the Errors section of this page, when an input is wrong, a length is wrong, or the knot occurs `k + 1` times already.

### `bspline_basis`

**In plain words:** Gives the `k + 1` basis functions that are not zero at a point.

**Call:** `bspline_basis(t, k, x)`

**Inputs:**

- The arguments are in the call above.

**Result:** Returns a numeric result or a list of numeric vectors (see the call and the text below). The span index.

**Errors:** The call fails, with the error of the Errors section of this page, when the knots or the point are wrong, the point is outside, or `out` is too short.

### `bspline_basis_derivs`

**In plain words:** Gives the derivatives of the basis functions that are not zero at a point.

**Call:** `bspline_basis_derivs(t, k, x, order)`

**Inputs:**

- The arguments are in the call above.

**Result:** Returns a numeric result or a list of numeric vectors (see the call and the text below). The span index.

**Errors:** The call fails, with the error of the Errors section of this page, when as [bspline_basis](#bspline_basis), or `order` is above `k`.

### `smoothing_spline_lambda`

**In plain words:** Fits a smooth curve to noisy points for a smoothing number `lambda` that you give.

**Call:** `smoothing_spline_lambda(x, y, lambda, w = NULL)`

**Inputs:**

- The arguments are in the call above.

**Result:** Returns a numeric result or a list of numeric vectors (see the call and the text below). `lambda`, the effective degrees of freedom `edf` (between 2 and `n`) and the weighted squared error `sse`, read with `.lambda()`, `.edf()` and `.sse()`.

**Errors:** The call fails, with the error of the Errors section of this page, when there are fewer than 3 points, the points are not in order or not finite, a length is wrong, a weight is 0 or less, `lambda` is negative or not finite, the work buffer is too short, or the number is too large for the number type.

### `smoothing_spline_sse`

**In plain words:** Fits a smooth curve whose squared error from the points is a size that you give.

**Call:** `smoothing_spline_sse(x, y, target, w = NULL)`

**Inputs:**

- The same as [smoothing_spline_lambda](#smoothing_spline_lambda), but `target` instead of `lambda`: the weighted squared error, above 0 and below that of the least-squares line.

**Result:** Returns a numeric result or a list of numeric vectors (see the call and the text below). The same as [smoothing_spline_lambda](#smoothing_spline_lambda); `sse` equals `target` to about 9 digits.

**Errors:** The call fails, with the error of the Errors section of this page, when the same as [smoothing_spline_lambda](#smoothing_spline_lambda), or `target` is 0 or less, not finite, as large as the error of a straight line, or smaller than the error at the smallest `lambda` of the search.

### `smoothing_spline_gcv`

**In plain words:** Fits a smooth curve and picks the smoothing number `lambda` for you from the data.

**Call:** `smoothing_spline_gcv(x, y, w = NULL)`

**Inputs:**

- The same as [smoothing_spline_lambda](#smoothing_spline_lambda) without `lambda`.

**Result:** Returns a numeric result or a list of numeric vectors (see the call and the text below). The same as [smoothing_spline_lambda](#smoothing_spline_lambda), with the `lambda` found.

**Errors:** The call fails, with the error of the Errors section of this page, when the same as [smoothing_spline_lambda](#smoothing_spline_lambda), apart from `lambda`.

### `linear_nd`

**In plain words:** Tells you the value of a table with 1 to 8 axes at one point, with straight-line steps.

**Call:** `linear_nd(axes, z, p, outside = "error")`

**Inputs:**

- `axes`: one list of knots for each axis (1 to 8 axes), each with at least 2 finite, increasing knots; any unit.
- `z`: the values, one for each grid point, all finite. The last axis varies fastest: with 3 axes, `z[(i * n1 + j) * n2 + k]` is the value at `(axes[0][i], axes[1][j], axes[2][k])`.
- `p`: the point, one coordinate for each axis, finite.
- `outside`: what to do for a point outside the grid: `Outside::Error` (give an error), `Outside::Edge` (use the edge value) or `Outside::Extend` (continue the end cell).

**Result:** Returns a numeric result or a list of numeric vectors (see the call and the text below). One number: the value, in the unit of `z`.

**Errors:** The call fails, with the error of the Errors section of this page, when the number of axes is not 1 to 8, `axes` or `z` is wrong, `p` has the wrong length or is not finite, `p` is outside the grid and the rule is `Outside::Error`, or the result is too large for the number type.

### `linear_nd_grad`

**In plain words:** The same as `linear_nd`, and it also gives the slope along each axis.

**Call:** `linear_nd_grad(axes, z, p, outside = "error")`

**Inputs:**

- `axes`: one list of knots for each axis (1 to 8 axes), each with at least 2 finite, increasing knots; any unit.
- `z`: the values, one for each grid point, all finite. The last axis varies fastest: with 3 axes, `z[(i * n1 + j) * n2 + k]` is the value at `(axes[0][i], axes[1][j], axes[2][k])`.
- `p`: the point, one coordinate for each axis, finite.
- `outside`: what to do for a point outside the grid: `Outside::Error` (give an error), `Outside::Edge` (use the edge value) or `Outside::Extend` (continue the end cell).
- `grad`: the output, one number for each axis.

**Result:** Returns a numeric result or a list of numeric vectors (see the call and the text below).

**Errors:** The call fails, with the error of the Errors section of this page, when `grad` has the wrong length, or `axes` or `z` is wrong, `p` has the wrong length or is not finite, `p` is outside the grid and the rule is `Outside::Error`, or the result is too large for the number type.

### `linear3`

**In plain words:** Tells you the value of a 3-D table at one point, with the three slopes.

**Call:** `linear3(x, y, w, z, p, outside = "error")`

**Inputs:**

- `x`, `y`, `w`: the knots of the three axes.
- `z`: the values, one for each grid point, all finite. The last axis varies fastest: with 3 axes, `z[(i * n1 + j) * n2 + k]` is the value at `(axes[0][i], axes[1][j], axes[2][k])`.
- `p`: the point `[x, y, w]`.
- `outside`: what to do for a point outside the grid: `Outside::Error` (give an error), `Outside::Edge` (use the edge value) or `Outside::Extend` (continue the end cell).

**Result:** Returns a numeric result or a list of numeric vectors (see the call and the text below). Four numbers: the value, then the slopes along `x`, `y` and `w`.

**Errors:** The call fails, with the error of the Errors section of this page, when `axes` or `z` is wrong, `p` has the wrong length or is not finite, `p` is outside the grid and the rule is `Outside::Error`, or the result is too large for the number type.

### `nearest_nd`

**In plain words:** Gives the value of the grid point that is nearest to your point.

**Call:** `nearest_nd(axes, z, p, outside = "error")`

**Inputs:**

- `axes`: one list of knots for each axis (1 to 8 axes), each with at least 2 finite, increasing knots; any unit.
- `z`: the values, one for each grid point, all finite. The last axis varies fastest: with 3 axes, `z[(i * n1 + j) * n2 + k]` is the value at `(axes[0][i], axes[1][j], axes[2][k])`.
- `p`: the point, one coordinate for each axis, finite.
- `outside`: what to do for a point outside the grid: `Outside::Error` (give an error), `Outside::Edge` (use the edge value) or `Outside::Extend` (continue the end cell). With `Edge` and `Extend` the edge knot is used.

**Result:** Returns a numeric result or a list of numeric vectors (see the call and the text below). One number: a value of `z`.

**Errors:** The call fails, with the error of the Errors section of this page, when the number of axes is not 1 to 8, `axes` or `z` is wrong, `p` has the wrong length or is not finite, `p` is outside the grid and the rule is `Outside::Error`, or the result is too large for the number type.

### `tricubic_slopes`

**In plain words:** Makes the slopes that `tricubic` needs. Call it once for each grid.

**Call:** `tricubic_slopes(x, y, w, z)`

**Inputs:**

- `x`, `y`, `w`: the knots of the three axes, at least 2 each.
- `z`: the values, one for each grid point, all finite. The last axis varies fastest: with 3 axes, `z[(i * n1 + j) * n2 + k]` is the value at `(axes[0][i], axes[1][j], axes[2][k])`.
- `slopes`: the output, exactly `tricubic_slopes_len(nx, ny, nw)` numbers, 7 blocks in the order above.

**Result:** Returns a numeric result or a list of numeric vectors (see the call and the text below).

**Errors:** The call fails, with the error of the Errors section of this page, when an axis or `z` is wrong, `work` is too short, `slopes` has the wrong length, or a slope is too large for the number type.

### `tricubic`

**In plain words:** Tells you the value of a smooth 3-D function at one point, with the three slopes.

**Call:** `tricubic(x, y, w, z, slopes, p, outside = "error")`

**Inputs:**

- `x`, `y`, `w`: the knots of the three axes.
- `z`: the values, one for each grid point, all finite. The last axis varies fastest: with 3 axes, `z[(i * n1 + j) * n2 + k]` is the value at `(axes[0][i], axes[1][j], axes[2][k])`.
- `slopes`: the numbers made by `tricubic_slopes` for the same grid.
- `p`: the point `[x, y, w]`.
- `outside`: what to do for a point outside the grid: `Outside::Error` (give an error), `Outside::Edge` (use the edge value) or `Outside::Extend` (continue the end cell).

**Result:** Returns a numeric result or a list of numeric vectors (see the call and the text below). Four numbers: the value, then the slopes along `x`, `y` and `w`.

**Errors:** The call fails, with the error of the Errors section of this page, when `axes` or `z` is wrong, `p` has the wrong length or is not finite, `p` is outside the grid and the rule is `Outside::Error`, or the result is too large for the number type. It also fails when `slopes` has the wrong length.

### `rbf_fit`

**In plain words:** Fits a smooth surface to scattered points and stores its numbers in `coef`.

**Call:** `rbf_fit(pts, y, kernel = "cubic", shape = 1, smoothing = 0)`

**Inputs:**

- `kernel`: the kernel.
- `dim`: 1, 2 or 3.
- `pts`: the coordinates, `n * dim` numbers, one point after the other.
- `y`: the `n` values.
- `shape`: for `Gaussian` and `Multiquadric`, a number above 0 (1 / length). The other kernels ignore it.
- `smoothing`: 0 or more. 0 makes the surface pass through every point; a larger number smooths it.
- `coef`: the output, `rbf_coef_len` numbers.

**Result:** Returns a numeric result or a list of numeric vectors (see the call and the text below). An estimate of the condition number. A large number means the result is less exact.

**Errors:** The call fails, with the error of the Errors section of this page, when `dim`, `shape` or `smoothing` is out of range, a number is not finite, a slice has the wrong length, two points are equal (the error names both), or the system is too badly conditioned for a safe answer.

### `rbf_value`

**In plain words:** Tells you the value of a fitted surface at one point.

**Call:** `rbf_value(pts, coef, p, kernel = "cubic", shape = 1)`

**Inputs:**

- `kernel`, `dim`, `pts`, `shape`: the same as for `rbf_fit`.
- `coef`: the numbers that `rbf_fit` made.
- `p`: the point, `dim` numbers.

**Result:** Returns a numeric result or a list of numeric vectors (see the call and the text below). One number, in the unit of `y`. Outside the points the surface is extended and can be far from the truth.

**Errors:** The call fails, with the error of the Errors section of this page, when `dim`, `shape`, `p` or `coef` is wrong, a number is not finite, or the result is too large for the number type.

### `idw_value`

**In plain words:** Tells you a value between scattered points by averaging them, near points counting more.

**Call:** `idw_value(pts, y, p, power = 2L)`

**Inputs:**

- `dim`: 1, 2 or 3.
- `pts`, `y`: the points and values.
- `power`: a whole number of 1 or more; 2 is usual.
- `p`: the point.

**Result:** Returns a numeric result or a list of numeric vectors (see the call and the text below). One number between the smallest and the largest `y`. At a data point it is that value.

**Errors:** The call fails, with the error of the Errors section of this page, when `dim`, `power` or `p` is wrong, there is no point, a number is not finite, or a slice has the wrong length.

### `influence_weights_linear`

**In plain words:** Tells you how much each table point counts in a linearly interpolated value.

**Call:** `influence_weights_linear(x, xq)`

**Inputs:**

- The arguments are in the call above.

**Result:** Returns a numeric result or a list of numeric vectors (see the call and the text below).

**Errors:** The call fails, with the error of the Errors section of this page, when the grid is wrong, a slice has the wrong length or is too short, a number is not finite, an uncertainty is negative, or `xq` is outside the grid.

### `influence_weights_cubic`

**In plain words:** Tells you how much each table point counts in a cubic spline value.

**Call:** `influence_weights_cubic(x, xq, end = "not_a_knot", left = 0, right = 0)`

**Inputs:**

- The arguments are in the call above.

**Result:** Returns a numeric result or a list of numeric vectors (see the call and the text below).

**Errors:** The call fails, with the error of the Errors section of this page, when the grid is wrong, a slice has the wrong length or is too short, a number is not finite, an uncertainty is negative, or `xq` is outside the grid.

### `linear_u`

**In plain words:** Gives the linearly interpolated value and its uncertainty from the uncertainty of each table point.

**Call:** `linear_u(x, y, u_y, xq)`

**Inputs:**

- The arguments are in the call above.

**Result:** Returns a numeric result or a list of numeric vectors (see the call and the text below). A pair `(value, u)` in the unit of `y`.

**Errors:** The call fails, with the error of the Errors section of this page, when the grid is wrong, a slice has the wrong length or is too short, a number is not finite, an uncertainty is negative, or `xq` is outside the grid.

### `linear_u_cov`

**In plain words:** The same as `linear_u`, for table points whose errors are correlated.

**Call:** `linear_u_cov(x, y, cov, xq)`

**Inputs:**

- The arguments are in the call above.

**Result:** Returns a numeric result or a list of numeric vectors (see the call and the text below). A pair `(value, u)` in the unit of `y`.

**Errors:** The call fails, with the error of the Errors section of this page, when the grid is wrong, a slice has the wrong length or is too short, a number is not finite, an uncertainty is negative, or `xq` is outside the grid.

### `linear_u_xq`

**In plain words:** The same as `linear_u`, when the query point has an uncertainty too.

**Call:** `linear_u_xq(x, y, u_y, xq, u_xq)`

**Inputs:**

- The arguments are in the call above.

**Result:** Returns a numeric result or a list of numeric vectors (see the call and the text below). A pair `(value, u)` in the unit of `y`.

**Errors:** The call fails, with the error of the Errors section of this page, when the grid is wrong, a slice has the wrong length or is too short, a number is not finite, an uncertainty is negative, or `xq` is outside the grid.

### `covariance_between_linear`

**In plain words:** Gives the covariance of two linearly interpolated values from one table.

**Call:** `covariance_between_linear(x, u_y, xq1, xq2)`

**Inputs:**

- The arguments are in the call above.

**Result:** Returns a numeric result or a list of numeric vectors (see the call and the text below). One number: the covariance (unit of `y` squared).

**Errors:** The call fails, with the error of the Errors section of this page, when the grid is wrong, a slice has the wrong length or is too short, a number is not finite, an uncertainty is negative, or `xq` is outside the grid.

### `cubic_u`

**In plain words:** Gives the cubic spline value and its uncertainty from the uncertainty of each table point.

**Call:** `cubic_u(x, y, u_y, xq, end = "not_a_knot", left = 0, right = 0)`

**Inputs:**

- The arguments are in the call above.

**Result:** Returns a numeric result or a list of numeric vectors (see the call and the text below). A pair `(value, u)` in the unit of `y`.

**Errors:** The call fails, with the error of the Errors section of this page, when the grid is wrong, a slice has the wrong length or is too short, a number is not finite, an uncertainty is negative, or `xq` is outside the grid.

### `cubic_u_cov`

**In plain words:** The same as `cubic_u`, for correlated table points.

**Call:** `cubic_u_cov(x, y, cov, xq, end = "not_a_knot", left = 0, right = 0)`

**Inputs:**

- The arguments are in the call above.

**Result:** Returns a numeric result or a list of numeric vectors (see the call and the text below). A pair `(value, u)` in the unit of `y`.

**Errors:** The call fails, with the error of the Errors section of this page, when the grid is wrong, a slice has the wrong length or is too short, a number is not finite, an uncertainty is negative, or `xq` is outside the grid.

### `cubic_u_xq`

**In plain words:** The same as `cubic_u`, when the query point has an uncertainty too.

**Call:** `cubic_u_xq(x, y, u_y, xq, u_xq, end = "not_a_knot", left = 0, right = 0)`

**Inputs:**

- The arguments are in the call above.

**Result:** Returns a numeric result or a list of numeric vectors (see the call and the text below). A pair `(value, u)` in the unit of `y`.

**Errors:** The call fails, with the error of the Errors section of this page, when the grid is wrong, a slice has the wrong length or is too short, a number is not finite, an uncertainty is negative, or `xq` is outside the grid.

### `covariance_between_cubic`

**In plain words:** Gives the covariance of two cubic spline values from one table.

**Call:** `covariance_between_cubic(x, u_y, xq1, xq2, end = "not_a_knot", left = 0, right = 0)`

**Inputs:**

- The arguments are in the call above.

**Result:** Returns a numeric result or a list of numeric vectors (see the call and the text below). One number: the covariance (unit of `y` squared).

**Errors:** The call fails, with the error of the Errors section of this page, when the grid is wrong, a slice has the wrong length or is too short, a number is not finite, an uncertainty is negative, or `xq` is outside the grid.

### `pchip_u`

**In plain words:** Gives the PCHIP value, its uncertainty and a flag that tells when the result is not reliable.

**Call:** `pchip_u(x, y, u_y, xq)`

**Inputs:**

- The arguments are in the call above.

**Result:** Returns a numeric result or a list of numeric vectors (see the call and the text below). A triple `(value, u, rule_switch)`.

**Errors:** The call fails, with the error of the Errors section of this page, when the grid is wrong, a slice has the wrong length or is too short, a number is not finite, an uncertainty is negative, or `xq` is outside the grid.

### `pchip_u_xq`

**In plain words:** The same as `pchip_u`, when the query point has an uncertainty too.

**Call:** `pchip_u_xq(x, y, u_y, xq, u_xq)`

**Inputs:**

- The arguments are in the call above.

**Result:** Returns a numeric result or a list of numeric vectors (see the call and the text below). A triple `(value, u, rule_switch)`.

**Errors:** The call fails, with the error of the Errors section of this page, when the grid is wrong, a slice has the wrong length or is too short, a number is not finite, an uncertainty is negative, or `xq` is outside the grid.

### `akima_u`

**In plain words:** Gives the Akima value, its uncertainty and a flag that tells when the result is not reliable.

**Call:** `akima_u(x, y, u_y, xq)`

**Inputs:**

- The arguments are in the call above.

**Result:** Returns a numeric result or a list of numeric vectors (see the call and the text below). A triple `(value, u, rule_switch)`.

**Errors:** The call fails, with the error of the Errors section of this page, when the grid is wrong, a slice has the wrong length or is too short, a number is not finite, an uncertainty is negative, or `xq` is outside the grid.

### `akima_u_xq`

**In plain words:** The same as `akima_u`, when the query point has an uncertainty too.

**Call:** `akima_u_xq(x, y, u_y, xq, u_xq)`

**Inputs:**

- The arguments are in the call above.

**Result:** Returns a numeric result or a list of numeric vectors (see the call and the text below). A triple `(value, u, rule_switch)`.

**Errors:** The call fails, with the error of the Errors section of this page, when the grid is wrong, a slice has the wrong length or is too short, a number is not finite, an uncertainty is negative, or `xq` is outside the grid.

### `aaa_fit`

**In plain words:** Fits a rational function to your samples and stores its numbers in `out`.

**Call:** `aaa_fit(z, f, tolerance = 1e-13, max_degree = 20L)`

**Inputs:**

- `z`: the sample points, all different, at least 2 (same unit as your x values).
- `f`: the values at the points, same length as `z`.
- `tolerance`: 0 or more. The fit stops when the largest error is at or below `tolerance` times the largest `|f|`. Do not go below the noise of the data.
- `max_degree`: 1 to 60. The largest number of support points.
- `out`: the output, at least `3 * max_degree` numbers.

**Result:** Returns a numeric result or a list of numeric vectors (see the call and the text below).

**Errors:** The call fails, with the error of the Errors section of this page, when `f` has the wrong length, there are fewer than 2 samples, a number is not finite, two sample points are equal, `tolerance` is below 0, `max_degree` is 0 or above 60, `out` or `work` is too short, or a fitted value is not finite.

### `aaa_eval`

**In plain words:** Tells you the value of the fitted rational function at one point.

**Call:** `aaa_eval(fit, x)`

**Inputs:**

- The arguments are in the call above.

**Result:** Returns a numeric result or a list of numeric vectors (see the call and the text below). The value. At a support point it is the stored value.

**Errors:** The call fails, with the error of the Errors section of this page, when `out` is empty or its length is not a multiple of 3, `x` is not finite, or `x` is at a pole so that the value is not finite.

### `floater_hormann_weights`

**In plain words:** Computes the weights that make a smooth rational curve pass through your points without any pole on the real line.

**Call:** `floater_hormann_weights(x, d)`

**Inputs:**

- `x`: strictly increasing points (any unit), at least 2.
- `d`: the degree, from 0 to `x.len() - 1`. 3 is a good first choice; a large `d` with equal steps is dangerous.
- `w`: a slice of at least `x.len()` entries, which receives the weights.

**Result:** Returns a numeric result or a list of numeric vectors (see the call and the text below).

**Errors:** The call fails, with the error of the Errors section of this page, when `x` is not finite or not increasing, `d` is above `x.len() - 1`, or `w` is too short.

### `barycentric_rational_eval`

**In plain words:** Gives the value of the rational interpolant at one point.

**Call:** `barycentric_rational_eval(x, y, w, t, extrapolate = "error")`

**Inputs:**

- `x`, `y`: the points and the values (same length).
- `w`: the weights from `floater_hormann_weights`.
- `t`: the point, finite.
- `extrapolate`: `Extrapolate::Error` or `Extrapolate::EndPiece`.

**Result:** Returns a numeric result or a list of numeric vectors (see the call and the text below). The value in the unit of `y`. At a point `t = x_k` the result is `y_k` exactly.

**Errors:** The call fails, with the error of the Errors section of this page, when `x` is not valid, `y` or `w` has the wrong length, `t` is not finite, `t` is outside `[x_0, x_n]` with `Extrapolate::Error` (`OutsideGrid`), or the weights sum to zero at `t`.

### `barycentric_rational_derivative`

**In plain words:** Gives the slope of the rational interpolant at one point.

**Call:** `barycentric_rational_derivative(x, y, w, t, extrapolate = "error")`

**Inputs:**

- The same arguments as `barycentric_rational_eval`.

**Result:** Returns a numeric result or a list of numeric vectors (see the call and the text below). The slope in the unit of `y` divided by the unit of `x`.

**Errors:** The call fails, with the error of the Errors section of this page, when the same cases as `barycentric_rational_eval`, and when `t` is a knot whose weight is zero (`InvalidInput`).

### `floater_hormann`

**In plain words:** Gives the value of the rational interpolant at one point, computing the weights for you.

**Call:** `floater_hormann(x, y, d, t, extrapolate = "error")`

**Inputs:**

- `x`, `y`: the points and the values.
- `d`: the degree, from 0 to `x.len() - 1`; 3 is a good first choice.
- `w`: a work slice of at least `x.len()` entries.
- `t`: the point.
- `extrapolate`: `Extrapolate::Error` or `Extrapolate::EndPiece`.

**Result:** Returns a numeric result or a list of numeric vectors (see the call and the text below). The value in the unit of `y`.

**Errors:** The call fails, with the error of the Errors section of this page, when any of the cases of `floater_hormann_weights` and `barycentric_rational_eval`.

### `fd_weights`

**In plain words:** Gives the weights that turn values at your points into a slope (or a higher derivative) at a place that you choose.

**Call:** `fd_weights(x0, nodes, order)`

**Inputs:**

- `x0`: the place, finite, in the unit of `nodes`.
- `nodes`: 1 to 32 different points, in any order.
- `derivative_order`: 0 for the value, 1 for the slope; the unit is 1 over the unit of `nodes` to the power `derivative_order`.

**Result:** Returns a numeric result or a list of numeric vectors (see the call and the text below).

**Errors:** The call fails, with the error of the Errors section of this page, when there are no points or more than 32, two points are equal, a value is not finite, `derivative_order` is too large, a slice has the wrong length, or a weight is too large for the number type.

### `fd_weights_all_orders`

**In plain words:** Gives the weights for every order from 0 up to the order that you choose, in one table.

**Call:** `fd_weights_all_orders(x0, nodes, max_order)`

**Inputs:**

- The arguments are in the call above.

**Result:** Returns a numeric result or a list of numeric vectors (see the call and the text below).

**Errors:** The call fails, with the error of the Errors section of this page, when the points are wrong as for [fd_weights](#fd_weights), `max_order` is too large, or `out` has the wrong length.

### `fd_stencil_uniform`

**In plain words:** Gives the standard weights for equally spaced points, centred, or looking forward or backward.

**Call:** `fd_stencil_uniform(order, accuracy, kind = "central")`

**Inputs:**

- The arguments are in the call above.

**Result:** Returns a numeric result or a list of numeric vectors (see the call and the text below).

**Errors:** The call fails, with the error of the Errors section of this page, when an order is 0, the stencil needs more than 32 points, or `out` is too short.

### `derivative_sampled`

**In plain words:** Gives the slope of your data at every sample, for example the speed from measured positions.

**Call:** `derivative_sampled(x, y, order = 1L, points = 3L)`

**Inputs:**

- the unit is the unit of `y` over the unit of `x` to the power `derivative_order`.

**Result:** Returns a numeric result or a list of numeric vectors (see the call and the text below).

**Errors:** The call fails, with the error of the Errors section of this page, when `x` does not increase, a value is not finite, `points` is more than the number of samples or more than 32, `derivative_order` is not less than `points`, or a slice has the wrong length.

### `derivative_sampled_u`

**In plain words:** Gives the slope at every sample, and how uncertain each slope is.

**Call:** `derivative_sampled_u(x, y, u_y, order = 1L, points = 3L)`

**Inputs:**

- The arguments are in the call above.

**Result:** Returns a numeric result or a list of numeric vectors (see the call and the text below).

**Errors:** The call fails, with the error of the Errors section of this page, when the inputs of [derivative_sampled](#derivative_sampled) are wrong, an uncertainty is negative or not finite, or a slice has the wrong length.

### `derivative_at`

**In plain words:** Gives the slope of your data at a place between samples.

**Call:** `derivative_at(x, y, xq, order = 1L, points = 3L)`

**Inputs:**

- `x`, `y`, `derivative_order`, `points`: as for [derivative_sampled](#derivative_sampled).
- `xq`: the place, finite, from the first to the last of `x`.

**Result:** Returns a numeric result or a list of numeric vectors (see the call and the text below). The derivative at `xq`.

**Errors:** The call fails, with the error of the Errors section of this page, when the inputs of [derivative_sampled](#derivative_sampled) are wrong, `xq` is not finite, or `xq` is outside the data.

### `derivative_at_u`

**In plain words:** Gives the slope at a place between samples, and how uncertain it is.

**Call:** `derivative_at_u(x, y, u_y, xq, order = 1L, points = 3L)`

**Inputs:**

- `x`, `y`, `u_y`, `xq`, `derivative_order`, `points`: as for [derivative_at](#derivative_at) and [derivative_sampled_u](#derivative_sampled_u).

**Result:** Returns a numeric result or a list of numeric vectors (see the call and the text below). The derivative and its uncertainty, as a pair.

**Errors:** The call fails, with the error of the Errors section of this page, when the inputs of [derivative_at](#derivative_at) are wrong, or an uncertainty is negative or not finite.

### `noise_gain`

**In plain words:** Tells how much random noise in the values grows in the slope.

**Call:** `noise_gain(weights)`

**Inputs:**

- `weights`: any number of weights; an empty list gives 0.

**Result:** Returns a numeric result or a list of numeric vectors (see the call and the text below). The factor, in the unit of the weights.

**Errors:** The call fails, with the error of the Errors section of this page, when it never fails.

Not in this language: `bspline_work_len`, `smoothing_spline_work_len`, `tricubic_slopes_len`, `rbf_tail_len`, `rbf_coef_len`, `rbf_work_len`, `aaa_work_len`.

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
