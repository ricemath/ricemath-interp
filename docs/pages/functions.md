# ricemath-interp

**Languages:** [Rust](https://github.com/ricemath/ricemath-interp/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-interp/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-interp/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-interp/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-interp/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-interp/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-interp/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-interp/blob/main/docs/pages/under-construction.md#java) | [Ada (under construction)](https://github.com/ricemath/ricemath-interp/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-interp/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-interp/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-interp/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-interp/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-interp/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-interp/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-interp/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-interp/blob/main/docs/pages/under-construction.md#vb)

Interpolation in Rust: find a value between the points that you know, with checked inputs and no memory allocation.

## In plain words

Sometimes you know a value at only a few places. For example, you measure the temperature at 8:00, 12:00 and 16:00. You want to know the temperature at 10:30. This library works out that missing value. This is called interpolation. It also tells you how fast the value changes, and the total amount that builds up over a range. Engineers, scientists and programmers use it for sensor data, tables and curves. Example: you have the speed of a car at every 10 seconds. You ask the library for the speed at 25 seconds, and for the distance that the car drove in the first minute. The library checks your numbers and gives you an error, not a wrong answer, when they are bad.

## Words to know

- **Knot**: a place where you know the value (for example 8:00, 12:00 and 16:00).
- **Grid**: the list of all knots. A grid must increase: each knot is larger than the one before.
- **Interpolation**: finding the value between knots.
- **Extrapolation**: finding a value outside the knots. `Extrapolate::Error` gives an error. `Extrapolate::EndPiece` continues the last piece of the curve. Use the second with care.
- **Piece**: the part of the curve between two knots.
- **Slope** (derivative): how fast the value changes. It is the steepness of the curve.
- **Second derivative**: how fast the slope changes. It tells you how sharp a bend is.
- **Integral**: the area under the curve. It is the total amount that builds up over a range.
- **Cubic**: a curve that uses the third power of the distance. It bends smoothly.
- **Spline**: a smooth curve made of cubic pieces that join with no jump.
- **End condition** (`EndCondition`): the rule for how a spline ends: `NotAKnot`, `Natural` (no bend at the ends), `Clamped` (you give the slopes at the ends) or `SecondDerivative` (you give the bends at the ends).
- **Monotone**: only up or only down. PCHIP keeps data of this kind monotone.
- **Buffer**: a list of numbers that you give to a function so that it can write its result there. The library does not allocate memory.
- **`f32` and `f64`**: two kinds of number, with about 7 and 16 digits. Use `f64` unless your data are `f32`.
- **Error** (`Error`): the reason that a function gave no value. Examples are too few points, a number that is not finite, and a point outside the grid.

## Check your data

These functions look at your numbers before you use them. They change nothing.

### check_grid

**In plain words:** Tells you if a list of knots is good to use. Use it when the list comes from a file or a user.

**Inputs:**
- `name`: the name that the error shows (for example `"x"`).
- `x`: the knots to check; any unit.
- `min_points`: the least number of knots that you accept; a whole number.

**Result:** Nothing (`Ok`) when the list is good.

**It fails when:** the list has fewer than `min_points` knots, a knot is not a number or is infinite, or a knot is not larger than the knot before it.

**Method:** It counts the knots, then looks at each knot once.

### check_values

**In plain words:** Tells you if a list of values is good to use with a list of knots. Use it before you give the values to a function.

**Inputs:**
- `name`: the name that the error shows (for example `"y"`).
- `v`: the values to check; any unit.
- `len`: the length that the list must have; a whole number, normally the number of knots.

**Result:** Nothing (`Ok`) when the list is good.

**It fails when:** the list does not have the length `len`, or a value is not a number or is infinite.

**Method:** It compares the length, then looks at each value once.

### find_interval

**In plain words:** Tells you which piece of the knot list holds your point. Use it when you write your own code to pick a piece.

**Inputs:**
- `x`: the knots, at least 2, increasing; any unit. The function does not check them: use `check_grid` first.
- `t`: the point; same unit as `x`.

**Result:** The number of the piece, counted from 0. A point on an inner knot belongs to the piece on its right. A point left of the first knot gives 0. A point at or right of the last knot gives the last piece.

**It fails when:** it never fails. A point outside the knots, or a point that is not a number, still gives an end piece, so do not use the answer as proof that the point is inside.

**Method:** It does a binary search (it halves the search range again and again).

## Straight lines between points

`Linear` joins your points with straight lines (a broken line). You build one with `Linear::new`, then you ask it questions.

### Linear::new

**In plain words:** Builds a broken line through your points. Do this once, then ask the line for values as often as you like.

**Inputs:**
- `x`: the knots, at least 2, finite, increasing; any unit.
- `y`: the known values, one for each knot, all finite; any unit.
- `extrapolate`: what to do for a point outside the knots, `Extrapolate::Error` (give an error) or `Extrapolate::EndPiece` (continue the end piece).

**Result:** A `Linear` object that keeps your data (it makes no copy).

**It fails when:** there are fewer than 2 knots, the knots do not increase, a number is not finite, or `y` has a different length from `x`.

**Method:** It checks the data and keeps it.

### Linear::eval

**In plain words:** Gives you the value and the steepness of the line at one point, in one call.

**Inputs:**
- `t`: the point; same unit as `x`. It must be a finite number.

**Result:** A pair: the value, then the slope.

**It fails when:** `t` is not finite, or `t` is outside the knots and the rule is `Extrapolate::Error`, or the result is too large for the number type.

**Method:** It finds the piece, then uses the line of that piece.

### Linear::value

**In plain words:** Tells you the height of the line at one point.

**Inputs:**
- `t`: the point; same unit as `x`. It must be a finite number.

**Result:** The value; same unit as `y`.

**It fails when:** `t` is not finite, or `t` is outside the knots and the rule is `Extrapolate::Error`, or the result is too large for the number type.

**Method:** It finds the piece, then adds the slope of the piece times the distance from its left knot.

### Linear::derivative

**In plain words:** Tells you how steep the line is at one point (the slope).

**Inputs:**
- `t`: the point; same unit as `x`. It must be a finite number.

**Result:** The slope; the unit of `y` divided by the unit of `x`. At a knot you get the slope of the piece on its right.

**It fails when:** `t` is not finite, or `t` is outside the knots and the rule is `Extrapolate::Error`, or the result is too large for the number type.

**Method:** It divides the rise of the piece by its width.

### Linear::integral

**In plain words:** Tells you the area under the line between two points. Use it for a total, such as the distance when you know the speed.

**Inputs:**
- `a`: the start point; same unit as `x`.
- `b`: the end point; same unit as `x`. It may be smaller than `a`; then the sign changes.

**Result:** The area; the unit of `y` times the unit of `x`.

**It fails when:** `a` or `b` is not finite, a point is outside the knots and the rule is `Extrapolate::Error`, or the result is too large for the number type.

**Method:** It adds the exact area of each piece (a trapezoid) between the two points.

## Smooth curves from points and slopes

`PiecewiseCubic` is a smooth curve made of cubic pieces (pieces with an `x`-cubed term). You give it the points and the slope at each point. The slope functions in the next group make these slopes for you.

### PiecewiseCubic::new

**In plain words:** Builds a smooth curve through your points with the slopes that you give. Do this once, then ask the curve for values.

**Inputs:**
- `x`: the knots, at least 2, finite, increasing; any unit.
- `y`: the known values, one for each knot, all finite; any unit.
- `d`: the slope at each knot, finite, one for each knot; the unit of `y` divided by the unit of `x`.
- `extrapolate`: what to do for a point outside the knots, `Extrapolate::Error` (give an error) or `Extrapolate::EndPiece` (continue the end piece).

**Result:** A `PiecewiseCubic` object that keeps your data (it makes no copy).

**It fails when:** there are fewer than 2 knots, the knots do not increase, a number is not finite, or `y` or `d` has a different length from `x`.

**Method:** It checks the data and keeps it.

### PiecewiseCubic::eval

**In plain words:** Gives you the value, the slope and the bend of the curve at one point, in one call.

**Inputs:**
- `t`: the point; same unit as `x`. It must be a finite number.

**Result:** Three numbers: the value, the slope, and the second derivative (how fast the slope changes, the bend).

**It fails when:** `t` is not finite, `t` is outside the knots and the rule is `Extrapolate::Error`, or the result is too large for the number type.

**Method:** It finds the piece and evaluates its cubic and the derivatives of the cubic.

### PiecewiseCubic::value

**In plain words:** Tells you the height of the curve at one point.

**Inputs:**
- `t`: the point; same unit as `x`. It must be a finite number.

**Result:** The value; same unit as `y`.

**It fails when:** `t` is not finite, `t` is outside the knots and the rule is `Extrapolate::Error`, or the result is too large for the number type.

**Method:** It finds the piece and evaluates its cubic.

### PiecewiseCubic::derivative

**In plain words:** Tells you how steep the curve is at one point.

**Inputs:**
- `t`: the point; same unit as `x`. It must be a finite number.

**Result:** The slope; the unit of `y` divided by the unit of `x`.

**It fails when:** `t` is not finite, `t` is outside the knots and the rule is `Extrapolate::Error`, or the result is too large for the number type.

**Method:** It evaluates the first derivative of the cubic of the piece.

### PiecewiseCubic::second_derivative

**In plain words:** Tells you how fast the steepness changes at one point. A large number means a sharp bend.

**Inputs:**
- `t`: the point; same unit as `x`. It must be a finite number.

**Result:** The second derivative; the unit of `y` divided by the unit of `x` twice.

**It fails when:** `t` is not finite, `t` is outside the knots and the rule is `Extrapolate::Error`, or the result is too large for the number type.

**Method:** It evaluates the second derivative of the cubic of the piece.

### PiecewiseCubic::integral

**In plain words:** Tells you the area under the curve between two points.

**Inputs:**
- `a`: the start point; same unit as `x`.
- `b`: the end point; same unit as `x`. It may be smaller than `a`; then the sign changes.

**Result:** The area; the unit of `y` times the unit of `x`.

**It fails when:** `a` or `b` is not finite, a point is outside the knots and the rule is `Extrapolate::Error`, or the result is too large for the number type.

**Method:** It adds the exact integral of the cubic of each piece between the two points.

## Slopes for smooth curves

These functions work out the slope at each knot, so that you can build a `PiecewiseCubic`. Each one writes the slopes into the buffer `d` that you give. Pick the one that fits your data.

### cubic_spline_slopes

**In plain words:** Makes the slopes of the smoothest curve through your points (a cubic spline: the curve bends without a jump in its slope or its bend). Use it for smooth data without noise.

**Inputs:**
- `x`: the knots, at least 2, finite, increasing; any unit.
- `y`: the known values, one for each knot, all finite; any unit.
- `end`: how the curve ends: `NotAKnot`, `Natural`, `Clamped` or `SecondDerivative`.
- `work`: a buffer for temporary numbers, at least as long as `x`.
- `d`: the slopes, one for each knot (an output buffer that the function fills); the slope unit is the unit of `y` divided by the unit of `x`.

**Result:** Nothing (`Ok`); the slopes are in `d`.

**It fails when:** the data are wrong, `work` is shorter than `x`, an end value is not finite, or a computed slope is too large for the number type.

**Method:** It solves a tridiagonal system of equations for the slopes (the Thomas method).

### periodic_spline_slopes

**In plain words:** Makes the slopes for data that repeat, such as the hour of the day or an angle. The curve joins smoothly where the data wrap around.

**Inputs:**
- `x`: the knots, at least 3, finite, increasing; any unit. The period is the last knot minus the first.
- `y`: the known values, one for each knot; the first and the last value must be equal.
- `work`: a buffer, at least twice as long as `x`.
- `d`: the slopes, one for each knot (an output buffer that the function fills); the slope unit is the unit of `y` divided by the unit of `x`.

**Result:** Nothing (`Ok`); the slopes are in `d`.

**It fails when:** there are fewer than 3 knots, the first and last value differ, `work` is too short, the data are wrong, or a slope is too large for the number type.

**Method:** It solves a cyclic tridiagonal system of equations for the slopes.

### pchip_slopes

**In plain words:** Makes slopes that never let the curve overshoot your data. Use it when the data only go up or only go down, such as a running total.

**Inputs:**
- `x`: the knots, at least 2, finite, increasing; any unit.
- `y`: the known values, one for each knot, all finite; any unit.
- `d`: the slopes, one for each knot (an output buffer that the function fills); the slope unit is the unit of `y` divided by the unit of `x`.

**Result:** Nothing (`Ok`); the slopes are in `d`.

**It fails when:** the data are wrong (too few knots, a value that is not finite, knots that do not increase, or a slice of the wrong length), or a computed slope is too large for the number type.

**Method:** It uses a weighted mean of the neighbour secants (the lines between points), and it sets a slope to 0 where the data change direction.

### akima_slopes

**In plain words:** Makes slopes that follow local changes of the data and are not pulled by a far point. Use it for data with a bump.

**Inputs:**
- `x`: the knots, at least 2, finite, increasing; any unit.
- `y`: the known values, one for each knot, all finite; any unit.
- `d`: the slopes, one for each knot (an output buffer that the function fills); the slope unit is the unit of `y` divided by the unit of `x`.

**Result:** Nothing (`Ok`); the slopes are in `d`.

**It fails when:** the data are wrong (too few knots, a value that is not finite, knots that do not increase, or a slice of the wrong length), or a computed slope is too large for the number type.

**Method:** It uses the Akima (1970) weighted mean of the nearby secants.

### makima_slopes

**In plain words:** Makes slopes like Akima, with less overshoot on flat parts. Use it for data with flat parts and bumps.

**Inputs:**
- `x`: the knots, at least 2, finite, increasing; any unit.
- `y`: the known values, one for each knot, all finite; any unit.
- `d`: the slopes, one for each knot (an output buffer that the function fills); the slope unit is the unit of `y` divided by the unit of `x`.

**Result:** Nothing (`Ok`); the slopes are in `d`.

**It fails when:** the data are wrong (too few knots, a value that is not finite, knots that do not increase, or a slice of the wrong length), or a computed slope is too large for the number type.

**Method:** It uses the modified Akima weights.

## Many points at once

Use these when you have a long sorted list of points. One pass is faster than a new search for each point.

### linear_values_sorted

**In plain words:** Gives you the values of a `Linear` curve at many points that are already in order.

**Inputs:**
- `line`: the `Linear` object.
- `t`: the points, finite and in order from small to large; same unit as the knots.
- `out`: the output buffer, with the same length as `t`.

**Result:** Nothing (`Ok`); the values are in `out`.

**It fails when:** `out` has a different length from `t`, a point is not finite, the points are not in order, a point is outside the knots and the rule is `Extrapolate::Error`, or a value is too large for the number type. The values before the first bad point are written.

**Method:** It walks forward along the knots once, so it needs time in proportion to the knots plus the points.

### cubic_values_sorted

**In plain words:** Gives you the values of a `PiecewiseCubic` curve at many points that are already in order.

**Inputs:**
- `c`: the `PiecewiseCubic` object.
- `t`: the points, finite and in order from small to large; same unit as the knots.
- `out`: the output buffer, with the same length as `t`.

**Result:** Nothing (`Ok`); the values are in `out`.

**It fails when:** `out` has a different length from `t`, a point is not finite, the points are not in order, a point is outside the knots and the rule is `Extrapolate::Error`, or a value is too large for the number type. The values before the first bad point are written.

**Method:** It walks forward along the knots once, so it needs time in proportion to the knots plus the points.

## Surfaces on a grid

These functions work with values on a rectangular grid, such as a table of height by position. `z[i * ny + j]` is the value at `(x[i], y[j])`.

### bilinear

**In plain words:** Tells you the height of a surface at one point when you know the heights on a grid. It is simple and fast, and the surface has creases.

**Inputs:**
- `x`: the knots in the first direction, at least 2, finite, increasing.
- `y`: the knots in the second direction, at least 2, finite, increasing.
- `z`: the values, `x.len() * y.len()` numbers, all finite.
- `p`: the point, a pair `[x, y]`, finite.
- `extrapolate`: what to do for a point outside the knots, `Extrapolate::Error` (give an error) or `Extrapolate::EndPiece` (continue the end piece).

**Result:** Three numbers: the value, the slope in the `x` direction, the slope in the `y` direction.

**It fails when:** a grid or `z` is wrong, `p` is not finite, `p` is outside the grid and the rule is `Extrapolate::Error`, or the result is too large for the number type.

**Method:** It does linear interpolation in one direction, then in the other.

### bicubic_slopes

**In plain words:** Makes the slopes that `bicubic` needs. Call it once for each grid.

**Inputs:**
- `x`: the knots in the first direction, at least 2, finite, increasing.
- `y`: the knots in the second direction, at least 2, finite, increasing.
- `z`: the values, `x.len() * y.len()` numbers, all finite.
- `work`: a buffer, at least 3 times the larger of `x.len()` and `y.len()`.
- `slopes`: the output buffer, exactly 3 times `x.len() * y.len()` numbers: first the slope in `x`, then in `y`, then the cross slope.

**Result:** Nothing (`Ok`); the slopes are in `slopes`.

**It fails when:** a grid or `z` is wrong, `work` or `slopes` has the wrong length, or a slope is too large for the number type.

**Method:** It fits a not-a-knot cubic spline along each row and each column.

### bicubic

**In plain words:** Tells you the height of a smooth surface at one point when you know the heights on a grid. Use it when a surface with creases is not good enough.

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

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-interp/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-interp/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
