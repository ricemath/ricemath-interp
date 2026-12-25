# ricemath-interp for Fortran

**Languages:** [Rust](https://github.com/ricemath/ricemath-interp/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-interp/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-interp/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-interp/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-interp/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-interp/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-interp/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-interp/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-interp/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-interp/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-interp/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-interp/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-interp/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-interp/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-interp/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-interp/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-interp/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-interp/blob/main/docs/pages/under-construction.md#vb)

Sometimes you know a value at only a few places. For example, you measure the temperature at 8:00, 12:00 and 16:00. You want the temperature at 10:30. This library works out that missing value. This is called interpolation. It also tells you how fast the value changes, and the total amount that builds up over a range.
It does linear and cubic splines, monotone PCHIP, Akima, makima, bilinear and bicubic grids.
It works in double precision (`real(c_double)`).
It checks your numbers and gives an error status, not a wrong answer, when they are bad.
A compiled C library does the calculation. Your Fortran code calls it through the module `ricemath_interp`.

## Install

You need a Fortran compiler (gfortran) and the Fortran package manager `fpm`. You also need the C library file `libricemath_interp_capi.a`.

Add the package to the `fpm.toml` of your project:

```toml
[dependencies]
ricemath_interp = { git = "https://github.com/ricemath/ricemath-interp", rev = "main" }
```

Then link the C library when you build:

```sh
fpm build --link-flag "-L<folder of the C library> -Wl,--whole-archive -l:libricemath_interp_capi.a -Wl,--no-whole-archive -ldl -lpthread -lm"
```

Use the module in your code with `use ricemath_interp`.

## Example

```fortran
!> One complete example: a spline through four points, a value, an area and an error.
program example
  use, intrinsic :: iso_c_binding, only: c_double
  use ricemath_interp
  implicit none
  real(c_double) :: x(4), y(4), d(4), out(3), area
  integer :: status

  x = [0.0_c_double, 1.0_c_double, 2.0_c_double, 4.0_c_double]
  y = [1.0_c_double, 3.0_c_double, 2.0_c_double, 5.0_c_double]

  call rm_cubic_spline_slopes(x, y, d, status)
  if (status /= rm_ok) error stop 'slopes failed'
  print '(a,4(1x,f0.6))', 'slopes:', d

  call rm_cubic_eval(x, y, d, 3.0_c_double, out, status)
  print '(a,3(1x,f0.6))', 'value, d1, d2 at 3:', out

  call rm_cubic_integral(x, y, d, 0.0_c_double, 4.0_c_double, area, status)
  print '(a,1x,f0.6)', 'integral 0 to 4:', area

  call rm_cubic_eval(x, y, d, 5.0_c_double, out, status)
  print '(a,i0,2a)', 'outside: status ', status, ' = ', rm_status_message(status)
end program example
```

The output is:

```text
slopes: 4.666667 -.083333 -1.333333 6.666667
value, d1, d2 at 3: 1.500000 .916667 4.000000
integral 0 to 4: 9.333333
outside: status 7 = outside_grid
```

## How to read an error

Each routine has an integer `status` as its output. `rm_ok` (0) means success. Any other number means the call failed. Then the results hold zero, and your program goes on to run. It does not stop.
Call `rm_status_message(status)` to get the name of the error as text.

| Number | Name | Meaning |
| --- | --- | --- |
| 0 | `rm_ok` | All went well. |
| 1 | `rm_too_few_points` | You gave too few points. |
| 2 | `rm_not_increasing` | The knots do not increase. |
| 3 | `rm_not_finite` | A number is not finite (NaN or infinity). |
| 4 | `rm_length_mismatch` | Two arrays have sizes that do not fit. |
| 5 | `rm_buffer_too_short` | The output array is too small. |
| 6 | `rm_invalid_input` | An input is not valid. |
| 7 | `rm_outside_grid` | The place is outside the knots. Pass `extrapolate=.true.` to continue the end piece. |
| 8 | `rm_out_of_range` | A number is out of range. |

`rm_version()` gives the version of the C library as text.

## Functions

Every routine takes real(c_double) arrays and gives an integer `status`. Inputs and results are in the units of your data.

### check_grid

`call rm_check_grid(x, min_points, status)`

**In plain words:** Tells you if a list of knots is good to use. Use it when the list comes from a file or a user.

- Inputs: x: the knots (real(c_double) array). min_points: how many points you need at least.
- Result: status only. `status` is `rm_ok` (0) when all went well.

### check_values

`call rm_check_values(v, status)`

**In plain words:** Tells you if a list of values is good to use with a list of knots. Use it before you give the values to a function.

- Inputs: v: your values.
- Result: status only. `status` is `rm_ok` (0) when all went well.

### find_interval

`call rm_find_interval(x, t, piece, status)`

**In plain words:** Tells you which piece of the knot list holds your point. Use it when you write your own code to pick a piece.

- Inputs: x: the knots. t: the place you ask about, in the unit of x.
- Result: piece: the number of the piece that holds t. `status` is `rm_ok` (0) when all went well.

### linear_eval

`call rm_linear_eval(x, y, t, out, status [, extrapolate])`

**In plain words:** Gives you the value and the steepness of the line at one point, in one call.

- Inputs: x: knots. y: values at the knots. t: the place, in the unit of x.
- Result: out(1) is the value (unit of y). out(2) is the slope (unit of y per unit of x). `status` is `rm_ok` (0) when all went well.

### linear_integral

`call rm_linear_integral(x, y, a, b, area, status [, extrapolate])`

**In plain words:** Tells you the area under the line between two points. Use it for a total, such as the distance when you know the speed.

- Inputs: x, y: as above. a, b: the ends of the range, in the unit of x.
- Result: area: the area under the line (unit of y times unit of x). `status` is `rm_ok` (0) when all went well.

### piecewise_cubic_eval

`call rm_cubic_eval(x, y, d, t, out, status [, extrapolate])`

**In plain words:** Gives you the value, the slope and the bend of the curve at one point, in one call.

- Inputs: x, y: as above. d: the slopes at the knots (unit of y per unit of x). t: the place.
- Result: out(1) is the value, out(2) the slope, out(3) the second derivative. `status` is `rm_ok` (0) when all went well.

### piecewise_cubic_integral

`call rm_cubic_integral(x, y, d, a, b, area, status [, extrapolate])`

**In plain words:** Tells you the area under the curve between two points.

- Inputs: x, y, d: as above. a, b: the ends of the range.
- Result: area: the area under the curve. `status` is `rm_ok` (0) when all went well.

### cubic_spline_slopes

`call rm_cubic_spline_slopes(x, y, d, status [, kind, left, right])`

**In plain words:** Makes the slopes of the smoothest curve through your points (a cubic spline: the curve bends without a jump in its slope or its bend). Use it for smooth data without noise.

- Inputs: x, y: knots and values. kind: `rm_end_not_a_knot` (default), `rm_end_natural`, `rm_end_clamped` or `rm_end_second_derivative`. left, right: the end values for the last two kinds.
- Result: d: the slope at each knot. It must have the same size as x. `status` is `rm_ok` (0) when all went well.

### periodic_spline_slopes

`call rm_periodic_spline_slopes(x, y, d, status)`

**In plain words:** Makes the slopes for data that repeat, such as the hour of the day or an angle. The curve joins smoothly where the data wrap around.

- Inputs: x, y: knots and values.
- Result: d: the slope at each knot. `status` is `rm_ok` (0) when all went well.

### pchip_slopes

`call rm_pchip_slopes(x, y, d, status)`

**In plain words:** Makes slopes that never let the curve overshoot your data. Use it when the data only go up or only go down, such as a running total.

- Inputs: x, y: knots and values.
- Result: d: the slope at each knot. `status` is `rm_ok` (0) when all went well.

### akima_slopes

`call rm_akima_slopes(x, y, d, status)`

**In plain words:** Makes slopes that follow local changes of the data and are not pulled by a far point. Use it for data with a bump.

- Inputs: x, y: knots and values.
- Result: d: the slope at each knot. `status` is `rm_ok` (0) when all went well.

### makima_slopes

`call rm_makima_slopes(x, y, d, status)`

**In plain words:** Makes slopes like Akima, with less overshoot on flat parts. Use it for data with flat parts and bumps.

- Inputs: x, y: knots and values.
- Result: d: the slope at each knot. `status` is `rm_ok` (0) when all went well.

### linear_values_sorted

`call rm_linear_values(x, y, t, out, status [, extrapolate])`

**In plain words:** Gives you the values of a `Linear` curve at many points that are already in order.

- Inputs: x, y: knots and values. t: an array of places, from small to large.
- Result: out: one value for each place in t. `status` is `rm_ok` (0) when all went well.

### cubic_values_sorted

`call rm_cubic_values(x, y, d, t, out, status [, extrapolate])`

**In plain words:** Gives you the values of a `PiecewiseCubic` curve at many points that are already in order.

- Inputs: x, y, d: as above. t: an array of places, from small to large.
- Result: out: one value for each place in t. `status` is `rm_ok` (0) when all went well.

### bilinear

`call rm_bilinear(x, y, z, px, py, out, status [, extrapolate])`

**In plain words:** Tells you the height of a surface at one point when you know the heights on a grid. It is simple and fast, and the surface has creases.

- Inputs: x, y: the knots of the two axes. z(size(x), size(y)): the values. px, py: the place.
- Result: out(1) is the value, out(2) the slope in x, out(3) the slope in y. `status` is `rm_ok` (0) when all went well.

### bicubic_slopes

`call rm_bicubic_slopes(x, y, z, slopes, status)`

**In plain words:** Makes the slopes that `bicubic` needs. Call it once for each grid.

- Inputs: x, y, z: as above. slopes: an array of 3 * size(x) * size(y) numbers.
- Result: slopes: give it unchanged to rm_bicubic. `status` is `rm_ok` (0) when all went well.

### bicubic

`call rm_bicubic(x, y, z, slopes, px, py, out, status [, extrapolate])`

**In plain words:** Tells you the height of a smooth surface at one point when you know the heights on a grid. Use it when a surface with creases is not good enough.

- Inputs: x, y, z, slopes: as above. px, py: the place.
- Result: out(1) is the value, out(2) the slope in x, out(3) the slope in y. `status` is `rm_ok` (0) when all went well.

Not in this language: Linear::new, Linear::value, Linear::derivative, PiecewiseCubic::new, PiecewiseCubic::value, PiecewiseCubic::derivative, PiecewiseCubic::second_derivative

The routines `rm_linear_eval` and `rm_cubic_eval` give the value and the slopes together.

## Rational interpolation without poles

**In plain words:** A Floater-Hormann curve passes through your points and has no pole, for any spacing of the points. Make the weights once from the knots `x` (strictly increasing, in one unit) and the degree `d` (a whole number from 0 to n - 1; 3 is a good start). Then read the value or the first derivative at a point `t` (the unit of `x`). The value has the unit of `y`; the derivative has the unit of `y` per unit of `x`; the weights have no unit. A point `t` outside the knots is an `outside_grid` error unless you ask to extrapolate; `d` above n - 1 or vectors of different length are errors too.

| Call | Result |
|---|---|
| `rm_floater_hormann_weights(x, d, w)` | status; `w` holds the n weights |
| `rm_barycentric_rational_eval(x, y, w, t, v, extrapolate)` | status; `v` is the value at `t` |
| `rm_barycentric_rational_derivative(x, y, w, t, v, extrapolate)` | status; `v` is the first derivative |
| `rm_floater_hormann(x, y, d, t, v, extrapolate)` | status; `v` is the value, weights made inside |

6.250000
```fortran
status = rm_floater_hormann([0d0, 1d0, 2d0, 3d0, 4d0], [0d0, 1d0, 4d0, 9d0, 16d0], 4, 2.5d0, v)
print '(f0.6)', v
```

**Example:**

Each function has an `_f32` version for `real(c_float)`. `extrapolate` is an optional `logical`; the default is `.false.`.

```text
A function returns 0 when it works. Compare `iand(status, 255)` with `rm_outside_grid` or `rm_invalid_input`. The tests are in `fortran/test/rational.f90`.
```

## More functions

**In plain words:** The module `ricemath_interp_more` has the other functions of the C header in double precision: AAA rational approximation, finite-difference weights and derivatives of sampled data, values with an uncertainty, grids in 3 and more dimensions, and scattered points. Use `use ricemath_interp_more`. Each function is `rm_<C name without the prefix rm_interp_>`. Each function returns a status: 0 means success.

| Group | Functions |
|---|---|
| AAA | `rm_aaa_fit`, `rm_aaa_eval` |
| Finite differences | `rm_fd_weights`, `rm_fd_weights_all_orders`, `rm_fd_stencil_uniform`, `rm_derivative_sampled`, `rm_derivative_at`, `rm_derivative_sampled_u`, `rm_derivative_at_u`, `rm_noise_gain` |
| Influence weights | `rm_influence_weights_linear`, `rm_influence_weights_cubic` |
| Uncertainty | `rm_linear_u`, `rm_linear_u_cov`, `rm_linear_u_xq`, `rm_covariance_between_linear`, `rm_cubic_u`, `rm_cubic_u_cov`, `rm_cubic_u_xq`, `rm_covariance_between_cubic`, `rm_pchip_u`, `rm_pchip_u_xq`, `rm_akima_u`, `rm_akima_u_xq` |
| Grids | `rm_linear_nd`, `rm_linear_nd_grad`, `rm_nearest_nd`, `rm_linear3`, `rm_tricubic_slopes`, `rm_tricubic`, `rm_tricubic_slopes_len` |
| Scattered points | `rm_rbf_fit`, `rm_rbf_value`, `rm_idw_value`, `rm_rbf_coef_len`, `rm_rbf_tail_len`, `rm_rbf_work_len` |

A grid or a table of points is one flat array, in the order of the C library (last index fastest). `rm_aaa_eval` takes the first 3 * m values of the fit. The functions of this module have no `_f32` form yet. The `rm_aaa_work_len` function of C has no Fortran name, because `rm_aaa_fit` makes its own work space.

**Example:**

```fortran
status = rm_fd_weights(1d0, [0d0, 1d0, 2d0], 1, w)
```

The weights are -0.5, 0 and 0.5. The tests are in `fortran/test/more.f90`. The test `tests/fortran_coverage.rs` reads the C header and fails when a function is not in `fortran/src`.

## Release notes

- 0.1.1: first release of the Fortran module.
- Unreleased: the module `ricemath_interp_more` adds the AAA, finite-difference, uncertainty, grid and scattered-point functions of the C library (double precision).

## Source

The source folder is https://github.com/ricemath/ricemath-interp/tree/main/fortran .

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-interp/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-interp/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
