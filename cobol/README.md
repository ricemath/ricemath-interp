# ricemath-interp for COBOL

**Languages:** [Rust](https://github.com/ricemath/ricemath-interp/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-interp/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-interp/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-interp/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-interp/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-interp/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-interp/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-interp/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-interp/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-interp/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-interp/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-interp/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-interp/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-interp/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-interp/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-interp/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-interp/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-interp/blob/main/docs/pages/under-construction.md#vb)

Sometimes you know a value at only a few places. For example, you measure the temperature at 8:00, 12:00 and 16:00. You want the temperature at 10:30. This library works out that missing value, and it gives slopes and areas under the curve too.
It is for people who write COBOL (GnuCOBOL 3 or later) and need results that are the same as in the other languages.
It does linear and cubic splines, monotone PCHIP, Akima, makima, bilinear and bicubic grids.
It works in double precision (`COMP-2`, about 16 digits) and in single precision (`COMP-1`, about 7 digits).
It checks your numbers and gives a status code, not a wrong answer, when they are bad. It does not stop your program.

## Install

1. Install GnuCOBOL 3 or later. Check with `cobc --version`.
2. Build the C library once: `cargo build --release -p ricemath-interp-capi`. This makes `target/release/libricemath_interp_capi.a`.
3. Copy the folder `cobol/copybooks` to your project. Use `COPY "ricemath-status.cpy".` and `COPY "ricemath-structs.cpy".` in your program.
4. Build with `-static` so that each `CALL "name"` is linked at build time:

```
cobc -x -free -static -I cobol/copybooks my.cob -L target/release \
  -Q -Wl,--whole-archive -l:libricemath_interp_capi.a -Q -Wl,--no-whole-archive -ldl -lpthread -lm
```

## Example

This program reads a line through three points at 1.5, then asks for a point outside the points.

```cobol
*> Example: a piecewise-linear curve through three points, read at t = 1.5, then a bad call.
IDENTIFICATION DIVISION.
PROGRAM-ID. EXAMPLE.
DATA DIVISION.
WORKING-STORAGE SECTION.
COPY "ricemath-status.cpy".
COPY "ricemath-structs.cpy".
01 XS        COMP-2 OCCURS 3.
01 YS        COMP-2 OCCURS 3.
01 OUT       COMP-2 OCCURS 2.
01 T         COMP-2.
01 RC        BINARY-LONG.
01 SHOW      PIC -9.9999.
PROCEDURE DIVISION.
    MOVE 0 TO XS(1)  MOVE 1 TO XS(2)  MOVE 2 TO XS(3)
    MOVE 1 TO YS(1)  MOVE 3 TO YS(2)  MOVE 7 TO YS(3)
    SET RM-CURVE-X TO ADDRESS OF XS(1)
    SET RM-CURVE-Y TO ADDRESS OF YS(1)
    SET RM-CURVE-D TO NULL
    MOVE 3 TO RM-CURVE-N
    MOVE RM-INTERP-EXT-ERROR TO RM-CURVE-EXTRAPOLATE
    MOVE 1.5 TO T
    CALL "rm_interp_linear_eval" USING BY REFERENCE RM-INTERP-CURVE BY VALUE T
        BY REFERENCE OUT(1) RM-INTERP-ERROR-DETAIL RETURNING RC
    DISPLAY "status " RC
    MOVE OUT(1) TO SHOW
    DISPLAY "value " SHOW
    MOVE OUT(2) TO SHOW
    DISPLAY "slope " SHOW
    MOVE 5 TO T
    CALL "rm_interp_linear_eval" USING BY REFERENCE RM-INTERP-CURVE BY VALUE T
        BY REFERENCE OUT(1) RM-INTERP-ERROR-DETAIL RETURNING RC
    DISPLAY "status " RC " kind " FUNCTION MOD(RC, 256)
    IF RC = 0 MOVE 1 TO RETURN-CODE END-IF
    STOP RUN.
```

Output:

```
status +0000000000
value  5.0000
slope  4.0000
status +0000000007 kind 000000007
```

## How to pass values

- A `double` is `COMP-2`. A `float` is `COMP-1`. A `size_t` is `BINARY-DOUBLE UNSIGNED`. An `int32_t` is `BINARY-LONG`.
- Pass arrays and output buffers `BY REFERENCE`, the first item (`X(1)`). Pass counts and scalars `BY VALUE`.
- A struct (`curve`, `grid2`) is a group item in the copybook. Fill its pointers with `SET field TO ADDRESS OF X(1)`. Use `SET field TO NULL` for the unused slopes of a linear curve.
- A scalar `float` argument by value (`t`, `a`, `b`, `px`, `py` in the `_f32` functions) needs a trick: GnuCOBOL passes `COMP-1` by value as a double, but the C function reads the low 32 bits. Move the `COMP-1` into a `COMP-1` item that is redefined as `BINARY-LONG UNSIGNED`, move that number into a `BINARY-DOUBLE UNSIGNED` item that is redefined as `COMP-2`, and pass the `COMP-2` item. `cobol/test/replay.cob` shows it. It works on x86-64 and arm64 Linux.
- The library has no callbacks, so no `PROCEDURE-POINTER` is needed.
- Call with `RETURNING` a `BINARY-LONG` to get the status.

## How to read an error

A function returns 0 when it works. Other values are errors. The code is `kind + 256 * (position + 1)`. Use `FUNCTION MOD (code, 256)` for the kind. The names are in `ricemath-status.cpy`: 1 too few points, 2 not increasing, 3 not finite, 4 length mismatch, 5 buffer too short, 6 invalid input, 7 outside grid, 8 out of range, 9 null pointer. On an error the output buffers are not written. Give a `rm_interp_error_detail` item (copybook) as the last argument to get the field name and the reason. Give a null pointer if you do not want it. Your program does not stop.

## Functions

Not callable from COBOL: `rm_interp_cubic_spline_slopes` and `rm_interp_cubic_spline_slopes_f32`, and the double-precision functions `rm_interp_cubic_u`, `rm_interp_cubic_u_cov`, `rm_interp_cubic_u_xq`, `rm_interp_covariance_between_cubic` and `rm_interp_influence_weights_cubic`. Each takes the struct `rm_interp_end` by value, and COBOL cannot pass a struct by value. The plain function `rm_interp_cubic_eval` and the linear, PCHIP and Akima uncertainty functions can be called. `rm_interp_aaa_work_len`, `rm_interp_bspline_work_len` and `rm_interp_smoothing_spline_work_len` only give a buffer length; a COBOL program sets a fixed table size, as the test programs do.

All other functions of the C header can be called with `CALL` and no wrapper. A test (`tests/cobol_coverage.rs`) reads the C header and fails when a function has no `CALL` in `cobol/` and no reason in its list of exceptions. These test programs call the functions with a checked result and one invalid input each:

- `cobol/test/fd.cob`: `fd_weights`, `fd_weights_all_orders`, `fd_stencil_uniform`, `derivative_sampled`, `noise_gain`, `influence_weights_linear`.
- `cobol/test/unc.cob`: `linear_u`, `linear_u_xq`, `linear_u_cov`, `covariance_between_linear`, `pchip_u`, `pchip_u_xq`, `akima_u`, `akima_u_xq`, `derivative_at`, `derivative_at_u`, `derivative_sampled_u`.
- `cobol/test/spl.cob`: the B-spline functions (`bspline_basis`, `bspline_basis_derivs`, `bspline_insert_knot`, `bspline_interpolate`, `bspline_interpolate_knots`, `bspline_interpolate_end`, `bspline_least_squares`, `bspline_value`, `bspline_derivative`, `bspline_integral`), the smoothing-spline functions (`smoothing_spline_lambda`, `smoothing_spline_sse`, `smoothing_spline_gcv`) and `aaa_fit`, `aaa_eval`.
- `cobol/test/nd.cob`: `linear3`, `linear_nd`, `linear_nd_grad`, `nearest_nd`, `tricubic_slopes`, `tricubic`, `idw_value`, `rbf_fit`, `rbf_value`, `rbf_tail_len`.

Pass an array as `BY REFERENCE name(1)`, a number as `BY VALUE`, and a `NULL` pointer as `BY VALUE` of a `USAGE POINTER` item with the value `NULL`. Pass `RM-INTERP-ERROR-DETAIL` as the last argument or `NULL`.

### check_grid

**In plain words:** Tells you if a list of knots is good to use. Use it when the list comes from a file or a user.

**COBOL:** `CALL "rm_interp_check_grid"` (and `"rm_interp_check_grid_f32"` for single precision). See `cobol/copybooks/ricemath-structs.cpy` for the structs and `cobol/test/replay.cob` for a call. A function returns a status in `BINARY-LONG`; 0 is good. Read an error as shown above.

### check_values

**In plain words:** Tells you if a list of values is good to use with a list of knots. Use it before you give the values to a function.

**COBOL:** `CALL "rm_interp_check_values"` (and `"rm_interp_check_values_f32"` for single precision). See `cobol/copybooks/ricemath-structs.cpy` for the structs and `cobol/test/replay.cob` for a call. A function returns a status in `BINARY-LONG`; 0 is good. Read an error as shown above.

### find_interval

**In plain words:** Tells you which piece of the knot list holds your point. Use it when you write your own code to pick a piece.

**COBOL:** `CALL "rm_interp_find_interval"` (and `"rm_interp_find_interval_f32"` for single precision). See `cobol/copybooks/ricemath-structs.cpy` for the structs and `cobol/test/replay.cob` for a call. A function returns a status in `BINARY-LONG`; 0 is good. Read an error as shown above.

### Linear::eval

**In plain words:** Gives you the value and the steepness of the line at one point, in one call.

**COBOL:** `CALL "rm_interp_linear_eval"` (and `"rm_interp_linear_eval_f32"` for single precision). See `cobol/copybooks/ricemath-structs.cpy` for the structs and `cobol/test/replay.cob` for a call. A function returns a status in `BINARY-LONG`; 0 is good. Read an error as shown above.

### Linear::integral

**In plain words:** Tells you the area under the line between two points. Use it for a total, such as the distance when you know the speed.

**COBOL:** `CALL "rm_interp_linear_integral"` (and `"rm_interp_linear_integral_f32"` for single precision). See `cobol/copybooks/ricemath-structs.cpy` for the structs and `cobol/test/replay.cob` for a call. A function returns a status in `BINARY-LONG`; 0 is good. Read an error as shown above.

### PiecewiseCubic::eval

**In plain words:** Gives you the value, the slope and the bend of the curve at one point, in one call.

**COBOL:** `CALL "rm_interp_cubic_eval"` (and `"rm_interp_cubic_eval_f32"` for single precision). See `cobol/copybooks/ricemath-structs.cpy` for the structs and `cobol/test/replay.cob` for a call. A function returns a status in `BINARY-LONG`; 0 is good. Read an error as shown above.

### PiecewiseCubic::integral

**In plain words:** Tells you the area under the curve between two points.

**COBOL:** `CALL "rm_interp_cubic_integral"` (and `"rm_interp_cubic_integral_f32"` for single precision). See `cobol/copybooks/ricemath-structs.cpy` for the structs and `cobol/test/replay.cob` for a call. A function returns a status in `BINARY-LONG`; 0 is good. Read an error as shown above.

### cubic_spline_slopes

**In plain words:** Makes the slopes of the smoothest curve through your points (a cubic spline: the curve bends without a jump in its slope or its bend). Use it for smooth data without noise.

**Not callable from COBOL.** The C functions `rm_interp_cubic_spline_slopes` and `rm_interp_cubic_spline_slopes_f32` take a struct (`rm_interp_end`) by value. COBOL cannot pass a struct by value. Use `rm_interp_pchip_slopes`, `rm_interp_akima_slopes`, `rm_interp_makima_slopes` or `rm_interp_periodic_spline_slopes` instead.

### periodic_spline_slopes

**In plain words:** Makes the slopes for data that repeat, such as the hour of the day or an angle. The curve joins smoothly where the data wrap around.

**COBOL:** `CALL "rm_interp_periodic_spline_slopes"` (and `"rm_interp_periodic_spline_slopes_f32"` for single precision). See `cobol/copybooks/ricemath-structs.cpy` for the structs and `cobol/test/replay.cob` for a call. A function returns a status in `BINARY-LONG`; 0 is good. Read an error as shown above.

### pchip_slopes

**In plain words:** Makes slopes that never let the curve overshoot your data. Use it when the data only go up or only go down, such as a running total.

**COBOL:** `CALL "rm_interp_pchip_slopes"` (and `"rm_interp_pchip_slopes_f32"` for single precision). See `cobol/copybooks/ricemath-structs.cpy` for the structs and `cobol/test/replay.cob` for a call. A function returns a status in `BINARY-LONG`; 0 is good. Read an error as shown above.

### akima_slopes

**In plain words:** Makes slopes that follow local changes of the data and are not pulled by a far point. Use it for data with a bump.

**COBOL:** `CALL "rm_interp_akima_slopes"` (and `"rm_interp_akima_slopes_f32"` for single precision). See `cobol/copybooks/ricemath-structs.cpy` for the structs and `cobol/test/replay.cob` for a call. A function returns a status in `BINARY-LONG`; 0 is good. Read an error as shown above.

### makima_slopes

**In plain words:** Makes slopes like Akima, with less overshoot on flat parts. Use it for data with flat parts and bumps.

**COBOL:** `CALL "rm_interp_makima_slopes"` (and `"rm_interp_makima_slopes_f32"` for single precision). See `cobol/copybooks/ricemath-structs.cpy` for the structs and `cobol/test/replay.cob` for a call. A function returns a status in `BINARY-LONG`; 0 is good. Read an error as shown above.

### linear_values_sorted

**In plain words:** Gives you the values of a `Linear` curve at many points that are already in order.

**COBOL:** `CALL "rm_interp_linear_values_sorted"` (and `"rm_interp_linear_values_sorted_f32"` for single precision). See `cobol/copybooks/ricemath-structs.cpy` for the structs and `cobol/test/replay.cob` for a call. A function returns a status in `BINARY-LONG`; 0 is good. Read an error as shown above.

### cubic_values_sorted

**In plain words:** Gives you the values of a `PiecewiseCubic` curve at many points that are already in order.

**COBOL:** `CALL "rm_interp_cubic_values_sorted"` (and `"rm_interp_cubic_values_sorted_f32"` for single precision). See `cobol/copybooks/ricemath-structs.cpy` for the structs and `cobol/test/replay.cob` for a call. A function returns a status in `BINARY-LONG`; 0 is good. Read an error as shown above.

### bilinear

**In plain words:** Tells you the height of a surface at one point when you know the heights on a grid. It is simple and fast, and the surface has creases.

**COBOL:** `CALL "rm_interp_bilinear"` (and `"rm_interp_bilinear_f32"` for single precision). See `cobol/copybooks/ricemath-structs.cpy` for the structs and `cobol/test/replay.cob` for a call. A function returns a status in `BINARY-LONG`; 0 is good. Read an error as shown above.

### bicubic_slopes

**In plain words:** Makes the slopes that `bicubic` needs. Call it once for each grid.

**COBOL:** `CALL "rm_interp_bicubic_slopes"` (and `"rm_interp_bicubic_slopes_f32"` for single precision). See `cobol/copybooks/ricemath-structs.cpy` for the structs and `cobol/test/replay.cob` for a call. A function returns a status in `BINARY-LONG`; 0 is good. Read an error as shown above.

### bicubic

**In plain words:** Tells you the height of a smooth surface at one point when you know the heights on a grid. Use it when a surface with creases is not good enough.

**COBOL:** `CALL "rm_interp_bicubic"` (and `"rm_interp_bicubic_f32"` for single precision). See `cobol/copybooks/ricemath-structs.cpy` for the structs and `cobol/test/replay.cob` for a call. A function returns a status in `BINARY-LONG`; 0 is good. Read an error as shown above.

### floater_hormann_weights

**In plain words:** Makes the weights of a smooth rational curve that has no pole for any spacing of the points. Call it once for each set of knots. The input `d` (0 to n - 1) is the blending degree; 3 is a good start.

**COBOL:** `CALL "rm_interp_floater_hormann_weights"` (and `"rm_interp_floater_hormann_weights_f32"` for single precision). Pass `size_t` counts as `BINARY-DOUBLE UNSIGNED BY VALUE`, `t` as `COMP-2 BY VALUE`, and `extrapolate` as `BINARY-LONG BY VALUE`. See `cobol/test/rational.cob` for a call with a check of the value (1e-11), the derivative (1e-9) and two invalid inputs. A function returns a status in `BINARY-LONG`; 0 is good. Read an error as shown above.

### barycentric_rational_eval

**In plain words:** Gives the value of the rational curve at one point, from the knots, the values and the weights. With `extrapolate` 0 a point outside the knots is an `outside_grid` error; with 1 the formula continues past the ends.

**COBOL:** `CALL "rm_interp_barycentric_rational_eval"` (and `"rm_interp_barycentric_rational_eval_f32"` for single precision). Pass `size_t` counts as `BINARY-DOUBLE UNSIGNED BY VALUE`, `t` as `COMP-2 BY VALUE`, and `extrapolate` as `BINARY-LONG BY VALUE`. See `cobol/test/rational.cob` for a call with a check of the value (1e-11), the derivative (1e-9) and two invalid inputs. A function returns a status in `BINARY-LONG`; 0 is good. Read an error as shown above.

### barycentric_rational_derivative

**In plain words:** Gives the first derivative of the rational curve at one point. The unit is the unit of the values per unit of the knots.

**COBOL:** `CALL "rm_interp_barycentric_rational_derivative"` (and `"rm_interp_barycentric_rational_derivative_f32"` for single precision). Pass `size_t` counts as `BINARY-DOUBLE UNSIGNED BY VALUE`, `t` as `COMP-2 BY VALUE`, and `extrapolate` as `BINARY-LONG BY VALUE`. See `cobol/test/rational.cob` for a call with a check of the value (1e-11), the derivative (1e-9) and two invalid inputs. A function returns a status in `BINARY-LONG`; 0 is good. Read an error as shown above.

### floater_hormann

**In plain words:** Gives the value of the rational curve at one point in one call. You give a work array `w` of n numbers; the function fills it with the weights.

**COBOL:** `CALL "rm_interp_floater_hormann"` (and `"rm_interp_floater_hormann_f32"` for single precision). Pass `size_t` counts as `BINARY-DOUBLE UNSIGNED BY VALUE`, `t` as `COMP-2 BY VALUE`, and `extrapolate` as `BINARY-LONG BY VALUE`. See `cobol/test/rational.cob` for a call with a check of the value (1e-11), the derivative (1e-9) and two invalid inputs. A function returns a status in `BINARY-LONG`; 0 is good. Read an error as shown above.

Not in this language: Linear::new, Linear::value, Linear::derivative, PiecewiseCubic::new, PiecewiseCubic::value, PiecewiseCubic::derivative, PiecewiseCubic::second_derivative

## Release notes

- Floater-Hormann rational functions (`floater_hormann_weights`, `barycentric_rational_eval`, `barycentric_rational_derivative`, `floater_hormann`) are in COBOL, for `double` and `float`.
- 0.1.1: first release of the COBOL binding. It covers the same functions as the C library, except the two that take a struct by value.

## Source

The source folder is https://github.com/ricemath/ricemath-interp/tree/main/cobol .

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-interp/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-interp/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
