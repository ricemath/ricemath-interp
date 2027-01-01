<!-- user-page -->
# ricemath-interp

**Languages:** [Rust](https://github.com/ricemath/ricemath-interp/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-interp/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-interp/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-interp/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-interp/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-interp/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-interp/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-interp/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-interp/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-interp/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-interp/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-interp/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-interp/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-interp/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-interp/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-interp/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-interp/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-interp/blob/main/vb/README.md)

Interpolation in Rust: find a value between the points that you know, with checked inputs and no memory allocation.

## In plain words

This library finds values *between* the points that you know. It checks your numbers first and uses no <abbr title="Asking the computer for new memory while the program runs. This library never does it: you give it every list that it needs.">memory allocation</abbr>.

**What you can do with it:**
- Find the value on a straight line between known points: [Linear::new](#linearnew), then [Linear::value](#linearvalue).
- Build a smooth curve through your points: pick a slope function such as [cubic_spline_slopes](#cubic_spline_slopes), then call [PiecewiseCubic::new](#piecewisecubicnew) and [PiecewiseCubic::value](#piecewisecubicvalue).
- Keep a curve from <abbr title="Going above the highest data value or below the lowest one, between two points, only because the curve is smooth.">overshooting</abbr> data that only rises or only falls: [pchip_slopes](#pchip_slopes).
- Fit data that repeats, such as a wave or the hour of the day: [periodic_spline_slopes](#periodic_spline_slopes).
- Get the [slope](https://en.wikipedia.org/wiki/Derivative) and the total area (the [integral](https://en.wikipedia.org/wiki/Integral)) of the curve: [PiecewiseCubic::derivative](#piecewisecubicderivative) and [PiecewiseCubic::integral](#piecewisecubicintegral).
- Fill a long sorted list of points in one pass: [linear_values_sorted](#linear_values_sorted) and [cubic_values_sorted](#cubic_values_sorted).
- Fit a B-spline of any degree 0 to 7, with its derivative, integral and knot insertion: [bspline_interpolate](#bspline_interpolate), [bspline_least_squares](#bspline_least_squares), [bspline_value](#bspline_value).
- Fit a smooth curve to noisy data: [smoothing_spline_gcv](#smoothing_spline_gcv) (the smoothing is chosen for you), [smoothing_spline_sse](#smoothing_spline_sse) (you give the error) or [smoothing_spline_lambda](#smoothing_spline_lambda) (you give the smoothing).
- Read a value from a table on a rectangular grid: [bilinear](#bilinear), or the smooth [bicubic_slopes](#bicubic_slopes) with [bicubic](#bicubic).
- Read a value from a table with 3 to 8 axes: [linear3](#linear3), [linear_nd](#linear_nd), [linear_nd_grad](#linear_nd_grad), [nearest_nd](#nearest_nd), or the smooth [tricubic_slopes](#tricubic_slopes) with [tricubic](#tricubic).
- Check your data before you use it: [check_grid](#check_grid) and [check_values](#check_values).

**Who uses it:**
- Sensor and instrument engineers, who turn a few calibration readings into a reading at any point.
- Scientists, who fill the gaps in measured data and need the slope or the total amount (the area) of the result.
- Embedded programmers, who need code with no memory allocation (the crate is `no_std` when you turn off the feature `std`).
- Programmers who read a value from a table of heights or other values on a grid.

**Main topics:**
- [Interpolation](https://en.wikipedia.org/wiki/Interpolation): finding a value between known values.
- [Linear interpolation](https://en.wikipedia.org/wiki/Linear_interpolation): joining the points with straight lines.
- [Spline](https://en.wikipedia.org/wiki/Spline_(mathematics)): a smooth curve made of [cubic](https://en.wikipedia.org/wiki/Cubic_function) pieces that join with no jump.
- [Monotone cubic interpolation](https://en.wikipedia.org/wiki/Monotone_cubic_interpolation) (PCHIP): a smooth curve that does not overshoot data that only rise or only fall.
- [Akima spline](https://en.wikipedia.org/wiki/Akima_spline) (and its modified form, makima): a smooth curve with slopes that follow the local data.
- [Periodic function](https://en.wikipedia.org/wiki/Periodic_function): data that repeat, with a spline that joins smoothly at the wrap-around.
- [Bilinear interpolation](https://en.wikipedia.org/wiki/Bilinear_interpolation) and [bicubic interpolation](https://en.wikipedia.org/wiki/Bicubic_interpolation): interpolation on a rectangular grid.
- [Extrapolation](https://en.wikipedia.org/wiki/Extrapolation): finding a value outside your points. The library gives an error unless you ask for it.
- [Derivative](https://en.wikipedia.org/wiki/Derivative) and [integral](https://en.wikipedia.org/wiki/Integral): the slope and the area under the curve.

**A small example.** You measure a temperature in degrees C at 0 s, 10 s and 30 s: 20, 30 and 20. A straight line through these points gives 25 at 5 s, and its slope at 20 s is -0.5 degrees per second.

```rust
use ricemath_interp::{Extrapolate, Linear};
let line = Linear::new(&[0.0_f64, 10.0, 30.0], &[20.0, 30.0, 20.0], Extrapolate::Error)?;
assert_eq!(line.value(5.0)?, 25.0);
assert_eq!(line.eval(20.0)?, [25.0, -0.5]); // the value and the slope together
```

![A broken line through the points (0, 1), (1, 3) and (3, 2), with the value at 0.5, the area from 0 to 1, the slope at 2, and the dashed end piece that reaches 1.5 at 4](../images/linear-pieces.svg)

The drawing shows another small set of points: a broken line through `(0, 1)`, `(1, 3)` and `(3, 2)`. The value at 0.5 is 2. The area under the first piece is 2. The slope at 2 is -0.5. With `Extrapolate::EndPiece` the last piece continues to 4, where the value is 1.5.

Each function `name` takes `f64`. The form `name_f32` takes `f32` and rounds the result one time. The form `name_u` takes measured numbers, each with its standard deviation. The form `name_ratio` takes integers and exact ratios. When the function has an exact formula in the list, `name_ratio` gives an exact `Fraction`; otherwise it gives the `f64` result. A 64-bit integer that `f64` cannot hold is an error, not a rounded number. The file `docs/number-forms.tsv` has the list of the forms of each function.

Examples, with their output: `bspline_value(&[0.0, 0.0, 1.0, 1.0], &[1.0, 3.0], 1, 0.5)` gives `2.0`. `bspline_value_f32` with the same numbers gives `2.0`. `bspline_value_ratio(&[0, 0, 1, 1], &[1, 3], 1, (1, 2), &mut work)` gives `2.0`, where `work` is an `f64` buffer that you give.

For values with an uncertainty, see the [guide: numbers with an uncertainty](https://github.com/ricemath/ricemath-interp/blob/main/docs/guide/numbers-with-an-uncertainty.md).

## Words to know

Move the mouse over a dotted word to see its short meaning.

- **<abbr title="A place on the x axis where you know the value, for example 8:00, 12:00 and 16:00.">Knot</abbr>**: a place where you know the value (for example 8:00, 12:00 and 16:00).
- **Grid**: the list of all knots. A grid must increase: each knot is larger than the one before.
- **[Interpolation](https://en.wikipedia.org/wiki/Interpolation)**: finding the value between knots.
- **[Extrapolation](https://en.wikipedia.org/wiki/Extrapolation)**: finding a value outside the knots. `Extrapolate::Error` gives an error. `Extrapolate::EndPiece` continues the last piece of the curve. Use the second with care.
- **[Piece](https://en.wikipedia.org/wiki/Piecewise)**: the part of the curve between two knots.
- **[Slope](https://en.wikipedia.org/wiki/Derivative) (derivative)**: how fast the value changes. It is the steepness of the curve.
- **[Secant](https://en.wikipedia.org/wiki/Secant_line)**: the straight line through two neighbouring points. Its slope is the change in `y` divided by the change in `x`.
- **[Second derivative](https://en.wikipedia.org/wiki/Second_derivative)**: how fast the slope changes. It tells you how sharp a bend is.
- **[Integral](https://en.wikipedia.org/wiki/Integral)**: the area under the curve. It is the total amount that builds up over a range.
- **[Cubic](https://en.wikipedia.org/wiki/Cubic_function)**: a curve that uses the third power of the distance. It bends smoothly.
- **[Spline](https://en.wikipedia.org/wiki/Spline_(mathematics))**: a smooth curve made of cubic pieces that join with no jump.
- **<abbr title="C2 means that the value, the slope and the second derivative of the curve have no jump, even at a knot.">C2</abbr>**: the name of the smoothness of a cubic spline. The other cubic methods of this library are only C1: the value and the slope have no jump.
- **End condition** (`EndCondition`): the rule for how a spline ends: `NotAKnot`, `Natural` (no bend at the ends), `Clamped` (you give the slopes at the ends) or `SecondDerivative` (you give the bends at the ends).
- **[Monotone](https://en.wikipedia.org/wiki/Monotonic_function)**: only up or only down. [PCHIP](https://en.wikipedia.org/wiki/Monotone_cubic_interpolation) keeps data of this kind monotone.
- **<abbr title="Going above the highest data value or below the lowest one, between two points, only because the curve is smooth.">Overshoot</abbr>**: a curve that goes above or below the data between two points. A spline can do this. PCHIP does not.
- **[Periodic](https://en.wikipedia.org/wiki/Periodic_function)**: repeating after a fixed distance (the period).
- **<abbr title="A grid whose lines are straight and cross at right angles, but whose spacing may differ from line to line.">Rectilinear grid</abbr>**: the grid of a surface. The spacing in `x` and in `y` may be uneven.
- **[Buffer](https://en.wikipedia.org/wiki/Data_buffer)**: a list of numbers that you give to a function so that it can write its result there. The library does not allocate memory.
- **[Finite](https://en.wikipedia.org/wiki/NaN)**: a real number. NaN ("not a number") and infinity are not finite.
- **[Binary search](https://en.wikipedia.org/wiki/Binary_search_algorithm)**: finding a place in a sorted list by halving the range again and again.
- **[`f32`](https://en.wikipedia.org/wiki/Single-precision_floating-point_format) and [`f64`](https://en.wikipedia.org/wiki/Double-precision_floating-point_format)**: two kinds of number, with about 7 and 16 digits. Use `f64` unless your data are `f32`.
- **Error** (`Error`): the reason that a function gave no value. Examples are too few points, a number that is not finite, and a point outside the grid.

## How the parts fit together

![A flow chart. Knots and values go through optional checks, then take one of three roads: a broken line (Linear), a smooth curve (a slope function, then PiecewiseCubic::new), or a surface on a grid (bilinear, or bicubic_slopes then bicubic). Sorted-point functions follow.](../images/call-map.svg)

- **Check:** [check_grid](#check_grid) and [check_values](#check_values) test your data. [find_interval](#find_interval) tells you the piece of a point. The builders below call the checks for you, so use these three when you write your own code.
- **Straight lines:** build once with [Linear::new](#linearnew). Then ask with [Linear::eval](#lineareval) (value and slope), [Linear::value](#linearvalue), [Linear::derivative](#linearderivative) or [Linear::integral](#linearintegral).
- **Smooth curves, two steps:** first fill a slope buffer `d` with one slope function. Then give the knots, the values and `d` to [PiecewiseCubic::new](#piecewisecubicnew). Then ask with [PiecewiseCubic::eval](#piecewisecubiceval), [value](#piecewisecubicvalue), [derivative](#piecewisecubicderivative), [second_derivative](#piecewisecubicsecond_derivative) or [integral](#piecewisecubicintegral).
- **Which slope function:**
  - [cubic_spline_slopes](#cubic_spline_slopes): smooth data, no noise (the smoothest curve, but it can overshoot).
  - [periodic_spline_slopes](#periodic_spline_slopes): data that repeat.
  - [pchip_slopes](#pchip_slopes): data that only rise or only fall; no overshoot.
  - [akima_slopes](#akima_slopes) and [makima_slopes](#makima_slopes): data with bumps or kinks; use makima when the data have flat parts.
- **Many points:** [linear_values_sorted](#linear_values_sorted) and [cubic_values_sorted](#cubic_values_sorted) take a `Linear` or a `PiecewiseCubic` that you built and a sorted list of points. In Perl, the Excel add-in file (XLL) and R there is no curve to build: give the knots, values (and slopes) and the sorted points in one call, for example `linear_values_sorted({0,1,2},{12,14,18},{0.5,1.5},0)` gives 13 and 16 in Excel.
- **Surfaces:** [bilinear](#bilinear) works in one call. For a smooth surface call [bicubic_slopes](#bicubic_slopes) once for the grid, then [bicubic](#bicubic) for each point.

Here is why you must choose the slope function with care. The data below are a step from 0 to 1. The spline curve dips to about -0.13 and rises to about 1.13. The PCHIP curve stays between 0 and 1. Both curves were computed with this library.

![Six data points that step from 0 to 1. The not-a-knot spline wiggles below 0 and above 1. The PCHIP curve stays between 0 and 1.](../images/spline-vs-pchip.svg)

## Check your data

These functions look at your numbers before you use them. They change nothing.

### check_grid

**In plain words:** Tells you if a list of knots is good to use. Use it when the list comes from a file or a user.

**More detail:** A good list of knots has enough points, every point is a [finite](https://en.wikipedia.org/wiki/NaN) number, and every point is larger than the point before it ([strictly increasing](https://en.wikipedia.org/wiki/Monotonic_function)). The function looks at the count first. Then it looks at each knot from the first one, and the first bad knot gives the error with its index and with the `name` that you pass. `min_points` is 2 for the one-dimensional methods and 3 for the periodic spline. A common trap: two knots that differ in `f64` can become equal when you round them to `f32`.

**How it fits:** Call it on data from a file or a user before your own piecewise code. Pair it with [check_values](#check_values) for the values and with [find_interval](#find_interval) once the knots are good. The builders such as [Linear::new](#linearnew) call it for you.

**Inputs:**
- `name`: the name that the error shows (for example `"x"`).
- `x`: the knots to check; any unit.
- `min_points`: the least number of knots that you accept; a whole number.

**Result:** Nothing (`Ok`) when the list is good.

**It fails when:** the list has fewer than `min_points` knots, a knot is not a number or is infinite, or a knot is not larger than the knot before it.

**Method:** It counts the knots, then looks at each knot once.

**Sources:** Method: `docs/methods/grid.md#check_grid`.

### check_values

**In plain words:** Tells you if a list of values is good to use with a list of knots. Use it before you give the values to a function.

**More detail:** The list must have exactly the length `len`; a longer list is an error too. The function checks the length first. Then it checks each value from the first and reports the first value that is not a finite number. The values do not need to be in order.

**How it fits:** Use it for the values or the slopes at the knots. For the knots themselves use [check_grid](#check_grid), which also needs increasing order. [Linear::new](#linearnew) and [PiecewiseCubic::new](#piecewisecubicnew) call it for you.

**Inputs:**
- `name`: the name that the error shows (for example `"y"`).
- `v`: the values to check; any unit.
- `len`: the length that the list must have; a whole number, normally the number of knots.

**Result:** Nothing (`Ok`) when the list is good.

**It fails when:** the list does not have the length `len`, or a value is not a number or is infinite.

**Method:** It compares the length, then looks at each value once.

**Sources:** Method: `docs/methods/grid.md#check_values`.

### find_interval

**In plain words:** Tells you which piece of the knot list holds your point. Use it when you write your own code to pick a piece.

**More detail:** A piece is the part between two knots, and the pieces are counted from 0. The rule: `x_i <= t < x_(i+1)` gives `i`, so an inner knot belongs to the piece on its right. For the knots `[0, 1, 2, 4]`, the point 1 gives 1, the point 0.5 gives 0, and the point 4 gives 2. The function uses a [binary search](https://en.wikipedia.org/wiki/Binary_search_algorithm), so it needs far fewer steps than a look at every knot. It does not check the grid and it cannot fail. A point outside the grid, or a NaN, gives an end piece (the points 9 and -9 give 2 and 0), so never read the answer as proof that the point is inside.

**How it fits:** Call [check_grid](#check_grid) first. [Linear](#linearnew) and [PiecewiseCubic](#piecewisecubicnew) call this function inside their evaluators, so use it directly only for your own code. The rule for outside points is `Extrapolate`.

**Inputs:**
- `x`: the knots, at least 2, increasing; any unit. The function does not check them: use `check_grid` first.
- `t`: the point; same unit as `x`.

**Result:** The number of the piece, counted from 0. A point on an inner knot belongs to the piece on its right. A point left of the first knot gives 0. A point at or right of the last knot gives the last piece.

**It fails when:** it never fails. A point outside the knots, or a point that is not a number, still gives an end piece, so do not use the answer as proof that the point is inside.

**Method:** It does a binary search (it halves the search range again and again).

**Sources:** Method: `docs/methods/grid.md#find_interval`.

## Straight lines between points

`Linear` joins your points with straight lines (a broken line). You build one with `Linear::new`, then you ask it questions.

### Linear::new

**In plain words:** Builds a broken line through your points. Do this once, then ask the line for values as often as you like.

**More detail:** This builds a [piecewise linear](https://en.wikipedia.org/wiki/Linear_interpolation) curve: a broken line through the points `(x_i, y_i)`. The function checks `x` first (at least 2 knots, finite, increasing), then `y` (the same length, finite). It keeps references to your two lists and copies nothing. The `extrapolate` rule stays with the object. `f64` is the safer choice: in `f32`, close knots can round to equal ones.

**How it fits:** Build once, then call [Linear::value](#linearvalue), [Linear::eval](#lineareval), [Linear::derivative](#linearderivative) or [Linear::integral](#linearintegral). For a smooth curve use a slope function and [PiecewiseCubic::new](#piecewisecubicnew) instead. For a surface use [bilinear](#bilinear).

**Inputs:**
- `x`: the knots, at least 2, finite, increasing; any unit.
- `y`: the known values, one for each knot, all finite; any unit.
- `extrapolate`: what to do for a point outside the knots, `Extrapolate::Error` (give an error) or `Extrapolate::EndPiece` (continue the end piece).

**Result:** A `Linear` object that keeps your data (it makes no copy).

**It fails when:** there are fewer than 2 knots, the knots do not increase, a number is not finite, or `y` has a different length from `x`.

**Method:** It checks the data and keeps it.

**Sources:** Method: `docs/methods/linear.md#linearnew`.

### Linear::eval

**In plain words:** Gives you the value and the steepness of the line at one point, in one call.

**More detail:** On the piece `[x_i, x_(i+1)]` the width is `h = x_(i+1) - x_i` and the fraction along the piece is `s = (t - x_i)/h`. The value is `y_i + s (y_(i+1) - y_i)`. The slope is `(y_(i+1) - y_i)/h`, and at an inner knot it is the slope of the piece on the right. For the points `(0, 20)`, `(10, 30)` and `(30, 20)`, the call at 20 gives `[25.0, -0.5]`. This is [linear interpolation](https://en.wikipedia.org/wiki/Linear_interpolation).

**How it fits:** Use it when you need both numbers at one point; use [Linear::value](#linearvalue) or [Linear::derivative](#linearderivative) for one. For many sorted points use [linear_values_sorted](#linear_values_sorted).

**Inputs:**
- `t`: the point; same unit as `x`. It must be a finite number.

**Result:** A pair: the value, then the slope.

**It fails when:** `t` is not finite, or `t` is outside the knots and the rule is `Extrapolate::Error`, or the result is too large for the number type.

**Method:** It finds the piece, then uses the line of that piece.

**Sources:** Method: `docs/methods/linear.md#lineareval`.

### Linear::value

**In plain words:** Tells you the height of the line at one point.

**More detail:** The value at `t` is `y_i + s (y_(i+1) - y_i)` on the piece that holds `t`, where `s` is the fraction of the way from `x_i` to `x_(i+1)`. At a knot the value is the known `y`. For the points `(0, 20)` and `(10, 30)`, the value at 5 is 25. Outside the knots it continues the end piece when the rule is `Extrapolate::EndPiece`. That continues the slope, not the end value. This is [linear interpolation](https://en.wikipedia.org/wiki/Linear_interpolation).

**How it fits:** It is one half of [Linear::eval](#lineareval). For many sorted points use [linear_values_sorted](#linear_values_sorted). For a smooth curve use [PiecewiseCubic::value](#piecewisecubicvalue).

**Inputs:**
- `t`: the point; same unit as `x`. It must be a finite number.

**Result:** The value; same unit as `y`.

**It fails when:** `t` is not finite, or `t` is outside the knots and the rule is `Extrapolate::Error`, or the result is too large for the number type.

**Method:** It finds the piece, then adds the slope of the piece times the distance from its left knot.

**Sources:** Method: `docs/methods/linear.md#linearvalue`.

### Linear::derivative

**In plain words:** Tells you how steep the line is at one point (the slope).

**More detail:** The slope of a straight piece is the rise divided by the run: `(y_(i+1) - y_i)/h`. It is the same everywhere on the piece. At an inner knot the answer is the slope of the piece on the right, not a mean of the two sides. For the points `(0, 20)`, `(10, 30)` and `(30, 20)`, the slope at 10 is -0.5. The unit is the unit of `y` per unit of `x`. The line has a corner at each knot, so the slope jumps there.

**How it fits:** It is the second number of [Linear::eval](#lineareval). A smooth curve with a continuous slope is [PiecewiseCubic::derivative](#piecewisecubicderivative).

**Inputs:**
- `t`: the point; same unit as `x`. It must be a finite number.

**Result:** The slope; the unit of `y` divided by the unit of `x`. At a knot you get the slope of the piece on its right.

**It fails when:** `t` is not finite, or `t` is outside the knots and the rule is `Extrapolate::Error`, or the result is too large for the number type.

**Method:** It divides the rise of the piece by its width.

**Sources:** Method: `docs/methods/linear.md#linearderivative`.

### Linear::integral

**In plain words:** Tells you the area under the line between two points. Use it for a total, such as the distance when you know the speed.

**More detail:** The integral is the area between the broken line and the `x` axis, from `a` to `b`. Each whole piece adds `h (y_i + y_(i+1))/2`, which is the area of a trapezoid (the [trapezoidal rule](https://en.wikipedia.org/wiki/Trapezoidal_rule)). The rule is exact here, because the curve is made of straight lines. A part of a piece from `x_i` to `x_i + u` adds `u (y_i + (u/h) (y_(i+1) - y_i)/2)`. For the points `(0, 20)` and `(10, 30)`, the area from 0 to 10 is 250, and from 10 to 0 it is -250.

**How it fits:** Use it for a total, for example distance from speed. The same call on a smooth curve is [PiecewiseCubic::integral](#piecewisecubicintegral). The area under the line is the inverse of [Linear::derivative](#linearderivative), up to a constant.

**Inputs:**
- `a`: the start point; same unit as `x`.
- `b`: the end point; same unit as `x`. It may be smaller than `a`; then the sign changes.

**Result:** The area; the unit of `y` times the unit of `x`.

**It fails when:** `a` or `b` is not finite, a point is outside the knots and the rule is `Extrapolate::Error`, or the result is too large for the number type.

**Method:** It adds the exact area of each piece (a trapezoid) between the two points.

**Sources:** Method: `docs/methods/linear.md#linearintegral`.

## Smooth curves from points and slopes

`PiecewiseCubic` is a smooth curve made of cubic pieces (pieces with an `x`-cubed term). You give it the points and the slope at each point. The slope functions in the next group make these slopes for you.

### PiecewiseCubic::new

**In plain words:** Builds a smooth curve through your points with the slopes that you give. Do this once, then ask the curve for values.

**More detail:** On each piece, a [cubic](https://en.wikipedia.org/wiki/Cubic_function) polynomial has the two values and the two slopes at the ends of the piece. This is the [cubic Hermite](https://en.wikipedia.org/wiki/Cubic_Hermite_spline) form. The slopes `d` are in the unit of `y` per unit of `x`. The function checks `x`, then `y`, then `d`, in this order, and it keeps references to your three lists. Every cubic method of the library only makes the slopes; this object turns them into a curve. A common mistake is to pass slopes in other units than the data.

**How it fits:** Call one slope function first: [cubic_spline_slopes](#cubic_spline_slopes), [periodic_spline_slopes](#periodic_spline_slopes), [pchip_slopes](#pchip_slopes), [akima_slopes](#akima_slopes) or [makima_slopes](#makima_slopes). Then ask for values with [PiecewiseCubic::value](#piecewisecubicvalue) and the other methods. For a broken line use [Linear::new](#linearnew).

**Inputs:**
- `x`: the knots, at least 2, finite, increasing; any unit.
- `y`: the known values, one for each knot, all finite; any unit.
- `d`: the slope at each knot, finite, one for each knot; the unit of `y` divided by the unit of `x`.
- `extrapolate`: what to do for a point outside the knots, `Extrapolate::Error` (give an error) or `Extrapolate::EndPiece` (continue the end piece).

**Result:** A `PiecewiseCubic` object that keeps your data (it makes no copy).

**It fails when:** there are fewer than 2 knots, the knots do not increase, a number is not finite, or `y` or `d` has a different length from `x`.

**Method:** It checks the data and keeps it.

**Sources:** Method: `docs/methods/cubic.md#piecewisecubicnew`.

### PiecewiseCubic::eval

**In plain words:** Gives you the value, the slope and the bend of the curve at one point, in one call.

**More detail:** On the piece of `t`, with `h = x_(i+1) - x_i`, `u = t - x_i` and `delta = (y_(i+1) - y_i)/h`, the cubic is `y_i + u (d_i + u (c2 + u c3))`. Here `c2 = (3 delta - 2 d_i - d_(i+1))/h` and `c3 = (d_i + d_(i+1) - 2 delta)/(h h)`. The function gives the value and the first and second [derivatives](https://en.wikipedia.org/wiki/Derivative) of this cubic. The second derivative jumps at a knot, and at a knot the piece on the right gives it. For the points `(0, 0)`, `(1, 1)`, `(2, 0)` with slopes 1, 0 and -1, the call at 1 gives `[1.0, 0.0, -4.0]`.

**How it fits:** Use it when you need all three numbers; use [PiecewiseCubic::value](#piecewisecubicvalue), [PiecewiseCubic::derivative](#piecewisecubicderivative) or [PiecewiseCubic::second_derivative](#piecewisecubicsecond_derivative) for one. For many sorted points use [cubic_values_sorted](#cubic_values_sorted).

**Inputs:**
- `t`: the point; same unit as `x`. It must be a finite number.

**Result:** Three numbers: the value, the slope, and the second derivative (how fast the slope changes, the bend).

**It fails when:** `t` is not finite, `t` is outside the knots and the rule is `Extrapolate::Error`, or the result is too large for the number type.

**Method:** It finds the piece and evaluates its cubic and the derivatives of the cubic.

**Sources:** Method: `docs/methods/cubic.md#piecewisecubiceval`.

### PiecewiseCubic::value

**In plain words:** Tells you the height of the curve at one point.

**More detail:** The curve is the cubic [Hermite](https://en.wikipedia.org/wiki/Cubic_Hermite_spline) polynomial of the piece that holds `t`: `y_i + u (d_i + u (c2 + u c3))` with `u = t - x_i`. The curve passes through every known point and has the given slope there. For the points `(0, 0)` and `(1, 1)` with the slopes 1 and 1, the value at 0.5 is 0.5. The calculation uses the local distance `u` from the left knot, so it stays accurate far from the origin.

**How it fits:** Build the object with [PiecewiseCubic::new](#piecewisecubicnew) from slopes of a slope function such as [pchip_slopes](#pchip_slopes). Use [PiecewiseCubic::eval](#piecewisecubiceval) for the value and the derivatives together. For a broken line see [Linear::value](#linearvalue).

**Inputs:**
- `t`: the point; same unit as `x`. It must be a finite number.

**Result:** The value; same unit as `y`.

**It fails when:** `t` is not finite, `t` is outside the knots and the rule is `Extrapolate::Error`, or the result is too large for the number type.

**Method:** It finds the piece and evaluates its cubic.

**Sources:** Method: `docs/methods/cubic.md#piecewisecubicvalue`.

### PiecewiseCubic::derivative

**In plain words:** Tells you how steep the curve is at one point.

**More detail:** The slope is the first [derivative](https://en.wikipedia.org/wiki/Derivative) of the cubic of the piece that holds `t`. At a knot it equals the slope `d_i` that you gave, so the slope has no jump there. For the points `(0, 0)`, `(1, 1)` and `(2, 0)` with the slopes 1, 0 and -1, the slope at 0 is 1. The unit is the unit of `y` per unit of `x`.

**How it fits:** It is one of the three numbers of [PiecewiseCubic::eval](#piecewisecubiceval). For the bend of the curve use [PiecewiseCubic::second_derivative](#piecewisecubicsecond_derivative). For a broken line see [Linear::derivative](#linearderivative).

**Inputs:**
- `t`: the point; same unit as `x`. It must be a finite number.

**Result:** The slope; the unit of `y` divided by the unit of `x`.

**It fails when:** `t` is not finite, `t` is outside the knots and the rule is `Extrapolate::Error`, or the result is too large for the number type.

**Method:** It evaluates the first derivative of the cubic of the piece.

**Sources:** Method: `docs/methods/cubic.md#piecewisecubicderivative`.

### PiecewiseCubic::second_derivative

**In plain words:** Tells you how fast the steepness changes at one point. A large number means a sharp bend.

**More detail:** The [second derivative](https://en.wikipedia.org/wiki/Second_derivative) tells you how fast the slope changes, so a large size means a sharp bend. The unit is the unit of `y` per unit of `x`, twice. The slopes are continuous across knots, but the second derivative jumps there, and at a knot you get the value of the piece on the right. For the points `(0, 0)`, `(1, 1)` and `(2, 0)` with the slopes 1, 0 and -1, the second derivative at 1 is -4.

**How it fits:** It is the third number of [PiecewiseCubic::eval](#piecewisecubiceval). Only the curve of [cubic_spline_slopes](#cubic_spline_slopes) or [periodic_spline_slopes](#periodic_spline_slopes) also has a continuous second derivative.

**Inputs:**
- `t`: the point; same unit as `x`. It must be a finite number.

**Result:** The second derivative; the unit of `y` divided by the unit of `x` twice.

**It fails when:** `t` is not finite, `t` is outside the knots and the rule is `Extrapolate::Error`, or the result is too large for the number type.

**Method:** It evaluates the second derivative of the cubic of the piece.

**Sources:** Method: `docs/methods/cubic.md#piecewisecubicsecond_derivative`.

### PiecewiseCubic::integral

**In plain words:** Tells you the area under the curve between two points.

**More detail:** The integral is the area between the curve and the `x` axis, from `a` to `b`. The function adds the exact [integral](https://en.wikipedia.org/wiki/Integral) of the cubic over each whole piece, `h (y_i + y_(i+1))/2 + h h (d_i - d_(i+1))/12`, plus the parts of the two end pieces. A swap of `a` and `b` changes the sign; it is not an error. For the points `(0, 0)`, `(1, 1)` and `(2, 0)` with the slopes 1, 0 and -1, the area from 0 to 2 is 7/6. The unit is the unit of `y` times the unit of `x`.

**How it fits:** It is the inverse of [PiecewiseCubic::derivative](#piecewisecubicderivative), up to a constant. For the area under a broken line use [Linear::integral](#linearintegral).

**Inputs:**
- `a`: the start point; same unit as `x`.
- `b`: the end point; same unit as `x`. It may be smaller than `a`; then the sign changes.

**Result:** The area; the unit of `y` times the unit of `x`.

**It fails when:** `a` or `b` is not finite, a point is outside the knots and the rule is `Extrapolate::Error`, or the result is too large for the number type.

**Method:** It adds the exact integral of the cubic of each piece between the two points.

**Sources:** Method: `docs/methods/cubic.md#piecewisecubicintegral`.

## Slopes for smooth curves

These functions work out the slope at each knot, so that you can build a `PiecewiseCubic`. Each one writes the slopes into the buffer `d` that you give. Pick the one that fits your data.

### cubic_spline_slopes

**In plain words:** Makes the slopes of the smoothest curve through your points (a cubic spline: the curve bends without a jump in its slope or its bend). Use it for smooth data without noise.

**More detail:** A [cubic spline](https://en.wikipedia.org/wiki/Spline_(mathematics)) is smooth: the value, the slope and the second derivative have no jump at a knot (the property called C2). The inner equations say that the second derivative is the same on both sides of the knot. The two end equations come from `end`: `NotAKnot` (the third derivative is also continuous at the second and the second-last knot), `Natural` (second derivative 0 at both ends), `Clamped` (you give the end slopes, in `y` per `x`) or `SecondDerivative` (you give the end bends, in `y` per `x` squared). With 2 knots `NotAKnot` gives the line, and with 3 knots it gives the parabola. The equations form a [tridiagonal system](https://en.wikipedia.org/wiki/Tridiagonal_matrix_algorithm). In `f32`, steep data can overflow (values near `1e36` on steps of `1e-5`), so use `f64`.

**How it fits:** Pass the slopes `d` to [PiecewiseCubic::new](#piecewisecubicnew). If the data repeat, use [periodic_spline_slopes](#periodic_spline_slopes). If the curve must not overshoot, use [pchip_slopes](#pchip_slopes); for local bumps use [akima_slopes](#akima_slopes). [bicubic_slopes](#bicubic_slopes) uses this function for a surface.

**Inputs:**
- `x`: the knots, at least 2, finite, increasing; any unit.
- `y`: the known values, one for each knot, all finite; any unit.
- `end`: how the curve ends: `NotAKnot`, `Natural`, `Clamped` or `SecondDerivative`.
- `work`: a buffer for temporary numbers, at least as long as `x`.
- `d`: the slopes, one for each knot (an output buffer that the function fills); the slope unit is the unit of `y` divided by the unit of `x`.

**Result:** Nothing (`Ok`); the slopes are in `d`.

**It fails when:** the data are wrong, `work` is shorter than `x`, an end value is not finite, or a computed slope is too large for the number type.

**Method:** It solves a tridiagonal system of equations for the slopes (the Thomas method).

**Sources:** Method: `docs/methods/spline.md#cubic_spline_slopes`.

### periodic_spline_slopes

**In plain words:** Makes the slopes for data that repeat, such as the hour of the day or an angle. The curve joins smoothly where the data wrap around.

**More detail:** The data cover one cycle, so the curve must join smoothly where the end meets the start. The first value and the last value must be equal exactly (the period is the last knot minus the first), and the last slope equals the first slope. The equations form a cyclic [tridiagonal system](https://en.wikipedia.org/wiki/Tridiagonal_matrix_algorithm). The function solves it with the [Sherman-Morrison formula](https://en.wikipedia.org/wiki/Sherman%E2%80%93Morrison_formula), or with Cramer's rule when there are two unknowns. For one cycle of a wave at the knots 0 to 4 with the values 0, 1, 0, -1, 0, the slopes are 1.5, 0, -1.5, 0, 1.5. A point outside the knots does not repeat the period; reduce the point into one period first.

**How it fits:** Pass the slopes `d` to [PiecewiseCubic::new](#piecewisecubicnew). For data that do not repeat use [cubic_spline_slopes](#cubic_spline_slopes). If the last value differs only by rounding, copy the first value into it.

**Inputs:**
- `x`: the knots, at least 3, finite, increasing; any unit. The period is the last knot minus the first.
- `y`: the known values, one for each knot; the first and the last value must be equal.
- `work`: a buffer, at least twice as long as `x`.
- `d`: the slopes, one for each knot (an output buffer that the function fills); the slope unit is the unit of `y` divided by the unit of `x`.

**Result:** Nothing (`Ok`); the slopes are in `d`.

**It fails when:** there are fewer than 3 knots, the first and last value differ, `work` is too short, the data are wrong, or a slope is too large for the number type.

**Method:** It solves a cyclic tridiagonal system of equations for the slopes.

**Sources:** Method: `docs/methods/periodic.md#periodic_spline_slopes`.

### pchip_slopes

**In plain words:** Makes slopes that never let the curve overshoot your data. Use it when the data only go up or only go down, such as a running total.

**More detail:** PCHIP means piecewise cubic Hermite interpolating polynomial, the [monotone cubic](https://en.wikipedia.org/wiki/Monotone_cubic_interpolation) method of Fritsch and Carlson. An inner slope is 0 where the neighbour [secants](https://en.wikipedia.org/wiki/Secant_line) have opposite signs or one is 0. Otherwise it is a weighted [harmonic mean](https://en.wikipedia.org/wiki/Harmonic_mean) of the two secants: `(w1 + w2)/(w1/m_left + w2/m_right)`. The end slopes use a three-point formula with two limits: one against a wrong sign and one against a slope that is too large. For the knots 0 to 3 with the values 0, 1, 1, 2, the flat step keeps the slope 0 at both of its ends. The result is only C1: the value and slope have no jump, but the bend does.

**How it fits:** Pass the slopes `d` to [PiecewiseCubic::new](#piecewisecubicnew). If a smoother curve is more important than no overshoot, use [cubic_spline_slopes](#cubic_spline_slopes). For data with local bumps see [akima_slopes](#akima_slopes) and [makima_slopes](#makima_slopes).

**Inputs:**
- `x`: the knots, at least 2, finite, increasing; any unit.
- `y`: the known values, one for each knot, all finite; any unit.
- `d`: the slopes, one for each knot (an output buffer that the function fills); the slope unit is the unit of `y` divided by the unit of `x`.

**Result:** Nothing (`Ok`); the slopes are in `d`.

**It fails when:** the data are wrong (too few knots, a value that is not finite, knots that do not increase, or a slice of the wrong length), or a computed slope is too large for the number type.

**Method:** It uses a weighted mean of the neighbour secants (the lines between points), and it sets a slope to 0 where the data change direction.

**Sources:** Method: `docs/methods/pchip.md#pchip_slopes`. Source: Fritsch and Carlson (1980), SIAM Journal on Numerical Analysis 17(2), 238-246, doi:10.1137/0717021. Role: see-also. Locator: missing. Read: none, not read.

### akima_slopes

**In plain words:** Makes slopes that follow local changes of the data and are not pulled by a far point. Use it for data with a bump.

**More detail:** The [Akima spline](https://en.wikipedia.org/wiki/Akima_spline) takes the [secants](https://en.wikipedia.org/wiki/Secant_line) `m` (the slopes of the straight lines between neighbour points) and extends them by two at each end. The slope at a knot is a weighted mean of the two secants next to it. The weight of each secant is the size of the change of the secants on the opposite side of the knot. Only the four nearest secants count, so a far point does not pull on the slope. Where all weights are 0, the slope is the plain mean of the two secants. For the line `y = 3x - 1` every slope is 3.

**How it fits:** Pass the slopes `d` to [PiecewiseCubic::new](#piecewisecubicnew). For flat parts of the data use [makima_slopes](#makima_slopes) instead. For data that only rise or only fall use [pchip_slopes](#pchip_slopes); for a C2 curve use [cubic_spline_slopes](#cubic_spline_slopes).

**Inputs:**
- `x`: the knots, at least 2, finite, increasing; any unit.
- `y`: the known values, one for each knot, all finite; any unit.
- `d`: the slopes, one for each knot (an output buffer that the function fills); the slope unit is the unit of `y` divided by the unit of `x`.

**Result:** Nothing (`Ok`); the slopes are in `d`.

**It fails when:** the data are wrong (too few knots, a value that is not finite, knots that do not increase, or a slice of the wrong length), or a computed slope is too large for the number type.

**Method:** It uses the Akima (1970) weighted mean of the nearby secants.

**Sources:** Method: `docs/methods/akima.md#akima_slopes`. Source: Akima (1970), Journal of the ACM 17(4), 589-602, doi:10.1145/321607.321609. Role: formula. Locator: missing. Read: none, not read. Gap: source not read: the register has no read ref with a locator.

### makima_slopes

**In plain words:** Makes slopes like Akima, with less overshoot on flat parts. Use it for data with flat parts and bumps.

**More detail:** The secants, the end extension and the rule for a zero weight are those of [akima_slopes](#akima_slopes). The weights get one more term: `|m_(i+1) - m_i| + |m_(i+1) + m_i|/2`. The extra term keeps a flat run flat. The method is the modified Akima method (makima), after a 2019 blog post of Cleve Moler. For the line `y = 3x - 1` every slope is 3.

**How it fits:** Use it in place of [akima_slopes](#akima_slopes) when the data have flat parts or repeated values. Then pass the slopes `d` to [PiecewiseCubic::new](#piecewisecubicnew).

**Inputs:**
- `x`: the knots, at least 2, finite, increasing; any unit.
- `y`: the known values, one for each knot, all finite; any unit.
- `d`: the slopes, one for each knot (an output buffer that the function fills); the slope unit is the unit of `y` divided by the unit of `x`.

**Result:** Nothing (`Ok`); the slopes are in `d`.

**It fails when:** the data are wrong (too few knots, a value that is not finite, knots that do not increase, or a slice of the wrong length), or a computed slope is too large for the number type.

**Method:** It uses the modified Akima weights.

**Sources:** Method: `docs/methods/akima.md#makima_slopes`.

## Many points at once

Use these when you have a long sorted list of points. One pass is faster than a new search for each point.

### linear_values_sorted

**In plain words:** Gives you the values of a `Linear` curve at many points that are already in order.

**More detail:** A search for each point costs time. Here the function walks along the pieces once and moves to the next piece at each inner knot. The time is in proportion to the number of knots plus the number of points. Each value is the same value that [Linear::value](#linearvalue) gives, with the same bits. With the feature `simd` a vector kernel may do the work, with the same results. If a point is bad, the values before it are already in `out`.

**How it fits:** Build the line with [Linear::new](#linearnew) first. For a smooth curve use [cubic_values_sorted](#cubic_values_sorted). For one point call [Linear::value](#linearvalue).

**Inputs:**
- `line`: the `Linear` object.
- `t`: the points, finite and in order from small to large; same unit as the knots.
- `out`: the output buffer, with the same length as `t`.

**Result:** Nothing (`Ok`); the values are in `out`.

**It fails when:** `out` has a different length from `t`, a point is not finite, the points are not in order, a point is outside the knots and the rule is `Extrapolate::Error`, or a value is too large for the number type. The values before the first bad point are written.

**Method:** It walks forward along the knots once, so it needs time in proportion to the knots plus the points.

**Sources:** Same method as `Linear::value`.

### cubic_values_sorted

**In plain words:** Gives you the values of a `PiecewiseCubic` curve at many points that are already in order.

**More detail:** The function walks along the pieces once and moves to the next piece at each inner knot, so you do not pay for a search at each point. The time is in proportion to the number of knots plus the number of points. Each value is the value that [PiecewiseCubic::value](#piecewisecubicvalue) gives, with the same bits. The points may repeat and the list may be empty. If a point is bad, the values before it are already in `out`.

**How it fits:** Build the curve with [PiecewiseCubic::new](#piecewisecubicnew) first. For a broken line use [linear_values_sorted](#linear_values_sorted). For one point call [PiecewiseCubic::value](#piecewisecubicvalue).

**Inputs:**
- `c`: the `PiecewiseCubic` object.
- `t`: the points, finite and in order from small to large; same unit as the knots.
- `out`: the output buffer, with the same length as `t`.

**Result:** Nothing (`Ok`); the values are in `out`.

**It fails when:** `out` has a different length from `t`, a point is not finite, the points are not in order, a point is outside the knots and the rule is `Extrapolate::Error`, or a value is too large for the number type. The values before the first bad point are written.

**Method:** It walks forward along the knots once, so it needs time in proportion to the knots plus the points.

**Sources:** Same method as `PiecewiseCubic::value`.

## B-splines of any degree

A B-spline is a smooth curve of degree 0 to 7 built from knots and coefficients. Fit it with [bspline_interpolate](#bspline_interpolate) or [bspline_least_squares](#bspline_least_squares), then ask with [bspline_value](#bspline_value). Every function uses no allocation: you give the buffers.

You can use the B-spline functions in Rust, Go and Ada (package `Bspline`). See the page of each language for the call and an example.

#### bspline_interpolate

**In plain words:** Fits a smooth curve of any degree 0 to 7 through your points and gives the knots and the coefficients of the curve.

**More detail:** Not-a-knot ends: the curve is one polynomial across the first two and the last two pieces. With degree 3 the curve equals [cubic_spline_slopes](#cubic_spline_slopes) with [PiecewiseCubic::new](#piecewisecubicnew). It builds the knots and solves a banded system.

**How it fits:** Then call [bspline_value](#bspline_value). For natural or clamped ends use [bspline_interpolate_end](#bspline_interpolate_end); for knots of your own use [bspline_interpolate_knots](#bspline_interpolate_knots).

**Inputs:**
- `x`: the points, at least `k + 1`, finite, increasing; any unit.
- `y`: the known values, one for each point.
- `k`: the degree, 0 to 7.
- `t`: output, `n + k + 1` knots.
- `c`: output, `n` coefficients, in the unit of `y`.
- `work`: `bspline_work_len(n, k)` values.

**Result:** Nothing (`Ok`); `t` and `c` are filled.

**It fails when:** the data are wrong, `k` is above 7, a slice has the wrong length, or the system is singular.

**Method:** It solves a banded linear system with row pivoting.

**Example:**

```rust
use ricemath_interp::bspline::{bspline_interpolate, bspline_value};
let x = [0.0_f64, 1.0, 2.0, 3.0];
let y = [0.0, 1.0, 8.0, 27.0];
let (mut t, mut c, mut work) = ([0.0; 8], [0.0; 4], [0.0; 44]);
bspline_interpolate(&x, &y, 3, &mut t, &mut c, &mut work)?;
assert!((bspline_value(&t, &c, 3, 1.5)? - 3.375).abs() < 1e-13);
# Ok::<(), ricemath_interp::Error>(())
```

#### bspline_interpolate_end

**In plain words:** Like [bspline_interpolate](#bspline_interpolate), with the end rule of your choice: not-a-knot, natural or clamped.

**More detail:** Natural: the derivatives of order `(k+1)/2` to `k-1` are 0 at both ends. Clamped: you give the derivatives of order 1 to `(k-1)/2` at both ends. Both need an odd degree and use `n + k - 1` coefficients. Periodic ends are not available yet.

**How it fits:** Start with [bspline_interpolate](#bspline_interpolate). Evaluate with [bspline_value](#bspline_value) or [bspline_derivative](#bspline_derivative).

**Inputs:**
- `x`, `y`, `k`, `work`: as for [bspline_interpolate](#bspline_interpolate).
- `end`: `BsplineEnd::NotAKnot`, `Natural` or `Clamped { left, right }`.
- `t`: output, `n + k + 1` knots (not-a-knot) or `n + 2k`.
- `c`: output, `n` or `n + k - 1` coefficients.

**Result:** Nothing (`Ok`); `t` and `c` are filled.

**It fails when:** as [bspline_interpolate](#bspline_interpolate), the degree is even with natural or clamped ends, or `left` or `right` has the wrong length.

**Method:** It solves a banded linear system with the end rows added.

**Example:**

```rust
use ricemath_interp::{Extrapolate, bspline::{BsplineEnd, bspline_derivative, bspline_interpolate_end}};
let x = [0.0_f64, 1.0, 2.0];
let y = [0.0, 1.0, 0.0];
let (mut t, mut c, mut work) = ([0.0; 9], [0.0; 5], [0.0; 55]);
bspline_interpolate_end(&x, &y, 3, BsplineEnd::Natural, &mut t, &mut c, &mut work)?;
assert!(bspline_derivative(&t, &c, 3, 0.0, 2, Extrapolate::Error)?.abs() < 1e-12);
# Ok::<(), ricemath_interp::Error>(())
```

#### bspline_interpolate_knots

**In plain words:** Fits a curve through your points when you choose the knots.

**More detail:** The points must meet the Schoenberg-Whitney conditions: the point `x_j` lies inside the support of the basis function `j`. If not, the function fails.

**How it fits:** Use [bspline_interpolate](#bspline_interpolate) when you have no reason to pick the knots.

**Inputs:**
- `t`: the knots, `n + k + 1`, never decreasing.
- `x`, `y`: `n` points and values, `x` increasing inside `[t_k, t_n]`.
- `k`, `c` (output, `n`), `work`: as before.

**Result:** Nothing (`Ok`); `c` is filled.

**It fails when:** the knots or points are wrong, a slice has the wrong length, or the conditions fail.

**Method:** It solves a banded linear system.

**Example:**

```rust
use ricemath_interp::bspline::bspline_interpolate_knots;
let t = [0.0_f64, 0.0, 1.0, 2.0, 2.0];
let (mut c, mut work) = ([0.0; 3], [0.0; 24]);
bspline_interpolate_knots(&t, &[0.0, 1.0, 2.0], &[1.0, 3.0, 2.0], 1, &mut c, &mut work)?;
assert_eq!(c, [1.0, 3.0, 2.0]);
# Ok::<(), ricemath_interp::Error>(())
```

#### bspline_least_squares

**In plain words:** Fits a curve with the knots that you give to many noisy points, with no need to pass through them.

**More detail:** It minimises the sum of the squares of the differences. It solves the normal equations, a banded system; for bad data use a lower degree.

**How it fits:** Use [bspline_interpolate_knots](#bspline_interpolate_knots) for an exact fit.

**Inputs:**
- `t`: the knots; `x`, `y`: at least `n` points and values; `k`; `c` (output, `n`); `work`.

**Result:** Nothing (`Ok`); `c` is filled.

**It fails when:** there are fewer points than coefficients, the data are wrong or do not meet the Schoenberg-Whitney conditions.

**Method:** It solves the banded normal equations.

**Example:**

```rust
use ricemath_interp::bspline::bspline_least_squares;
let t = [0.0_f64, 0.0, 2.0, 2.0];
let (mut c, mut work) = ([0.0; 2], [0.0; 16]);
bspline_least_squares(&t, &[0.0, 1.0, 2.0], &[0.0, 1.0, 2.0], 1, &mut c, &mut work)?;
assert!(c[0].abs() < 1e-14 && (c[1] - 2.0).abs() < 1e-14);
# Ok::<(), ricemath_interp::Error>(())
```

#### bspline_value

**In plain words:** Gives the value of a B-spline curve at a point.

**More detail:** The curve is the sum of the coefficients times the basis functions of the knots.

**How it fits:** The inputs come from [bspline_interpolate](#bspline_interpolate) or [bspline_least_squares](#bspline_least_squares). For a slope or a point outside the knots use [bspline_derivative](#bspline_derivative).

**Inputs:**
- `t`: the knots, `n + k + 1`, never decreasing.
- `c`: `n` coefficients.
- `k`: the degree, 0 to 7.
- `x`: the point, inside `[t_k, t_n]`.

**Result:** The value, in the unit of `c`.

**It fails when:** the knots, the coefficients or the point are wrong, or the point is outside the knots.

**Method:** It uses the Cox-de Boor recurrence on the one piece of the point.

**Example:**

```rust
use ricemath_interp::bspline::bspline_value;
let t = [0.0_f64, 0.0, 0.0, 1.0, 1.0, 1.0];
assert_eq!(bspline_value(&t, &[0.0, 0.0, 1.0], 2, 0.5)?, 0.25);
# Ok::<(), ricemath_interp::Error>(())
```

#### bspline_derivative

**In plain words:** Gives the value or a derivative of any order of a B-spline curve, and can go outside the knots.

**More detail:** Order 0 is the value. A derivative above the degree is 0. With `Extrapolate::EndPiece` the polynomial of the first or last piece goes on.

**How it fits:** Use [bspline_value](#bspline_value) for the plain value.

**Inputs:**
- `t`, `c`, `k`, `x`: as for [bspline_value](#bspline_value).
- `order`: the order of the derivative.
- `ext`: `Extrapolate::Error` or `EndPiece`.

**Result:** The derivative, in the unit of `c` divided by the unit of `x` to the power `order`.

**It fails when:** as [bspline_value](#bspline_value); the point is outside only with `Extrapolate::Error`.

**Method:** It differences the coefficients, then uses the lower degree basis.

**Example:**

```rust
use ricemath_interp::{Extrapolate, bspline::bspline_derivative};
let t = [0.0_f64, 0.0, 0.0, 1.0, 1.0, 1.0];
let c = [0.0, 0.0, 1.0];
assert_eq!(bspline_derivative(&t, &c, 2, 0.5, 1, Extrapolate::Error)?, 1.0);
# Ok::<(), ricemath_interp::Error>(())
```

#### bspline_integral

**In plain words:** Gives the area under a B-spline curve between two points.

**More detail:** The result changes sign when `a` is above `b`. It costs `O(n)`.

**How it fits:** Use the same inputs as [bspline_value](#bspline_value).

**Inputs:**
- `t`, `c`, `k`: as for [bspline_value](#bspline_value).
- `a`, `b`: the limits, inside `[t_k, t_n]`.

**Result:** The integral, in the unit of `c` times the unit of `x`.

**It fails when:** the knots, the coefficients or a limit are wrong, or a limit is outside the knots.

**Method:** It uses the basis of the next higher degree.

**Example:**

```rust
use ricemath_interp::bspline::bspline_integral;
let t = [0.0_f64, 0.0, 0.0, 1.0, 1.0, 1.0];
let v = bspline_integral(&t, &[0.0, 0.0, 1.0], 2, 0.0, 1.0)?;
assert!((v - 1.0 / 3.0).abs() < 1e-15);
# Ok::<(), ricemath_interp::Error>(())
```

#### bspline_insert_knot

**In plain words:** Adds one knot to a curve without changing the curve.

**More detail:** Boehm's method. Use it to get more freedom in the knots, or to split a curve.

**How it fits:** Evaluate either curve with [bspline_value](#bspline_value).

**Inputs:**
- `t`, `c`, `k`: the curve.
- `x`: the new knot, inside `[t_k, t_n]`, at most `k` times in `t` already.
- `t_out`, `c_out`: outputs, one longer than `t` and `c`.

**Result:** Nothing (`Ok`); `t_out` and `c_out` are filled.

**It fails when:** an input is wrong, a length is wrong, or the knot occurs `k + 1` times already.

**Method:** It blends neighbour coefficients with weights from the knots.

**Example:**

```rust
use ricemath_interp::bspline::bspline_insert_knot;
let t = [0.0_f64, 0.0, 1.0, 1.0];
let (mut t2, mut c2) = ([0.0; 5], [0.0; 3]);
bspline_insert_knot(&t, &[1.0, 3.0], 1, 0.5, &mut t2, &mut c2)?;
assert_eq!(c2, [1.0, 2.0, 3.0]);
# Ok::<(), ricemath_interp::Error>(())
```

#### bspline_basis

**In plain words:** Gives the `k + 1` basis functions that are not zero at a point.

**More detail:** The values are not negative and add up to 1. The result is the span index `i`: entry `m` belongs to function `i - k + m`.

**How it fits:** Most users want [bspline_value](#bspline_value). For derivatives of the basis see [bspline_basis_derivs](#bspline_basis_derivs).

**Inputs:**
- `t`, `k`, `x`: as for [bspline_value](#bspline_value).
- `out`: at least `k + 1` values (output).

**Result:** The span index.

**It fails when:** the knots or the point are wrong, the point is outside, or `out` is too short.

**Method:** Cox-de Boor recurrence.

**Example:**

```rust
use ricemath_interp::bspline::bspline_basis;
let t = [0.0_f64, 0.0, 0.0, 1.0, 1.0, 1.0];
let mut out = [0.0; 3];
bspline_basis(&t, 2, 0.5, &mut out)?;
assert_eq!(out, [0.25, 0.5, 0.25]);
# Ok::<(), ricemath_interp::Error>(())
```

#### bspline_basis_derivs

**In plain words:** Gives the derivatives of the basis functions that are not zero at a point.

**More detail:** Row `r` (`out[r*(k+1) + m]`) holds the derivative of order `r`. At a knot the right-hand derivative is given.

**How it fits:** See [bspline_basis](#bspline_basis) for the values.

**Inputs:**
- `t`, `k`, `x`: as for [bspline_basis](#bspline_basis).
- `order`: 0 to `k`.
- `out`: `(order + 1)(k + 1)` values (output).

**Result:** The span index.

**It fails when:** as [bspline_basis](#bspline_basis), or `order` is above `k`.

**Method:** Differencing of the coefficients.

**Example:**

```rust
use ricemath_interp::bspline::bspline_basis_derivs;
let t = [0.0_f64, 0.0, 1.0, 1.0];
let mut out = [0.0; 4];
bspline_basis_derivs(&t, 1, 0.25, 1, &mut out)?;
assert_eq!(out, [0.75, 0.25, -1.0, 1.0]);
# Ok::<(), ricemath_interp::Error>(())
```

#### bspline_work_len

Java has `Interp.bsplineWorkLen(nCoef, k)` for this size. The result holds the unsigned C size in a Java `long`, with `-1L` on overflow.

**In plain words:** Tells how long the work buffer of the fitting functions must be.

**More detail:** It is `n * (3k + 2)` for `n` coefficients and degree `k`.

**How it fits:** Call it before [bspline_interpolate](#bspline_interpolate).

**Inputs:**
- `n_coef`: the number of coefficients; `k`: the degree.

**Result:** The length.

**It fails when:** it never fails.

**Method:** A formula.

**Example:**

```rust
use ricemath_interp::bspline::bspline_work_len;
assert_eq!(bspline_work_len(10, 3), 110);
# Ok::<(), ricemath_interp::Error>(())
```

## Smoothing noisy data

You can use the smoothing functions in Rust, Go and Ada (package `Smoothing`).

A smoothing spline is a smooth curve that follows noisy points without passing through each one. The number `lambda` sets the balance: 0 gives a curve through every point, a very large value gives a straight line. Choose it with [smoothing_spline_gcv](#smoothing_spline_gcv) when you have no better idea, with [smoothing_spline_sse](#smoothing_spline_sse) when you know how large the error may be, or give it yourself to [smoothing_spline_lambda](#smoothing_spline_lambda). The result is the fitted values and the slopes at your points: pass them to `PiecewiseCubic::new` to read the curve anywhere. Every function uses no allocation: you give the buffers, [smoothing_spline_work_len](#smoothing_spline_work_len) gives the size of the work buffer.

#### smoothing_spline_lambda

**In plain words:** Fits a smooth curve to noisy points for a smoothing number `lambda` that you give.

**More detail:** It minimises the weighted sum of the squared distances from the points plus `lambda` times the integral of the squared bend of the curve. The time grows in step with the number of points.

**How it fits:** If you do not know `lambda`, use [smoothing_spline_gcv](#smoothing_spline_gcv) or [smoothing_spline_sse](#smoothing_spline_sse).

**Inputs:**
- `x`: the points, strictly increasing, at least 3.
- `y`: the values, in any unit.
- `w`: `None` for equal weights, or one weight above 0 for each point (for example 1 over the variance).
- `lambda`: 0 or more, in the unit of `x` cubed per weight.
- `fit`, `slopes` (output): the fitted values and the slopes at the points.
- `work`: at least `smoothing_spline_work_len(n)` values.

**Result:** `lambda`, the effective degrees of freedom `edf` (between 2 and `n`) and the weighted squared error `sse`, read with `.lambda()`, `.edf()` and `.sse()`.

**It fails when:** there are fewer than 3 points, the points are not in order or not finite, a length is wrong, a weight is 0 or less, `lambda` is negative or not finite, the work buffer is too short, or the number is too large for the number type.

**Method:** It solves a banded system of 5 diagonals by a factorisation, and gets the degrees of freedom from the band of the inverse.

**Example:**

```rust
use ricemath_interp::smoothing::smoothing_spline_lambda;
let x = [0.0_f64, 1.0, 2.0, 3.0];
let y = [1.0, 3.0, 5.0, 7.0];
let (mut fit, mut slopes, mut work) = ([0.0; 4], [0.0; 4], [0.0; 28]);
let r = smoothing_spline_lambda(&x, &y, None, 0.5, &mut fit, &mut slopes, &mut work)?;
assert!((fit[2] - 5.0).abs() < 1e-12 && r.edf() > 2.0 && r.edf() < 4.0);
# Ok::<(), ricemath_interp::Error>(())
```

#### smoothing_spline_sse

**In plain words:** Fits a smooth curve whose squared error from the points is a size that you give.

**More detail:** The squared error grows as `lambda` grows, so one `lambda` gives your size. It finds it by halving the search interval of `lambda` about 100 times.

**How it fits:** Use it when you know the noise: the target is about the number of points times the variance of the noise. Use [smoothing_spline_lambda](#smoothing_spline_lambda) for a fixed `lambda`.

**Inputs:**
- The same as [smoothing_spline_lambda](#smoothing_spline_lambda), but `target` instead of `lambda`: the weighted squared error, above 0 and below that of the least-squares line.

**Result:** The same as [smoothing_spline_lambda](#smoothing_spline_lambda); `sse` equals `target` to about 9 digits.

**It fails when:** the same as [smoothing_spline_lambda](#smoothing_spline_lambda), or `target` is 0 or less, not finite, as large as the error of a straight line, or smaller than the error at the smallest `lambda` of the search.

**Method:** Bisection of the logarithm of `lambda`, each step one banded solve.

**Example:**

```rust
use ricemath_interp::smoothing::smoothing_spline_sse;
let x = [0.0_f64, 1.0, 2.0, 3.0, 4.0];
let y = [0.1, 0.9, 2.2, 2.9, 4.1];
let (mut fit, mut slopes, mut work) = ([0.0; 5], [0.0; 5], [0.0; 35]);
let r = smoothing_spline_sse(&x, &y, None, 0.01, &mut fit, &mut slopes, &mut work)?;
assert!((r.sse() - 0.01).abs() < 1e-8);
# Ok::<(), ricemath_interp::Error>(())
```

#### smoothing_spline_gcv

**In plain words:** Fits a smooth curve and picks the smoothing number `lambda` for you from the data.

**More detail:** It uses generalised cross-validation: the score is the squared error divided by the square of the degrees of freedom that the fit does not use. It scans `lambda` and then narrows the best interval.

**How it fits:** It is the call to use when you know neither `lambda` nor the noise. If the score is lowest at an end of the search range, the end value is returned (the data look like a line, or need no smoothing).

**Inputs:**
- The same as [smoothing_spline_lambda](#smoothing_spline_lambda) without `lambda`.

**Result:** The same as [smoothing_spline_lambda](#smoothing_spline_lambda), with the `lambda` found.

**It fails when:** the same as [smoothing_spline_lambda](#smoothing_spline_lambda), apart from `lambda`.

**Method:** A scan of two points for each factor of 10 of `lambda`, then 30 halvings; about 110 banded solves.

**Example:**

```rust
use ricemath_interp::smoothing::smoothing_spline_gcv;
let x = [0.0_f64, 1.0, 2.0, 3.0, 4.0, 5.0, 6.0];
let y = [0.1, 0.8, 2.3, 2.9, 4.2, 4.9, 6.1];
let (mut fit, mut slopes, mut work) = ([0.0; 7], [0.0; 7], [0.0; 49]);
let r = smoothing_spline_gcv(&x, &y, None, &mut fit, &mut slopes, &mut work)?;
assert!(r.lambda() > 0.0 && r.edf() < 7.0);
# Ok::<(), ricemath_interp::Error>(())
```

#### smoothing_spline_work_len

Java has `Interp.smoothingSplineWorkLen(n)` for this size. The result holds the unsigned C size in a Java `long`, with `-1L` on overflow.

**In plain words:** Tells you how long the work buffer of the smoothing splines must be.

**More detail:** It is 7 times the number of points.

**How it fits:** Call it once, then give a buffer of that length to the three smoothing functions.

**Inputs:**
- `n`: the number of points.

**Result:** The length, a count.

**It fails when:** it never fails.

**Method:** It multiplies by 7.

**Example:**

```rust
use ricemath_interp::smoothing::smoothing_spline_work_len;
assert_eq!(smoothing_spline_work_len(10), 70);
```

## Surfaces on a grid

These functions work with values on a rectangular grid, such as a table of height by position. `z[i * ny + j]` is the value at `(x[i], y[j])`.

### bilinear

**In plain words:** Tells you the height of a surface at one point when you know the heights on a grid. It is simple and fast, and the surface has creases.

**More detail:** The grid is [rectilinear](https://en.wikipedia.org/wiki/Regular_grid): the spacing in `x` and in `y` may be uneven. The point lies in one cell with the four corner values. The function does [linear interpolation](https://en.wikipedia.org/wiki/Linear_interpolation) along `x` on the two edges of the cell, then along `y` between the two results. This is [bilinear interpolation](https://en.wikipedia.org/wiki/Bilinear_interpolation). The surface has no jump, but its slopes jump at the edges of the cells. For the grid `x = [0, 1]`, `y = [0, 2]` and `z = [2, 8, 1, 7]` (the surface `z = 2 - x + 3y`), the point `[0.5, 1]` gives `[4.5, -1.0, 3.0]`.

**How it fits:** For a smooth surface on the same grid call [bicubic_slopes](#bicubic_slopes) and [bicubic](#bicubic). The one-dimensional form is [Linear](#linearnew). Remember that `z` is stored with `y` varying fastest.

![One grid cell. The corner values are 2, 8, 1 and 7. The point [0.5, 1] in the middle gives the value 4.5, the slope -1 in x and the slope 3 in y.](../images/bilinear-cell.svg)

**Inputs:**
- `x`: the knots in the first direction, at least 2, finite, increasing.
- `y`: the knots in the second direction, at least 2, finite, increasing.
- `z`: the values, `x.len() * y.len()` numbers, all finite.
- `p`: the point, a pair `[x, y]`, finite.
- `extrapolate`: what to do for a point outside the knots, `Extrapolate::Error` (give an error) or `Extrapolate::EndPiece` (continue the end piece).

**Result:** Three numbers: the value, the slope in the `x` direction, the slope in the `y` direction.

**It fails when:** a grid or `z` is wrong, `p` is not finite, `p` is outside the grid and the rule is `Extrapolate::Error`, or the result is too large for the number type.

**Method:** It does linear interpolation in one direction, then in the other.

**Sources:** Method: `docs/methods/bilinear.md#bilinear`.

### bicubic_slopes

**In plain words:** Makes the slopes that `bicubic` needs. Call it once for each grid.

**More detail:** A smooth surface needs three numbers at each grid point: the slope along `x` (`zx`), the slope along `y` (`zy`) and the cross slope (`zxy`). Each is found with a not-a-knot [cubic spline](https://en.wikipedia.org/wiki/Spline_(mathematics)) along a row or a column, so this is a tensor-product method (see [bicubic interpolation](https://en.wikipedia.org/wiki/Bicubic_interpolation)). The output `slopes` holds the three blocks in this order, each with `x.len() * y.len()` numbers. Two knots on an axis give a line and three give a parabola. For the grid `[0, 1]` by `[0, 1]` with `z = [0, 2, 1, 3]`, the first four slopes (`zx`) are all 1.

**How it fits:** Call it once for each grid, then call [bicubic](#bicubic) for each point with the same `slopes`. It calls [cubic_spline_slopes](#cubic_spline_slopes) for each line. Slopes that you made for another `z` give a wrong surface.

**Inputs:**
- `x`: the knots in the first direction, at least 2, finite, increasing.
- `y`: the knots in the second direction, at least 2, finite, increasing.
- `z`: the values, `x.len() * y.len()` numbers, all finite.
- `work`: a buffer, at least 3 times the larger of `x.len()` and `y.len()`.
- `slopes`: the output buffer, exactly 3 times `x.len() * y.len()` numbers: first the slope in `x`, then in `y`, then the cross slope.

**Result:** Nothing (`Ok`); the slopes are in `slopes`.

**It fails when:** a grid or `z` is wrong, `work` or `slopes` has the wrong length, or a slope is too large for the number type.

**Method:** It fits a not-a-knot cubic spline along each row and each column.

**Sources:** Method: `docs/methods/bicubic.md#bicubic_slopes`.

### bicubic

**In plain words:** Tells you the height of a smooth surface at one point when you know the heights on a grid. Use it when a surface with creases is not good enough.

**More detail:** In the cell of the point, the function does cubic [Hermite](https://en.wikipedia.org/wiki/Cubic_Hermite_spline) interpolation along `x` on both `y` edges of the cell. It then does Hermite interpolation along `y` between the two results. The slopes of the result come from the derivatives of the same steps. The surface and its slopes have no jump across the cells. For the grid `[0, 1]` by `[0, 1]` with `z = [0, 2, 1, 3]`, the point `[0.5, 0.5]` gives `[1.5, 1.0, 2.0]`. This is [bicubic interpolation](https://en.wikipedia.org/wiki/Bicubic_interpolation).

**How it fits:** Call [bicubic_slopes](#bicubic_slopes) first and pass its `slopes` here. If a surface with creases is good enough, [bilinear](#bilinear) is cheaper and never overshoots.

**Inputs:**
- `x`: the knots in the first direction, at least 2, finite, increasing.
- `y`: the knots in the second direction, at least 2, finite, increasing.
- `z`: the values, `x.len() * y.len()` numbers, all finite.
- `slopes`: the numbers made by `bicubic_slopes` for the same grid.
- `p`: the point, a pair `[x, y]`, finite.
- `extrapolate`: what to do for a point outside the knots, `Extrapolate::Error` (give an error) or `Extrapolate::EndPiece` (continue the end piece).

**Result:** Three numbers: the value, the slope in the `x` direction, the slope in the `y` direction.

**It fails when:** a grid, `z` or `slopes` is wrong, `p` is not finite, `p` is outside the grid and the rule is `Extrapolate::Error`, or the result is too large for the number type.

**Method:** It evaluates a cubic patch (a small surface piece) built from the values and the slopes at the four corners of the cell.

**Sources:** Method: `docs/methods/bicubic.md#bicubic`.

## Grids in 3 and more dimensions

These functions are in the module `ricemath_interp::ndgrid`. They work like the 2-D functions above, with any number of axes from 1 to 8 for linear and nearest lookup, and 3 axes for the smooth tricubic method. Use `use ricemath_interp::ndgrid::{...}`.

Java also has `Interp.tricubicSlopesLen(nx, ny, nw)` to query the number of slope values.

The same functions are in the C library (`rm_interp_linear_nd`, `rm_interp_linear_nd_grad`, `rm_interp_linear3`, `rm_interp_nearest_nd`, `rm_interp_tricubic_slopes`, `rm_interp_tricubic`), C#, Java, Python, Go (`LinearND`, `LinearNDGrad`, `Linear3`, `NearestND`, `TricubicSlopes`, `Tricubic`), Ada (package `Ricemath_Interp.Ndgrid`), JavaScript (`linearNd`, `linearNdGrad`, `nearestNd`, `linear3`, `tricubicSlopes`, `tricubic`) and Excel (`LINEAR_ND`, `LINEAR_ND_GRAD`, `NEAREST_ND`, `LINEAR3`, `TRICUBIC_SLOPES`, `TRICUBIC`). JavaScript and Excel have no `tricubic_slopes_len`: the slopes function gives the right number of values. In C the axes go in one array with one length for each axis. See the page of each language.

#### linear_nd

**In plain words:** Tells you the value of a table with 1 to 8 axes at one point, with straight-line steps.

**More detail:** The grid may have uneven spacing. The point lies in one cell with `2^N` corner values. The function does [linear interpolation](https://en.wikipedia.org/wiki/Linear_interpolation) along the first axis, then the next, and so on. For 2 axes the result is the same as [bilinear](#bilinear), bit for bit.

**How it fits:** Use [linear_nd_grad](#linear_nd_grad) when you also need the slopes, [linear3](#linear3) for 3 axes, and [nearest_nd](#nearest_nd) for codes that must not be mixed.

**Inputs:**
- `axes`: one list of knots for each axis (1 to 8 axes), each with at least 2 finite, increasing knots; any unit.
- `z`: the values, one for each grid point, all finite. The last axis varies fastest: with 3 axes, `z[(i * n1 + j) * n2 + k]` is the value at `(axes[0][i], axes[1][j], axes[2][k])`.
- `p`: the point, one coordinate for each axis, finite.
- `outside`: what to do for a point outside the grid: `Outside::Error` (give an error), `Outside::Edge` (use the edge value) or `Outside::Extend` (continue the end cell).

**Result:** One number: the value, in the unit of `z`.

**It fails when:** the number of axes is not 1 to 8, `axes` or `z` is wrong, `p` has the wrong length or is not finite, `p` is outside the grid and the rule is `Outside::Error`, or the result is too large for the number type.

**Method:** It folds the corner values one axis at a time.

**Example:**
```rust
use ricemath_interp::ndgrid::{Outside, linear_nd};
let x = [0.0_f64, 1.0];
let y = [0.0, 2.0];
let w = [0.0, 4.0];
let z = [1.0, 13.0, 5.0, 17.0, 2.0, 14.0, 6.0, 18.0]; // 1 + x + 2y + 3w
assert_eq!(linear_nd(&[&x, &y, &w], &z, &[0.5, 1.0, 2.0], Outside::Error), Ok(9.5));
```

#### linear_nd_grad

**In plain words:** The same as `linear_nd`, and it also gives the slope along each axis.

**More detail:** The slope along an axis is the difference of the two folded values along that axis, divided by the cell width. The slope jumps at the cell faces. With `Outside::Edge` the slope of an axis that was moved to the edge is 0.

**How it fits:** Call it instead of [linear_nd](#linear_nd) when you need the slopes. [linear3](#linear3) is the form for 3 axes.

**Inputs:**
- `axes`: one list of knots for each axis (1 to 8 axes), each with at least 2 finite, increasing knots; any unit.
- `z`: the values, one for each grid point, all finite. The last axis varies fastest: with 3 axes, `z[(i * n1 + j) * n2 + k]` is the value at `(axes[0][i], axes[1][j], axes[2][k])`.
- `p`: the point, one coordinate for each axis, finite.
- `outside`: what to do for a point outside the grid: `Outside::Error` (give an error), `Outside::Edge` (use the edge value) or `Outside::Extend` (continue the end cell).
- `grad`: the output, one number for each axis.

**Result:** The value. The slopes are in `grad`, in the unit of `z` per unit of the axis.

**It fails when:** `grad` has the wrong length, or `axes` or `z` is wrong, `p` has the wrong length or is not finite, `p` is outside the grid and the rule is `Outside::Error`, or the result is too large for the number type.

**Method:** It folds the corner values; on the axis of the slope it takes the difference over the cell width.

**Example:**
```rust
use ricemath_interp::ndgrid::{Outside, linear_nd_grad};
let x = [0.0_f64, 1.0];
let y = [0.0, 2.0];
let z = [1.0, 5.0, 2.0, 6.0]; // 1 + x + 2y
let mut grad = [0.0; 2];
let v = linear_nd_grad(&[&x, &y], &z, &[0.5, 1.0], Outside::Error, &mut grad).unwrap();
assert_eq!((v, grad), (3.5, [1.0, 2.0]));
```

#### linear3

**In plain words:** Tells you the value of a 3-D table at one point, with the three slopes.

**More detail:** It is `linear_nd_grad` with 3 axes `x`, `y` and `w`. `z[(i * ny + j) * nw + k]` is the value at `(x[i], y[j], w[k])`.

**How it fits:** For a smooth function on the same grid call [tricubic_slopes](#tricubic_slopes) and [tricubic](#tricubic).

**Inputs:**
- `x`, `y`, `w`: the knots of the three axes.
- `z`: the values, one for each grid point, all finite. The last axis varies fastest: with 3 axes, `z[(i * n1 + j) * n2 + k]` is the value at `(axes[0][i], axes[1][j], axes[2][k])`.
- `p`: the point `[x, y, w]`.
- `outside`: what to do for a point outside the grid: `Outside::Error` (give an error), `Outside::Edge` (use the edge value) or `Outside::Extend` (continue the end cell).

**Result:** Four numbers: the value, then the slopes along `x`, `y` and `w`.

**It fails when:** `axes` or `z` is wrong, `p` has the wrong length or is not finite, `p` is outside the grid and the rule is `Outside::Error`, or the result is too large for the number type.

**Method:** Linear interpolation along each axis in turn.

**Example:**
```rust
use ricemath_interp::ndgrid::{Outside, linear3};
let a = [0.0_f64, 1.0];
let z = [0.0, 3.0, 2.0, 5.0, 1.0, 4.0, 3.0, 6.0]; // x + 2y + 3w
assert_eq!(linear3(&a, &a, &a, &z, [0.5, 0.5, 0.5], Outside::Error), Ok([3.0, 1.0, 2.0, 3.0]));
```

#### nearest_nd

**In plain words:** Gives the value of the grid point that is nearest to your point.

**More detail:** On each axis it takes the knot of least distance; at the middle of two knots it takes the lower one. It never makes a new value, so it is right for codes and classes.

**How it fits:** For a value between the grid points use [linear_nd](#linear_nd).

**Inputs:**
- `axes`: one list of knots for each axis (1 to 8 axes), each with at least 2 finite, increasing knots; any unit.
- `z`: the values, one for each grid point, all finite. The last axis varies fastest: with 3 axes, `z[(i * n1 + j) * n2 + k]` is the value at `(axes[0][i], axes[1][j], axes[2][k])`.
- `p`: the point, one coordinate for each axis, finite.
- `outside`: what to do for a point outside the grid: `Outside::Error` (give an error), `Outside::Edge` (use the edge value) or `Outside::Extend` (continue the end cell). With `Edge` and `Extend` the edge knot is used.

**Result:** One number: a value of `z`.

**It fails when:** the number of axes is not 1 to 8, `axes` or `z` is wrong, `p` has the wrong length or is not finite, `p` is outside the grid and the rule is `Outside::Error`, or the result is too large for the number type.

**Method:** It picks the nearest knot on each axis.

**Example:**
```rust
use ricemath_interp::ndgrid::{Outside, nearest_nd};
let x = [0.0_f64, 1.0, 4.0];
let y = [0.0, 1.0];
let z = [1.0, 2.0, 3.0, 4.0, 5.0, 6.0];
assert_eq!(nearest_nd(&[&x, &y], &z, &[3.0, 0.2], Outside::Error), Ok(5.0));
```

#### tricubic_slopes_len

**In plain words:** Tells you how long the `slopes` buffer of `tricubic_slopes` must be.

**More detail:** The length is `7 * nx * ny * nw`.

**How it fits:** Use it to size the buffer before you call [tricubic_slopes](#tricubic_slopes).

**Inputs:**
- `nx`, `ny`, `nw`: the number of knots on each axis.

**Result:** The length.

**It fails when:** It does not fail.

**Method:** It multiplies.

**Example:**
```rust
assert_eq!(ricemath_interp::ndgrid::tricubic_slopes_len(2, 3, 4), 168);
```

#### tricubic_slopes

**In plain words:** Makes the slopes that `tricubic` needs. Call it once for each grid.

**More detail:** A smooth 3-D function needs 7 numbers at each grid point: the slopes `zx`, `zy`, `zxy`, `zw`, `zxw`, `zyw` and `zxyw`. Each is a not-a-knot [cubic spline](https://en.wikipedia.org/wiki/Spline_(mathematics)) slope along one axis, the same as in [bicubic_slopes](#bicubic_slopes).

**How it fits:** Call it once, then call [tricubic](#tricubic) for each point with the same `slopes`.

**Inputs:**
- `x`, `y`, `w`: the knots of the three axes, at least 2 each.
- `z`: the values, one for each grid point, all finite. The last axis varies fastest: with 3 axes, `z[(i * n1 + j) * n2 + k]` is the value at `(axes[0][i], axes[1][j], axes[2][k])`.
- `work`: a buffer, at least 3 times the longest axis.
- `slopes`: the output, exactly `tricubic_slopes_len(nx, ny, nw)` numbers, 7 blocks in the order above.

**Result:** Nothing (`Ok`); the slopes are in `slopes`.

**It fails when:** an axis or `z` is wrong, `work` is too short, `slopes` has the wrong length, or a slope is too large for the number type.

**Method:** It fits a not-a-knot spline along each line of each block.

**Example:**
```rust
use ricemath_interp::ndgrid::tricubic_slopes;
let a = [0.0_f64, 1.0];
let z = [0.0, 3.0, 2.0, 5.0, 1.0, 4.0, 3.0, 6.0];
let mut slopes = [0.0; 56];
tricubic_slopes(&a, &a, &a, &z, &mut [0.0; 6], &mut slopes).unwrap();
```

#### tricubic

**In plain words:** Tells you the value of a smooth 3-D function at one point, with the three slopes.

**More detail:** In the cell of the point the function does cubic [Hermite](https://en.wikipedia.org/wiki/Cubic_Hermite_spline) interpolation along `x` on the four edges of the cell, then along `y`, then along `w`. It is the tensor form of [bicubic](#bicubic). A function that is a cubic in each variable is returned within rounding when each axis has at least 4 knots.

**How it fits:** Call [tricubic_slopes](#tricubic_slopes) first. If a function with creases is good enough, [linear3](#linear3) is cheaper and never overshoots.

**Inputs:**
- `x`, `y`, `w`: the knots of the three axes.
- `z`: the values, one for each grid point, all finite. The last axis varies fastest: with 3 axes, `z[(i * n1 + j) * n2 + k]` is the value at `(axes[0][i], axes[1][j], axes[2][k])`.
- `slopes`: the numbers made by `tricubic_slopes` for the same grid.
- `p`: the point `[x, y, w]`.
- `outside`: what to do for a point outside the grid: `Outside::Error` (give an error), `Outside::Edge` (use the edge value) or `Outside::Extend` (continue the end cell).

**Result:** Four numbers: the value, then the slopes along `x`, `y` and `w`.

**It fails when:** `axes` or `z` is wrong, `p` has the wrong length or is not finite, `p` is outside the grid and the rule is `Outside::Error`, or the result is too large for the number type. It also fails when `slopes` has the wrong length.

**Method:** It evaluates a cubic block built from the 8 numbers at each of the 8 corners of the cell.

**Example:**
```rust
use ricemath_interp::ndgrid::{Outside, tricubic, tricubic_slopes};
let a = [0.0_f64, 1.0, 2.0, 3.0];
let z: Vec<f64> = (0..64).map(|i| (i / 16) as f64 + 2.0 * ((i / 4) % 4) as f64).collect();
let mut slopes = [0.0; 448];
tricubic_slopes(&a, &a, &a, &z, &mut [0.0; 12], &mut slopes).unwrap();
let r = tricubic(&a, &a, &a, &z, &slopes, [1.5, 0.5, 2.5], Outside::Error).unwrap();
assert!((r[0] - 2.5).abs() < 1e-12);
```

## Scattered points

These functions are in the module `ricemath_interp::scattered`. They give a smooth surface through points that do not lie on a grid, in 1, 2 or 3 dimensions. Use `use ricemath_interp::scattered::{...}`. Fit once with `rbf_fit`, then call `rbf_value` for each point. `idw_value` needs no fit. The choice `Kernel` is `ThinPlate`, `Cubic`, `Gaussian` or `Multiquadric`.

Java also has `Interp.rbfTailLen(kernel, dim)`, `Interp.rbfCoefLen(kernel, dim, n)` and `Interp.rbfWorkLen(kernel, dim, n)` for the RBF buffer sizes. These helpers return an unsigned C size in a Java `long`, with `-1L` on overflow.

The same functions are in the C library (`rm_interp_rbf_fit`, `rm_interp_rbf_value`, `rm_interp_idw_value`), C#, Java, Python, Go (`RBFFit`, `RBFValue`, `IDWValue`), Ada (package `Ricemath_Interp.Scattered`), JavaScript (`rbfFit`, `rbfValue`, `idwValue`) and Excel (`RBF_FIT`, `RBF_VALUE`, `IDW_VALUE`). JavaScript and Excel have no `rbf_tail_len`, `rbf_coef_len` or `rbf_work_len`: the fit gives the right number of coefficients. Their fit takes at most 4096 points. See the page of each language.

#### rbf_tail_len

**In plain words:** Tells you how many extra terms (a flat or tilted plane) the kernel adds after the point weights.

**You give it:**
- `kernel`: the kernel.
- `dim`: the number of dimensions, 1, 2 or 3.

**Result:** A count: `dim + 1` for `ThinPlate` and `Cubic`, 1 for `Multiquadric`, 0 for `Gaussian`.

**It fails when:** It never fails; `rbf_fit` rejects a bad `dim`.

**Method:** It counts the terms of the polynomial tail that the kernel needs.

**Example:**
```rust
use ricemath_interp::scattered::{Kernel, rbf_tail_len};
assert_eq!(rbf_tail_len(Kernel::ThinPlate, 2), 3);
```

#### rbf_coef_len

**In plain words:** Tells you how long the `coef` slice must be for `n` points.

**You give it:**
- `kernel`, `dim`: as above.
- `n`: the number of points.

**Result:** A count of numbers: `n` plus the tail length.

**It fails when:** It never fails.

**Method:** It adds `n` and `rbf_tail_len`.

**Example:**
```rust
use ricemath_interp::scattered::{Kernel, rbf_coef_len};
assert_eq!(rbf_coef_len(Kernel::Cubic, 3, 10), 14);
```

#### rbf_work_len

**In plain words:** Tells you how long the `work` slice must be for the fit.

**You give it:**
- `kernel`, `dim`, `n`: as above.

**Result:** A count of numbers: the square of `rbf_coef_len`. It stops at the largest `usize` for a huge `n`.

**It fails when:** It never fails.

**Method:** It squares the size of the system. For `n` points the fit needs about `8 N^2` bytes in `f64`; about 1000 points is a sensible largest size.

**Example:**
```rust
use ricemath_interp::scattered::{Kernel, rbf_work_len};
assert_eq!(rbf_work_len(Kernel::Gaussian, 2, 5), 25);
```

#### rbf_fit

**In plain words:** Fits a smooth surface to scattered points and stores its numbers in `coef`.

**You give it:**
- `kernel`: the kernel.
- `dim`: 1, 2 or 3.
- `pts`: the coordinates, `n * dim` numbers, one point after the other.
- `y`: the `n` values.
- `shape`: for `Gaussian` and `Multiquadric`, a number above 0 (1 / length). The other kernels ignore it.
- `smoothing`: 0 or more. 0 makes the surface pass through every point; a larger number smooths it.
- `work`: scratch memory of `rbf_work_len` numbers.
- `coef`: the output, `rbf_coef_len` numbers.

**Result:** An estimate of the condition number. A large number means the result is less exact.

**It fails when:** `dim`, `shape` or `smoothing` is out of range, a number is not finite, a slice has the wrong length, two points are equal (the error names both), or the system is too badly conditioned for a safe answer.

**Method:** It solves the linear system of the radial basis function model with Gaussian elimination.

**Example:**
```rust
use ricemath_interp::scattered::{Kernel, rbf_coef_len, rbf_fit, rbf_value, rbf_work_len};
let pts = [0.0_f64, 0.0, 1.0, 0.0, 0.0, 1.0, 1.0, 1.0];
let y = [1.0, 3.0, 4.0, 6.0];
let mut work = vec![0.0; rbf_work_len(Kernel::ThinPlate, 2, 4)];
let mut coef = vec![0.0; rbf_coef_len(Kernel::ThinPlate, 2, 4)];
rbf_fit(Kernel::ThinPlate, 2, &pts, &y, 1.0, 0.0, &mut work, &mut coef).unwrap();
let v = rbf_value(Kernel::ThinPlate, 2, &pts, &coef, 1.0, &[0.5, 0.5]).unwrap();
assert!((v - 3.5_f64).abs() < 1e-12);
```

#### rbf_value

**In plain words:** Tells you the value of a fitted surface at one point.

**You give it:**
- `kernel`, `dim`, `pts`, `shape`: the same as for `rbf_fit`.
- `coef`: the numbers that `rbf_fit` made.
- `p`: the point, `dim` numbers.

**Result:** One number, in the unit of `y`. Outside the points the surface is extended and can be far from the truth.

**It fails when:** `dim`, `shape`, `p` or `coef` is wrong, a number is not finite, or the result is too large for the number type.

**Method:** It adds the weighted kernel values and the tail. The work grows with the number of points.

**Example:**
```rust
use ricemath_interp::scattered::{Kernel, rbf_fit, rbf_value};
let pts = [0.0_f64, 1.0, 2.0, 3.0];
let y = [0.0, 1.0, 4.0, 9.0];
let mut work = [0.0; 36];
let mut coef = [0.0; 6];
rbf_fit(Kernel::Cubic, 1, &pts, &y, 1.0, 0.0, &mut work, &mut coef).unwrap();
let v = rbf_value(Kernel::Cubic, 1, &pts, &coef, 1.0, &[2.0]).unwrap();
assert!((v - 4.0_f64).abs() < 1e-12);
```

#### idw_value

**In plain words:** Tells you a value between scattered points by averaging them, near points counting more.

**You give it:**
- `dim`: 1, 2 or 3.
- `pts`, `y`: the points and values.
- `power`: a whole number of 1 or more; 2 is usual.
- `p`: the point.

**Result:** One number between the smallest and the largest `y`. At a data point it is that value.

**It fails when:** `dim`, `power` or `p` is wrong, there is no point, a number is not finite, or a slice has the wrong length.

**Method:** It weights each value by one over the distance to the power `power`.

**Example:**
```rust
use ricemath_interp::scattered::idw_value;
let pts = [0.0_f64, 1.0];
let y = [10.0, 20.0];
assert_eq!(idw_value(1, &pts, &y, 2, &[0.5]).unwrap(), 15.0);
```

## Values with uncertainty

These functions are in the module `ricemath_interp::uncertain`. Each table point has an uncertainty; they give the uncertainty of a value between the points. Use `use ricemath_interp::uncertain::{...}`. The result is `(value, u)`; `pchip_u` and `akima_u` add a flag `rule_switch` (`true` means the first-order result is not reliable: use a Monte Carlo run). The cubic functions need a work slice (`work`) of `3 n`, `4 n` or `5 n` numbers, as each page says. These functions are also in the C library, Java, Python, Go (`LinearU`, `CubicU`, `PchipU` and the others), WebAssembly and JavaScript (`linearU` and the others) and, as `INTERPOLATE_U` (method 0 to 3 for linear, cubic, PCHIP and Akima), in the Excel add-in, and in Ada (package `Uncertain`, with the procedures `Linear_U_Xq`, `Cubic_U_Xq`, `Pchip_U_Xq` and the others; a query point with `U_Xq` = 0 gives the `_u` form).

#### influence_weights_linear

**In plain words:** Tells you how much each table point counts in a linearly interpolated value.

**You give it:** the grid `x` (at least 2 points, rising), the table values `y` and their uncertainties `u_y` (not negative) where the function needs them, the query point `xq` inside the grid, and a work slice where the function needs one.

**Result:** The weights are written into `out`; they sum to 1.

**It fails when:** the grid is wrong, a slice has the wrong length or is too short, a number is not finite, an uncertainty is negative, or `xq` is outside the grid.

**Method:** Each value is a sum of weights times table values, so the variance is a sum of squared weights times squared uncertainties.

**Example:**
```rust
use ricemath_interp::uncertain::influence_weights_linear;
let mut w = [0.0; 2];
influence_weights_linear(&[0.0, 1.0], 0.25, &mut w)?;
assert_eq!(w, [0.75, 0.25]);
# Ok::<(), ricemath_interp::Error>(())
```

#### influence_weights_cubic

**In plain words:** Tells you how much each table point counts in a cubic spline value.

**You give it:** the grid `x` (at least 2 points, rising), the table values `y` and their uncertainties `u_y` (not negative) where the function needs them, the query point `xq` inside the grid, and a work slice where the function needs one.

**Result:** The weights are written into `out`; they sum to 1.

**It fails when:** the grid is wrong, a slice has the wrong length or is too short, a number is not finite, an uncertainty is negative, or `xq` is outside the grid.

**Method:** Each value is a sum of weights times table values, so the variance is a sum of squared weights times squared uncertainties.

**Example:**
```rust
use ricemath_interp::EndCondition;
use ricemath_interp::uncertain::influence_weights_cubic;
let (mut w, mut work) = ([0.0_f64; 3], [0.0; 9]);
influence_weights_cubic(&[0.0, 1.0, 2.0], EndCondition::NotAKnot, 1.0, &mut w, &mut work)?;
assert!((w[1] - 1.0).abs() < 1e-13 && w[0].abs() < 1e-13);
# Ok::<(), ricemath_interp::Error>(())
```

#### linear_u

**In plain words:** Gives the linearly interpolated value and its uncertainty from the uncertainty of each table point.

**You give it:** the grid `x` (at least 2 points, rising), the table values `y` and their uncertainties `u_y` (not negative) where the function needs them, the query point `xq` inside the grid, and a work slice where the function needs one.

**Result:** A pair `(value, u)` in the unit of `y`.

**It fails when:** the grid is wrong, a slice has the wrong length or is too short, a number is not finite, an uncertainty is negative, or `xq` is outside the grid.

**Method:** Each value is a sum of weights times table values, so the variance is a sum of squared weights times squared uncertainties.

**Example:**
```rust
use ricemath_interp::uncertain::linear_u;
let (v, u) = linear_u(&[0.0, 1.0], &[10.0, 20.0], &[0.2, 0.2], 0.5)?;
assert_eq!(v, 15.0);
assert!((u - 0.2 / 2.0_f64.sqrt()).abs() < 1e-15);
# Ok::<(), ricemath_interp::Error>(())
```

#### linear_u_cov

**In plain words:** The same as `linear_u`, for table points whose errors are correlated.

**You give it:** the grid `x` (at least 2 points, rising), the table values `y` and their uncertainties `u_y` (not negative) where the function needs them, the query point `xq` inside the grid, and a work slice where the function needs one.

**Result:** A pair `(value, u)` in the unit of `y`.

**It fails when:** the grid is wrong, a slice has the wrong length or is too short, a number is not finite, an uncertainty is negative, or `xq` is outside the grid.

**Method:** Each value is a sum of weights times table values, so the variance is a sum of squared weights times squared uncertainties.

**Example:**
```rust
use ricemath_interp::uncertain::linear_u_cov;
let cov = [0.04, 0.04, 0.04, 0.04];
let (v, u) = linear_u_cov(&[0.0, 1.0], &[10.0, 20.0], &cov, 0.5)?;
assert_eq!(v, 15.0);
assert!((u - 0.2_f64).abs() < 1e-15);
# Ok::<(), ricemath_interp::Error>(())
```

#### linear_u_xq

**In plain words:** The same as `linear_u`, when the query point has an uncertainty too.

**You give it:** the grid `x` (at least 2 points, rising), the table values `y` and their uncertainties `u_y` (not negative) where the function needs them, the query point `xq` inside the grid, and a work slice where the function needs one.

**Result:** A pair `(value, u)` in the unit of `y`.

**It fails when:** the grid is wrong, a slice has the wrong length or is too short, a number is not finite, an uncertainty is negative, or `xq` is outside the grid.

**Method:** Each value is a sum of weights times table values, so the variance is a sum of squared weights times squared uncertainties.

**Example:**
```rust
use ricemath_interp::uncertain::linear_u_xq;
let (v, u) = linear_u_xq(&[0.0, 1.0], &[10.0, 20.0], &[0.0, 0.0], 0.5, 0.1)?;
assert_eq!((v, u), (15.0, 1.0));
# Ok::<(), ricemath_interp::Error>(())
```

#### covariance_between_linear

**In plain words:** Gives the covariance of two linearly interpolated values from one table.

**You give it:** the grid `x` (at least 2 points, rising), the table values `y` and their uncertainties `u_y` (not negative) where the function needs them, the query point `xq` inside the grid, and a work slice where the function needs one.

**Result:** One number: the covariance (unit of `y` squared).

**It fails when:** the grid is wrong, a slice has the wrong length or is too short, a number is not finite, an uncertainty is negative, or `xq` is outside the grid.

**Method:** Each value is a sum of weights times table values, so the variance is a sum of squared weights times squared uncertainties.

**Example:**
```rust
use ricemath_interp::uncertain::covariance_between_linear;
let c = covariance_between_linear(&[0.0, 1.0], &[0.2, 0.2], 0.25, 0.75)?;
assert!((c - 0.015_f64).abs() < 1e-15);
# Ok::<(), ricemath_interp::Error>(())
```

#### cubic_u

**In plain words:** Gives the cubic spline value and its uncertainty from the uncertainty of each table point.

**You give it:** the grid `x` (at least 2 points, rising), the table values `y` and their uncertainties `u_y` (not negative) where the function needs them, the query point `xq` inside the grid, and a work slice where the function needs one.

**Result:** A pair `(value, u)` in the unit of `y`.

**It fails when:** the grid is wrong, a slice has the wrong length or is too short, a number is not finite, an uncertainty is negative, or `xq` is outside the grid.

**Method:** Each value is a sum of weights times table values, so the variance is a sum of squared weights times squared uncertainties.

**Example:**
```rust
use ricemath_interp::EndCondition;
use ricemath_interp::uncertain::cubic_u;
let mut work = [0.0; 12];
let (v, u) = cubic_u(&[0.0, 1.0, 2.0], &[0.0, 1.0, 2.0], &[0.1; 3], EndCondition::NotAKnot, 1.0, &mut work)?;
assert!((v - 1.0_f64).abs() < 1e-13 && (u - 0.1_f64).abs() < 1e-13);
# Ok::<(), ricemath_interp::Error>(())
```

#### cubic_u_cov

**In plain words:** The same as `cubic_u`, for correlated table points.

**You give it:** the grid `x` (at least 2 points, rising), the table values `y` and their uncertainties `u_y` (not negative) where the function needs them, the query point `xq` inside the grid, and a work slice where the function needs one.

**Result:** A pair `(value, u)` in the unit of `y`.

**It fails when:** the grid is wrong, a slice has the wrong length or is too short, a number is not finite, an uncertainty is negative, or `xq` is outside the grid.

**Method:** Each value is a sum of weights times table values, so the variance is a sum of squared weights times squared uncertainties.

**Example:**
```rust
use ricemath_interp::EndCondition;
use ricemath_interp::uncertain::cubic_u_cov;
let mut cov = [0.0; 9];
for k in [0, 4, 8] { cov[k] = 0.01; }
let mut work = [0.0; 12];
let (_, u) = cubic_u_cov(&[0.0, 1.0, 2.0], &[0.0, 1.0, 2.0], &cov, EndCondition::NotAKnot, 1.0, &mut work)?;
assert!((u - 0.1_f64).abs() < 1e-13);
# Ok::<(), ricemath_interp::Error>(())
```

#### cubic_u_xq

**In plain words:** The same as `cubic_u`, when the query point has an uncertainty too.

**You give it:** the grid `x` (at least 2 points, rising), the table values `y` and their uncertainties `u_y` (not negative) where the function needs them, the query point `xq` inside the grid, and a work slice where the function needs one.

**Result:** A pair `(value, u)` in the unit of `y`.

**It fails when:** the grid is wrong, a slice has the wrong length or is too short, a number is not finite, an uncertainty is negative, or `xq` is outside the grid.

**Method:** Each value is a sum of weights times table values, so the variance is a sum of squared weights times squared uncertainties.

**Example:**
```rust
use ricemath_interp::EndCondition;
use ricemath_interp::uncertain::cubic_u_xq;
let mut work = [0.0; 12];
let (_, u) = cubic_u_xq(&[0.0, 1.0, 2.0], &[0.0, 2.0, 4.0], &[0.0; 3], EndCondition::NotAKnot, 1.0, 0.1, &mut work)?;
assert!((u - 0.2_f64).abs() < 1e-13);
# Ok::<(), ricemath_interp::Error>(())
```

#### covariance_between_cubic

**In plain words:** Gives the covariance of two cubic spline values from one table.

**You give it:** the grid `x` (at least 2 points, rising), the table values `y` and their uncertainties `u_y` (not negative) where the function needs them, the query point `xq` inside the grid, and a work slice where the function needs one.

**Result:** One number: the covariance (unit of `y` squared).

**It fails when:** the grid is wrong, a slice has the wrong length or is too short, a number is not finite, an uncertainty is negative, or `xq` is outside the grid.

**Method:** Each value is a sum of weights times table values, so the variance is a sum of squared weights times squared uncertainties.

**Example:**
```rust
use ricemath_interp::EndCondition;
use ricemath_interp::uncertain::covariance_between_cubic;
let mut work = [0.0; 15];
let c = covariance_between_cubic(&[0.0, 1.0, 2.0], &[0.1; 3], EndCondition::NotAKnot, 1.0, 1.0, &mut work)?;
assert!((c - 0.01_f64).abs() < 1e-13);
# Ok::<(), ricemath_interp::Error>(())
```

#### pchip_u

**In plain words:** Gives the PCHIP value, its uncertainty and a flag that tells when the result is not reliable.

**You give it:** the grid `x` (at least 2 points, rising), the table values `y` and their uncertainties `u_y` (not negative) where the function needs them, the query point `xq` inside the grid, and a work slice where the function needs one.

**Result:** A triple `(value, u, rule_switch)`.

**It fails when:** the grid is wrong, a slice has the wrong length or is too short, a number is not finite, an uncertainty is negative, or `xq` is outside the grid.

**Method:** Each value is a sum of weights times table values, so the variance is a sum of squared weights times squared uncertainties.

**Example:**
```rust
use ricemath_interp::uncertain::pchip_u;
let mut work = [0.0; 9];
let (v, u, switch) = pchip_u(&[0.0, 1.0, 2.0], &[0.0, 1.0, 2.0], &[0.01; 3], 0.5, &mut work)?;
assert!((v - 0.5_f64).abs() < 1e-13 && u > 0.0 && !switch);
# Ok::<(), ricemath_interp::Error>(())
```

#### pchip_u_xq

**In plain words:** The same as `pchip_u`, when the query point has an uncertainty too.

**You give it:** the grid `x` (at least 2 points, rising), the table values `y` and their uncertainties `u_y` (not negative) where the function needs them, the query point `xq` inside the grid, and a work slice where the function needs one.

**Result:** A triple `(value, u, rule_switch)`.

**It fails when:** the grid is wrong, a slice has the wrong length or is too short, a number is not finite, an uncertainty is negative, or `xq` is outside the grid.

**Method:** Each value is a sum of weights times table values, so the variance is a sum of squared weights times squared uncertainties.

**Example:**
```rust
use ricemath_interp::uncertain::pchip_u_xq;
let mut work = [0.0; 9];
let (_, u, _) = pchip_u_xq(&[0.0, 1.0, 2.0], &[0.0, 2.0, 4.0], &[0.0; 3], 0.5, 0.1, &mut work)?;
assert!((u - 0.2_f64).abs() < 1e-13);
# Ok::<(), ricemath_interp::Error>(())
```

#### akima_u

**In plain words:** Gives the Akima value, its uncertainty and a flag that tells when the result is not reliable.

**You give it:** the grid `x` (at least 2 points, rising), the table values `y` and their uncertainties `u_y` (not negative) where the function needs them, the query point `xq` inside the grid, and a work slice where the function needs one.

**Result:** A triple `(value, u, rule_switch)`.

**It fails when:** the grid is wrong, a slice has the wrong length or is too short, a number is not finite, an uncertainty is negative, or `xq` is outside the grid.

**Method:** Each value is a sum of weights times table values, so the variance is a sum of squared weights times squared uncertainties.

**Example:**
```rust
use ricemath_interp::uncertain::akima_u;
let mut work = [0.0; 18];
let x = [0.0, 1.0, 2.0, 3.0, 4.0, 5.0];
let (v, u, _) = akima_u(&x, &x, &[0.01; 6], 2.5, &mut work)?;
assert!((v - 2.5_f64).abs() < 1e-13 && u > 0.0);
# Ok::<(), ricemath_interp::Error>(())
```

#### akima_u_xq

**In plain words:** The same as `akima_u`, when the query point has an uncertainty too.

**You give it:** the grid `x` (at least 2 points, rising), the table values `y` and their uncertainties `u_y` (not negative) where the function needs them, the query point `xq` inside the grid, and a work slice where the function needs one.

**Result:** A triple `(value, u, rule_switch)`.

**It fails when:** the grid is wrong, a slice has the wrong length or is too short, a number is not finite, an uncertainty is negative, or `xq` is outside the grid.

**Method:** Each value is a sum of weights times table values, so the variance is a sum of squared weights times squared uncertainties.

**Example:**
```rust
use ricemath_interp::uncertain::akima_u_xq;
let mut work = [0.0; 18];
let x = [0.0, 1.0, 2.0, 3.0, 4.0, 5.0];
let (_, u, _) = akima_u_xq(&x, &x, &[0.0; 6], 2.5, 0.1, &mut work)?;
assert!((u - 0.1_f64).abs() < 1e-13);
# Ok::<(), ricemath_interp::Error>(())
```

## Rational approximation (AAA)

These functions are in the module `ricemath_interp::aaa`. They fit a rational function (a ratio of two polynomials) to samples with the AAA method. This suits a function that has poles. Use `use ricemath_interp::aaa::{...}`. Call `aaa_fit` once, then `aaa_eval` for each point. A tolerance that is below the noise of the data gives poles that mean nothing: the fit then shows false pole pairs, and this version does not remove them. This version has no `aaa_poles` function, because the crate has no code for eigenvalues.

**In Perl, Java and C#:** Perl has `aaa_fit` and `aaa_eval` in `Math::RiceMath::Interp::Extra`. Java has `aaaFit` and `aaaEval`. C# has `AaaFit` and `AaaEval`. Each has a double and a float form. The fit is one array of 3 * m numbers: support points, values, weights. The work-length function has no method in these languages, because each binding sizes the work array. The Perl module `Math::RiceMath::Interp::Extra` also has the finite-difference, uncertainty, grid and scattered-point functions of the C header; see `docs/perl.md`.

**In Fortran:** the module `ricemath_interp_more` has `rm_aaa_fit` and `rm_aaa_eval` (double precision). Fortran has no work-length function, because `rm_aaa_fit` makes its own work space. The Fortran page also lists the finite-difference, uncertainty, grid and scattered-point functions of the C header.

**In COBOL:** `CALL "rm_interp_aaa_fit"` and `CALL "rm_interp_aaa_eval"` call the C function directly. `cobol/test/spl.cob` shows both calls. The COBOL page lists the other functions that a program can call, and the functions that it cannot call.

**In MATLAB and Octave:** `ricemath.interp.aaa_fit` and `ricemath.interp.aaa_eval` give the fit as one vector of 3*m values. The other functions of the C header that are new in MATLAB are in the table in [the MATLAB and Octave page](../matlab.md).

**In Excel (XLL):** `INTERP.AAA_FIT` and `INTERP.AAA_EVAL` give the fit as one row of 3*m values. The same add-in has a worksheet function for each double-precision function of the C header that is new in this release, for example `INTERP.BSPLINE_BASIS`, `INTERP.FD_WEIGHTS`, `INTERP.LINEAR_U`, `INTERP.LINEAR3` and `INTERP.RBF_FIT`. The table in [the Excel XLL page](../excel-xll.md) lists them all. The work-length functions are not worksheet functions, because the add-in makes its own work space.

**In C and Python:** C has `rm_interp_aaa_work_len`, `rm_interp_aaa_fit` and `rm_interp_aaa_eval`, each also with the `_f32` suffix for fit and eval. They give a status code, the error detail and use your buffers. Python has `aaa_work_len`, `aaa_fit` and `aaa_eval` (plain call: `fit = aaa_fit(z, f, 1e-13, 4)`, then `aaa_eval(fit, 0.25)`). Go has `AaaWorkLen`, `AaaFit` and `AaaEval` (generic over `float32` and `float64`; a slice for `out` and `work`; an error value). Ada has `Work_Len`, `Fit` and `Eval` in the child package `RiceMath_Interp.Aaa` (the result is a record with `Ok`, and `M` or the error). WebAssembly and JavaScript have `aaaWorkLen`, `aaaFit` and `aaaEval` (plain call: `m.f64.aaaEval(m.f64.aaaFit(z, f, 1e-13, 4), 0.25)`). Excel has `INTERP.AAA_FIT` and `INTERP.AAA_EVAL`; it has no worksheet function for `aaa_work_len`, because the add-in makes the work space itself. The other languages do not have these functions yet.

#### aaa_work_len

**In plain words:** Tells you how long the `work` slice must be for the fit.

**You give it:**
- `n`: the number of samples.
- `max_degree`: the largest number of support points, 1 to 60.

**Result:** A count of numbers. It stops at the largest `usize` for a huge `n`.

**It fails when:** It never fails.

**Method:** It adds the sizes of the error list, the matrix and the two small work matrices.

**Example:**
```rust
use ricemath_interp::aaa::aaa_work_len;
assert_eq!(aaa_work_len(10, 3), 10 + 30 + 18 + 3);
```

#### aaa_fit

**In plain words:** Fits a rational function to your samples and stores its numbers in `out`.

**You give it:**
- `z`: the sample points, all different, at least 2 (same unit as your x values).
- `f`: the values at the points, same length as `z`.
- `tolerance`: 0 or more. The fit stops when the largest error is at or below `tolerance` times the largest `|f|`. Do not go below the noise of the data.
- `max_degree`: 1 to 60. The largest number of support points.
- `out`: the output, at least `3 * max_degree` numbers.
- `work`: scratch memory of `aaa_work_len` numbers.

**Result:** `m`, the number of support points. The first `3 * m` numbers of `out` hold the support points, their values and the weights.

**It fails when:** `f` has the wrong length, there are fewer than 2 samples, a number is not finite, two sample points are equal, `tolerance` is below 0, `max_degree` is 0 or above 60, `out` or `work` is too short, or a fitted value is not finite.

**Method:** It adds the sample with the largest error to the support points, and takes the weights from the smallest singular vector of the matrix of divided differences. It repeats this until the tolerance is met.

**Example:**
```rust
use ricemath_interp::aaa::{aaa_eval, aaa_fit, aaa_work_len};
let z: Vec<f64> = (0..20).map(|i| -1.0 + i as f64 / 9.5).collect();
let f: Vec<f64> = z.iter().map(|x| 1.0 / (x + 2.0)).collect();
let mut out = [0.0; 12];
let mut work = vec![0.0; aaa_work_len(20, 4)];
let m = aaa_fit(&z, &f, 1e-13, 4, &mut out, &mut work).unwrap();
let v = aaa_eval(&out[..3 * m], 0.25).unwrap();
assert!((v - 1.0 / 2.25).abs() < 1e-12);
```

#### aaa_eval

**In plain words:** Tells you the value of the fitted rational function at one point.

**You give it:**
- `out`: the first `3 * m` numbers that `aaa_fit` made.
- `x`: the point, finite.

**Result:** The value. At a support point it is the stored value.

**It fails when:** `out` is empty or its length is not a multiple of 3, `x` is not finite, or `x` is at a pole so that the value is not finite.

**Method:** It computes the barycentric form: a weighted sum of the support values divided by a weighted sum of 1.

**Example:**
```rust
use ricemath_interp::aaa::aaa_eval;
assert_eq!(aaa_eval(&[1.0_f64, 5.0, 1.0], 3.0).unwrap(), 5.0);
```

## Rational interpolation without poles

#### floater_hormann_weights

**In plain words:** Computes the weights that make a smooth rational curve pass through your points without any pole on the real line.

**You give it:**
- `x`: strictly increasing points (any unit), at least 2.
- `d`: the degree, from 0 to `x.len() - 1`. 3 is a good first choice; a large `d` with equal steps is dangerous.
- `w`: a slice of at least `x.len()` entries, which receives the weights.

**Result:** Nothing; the weights are in `w`. Only their ratios matter.

**It fails when:** `x` is not finite or not increasing, `d` is above `x.len() - 1`, or `w` is too short.

**Method:** Floater and Hormann (2007): the weights are sums of products of `1/(x_k - x_j)`, each factor scaled by the mean step.

**Example:**
```rust
use ricemath_interp::rational::floater_hormann_weights;
let x = [0.0_f64, 1.0, 2.0];
let mut w = [0.0; 3];
floater_hormann_weights(&x, 0, &mut w)?;
assert!(w[0] * w[1] < 0.0);
```

#### barycentric_rational_eval

**In plain words:** Gives the value of the rational interpolant at one point.

**You give it:**
- `x`, `y`: the points and the values (same length).
- `w`: the weights from `floater_hormann_weights`.
- `t`: the point, finite.
- `extrapolate`: `Extrapolate::Error` or `Extrapolate::EndPiece`.

**Result:** The value in the unit of `y`. At a point `t = x_k` the result is `y_k` exactly.

**It fails when:** `x` is not valid, `y` or `w` has the wrong length, `t` is not finite, `t` is outside `[x_0, x_n]` with `Extrapolate::Error` (`OutsideGrid`), or the weights sum to zero at `t`.

**Method:** The barycentric form `(sum w_k y_k/(t - x_k)) / (sum w_k/(t - x_k))`.

**Example:**
```rust
use ricemath_interp::Extrapolate;
use ricemath_interp::rational::{barycentric_rational_eval, floater_hormann_weights};
let x = [0.0_f64, 1.0, 2.0];
let y = [0.0, 1.0, 4.0];
let mut w = [0.0; 3];
floater_hormann_weights(&x, 2, &mut w)?;
let v = barycentric_rational_eval(&x, &y, &w, 1.5, Extrapolate::Error)?;
assert!((v - 2.25).abs() < 1e-12);
```

#### barycentric_rational_derivative

**In plain words:** Gives the slope of the rational interpolant at one point.

**You give it:** The same arguments as `barycentric_rational_eval`.

**Result:** The slope in the unit of `y` divided by the unit of `x`.

**It fails when:** The same cases as `barycentric_rational_eval`, and when `t` is a knot whose weight is zero (`InvalidInput`).

**Method:** The derivative of the barycentric form; at a knot the node formula `-(1/w_i) sum_{k != i} w_k (y_i - y_k)/(x_i - x_k)`.

**Example:**
```rust
use ricemath_interp::Extrapolate;
use ricemath_interp::rational::{barycentric_rational_derivative, floater_hormann_weights};
let x = [0.0_f64, 1.0, 2.0];
let y = [0.0, 1.0, 4.0];
let mut w = [0.0; 3];
floater_hormann_weights(&x, 2, &mut w)?;
let slope = barycentric_rational_derivative(&x, &y, &w, 1.0, Extrapolate::Error)?;
assert!((slope - 2.0).abs() < 1e-12);
```

#### floater_hormann

**In plain words:** Gives the value of the rational interpolant at one point, computing the weights for you.

**You give it:**
- `x`, `y`: the points and the values.
- `d`: the degree, from 0 to `x.len() - 1`; 3 is a good first choice.
- `w`: a work slice of at least `x.len()` entries.
- `t`: the point.
- `extrapolate`: `Extrapolate::Error` or `Extrapolate::EndPiece`.

**Result:** The value in the unit of `y`.

**It fails when:** Any of the cases of `floater_hormann_weights` and `barycentric_rational_eval`.

**Method:** `floater_hormann_weights` followed by `barycentric_rational_eval`.

**Example:**
```rust
use ricemath_interp::Extrapolate;
use ricemath_interp::rational::floater_hormann;
let x = [0.0_f64, 1.0, 2.0, 3.0];
let y = [1.0, 3.0, 7.0, 13.0];
let mut w = [0.0; 4];
let v = floater_hormann(&x, &y, 3, &mut w, 1.5, Extrapolate::Error)?;
assert!((v - 4.75).abs() < 1e-12);
```

## Slopes of measured data (finite differences)

These functions are in the module `ricemath_interp::fd_weights`. They give the slope (or a higher derivative) of measured or tabulated data, on any grid. Use `use ricemath_interp::fd_weights::{...}`. A weight is a number that you multiply by a value; the slope is the sum of the weights times the values. The number of points is at most 32. The functions work with `f32` and `f64`. The Rust crate, the C library, Java, Python, Go (`FdWeights` and the other names in CamelCase), WebAssembly and JavaScript (`fdWeights` and the others), the Excel add-in (`FD_WEIGHTS` only: a sheet cell holds one value, so the other functions are not offered) and Ada (package `Fd_Weights`) have them; the other languages come later. A function that gives the weights as exact fractions is not built: the crate has no exact number type.

#### fd_weights

**In plain words:** Gives the weights that turn values at your points into a slope (or a higher derivative) at a place that you choose.

**More detail:** The result is exact for every polynomial that has fewer coefficients than there are points. The place can be on a point, between points or outside them. The points need not be equally spaced.

**How it fits:** For equal spacing use [fd_stencil_uniform](#fd_stencil_uniform). To differentiate a table in one call use [derivative_sampled](#derivative_sampled).

**Inputs:**
- `x0`: the place, finite, in the unit of `nodes`.
- `nodes`: 1 to 32 different points, in any order.
- `derivative_order`: 0 for the value, 1 for the slope; it must be less than the number of points.
- `out` (output): one weight for each point; the unit is 1 over the unit of `nodes` to the power `derivative_order`.
- `work`: at least as many values as there are points.

**Result:** Nothing (`Ok`); the weights are in `out`.

**It fails when:** there are no points or more than 32, two points are equal, a value is not finite, `derivative_order` is too large, a slice has the wrong length, or a weight is too large for the number type.

**Method:** It writes each Lagrange polynomial in powers of `x - x0` and takes the coefficient of the wanted power times the factorial of the order.

**Example:**

```rust
use ricemath_interp::fd_weights::fd_weights;
let mut c = [0.0_f64; 3];
fd_weights(0.0, &[-1.0, 0.0, 1.0], 1, &mut c, &mut [0.0; 3])?;
assert_eq!(c, [-0.5, 0.0, 0.5]);
```

#### fd_weights_all_orders

**In plain words:** Gives the weights for every order from 0 up to the order that you choose, in one table.

**More detail:** Order 0 gives the weights of interpolation: they sum to 1. Row `m` of the table is the weights of order `m`.

**How it fits:** It is [fd_weights](#fd_weights) for all orders at once.

**Inputs:**
- `x0`, `nodes`: as for [fd_weights](#fd_weights).
- `max_order`: less than the number of points.
- `out` (output): `(max_order + 1)` rows of one weight for each point.

**Result:** Nothing (`Ok`); the table is in `out`.

**It fails when:** the points are wrong as for [fd_weights](#fd_weights), `max_order` is too large, or `out` has the wrong length.

**Method:** The same as [fd_weights](#fd_weights); the work memory is on the stack.

**Example:**

```rust
use ricemath_interp::fd_weights::fd_weights_all_orders;
let mut table = [0.0_f64; 9];
fd_weights_all_orders(0.0, &[-1.0, 0.0, 1.0], 2, &mut table)?;
assert_eq!(table, [0.0, 1.0, 0.0, -0.5, 0.0, 0.5, 1.0, -2.0, 1.0]);
```

#### fd_stencil_uniform

**In plain words:** Gives the standard weights for equally spaced points, centred, or looking forward or backward.

**More detail:** The spacing is 1: for the spacing `h` divide the weights by `h` to the power of the order. A larger `accuracy_order` uses more points. A centred stencil has an odd number of points; a one-sided one has `derivative_order + accuracy_order` points.

**How it fits:** Use it for data on an equally spaced grid, and the forward or backward kind at the two ends. For any other grid use [fd_weights](#fd_weights).

**Inputs:**
- `derivative_order`: 1 or more.
- `accuracy_order`: 1 or more.
- `kind`: `StencilKind::Central`, `StencilKind::Forward` or `StencilKind::Backward`.
- `out` (output): room for the weights (at most 32).

**Result:** The number of weights, which are in `out`.

**It fails when:** an order is 0, the stencil needs more than 32 points, or `out` is too short.

**Method:** It calls the method of [fd_weights](#fd_weights) for the points `-k..k`, `0..n-1` or `-(n-1)..0`.

**Example:**

```rust
use ricemath_interp::fd_weights::{StencilKind, fd_stencil_uniform};
let mut c = [0.0_f64; 8];
let count = fd_stencil_uniform(2, 2, StencilKind::Central, &mut c)?;
assert_eq!(&c[..count], &[1.0, -2.0, 1.0]);
```

#### derivative_sampled

**In plain words:** Gives the slope of your data at every sample, for example the speed from measured positions.

**More detail:** At each sample it uses the window of the `points` samples nearest to it. At the two ends the window moves to stay inside the data, so the answer has as many values as the input. The slope is exact for a polynomial with fewer than `points` coefficients.

**How it fits:** Use [derivative_sampled_u](#derivative_sampled_u) when each value has an uncertainty, and [derivative_at](#derivative_at) for a place between samples.

**Inputs:**
- `x`: the places of the samples, strictly increasing, at least 2.
- `y`: the values, one for each place, in any unit.
- `derivative_order`: less than `points`.
- `points`: the window size, at most 32 and at most the number of samples.
- `out` (output): the derivatives; the unit is the unit of `y` over the unit of `x` to the power `derivative_order`.

**Result:** Nothing (`Ok`); the derivatives are in `out`.

**It fails when:** `x` does not increase, a value is not finite, `points` is more than the number of samples or more than 32, `derivative_order` is not less than `points`, or a slice has the wrong length.

**Method:** It takes the weights of [fd_weights](#fd_weights) for each window and sums the weights times the values.

**Example:**

```rust
use ricemath_interp::fd_weights::derivative_sampled;
let x = [0.0_f64, 1.0, 2.0, 3.0];
let y = [0.0, 1.0, 4.0, 9.0];
let mut d = [0.0; 4];
derivative_sampled(&x, &y, 1, 3, &mut d)?;
assert_eq!(d, [0.0, 2.0, 4.0, 6.0]);
```

#### derivative_sampled_u

**In plain words:** Gives the slope at every sample, and how uncertain each slope is.

**More detail:** The slope is a sum of weights times values. If the errors of the values are independent, the uncertainty of the slope is the square root of the sum of (weight times uncertainty) squared. Noise in the values grows in the slope: see [noise_gain](#noise_gain).

**How it fits:** It is [derivative_sampled](#derivative_sampled) with one more input and one more output.

**Inputs:**
- `x`, `y`, `derivative_order`, `points`, `out`: as for [derivative_sampled](#derivative_sampled).
- `u_y`: the uncertainty of each value, 0 or more, in the unit of `y`.
- `out_u` (output): the uncertainty of each derivative.

**Result:** Nothing (`Ok`); the derivatives and their uncertainties are in `out` and `out_u`.

**It fails when:** the inputs of [derivative_sampled](#derivative_sampled) are wrong, an uncertainty is negative or not finite, or a slice has the wrong length.

**Method:** It sums the squares of weight times uncertainty and takes the square root.

**Example:**

```rust
use ricemath_interp::fd_weights::derivative_sampled_u;
let x = [0.0_f64, 1.0, 2.0];
let y = [0.0, 1.0, 2.0];
let (mut d, mut u) = ([0.0; 3], [0.0; 3]);
derivative_sampled_u(&x, &y, &[0.1; 3], 1, 3, &mut d, &mut u)?;
assert_eq!(d, [1.0; 3]);
assert!((u[1] - 0.1 * 0.5_f64.sqrt()).abs() < 1e-15);
```

#### derivative_at

**In plain words:** Gives the slope of your data at a place between samples.

**More detail:** It uses the window of `points` samples nearest to the place. The place must be inside the data.

**How it fits:** For every sample at once use [derivative_sampled](#derivative_sampled).

**Inputs:**
- `x`, `y`, `derivative_order`, `points`: as for [derivative_sampled](#derivative_sampled).
- `xq`: the place, finite, from the first to the last of `x`.

**Result:** The derivative at `xq`.

**It fails when:** the inputs of [derivative_sampled](#derivative_sampled) are wrong, `xq` is not finite, or `xq` is outside the data.

**Method:** It takes the weights of [fd_weights](#fd_weights) at `xq` for the window and sums the weights times the values.

**Example:**

```rust
use ricemath_interp::fd_weights::derivative_at;
let x = [0.0_f64, 1.0, 2.0, 4.0];
let y = [0.0, 1.0, 8.0, 64.0];
let d = derivative_at(&x, &y, 1.5, 1, 4)?;
assert!((d - 6.75_f64).abs() < 1e-12);
```

#### derivative_at_u

**In plain words:** Gives the slope at a place between samples, and how uncertain it is.

**More detail:** The uncertainty is found as for [derivative_sampled_u](#derivative_sampled_u).

**How it fits:** It is [derivative_at](#derivative_at) with an uncertainty for each value.

**Inputs:**
- `x`, `y`, `u_y`, `xq`, `derivative_order`, `points`: as for [derivative_at](#derivative_at) and [derivative_sampled_u](#derivative_sampled_u).

**Result:** The derivative and its uncertainty, as a pair.

**It fails when:** the inputs of [derivative_at](#derivative_at) are wrong, or an uncertainty is negative or not finite.

**Method:** The weights of [fd_weights](#fd_weights) at `xq`; the uncertainty is the square root of the sum of (weight times uncertainty) squared.

**Example:**

```rust
use ricemath_interp::fd_weights::derivative_at_u;
let (d, u) = derivative_at_u(&[0.0_f64, 1.0], &[0.0, 2.0], &[0.1, 0.1], 0.5, 1, 2)?;
assert_eq!(d, 2.0);
assert!((u - 0.1 * 2.0_f64.sqrt()).abs() < 1e-15);
```

#### noise_gain

**In plain words:** Tells how much random noise in the values grows in the slope.

**More detail:** It is the square root of the sum of the squared weights. If every value has the uncertainty `u`, the slope has the uncertainty `noise_gain * u`. For equally spaced points with spacing `h` it grows as 1 over `h` to the power of the order, so a finer spacing gives a noisier slope.

**How it fits:** Give it the weights of [fd_weights](#fd_weights) or [fd_stencil_uniform](#fd_stencil_uniform).

**Inputs:**
- `weights`: any number of weights; an empty list gives 0.

**Result:** The factor, in the unit of the weights.

**It fails when:** it never fails.

**Method:** The square root of the sum of squares.

**Example:**

```rust
use ricemath_interp::fd_weights::noise_gain;
assert_eq!(noise_gain(&[3.0_f64, 4.0]), 5.0);
```

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-interp/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-interp/blob/main/LICENSE-APACHE), at your option.
