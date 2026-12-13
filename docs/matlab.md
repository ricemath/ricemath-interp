# `ricemath.interp`, for MATLAB and Octave

**Languages:** [Rust](https://github.com/ricemath/ricemath-interp/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-interp/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-interp/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-interp/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-interp/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-interp/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-interp/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-interp/blob/main/docs/pages/under-construction.md#java) | [Ada (under construction)](https://github.com/ricemath/ricemath-interp/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-interp/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-interp/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-interp/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-interp/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-interp/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-interp/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-interp/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-interp/blob/main/docs/pages/under-construction.md#vb)

Sometimes you know a value at only a few places. For example, you measure the temperature at 8:00, 12:00 and 16:00. You want to know the temperature at 10:30. This library works out that missing value. This is called interpolation. It also tells you how fast the value changes, and the total amount that builds up over a range. Engineers, scientists and programmers use it for sensor data, tables and curves. Example: you have the speed of a car at every 10 seconds. You ask the library for the speed at 25 seconds, and for the distance that the car drove in the first minute. The library checks your numbers and gives you an error, not a wrong answer, when they are bad.

## Install

The package `ricemath-interp` (version 0.1.1) is not on Octave Forge, on MATLAB File Exchange or in any other registry. Build it from a checkout. It needs Octave 8.0.0 or newer (the package matches the platform and the ABI of its build). MATLAB users load the checkout paths directly. The build needs Rust, Python 3 and `mkoctfile`; use needs neither Rust nor Python. The import line is `ricemath.interp.<function>(...)`: there is nothing to import. Run `pkg load ricemath-interp` in Octave, or `addpath` the checkout folders.

### Build with Octave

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

`build_pkg(out_dir, mex_file)` stages the sources, generated wrappers, MEX file,
DESCRIPTION, generated INDEX and both licences under `out_dir`, then removes the
staging folder and returns the absolute `ricemath-interp-0.1.1.tar.gz` path.
It rejects checkout output paths, including symlinks. Building uses Python 3 for
`--list`; installation and use need neither Python nor Rust. Installation uses
Octave's local prefix and list unless set with `pkg prefix` and `pkg local_list`.
Remove the package with `pkg uninstall -local ricemath-interp`.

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

Adapt library names for other platforms. The gate has no MATLAB licence; `checkcode` is an owner step (D54).
The builder and `%!test` runner use Octave; MATLAB users load the checkout paths directly.

## Quick start

This program gets a result. It is checked by the tests of this repository.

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

This program shows an error. The call has one output, so MATLAB and Octave throw an error. The `catch` block reads its identifier.

<!-- example -->
```matlab
try
  ricemath.interp.linear_eval([0 1 2 4], [0 2 1 5], -1);
catch e
  fprintf('%s\n', e.identifier);
end
```

```text
ricemath:interp:outside_grid
```

## Functions

Each name links to its section. Call every function as `ricemath.interp.<name>(...)`.

| Call | What it does |
|---|---|
| [`ricemath.interp.check_grid`](#check_grid) | Tells you if a list of knots is good to use. |
| [`ricemath.interp.check_values`](#check_values) | Tells you if a list of values is good to use with a list of knots. |
| [`ricemath.interp.find_interval`](#find_interval) | Tells you which piece of the knot list holds your point. |
| [`ricemath.interp.linear_eval`](#linear_eval) | Gives you the value and the steepness of the line at one point, in one call. |
| [`ricemath.interp.linear_integral`](#linear_integral) | Tells you the area under the line between two points. |
| [`ricemath.interp.cubic_eval`](#cubic_eval) | Gives you the value, the slope and the bend of the curve at one point, in one call. |
| [`ricemath.interp.cubic_integral`](#cubic_integral) | Tells you the area under the curve between two points. |
| [`ricemath.interp.cubic_spline_slopes`](#cubic_spline_slopes) | Makes the slopes of the smoothest curve through your points (a cubic spline: the curve bends without a jump in its slope or its bend). |
| [`ricemath.interp.periodic_spline_slopes`](#periodic_spline_slopes) | Makes the slopes for data that repeat, such as the hour of the day or an angle. |
| [`ricemath.interp.pchip_slopes`](#pchip_slopes) | Makes slopes that never let the curve overshoot your data. |
| [`ricemath.interp.akima_slopes`](#akima_slopes) | Makes slopes that follow local changes of the data and are not pulled by a far point. |
| [`ricemath.interp.makima_slopes`](#makima_slopes) | Makes slopes like Akima, with less overshoot on flat parts. |
| [`ricemath.interp.linear_values_sorted`](#linear_values_sorted) | Gives you the values of a `Linear` curve at many points that are already in order. |
| [`ricemath.interp.cubic_values_sorted`](#cubic_values_sorted) | Gives you the values of a `PiecewiseCubic` curve at many points that are already in order. |
| [`ricemath.interp.bilinear`](#bilinear) | Tells you the height of a surface at one point when you know the heights on a grid. |
| [`ricemath.interp.bicubic_slopes`](#bicubic_slopes) | Makes the slopes that `bicubic` needs. |
| [`ricemath.interp.bicubic`](#bicubic) | Tells you the height of a smooth surface at one point when you know the heights on a grid. |
| [`ricemath.interp.version`](#version) | Gives the version of the core library. |

Not in this language: Linear::new, Linear::value, Linear::derivative, PiecewiseCubic::new, PiecewiseCubic::value, PiecewiseCubic::derivative, PiecewiseCubic::second_derivative

The MATLAB binding has no `Linear` or `PiecewiseCubic` object. It builds the curve again in each call. Use `cubic_eval` with the slopes from a slope function for a smooth curve.


### check_grid

- **In plain words:** Tells you if a list of knots is good to use. Use it when the list comes from a file or a user.

- **Call:** `ok = ricemath.interp.check_grid(x, min_points)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | real vector | any unit (call it U) | The knots to check. | Any numbers. |
| `min_points` | real scalar, whole | none | The least number of knots that you accept. | 0 to 16777216. |

- **Result:** `true` when the grid is good.
- **Errors:** 
  - `ricemath:interp:too_few_points`: The grid has too few knots. Give at least 2 knots (3 for a periodic spline).
  - `ricemath:interp:not_increasing`: The knots do not increase. Sort the knots and remove repeated knots.
  - `ricemath:interp:not_finite`: A number is NaN or infinite. Remove or replace that number.
- **Example:**

<!-- example -->
```matlab
ok = ricemath.interp.check_grid([0 1 2 4], 2);
fprintf('%d\n', ok);
```

```text
1
```

- **Method:** It counts the knots, then looks at each knot once.

### check_values

- **In plain words:** Tells you if a list of values is good to use with a list of knots. Use it before you give the values to a function.

- **Call:** `ok = ricemath.interp.check_values(v)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `v` | real vector | any unit (call it V) | The values to check. | Any order. |

- **Result:** `true` when the values are good.
- **Errors:** 
  - `ricemath:interp:length_mismatch`: Two lists have different lengths. Give lists with the same length.
  - `ricemath:interp:not_finite`: A number is NaN or infinite. Remove or replace that number.
- **Example:**

<!-- example -->
```matlab
ok = ricemath.interp.check_values([0 2 1 5]);
fprintf('%d\n', ok);
```

```text
1
```

- **Method:** It compares the length, then looks at each value once.

### find_interval

- **In plain words:** Tells you which piece of the knot list holds your point. Use it when you write your own code to pick a piece.

- **Call:** `k = ricemath.interp.find_interval(x, t)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | real vector, double or single | any unit (call it U) | The places where you know the value. | At least 2, all finite, strictly increasing. |
| `t` | real array, any shape | any unit (call it U) | Where to calculate. | Any number. A point outside the knots gives an end piece. |

- **Result:** The number of the piece, counted from 0. In MATLAB it has the shape of `t`.
- **Errors:** none for a valid grid. Any bad input gives the generic errors on this page.
- **Example:**

<!-- example -->
```matlab
k = ricemath.interp.find_interval([0 1 2 4], [0.5 1 3 9]);
fprintf('%d ', k); fprintf('\n');
```

```text
0 1 2 2 
```

- **Method:** It does a binary search (it halves the search range again and again).

### linear_eval

- **In plain words:** Gives you the value and the steepness of the line at one point, in one call.

- **Call:** `r = ricemath.interp.linear_eval(x, y, t, extrapolate)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | real vector, double or single | any unit (call it U) | The places where you know the value. | At least 2, all finite, strictly increasing. |
| `y` | real vector, double or single | any unit (call it V) | One value for each knot. | All finite. Same length as `x`. |
| `t` | real array, any shape | any unit (call it U) | Where to calculate. | Finite. Inside the knots when `extrapolate` is 0. |
| `extrapolate` | real scalar, optional | none | 0: a point outside the knots is an error. 1: continue the end piece. | Only 0 or 1. Optional in MATLAB and in the Office add-in; the default is 0. |

- **Result:** A struct with the arrays `value` (unit V) and `derivative` (V per U), with the shape of `t`.
- **Errors:** 
  - `ricemath:interp:outside_grid`: A point is outside the knots and `extrapolate` is 0. Use a point inside the knots, or set `extrapolate` to 1.
  - `ricemath:interp:too_few_points`: The grid has too few knots. Give at least 2 knots (3 for a periodic spline).
  - `ricemath:interp:not_increasing`: The knots do not increase. Sort the knots and remove repeated knots.
  - `ricemath:interp:not_finite`: A number is NaN or infinite. Remove or replace that number.
  - `ricemath:interp:length_mismatch`: Two lists have different lengths. Give lists with the same length.
- **Example:**

<!-- example -->
```matlab
r = ricemath.interp.linear_eval([0 1 2 4], [0 2 1 5], 3);
fprintf('%.12g %.12g\n', r.value, r.derivative);
```

```text
3 2
```

- **Method:** It finds the piece, then uses the line of that piece.

### linear_integral

- **In plain words:** Tells you the area under the line between two points. Use it for a total, such as the distance when you know the speed.

- **Call:** `q = ricemath.interp.linear_integral(x, y, a, b, extrapolate)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | real vector, double or single | any unit (call it U) | The places where you know the value. | At least 2, all finite, strictly increasing. |
| `y` | real vector, double or single | any unit (call it V) | One value for each knot. | All finite. Same length as `x`. |
| `a` | real scalar or array | any unit (call it U) | Start of the range. | Finite. Inside the knots when `extrapolate` is 0. |
| `b` | real scalar or array | any unit (call it U) | End of the range. It may be smaller than `a`. | Finite. Inside the knots when `extrapolate` is 0. |
| `extrapolate` | real scalar, optional | none | 0: a point outside the knots is an error. 1: continue the end piece. | Only 0 or 1. Optional in MATLAB and in the Office add-in; the default is 0. |

- **Result:** The integral (unit V times U).
- **Errors:** 
  - `ricemath:interp:outside_grid`: A point is outside the knots and `extrapolate` is 0. Use a point inside the knots, or set `extrapolate` to 1.
  - `ricemath:interp:too_few_points`: The grid has too few knots. Give at least 2 knots (3 for a periodic spline).
  - `ricemath:interp:not_increasing`: The knots do not increase. Sort the knots and remove repeated knots.
  - `ricemath:interp:not_finite`: A number is NaN or infinite. Remove or replace that number.
  - `ricemath:interp:length_mismatch`: Two lists have different lengths. Give lists with the same length.
- **Example:**

<!-- example -->
```matlab
q = ricemath.interp.linear_integral([0 1 2 4], [0 2 1 5], 0, 4);
fprintf('%.12g\n', q);
```

```text
8.5
```

- **Method:** It adds the exact area of each piece (a trapezoid) between the two points.

<a id="cubic_eval"></a>

### PiecewiseCubic::eval

MATLAB name: `ricemath.interp.cubic_eval`

- **In plain words:** Gives you the value, the slope and the bend of the curve at one point, in one call.

- **Call:** `r = ricemath.interp.cubic_eval(x, y, d, t, extrapolate)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | real vector, double or single | any unit (call it U) | The places where you know the value. | At least 2, all finite, strictly increasing. |
| `y` | real vector, double or single | any unit (call it V) | One value for each knot. | All finite. Same length as `x`. |
| `d` | real vector, double or single | V per U | The slope at each knot. Use a slope function to make it. | All finite. Same length as `x`. |
| `t` | real array, any shape | any unit (call it U) | Where to calculate. | Finite. Inside the knots when `extrapolate` is 0. |
| `extrapolate` | real scalar, optional | none | 0: a point outside the knots is an error. 1: continue the end piece. | Only 0 or 1. Optional in MATLAB and in the Office add-in; the default is 0. |

- **Result:** A struct with the arrays `value`, `first_derivative` and `second_derivative`, with the shape of `t`.
- **Errors:** 
  - `ricemath:interp:outside_grid`: A point is outside the knots and `extrapolate` is 0. Use a point inside the knots, or set `extrapolate` to 1.
  - `ricemath:interp:too_few_points`: The grid has too few knots. Give at least 2 knots (3 for a periodic spline).
  - `ricemath:interp:not_increasing`: The knots do not increase. Sort the knots and remove repeated knots.
  - `ricemath:interp:not_finite`: A number is NaN or infinite. Remove or replace that number.
  - `ricemath:interp:length_mismatch`: Two lists have different lengths. Give lists with the same length.
- **Example:**

<!-- example -->
```matlab
x = [0 1 2 4]; y = [0 2 1 5];
d = ricemath.interp.cubic_spline_slopes(x, y, 0, 0, 0);
r = ricemath.interp.cubic_eval(x, y, d, 3);
fprintf('%.12g %.12g %.12g\n', r.value, r.first_derivative, r.second_derivative);
```

```text
0.75 1.375 4.5
```

- **Method:** It finds the piece and evaluates its cubic and the derivatives of the cubic.

<a id="cubic_integral"></a>

### PiecewiseCubic::integral

MATLAB name: `ricemath.interp.cubic_integral`

- **In plain words:** Tells you the area under the curve between two points.

- **Call:** `q = ricemath.interp.cubic_integral(x, y, d, a, b, extrapolate)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | real vector, double or single | any unit (call it U) | The places where you know the value. | At least 2, all finite, strictly increasing. |
| `y` | real vector, double or single | any unit (call it V) | One value for each knot. | All finite. Same length as `x`. |
| `d` | real vector, double or single | V per U | The slope at each knot. Use a slope function to make it. | All finite. Same length as `x`. |
| `a` | real scalar or array | any unit (call it U) | Start of the range. | Finite. Inside the knots when `extrapolate` is 0. |
| `b` | real scalar or array | any unit (call it U) | End of the range. It may be smaller than `a`. | Finite. Inside the knots when `extrapolate` is 0. |
| `extrapolate` | real scalar, optional | none | 0: a point outside the knots is an error. 1: continue the end piece. | Only 0 or 1. Optional in MATLAB and in the Office add-in; the default is 0. |

- **Result:** The integral (unit V times U).
- **Errors:** 
  - `ricemath:interp:outside_grid`: A point is outside the knots and `extrapolate` is 0. Use a point inside the knots, or set `extrapolate` to 1.
  - `ricemath:interp:too_few_points`: The grid has too few knots. Give at least 2 knots (3 for a periodic spline).
  - `ricemath:interp:not_increasing`: The knots do not increase. Sort the knots and remove repeated knots.
  - `ricemath:interp:not_finite`: A number is NaN or infinite. Remove or replace that number.
  - `ricemath:interp:length_mismatch`: Two lists have different lengths. Give lists with the same length.
- **Example:**

<!-- example -->
```matlab
x = [0 1 2 4]; y = [0 2 1 5];
d = ricemath.interp.cubic_spline_slopes(x, y, 0, 0, 0);
q = ricemath.interp.cubic_integral(x, y, d, 0, 4);
fprintf('%.12g\n', q);
```

```text
6
```

- **Method:** It adds the exact integral of the cubic of each piece between the two points.

### cubic_spline_slopes

- **In plain words:** Makes the slopes of the smoothest curve through your points (a cubic spline: the curve bends without a jump in its slope or its bend). Use it for smooth data without noise.

- **Call:** `d = ricemath.interp.cubic_spline_slopes(x, y, kind, left, right)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | real vector, double or single | any unit (call it U) | The places where you know the value. | At least 2, all finite, strictly increasing. |
| `y` | real vector, double or single | any unit (call it V) | One value for each knot. | All finite. Same length as `x`. |
| `kind` | real scalar, whole | none | How the curve ends: 0 not-a-knot, 1 natural, 2 clamped (`left` and `right` are slopes), 3 second derivatives given. | 0, 1, 2 or 3. |
| `left` | real scalar | V per U (kind 2) or V per U squared (kind 3) | Value at the left end. | Finite. Use 0 when kind is 0 or 1. |
| `right` | real scalar | same as `left` | Value at the right end. | Finite. Use 0 when kind is 0 or 1. |

- **Result:** One slope for each knot (unit V per U), as a column in MATLAB and in a column of cells in Excel.
- **Errors:** 
  - `ricemath:interp:too_few_points`: The grid has too few knots. Give at least 2 knots (3 for a periodic spline).
  - `ricemath:interp:not_increasing`: The knots do not increase. Sort the knots and remove repeated knots.
  - `ricemath:interp:not_finite`: A number is NaN or infinite. Remove or replace that number.
  - `ricemath:interp:length_mismatch`: Two lists have different lengths. Give lists with the same length.
  - `ricemath:interp:invalid_input`: An input has a bad value (for example a bad selector number). Use a value that the Inputs table allows.
  - `ricemath:interp:out_of_range`: A result is too large for the number type. Use smaller values or double precision.
- **Example:**

<!-- example -->
```matlab
d = ricemath.interp.cubic_spline_slopes([0 1 2 4], [0 2 1 5], 0, 0, 0);
fprintf('%.12g ', d); fprintf('\n');
```

```text
4.75 -0.125 -1.25 7.75 
```

- **Method:** It solves a tridiagonal system of equations for the slopes (the Thomas method).

### periodic_spline_slopes

- **In plain words:** Makes the slopes for data that repeat, such as the hour of the day or an angle. The curve joins smoothly where the data wrap around.

- **Call:** `d = ricemath.interp.periodic_spline_slopes(x, y)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | real vector, double or single | any unit (call it U) | The places where you know the value. | At least 3, finite, strictly increasing. |
| `y` | real vector, double or single | any unit (call it V) | One value for each knot. | Finite. The first and the last value must be equal. |

- **Result:** One slope for each knot (unit V per U), as a column.
- **Errors:** 
  - `ricemath:interp:too_few_points`: The grid has too few knots. Give at least 2 knots (3 for a periodic spline).
  - `ricemath:interp:not_increasing`: The knots do not increase. Sort the knots and remove repeated knots.
  - `ricemath:interp:not_finite`: A number is NaN or infinite. Remove or replace that number.
  - `ricemath:interp:length_mismatch`: Two lists have different lengths. Give lists with the same length.
  - `ricemath:interp:invalid_input`: An input has a bad value (for example a bad selector number). Use a value that the Inputs table allows.
- **Example:**

<!-- example -->
```matlab
d = ricemath.interp.periodic_spline_slopes([0 1 2 3], [0 1 0 0]);
fprintf('%.12g ', d); fprintf('\n');
```

```text
1 2.77555756156e-17 -1 1 
```

- **Method:** It solves a cyclic tridiagonal system of equations for the slopes.

### pchip_slopes

- **In plain words:** Makes slopes that never let the curve overshoot your data. Use it when the data only go up or only go down, such as a running total.

- **Call:** `d = ricemath.interp.pchip_slopes(x, y)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | real vector, double or single | any unit (call it U) | The places where you know the value. | At least 2, all finite, strictly increasing. |
| `y` | real vector, double or single | any unit (call it V) | One value for each knot. | All finite. Same length as `x`. |

- **Result:** One slope for each knot (unit V per U), as a column.
- **Errors:** 
  - `ricemath:interp:too_few_points`: The grid has too few knots. Give at least 2 knots (3 for a periodic spline).
  - `ricemath:interp:not_increasing`: The knots do not increase. Sort the knots and remove repeated knots.
  - `ricemath:interp:not_finite`: A number is NaN or infinite. Remove or replace that number.
  - `ricemath:interp:length_mismatch`: Two lists have different lengths. Give lists with the same length.
- **Example:**

<!-- example -->
```matlab
d = ricemath.interp.pchip_slopes([0 1 2 4], [0 2 1 5]);
fprintf('%.12g ', d); fprintf('\n');
```

```text
3.5 0 0 4 
```

- **Method:** It uses a weighted mean of the neighbour secants (the lines between points), and it sets a slope to 0 where the data change direction.

### akima_slopes

- **In plain words:** Makes slopes that follow local changes of the data and are not pulled by a far point. Use it for data with a bump.

- **Call:** `d = ricemath.interp.akima_slopes(x, y)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | real vector, double or single | any unit (call it U) | The places where you know the value. | At least 2, all finite, strictly increasing. |
| `y` | real vector, double or single | any unit (call it V) | One value for each knot. | All finite. Same length as `x`. |

- **Result:** One slope for each knot (unit V per U), as a column.
- **Errors:** 
  - `ricemath:interp:too_few_points`: The grid has too few knots. Give at least 2 knots (3 for a periodic spline).
  - `ricemath:interp:not_increasing`: The knots do not increase. Sort the knots and remove repeated knots.
  - `ricemath:interp:not_finite`: A number is NaN or infinite. Remove or replace that number.
  - `ricemath:interp:length_mismatch`: Two lists have different lengths. Give lists with the same length.
- **Example:**

<!-- example -->
```matlab
d = ricemath.interp.akima_slopes([0 1 2 4], [0 2 1 5]);
fprintf('%.12g ', d); fprintf('\n');
```

```text
3.5 0.5 0.5 3.5 
```

- **Method:** It uses the Akima (1970) weighted mean of the nearby secants.

### makima_slopes

- **In plain words:** Makes slopes like Akima, with less overshoot on flat parts. Use it for data with flat parts and bumps.

- **Call:** `d = ricemath.interp.makima_slopes(x, y)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | real vector, double or single | any unit (call it U) | The places where you know the value. | At least 2, all finite, strictly increasing. |
| `y` | real vector, double or single | any unit (call it V) | One value for each knot. | All finite. Same length as `x`. |

- **Result:** One slope for each knot (unit V per U), as a column.
- **Errors:** 
  - `ricemath:interp:too_few_points`: The grid has too few knots. Give at least 2 knots (3 for a periodic spline).
  - `ricemath:interp:not_increasing`: The knots do not increase. Sort the knots and remove repeated knots.
  - `ricemath:interp:not_finite`: A number is NaN or infinite. Remove or replace that number.
  - `ricemath:interp:length_mismatch`: Two lists have different lengths. Give lists with the same length.
- **Example:**

<!-- example -->
```matlab
d = ricemath.interp.makima_slopes([0 1 2 4], [0 2 1 5]);
fprintf('%.12g ', d); fprintf('\n');
```

```text
2.80769230769 0.05 0.05 2.80769230769 
```

- **Method:** It uses the modified Akima weights.

### linear_values_sorted

- **In plain words:** Gives you the values of a `Linear` curve at many points that are already in order.

- **Call:** `v = ricemath.interp.linear_values_sorted(x, y, t, extrapolate)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | real vector, double or single | any unit (call it U) | The places where you know the value. | At least 2, all finite, strictly increasing. |
| `y` | real vector, double or single | any unit (call it V) | One value for each knot. | All finite. Same length as `x`. |
| `t` | real vector, in order | any unit (call it U) | Where to calculate. | Finite, in order from small to large (repeats are allowed). Inside the knots when `extrapolate` is 0. |
| `extrapolate` | real scalar, optional | none | 0: a point outside the knots is an error. 1: continue the end piece. | Only 0 or 1. Optional in MATLAB and in the Office add-in; the default is 0. |

- **Result:** One value for each point (unit V), as a column.
- **Errors:** 
  - `ricemath:interp:outside_grid`: A point is outside the knots and `extrapolate` is 0. Use a point inside the knots, or set `extrapolate` to 1.
  - `ricemath:interp:invalid_input`: An input has a bad value (for example a bad selector number). Use a value that the Inputs table allows.
  - `ricemath:interp:too_few_points`: The grid has too few knots. Give at least 2 knots (3 for a periodic spline).
  - `ricemath:interp:not_increasing`: The knots do not increase. Sort the knots and remove repeated knots.
  - `ricemath:interp:not_finite`: A number is NaN or infinite. Remove or replace that number.
  - `ricemath:interp:length_mismatch`: Two lists have different lengths. Give lists with the same length.
- **Example:**

<!-- example -->
```matlab
v = ricemath.interp.linear_values_sorted([0 1 2 4], [0 2 1 5], [1 3 4]);
fprintf('%.12g ', v); fprintf('\n');
```

```text
2 3 5 
```

- **Method:** It walks forward along the knots once, so it needs time in proportion to the knots plus the points.

### cubic_values_sorted

- **In plain words:** Gives you the values of a `PiecewiseCubic` curve at many points that are already in order.

- **Call:** `v = ricemath.interp.cubic_values_sorted(x, y, d, t, extrapolate)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | real vector, double or single | any unit (call it U) | The places where you know the value. | At least 2, all finite, strictly increasing. |
| `y` | real vector, double or single | any unit (call it V) | One value for each knot. | All finite. Same length as `x`. |
| `d` | real vector, double or single | V per U | The slope at each knot. Use a slope function to make it. | All finite. Same length as `x`. |
| `t` | real vector, in order | any unit (call it U) | Where to calculate. | Finite, in order from small to large (repeats are allowed). Inside the knots when `extrapolate` is 0. |
| `extrapolate` | real scalar, optional | none | 0: a point outside the knots is an error. 1: continue the end piece. | Only 0 or 1. Optional in MATLAB and in the Office add-in; the default is 0. |

- **Result:** One value for each point (unit V), as a column.
- **Errors:** 
  - `ricemath:interp:outside_grid`: A point is outside the knots and `extrapolate` is 0. Use a point inside the knots, or set `extrapolate` to 1.
  - `ricemath:interp:invalid_input`: An input has a bad value (for example a bad selector number). Use a value that the Inputs table allows.
  - `ricemath:interp:too_few_points`: The grid has too few knots. Give at least 2 knots (3 for a periodic spline).
  - `ricemath:interp:not_increasing`: The knots do not increase. Sort the knots and remove repeated knots.
  - `ricemath:interp:not_finite`: A number is NaN or infinite. Remove or replace that number.
  - `ricemath:interp:length_mismatch`: Two lists have different lengths. Give lists with the same length.
- **Example:**

<!-- example -->
```matlab
x = [0 1 2 4]; y = [0 2 1 5];
d = ricemath.interp.cubic_spline_slopes(x, y, 0, 0, 0);
v = ricemath.interp.cubic_values_sorted(x, y, d, [1 3 4]);
fprintf('%.12g ', v); fprintf('\n');
```

```text
2 0.75 5 
```

- **Method:** It walks forward along the knots once, so it needs time in proportion to the knots plus the points.

### bilinear

- **In plain words:** Tells you the height of a surface at one point when you know the heights on a grid. It is simple and fast, and the surface has creases.

- **Call:** `r = ricemath.interp.bilinear(x, y, z, px, py, extrapolate)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | real vector, double or single | any unit (X) | Grid lines along the first direction. | At least 2, finite, strictly increasing. |
| `y` | real vector, double or single | any unit (Y) | Grid lines along the second direction. | At least 2, finite, strictly increasing. |
| `z` | real matrix, `numel(x)` by `numel(y)` | any unit (Z) | `z(i,j)` is the value at `(x(i), y(j))`. | All finite. |
| `px` | real scalar or array | X | First coordinate of the point. | Finite. Inside the first axis when `extrapolate` is 0. |
| `py` | real scalar or array | Y | Second coordinate of the point. | Finite. Inside the second axis when `extrapolate` is 0. |
| `extrapolate` | real scalar, optional | none | 0: a point outside the knots is an error. 1: continue the end piece. | Only 0 or 1. Optional in MATLAB and in the Office add-in; the default is 0. |

- **Result:** A struct with the arrays `value`, `dz_dx` and `dz_dy`.
- **Errors:** 
  - `ricemath:interp:outside_grid`: A point is outside the knots and `extrapolate` is 0. Use a point inside the knots, or set `extrapolate` to 1.
  - `ricemath:interp:too_few_points`: The grid has too few knots. Give at least 2 knots (3 for a periodic spline).
  - `ricemath:interp:not_increasing`: The knots do not increase. Sort the knots and remove repeated knots.
  - `ricemath:interp:not_finite`: A number is NaN or infinite. Remove or replace that number.
  - `ricemath:interp:length_mismatch`: Two lists have different lengths. Give lists with the same length.
- **Example:**

<!-- example -->
```matlab
r = ricemath.interp.bilinear([0 2], [0 3], [0 9; -2 7], 0.5, 1.5);
fprintf('%.12g %.12g %.12g\n', r.value, r.dz_dx, r.dz_dy);
```

```text
4 -1 3
```

- **Method:** It does linear interpolation in one direction, then in the other.

### bicubic_slopes

- **In plain words:** Makes the slopes that `bicubic` needs. Call it once for each grid.

- **Call:** `s = ricemath.interp.bicubic_slopes(x, y, z)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | real vector, double or single | any unit (X) | Grid lines along the first direction. | At least 2, finite, strictly increasing. |
| `y` | real vector, double or single | any unit (Y) | Grid lines along the second direction. | At least 2, finite, strictly increasing. |
| `z` | real matrix, `numel(x)` by `numel(y)` | any unit (Z) | `z(i,j)` is the value at `(x(i), y(j))`. | All finite. |

- **Result:** A column of `3*nx*ny` numbers: all `zx` (Z per X), then all `zy` (Z per Y), then all `zxy` (Z per X and Y). Pass it unchanged to `bicubic`.
- **Errors:** 
  - `ricemath:interp:too_few_points`: The grid has too few knots. Give at least 2 knots (3 for a periodic spline).
  - `ricemath:interp:not_increasing`: The knots do not increase. Sort the knots and remove repeated knots.
  - `ricemath:interp:not_finite`: A number is NaN or infinite. Remove or replace that number.
  - `ricemath:interp:length_mismatch`: Two lists have different lengths. Give lists with the same length.
- **Example:**

<!-- example -->
```matlab
s = ricemath.interp.bicubic_slopes([0 1 2], [0 1 2], [0 1 4; 1 2 5; 4 5 8]);
fprintf('%.12g ', s); fprintf('\n');
```

```text
0 0 0 2 2 2 4 4 4 0 2 4 0 2 4 0 2 4 0 0 0 0 0 0 0 0 0 
```

- **Method:** It fits a not-a-knot cubic spline along each row and each column.

### bicubic

- **In plain words:** Tells you the height of a smooth surface at one point when you know the heights on a grid. Use it when a surface with creases is not good enough.

- **Call:** `r = ricemath.interp.bicubic(x, y, z, slopes, px, py, extrapolate)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | real vector, double or single | any unit (X) | Grid lines along the first direction. | At least 2, finite, strictly increasing. |
| `y` | real vector, double or single | any unit (Y) | Grid lines along the second direction. | At least 2, finite, strictly increasing. |
| `z` | real matrix, `numel(x)` by `numel(y)` | any unit (Z) | `z(i,j)` is the value at `(x(i), y(j))`. | All finite. |
| `slopes` | real vector, as returned by `bicubic_slopes` | Z/X, Z/Y, Z/(X*Y) | The output of `bicubic_slopes` for the same grid. | `3*nx*ny` finite numbers. |
| `px` | real scalar or array | X | First coordinate of the point. | Finite. Inside the first axis when `extrapolate` is 0. |
| `py` | real scalar or array | Y | Second coordinate of the point. | Finite. Inside the second axis when `extrapolate` is 0. |
| `extrapolate` | real scalar, optional | none | 0: a point outside the knots is an error. 1: continue the end piece. | Only 0 or 1. Optional in MATLAB and in the Office add-in; the default is 0. |

- **Result:** A struct with the arrays `value`, `dz_dx` and `dz_dy`.
- **Errors:** 
  - `ricemath:interp:outside_grid`: A point is outside the knots and `extrapolate` is 0. Use a point inside the knots, or set `extrapolate` to 1.
  - `ricemath:interp:too_few_points`: The grid has too few knots. Give at least 2 knots (3 for a periodic spline).
  - `ricemath:interp:not_increasing`: The knots do not increase. Sort the knots and remove repeated knots.
  - `ricemath:interp:not_finite`: A number is NaN or infinite. Remove or replace that number.
  - `ricemath:interp:length_mismatch`: Two lists have different lengths. Give lists with the same length.
- **Example:**

<!-- example -->
```matlab
x = [0 1 2]; y = [0 1 2]; z = [0 1 4; 1 2 5; 4 5 8];
s = ricemath.interp.bicubic_slopes(x, y, z);
r = ricemath.interp.bicubic(x, y, z, s, 0.5, 1.5);
fprintf('%.12g %.12g %.12g\n', r.value, r.dz_dx, r.dz_dy);
```

```text
2.5 1 3
```

- **Method:** It evaluates a cubic patch (a small surface piece) built from the values and the slopes at the four corners of the cell.

### version

- **In plain words:** Gives the version of the core library that the binding uses.
- **Call:** `v = ricemath.interp.version()`
- **Inputs:** none.
- **Result:** text, the version of the core library.
- **Errors:** none.
- **Example:**

<!-- example -->
```matlab
fprintf('%s\n', ricemath.interp.version());
```

```text
0.1.1
```

- **Method:** It calls `rm_interp_version` of the C library.


## Errors

Every error identifier starts with `ricemath:interp:`. The last part tells the cause:

- `too_few_points`: The grid has too few knots.
- `not_increasing`: The knots do not increase.
- `not_finite`: A number is NaN or infinite.
- `length_mismatch`: Two lists have different lengths.
- `invalid_input`: An input has a bad value (for example a bad selector number).
- `outside_grid`: A point is outside the knots and `extrapolate` is 0.
- `out_of_range`: A result is too large for the number type.
- `buffer_too_short`, `null_pointer`, `panic`, `unknown_error`: an internal fault. Report it on the issues page.

Catch an error with `try` and `catch`, and read `e.identifier` (see the second program in Quick start).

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

## Number types

Inputs must be real, full arrays of floating-point or logical type. Integer, complex, sparse and text inputs raise an error. If any argument is `single`, the call uses single precision and the numeric results are `single`. Otherwise the call uses double precision. The function names are the same for both. Every function section below applies to both types.

`x`, `y`, `d` and `slopes` are vectors. Grid `z` is a `numel(x)`-by-`numel(y)`
matrix with `z(i,j)` at `(x(i),y(j))`. Wrappers transpose
`z` for the C row-major layout. Bicubic slopes remain in the opaque column layout
returned by `bicubic_slopes`; pass them back unchanged. Grids must be finite and
strictly increasing, with at least two points (three for periodic splines).
Periodic endpoint values must match exactly; queries do not wrap.

Spline `kind`: 0 = not-a-knot, 1 = natural, 2 = clamped first derivatives,
3 = specified second derivatives. Always supply scalar `left` and `right`
(use zero for the unused values of kinds 0 and 1).
Optional `extrapolate` defaults to 0 (error outside); 1 evaluates the end piece.
Scalar queries broadcast against matching arrays: `t` sets evaluation shape;
`a,b` or `px,py` use the first nonscalar argument's shape. Scalar structs hold
arrays. Sorted queries must be nondecreasing vectors; batch and slopes are columns.

### Differences between MATLAB and Octave

- The package is built and installed with `pkg` and `build_pkg` in Octave. MATLAB loads the checkout folders with `addpath`.
- The MEX file is built with `mkoctfile --mex` in Octave and with `mex -R2017b` in MATLAB.
- The tests and the package builder run in Octave. The gate has no MATLAB licence, so the MATLAB build is an owner step.


## Accuracy

The tests compared each result of the library with an answer that was worked out in a separate way (exact fractions, and a second calculation with 60 digits). The [validation report](https://github.com/ricemath/ricemath-interp/blob/main/docs/validation-report.json) lists 5872 checked rows for the double type (`f64`) and the single type (`f32`). For each row the test divides the error by the error that is allowed for that row. A value of 1 or less passes. The largest value was 0.1254 for double and 0.1215 for single, so every row passed with a wide margin. This binding returns the same bits as the Rust library for the same inputs.

## Release notes

- **Unreleased:** this page now documents every function with its call, inputs, result, errors and a checked example.
- **0.1.1 (2026-12-08):** the library is a fix release of 0.1.0; the functions are the same. The package archive is `ricemath-interp-0.1.1.tar.gz`.
- **0.1.0:** first release of the library. The MATLAB and Octave binding is only in this repository, in no package registry: build it from a checkout.

The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-interp/blob/main/CHANGELOG.md).

## Help

Report a fault or ask a question on the [issues page](https://github.com/ricemath/ricemath-interp/issues).

## Technical notes

### How the gateway is made

One MEX gateway calls the Rust core through the [C library](https://github.com/ricemath/ricemath-interp/blob/main/docs/c-api.md). Each numerical C export has the displayed double name and an `_f32` name for single. `version` calls `rm_interp_version` only. The gateway manages lengths, work buffers, descriptors and C error details; callers do not supply pointers.

### C exports

| C export (double; also `_f32`) | MATLAB call and arguments | Result fields or value |
|---|---|---|
| `rm_interp_check_grid` | `ricemath.interp.check_grid(x, min_points)` | logical `true` on success |
| `rm_interp_check_values` | `ricemath.interp.check_values(v)` | logical `true` on success |
| `rm_interp_find_interval` | `ricemath.interp.find_interval(x, t)` | zero-based interval index, array shaped like `t` |
| `rm_interp_cubic_spline_slopes` | `ricemath.interp.cubic_spline_slopes(x, y, kind, left, right)` | column of knot slopes |
| `rm_interp_periodic_spline_slopes` | `ricemath.interp.periodic_spline_slopes(x, y)` | column of knot slopes |
| `rm_interp_pchip_slopes` | `ricemath.interp.pchip_slopes(x, y)` | column of knot slopes |
| `rm_interp_akima_slopes` | `ricemath.interp.akima_slopes(x, y)` | column of knot slopes |
| `rm_interp_makima_slopes` | `ricemath.interp.makima_slopes(x, y)` | column of knot slopes |
| `rm_interp_linear_eval` | `ricemath.interp.linear_eval(x, y, t, extrapolate)` | struct with `value`, `derivative` arrays |
| `rm_interp_cubic_eval` | `ricemath.interp.cubic_eval(x, y, d, t, extrapolate)` | struct with `value`, `first_derivative`, `second_derivative` arrays |
| `rm_interp_linear_integral` | `ricemath.interp.linear_integral(x, y, a, b, extrapolate)` | integral array |
| `rm_interp_cubic_integral` | `ricemath.interp.cubic_integral(x, y, d, a, b, extrapolate)` | integral array |
| `rm_interp_linear_values_sorted` | `ricemath.interp.linear_values_sorted(x, y, t, extrapolate)` | column of values |
| `rm_interp_cubic_values_sorted` | `ricemath.interp.cubic_values_sorted(x, y, d, t, extrapolate)` | column of values |
| `rm_interp_bilinear` | `ricemath.interp.bilinear(x, y, z, px, py, extrapolate)` | struct with `value`, `dz_dx`, `dz_dy` arrays |
| `rm_interp_bicubic_slopes` | `ricemath.interp.bicubic_slopes(x, y, z)` | column of row-major `zx`, `zy`, `zxy` blocks |
| `rm_interp_bicubic` | `ricemath.interp.bicubic(x, y, z, slopes, px, py, extrapolate)` | struct with `value`, `dz_dx`, `dz_dy` arrays |
| `rm_interp_version` | `ricemath.interp.version()` | core version string |

C status and kind helpers appear through error structs; `ricemath_interp_call` is the internal helper, `ricemath_interp_mex` the gateway.

### Bits

Double results keep Rust f64 bits; single inputs round to f32 and return Rust f32 bits.
Fixture replay checks precisions, codes, detail fields, messages and bits against the native trace.

### Lint and tests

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
