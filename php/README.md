# interp, for PHP

**Languages:** [Rust](https://github.com/ricemath/ricemath-interp/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-interp/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-interp/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-interp/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-interp/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-interp/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-interp/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-interp/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-interp/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-interp/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-interp/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-interp/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-interp/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-interp/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-interp/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-interp/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-interp/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-interp/blob/main/vb/README.md)

You know a value at a few places. You want the value between those places. This package gives you that value. It also gives the slope and the area under the curve. The package name is `ricemath/interp`. It calls the C library `ricemath-interp-capi` through the FFI extension of PHP 8.2 or newer.

## Install

Copy the `php/` folder into your project. Build the C library from the root of the repository:

```text
cargo build --release --offline --locked -p ricemath-interp-capi
```

Point Composer at that folder with a path repository. Put this text in the Composer file of your project:

```json
{
  "repositories": [
    { "type": "path", "url": "php" }
  ],
  "require": {
    "ricemath/interp": "*"
  }
}
```

Run Composer so that it installs from that folder. This package is not listed on a public package index.

Set `RICEMATH_INTERP_LIB` to the built library file. On Linux that file is `target/release/libricemath_interp_capi.so`.

The loader tries these places, in order:

1. The file named by `RICEMATH_INTERP_LIB`.
2. A file in `php/lib/`. The names are `libricemath_interp_capi.so`, `libricemath_interp_capi.dylib` and `ricemath_interp_capi.dll`.
3. The system search for those same names.

When no place works, the exception lists every place that the loader tried.

A command-line program must enable FFI. Start it with `php -d ffi.enable=1`.

A web server must preload the library. Set `ffi.enable=preload`. Set `opcache.preload` to a small PHP file that calls `RiceMath\Interp\Library::open()`. PHP runs that file before it serves requests. Each request then uses the open library.

## Example

The program below is `php/examples/example.php`. It builds slopes, reads a value and an area, and shows an error for a point outside the knots.

```php
<?php

declare(strict_types=1);

require_once __DIR__ . '/../src/Interp.php';

use RiceMath\Interp\ErrorKind;
use RiceMath\Interp\Extrapolate;
use RiceMath\Interp\Interp;
use RiceMath\Interp\InterpException;

$x = [0.0, 1.0, 2.0, 3.0];
$y = [0.0, 1.0, 4.0, 9.0];
$d = Interp::pchipSlopes($x, $y);
$e = Interp::cubicEval($x, $y, $d, Extrapolate::Error, 1.5);
echo 'value at 1.5: ' . number_format($e->value, 4, '.', '') . "\n";
$area = Interp::cubicIntegral($x, $y, $d, Extrapolate::Error, 0.0, 3.0);
echo 'area from 0 to 3: ' . number_format($area, 4, '.', '') . "\n";
try {
    Interp::cubicEval($x, $y, $d, Extrapolate::Error, 5.0);
} catch (InterpException $ex) {
    echo 'kind: ' . $ex->kind->name . "\n";
    $flag = $ex->kind === ErrorKind::OUTSIDE_GRID ? 'true' : 'false';
    echo 'is outside grid: ' . $flag . "\n";
}
```

<!-- expected output of php/examples/example.php -->
```text
value at 1.5: 2.2188
area from 0 to 3: 9.0000
kind: OUTSIDE_GRID
is outside grid: true
```

## How to read an error

A call that the library rejects throws `InterpException`. Read these fields:

- `kind` is an `ErrorKind` value. The names are `TOO_FEW_POINTS`, `NOT_INCREASING`, `NOT_FINITE`, `LENGTH_MISMATCH`, `BUFFER_TOO_SHORT`, `INVALID_INPUT`, `OUTSIDE_GRID`, `OUT_OF_RANGE`, `NULL_POINTER`, `PANIC` and `UNKNOWN_ERROR`.
- `field` is the name of the bad input, or an empty text.
- `reason` is a short sentence.
- `position` is the place of the argument in the C call, or -1 when the check ran in PHP.
- `set` says which detail numbers the library stored.
- `expected`, `found` and `index` are whole numbers from the C error detail.
- `expectedValue` and `foundValue` are numbers from the C error detail.

Catch the exception, read `kind`, and continue. The program does not stop.

## A result with a standard deviation

Some calls return `Uncertain`. The fields are `value`, `standardDeviation` and `note`.

`standardDeviation` is the standard deviation of `value`. `note` is one of these sentences:

- `This result has no slope-rule note.`
- `The slope rule does not switch.`
- `The slope rule switches.`

Read `note` to see whether a slope rule changes at that place. A call with no slope-rule flag uses the first sentence.

## Functions

Each C function has a static method of the class `Interp`. A float method uses the same name plus `F32`. An uncertain method keeps the C name in camel case, for example `linearU` and `linearUXq`. A method does not keep state. You may call the methods on several requests at the same time. Each call frees its memory before it returns.

<!-- gen:plain -->
### check_grid

**In plain words:** Tells you if a list of knots is good to use. Use it when the list comes from a file or a user.

### check_values

**In plain words:** Tells you if a list of values is good to use with a list of knots. Use it before you give the values to a function.

### find_interval

**In plain words:** Tells you which piece of the knot list holds your point. Use it when you write your own code to pick a piece.

### Linear::new

**In plain words:** Builds a broken line through your points. Do this once, then ask the line for values as often as you like.

### Linear::eval

**In plain words:** Gives you the value and the steepness of the line at one point, in one call.

### Linear::value

**In plain words:** Tells you the height of the line at one point.

### Linear::derivative

**In plain words:** Tells you how steep the line is at one point (the slope).

### Linear::integral

**In plain words:** Tells you the area under the line between two points. Use it for a total, such as the distance when you know the speed.

### PiecewiseCubic::new

**In plain words:** Builds a smooth curve through your points with the slopes that you give. Do this once, then ask the curve for values.

### PiecewiseCubic::eval

**In plain words:** Gives you the value, the slope and the bend of the curve at one point, in one call.

### PiecewiseCubic::value

**In plain words:** Tells you the height of the curve at one point.

### PiecewiseCubic::derivative

**In plain words:** Tells you how steep the curve is at one point.

### PiecewiseCubic::second_derivative

**In plain words:** Tells you how fast the steepness changes at one point. A large number means a sharp bend.

### PiecewiseCubic::integral

**In plain words:** Tells you the area under the curve between two points.

### cubic_spline_slopes

**In plain words:** Makes the slopes of the smoothest curve through your points (a cubic spline: the curve bends without a jump in its slope or its bend). Use it for smooth data without noise.

### periodic_spline_slopes

**In plain words:** Makes the slopes for data that repeat, such as the hour of the day or an angle. The curve joins smoothly where the data wrap around.

### pchip_slopes

**In plain words:** Makes slopes that never let the curve overshoot your data. Use it when the data only go up or only go down, such as a running total.

### akima_slopes

**In plain words:** Makes slopes that follow local changes of the data and are not pulled by a far point. Use it for data with a bump.

### makima_slopes

**In plain words:** Makes slopes like Akima, with less overshoot on flat parts. Use it for data with flat parts and bumps.

### linear_values_sorted

**In plain words:** Gives you the values of a `Linear` curve at many points that are already in order.

### cubic_values_sorted

**In plain words:** Gives you the values of a `PiecewiseCubic` curve at many points that are already in order.

### bilinear

**In plain words:** Tells you the height of a surface at one point when you know the heights on a grid. It is simple and fast, and the surface has creases.

### bicubic_slopes

**In plain words:** Makes the slopes that `bicubic` needs. Call it once for each grid.

### bicubic

**In plain words:** Tells you the height of a smooth surface at one point when you know the heights on a grid. Use it when a surface with creases is not good enough.

<!-- /gen:plain -->

## Function table

Each function has one row. The float form and the uncertain forms share that row. The first cell lists every C name. Inputs show the units from the function catalogue. The result shows the unit of the value you get back.

<!-- gen:table -->
| Function | Inputs | Result |
| --- | --- | --- |
| `rm_interp_cubic_spline_slopes`, `rm_interp_cubic_spline_slopes_f32` | - `x`: the knots, at least 2, finite, increasing; any unit. - `y`: the known values, one for each knot, all finite; any unit. - `end`: how the curve ends: `NotAKnot`, `Natural`, `Clamped` or `SecondDerivative`. - `work`: a buffer for temporary numbers, at least as long as `x`. - `d`: the slopes, one for each knot (an output buffer that the function fills); the slope unit is the unit of `y` divided by the unit of `x`. | Nothing (`Ok`); the slopes are in `d`. |
| `rm_interp_periodic_spline_slopes`, `rm_interp_periodic_spline_slopes_f32` | - `x`: the knots, at least 3, finite, increasing; any unit. The period is the last knot minus the first. - `y`: the known values, one for each knot; the first and the last value must be equal. - `work`: a buffer, at least twice as long as `x`. - `d`: the slopes, one for each knot (an output buffer that the function fills); the slope unit is the unit of `y` divided by the unit of `x`. | Nothing (`Ok`); the slopes are in `d`. |
| `rm_interp_pchip_slopes`, `rm_interp_pchip_slopes_f32` | - `x`: the knots, at least 2, finite, increasing; any unit. - `y`: the known values, one for each knot, all finite; any unit. - `d`: the slopes, one for each knot (an output buffer that the function fills); the slope unit is the unit of `y` divided by the unit of `x`. | Nothing (`Ok`); the slopes are in `d`. |
| `rm_interp_akima_slopes`, `rm_interp_akima_slopes_f32` | - `x`: the knots, at least 2, finite, increasing; any unit. - `y`: the known values, one for each knot, all finite; any unit. - `d`: the slopes, one for each knot (an output buffer that the function fills); the slope unit is the unit of `y` divided by the unit of `x`. | Nothing (`Ok`); the slopes are in `d`. |
| `rm_interp_makima_slopes`, `rm_interp_makima_slopes_f32` | - `x`: the knots, at least 2, finite, increasing; any unit. - `y`: the known values, one for each knot, all finite; any unit. - `d`: the slopes, one for each knot (an output buffer that the function fills); the slope unit is the unit of `y` divided by the unit of `x`. | Nothing (`Ok`); the slopes are in `d`. |
| `rm_interp_check_grid`, `rm_interp_check_grid_f32` | - `name`: the name that the error shows (for example `"x"`). - `x`: the knots to check; any unit. - `min_points`: the least number of knots that you accept; a whole number. | Nothing (`Ok`) when the list is good. |
| `rm_interp_check_values`, `rm_interp_check_values_f32` | - `name`: the name that the error shows (for example `"y"`). - `v`: the values to check; any unit. - `len`: the length that the list must have; a whole number, normally the number of knots. | Nothing (`Ok`) when the list is good. |
| `rm_interp_find_interval`, `rm_interp_find_interval_f32` | - `x`: the knots, at least 2, increasing; any unit. The function does not check them: use `check_grid` first. - `t`: the point; same unit as `x`. | The number of the piece, counted from 0. A point on an inner knot belongs to the piece on its right. A point left of the first knot gives 0. A point at or right of the last knot gives the last piece. |
| `rm_interp_linear_eval`, `rm_interp_linear_eval_f32` | - `t`: the point; same unit as `x`. It must be a finite number. | A pair: the value, then the slope. |
| `rm_interp_linear_integral`, `rm_interp_linear_integral_f32` | - `a`: the start point; same unit as `x`. - `b`: the end point; same unit as `x`. It may be smaller than `a`; then the sign changes. | The area; the unit of `y` times the unit of `x`. |
| `rm_interp_cubic_eval`, `rm_interp_cubic_eval_f32` | the arguments of the C call | the value that the C library returns |
| `rm_interp_cubic_integral`, `rm_interp_cubic_integral_f32` | the arguments of the C call | the value that the C library returns |
| `rm_interp_error_kind` | the arguments of the C call | the value that the C library returns |
| `rm_interp_error_kind_name` | the arguments of the C call | the value that the C library returns |
| `rm_interp_status_name` | the arguments of the C call | the value that the C library returns |
| `rm_interp_version` | the arguments of the C call | the value that the C library returns |
| `rm_interp_linear_values_sorted`, `rm_interp_linear_values_sorted_f32` | - `line`: the `Linear` object. - `t`: the points, finite and in order from small to large; same unit as the knots. - `out`: the output buffer, with the same length as `t`. | Nothing (`Ok`); the values are in `out`. |
| `rm_interp_cubic_values_sorted`, `rm_interp_cubic_values_sorted_f32` | - `c`: the `PiecewiseCubic` object. - `t`: the points, finite and in order from small to large; same unit as the knots. - `out`: the output buffer, with the same length as `t`. | Nothing (`Ok`); the values are in `out`. |
| `rm_interp_bilinear`, `rm_interp_bilinear_f32` | - `x`: the knots in the first direction, at least 2, finite, increasing. - `y`: the knots in the second direction, at least 2, finite, increasing. - `z`: the values, `x.len() * y.len()` numbers, all finite. - `p`: the point, a pair `[x, y]`, finite. - `extrapolate`: what to do for a point outside the knots, `Extrapolate::Error` (give an error) or `Extrapolate::EndPiece` (continue the end piece). | Three numbers: the value, the slope in the `x` direction, the slope in the `y` direction. |
| `rm_interp_bicubic_slopes`, `rm_interp_bicubic_slopes_f32` | - `x`: the knots in the first direction, at least 2, finite, increasing. - `y`: the knots in the second direction, at least 2, finite, increasing. - `z`: the values, `x.len() * y.len()` numbers, all finite. - `work`: a buffer, at least 3 times the larger of `x.len()` and `y.len()`. - `slopes`: the output buffer, exactly 3 times `x.len() * y.len()` numbers: first the slope in `x`, then in `y`, then the cross slope. | Nothing (`Ok`); the slopes are in `slopes`. |
| `rm_interp_bicubic`, `rm_interp_bicubic_f32` | - `x`: the knots in the first direction, at least 2, finite, increasing. - `y`: the knots in the second direction, at least 2, finite, increasing. - `z`: the values, `x.len() * y.len()` numbers, all finite. - `slopes`: the numbers made by `bicubic_slopes` for the same grid. - `p`: the point, a pair `[x, y]`, finite. - `extrapolate`: what to do for a point outside the knots, `Extrapolate::Error` (give an error) or `Extrapolate::EndPiece` (continue the end piece). | Three numbers: the value, the slope in the `x` direction, the slope in the `y` direction. |
| `rm_interp_bspline_work_len` | - `n_coef`: the number of coefficients; `k`: the degree. | The length. |
| `rm_interp_smoothing_spline_work_len` | - `n`: the number of points. | The length, a count. |
| `rm_interp_bspline_basis`, `rm_interp_bspline_basis_f32` | - `t`, `k`, `x`: as for [bspline_value](#bspline_value). - `out`: at least `k + 1` values (output). | The span index. |
| `rm_interp_bspline_basis_derivs`, `rm_interp_bspline_basis_derivs_f32` | - `t`, `k`, `x`: as for [bspline_basis](#bspline_basis). - `order`: 0 to `k`. - `out`: `(order + 1)(k + 1)` values (output). | The span index. |
| `rm_interp_bspline_value`, `rm_interp_bspline_value_f32` | - `t`: the knots, `n + k + 1`, never decreasing. - `c`: `n` coefficients. - `k`: the degree, 0 to 7. - `x`: the point, inside `[t_k, t_n]`. | The value, in the unit of `c`. |
| `rm_interp_bspline_derivative`, `rm_interp_bspline_derivative_f32` | - `t`, `c`, `k`, `x`: as for [bspline_value](#bspline_value). - `order`: the order of the derivative. - `ext`: `Extrapolate::Error` or `EndPiece`. | The derivative, in the unit of `c` divided by the unit of `x` to the power `order`. |
| `rm_interp_bspline_integral`, `rm_interp_bspline_integral_f32` | - `t`, `c`, `k`: as for [bspline_value](#bspline_value). - `a`, `b`: the limits, inside `[t_k, t_n]`. | The integral, in the unit of `c` times the unit of `x`. |
| `rm_interp_bspline_insert_knot`, `rm_interp_bspline_insert_knot_f32` | - `t`, `c`, `k`: the curve. - `x`: the new knot, inside `[t_k, t_n]`, at most `k` times in `t` already. - `t_out`, `c_out`: outputs, one longer than `t` and `c`. | Nothing (`Ok`); `t_out` and `c_out` are filled. |
| `rm_interp_bspline_interpolate_knots`, `rm_interp_bspline_interpolate_knots_f32` | - `t`: the knots, `n + k + 1`, never decreasing. - `x`, `y`: `n` points and values, `x` increasing inside `[t_k, t_n]`. - `k`, `c` (output, `n`), `work`: as before. | Nothing (`Ok`); `c` is filled. |
| `rm_interp_bspline_interpolate`, `rm_interp_bspline_interpolate_f32` | - `x`: the points, at least `k + 1`, finite, increasing; any unit. - `y`: the known values, one for each point. - `k`: the degree, 0 to 7. - `t`: output, `n + k + 1` knots. - `c`: output, `n` coefficients, in the unit of `y`. - `work`: `bspline_work_len(n, k)` values. | Nothing (`Ok`); `t` and `c` are filled. |
| `rm_interp_bspline_interpolate_end`, `rm_interp_bspline_interpolate_end_f32` | - `x`, `y`, `k`, `work`: as for [bspline_interpolate](#bspline_interpolate). - `end`: `BsplineEnd::NotAKnot`, `Natural` or `Clamped { left, right }`. - `t`: output, `n + k + 1` knots (not-a-knot) or `n + 2k`. - `c`: output, `n` or `n + k - 1` coefficients. | Nothing (`Ok`); `t` and `c` are filled. |
| `rm_interp_bspline_least_squares`, `rm_interp_bspline_least_squares_f32` | - `t`: the knots; `x`, `y`: at least `n` points and values; `k`; `c` (output, `n`); `work`. | Nothing (`Ok`); `c` is filled. |
| `rm_interp_smoothing_spline_lambda`, `rm_interp_smoothing_spline_lambda_f32` | - `x`: the points, strictly increasing, at least 3. - `y`: the values, in any unit. - `w`: `None` for equal weights, or one weight above 0 for each point (for example 1 over the variance). - `lambda`: 0 or more, in the unit of `x` cubed per weight. - `fit`, `slopes` (output): the fitted values and the slopes at the points. - `work`: at least `smoothing_spline_work_len(n)` values. | `lambda`, the effective degrees of freedom `edf` (between 2 and `n`) and the weighted squared error `sse`, read with `.lambda()`, `.edf()` and `.sse()`. |
| `rm_interp_smoothing_spline_sse`, `rm_interp_smoothing_spline_sse_f32` | - The same as [smoothing_spline_lambda](#smoothing_spline_lambda), but `target` instead of `lambda`: the weighted squared error, above 0 and below that of the least-squares line. | The same as [smoothing_spline_lambda](#smoothing_spline_lambda); `sse` equals `target` to about 9 digits. |
| `rm_interp_smoothing_spline_gcv`, `rm_interp_smoothing_spline_gcv_f32` | - The same as [smoothing_spline_lambda](#smoothing_spline_lambda) without `lambda`. | The same as [smoothing_spline_lambda](#smoothing_spline_lambda), with the `lambda` found. |
| `rm_interp_aaa_work_len` | - `n`: the number of samples. - `max_degree`: the largest number of support points, 1 to 60. | A count of numbers. It stops at the largest `usize` for a huge `n`. |
| `rm_interp_aaa_fit`, `rm_interp_aaa_fit_f32` | - `z`: the sample points, all different, at least 2 (same unit as your x values). - `f`: the values at the points, same length as `z`. - `tolerance`: 0 or more. The fit stops when the largest error is at or below `tolerance` times the largest `/f/`. Do not go below the noise of the data. - `max_degree`: 1 to 60. The largest number of support points. - `out`: the output, at least `3 * max_degree` numbers. - `work`: scratch memory of `aaa_work_len` numbers. | `m`, the number of support points. The first `3 * m` numbers of `out` hold the support points, their values and the weights. |
| `rm_interp_aaa_eval`, `rm_interp_aaa_eval_f32` | - `out`: the first `3 * m` numbers that `aaa_fit` made. - `x`: the point, finite. | The value. At a support point it is the stored value. |
| `rm_interp_fd_weights`, `rm_interp_fd_weights_f32` | - `x0`: the place, finite, in the unit of `nodes`. - `nodes`: 1 to 32 different points, in any order. - `derivative_order`: 0 for the value, 1 for the slope; it must be less than the number of points. - `out` (output): one weight for each point; the unit is 1 over the unit of `nodes` to the power `derivative_order`. - `work`: at least as many values as there are points. | Nothing (`Ok`); the weights are in `out`. |
| `rm_interp_fd_weights_all_orders`, `rm_interp_fd_weights_all_orders_f32` | - `x0`, `nodes`: as for [fd_weights](#fd_weights). - `max_order`: less than the number of points. - `out` (output): `(max_order + 1)` rows of one weight for each point. | Nothing (`Ok`); the table is in `out`. |
| `rm_interp_fd_stencil_uniform`, `rm_interp_fd_stencil_uniform_f32` | - `derivative_order`: 1 or more. - `accuracy_order`: 1 or more. - `kind`: `StencilKind::Central`, `StencilKind::Forward` or `StencilKind::Backward`. - `out` (output): room for the weights (at most 32). | The number of weights, which are in `out`. |
| `rm_interp_derivative_sampled`, `rm_interp_derivative_sampled_u`, `rm_interp_derivative_sampled_f32`, `rm_interp_derivative_sampled_u_f32` | - `x`: the places of the samples, strictly increasing, at least 2. - `y`: the values, one for each place, in any unit. - `derivative_order`: less than `points`. - `points`: the window size, at most 32 and at most the number of samples. - `out` (output): the derivatives; the unit is the unit of `y` over the unit of `x` to the power `derivative_order`. | Nothing (`Ok`); the derivatives are in `out`. |
| `rm_interp_derivative_at`, `rm_interp_derivative_at_u`, `rm_interp_derivative_at_f32`, `rm_interp_derivative_at_u_f32` | - `x`, `y`, `derivative_order`, `points`: as for [derivative_sampled](#derivative_sampled). - `xq`: the place, finite, from the first to the last of `x`. | The derivative at `xq`. |
| `rm_interp_noise_gain`, `rm_interp_noise_gain_f32` | - `weights`: any number of weights; an empty list gives 0. | The factor, in the unit of the weights. |
| `rm_interp_influence_weights_linear`, `rm_interp_influence_weights_linear_f32` | the grid `x` (at least 2 points, rising), the table values `y` and their uncertainties `u_y` (not negative) where the function needs them, the query point `xq` inside the grid, and a work slice where the function needs one. | The weights are written into `out`; they sum to 1. |
| `rm_interp_influence_weights_cubic`, `rm_interp_influence_weights_cubic_f32` | the grid `x` (at least 2 points, rising), the table values `y` and their uncertainties `u_y` (not negative) where the function needs them, the query point `xq` inside the grid, and a work slice where the function needs one. | The weights are written into `out`; they sum to 1. |
| `rm_interp_linear_u`, `rm_interp_linear_u_cov`, `rm_interp_linear_u_xq`, `rm_interp_linear_u_f32`, `rm_interp_linear_u_cov_f32`, `rm_interp_linear_u_xq_f32` | the grid `x` (at least 2 points, rising), the table values `y` and their uncertainties `u_y` (not negative) where the function needs them, the query point `xq` inside the grid, and a work slice where the function needs one. | A pair `(value, u)` in the unit of `y`. |
| `rm_interp_covariance_between_linear`, `rm_interp_covariance_between_linear_f32` | the grid `x` (at least 2 points, rising), the table values `y` and their uncertainties `u_y` (not negative) where the function needs them, the query point `xq` inside the grid, and a work slice where the function needs one. | One number: the covariance (unit of `y` squared). |
| `rm_interp_cubic_u`, `rm_interp_cubic_u_cov`, `rm_interp_cubic_u_xq`, `rm_interp_cubic_u_f32`, `rm_interp_cubic_u_cov_f32`, `rm_interp_cubic_u_xq_f32` | the grid `x` (at least 2 points, rising), the table values `y` and their uncertainties `u_y` (not negative) where the function needs them, the query point `xq` inside the grid, and a work slice where the function needs one. | A pair `(value, u)` in the unit of `y`. |
| `rm_interp_covariance_between_cubic`, `rm_interp_covariance_between_cubic_f32` | the grid `x` (at least 2 points, rising), the table values `y` and their uncertainties `u_y` (not negative) where the function needs them, the query point `xq` inside the grid, and a work slice where the function needs one. | One number: the covariance (unit of `y` squared). |
| `rm_interp_pchip_u`, `rm_interp_pchip_u_xq`, `rm_interp_pchip_u_f32`, `rm_interp_pchip_u_xq_f32` | the grid `x` (at least 2 points, rising), the table values `y` and their uncertainties `u_y` (not negative) where the function needs them, the query point `xq` inside the grid, and a work slice where the function needs one. | A triple `(value, u, rule_switch)`. |
| `rm_interp_akima_u`, `rm_interp_akima_u_xq`, `rm_interp_akima_u_f32`, `rm_interp_akima_u_xq_f32` | the grid `x` (at least 2 points, rising), the table values `y` and their uncertainties `u_y` (not negative) where the function needs them, the query point `xq` inside the grid, and a work slice where the function needs one. | A triple `(value, u, rule_switch)`. |
| `rm_interp_floater_hormann_weights`, `rm_interp_floater_hormann_weights_f32` | - `x`: strictly increasing points (any unit), at least 2. - `d`: the degree, from 0 to `x.len() - 1`. 3 is a good first choice; a large `d` with equal steps is dangerous. - `w`: a slice of at least `x.len()` entries, which receives the weights. | Nothing; the weights are in `w`. Only their ratios matter. |
| `rm_interp_barycentric_rational_eval`, `rm_interp_barycentric_rational_eval_f32` | - `x`, `y`: the points and the values (same length). - `w`: the weights from `floater_hormann_weights`. - `t`: the point, finite. - `extrapolate`: `Extrapolate::Error` or `Extrapolate::EndPiece`. | The value in the unit of `y`. At a point `t = x_k` the result is `y_k` exactly. |
| `rm_interp_barycentric_rational_derivative`, `rm_interp_barycentric_rational_derivative_f32` | The same arguments as `barycentric_rational_eval`. | The slope in the unit of `y` divided by the unit of `x`. |
| `rm_interp_floater_hormann`, `rm_interp_floater_hormann_f32` | - `x`, `y`: the points and the values. - `d`: the degree, from 0 to `x.len() - 1`; 3 is a good first choice. - `w`: a work slice of at least `x.len()` entries. - `t`: the point. - `extrapolate`: `Extrapolate::Error` or `Extrapolate::EndPiece`. | The value in the unit of `y`. |
| `rm_interp_tricubic_slopes_len` | - `nx`, `ny`, `nw`: the number of knots on each axis. | The length. |
| `rm_interp_rbf_tail_len` | - `kernel`: the kernel. - `dim`: the number of dimensions, 1, 2 or 3. | A count: `dim + 1` for `ThinPlate` and `Cubic`, 1 for `Multiquadric`, 0 for `Gaussian`. |
| `rm_interp_rbf_coef_len` | - `kernel`, `dim`: as above. - `n`: the number of points. | A count of numbers: `n` plus the tail length. |
| `rm_interp_rbf_work_len` | - `kernel`, `dim`, `n`: as above. | A count of numbers: the square of `rbf_coef_len`. It stops at the largest `usize` for a huge `n`. |
| `rm_interp_linear_nd`, `rm_interp_linear_nd_f32` | - `axes`: one list of knots for each axis (1 to 8 axes), each with at least 2 finite, increasing knots; any unit. - `z`: the values, one for each grid point, all finite. The last axis varies fastest: with 3 axes, `z[(i * n1 + j) * n2 + k]` is the value at `(axes[0][i], axes[1][j], axes[2][k])`. - `p`: the point, one coordinate for each axis, finite. - `outside`: what to do for a point outside the grid: `Outside::Error` (give an error), `Outside::Edge` (use the edge value) or `Outside::Extend` (continue the end cell). | One number: the value, in the unit of `z`. |
| `rm_interp_linear_nd_grad`, `rm_interp_linear_nd_grad_f32` | - `axes`: one list of knots for each axis (1 to 8 axes), each with at least 2 finite, increasing knots; any unit. - `z`: the values, one for each grid point, all finite. The last axis varies fastest: with 3 axes, `z[(i * n1 + j) * n2 + k]` is the value at `(axes[0][i], axes[1][j], axes[2][k])`. - `p`: the point, one coordinate for each axis, finite. - `outside`: what to do for a point outside the grid: `Outside::Error` (give an error), `Outside::Edge` (use the edge value) or `Outside::Extend` (continue the end cell). - `grad`: the output, one number for each axis. | The value. The slopes are in `grad`, in the unit of `z` per unit of the axis. |
| `rm_interp_linear3`, `rm_interp_linear3_f32` | - `x`, `y`, `w`: the knots of the three axes. - `z`: the values, one for each grid point, all finite. The last axis varies fastest: with 3 axes, `z[(i * n1 + j) * n2 + k]` is the value at `(axes[0][i], axes[1][j], axes[2][k])`. - `p`: the point `[x, y, w]`. - `outside`: what to do for a point outside the grid: `Outside::Error` (give an error), `Outside::Edge` (use the edge value) or `Outside::Extend` (continue the end cell). | Four numbers: the value, then the slopes along `x`, `y` and `w`. |
| `rm_interp_nearest_nd`, `rm_interp_nearest_nd_f32` | - `axes`: one list of knots for each axis (1 to 8 axes), each with at least 2 finite, increasing knots; any unit. - `z`: the values, one for each grid point, all finite. The last axis varies fastest: with 3 axes, `z[(i * n1 + j) * n2 + k]` is the value at `(axes[0][i], axes[1][j], axes[2][k])`. - `p`: the point, one coordinate for each axis, finite. - `outside`: what to do for a point outside the grid: `Outside::Error` (give an error), `Outside::Edge` (use the edge value) or `Outside::Extend` (continue the end cell). With `Edge` and `Extend` the edge knot is used. | One number: a value of `z`. |
| `rm_interp_tricubic_slopes`, `rm_interp_tricubic_slopes_f32` | - `x`, `y`, `w`: the knots of the three axes, at least 2 each. - `z`: the values, one for each grid point, all finite. The last axis varies fastest: with 3 axes, `z[(i * n1 + j) * n2 + k]` is the value at `(axes[0][i], axes[1][j], axes[2][k])`. - `work`: a buffer, at least 3 times the longest axis. - `slopes`: the output, exactly `tricubic_slopes_len(nx, ny, nw)` numbers, 7 blocks in the order above. | Nothing (`Ok`); the slopes are in `slopes`. |
| `rm_interp_tricubic`, `rm_interp_tricubic_f32` | - `x`, `y`, `w`: the knots of the three axes. - `z`: the values, one for each grid point, all finite. The last axis varies fastest: with 3 axes, `z[(i * n1 + j) * n2 + k]` is the value at `(axes[0][i], axes[1][j], axes[2][k])`. - `slopes`: the numbers made by `tricubic_slopes` for the same grid. - `p`: the point `[x, y, w]`. - `outside`: what to do for a point outside the grid: `Outside::Error` (give an error), `Outside::Edge` (use the edge value) or `Outside::Extend` (continue the end cell). | Four numbers: the value, then the slopes along `x`, `y` and `w`. |
| `rm_interp_rbf_fit`, `rm_interp_rbf_fit_f32` | - `kernel`: the kernel. - `dim`: 1, 2 or 3. - `pts`: the coordinates, `n * dim` numbers, one point after the other. - `y`: the `n` values. - `shape`: for `Gaussian` and `Multiquadric`, a number above 0 (1 / length). The other kernels ignore it. - `smoothing`: 0 or more. 0 makes the surface pass through every point; a larger number smooths it. - `work`: scratch memory of `rbf_work_len` numbers. - `coef`: the output, `rbf_coef_len` numbers. | An estimate of the condition number. A large number means the result is less exact. |
| `rm_interp_rbf_value`, `rm_interp_rbf_value_f32` | - `kernel`, `dim`, `pts`, `shape`: the same as for `rbf_fit`. - `coef`: the numbers that `rbf_fit` made. - `p`: the point, `dim` numbers. | One number, in the unit of `y`. Outside the points the surface is extended and can be far from the truth. |
| `rm_interp_idw_value`, `rm_interp_idw_value_f32` | - `dim`: 1, 2 or 3. - `pts`, `y`: the points and values. - `power`: a whole number of 1 or more; 2 is usual. - `p`: the point. | One number between the smallest and the largest `y`. At a data point it is that value. |

<!-- /gen:table -->

## Release notes

0.1.2 is the first PHP package. It calls the C library through FFI.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-interp/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-interp/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
