# ricemath.interp, for MATLAB and Octave

**Languages:** [Rust](https://github.com/ricemath/ricemath-interp/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-interp/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-interp/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-interp/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-interp/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-interp/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-interp/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-interp/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-interp/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-interp/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-interp/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-interp/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-interp/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-interp/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-interp/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-interp/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-interp/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-interp/blob/main/docs/pages/under-construction.md#vb)

Sometimes you know a value at only a few places. For example, you measure the temperature at 8:00, 12:00 and 16:00. You want to know the temperature at 10:30. This library works out that missing value. This is called interpolation. It also tells you how fast the value changes, and the total amount that builds up over a range. Engineers, scientists and programmers use it for sensor data, tables and curves. Example: you have the speed of a car at every 10 seconds. You ask the library for the speed at 25 seconds, and for the distance that the car drove in the first minute. The library checks your numbers and gives you an error, not a wrong answer, when they are bad.

## Install

Build from this checkout. There is no MATLAB File Exchange or Octave Forge release.
Octave 8.0.0 or later is required. The MEX file is compiled code loaded by MATLAB or Octave.
It must match the host platform and application ABI (binary interface).
The commands below target Linux. MATLAB uses its own mex compiler; Octave uses mkoctfile.
No minimum MATLAB release is certified here. MATLAB is not run by the gate.

### Build with Octave

With Rust, Python 3, Octave and `mkoctfile` installed, run the gate's build commands from the repository root:

```sh
nice -n 10 cargo build --offline --locked -j 2 --release -p ricemath-interp-capi
mkdir -p target/matlab
CFLAGS="-std=c99 -Wall -Wextra -Werror" mkoctfile --mex \
  -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c \
  target/release/libricemath_interp_capi.a -ldl -lpthread -lm \
  -o target/matlab/ricemath_interp_mex.mex
```

```matlab
addpath(fullfile(pwd(), 'matlab/src'), fullfile(pwd(), 'matlab/generated'), ...
        fullfile(pwd(), 'target/matlab'));
run('matlab/examples/example.m');
addpath('matlab/pkg');
archive = build_pkg(tempname(), fullfile(pwd(), 'target/matlab/ricemath_interp_mex.mex'));
pkg('install', '-local', archive);
pkg('load', 'ricemath-interp');
```

### Build with MATLAB

Build the C static library with the cargo command above. On a Linux MATLAB host,
from the repository root:

```matlab
mex('-R2017b', '-Icapi/include', '-Imatlab/src', '-Imatlab/generated', ...
    'matlab/src/mex_core.c', 'target/release/libricemath_interp_capi.a', ...
    '-ldl', '-lpthread', '-lm', '-outdir', 'target/matlab', ...
    '-output', 'ricemath_interp_mex');
addpath(fullfile(pwd(), 'matlab/src'), fullfile(pwd(), 'matlab/generated'), ...
        fullfile(pwd(), 'target/matlab'));
```

Adapt library names for other platforms. MATLAB users load the checkout paths directly.
The Octave package builder does not install a MATLAB package.

## Quick start

Add the paths shown above, or load the Octave package. This complete example prints values and returns an error as data.


Run [matlab/examples/example.m](https://github.com/ricemath/ricemath-interp/blob/main/matlab/examples/example.m) after adding the checkout paths or loading the package:

```matlab
% Example calls through the MATLAB/Octave MEX binding.
% Copyright (c) 2026 Kevin J. Rice
x = [0 1 2 4];
y = [0 2 1 5];
d = ricemath.interp.cubic_spline_slopes(x, y, 0, 0, 0);
fprintf('spline slopes: %.12g %.12g %.12g %.12g\n', d);
r = ricemath.interp.cubic_eval(x, y, d, 3);
fprintf('cubic value, d1, d2: %.12g %.12g %.12g\n', ...
        r.value, r.first_derivative, r.second_derivative);
d = ricemath.interp.pchip_slopes(single(x), single(y));
fprintf('pchip single slopes: %.12g %.12g %.12g %.12g\n', d);
v = ricemath.interp.linear_values_sorted(x, y, [1 3 4]);
fprintf('linear values: %.12g %.12g %.12g\n', v);
r = ricemath.interp.bilinear([0 2], [0 3], [0 9; -2 7], 0.5, 1.5);
fprintf('bilinear value, dx, dy: %.12g %.12g %.12g\n', r.value, r.dz_dx, r.dz_dy);
[~, err] = ricemath.interp.linear_eval(x, y, -1);
fprintf('outside: code=%.12g %s\n', err.code, err.kind_name);
```

<!-- expected output of matlab/examples/example.m -->
```text
spline slopes: 4.75 -0.125 -1.25 7.75
cubic value, d1, d2: 0.75 1.375 4.5
pchip single slopes: 3.5 0 0 4
linear values: 2 3 5
bilinear value, dx, dy: 4 -1 3
outside: code=7 outside_grid
```

To catch a thrown error, use one output inside try/catch:

<!-- replay-example -->
```matlab
try
    r = ricemath.interp.linear_eval([0 1], [12 14], 2);
catch err
    fprintf('%s\n', err.identifier);
end
```

```text
ricemath:interp:outside_grid
```

## Functions

The library does not convert units. In one dimension, `U` is the knot unit and `V` is the value unit.
For example, use hours for `U` and degrees Celsius for `V`.
In two dimensions, `X` and `Y` are axis units and `Z` is the height unit.
A knot is a place where you know a value. A slope is the change in value per unit distance.
A second derivative is the change in slope per unit distance.
An integral is the area under a curve. A cubic uses the third power of distance.
A spline joins cubic pieces smoothly. A secant is the straight line between two points.

Inputs are real full double, single or logical arrays. Integer, sparse, complex and text arrays are rejected.
Any single input selects single precision for all numeric results in that call.
Vectors can be rows or columns. Slope and batch results are columns.
Queries can be arrays. Scalar queries broadcast to the other query array.
Nonscalar query arrays must have identical shapes.
An interior knot uses the piece on its right for the second derivative.

The class methods PiecewiseCubic::eval and PiecewiseCubic::integral are exposed as cubic_eval and cubic_integral.

Not in this language: PiecewiseCubic::eval, PiecewiseCubic::integral, Linear::new, Linear::value, Linear::derivative, PiecewiseCubic::new, PiecewiseCubic::value, PiecewiseCubic::derivative, PiecewiseCubic::second_derivative

[check_grid](#check_grid) | [check_values](#check_values) | [find_interval](#find_interval) | [cubic_spline_slopes](#cubic_spline_slopes) | [periodic_spline_slopes](#periodic_spline_slopes) | [pchip_slopes](#pchip_slopes) | [akima_slopes](#akima_slopes) | [makima_slopes](#makima_slopes) | [linear_eval](#linear_eval) | [cubic_eval](#cubic_eval) | [linear_integral](#linear_integral) | [cubic_integral](#cubic_integral) | [linear_values_sorted](#linear_values_sorted) | [cubic_values_sorted](#cubic_values_sorted) | [bilinear](#bilinear) | [bicubic_slopes](#bicubic_slopes) | [bicubic](#bicubic) | [version](#version)

### check_grid

**In plain words:** Tells you if a list of knots is good to use. Use it when the list comes from a file or a user.

**Call:** `ricemath.interp.check_grid(x, min_points)`

**Inputs:**

| Name | Type and size | Unit | Meaning and limits |
|---|---|---|---|
| `x` | real double or single vector, n entries | U | Knots; finite, strictly increasing; n >= min_points. |
| `min_points` | real double or single scalar | none | Minimum count; integer 0 <= min_points < 1e9; normally 2, or 3 for periodic data. |

**Result:** Logical true on success.

**Errors:**

- `ricemath:interp:too_few_points`: too few knots; supply the minimum count.
- `ricemath:interp:not_increasing`: knots repeat or decrease; put them in strictly increasing order.
- `ricemath:interp:not_finite`: a grid, value or slope is NaN or infinite; supply finite data.
- `ricemath:interp:invalid_input`: wrong class, shape or selector; use the input table. See [Errors](#errors) for both output forms and system failures.

**Example:**

<!-- replay-example -->
```matlab
fprintf('%d\n', ricemath.interp.check_grid([0 1 2], 2));
```

```text
1
```

**Method:** It counts the knots, then looks at each knot once.

### check_values

**In plain words:** Tells you if a list of values is good to use with a list of knots. Use it before you give the values to a function.

**Call:** `ricemath.interp.check_values(v)`

This binding checks only that the entries are finite. It has no expected-length argument.
The curve functions check the value count against the knot count.

**Inputs:**

| Name | Type and size | Unit | Meaning and limits |
|---|---|---|---|
| `v` | real double or single vector, any length | any | Values; every entry must be finite. |

**Result:** Logical true on success.

**Errors:**

- `ricemath:interp:not_finite`: a value is NaN or infinite; supply finite values.
- `ricemath:interp:invalid_input`: wrong class, shape or selector; use the input table. See [Errors](#errors) for both output forms and system failures.

**Example:**

<!-- replay-example -->
```matlab
fprintf('%d\n', ricemath.interp.check_values([12 14 18]));
```

```text
1
```

**Method:** It looks at each value once and checks that it is finite.

### find_interval

**In plain words:** Tells you which piece of the knot list holds your point. Use it when you write your own code to pick a piece.

**Call:** `ricemath.interp.find_interval(x, t)`

**Inputs:**

| Name | Type and size | Unit | Meaning and limits |
|---|---|---|---|
| `x` | real double or single vector, n entries | U | Knots; finite, strictly increasing; n >= 2. |
| `t` | real double or single scalar or array | U | Query; outside points select an end piece; NaN gives 0. |

**Result:** Zero-based piece index; no unit; double, or single if any input is single. MATLAB preserves the shape of t.

**Errors:**

- `ricemath:interp:too_few_points`: too few knots; supply the minimum count.
- `ricemath:interp:not_increasing`: knots repeat or decrease; put them in strictly increasing order.
- `ricemath:interp:not_finite`: a grid, value or slope is NaN or infinite; supply finite data.
- `ricemath:interp:invalid_input`: wrong class, shape or selector; use the input table. See [Errors](#errors) for both output forms and system failures.

**Example:**

<!-- replay-example -->
```matlab
fprintf('%.12g\n', ricemath.interp.find_interval([0 1 2], 1));
```

```text
1
```

**Method:** It does a binary search (it halves the search range again and again).

### cubic_spline_slopes

**In plain words:** Makes the slopes of the smoothest curve through your points (a cubic spline: the curve bends without a jump in its slope or its bend). Use it for smooth data without noise.

**Call:** `ricemath.interp.cubic_spline_slopes(x, y, kind, left, right)`

**Inputs:**

| Name | Type and size | Unit | Meaning and limits |
|---|---|---|---|
| `x` | real double or single vector, n entries | U | Knots; finite, strictly increasing; n >= 2. |
| `y` | real double or single vector, n entries | V | Known values; finite; exactly one per knot. |
| `kind` | real double or single scalar | none | 0 not-a-knot; 1 natural (zero end bend); 2 clamped (given end slopes); 3 given end bends. |
| `left, right` | real double or single two scalars | V/U for kind 2; V/U² for kind 3 | Finite end derivatives; supply 0,0 for unused values of kinds 0 and 1. |

**Result:** Column, double, or single if any input is single. n knot slopes, in V/U.

**Errors:**

- `ricemath:interp:too_few_points`: too few knots; supply the minimum count.
- `ricemath:interp:not_increasing`: knots repeat or decrease; put them in strictly increasing order.
- `ricemath:interp:not_finite`: a grid, value or slope is NaN or infinite; supply finite data.
- `ricemath:interp:length_mismatch`: array lengths differ; use the sizes in the input table.
- `ricemath:interp:out_of_range`: a result is not finite; rescale the coordinates or values.
- `ricemath:interp:invalid_input`: an end condition is invalid; use the listed kind and finite end values.
- `ricemath:interp:invalid_input`: wrong class, shape or selector; use the input table. See [Errors](#errors) for both output forms and system failures.

**Example:**

<!-- replay-example -->
```matlab
d = ricemath.interp.cubic_spline_slopes([0 1 2], [12 14 18], 0, 0, 0);
fprintf('%.12g ', d); fprintf('\n');
```

```text
1 3 5 
```

**Method:** It solves a tridiagonal system of equations for the slopes (the Thomas method).

### periodic_spline_slopes

**In plain words:** Makes the slopes for data that repeat, such as the hour of the day or an angle. The curve joins smoothly where the data wrap around.

**Call:** `ricemath.interp.periodic_spline_slopes(x, y)`

**Inputs:**

| Name | Type and size | Unit | Meaning and limits |
|---|---|---|---|
| `x` | real double or single vector, n entries | U | Finite increasing knots; n >= 3; period = x(end)-x(1). |
| `y` | real double or single vector, n entries | V | Finite values; y(1) must equal y(end) exactly. Queries do not wrap. |

**Result:** Column, double, or single if any input is single. n knot slopes, in V/U.

**Errors:**

- `ricemath:interp:too_few_points`: too few knots; supply the minimum count.
- `ricemath:interp:not_increasing`: knots repeat or decrease; put them in strictly increasing order.
- `ricemath:interp:not_finite`: a grid, value or slope is NaN or infinite; supply finite data.
- `ricemath:interp:length_mismatch`: array lengths differ; use the sizes in the input table.
- `ricemath:interp:out_of_range`: a result is not finite; rescale the coordinates or values.
- `ricemath:interp:invalid_input`: end values differ; make them exactly equal.
- `ricemath:interp:invalid_input`: wrong class, shape or selector; use the input table. See [Errors](#errors) for both output forms and system failures.

**Example:**

<!-- replay-example -->
```matlab
d = ricemath.interp.periodic_spline_slopes([0 1 2], [12 14 12]);
fprintf('%.12g ', d); fprintf('\n');
```

```text
0 0 0 
```

**Method:** It solves a cyclic tridiagonal system of equations for the slopes.

### pchip_slopes

**In plain words:** Makes slopes that never let the curve overshoot your data. Use it when the data only go up or only go down, such as a running total.

**Call:** `ricemath.interp.pchip_slopes(x, y)`

**Inputs:**

| Name | Type and size | Unit | Meaning and limits |
|---|---|---|---|
| `x` | real double or single vector, n entries | U | Knots; finite, strictly increasing; n >= 2. |
| `y` | real double or single vector, n entries | V | Known values; finite; exactly one per knot. |

**Result:** Column, double, or single if any input is single. n knot slopes, in V/U.

**Errors:**

- `ricemath:interp:too_few_points`: too few knots; supply the minimum count.
- `ricemath:interp:not_increasing`: knots repeat or decrease; put them in strictly increasing order.
- `ricemath:interp:not_finite`: a grid, value or slope is NaN or infinite; supply finite data.
- `ricemath:interp:length_mismatch`: array lengths differ; use the sizes in the input table.
- `ricemath:interp:out_of_range`: a result is not finite; rescale the coordinates or values.
- `ricemath:interp:invalid_input`: wrong class, shape or selector; use the input table. See [Errors](#errors) for both output forms and system failures.

**Example:**

<!-- replay-example -->
```matlab
d = ricemath.interp.pchip_slopes(single([0 1 2]), single([12 14 18]));
fprintf('%.12g ', d); fprintf('\n');
```

```text
1 2.66666674614 5 
```

**Method:** It uses a weighted mean of the neighbour secants (the lines between points), and it sets a slope to 0 where the data change direction.

### akima_slopes

**In plain words:** Makes slopes that follow local changes of the data and are not pulled by a far point. Use it for data with a bump.

**Call:** `ricemath.interp.akima_slopes(x, y)`

**Inputs:**

| Name | Type and size | Unit | Meaning and limits |
|---|---|---|---|
| `x` | real double or single vector, n entries | U | Knots; finite, strictly increasing; n >= 2. |
| `y` | real double or single vector, n entries | V | Known values; finite; exactly one per knot. |

**Result:** Column, double, or single if any input is single. n knot slopes, in V/U.

**Errors:**

- `ricemath:interp:too_few_points`: too few knots; supply the minimum count.
- `ricemath:interp:not_increasing`: knots repeat or decrease; put them in strictly increasing order.
- `ricemath:interp:not_finite`: a grid, value or slope is NaN or infinite; supply finite data.
- `ricemath:interp:length_mismatch`: array lengths differ; use the sizes in the input table.
- `ricemath:interp:out_of_range`: a result is not finite; rescale the coordinates or values.
- `ricemath:interp:invalid_input`: wrong class, shape or selector; use the input table. See [Errors](#errors) for both output forms and system failures.

**Example:**

<!-- replay-example -->
```matlab
d = ricemath.interp.akima_slopes(single([0 1 2]), single([12 14 18]));
fprintf('%.12g ', d); fprintf('\n');
```

```text
1 3 5 
```

**Method:** It uses the Akima (1970) weighted mean of the nearby secants.

### makima_slopes

**In plain words:** Makes slopes like Akima, with less overshoot on flat parts. Use it for data with flat parts and bumps.

**Call:** `ricemath.interp.makima_slopes(x, y)`

**Inputs:**

| Name | Type and size | Unit | Meaning and limits |
|---|---|---|---|
| `x` | real double or single vector, n entries | U | Knots; finite, strictly increasing; n >= 2. |
| `y` | real double or single vector, n entries | V | Known values; finite; exactly one per knot. |

**Result:** Column, double, or single if any input is single. n knot slopes, in V/U.

**Errors:**

- `ricemath:interp:too_few_points`: too few knots; supply the minimum count.
- `ricemath:interp:not_increasing`: knots repeat or decrease; put them in strictly increasing order.
- `ricemath:interp:not_finite`: a grid, value or slope is NaN or infinite; supply finite data.
- `ricemath:interp:length_mismatch`: array lengths differ; use the sizes in the input table.
- `ricemath:interp:out_of_range`: a result is not finite; rescale the coordinates or values.
- `ricemath:interp:invalid_input`: wrong class, shape or selector; use the input table. See [Errors](#errors) for both output forms and system failures.

**Example:**

<!-- replay-example -->
```matlab
d = ricemath.interp.makima_slopes(single([0 1 2]), single([12 14 18]));
fprintf('%.12g ', d); fprintf('\n');
```

```text
0.75 2.59999990463 4.71428585052 
```

**Method:** It uses the modified Akima weights.

### linear_eval

**In plain words:** Gives you the value and the steepness of the line at one point, in one call.

**Call:** `ricemath.interp.linear_eval(x, y, t, extrapolate)`

**Inputs:**

| Name | Type and size | Unit | Meaning and limits |
|---|---|---|---|
| `x` | real double or single vector, n entries | U | Knots; finite, strictly increasing; n >= 2. |
| `y` | real double or single vector, n entries | V | Known values; finite; exactly one per knot. |
| `t` | real double or single scalar or array | U | Finite query points; inside grid for rule 0. |
| `extrapolate` | real double or single scalar | none | Optional: 0 rejects points outside the grid (default); 1 continues the end piece. No other code. |

**Result:** Scalar struct with fields value (V), derivative (V/U); double, or single if any input is single. Each field has the query array shape.

**Errors:**

- `ricemath:interp:too_few_points`: too few knots; supply the minimum count.
- `ricemath:interp:not_increasing`: knots repeat or decrease; put them in strictly increasing order.
- `ricemath:interp:not_finite`: a grid, value or slope is NaN or infinite; supply finite data.
- `ricemath:interp:length_mismatch`: array lengths differ; use the sizes in the input table.
- `ricemath:interp:out_of_range`: a result is not finite; rescale the coordinates or values.
- `ricemath:interp:invalid_input`: a query or limit is not finite; supply finite coordinates.
- `ricemath:interp:outside_grid`: a query or limit is outside; correct it or use extrapolate=1.
- `ricemath:interp:invalid_input`: wrong class, shape or selector; use the input table. See [Errors](#errors) for both output forms and system failures.

**Example:**

<!-- replay-example -->
```matlab
r = ricemath.interp.linear_eval([0 1 2], [12 14 18], 0.5);
fprintf('%.12g ', [r.value, r.derivative]); fprintf('\n');
```

```text
13 2 
```

**Method:** It finds the piece, then uses the line of that piece.

### cubic_eval

**In plain words:** Gives you the value, the slope and the bend of the curve at one point, in one call.

**Call:** `ricemath.interp.cubic_eval(x, y, d, t, extrapolate)`

**Inputs:**

| Name | Type and size | Unit | Meaning and limits |
|---|---|---|---|
| `x` | real double or single vector, n entries | U | Knots; finite, strictly increasing; n >= 2. |
| `y` | real double or single vector, n entries | V | Known values; finite; exactly one per knot. |
| `d` | real double or single vector, n entries | V/U | Given knot slopes; finite; same count as x. |
| `t` | real double or single scalar or array | U | Finite query points; inside grid for rule 0. |
| `extrapolate` | real double or single scalar | none | Optional: 0 rejects points outside the grid (default); 1 continues the end piece. No other code. |

**Result:** Scalar struct with fields value (V), first_derivative (V/U), second_derivative (V/U²); double, or single if any input is single. Each field has the query array shape.

**Errors:**

- `ricemath:interp:too_few_points`: too few knots; supply the minimum count.
- `ricemath:interp:not_increasing`: knots repeat or decrease; put them in strictly increasing order.
- `ricemath:interp:not_finite`: a grid, value or slope is NaN or infinite; supply finite data.
- `ricemath:interp:length_mismatch`: array lengths differ; use the sizes in the input table.
- `ricemath:interp:out_of_range`: a result is not finite; rescale the coordinates or values.
- `ricemath:interp:invalid_input`: a query or limit is not finite; supply finite coordinates.
- `ricemath:interp:outside_grid`: a query or limit is outside; correct it or use extrapolate=1.
- `ricemath:interp:invalid_input`: wrong class, shape or selector; use the input table. See [Errors](#errors) for both output forms and system failures.

**Example:**

<!-- replay-example -->
```matlab
r = ricemath.interp.cubic_eval([0 1 2], [12 14 18], [1 3 5], 0.5);
fprintf('%.12g ', [r.value, r.first_derivative, r.second_derivative]); fprintf('\n');
```

```text
12.75 2 2 
```

**Method:** It finds the piece and evaluates its cubic and the derivatives of the cubic.

### linear_integral

**In plain words:** Tells you the area under the line between two points. Use it for a total, such as the distance when you know the speed.

**Call:** `ricemath.interp.linear_integral(x, y, a, b, extrapolate)`

**Inputs:**

| Name | Type and size | Unit | Meaning and limits |
|---|---|---|---|
| `x` | real double or single vector, n entries | U | Knots; finite, strictly increasing; n >= 2. |
| `y` | real double or single vector, n entries | V | Known values; finite; exactly one per knot. |
| `a, b` | real double or single scalar or matching arrays | U | Finite limits; inside grid for rule 0; reversed limits change the sign. |
| `extrapolate` | real double or single scalar | none | Optional: 0 rejects points outside the grid (default); 1 continues the end piece. No other code. |

**Result:** Integral, in V*U; double, or single if any input is single. Array shape follows the first nonscalar limit.

**Errors:**

- `ricemath:interp:too_few_points`: too few knots; supply the minimum count.
- `ricemath:interp:not_increasing`: knots repeat or decrease; put them in strictly increasing order.
- `ricemath:interp:not_finite`: a grid, value or slope is NaN or infinite; supply finite data.
- `ricemath:interp:length_mismatch`: array lengths differ; use the sizes in the input table.
- `ricemath:interp:out_of_range`: a result is not finite; rescale the coordinates or values.
- `ricemath:interp:invalid_input`: a query or limit is not finite; supply finite coordinates.
- `ricemath:interp:outside_grid`: a query or limit is outside; correct it or use extrapolate=1.
- `ricemath:interp:invalid_input`: wrong class, shape or selector; use the input table. See [Errors](#errors) for both output forms and system failures.

**Example:**

<!-- replay-example -->
```matlab
v = ricemath.interp.linear_integral([0 1 2], [12 14 18], 0, 2);
fprintf('%.12g ', v); fprintf('\n');
```

```text
29 
```

**Method:** It adds the exact area of each piece (a trapezoid) between the two points.

### cubic_integral

**In plain words:** Tells you the area under the curve between two points.

**Call:** `ricemath.interp.cubic_integral(x, y, d, a, b, extrapolate)`

**Inputs:**

| Name | Type and size | Unit | Meaning and limits |
|---|---|---|---|
| `x` | real double or single vector, n entries | U | Knots; finite, strictly increasing; n >= 2. |
| `y` | real double or single vector, n entries | V | Known values; finite; exactly one per knot. |
| `d` | real double or single vector, n entries | V/U | Given knot slopes; finite; same count as x. |
| `a, b` | real double or single scalar or matching arrays | U | Finite limits; inside grid for rule 0; reversed limits change the sign. |
| `extrapolate` | real double or single scalar | none | Optional: 0 rejects points outside the grid (default); 1 continues the end piece. No other code. |

**Result:** Integral, in V*U; double, or single if any input is single. Array shape follows the first nonscalar limit.

**Errors:**

- `ricemath:interp:too_few_points`: too few knots; supply the minimum count.
- `ricemath:interp:not_increasing`: knots repeat or decrease; put them in strictly increasing order.
- `ricemath:interp:not_finite`: a grid, value or slope is NaN or infinite; supply finite data.
- `ricemath:interp:length_mismatch`: array lengths differ; use the sizes in the input table.
- `ricemath:interp:out_of_range`: a result is not finite; rescale the coordinates or values.
- `ricemath:interp:invalid_input`: a query or limit is not finite; supply finite coordinates.
- `ricemath:interp:outside_grid`: a query or limit is outside; correct it or use extrapolate=1.
- `ricemath:interp:invalid_input`: wrong class, shape or selector; use the input table. See [Errors](#errors) for both output forms and system failures.

**Example:**

<!-- replay-example -->
```matlab
v = ricemath.interp.cubic_integral([0 1 2], [12 14 18], [1 3 5], 0, 2);
fprintf('%.12g ', v); fprintf('\n');
```

```text
28.6666666667 
```

**Method:** It adds the exact integral of the cubic of each piece between the two points.

### linear_values_sorted

**In plain words:** Gives you the values of a `Linear` curve at many points that are already in order.

**Call:** `ricemath.interp.linear_values_sorted(x, y, t, extrapolate)`

**Inputs:**

| Name | Type and size | Unit | Meaning and limits |
|---|---|---|---|
| `x` | real double or single vector, n entries | U | Knots; finite, strictly increasing; n >= 2. |
| `y` | real double or single vector, n entries | V | Known values; finite; exactly one per knot. |
| `t` | real double or single vector, m entries | U | Finite, nondecreasing queries; repeats and empty vectors accepted; inside grid for rule 0. |
| `extrapolate` | real double or single scalar | none | Optional: 0 rejects points outside the grid (default); 1 continues the end piece. No other code. |

**Result:** Column of m values, in V; double, or single if any input is single.

**Errors:**

- `ricemath:interp:too_few_points`: too few knots; supply the minimum count.
- `ricemath:interp:not_increasing`: knots repeat or decrease; put them in strictly increasing order.
- `ricemath:interp:not_finite`: a grid, value or slope is NaN or infinite; supply finite data.
- `ricemath:interp:length_mismatch`: array lengths differ; use the sizes in the input table.
- `ricemath:interp:out_of_range`: a result is not finite; rescale the coordinates or values.
- `ricemath:interp:invalid_input`: a query or limit is not finite; supply finite coordinates.
- `ricemath:interp:outside_grid`: a query or limit is outside; correct it or use extrapolate=1.
- `ricemath:interp:not_increasing`: queries decrease; sort them in nondecreasing order.
- `ricemath:interp:invalid_input`: wrong class, shape or selector; use the input table. See [Errors](#errors) for both output forms and system failures.

**Example:**

<!-- replay-example -->
```matlab
v = ricemath.interp.linear_values_sorted([0 1 2], [12 14 18], [0.5 1.5]);
fprintf('%.12g ', v); fprintf('\n');
```

```text
13 16 
```

**Method:** It walks forward along the knots once, so it needs time in proportion to the knots plus the points.

### cubic_values_sorted

**In plain words:** Gives you the values of a `PiecewiseCubic` curve at many points that are already in order.

**Call:** `ricemath.interp.cubic_values_sorted(x, y, d, t, extrapolate)`

**Inputs:**

| Name | Type and size | Unit | Meaning and limits |
|---|---|---|---|
| `x` | real double or single vector, n entries | U | Knots; finite, strictly increasing; n >= 2. |
| `y` | real double or single vector, n entries | V | Known values; finite; exactly one per knot. |
| `d` | real double or single vector, n entries | V/U | Given knot slopes; finite; same count as x. |
| `t` | real double or single vector, m entries | U | Finite, nondecreasing queries; repeats and empty vectors accepted; inside grid for rule 0. |
| `extrapolate` | real double or single scalar | none | Optional: 0 rejects points outside the grid (default); 1 continues the end piece. No other code. |

**Result:** Column of m values, in V; double, or single if any input is single.

**Errors:**

- `ricemath:interp:too_few_points`: too few knots; supply the minimum count.
- `ricemath:interp:not_increasing`: knots repeat or decrease; put them in strictly increasing order.
- `ricemath:interp:not_finite`: a grid, value or slope is NaN or infinite; supply finite data.
- `ricemath:interp:length_mismatch`: array lengths differ; use the sizes in the input table.
- `ricemath:interp:out_of_range`: a result is not finite; rescale the coordinates or values.
- `ricemath:interp:invalid_input`: a query or limit is not finite; supply finite coordinates.
- `ricemath:interp:outside_grid`: a query or limit is outside; correct it or use extrapolate=1.
- `ricemath:interp:not_increasing`: queries decrease; sort them in nondecreasing order.
- `ricemath:interp:invalid_input`: wrong class, shape or selector; use the input table. See [Errors](#errors) for both output forms and system failures.

**Example:**

<!-- replay-example -->
```matlab
v = ricemath.interp.cubic_values_sorted([0 1 2], [12 14 18], [1 3 5], [0.5 1.5]);
fprintf('%.12g ', v); fprintf('\n');
```

```text
12.75 15.75 
```

**Method:** It walks forward along the knots once, so it needs time in proportion to the knots plus the points.

### bilinear

**In plain words:** Tells you the height of a surface at one point when you know the heights on a grid. It is simple and fast, and the surface has creases.

**Call:** `ricemath.interp.bilinear(x, y, z, px, py, extrapolate)`

**Inputs:**

| Name | Type and size | Unit | Meaning and limits |
|---|---|---|---|
| `x` | real double or single vector, nx entries | X | Finite, increasing knots; nx >= 2. |
| `y` | real double or single vector, ny entries | Y | Finite, increasing knots; ny >= 2. |
| `z` | real double or single nx-by-ny matrix | Z | Finite heights; z(i,j) is at (x(i),y(j)). |
| `px, py` | real double or single scalar or matching arrays | X, Y | Finite query coordinates; inside both axes for rule 0. |
| `extrapolate` | real double or single scalar | none | Optional: 0 rejects points outside the grid (default); 1 continues the end piece. No other code. |

**Result:** Scalar struct with fields value (Z), dz_dx (Z/X), dz_dy (Z/Y); double, or single if any input is single. Each field has the query array shape.

**Errors:**

- `ricemath:interp:too_few_points`: too few knots; supply the minimum count.
- `ricemath:interp:not_increasing`: knots repeat or decrease; put them in strictly increasing order.
- `ricemath:interp:not_finite`: a grid, value or slope is NaN or infinite; supply finite data.
- `ricemath:interp:length_mismatch`: array lengths differ; use the sizes in the input table.
- `ricemath:interp:out_of_range`: a result is not finite; rescale the coordinates or values.
- `ricemath:interp:invalid_input`: a query or limit is not finite; supply finite coordinates.
- `ricemath:interp:outside_grid`: a query or limit is outside; correct it or use extrapolate=1.
- `ricemath:interp:invalid_input`: wrong class, shape or selector; use the input table. See [Errors](#errors) for both output forms and system failures.

**Example:**

<!-- replay-example -->
```matlab
v = ricemath.interp.bilinear([0 2], [0 3], [0 9; -2 7], 0.5, 1.5);
fprintf('%.12g ', [v.value, v.dz_dx, v.dz_dy]); fprintf('\n');
```

```text
4 -1 3 
```

**Method:** It does linear interpolation in one direction, then in the other.

### bicubic_slopes

**In plain words:** Makes the slopes that `bicubic` needs. Call it once for each grid.

**Call:** `ricemath.interp.bicubic_slopes(x, y, z)`

**Inputs:**

| Name | Type and size | Unit | Meaning and limits |
|---|---|---|---|
| `x` | real double or single vector, nx entries | X | Finite, increasing knots; nx >= 2. |
| `y` | real double or single vector, ny entries | Y | Finite, increasing knots; ny >= 2. |
| `z` | real double or single nx-by-ny matrix | Z | Finite heights; z(i,j) is at (x(i),y(j)). |

**Result:** Column, double, or single if any input is single. 3*nx*ny entries: zx (Z/X), zy (Z/Y), zxy (Z/(X*Y)), each in row order.

**Errors:**

- `ricemath:interp:too_few_points`: too few knots; supply the minimum count.
- `ricemath:interp:not_increasing`: knots repeat or decrease; put them in strictly increasing order.
- `ricemath:interp:not_finite`: a grid, value or slope is NaN or infinite; supply finite data.
- `ricemath:interp:length_mismatch`: array lengths differ; use the sizes in the input table.
- `ricemath:interp:out_of_range`: a result is not finite; rescale the coordinates or values.
- `ricemath:interp:invalid_input`: wrong class, shape or selector; use the input table. See [Errors](#errors) for both output forms and system failures.

**Example:**

<!-- replay-example -->
```matlab
v = ricemath.interp.bicubic_slopes([0 2], [0 3], [0 9; -2 7]);
fprintf('%.12g ', v); fprintf('\n');
```

```text
-1 -1 -1 -1 3 3 3 3 0 0 0 0 
```

**Method:** It fits a not-a-knot cubic spline along each row and each column.

### bicubic

**In plain words:** Tells you the height of a smooth surface at one point when you know the heights on a grid. Use it when a surface with creases is not good enough.

**Call:** `ricemath.interp.bicubic(x, y, z, slopes, px, py, extrapolate)`

**Inputs:**

| Name | Type and size | Unit | Meaning and limits |
|---|---|---|---|
| `x` | real double or single vector, nx entries | X | Finite, increasing knots; nx >= 2. |
| `y` | real double or single vector, ny entries | Y | Finite, increasing knots; ny >= 2. |
| `z` | real double or single nx-by-ny matrix | Z | Finite heights; z(i,j) is at (x(i),y(j)). |
| `slopes` | real double or single vector, 3*nx*ny entries | Z/X, Z/Y, Z/(X*Y) | Finite blocks zx, zy, zxy from bicubic_slopes; pass unchanged. |
| `px, py` | real double or single scalar or matching arrays | X, Y | Finite query coordinates; inside both axes for rule 0. |
| `extrapolate` | real double or single scalar | none | Optional: 0 rejects points outside the grid (default); 1 continues the end piece. No other code. |

**Result:** Scalar struct with fields value (Z), dz_dx (Z/X), dz_dy (Z/Y); double, or single if any input is single. Each field has the query array shape.

**Errors:**

- `ricemath:interp:too_few_points`: too few knots; supply the minimum count.
- `ricemath:interp:not_increasing`: knots repeat or decrease; put them in strictly increasing order.
- `ricemath:interp:not_finite`: a grid, value or slope is NaN or infinite; supply finite data.
- `ricemath:interp:length_mismatch`: array lengths differ; use the sizes in the input table.
- `ricemath:interp:out_of_range`: a result is not finite; rescale the coordinates or values.
- `ricemath:interp:invalid_input`: a query or limit is not finite; supply finite coordinates.
- `ricemath:interp:outside_grid`: a query or limit is outside; correct it or use extrapolate=1.
- `ricemath:interp:invalid_input`: wrong class, shape or selector; use the input table. See [Errors](#errors) for both output forms and system failures.

**Example:**

<!-- replay-example -->
```matlab
s = ricemath.interp.bicubic_slopes([0 2], [0 3], [0 9; -2 7]);
v = ricemath.interp.bicubic([0 2], [0 3], [0 9; -2 7], s, 0.5, 1.5);
fprintf('%.12g ', [v.value, v.dz_dx, v.dz_dy]); fprintf('\n');
```

```text
4 -1 3 
```

**Method:** It evaluates a cubic patch (a small surface piece) built from the values and the slopes at the four corners of the cell.

### version

**In plain words:** Gives the version of the library loaded by this package.

**Call:** `ricemath.interp.version()`

**Inputs:** None.

**Result:** Character row vector; no unit; core version string.

**Errors:** No numerical errors. The MEX file must be on the search path.

**Example:**

<!-- replay-example -->
```matlab
fprintf('%s\n', ricemath.interp.version());
```

```text
0.1.2
```

**Method:** It reads the core version string.

## B-splines and smoothing splines

**In plain words:** A B-spline is a smooth curve built from knots and coefficients. These functions make such curves from your data, evaluate them, and fit noisy data with a smoothing spline. Every function takes real double or single arrays; a single input calls the single-precision export.

| Call | Result |
|---|---|
| `ricemath.interp.bspline_basis(t, k, x)` | struct `values` (k+1 basis values) and `span` (zero-based) |
| `ricemath.interp.bspline_basis_derivs(t, k, x, order)` | struct `values` ((order+1)-by-(k+1)) and `span` |
| `ricemath.interp.bspline_value(t, c, k, x)` | the value at `x` |
| `ricemath.interp.bspline_derivative(t, c, k, x, order)` | the derivative at `x`; add `extrapolate` (0 or 1) as last input |
| `ricemath.interp.bspline_integral(t, c, k, a, b)` | the integral from `a` to `b` |
| `ricemath.interp.bspline_insert_knot(t, c, k, x)` | struct `t` and `c`; the curve does not change |
| `ricemath.interp.bspline_interpolate_knots(t, x, y, k)` | coefficients on the given knots |
| `ricemath.interp.bspline_interpolate(x, y, k)` | struct `t` and `c` with not-a-knot ends |
| `ricemath.interp.bspline_interpolate_end(x, y, k, end, left, right)` | struct `t` and `c`; `end` is 0 not-a-knot, 1 natural, 2 clamped (odd `k`) |
| `ricemath.interp.bspline_least_squares(t, x, y, k)` | least-squares coefficients on the given knots |
| `ricemath.interp.smoothing_spline_lambda(x, y, lambda, w)` | struct `fit`, `slopes`, `lambda`, `edf`, `sse`; `w` is optional weights |
| `ricemath.interp.smoothing_spline_sse(x, y, target, w)` | the same, with `lambda` chosen so the squared error is `target` |
| `ricemath.interp.smoothing_spline_gcv(x, y, w)` | the same, with `lambda` chosen by cross-validation |

The degree `k` is 0 to 7. A spline with n coefficients has n + k + 1 knots. The units of `t`, `x` and `a`, `b` are the units of the abscissa; `c`, `y`, `fit` have the unit of the values. Errors use the identifiers of [Errors](#errors): `outside_grid` for a point outside the knots, `invalid_input` for a degree above 7 or a negative `lambda`. The tests are in `matlab/tests/test_splines.m`.

**Example:**

<!-- replay-example -->
```matlab
fprintf('%.12g\n', ricemath.interp.bspline_value([0 0 1 1], [0 1], 1, 0.25));
```

```text
0.25
```

## Rational interpolation without poles

**In plain words:** A Floater-Hormann curve passes through your points and has no pole, for any spacing of the points. Make the weights once, then evaluate. Give `d` (0 to numel(x)-1) as the blending degree; 3 is a good start. Every function takes real double or single arrays; a single input calls the single-precision export.

| Call | Result |
|---|---|
| `ricemath.interp.floater_hormann_weights(x, d)` | column vector of numel(x) weights |
| `ricemath.interp.barycentric_rational_eval(x, y, w, t)` | the value at the scalar `t`; add `extrapolate` (0 or 1) as last input |
| `ricemath.interp.barycentric_rational_derivative(x, y, w, t)` | the first derivative at `t`; add `extrapolate` as last input |
| `ricemath.interp.floater_hormann(x, y, d, t)` | the value at `t`, weights made inside; add `extrapolate` as last input |

`x` is strictly increasing (unit of the abscissa); `y` and the result have the unit of the values; the derivative has the unit of `y` per unit of `x`; the weights have no unit. Errors use the identifiers of [Errors](#errors): `outside_grid` for `t` outside `x` when `extrapolate` is 0, `invalid_input` for `d` above numel(x)-1, `length_mismatch` for vectors of different length. The tests are in `matlab/tests/test_rational.m`.

**Example:**

<!-- replay-example -->
```matlab
w = ricemath.interp.floater_hormann_weights(0:4, 0);
fprintf('%g ', w); fprintf('\n');
```

```text
1 -1 1 -1 1 
```

<!-- replay-example -->
```matlab
x = 0:4;
w = ricemath.interp.floater_hormann_weights(x, 4);
fprintf('%.6f\n', ricemath.interp.barycentric_rational_eval(x, x .^ 2, w, 1.5));
```

```text
2.250000
```

<!-- replay-example -->
```matlab
x = 0:4;
w = ricemath.interp.floater_hormann_weights(x, 4);
fprintf('%.6f\n', ricemath.interp.barycentric_rational_derivative(x, x .^ 2, w, 1.5));
```

```text
3.000000
```

<!-- replay-example -->
```matlab
x = 0:4;
fprintf('%.6f\n', ricemath.interp.floater_hormann(x, x .^ 2, 4, 2.5));
```

```text
6.250000
```

## Uncertainty, derivatives, AAA, n-dimensional grids and scattered points

**In plain words:** These functions give the same results as the C functions with the same names. Each one takes real vectors and scalars, in double or single precision. A grid or a point set has no cell array: you give flat vectors, as the table shows. A result with an uncertainty is a struct with `value` and `uncertainty`; `pchip_u` and `akima_u` add `rule_switch` (1 when the slope rule switches). The end rule of a cubic spline is three inputs: `kind` (0 not-a-knot, 1 natural, 2 clamped, 3 second derivative), `left` and `right`.

| Call | Result |
|---|---|
| `ricemath.interp.linear_u(x, y, u_y, xq)`, `ricemath.interp.linear_u_cov(x, y, cov, xq)`, `ricemath.interp.linear_u_xq(x, y, u_y, xq, u_xq)` | struct: linear value and its uncertainty |
| `ricemath.interp.covariance_between_linear(x, u_y, xq1, xq2)` | covariance of two linear values |
| `ricemath.interp.cubic_u(x, y, u_y, kind, left, right, xq)`, `ricemath.interp.cubic_u_cov(x, y, cov, kind, left, right, xq)`, `ricemath.interp.cubic_u_xq(x, y, u_y, kind, left, right, xq, u_xq)` | struct: cubic spline value and its uncertainty |
| `ricemath.interp.covariance_between_cubic(x, u_y, kind, left, right, xq1, xq2)` | covariance of two cubic spline values |
| `ricemath.interp.pchip_u(x, y, u_y, xq)`, `ricemath.interp.pchip_u_xq(x, y, u_y, xq, u_xq)`, `ricemath.interp.akima_u(x, y, u_y, xq)`, `ricemath.interp.akima_u_xq(x, y, u_y, xq, u_xq)` | struct: value, uncertainty, rule_switch |
| `ricemath.interp.influence_weights_linear(x, xq)`, `ricemath.interp.influence_weights_cubic(x, kind, left, right, xq)` | column vector of numel(x) weights of the table values |
| `ricemath.interp.fd_weights(x0, nodes, order)`, `ricemath.interp.fd_weights_all_orders(x0, nodes, order)`, `ricemath.interp.fd_stencil_uniform(order, accuracy, kind)`, `ricemath.interp.noise_gain(weights)` | finite-difference weights (a row, a matrix of order+1 rows, a column) and the noise gain |
| `ricemath.interp.derivative_sampled(x, y, order, points)`, `ricemath.interp.derivative_sampled_u(x, y, u_y, order, points)`, `ricemath.interp.derivative_at(x, y, xq, order, points)`, `ricemath.interp.derivative_at_u(x, y, u_y, xq, order, points)` | derivative at every sample, or at `xq` (with uncertainty for the `_u` forms) |
| `ricemath.interp.aaa_fit(z, f, tolerance, max_degree)`, `ricemath.interp.aaa_eval(fit, x)` | AAA fit vector (3*m values) and its value at `x` |
| `ricemath.interp.linear_nd(axes, axis_len, z, p, outside)`, `ricemath.interp.linear_nd_grad(...)`, `ricemath.interp.nearest_nd(...)` | value (struct with `value` and `grad` for `linear_nd_grad`) on a grid of 1 to 8 axes. `axes` holds all axes one after the other; `axis_len` holds their lengths; `z` is row-major with the last axis fastest |
| `ricemath.interp.linear3(x, y, w, z, p, outside)`, `ricemath.interp.tricubic_slopes(x, y, w, z)`, `ricemath.interp.tricubic(x, y, w, z, slopes, p, outside)` | column vector [value; d/dx; d/dy; d/dw], or the slopes vector |
| `ricemath.interp.rbf_fit(kernel, dim, pts, y, shape, smoothing)`, `ricemath.interp.rbf_value(kernel, dim, pts, coef, shape, p)`, `ricemath.interp.idw_value(dim, pts, y, power, p)` | struct with `coef` and `cond`, or the value at `p`. `pts` holds the points one after the other |

Errors use the identifier `ricemath:interp:<kind>`, as for the other functions. A code or count input that is not a whole number gives `invalid_input`.

Some C functions have no MATLAB function, each for a reason. The length functions (`aaa_work_len`, `bspline_work_len`, `smoothing_spline_work_len`, `rbf_tail_len`, `rbf_coef_len`, `rbf_work_len`, `tricubic_slopes_len`) are not needed, because the gateway makes its own work space. `status_name`, `error_kind` and `error_kind_name` are not needed, because the error identifier and message carry the kind.

## Errors

One output, `out = ricemath.interp.linear_eval(x,y,t)`, throws the Rust Display
message on failure. Identifiers use `ricemath:interp:` followed by `too_few_points`, `not_increasing`, `not_finite`,
`length_mismatch`, `buffer_too_short`, `invalid_input`, `outside_grid`,
`out_of_range`, `null_pointer`, `panic`, or `unknown_error`.

Two outputs, `[out,err] = ricemath.interp.linear_eval(x,y,t)`, returns `err = []`
on success. A C failure returns `out = []` and an error struct with
`status`, `code` (the complete C code), `kind_name`, `message`, `set`, `field`, and
`reason`. Optional fields `expected`, `found`, `index` are uint64 counts or
zero-based indices; `expected_value`, `found_value` are double values. A field
is present only when its bit in `set` is set. See [C error details](https://github.com/ricemath/ricemath-interp/blob/main/docs/c-api.md#error-details)
for masks and code encoding. Argument type, shape and gateway validation errors
still throw in the two-output form. `version` supports both output forms too.


A missing MEX file gives the host application's undefined-function error; build it and add its directory.
Internal buffer or system errors (buffer_too_short, null_pointer, panic, unknown_error) require a bug report if valid inputs reproduce them.

## Number types

Double has about 16 significant digits. Single has about 7.
Any single input rounds all numbers in that call to single. Numeric outputs are single.
Otherwise outputs are double. Checks return logical values. Error fields retain their documented types.
Double results keep the Rust f64 bits; single results keep the Rust f32 bits.

## Accuracy

The core was compared with exact rational calculations and independent high-precision calculations.
The largest measured error divided by its allowed error was 0.1254 for double and 0.1215 for single.
A ratio below 1 passes. These are scaled errors, not percentages of the result.
The allowed error depends on the size of the local calculation and the number type.
MATLAB/Octave replay also compares the result bits with the native core for both types.
These comparisons do not bound errors in your measurements or all possible inputs.
See the [measured report](https://github.com/ricemath/ricemath-interp/blob/main/docs/validation-report.json).

## Release notes

- **Repository version 0.1.2 (2026-12-14):** Plain-language descriptions for the library and every function.
- **Repository version 0.1.1:** Build MATLAB and Octave from this checkout; no package registry release.

See the [full release notes](https://github.com/ricemath/ricemath-interp/blob/main/CHANGELOG.md).

## Help

Report a problem on the [issues page](https://github.com/ricemath/ricemath-interp/issues).
Include your application version, input data and error message.

## Technical notes

The gate has no MATLAB licence; checkcode is an owner step (D54).
The builder and %!test runner use Octave.

`build_pkg(out_dir, mex_file)` stages the sources, generated wrappers, MEX file,
DESCRIPTION, generated INDEX and both licences under `out_dir`, then removes the
staging folder and returns the absolute `ricemath-interp-0.1.2.tar.gz` path.
It rejects checkout output paths, including symlinks. Building uses Python 3 for
`--list`; installation and use need neither Python nor Rust. Installation uses
Octave's local prefix and list unless set with `pkg prefix` and `pkg local_list`.
Remove the package with `pkg uninstall -local ricemath-interp`.

The numerical wrappers call one MEX gateway and the C library. The gateway allocates work buffers and descriptors.
C status and kind helpers appear through error structs. ricemath_interp_call is internal.
Run `nice -n 10 tools/gate.sh` from the checkout. MATLAB steps check:

- Generated files against the C header with `python3 -I tools/matlab/gen_mex.py --check`.
- `mh_style matlab`, `mh_lint matlab`, and `mh_metric --ci matlab` (MISS_HIT).
- Gateway C lint with strict GCC warnings and analyzer, clang-tidy and cppcheck.
- The MEX build and `matlab/tests/run_tests.m`, including the native fixture
  replay, array shapes, both error forms, documentation and package installation.

Lint exceptions: `% mh:ignore_style -- <reason>` or
`%| pragma Justify(mh_metric, "<metric>", "<reason>");`. Never hand-edit generated files.

Documentation tests use `evalc`, name differing lines, and check the script and `--list` names.
Package tests build, install, load, call and uninstall in an isolated Octave process with a temporary prefix and list.
`onCleanup` removes temporary folders even after failure. New tests run in under one minute.


---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-interp/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-interp/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
