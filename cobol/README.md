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

Each function has a section below, in the order of the page `docs/pages/functions.md`. Each section gives the C name to use in `CALL`, the type of each argument, the inputs, the result and the errors.

Not callable from COBOL: `rm_interp_cubic_spline_slopes`, `rm_interp_influence_weights_cubic`, `rm_interp_cubic_u`, `rm_interp_cubic_u_cov`, `rm_interp_cubic_u_xq` and `rm_interp_covariance_between_cubic`, and their `_f32` forms. They take a struct (`rm_interp_end`) by value. All other functions of the C header can be called.

Types: a `const double *` or `double *` argument is a `COMP-2` table passed `BY REFERENCE` (the first item). A `size_t` is `BINARY-DOUBLE UNSIGNED BY VALUE`. An `int32_t` is `BINARY-LONG BY VALUE`. The `_f32` functions use `COMP-1` tables. For a scalar `float` by value, see "How to pass values".

`rm_interp_aaa_work_len`, `rm_interp_bspline_work_len` and `rm_interp_smoothing_spline_work_len` only give a buffer length; a COBOL program sets a fixed table size, as the test programs do.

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

### bspline_interpolate

**In plain words:** Fits a smooth curve of any degree 0 to 7 through your points and gives the knots and the coefficients of the curve.

**COBOL:** `CALL "rm_interp_bspline_interpolate"` (and `"rm_interp_bspline_interpolate_f32"` for single precision, with `COMP-1` in place of `COMP-2`). The arguments, in order:

- `x`: `COMP-2` table (first item), `BY REFERENCE`
- `y`: `COMP-2` table (first item), `BY REFERENCE`
- `n`: `BINARY-DOUBLE UNSIGNED`, `BY VALUE`
- `k`: `BINARY-DOUBLE UNSIGNED`, `BY VALUE`
- `t`: `COMP-2` table (first item), `BY REFERENCE`
- `nt`: `BINARY-DOUBLE UNSIGNED`, `BY VALUE`
- `c`: `COMP-2` table (first item), `BY REFERENCE`
- `nc`: `BINARY-DOUBLE UNSIGNED`, `BY VALUE`
- `work`: `COMP-2` table (first item), `BY REFERENCE`
- `nwork`: `BINARY-DOUBLE UNSIGNED`, `BY VALUE`
- `detail`: `RM-INTERP-ERROR-DETAIL` (copybook), `BY REFERENCE`, or a null pointer

The function returns a status in `BINARY-LONG` (use `RETURNING`); 0 is good. Read an error as shown above.

**Inputs:**
- `x`: the points, at least `k + 1`, finite, increasing; any unit.
- `y`: the known values, one for each point.
- `k`: the degree, 0 to 7.
- `t`: output, `n + k + 1` knots.
- `c`: output, `n` coefficients, in the unit of `y`.
- `work`: `bspline_work_len(n, k)` values.

**Result:** Nothing (`Ok`); `t` and `c` are filled.

**It fails when:** the data are wrong, `k` is above 7, a slice has the wrong length, or the system is singular.

### bspline_interpolate_end

**In plain words:** Like [bspline_interpolate](#bspline_interpolate), with the end rule of your choice: not-a-knot, natural or clamped.

**COBOL:** `CALL "rm_interp_bspline_interpolate_end"` (and `"rm_interp_bspline_interpolate_end_f32"` for single precision, with `COMP-1` in place of `COMP-2`). The arguments, in order:

- `x`: `COMP-2` table (first item), `BY REFERENCE`
- `y`: `COMP-2` table (first item), `BY REFERENCE`
- `n`: `BINARY-DOUBLE UNSIGNED`, `BY VALUE`
- `k`: `BINARY-DOUBLE UNSIGNED`, `BY VALUE`
- `end`: `BINARY-LONG`, `BY VALUE`
- `left`: `COMP-2` table (first item), `BY REFERENCE`
- `right`: `COMP-2` table (first item), `BY REFERENCE`
- `nend`: `BINARY-DOUBLE UNSIGNED`, `BY VALUE`
- `t`: `COMP-2` table (first item), `BY REFERENCE`
- `nt`: `BINARY-DOUBLE UNSIGNED`, `BY VALUE`
- `c`: `COMP-2` table (first item), `BY REFERENCE`
- `nc`: `BINARY-DOUBLE UNSIGNED`, `BY VALUE`
- `work`: `COMP-2` table (first item), `BY REFERENCE`
- `nwork`: `BINARY-DOUBLE UNSIGNED`, `BY VALUE`
- `detail`: `RM-INTERP-ERROR-DETAIL` (copybook), `BY REFERENCE`, or a null pointer

The function returns a status in `BINARY-LONG` (use `RETURNING`); 0 is good. Read an error as shown above.

**Inputs:**
- `x`, `y`, `k`, `work`: as for [bspline_interpolate](#bspline_interpolate).
- `end`: `BsplineEnd::NotAKnot`, `Natural` or `Clamped { left, right }`.
- `t`: output, `n + k + 1` knots (not-a-knot) or `n + 2k`.
- `c`: output, `n` or `n + k - 1` coefficients.

**Result:** Nothing (`Ok`); `t` and `c` are filled.

**It fails when:** as [bspline_interpolate](#bspline_interpolate), the degree is even with natural or clamped ends, or `left` or `right` has the wrong length.

### bspline_interpolate_knots

**In plain words:** Fits a curve through your points when you choose the knots.

**COBOL:** `CALL "rm_interp_bspline_interpolate_knots"` (and `"rm_interp_bspline_interpolate_knots_f32"` for single precision, with `COMP-1` in place of `COMP-2`). The arguments, in order:

- `t`: `COMP-2` table (first item), `BY REFERENCE`
- `nt`: `BINARY-DOUBLE UNSIGNED`, `BY VALUE`
- `x`: `COMP-2` table (first item), `BY REFERENCE`
- `y`: `COMP-2` table (first item), `BY REFERENCE`
- `n`: `BINARY-DOUBLE UNSIGNED`, `BY VALUE`
- `k`: `BINARY-DOUBLE UNSIGNED`, `BY VALUE`
- `c`: `COMP-2` table (first item), `BY REFERENCE`
- `nc`: `BINARY-DOUBLE UNSIGNED`, `BY VALUE`
- `work`: `COMP-2` table (first item), `BY REFERENCE`
- `nwork`: `BINARY-DOUBLE UNSIGNED`, `BY VALUE`
- `detail`: `RM-INTERP-ERROR-DETAIL` (copybook), `BY REFERENCE`, or a null pointer

The function returns a status in `BINARY-LONG` (use `RETURNING`); 0 is good. Read an error as shown above.

**Inputs:**
- `t`: the knots, `n + k + 1`, never decreasing.
- `x`, `y`: `n` points and values, `x` increasing inside `[t_k, t_n]`.
- `k`, `c` (output, `n`), `work`: as before.

**Result:** Nothing (`Ok`); `c` is filled.

**It fails when:** the knots or points are wrong, a slice has the wrong length, or the conditions fail.

### bspline_least_squares

**In plain words:** Fits a curve with the knots that you give to many noisy points, with no need to pass through them.

**COBOL:** `CALL "rm_interp_bspline_least_squares"` (and `"rm_interp_bspline_least_squares_f32"` for single precision, with `COMP-1` in place of `COMP-2`). The arguments, in order:

- `t`: `COMP-2` table (first item), `BY REFERENCE`
- `nt`: `BINARY-DOUBLE UNSIGNED`, `BY VALUE`
- `x`: `COMP-2` table (first item), `BY REFERENCE`
- `y`: `COMP-2` table (first item), `BY REFERENCE`
- `n`: `BINARY-DOUBLE UNSIGNED`, `BY VALUE`
- `k`: `BINARY-DOUBLE UNSIGNED`, `BY VALUE`
- `c`: `COMP-2` table (first item), `BY REFERENCE`
- `nc`: `BINARY-DOUBLE UNSIGNED`, `BY VALUE`
- `work`: `COMP-2` table (first item), `BY REFERENCE`
- `nwork`: `BINARY-DOUBLE UNSIGNED`, `BY VALUE`
- `detail`: `RM-INTERP-ERROR-DETAIL` (copybook), `BY REFERENCE`, or a null pointer

The function returns a status in `BINARY-LONG` (use `RETURNING`); 0 is good. Read an error as shown above.

**Inputs:**
- `t`: the knots; `x`, `y`: at least `n` points and values; `k`; `c` (output, `n`); `work`.

**Result:** Nothing (`Ok`); `c` is filled.

**It fails when:** there are fewer points than coefficients, the data are wrong or do not meet the Schoenberg-Whitney conditions.

### bspline_value

**In plain words:** Gives the value of a B-spline curve at a point.

**COBOL:** `CALL "rm_interp_bspline_value"` (and `"rm_interp_bspline_value_f32"` for single precision, with `COMP-1` in place of `COMP-2`). The arguments, in order:

- `t`: `COMP-2` table (first item), `BY REFERENCE`
- `nt`: `BINARY-DOUBLE UNSIGNED`, `BY VALUE`
- `c`: `COMP-2` table (first item), `BY REFERENCE`
- `nc`: `BINARY-DOUBLE UNSIGNED`, `BY VALUE`
- `k`: `BINARY-DOUBLE UNSIGNED`, `BY VALUE`
- `x`: `COMP-2`, `BY VALUE`
- `out`: `COMP-2` table (first item), `BY REFERENCE`
- `detail`: `RM-INTERP-ERROR-DETAIL` (copybook), `BY REFERENCE`, or a null pointer

The function returns a status in `BINARY-LONG` (use `RETURNING`); 0 is good. Read an error as shown above.

**Inputs:**
- `t`: the knots, `n + k + 1`, never decreasing.
- `c`: `n` coefficients.
- `k`: the degree, 0 to 7.
- `x`: the point, inside `[t_k, t_n]`.

**Result:** The value, in the unit of `c`.

**It fails when:** the knots, the coefficients or the point are wrong, or the point is outside the knots.

### bspline_derivative

**In plain words:** Gives the value or a derivative of any order of a B-spline curve, and can go outside the knots.

**COBOL:** `CALL "rm_interp_bspline_derivative"` (and `"rm_interp_bspline_derivative_f32"` for single precision, with `COMP-1` in place of `COMP-2`). The arguments, in order:

- `t`: `COMP-2` table (first item), `BY REFERENCE`
- `nt`: `BINARY-DOUBLE UNSIGNED`, `BY VALUE`
- `c`: `COMP-2` table (first item), `BY REFERENCE`
- `nc`: `BINARY-DOUBLE UNSIGNED`, `BY VALUE`
- `k`: `BINARY-DOUBLE UNSIGNED`, `BY VALUE`
- `x`: `COMP-2`, `BY VALUE`
- `order`: `BINARY-DOUBLE UNSIGNED`, `BY VALUE`
- `extrapolate`: `BINARY-LONG`, `BY VALUE`
- `out`: `COMP-2` table (first item), `BY REFERENCE`
- `detail`: `RM-INTERP-ERROR-DETAIL` (copybook), `BY REFERENCE`, or a null pointer

The function returns a status in `BINARY-LONG` (use `RETURNING`); 0 is good. Read an error as shown above.

**Inputs:**
- `t`, `c`, `k`, `x`: as for [bspline_value](#bspline_value).
- `order`: the order of the derivative.
- `ext`: `Extrapolate::Error` or `EndPiece`.

**Result:** The derivative, in the unit of `c` divided by the unit of `x` to the power `order`.

**It fails when:** as [bspline_value](#bspline_value); the point is outside only with `Extrapolate::Error`.

### bspline_integral

**In plain words:** Gives the area under a B-spline curve between two points.

**COBOL:** `CALL "rm_interp_bspline_integral"` (and `"rm_interp_bspline_integral_f32"` for single precision, with `COMP-1` in place of `COMP-2`). The arguments, in order:

- `t`: `COMP-2` table (first item), `BY REFERENCE`
- `nt`: `BINARY-DOUBLE UNSIGNED`, `BY VALUE`
- `c`: `COMP-2` table (first item), `BY REFERENCE`
- `nc`: `BINARY-DOUBLE UNSIGNED`, `BY VALUE`
- `k`: `BINARY-DOUBLE UNSIGNED`, `BY VALUE`
- `a`: `COMP-2`, `BY VALUE`
- `b`: `COMP-2`, `BY VALUE`
- `out`: `COMP-2` table (first item), `BY REFERENCE`
- `detail`: `RM-INTERP-ERROR-DETAIL` (copybook), `BY REFERENCE`, or a null pointer

The function returns a status in `BINARY-LONG` (use `RETURNING`); 0 is good. Read an error as shown above.

**Inputs:**
- `t`, `c`, `k`: as for [bspline_value](#bspline_value).
- `a`, `b`: the limits, inside `[t_k, t_n]`.

**Result:** The integral, in the unit of `c` times the unit of `x`.

**It fails when:** the knots, the coefficients or a limit are wrong, or a limit is outside the knots.

### bspline_insert_knot

**In plain words:** Adds one knot to a curve without changing the curve.

**COBOL:** `CALL "rm_interp_bspline_insert_knot"` (and `"rm_interp_bspline_insert_knot_f32"` for single precision, with `COMP-1` in place of `COMP-2`). The arguments, in order:

- `t`: `COMP-2` table (first item), `BY REFERENCE`
- `nt`: `BINARY-DOUBLE UNSIGNED`, `BY VALUE`
- `c`: `COMP-2` table (first item), `BY REFERENCE`
- `nc`: `BINARY-DOUBLE UNSIGNED`, `BY VALUE`
- `k`: `BINARY-DOUBLE UNSIGNED`, `BY VALUE`
- `x`: `COMP-2`, `BY VALUE`
- `t_out`: `COMP-2` table (first item), `BY REFERENCE`
- `nt_out`: `BINARY-DOUBLE UNSIGNED`, `BY VALUE`
- `c_out`: `COMP-2` table (first item), `BY REFERENCE`
- `nc_out`: `BINARY-DOUBLE UNSIGNED`, `BY VALUE`
- `detail`: `RM-INTERP-ERROR-DETAIL` (copybook), `BY REFERENCE`, or a null pointer

The function returns a status in `BINARY-LONG` (use `RETURNING`); 0 is good. Read an error as shown above.

**Inputs:**
- `t`, `c`, `k`: the curve.
- `x`: the new knot, inside `[t_k, t_n]`, at most `k` times in `t` already.
- `t_out`, `c_out`: outputs, one longer than `t` and `c`.

**Result:** Nothing (`Ok`); `t_out` and `c_out` are filled.

**It fails when:** an input is wrong, a length is wrong, or the knot occurs `k + 1` times already.

### bspline_basis

**In plain words:** Gives the `k + 1` basis functions that are not zero at a point.

**COBOL:** `CALL "rm_interp_bspline_basis"` (and `"rm_interp_bspline_basis_f32"` for single precision, with `COMP-1` in place of `COMP-2`). The arguments, in order:

- `t`: `COMP-2` table (first item), `BY REFERENCE`
- `nt`: `BINARY-DOUBLE UNSIGNED`, `BY VALUE`
- `k`: `BINARY-DOUBLE UNSIGNED`, `BY VALUE`
- `x`: `COMP-2`, `BY VALUE`
- `out`: `COMP-2` table (first item), `BY REFERENCE`
- `nout`: `BINARY-DOUBLE UNSIGNED`, `BY VALUE`
- `span`: `BINARY-DOUBLE UNSIGNED` item, `BY REFERENCE`
- `detail`: `RM-INTERP-ERROR-DETAIL` (copybook), `BY REFERENCE`, or a null pointer

The function returns a status in `BINARY-LONG` (use `RETURNING`); 0 is good. Read an error as shown above.

**Inputs:**
- `t`, `k`, `x`: as for [bspline_value](#bspline_value).
- `out`: at least `k + 1` values (output).

**Result:** The span index.

**It fails when:** the knots or the point are wrong, the point is outside, or `out` is too short.

### bspline_basis_derivs

**In plain words:** Gives the derivatives of the basis functions that are not zero at a point.

**COBOL:** `CALL "rm_interp_bspline_basis_derivs"` (and `"rm_interp_bspline_basis_derivs_f32"` for single precision, with `COMP-1` in place of `COMP-2`). The arguments, in order:

- `t`: `COMP-2` table (first item), `BY REFERENCE`
- `nt`: `BINARY-DOUBLE UNSIGNED`, `BY VALUE`
- `k`: `BINARY-DOUBLE UNSIGNED`, `BY VALUE`
- `x`: `COMP-2`, `BY VALUE`
- `order`: `BINARY-DOUBLE UNSIGNED`, `BY VALUE`
- `out`: `COMP-2` table (first item), `BY REFERENCE`
- `nout`: `BINARY-DOUBLE UNSIGNED`, `BY VALUE`
- `span`: `BINARY-DOUBLE UNSIGNED` item, `BY REFERENCE`
- `detail`: `RM-INTERP-ERROR-DETAIL` (copybook), `BY REFERENCE`, or a null pointer

The function returns a status in `BINARY-LONG` (use `RETURNING`); 0 is good. Read an error as shown above.

**Inputs:**
- `t`, `k`, `x`: as for [bspline_basis](#bspline_basis).
- `order`: 0 to `k`.
- `out`: `(order + 1)(k + 1)` values (output).

**Result:** The span index.

**It fails when:** as [bspline_basis](#bspline_basis), or `order` is above `k`.

### bspline_work_len

**In plain words:** Tells how long the work buffer of the fitting functions must be.

**COBOL:** `CALL "rm_interp_bspline_work_len"`. The arguments, in order:

- `n_coef`: `BINARY-DOUBLE UNSIGNED`, `BY VALUE`
- `k`: `BINARY-DOUBLE UNSIGNED`, `BY VALUE`

The function returns the length as a `BINARY-DOUBLE UNSIGNED` (use `RETURNING`). It has no status.

**Inputs:**
- `n_coef`: the number of coefficients; `k`: the degree.

**Result:** The length.

**It fails when:** it never fails.

### smoothing_spline_lambda

**In plain words:** Fits a smooth curve to noisy points for a smoothing number `lambda` that you give.

**COBOL:** `CALL "rm_interp_smoothing_spline_lambda"` (and `"rm_interp_smoothing_spline_lambda_f32"` for single precision, with `COMP-1` in place of `COMP-2`). The arguments, in order:

- `x`: `COMP-2` table (first item), `BY REFERENCE`
- `y`: `COMP-2` table (first item), `BY REFERENCE`
- `w`: `COMP-2` table (first item), `BY REFERENCE`
- `n`: `BINARY-DOUBLE UNSIGNED`, `BY VALUE`
- `lambda`: `COMP-2`, `BY VALUE`
- `fit`: `COMP-2` table (first item), `BY REFERENCE`
- `slopes`: `COMP-2` table (first item), `BY REFERENCE`
- `work`: `COMP-2` table (first item), `BY REFERENCE`
- `nwork`: `BINARY-DOUBLE UNSIGNED`, `BY VALUE`
- `info`: `COMP-2` table (first item), `BY REFERENCE`
- `detail`: `RM-INTERP-ERROR-DETAIL` (copybook), `BY REFERENCE`, or a null pointer

The function returns a status in `BINARY-LONG` (use `RETURNING`); 0 is good. Read an error as shown above.

**Inputs:**
- `x`: the points, strictly increasing, at least 3.
- `y`: the values, in any unit.
- `w`: `None` for equal weights, or one weight above 0 for each point (for example 1 over the variance).
- `lambda`: 0 or more, in the unit of `x` cubed per weight.
- `fit`, `slopes` (output): the fitted values and the slopes at the points.
- `work`: at least `smoothing_spline_work_len(n)` values.

**Result:** `lambda`, the effective degrees of freedom `edf` (between 2 and `n`) and the weighted squared error `sse`, read with `.lambda()`, `.edf()` and `.sse()`.

**It fails when:** there are fewer than 3 points, the points are not in order or not finite, a length is wrong, a weight is 0 or less, `lambda` is negative or not finite, the work buffer is too short, or the number is too large for the number type.

### smoothing_spline_sse

**In plain words:** Fits a smooth curve whose squared error from the points is a size that you give.

**COBOL:** `CALL "rm_interp_smoothing_spline_sse"` (and `"rm_interp_smoothing_spline_sse_f32"` for single precision, with `COMP-1` in place of `COMP-2`). The arguments, in order:

- `x`: `COMP-2` table (first item), `BY REFERENCE`
- `y`: `COMP-2` table (first item), `BY REFERENCE`
- `w`: `COMP-2` table (first item), `BY REFERENCE`
- `n`: `BINARY-DOUBLE UNSIGNED`, `BY VALUE`
- `target`: `COMP-2`, `BY VALUE`
- `fit`: `COMP-2` table (first item), `BY REFERENCE`
- `slopes`: `COMP-2` table (first item), `BY REFERENCE`
- `work`: `COMP-2` table (first item), `BY REFERENCE`
- `nwork`: `BINARY-DOUBLE UNSIGNED`, `BY VALUE`
- `info`: `COMP-2` table (first item), `BY REFERENCE`
- `detail`: `RM-INTERP-ERROR-DETAIL` (copybook), `BY REFERENCE`, or a null pointer

The function returns a status in `BINARY-LONG` (use `RETURNING`); 0 is good. Read an error as shown above.

**Inputs:**
- The same as [smoothing_spline_lambda](#smoothing_spline_lambda), but `target` instead of `lambda`: the weighted squared error, above 0 and below that of the least-squares line.

**Result:** The same as [smoothing_spline_lambda](#smoothing_spline_lambda); `sse` equals `target` to about 9 digits.

**It fails when:** the same as [smoothing_spline_lambda](#smoothing_spline_lambda), or `target` is 0 or less, not finite, as large as the error of a straight line, or smaller than the error at the smallest `lambda` of the search.

### smoothing_spline_gcv

**In plain words:** Fits a smooth curve and picks the smoothing number `lambda` for you from the data.

**COBOL:** `CALL "rm_interp_smoothing_spline_gcv"` (and `"rm_interp_smoothing_spline_gcv_f32"` for single precision, with `COMP-1` in place of `COMP-2`). The arguments, in order:

- `x`: `COMP-2` table (first item), `BY REFERENCE`
- `y`: `COMP-2` table (first item), `BY REFERENCE`
- `w`: `COMP-2` table (first item), `BY REFERENCE`
- `n`: `BINARY-DOUBLE UNSIGNED`, `BY VALUE`
- `ignored`: `COMP-2`, `BY VALUE`
- `fit`: `COMP-2` table (first item), `BY REFERENCE`
- `slopes`: `COMP-2` table (first item), `BY REFERENCE`
- `work`: `COMP-2` table (first item), `BY REFERENCE`
- `nwork`: `BINARY-DOUBLE UNSIGNED`, `BY VALUE`
- `info`: `COMP-2` table (first item), `BY REFERENCE`
- `detail`: `RM-INTERP-ERROR-DETAIL` (copybook), `BY REFERENCE`, or a null pointer

The function returns a status in `BINARY-LONG` (use `RETURNING`); 0 is good. Read an error as shown above.

**Inputs:**
- The same as [smoothing_spline_lambda](#smoothing_spline_lambda) without `lambda`.

**Result:** The same as [smoothing_spline_lambda](#smoothing_spline_lambda), with the `lambda` found.

**It fails when:** the same as [smoothing_spline_lambda](#smoothing_spline_lambda), apart from `lambda`.

### smoothing_spline_work_len

**In plain words:** Tells you how long the work buffer of the smoothing splines must be.

**COBOL:** `CALL "rm_interp_smoothing_spline_work_len"`. The arguments, in order:

- `n`: `BINARY-DOUBLE UNSIGNED`, `BY VALUE`

The function returns the length as a `BINARY-DOUBLE UNSIGNED` (use `RETURNING`). It has no status.

**Inputs:**
- `n`: the number of points.

**Result:** The length, a count.

**It fails when:** it never fails.

### bilinear

**In plain words:** Tells you the height of a surface at one point when you know the heights on a grid. It is simple and fast, and the surface has creases.

**COBOL:** `CALL "rm_interp_bilinear"` (and `"rm_interp_bilinear_f32"` for single precision). See `cobol/copybooks/ricemath-structs.cpy` for the structs and `cobol/test/replay.cob` for a call. A function returns a status in `BINARY-LONG`; 0 is good. Read an error as shown above.

### bicubic_slopes

**In plain words:** Makes the slopes that `bicubic` needs. Call it once for each grid.

**COBOL:** `CALL "rm_interp_bicubic_slopes"` (and `"rm_interp_bicubic_slopes_f32"` for single precision). See `cobol/copybooks/ricemath-structs.cpy` for the structs and `cobol/test/replay.cob` for a call. A function returns a status in `BINARY-LONG`; 0 is good. Read an error as shown above.

### bicubic

**In plain words:** Tells you the height of a smooth surface at one point when you know the heights on a grid. Use it when a surface with creases is not good enough.

**COBOL:** `CALL "rm_interp_bicubic"` (and `"rm_interp_bicubic_f32"` for single precision). See `cobol/copybooks/ricemath-structs.cpy` for the structs and `cobol/test/replay.cob` for a call. A function returns a status in `BINARY-LONG`; 0 is good. Read an error as shown above.

### linear_nd

**In plain words:** Tells you the value of a table with 1 to 8 axes at one point, with straight-line steps.

**COBOL:** `CALL "rm_interp_linear_nd"` (and `"rm_interp_linear_nd_f32"` for single precision, with `COMP-1` in place of `COMP-2`). The arguments, in order:

- `axes`: `COMP-2` table (first item), `BY REFERENCE`
- `axis_len`: `BINARY-DOUBLE UNSIGNED` table (first item), `BY REFERENCE`
- `ndim`: `BINARY-DOUBLE UNSIGNED`, `BY VALUE`
- `z`: `COMP-2` table (first item), `BY REFERENCE`
- `nz`: `BINARY-DOUBLE UNSIGNED`, `BY VALUE`
- `p`: `COMP-2` table (first item), `BY REFERENCE`
- `np`: `BINARY-DOUBLE UNSIGNED`, `BY VALUE`
- `outside`: `BINARY-LONG`, `BY VALUE`
- `out`: `COMP-2` table (first item), `BY REFERENCE`
- `detail`: `RM-INTERP-ERROR-DETAIL` (copybook), `BY REFERENCE`, or a null pointer

The function returns a status in `BINARY-LONG` (use `RETURNING`); 0 is good. Read an error as shown above.

**Inputs:**
- `axes`: one list of knots for each axis (1 to 8 axes), each with at least 2 finite, increasing knots; any unit.
- `z`: the values, one for each grid point, all finite. The last axis varies fastest: with 3 axes, `z[(i * n1 + j) * n2 + k]` is the value at `(axes[0][i], axes[1][j], axes[2][k])`.
- `p`: the point, one coordinate for each axis, finite.
- `outside`: what to do for a point outside the grid: `Outside::Error` (give an error), `Outside::Edge` (use the edge value) or `Outside::Extend` (continue the end cell).

**Result:** One number: the value, in the unit of `z`.

**It fails when:** the number of axes is not 1 to 8, `axes` or `z` is wrong, `p` has the wrong length or is not finite, `p` is outside the grid and the rule is `Outside::Error`, or the result is too large for the number type.

### linear_nd_grad

**In plain words:** The same as `linear_nd`, and it also gives the slope along each axis.

**COBOL:** `CALL "rm_interp_linear_nd_grad"` (and `"rm_interp_linear_nd_grad_f32"` for single precision, with `COMP-1` in place of `COMP-2`). The arguments, in order:

- `axes`: `COMP-2` table (first item), `BY REFERENCE`
- `axis_len`: `BINARY-DOUBLE UNSIGNED` table (first item), `BY REFERENCE`
- `ndim`: `BINARY-DOUBLE UNSIGNED`, `BY VALUE`
- `z`: `COMP-2` table (first item), `BY REFERENCE`
- `nz`: `BINARY-DOUBLE UNSIGNED`, `BY VALUE`
- `p`: `COMP-2` table (first item), `BY REFERENCE`
- `np`: `BINARY-DOUBLE UNSIGNED`, `BY VALUE`
- `outside`: `BINARY-LONG`, `BY VALUE`
- `out`: `COMP-2` table (first item), `BY REFERENCE`
- `grad`: `COMP-2` table (first item), `BY REFERENCE`
- `ngrad`: `BINARY-DOUBLE UNSIGNED`, `BY VALUE`
- `detail`: `RM-INTERP-ERROR-DETAIL` (copybook), `BY REFERENCE`, or a null pointer

The function returns a status in `BINARY-LONG` (use `RETURNING`); 0 is good. Read an error as shown above.

**Inputs:**
- `axes`: one list of knots for each axis (1 to 8 axes), each with at least 2 finite, increasing knots; any unit.
- `z`: the values, one for each grid point, all finite. The last axis varies fastest: with 3 axes, `z[(i * n1 + j) * n2 + k]` is the value at `(axes[0][i], axes[1][j], axes[2][k])`.
- `p`: the point, one coordinate for each axis, finite.
- `outside`: what to do for a point outside the grid: `Outside::Error` (give an error), `Outside::Edge` (use the edge value) or `Outside::Extend` (continue the end cell).
- `grad`: the output, one number for each axis.

**Result:** The value. The slopes are in `grad`, in the unit of `z` per unit of the axis.

**It fails when:** `grad` has the wrong length, or `axes` or `z` is wrong, `p` has the wrong length or is not finite, `p` is outside the grid and the rule is `Outside::Error`, or the result is too large for the number type.

### linear3

**In plain words:** Tells you the value of a 3-D table at one point, with the three slopes.

**COBOL:** `CALL "rm_interp_linear3"` (and `"rm_interp_linear3_f32"` for single precision, with `COMP-1` in place of `COMP-2`). The arguments, in order:

- `x`: `COMP-2` table (first item), `BY REFERENCE`
- `nx`: `BINARY-DOUBLE UNSIGNED`, `BY VALUE`
- `y`: `COMP-2` table (first item), `BY REFERENCE`
- `ny`: `BINARY-DOUBLE UNSIGNED`, `BY VALUE`
- `w`: `COMP-2` table (first item), `BY REFERENCE`
- `nw`: `BINARY-DOUBLE UNSIGNED`, `BY VALUE`
- `z`: `COMP-2` table (first item), `BY REFERENCE`
- `nz`: `BINARY-DOUBLE UNSIGNED`, `BY VALUE`
- `p`: `COMP-2` table (first item), `BY REFERENCE`
- `outside`: `BINARY-LONG`, `BY VALUE`
- `out`: `COMP-2` table (first item), `BY REFERENCE`
- `detail`: `RM-INTERP-ERROR-DETAIL` (copybook), `BY REFERENCE`, or a null pointer

The function returns a status in `BINARY-LONG` (use `RETURNING`); 0 is good. Read an error as shown above.

**Inputs:**
- `x`, `y`, `w`: the knots of the three axes.
- `z`: the values, one for each grid point, all finite. The last axis varies fastest: with 3 axes, `z[(i * n1 + j) * n2 + k]` is the value at `(axes[0][i], axes[1][j], axes[2][k])`.
- `p`: the point `[x, y, w]`.
- `outside`: what to do for a point outside the grid: `Outside::Error` (give an error), `Outside::Edge` (use the edge value) or `Outside::Extend` (continue the end cell).

**Result:** Four numbers: the value, then the slopes along `x`, `y` and `w`.

**It fails when:** `axes` or `z` is wrong, `p` has the wrong length or is not finite, `p` is outside the grid and the rule is `Outside::Error`, or the result is too large for the number type.

### nearest_nd

**In plain words:** Gives the value of the grid point that is nearest to your point.

**COBOL:** `CALL "rm_interp_nearest_nd"` (and `"rm_interp_nearest_nd_f32"` for single precision, with `COMP-1` in place of `COMP-2`). The arguments, in order:

- `axes`: `COMP-2` table (first item), `BY REFERENCE`
- `axis_len`: `BINARY-DOUBLE UNSIGNED` table (first item), `BY REFERENCE`
- `ndim`: `BINARY-DOUBLE UNSIGNED`, `BY VALUE`
- `z`: `COMP-2` table (first item), `BY REFERENCE`
- `nz`: `BINARY-DOUBLE UNSIGNED`, `BY VALUE`
- `p`: `COMP-2` table (first item), `BY REFERENCE`
- `np`: `BINARY-DOUBLE UNSIGNED`, `BY VALUE`
- `outside`: `BINARY-LONG`, `BY VALUE`
- `out`: `COMP-2` table (first item), `BY REFERENCE`
- `detail`: `RM-INTERP-ERROR-DETAIL` (copybook), `BY REFERENCE`, or a null pointer

The function returns a status in `BINARY-LONG` (use `RETURNING`); 0 is good. Read an error as shown above.

**Inputs:**
- `axes`: one list of knots for each axis (1 to 8 axes), each with at least 2 finite, increasing knots; any unit.
- `z`: the values, one for each grid point, all finite. The last axis varies fastest: with 3 axes, `z[(i * n1 + j) * n2 + k]` is the value at `(axes[0][i], axes[1][j], axes[2][k])`.
- `p`: the point, one coordinate for each axis, finite.
- `outside`: what to do for a point outside the grid: `Outside::Error` (give an error), `Outside::Edge` (use the edge value) or `Outside::Extend` (continue the end cell). With `Edge` and `Extend` the edge knot is used.

**Result:** One number: a value of `z`.

**It fails when:** the number of axes is not 1 to 8, `axes` or `z` is wrong, `p` has the wrong length or is not finite, `p` is outside the grid and the rule is `Outside::Error`, or the result is too large for the number type.

### tricubic_slopes_len

**In plain words:** Tells you how long the `slopes` buffer of `tricubic_slopes` must be.

**COBOL:** `CALL "rm_interp_tricubic_slopes_len"`. The arguments, in order:

- `nx`: `BINARY-DOUBLE UNSIGNED`, `BY VALUE`
- `ny`: `BINARY-DOUBLE UNSIGNED`, `BY VALUE`
- `nw`: `BINARY-DOUBLE UNSIGNED`, `BY VALUE`

The function returns the length as a `BINARY-DOUBLE UNSIGNED` (use `RETURNING`). It has no status.

**Inputs:**
- `nx`, `ny`, `nw`: the number of knots on each axis.

**Result:** The length.

**It fails when:** It does not fail.

### tricubic_slopes

**In plain words:** Makes the slopes that `tricubic` needs. Call it once for each grid.

**COBOL:** `CALL "rm_interp_tricubic_slopes"` (and `"rm_interp_tricubic_slopes_f32"` for single precision, with `COMP-1` in place of `COMP-2`). The arguments, in order:

- `x`: `COMP-2` table (first item), `BY REFERENCE`
- `nx`: `BINARY-DOUBLE UNSIGNED`, `BY VALUE`
- `y`: `COMP-2` table (first item), `BY REFERENCE`
- `ny`: `BINARY-DOUBLE UNSIGNED`, `BY VALUE`
- `w`: `COMP-2` table (first item), `BY REFERENCE`
- `nw`: `BINARY-DOUBLE UNSIGNED`, `BY VALUE`
- `z`: `COMP-2` table (first item), `BY REFERENCE`
- `nz`: `BINARY-DOUBLE UNSIGNED`, `BY VALUE`
- `work`: `COMP-2` table (first item), `BY REFERENCE`
- `nwork`: `BINARY-DOUBLE UNSIGNED`, `BY VALUE`
- `slopes`: `COMP-2` table (first item), `BY REFERENCE`
- `nslopes`: `BINARY-DOUBLE UNSIGNED`, `BY VALUE`
- `detail`: `RM-INTERP-ERROR-DETAIL` (copybook), `BY REFERENCE`, or a null pointer

The function returns a status in `BINARY-LONG` (use `RETURNING`); 0 is good. Read an error as shown above.

**Inputs:**
- `x`, `y`, `w`: the knots of the three axes, at least 2 each.
- `z`: the values, one for each grid point, all finite. The last axis varies fastest: with 3 axes, `z[(i * n1 + j) * n2 + k]` is the value at `(axes[0][i], axes[1][j], axes[2][k])`.
- `work`: a buffer, at least 3 times the longest axis.
- `slopes`: the output, exactly `tricubic_slopes_len(nx, ny, nw)` numbers, 7 blocks in the order above.

**Result:** Nothing (`Ok`); the slopes are in `slopes`.

**It fails when:** an axis or `z` is wrong, `work` is too short, `slopes` has the wrong length, or a slope is too large for the number type.

### tricubic

**In plain words:** Tells you the value of a smooth 3-D function at one point, with the three slopes.

**COBOL:** `CALL "rm_interp_tricubic"` (and `"rm_interp_tricubic_f32"` for single precision, with `COMP-1` in place of `COMP-2`). The arguments, in order:

- `x`: `COMP-2` table (first item), `BY REFERENCE`
- `nx`: `BINARY-DOUBLE UNSIGNED`, `BY VALUE`
- `y`: `COMP-2` table (first item), `BY REFERENCE`
- `ny`: `BINARY-DOUBLE UNSIGNED`, `BY VALUE`
- `w`: `COMP-2` table (first item), `BY REFERENCE`
- `nw`: `BINARY-DOUBLE UNSIGNED`, `BY VALUE`
- `z`: `COMP-2` table (first item), `BY REFERENCE`
- `nz`: `BINARY-DOUBLE UNSIGNED`, `BY VALUE`
- `slopes`: `COMP-2` table (first item), `BY REFERENCE`
- `nslopes`: `BINARY-DOUBLE UNSIGNED`, `BY VALUE`
- `p`: `COMP-2` table (first item), `BY REFERENCE`
- `outside`: `BINARY-LONG`, `BY VALUE`
- `out`: `COMP-2` table (first item), `BY REFERENCE`
- `detail`: `RM-INTERP-ERROR-DETAIL` (copybook), `BY REFERENCE`, or a null pointer

The function returns a status in `BINARY-LONG` (use `RETURNING`); 0 is good. Read an error as shown above.

**Inputs:**
- `x`, `y`, `w`: the knots of the three axes.
- `z`: the values, one for each grid point, all finite. The last axis varies fastest: with 3 axes, `z[(i * n1 + j) * n2 + k]` is the value at `(axes[0][i], axes[1][j], axes[2][k])`.
- `slopes`: the numbers made by `tricubic_slopes` for the same grid.
- `p`: the point `[x, y, w]`.
- `outside`: what to do for a point outside the grid: `Outside::Error` (give an error), `Outside::Edge` (use the edge value) or `Outside::Extend` (continue the end cell).

**Result:** Four numbers: the value, then the slopes along `x`, `y` and `w`.

**It fails when:** `axes` or `z` is wrong, `p` has the wrong length or is not finite, `p` is outside the grid and the rule is `Outside::Error`, or the result is too large for the number type. It also fails when `slopes` has the wrong length.

### rbf_tail_len

**In plain words:** Tells you how many extra terms (a flat or tilted plane) the kernel adds after the point weights.

**COBOL:** `CALL "rm_interp_rbf_tail_len"`. The arguments, in order:

- `kernel`: `BINARY-LONG`, `BY VALUE`
- `dim`: `BINARY-DOUBLE UNSIGNED`, `BY VALUE`

The function returns the length as a `BINARY-DOUBLE UNSIGNED` (use `RETURNING`). It has no status.

**Inputs:**
- `kernel`: the kernel.
- `dim`: the number of dimensions, 1, 2 or 3.

**Result:** A count: `dim + 1` for `ThinPlate` and `Cubic`, 1 for `Multiquadric`, 0 for `Gaussian`.

**It fails when:** It never fails; `rbf_fit` rejects a bad `dim`.

### rbf_coef_len

**In plain words:** Tells you how long the `coef` slice must be for `n` points.

**COBOL:** `CALL "rm_interp_rbf_coef_len"`. The arguments, in order:

- `kernel`: `BINARY-LONG`, `BY VALUE`
- `dim`: `BINARY-DOUBLE UNSIGNED`, `BY VALUE`
- `n`: `BINARY-DOUBLE UNSIGNED`, `BY VALUE`

The function returns the length as a `BINARY-DOUBLE UNSIGNED` (use `RETURNING`). It has no status.

**Inputs:**
- `kernel`, `dim`: as above.
- `n`: the number of points.

**Result:** A count of numbers: `n` plus the tail length.

**It fails when:** It never fails.

### rbf_work_len

**In plain words:** Tells you how long the `work` slice must be for the fit.

**COBOL:** `CALL "rm_interp_rbf_work_len"`. The arguments, in order:

- `kernel`: `BINARY-LONG`, `BY VALUE`
- `dim`: `BINARY-DOUBLE UNSIGNED`, `BY VALUE`
- `n`: `BINARY-DOUBLE UNSIGNED`, `BY VALUE`

The function returns the length as a `BINARY-DOUBLE UNSIGNED` (use `RETURNING`). It has no status.

**Inputs:**
- `kernel`, `dim`, `n`: as above.

**Result:** A count of numbers: the square of `rbf_coef_len`. It stops at the largest `usize` for a huge `n`.

**It fails when:** It never fails.

### rbf_fit

**In plain words:** Fits a smooth surface to scattered points and stores its numbers in `coef`.

**COBOL:** `CALL "rm_interp_rbf_fit"` (and `"rm_interp_rbf_fit_f32"` for single precision, with `COMP-1` in place of `COMP-2`). The arguments, in order:

- `kernel`: `BINARY-LONG`, `BY VALUE`
- `dim`: `BINARY-DOUBLE UNSIGNED`, `BY VALUE`
- `pts`: `COMP-2` table (first item), `BY REFERENCE`
- `y`: `COMP-2` table (first item), `BY REFERENCE`
- `n`: `BINARY-DOUBLE UNSIGNED`, `BY VALUE`
- `shape`: `COMP-2`, `BY VALUE`
- `smoothing`: `COMP-2`, `BY VALUE`
- `work`: `COMP-2` table (first item), `BY REFERENCE`
- `nwork`: `BINARY-DOUBLE UNSIGNED`, `BY VALUE`
- `coef`: `COMP-2` table (first item), `BY REFERENCE`
- `ncoef`: `BINARY-DOUBLE UNSIGNED`, `BY VALUE`
- `cond`: `COMP-2` table (first item), `BY REFERENCE`
- `detail`: `RM-INTERP-ERROR-DETAIL` (copybook), `BY REFERENCE`, or a null pointer

The function returns a status in `BINARY-LONG` (use `RETURNING`); 0 is good. Read an error as shown above.

**Inputs:**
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

### rbf_value

**In plain words:** Tells you the value of a fitted surface at one point.

**COBOL:** `CALL "rm_interp_rbf_value"` (and `"rm_interp_rbf_value_f32"` for single precision, with `COMP-1` in place of `COMP-2`). The arguments, in order:

- `kernel`: `BINARY-LONG`, `BY VALUE`
- `dim`: `BINARY-DOUBLE UNSIGNED`, `BY VALUE`
- `pts`: `COMP-2` table (first item), `BY REFERENCE`
- `n`: `BINARY-DOUBLE UNSIGNED`, `BY VALUE`
- `coef`: `COMP-2` table (first item), `BY REFERENCE`
- `ncoef`: `BINARY-DOUBLE UNSIGNED`, `BY VALUE`
- `shape`: `COMP-2`, `BY VALUE`
- `p`: `COMP-2` table (first item), `BY REFERENCE`
- `out`: `COMP-2` table (first item), `BY REFERENCE`
- `detail`: `RM-INTERP-ERROR-DETAIL` (copybook), `BY REFERENCE`, or a null pointer

The function returns a status in `BINARY-LONG` (use `RETURNING`); 0 is good. Read an error as shown above.

**Inputs:**
- `kernel`, `dim`, `pts`, `shape`: the same as for `rbf_fit`.
- `coef`: the numbers that `rbf_fit` made.
- `p`: the point, `dim` numbers.

**Result:** One number, in the unit of `y`. Outside the points the surface is extended and can be far from the truth.

**It fails when:** `dim`, `shape`, `p` or `coef` is wrong, a number is not finite, or the result is too large for the number type.

### idw_value

**In plain words:** Tells you a value between scattered points by averaging them, near points counting more.

**COBOL:** `CALL "rm_interp_idw_value"` (and `"rm_interp_idw_value_f32"` for single precision, with `COMP-1` in place of `COMP-2`). The arguments, in order:

- `dim`: `BINARY-DOUBLE UNSIGNED`, `BY VALUE`
- `pts`: `COMP-2` table (first item), `BY REFERENCE`
- `y`: `COMP-2` table (first item), `BY REFERENCE`
- `n`: `BINARY-DOUBLE UNSIGNED`, `BY VALUE`
- `power`: `BINARY-LONG UNSIGNED`, `BY VALUE`
- `p`: `COMP-2` table (first item), `BY REFERENCE`
- `out`: `COMP-2` table (first item), `BY REFERENCE`
- `detail`: `RM-INTERP-ERROR-DETAIL` (copybook), `BY REFERENCE`, or a null pointer

The function returns a status in `BINARY-LONG` (use `RETURNING`); 0 is good. Read an error as shown above.

**Inputs:**
- `dim`: 1, 2 or 3.
- `pts`, `y`: the points and values.
- `power`: a whole number of 1 or more; 2 is usual.
- `p`: the point.

**Result:** One number between the smallest and the largest `y`. At a data point it is that value.

**It fails when:** `dim`, `power` or `p` is wrong, there is no point, a number is not finite, or a slice has the wrong length.

### influence_weights_linear

**In plain words:** Tells you how much each table point counts in a linearly interpolated value.

**COBOL:** `CALL "rm_interp_influence_weights_linear"` (and `"rm_interp_influence_weights_linear_f32"` for single precision, with `COMP-1` in place of `COMP-2`). The arguments, in order:

- `x`: `COMP-2` table (first item), `BY REFERENCE`
- `n_x`: `BINARY-DOUBLE UNSIGNED`, `BY VALUE`
- `xq`: `COMP-2`, `BY VALUE`
- `out`: `COMP-2` table (first item), `BY REFERENCE`
- `n_out`: `BINARY-DOUBLE UNSIGNED`, `BY VALUE`
- `detail`: `RM-INTERP-ERROR-DETAIL` (copybook), `BY REFERENCE`, or a null pointer

The function returns a status in `BINARY-LONG` (use `RETURNING`); 0 is good. Read an error as shown above.

**Inputs:**

the grid `x` (at least 2 points, rising), the table values `y` and their uncertainties `u_y` (not negative) where the function needs them, the query point `xq` inside the grid, and a work slice where the function needs one.

**Result:** The weights are written into `out`; they sum to 1.

**It fails when:** the grid is wrong, a slice has the wrong length or is too short, a number is not finite, an uncertainty is negative, or `xq` is outside the grid.

### influence_weights_cubic

**In plain words:** Tells you how much each table point counts in a cubic spline value.

**Not callable from COBOL.** The C functions `rm_interp_influence_weights_cubic` and `rm_interp_influence_weights_cubic_f32` take a struct (`rm_interp_end`) by value. COBOL cannot pass a struct by value. Use the C library, or another language page, for this function.

**Inputs:**

the grid `x` (at least 2 points, rising), the table values `y` and their uncertainties `u_y` (not negative) where the function needs them, the query point `xq` inside the grid, and a work slice where the function needs one.

**Result:** The weights are written into `out`; they sum to 1.

**It fails when:** the grid is wrong, a slice has the wrong length or is too short, a number is not finite, an uncertainty is negative, or `xq` is outside the grid.

### linear_u

**In plain words:** Gives the linearly interpolated value and its uncertainty from the uncertainty of each table point.

**COBOL:** `CALL "rm_interp_linear_u"` (and `"rm_interp_linear_u_f32"` for single precision, with `COMP-1` in place of `COMP-2`). The arguments, in order:

- `x`: `COMP-2` table (first item), `BY REFERENCE`
- `n_x`: `BINARY-DOUBLE UNSIGNED`, `BY VALUE`
- `y`: `COMP-2` table (first item), `BY REFERENCE`
- `n_y`: `BINARY-DOUBLE UNSIGNED`, `BY VALUE`
- `u_y`: `COMP-2` table (first item), `BY REFERENCE`
- `n_u_y`: `BINARY-DOUBLE UNSIGNED`, `BY VALUE`
- `xq`: `COMP-2`, `BY VALUE`
- `out`: `COMP-2` table (first item), `BY REFERENCE`
- `detail`: `RM-INTERP-ERROR-DETAIL` (copybook), `BY REFERENCE`, or a null pointer

The function returns a status in `BINARY-LONG` (use `RETURNING`); 0 is good. Read an error as shown above.

**Inputs:**

the grid `x` (at least 2 points, rising), the table values `y` and their uncertainties `u_y` (not negative) where the function needs them, the query point `xq` inside the grid, and a work slice where the function needs one.

**Result:** A pair `(value, u)` in the unit of `y`.

**It fails when:** the grid is wrong, a slice has the wrong length or is too short, a number is not finite, an uncertainty is negative, or `xq` is outside the grid.

### linear_u_cov

**In plain words:** The same as `linear_u`, for table points whose errors are correlated.

**COBOL:** `CALL "rm_interp_linear_u_cov"` (and `"rm_interp_linear_u_cov_f32"` for single precision, with `COMP-1` in place of `COMP-2`). The arguments, in order:

- `x`: `COMP-2` table (first item), `BY REFERENCE`
- `n_x`: `BINARY-DOUBLE UNSIGNED`, `BY VALUE`
- `y`: `COMP-2` table (first item), `BY REFERENCE`
- `n_y`: `BINARY-DOUBLE UNSIGNED`, `BY VALUE`
- `cov`: `COMP-2` table (first item), `BY REFERENCE`
- `n_cov`: `BINARY-DOUBLE UNSIGNED`, `BY VALUE`
- `xq`: `COMP-2`, `BY VALUE`
- `out`: `COMP-2` table (first item), `BY REFERENCE`
- `detail`: `RM-INTERP-ERROR-DETAIL` (copybook), `BY REFERENCE`, or a null pointer

The function returns a status in `BINARY-LONG` (use `RETURNING`); 0 is good. Read an error as shown above.

**Inputs:**

the grid `x` (at least 2 points, rising), the table values `y` and their uncertainties `u_y` (not negative) where the function needs them, the query point `xq` inside the grid, and a work slice where the function needs one.

**Result:** A pair `(value, u)` in the unit of `y`.

**It fails when:** the grid is wrong, a slice has the wrong length or is too short, a number is not finite, an uncertainty is negative, or `xq` is outside the grid.

### linear_u_xq

**In plain words:** The same as `linear_u`, when the query point has an uncertainty too.

**COBOL:** `CALL "rm_interp_linear_u_xq"` (and `"rm_interp_linear_u_xq_f32"` for single precision, with `COMP-1` in place of `COMP-2`). The arguments, in order:

- `x`: `COMP-2` table (first item), `BY REFERENCE`
- `n_x`: `BINARY-DOUBLE UNSIGNED`, `BY VALUE`
- `y`: `COMP-2` table (first item), `BY REFERENCE`
- `n_y`: `BINARY-DOUBLE UNSIGNED`, `BY VALUE`
- `u_y`: `COMP-2` table (first item), `BY REFERENCE`
- `n_u_y`: `BINARY-DOUBLE UNSIGNED`, `BY VALUE`
- `xq`: `COMP-2`, `BY VALUE`
- `u_xq`: `COMP-2`, `BY VALUE`
- `out`: `COMP-2` table (first item), `BY REFERENCE`
- `detail`: `RM-INTERP-ERROR-DETAIL` (copybook), `BY REFERENCE`, or a null pointer

The function returns a status in `BINARY-LONG` (use `RETURNING`); 0 is good. Read an error as shown above.

**Inputs:**

the grid `x` (at least 2 points, rising), the table values `y` and their uncertainties `u_y` (not negative) where the function needs them, the query point `xq` inside the grid, and a work slice where the function needs one.

**Result:** A pair `(value, u)` in the unit of `y`.

**It fails when:** the grid is wrong, a slice has the wrong length or is too short, a number is not finite, an uncertainty is negative, or `xq` is outside the grid.

### covariance_between_linear

**In plain words:** Gives the covariance of two linearly interpolated values from one table.

**COBOL:** `CALL "rm_interp_covariance_between_linear"` (and `"rm_interp_covariance_between_linear_f32"` for single precision, with `COMP-1` in place of `COMP-2`). The arguments, in order:

- `x`: `COMP-2` table (first item), `BY REFERENCE`
- `n_x`: `BINARY-DOUBLE UNSIGNED`, `BY VALUE`
- `u_y`: `COMP-2` table (first item), `BY REFERENCE`
- `n_u_y`: `BINARY-DOUBLE UNSIGNED`, `BY VALUE`
- `xq1`: `COMP-2`, `BY VALUE`
- `xq2`: `COMP-2`, `BY VALUE`
- `out`: `COMP-2` table (first item), `BY REFERENCE`
- `detail`: `RM-INTERP-ERROR-DETAIL` (copybook), `BY REFERENCE`, or a null pointer

The function returns a status in `BINARY-LONG` (use `RETURNING`); 0 is good. Read an error as shown above.

**Inputs:**

the grid `x` (at least 2 points, rising), the table values `y` and their uncertainties `u_y` (not negative) where the function needs them, the query point `xq` inside the grid, and a work slice where the function needs one.

**Result:** One number: the covariance (unit of `y` squared).

**It fails when:** the grid is wrong, a slice has the wrong length or is too short, a number is not finite, an uncertainty is negative, or `xq` is outside the grid.

### cubic_u

**In plain words:** Gives the cubic spline value and its uncertainty from the uncertainty of each table point.

**Not callable from COBOL.** The C functions `rm_interp_cubic_u` and `rm_interp_cubic_u_f32` take a struct (`rm_interp_end`) by value. COBOL cannot pass a struct by value. Use the C library, or another language page, for this function.

**Inputs:**

the grid `x` (at least 2 points, rising), the table values `y` and their uncertainties `u_y` (not negative) where the function needs them, the query point `xq` inside the grid, and a work slice where the function needs one.

**Result:** A pair `(value, u)` in the unit of `y`.

**It fails when:** the grid is wrong, a slice has the wrong length or is too short, a number is not finite, an uncertainty is negative, or `xq` is outside the grid.

### cubic_u_cov

**In plain words:** The same as `cubic_u`, for correlated table points.

**Not callable from COBOL.** The C functions `rm_interp_cubic_u_cov` and `rm_interp_cubic_u_cov_f32` take a struct (`rm_interp_end`) by value. COBOL cannot pass a struct by value. Use the C library, or another language page, for this function.

**Inputs:**

the grid `x` (at least 2 points, rising), the table values `y` and their uncertainties `u_y` (not negative) where the function needs them, the query point `xq` inside the grid, and a work slice where the function needs one.

**Result:** A pair `(value, u)` in the unit of `y`.

**It fails when:** the grid is wrong, a slice has the wrong length or is too short, a number is not finite, an uncertainty is negative, or `xq` is outside the grid.

### cubic_u_xq

**In plain words:** The same as `cubic_u`, when the query point has an uncertainty too.

**Not callable from COBOL.** The C functions `rm_interp_cubic_u_xq` and `rm_interp_cubic_u_xq_f32` take a struct (`rm_interp_end`) by value. COBOL cannot pass a struct by value. Use the C library, or another language page, for this function.

**Inputs:**

the grid `x` (at least 2 points, rising), the table values `y` and their uncertainties `u_y` (not negative) where the function needs them, the query point `xq` inside the grid, and a work slice where the function needs one.

**Result:** A pair `(value, u)` in the unit of `y`.

**It fails when:** the grid is wrong, a slice has the wrong length or is too short, a number is not finite, an uncertainty is negative, or `xq` is outside the grid.

### covariance_between_cubic

**In plain words:** Gives the covariance of two cubic spline values from one table.

**Not callable from COBOL.** The C functions `rm_interp_covariance_between_cubic` and `rm_interp_covariance_between_cubic_f32` take a struct (`rm_interp_end`) by value. COBOL cannot pass a struct by value. Use the C library, or another language page, for this function.

**Inputs:**

the grid `x` (at least 2 points, rising), the table values `y` and their uncertainties `u_y` (not negative) where the function needs them, the query point `xq` inside the grid, and a work slice where the function needs one.

**Result:** One number: the covariance (unit of `y` squared).

**It fails when:** the grid is wrong, a slice has the wrong length or is too short, a number is not finite, an uncertainty is negative, or `xq` is outside the grid.

### pchip_u

**In plain words:** Gives the PCHIP value, its uncertainty and a flag that tells when the result is not reliable.

**COBOL:** `CALL "rm_interp_pchip_u"` (and `"rm_interp_pchip_u_f32"` for single precision, with `COMP-1` in place of `COMP-2`). The arguments, in order:

- `x`: `COMP-2` table (first item), `BY REFERENCE`
- `n_x`: `BINARY-DOUBLE UNSIGNED`, `BY VALUE`
- `y`: `COMP-2` table (first item), `BY REFERENCE`
- `n_y`: `BINARY-DOUBLE UNSIGNED`, `BY VALUE`
- `u_y`: `COMP-2` table (first item), `BY REFERENCE`
- `n_u_y`: `BINARY-DOUBLE UNSIGNED`, `BY VALUE`
- `xq`: `COMP-2`, `BY VALUE`
- `work`: `COMP-2` table (first item), `BY REFERENCE`
- `n_work`: `BINARY-DOUBLE UNSIGNED`, `BY VALUE`
- `out`: `COMP-2` table (first item), `BY REFERENCE`
- `rule_switch`: `BINARY-LONG` item, `BY REFERENCE`
- `detail`: `RM-INTERP-ERROR-DETAIL` (copybook), `BY REFERENCE`, or a null pointer

The function returns a status in `BINARY-LONG` (use `RETURNING`); 0 is good. Read an error as shown above.

**Inputs:**

the grid `x` (at least 2 points, rising), the table values `y` and their uncertainties `u_y` (not negative) where the function needs them, the query point `xq` inside the grid, and a work slice where the function needs one.

**Result:** A triple `(value, u, rule_switch)`.

**It fails when:** the grid is wrong, a slice has the wrong length or is too short, a number is not finite, an uncertainty is negative, or `xq` is outside the grid.

### pchip_u_xq

**In plain words:** The same as `pchip_u`, when the query point has an uncertainty too.

**COBOL:** `CALL "rm_interp_pchip_u_xq"` (and `"rm_interp_pchip_u_xq_f32"` for single precision, with `COMP-1` in place of `COMP-2`). The arguments, in order:

- `x`: `COMP-2` table (first item), `BY REFERENCE`
- `n_x`: `BINARY-DOUBLE UNSIGNED`, `BY VALUE`
- `y`: `COMP-2` table (first item), `BY REFERENCE`
- `n_y`: `BINARY-DOUBLE UNSIGNED`, `BY VALUE`
- `u_y`: `COMP-2` table (first item), `BY REFERENCE`
- `n_u_y`: `BINARY-DOUBLE UNSIGNED`, `BY VALUE`
- `xq`: `COMP-2`, `BY VALUE`
- `u_xq`: `COMP-2`, `BY VALUE`
- `work`: `COMP-2` table (first item), `BY REFERENCE`
- `n_work`: `BINARY-DOUBLE UNSIGNED`, `BY VALUE`
- `out`: `COMP-2` table (first item), `BY REFERENCE`
- `rule_switch`: `BINARY-LONG` item, `BY REFERENCE`
- `detail`: `RM-INTERP-ERROR-DETAIL` (copybook), `BY REFERENCE`, or a null pointer

The function returns a status in `BINARY-LONG` (use `RETURNING`); 0 is good. Read an error as shown above.

**Inputs:**

the grid `x` (at least 2 points, rising), the table values `y` and their uncertainties `u_y` (not negative) where the function needs them, the query point `xq` inside the grid, and a work slice where the function needs one.

**Result:** A triple `(value, u, rule_switch)`.

**It fails when:** the grid is wrong, a slice has the wrong length or is too short, a number is not finite, an uncertainty is negative, or `xq` is outside the grid.

### akima_u

**In plain words:** Gives the Akima value, its uncertainty and a flag that tells when the result is not reliable.

**COBOL:** `CALL "rm_interp_akima_u"` (and `"rm_interp_akima_u_f32"` for single precision, with `COMP-1` in place of `COMP-2`). The arguments, in order:

- `x`: `COMP-2` table (first item), `BY REFERENCE`
- `n_x`: `BINARY-DOUBLE UNSIGNED`, `BY VALUE`
- `y`: `COMP-2` table (first item), `BY REFERENCE`
- `n_y`: `BINARY-DOUBLE UNSIGNED`, `BY VALUE`
- `u_y`: `COMP-2` table (first item), `BY REFERENCE`
- `n_u_y`: `BINARY-DOUBLE UNSIGNED`, `BY VALUE`
- `xq`: `COMP-2`, `BY VALUE`
- `work`: `COMP-2` table (first item), `BY REFERENCE`
- `n_work`: `BINARY-DOUBLE UNSIGNED`, `BY VALUE`
- `out`: `COMP-2` table (first item), `BY REFERENCE`
- `rule_switch`: `BINARY-LONG` item, `BY REFERENCE`
- `detail`: `RM-INTERP-ERROR-DETAIL` (copybook), `BY REFERENCE`, or a null pointer

The function returns a status in `BINARY-LONG` (use `RETURNING`); 0 is good. Read an error as shown above.

**Inputs:**

the grid `x` (at least 2 points, rising), the table values `y` and their uncertainties `u_y` (not negative) where the function needs them, the query point `xq` inside the grid, and a work slice where the function needs one.

**Result:** A triple `(value, u, rule_switch)`.

**It fails when:** the grid is wrong, a slice has the wrong length or is too short, a number is not finite, an uncertainty is negative, or `xq` is outside the grid.

### akima_u_xq

**In plain words:** The same as `akima_u`, when the query point has an uncertainty too.

**COBOL:** `CALL "rm_interp_akima_u_xq"` (and `"rm_interp_akima_u_xq_f32"` for single precision, with `COMP-1` in place of `COMP-2`). The arguments, in order:

- `x`: `COMP-2` table (first item), `BY REFERENCE`
- `n_x`: `BINARY-DOUBLE UNSIGNED`, `BY VALUE`
- `y`: `COMP-2` table (first item), `BY REFERENCE`
- `n_y`: `BINARY-DOUBLE UNSIGNED`, `BY VALUE`
- `u_y`: `COMP-2` table (first item), `BY REFERENCE`
- `n_u_y`: `BINARY-DOUBLE UNSIGNED`, `BY VALUE`
- `xq`: `COMP-2`, `BY VALUE`
- `u_xq`: `COMP-2`, `BY VALUE`
- `work`: `COMP-2` table (first item), `BY REFERENCE`
- `n_work`: `BINARY-DOUBLE UNSIGNED`, `BY VALUE`
- `out`: `COMP-2` table (first item), `BY REFERENCE`
- `rule_switch`: `BINARY-LONG` item, `BY REFERENCE`
- `detail`: `RM-INTERP-ERROR-DETAIL` (copybook), `BY REFERENCE`, or a null pointer

The function returns a status in `BINARY-LONG` (use `RETURNING`); 0 is good. Read an error as shown above.

**Inputs:**

the grid `x` (at least 2 points, rising), the table values `y` and their uncertainties `u_y` (not negative) where the function needs them, the query point `xq` inside the grid, and a work slice where the function needs one.

**Result:** A triple `(value, u, rule_switch)`.

**It fails when:** the grid is wrong, a slice has the wrong length or is too short, a number is not finite, an uncertainty is negative, or `xq` is outside the grid.

### aaa_work_len

**In plain words:** Tells you how long the `work` slice must be for the fit.

**COBOL:** `CALL "rm_interp_aaa_work_len"`. The arguments, in order:

- `n`: `BINARY-DOUBLE UNSIGNED`, `BY VALUE`
- `max_degree`: `BINARY-DOUBLE UNSIGNED`, `BY VALUE`

The function returns the length as a `BINARY-DOUBLE UNSIGNED` (use `RETURNING`). It has no status.

**Inputs:**
- `n`: the number of samples.
- `max_degree`: the largest number of support points, 1 to 60.

**Result:** A count of numbers. It stops at the largest `usize` for a huge `n`.

**It fails when:** It never fails.

### aaa_fit

**In plain words:** Fits a rational function to your samples and stores its numbers in `out`.

**COBOL:** `CALL "rm_interp_aaa_fit"` (and `"rm_interp_aaa_fit_f32"` for single precision, with `COMP-1` in place of `COMP-2`). The arguments, in order:

- `z`: `COMP-2` table (first item), `BY REFERENCE`
- `f`: `COMP-2` table (first item), `BY REFERENCE`
- `n`: `BINARY-DOUBLE UNSIGNED`, `BY VALUE`
- `tolerance`: `COMP-2`, `BY VALUE`
- `max_degree`: `BINARY-DOUBLE UNSIGNED`, `BY VALUE`
- `out`: `COMP-2` table (first item), `BY REFERENCE`
- `nout`: `BINARY-DOUBLE UNSIGNED`, `BY VALUE`
- `work`: `COMP-2` table (first item), `BY REFERENCE`
- `nwork`: `BINARY-DOUBLE UNSIGNED`, `BY VALUE`
- `m`: `BINARY-DOUBLE UNSIGNED` item, `BY REFERENCE`
- `detail`: `RM-INTERP-ERROR-DETAIL` (copybook), `BY REFERENCE`, or a null pointer

The function returns a status in `BINARY-LONG` (use `RETURNING`); 0 is good. Read an error as shown above.

**Inputs:**
- `z`: the sample points, all different, at least 2 (same unit as your x values).
- `f`: the values at the points, same length as `z`.
- `tolerance`: 0 or more. The fit stops when the largest error is at or below `tolerance` times the largest `|f|`. Do not go below the noise of the data.
- `max_degree`: 1 to 60. The largest number of support points.
- `out`: the output, at least `3 * max_degree` numbers.
- `work`: scratch memory of `aaa_work_len` numbers.

**Result:** `m`, the number of support points. The first `3 * m` numbers of `out` hold the support points, their values and the weights.

**It fails when:** `f` has the wrong length, there are fewer than 2 samples, a number is not finite, two sample points are equal, `tolerance` is below 0, `max_degree` is 0 or above 60, `out` or `work` is too short, or a fitted value is not finite.

### aaa_eval

**In plain words:** Tells you the value of the fitted rational function at one point.

**COBOL:** `CALL "rm_interp_aaa_eval"` (and `"rm_interp_aaa_eval_f32"` for single precision, with `COMP-1` in place of `COMP-2`). The arguments, in order:

- `fit`: `COMP-2` table (first item), `BY REFERENCE`
- `nfit`: `BINARY-DOUBLE UNSIGNED`, `BY VALUE`
- `x`: `COMP-2`, `BY VALUE`
- `out`: `COMP-2` table (first item), `BY REFERENCE`
- `detail`: `RM-INTERP-ERROR-DETAIL` (copybook), `BY REFERENCE`, or a null pointer

The function returns a status in `BINARY-LONG` (use `RETURNING`); 0 is good. Read an error as shown above.

**Inputs:**
- `out`: the first `3 * m` numbers that `aaa_fit` made.
- `x`: the point, finite.

**Result:** The value. At a support point it is the stored value.

**It fails when:** `out` is empty or its length is not a multiple of 3, `x` is not finite, or `x` is at a pole so that the value is not finite.

### floater_hormann_weights

**In plain words:** Computes the weights that make a smooth rational curve pass through your points without any pole on the real line.

**COBOL:** `CALL "rm_interp_floater_hormann_weights"` (and `"rm_interp_floater_hormann_weights_f32"` for single precision). Pass `size_t` counts as `BINARY-DOUBLE UNSIGNED BY VALUE`, `t` as `COMP-2 BY VALUE`, and `extrapolate` as `BINARY-LONG BY VALUE`. See `cobol/test/rational.cob` for a call with a check of the value (1e-11), the derivative (1e-9) and two invalid inputs. A function returns a status in `BINARY-LONG`; 0 is good. Read an error as shown above.

### barycentric_rational_eval

**In plain words:** Gives the value of the rational interpolant at one point.

**COBOL:** `CALL "rm_interp_barycentric_rational_eval"` (and `"rm_interp_barycentric_rational_eval_f32"` for single precision). Pass `size_t` counts as `BINARY-DOUBLE UNSIGNED BY VALUE`, `t` as `COMP-2 BY VALUE`, and `extrapolate` as `BINARY-LONG BY VALUE`. See `cobol/test/rational.cob` for a call with a check of the value (1e-11), the derivative (1e-9) and two invalid inputs. A function returns a status in `BINARY-LONG`; 0 is good. Read an error as shown above.

### barycentric_rational_derivative

**In plain words:** Gives the slope of the rational interpolant at one point.

**COBOL:** `CALL "rm_interp_barycentric_rational_derivative"` (and `"rm_interp_barycentric_rational_derivative_f32"` for single precision). Pass `size_t` counts as `BINARY-DOUBLE UNSIGNED BY VALUE`, `t` as `COMP-2 BY VALUE`, and `extrapolate` as `BINARY-LONG BY VALUE`. See `cobol/test/rational.cob` for a call with a check of the value (1e-11), the derivative (1e-9) and two invalid inputs. A function returns a status in `BINARY-LONG`; 0 is good. Read an error as shown above.

### floater_hormann

**In plain words:** Gives the value of the rational interpolant at one point, computing the weights for you.

**COBOL:** `CALL "rm_interp_floater_hormann"` (and `"rm_interp_floater_hormann_f32"` for single precision). Pass `size_t` counts as `BINARY-DOUBLE UNSIGNED BY VALUE`, `t` as `COMP-2 BY VALUE`, and `extrapolate` as `BINARY-LONG BY VALUE`. See `cobol/test/rational.cob` for a call with a check of the value (1e-11), the derivative (1e-9) and two invalid inputs. A function returns a status in `BINARY-LONG`; 0 is good. Read an error as shown above.

### fd_weights

**In plain words:** Gives the weights that turn values at your points into a slope (or a higher derivative) at a place that you choose.

**COBOL:** `CALL "rm_interp_fd_weights"` (and `"rm_interp_fd_weights_f32"` for single precision, with `COMP-1` in place of `COMP-2`). The arguments, in order:

- `x0`: `COMP-2`, `BY VALUE`
- `nodes`: `COMP-2` table (first item), `BY REFERENCE`
- `n_nodes`: `BINARY-DOUBLE UNSIGNED`, `BY VALUE`
- `derivative_order`: `BINARY-DOUBLE UNSIGNED`, `BY VALUE`
- `out`: `COMP-2` table (first item), `BY REFERENCE`
- `n_out`: `BINARY-DOUBLE UNSIGNED`, `BY VALUE`
- `work`: `COMP-2` table (first item), `BY REFERENCE`
- `n_work`: `BINARY-DOUBLE UNSIGNED`, `BY VALUE`
- `detail`: `RM-INTERP-ERROR-DETAIL` (copybook), `BY REFERENCE`, or a null pointer

The function returns a status in `BINARY-LONG` (use `RETURNING`); 0 is good. Read an error as shown above.

**Inputs:**
- `x0`: the place, finite, in the unit of `nodes`.
- `nodes`: 1 to 32 different points, in any order.
- `derivative_order`: 0 for the value, 1 for the slope; it must be less than the number of points.
- `out` (output): one weight for each point; the unit is 1 over the unit of `nodes` to the power `derivative_order`.
- `work`: at least as many values as there are points.

**Result:** Nothing (`Ok`); the weights are in `out`.

**It fails when:** there are no points or more than 32, two points are equal, a value is not finite, `derivative_order` is too large, a slice has the wrong length, or a weight is too large for the number type.

### fd_weights_all_orders

**In plain words:** Gives the weights for every order from 0 up to the order that you choose, in one table.

**COBOL:** `CALL "rm_interp_fd_weights_all_orders"` (and `"rm_interp_fd_weights_all_orders_f32"` for single precision, with `COMP-1` in place of `COMP-2`). The arguments, in order:

- `x0`: `COMP-2`, `BY VALUE`
- `nodes`: `COMP-2` table (first item), `BY REFERENCE`
- `n_nodes`: `BINARY-DOUBLE UNSIGNED`, `BY VALUE`
- `max_order`: `BINARY-DOUBLE UNSIGNED`, `BY VALUE`
- `out`: `COMP-2` table (first item), `BY REFERENCE`
- `n_out`: `BINARY-DOUBLE UNSIGNED`, `BY VALUE`
- `detail`: `RM-INTERP-ERROR-DETAIL` (copybook), `BY REFERENCE`, or a null pointer

The function returns a status in `BINARY-LONG` (use `RETURNING`); 0 is good. Read an error as shown above.

**Inputs:**
- `x0`, `nodes`: as for [fd_weights](#fd_weights).
- `max_order`: less than the number of points.
- `out` (output): `(max_order + 1)` rows of one weight for each point.

**Result:** Nothing (`Ok`); the table is in `out`.

**It fails when:** the points are wrong as for [fd_weights](#fd_weights), `max_order` is too large, or `out` has the wrong length.

### fd_stencil_uniform

**In plain words:** Gives the standard weights for equally spaced points, centred, or looking forward or backward.

**COBOL:** `CALL "rm_interp_fd_stencil_uniform"` (and `"rm_interp_fd_stencil_uniform_f32"` for single precision, with `COMP-1` in place of `COMP-2`). The arguments, in order:

- `derivative_order`: `BINARY-DOUBLE UNSIGNED`, `BY VALUE`
- `accuracy_order`: `BINARY-DOUBLE UNSIGNED`, `BY VALUE`
- `kind`: `BINARY-LONG`, `BY VALUE`
- `out`: `COMP-2` table (first item), `BY REFERENCE`
- `n_out`: `BINARY-DOUBLE UNSIGNED`, `BY VALUE`
- `count`: `BINARY-DOUBLE UNSIGNED` item, `BY REFERENCE`
- `detail`: `RM-INTERP-ERROR-DETAIL` (copybook), `BY REFERENCE`, or a null pointer

The function returns a status in `BINARY-LONG` (use `RETURNING`); 0 is good. Read an error as shown above.

**Inputs:**
- `derivative_order`: 1 or more.
- `accuracy_order`: 1 or more.
- `kind`: `StencilKind::Central`, `StencilKind::Forward` or `StencilKind::Backward`.
- `out` (output): room for the weights (at most 32).

**Result:** The number of weights, which are in `out`.

**It fails when:** an order is 0, the stencil needs more than 32 points, or `out` is too short.

### derivative_sampled

**In plain words:** Gives the slope of your data at every sample, for example the speed from measured positions.

**COBOL:** `CALL "rm_interp_derivative_sampled"` (and `"rm_interp_derivative_sampled_f32"` for single precision, with `COMP-1` in place of `COMP-2`). The arguments, in order:

- `x`: `COMP-2` table (first item), `BY REFERENCE`
- `n_x`: `BINARY-DOUBLE UNSIGNED`, `BY VALUE`
- `y`: `COMP-2` table (first item), `BY REFERENCE`
- `n_y`: `BINARY-DOUBLE UNSIGNED`, `BY VALUE`
- `derivative_order`: `BINARY-DOUBLE UNSIGNED`, `BY VALUE`
- `points`: `BINARY-DOUBLE UNSIGNED`, `BY VALUE`
- `out`: `COMP-2` table (first item), `BY REFERENCE`
- `n_out`: `BINARY-DOUBLE UNSIGNED`, `BY VALUE`
- `detail`: `RM-INTERP-ERROR-DETAIL` (copybook), `BY REFERENCE`, or a null pointer

The function returns a status in `BINARY-LONG` (use `RETURNING`); 0 is good. Read an error as shown above.

**Inputs:**
- `x`: the places of the samples, strictly increasing, at least 2.
- `y`: the values, one for each place, in any unit.
- `derivative_order`: less than `points`.
- `points`: the window size, at most 32 and at most the number of samples.
- `out` (output): the derivatives; the unit is the unit of `y` over the unit of `x` to the power `derivative_order`.

**Result:** Nothing (`Ok`); the derivatives are in `out`.

**It fails when:** `x` does not increase, a value is not finite, `points` is more than the number of samples or more than 32, `derivative_order` is not less than `points`, or a slice has the wrong length.

### derivative_sampled_u

**In plain words:** Gives the slope at every sample, and how uncertain each slope is.

**COBOL:** `CALL "rm_interp_derivative_sampled_u"` (and `"rm_interp_derivative_sampled_u_f32"` for single precision, with `COMP-1` in place of `COMP-2`). The arguments, in order:

- `x`: `COMP-2` table (first item), `BY REFERENCE`
- `n_x`: `BINARY-DOUBLE UNSIGNED`, `BY VALUE`
- `y`: `COMP-2` table (first item), `BY REFERENCE`
- `n_y`: `BINARY-DOUBLE UNSIGNED`, `BY VALUE`
- `u_y`: `COMP-2` table (first item), `BY REFERENCE`
- `n_u_y`: `BINARY-DOUBLE UNSIGNED`, `BY VALUE`
- `derivative_order`: `BINARY-DOUBLE UNSIGNED`, `BY VALUE`
- `points`: `BINARY-DOUBLE UNSIGNED`, `BY VALUE`
- `out`: `COMP-2` table (first item), `BY REFERENCE`
- `n_out`: `BINARY-DOUBLE UNSIGNED`, `BY VALUE`
- `out_u`: `COMP-2` table (first item), `BY REFERENCE`
- `n_out_u`: `BINARY-DOUBLE UNSIGNED`, `BY VALUE`
- `detail`: `RM-INTERP-ERROR-DETAIL` (copybook), `BY REFERENCE`, or a null pointer

The function returns a status in `BINARY-LONG` (use `RETURNING`); 0 is good. Read an error as shown above.

**Inputs:**
- `x`, `y`, `derivative_order`, `points`, `out`: as for [derivative_sampled](#derivative_sampled).
- `u_y`: the uncertainty of each value, 0 or more, in the unit of `y`.
- `out_u` (output): the uncertainty of each derivative.

**Result:** Nothing (`Ok`); the derivatives and their uncertainties are in `out` and `out_u`.

**It fails when:** the inputs of [derivative_sampled](#derivative_sampled) are wrong, an uncertainty is negative or not finite, or a slice has the wrong length.

### derivative_at

**In plain words:** Gives the slope of your data at a place between samples.

**COBOL:** `CALL "rm_interp_derivative_at"` (and `"rm_interp_derivative_at_f32"` for single precision, with `COMP-1` in place of `COMP-2`). The arguments, in order:

- `x`: `COMP-2` table (first item), `BY REFERENCE`
- `n_x`: `BINARY-DOUBLE UNSIGNED`, `BY VALUE`
- `y`: `COMP-2` table (first item), `BY REFERENCE`
- `n_y`: `BINARY-DOUBLE UNSIGNED`, `BY VALUE`
- `xq`: `COMP-2`, `BY VALUE`
- `derivative_order`: `BINARY-DOUBLE UNSIGNED`, `BY VALUE`
- `points`: `BINARY-DOUBLE UNSIGNED`, `BY VALUE`
- `out`: `COMP-2` table (first item), `BY REFERENCE`
- `detail`: `RM-INTERP-ERROR-DETAIL` (copybook), `BY REFERENCE`, or a null pointer

The function returns a status in `BINARY-LONG` (use `RETURNING`); 0 is good. Read an error as shown above.

**Inputs:**
- `x`, `y`, `derivative_order`, `points`: as for [derivative_sampled](#derivative_sampled).
- `xq`: the place, finite, from the first to the last of `x`.

**Result:** The derivative at `xq`.

**It fails when:** the inputs of [derivative_sampled](#derivative_sampled) are wrong, `xq` is not finite, or `xq` is outside the data.

### derivative_at_u

**In plain words:** Gives the slope at a place between samples, and how uncertain it is.

**COBOL:** `CALL "rm_interp_derivative_at_u"` (and `"rm_interp_derivative_at_u_f32"` for single precision, with `COMP-1` in place of `COMP-2`). The arguments, in order:

- `x`: `COMP-2` table (first item), `BY REFERENCE`
- `n_x`: `BINARY-DOUBLE UNSIGNED`, `BY VALUE`
- `y`: `COMP-2` table (first item), `BY REFERENCE`
- `n_y`: `BINARY-DOUBLE UNSIGNED`, `BY VALUE`
- `u_y`: `COMP-2` table (first item), `BY REFERENCE`
- `n_u_y`: `BINARY-DOUBLE UNSIGNED`, `BY VALUE`
- `xq`: `COMP-2`, `BY VALUE`
- `derivative_order`: `BINARY-DOUBLE UNSIGNED`, `BY VALUE`
- `points`: `BINARY-DOUBLE UNSIGNED`, `BY VALUE`
- `out`: `COMP-2` table (first item), `BY REFERENCE`
- `detail`: `RM-INTERP-ERROR-DETAIL` (copybook), `BY REFERENCE`, or a null pointer

The function returns a status in `BINARY-LONG` (use `RETURNING`); 0 is good. Read an error as shown above.

**Inputs:**
- `x`, `y`, `u_y`, `xq`, `derivative_order`, `points`: as for [derivative_at](#derivative_at) and [derivative_sampled_u](#derivative_sampled_u).

**Result:** The derivative and its uncertainty, as a pair.

**It fails when:** the inputs of [derivative_at](#derivative_at) are wrong, or an uncertainty is negative or not finite.

### noise_gain

**In plain words:** Tells how much random noise in the values grows in the slope.

**COBOL:** `CALL "rm_interp_noise_gain"` (and `"rm_interp_noise_gain_f32"` for single precision, with `COMP-1` in place of `COMP-2`). The arguments, in order:

- `weights`: `COMP-2` table (first item), `BY REFERENCE`
- `n_weights`: `BINARY-DOUBLE UNSIGNED`, `BY VALUE`
- `out`: `COMP-2` table (first item), `BY REFERENCE`
- `detail`: `RM-INTERP-ERROR-DETAIL` (copybook), `BY REFERENCE`, or a null pointer

The function returns a status in `BINARY-LONG` (use `RETURNING`); 0 is good. Read an error as shown above.

**Inputs:**
- `weights`: any number of weights; an empty list gives 0.

**Result:** The factor, in the unit of the weights.

**It fails when:** it never fails.

Not in this language: Linear::new, Linear::value, Linear::derivative, PiecewiseCubic::new, PiecewiseCubic::value, PiecewiseCubic::derivative, PiecewiseCubic::second_derivative

## Example for the other groups

This program calls one function from four groups: `bspline_interpolate` and `bspline_value` (B-splines), `fd_weights` (finite differences), `idw_value` (scattered points) and `linear_u` (values with uncertainty). The file is `cobol/example/groups.cob`; `cobol/check.sh` builds it and compares its output with `cobol/example/groups.out`.

```cobol
*> Example: one call from four groups: B-spline, finite difference, scattered point, uncertainty.
IDENTIFICATION DIVISION.
PROGRAM-ID. GROUPS.
DATA DIVISION.
WORKING-STORAGE SECTION.
COPY "ricemath-status.cpy".
COPY "ricemath-structs.cpy".
01 X4        COMP-2 OCCURS 4.
01 Y4        COMP-2 OCCURS 4.
01 KNOTS     COMP-2 OCCURS 8.
01 COEF      COMP-2 OCCURS 4.
01 WORK      COMP-2 OCCURS 64.
01 NODES     COMP-2 OCCURS 3.
01 WTS       COMP-2 OCCURS 3.
01 PTS       COMP-2 OCCURS 3.
01 YV        COMP-2 OCCURS 3.
01 UY        COMP-2 OCCURS 4.
01 OUT       COMP-2.
01 X0        COMP-2.
01 XQ        COMP-2.
01 PW        BINARY-LONG UNSIGNED.
01 N         BINARY-DOUBLE UNSIGNED.
01 K         BINARY-DOUBLE UNSIGNED.
01 NT        BINARY-DOUBLE UNSIGNED.
01 NW        BINARY-DOUBLE UNSIGNED.
01 DIM       BINARY-DOUBLE UNSIGNED.
01 ORD       BINARY-DOUBLE UNSIGNED.
01 RC        BINARY-LONG.
01 SHOW      PIC -99.9999.
PROCEDURE DIVISION.
    MOVE 0 TO X4(1)  MOVE 1 TO X4(2)  MOVE 2 TO X4(3)  MOVE 3 TO X4(4)
    MOVE 0 TO Y4(1)  MOVE 1 TO Y4(2)  MOVE 8 TO Y4(3)  MOVE 27 TO Y4(4)
    MOVE 4 TO N  MOVE 3 TO K  MOVE 8 TO NT  MOVE 64 TO NW
    CALL "rm_interp_bspline_interpolate" USING BY REFERENCE X4(1) BY REFERENCE Y4(1)
        BY VALUE N BY VALUE K BY REFERENCE KNOTS(1) BY VALUE NT BY REFERENCE COEF(1)
        BY VALUE N BY REFERENCE WORK(1) BY VALUE NW BY REFERENCE RM-INTERP-ERROR-DETAIL RETURNING RC
    DISPLAY "bspline_interpolate status " RC
    MOVE 1.5 TO XQ
    CALL "rm_interp_bspline_value" USING BY REFERENCE KNOTS(1) BY VALUE NT
        BY REFERENCE COEF(1) BY VALUE N BY VALUE K BY VALUE XQ BY REFERENCE OUT
        BY REFERENCE RM-INTERP-ERROR-DETAIL RETURNING RC
    MOVE OUT TO SHOW
    DISPLAY "bspline_value " SHOW " status " RC
    MOVE -1 TO NODES(1)  MOVE 0 TO NODES(2)  MOVE 1 TO NODES(3)
    MOVE 0 TO X0  MOVE 3 TO N  MOVE 1 TO ORD
    CALL "rm_interp_fd_weights" USING BY VALUE X0 BY REFERENCE NODES(1) BY VALUE N
        BY VALUE ORD BY REFERENCE WTS(1) BY VALUE N BY REFERENCE WORK(1) BY VALUE N
        BY REFERENCE RM-INTERP-ERROR-DETAIL RETURNING RC
    MOVE WTS(1) TO SHOW
    DISPLAY "fd_weights " SHOW " status " RC
    MOVE 0 TO PTS(1)  MOVE 2 TO PTS(2)  MOVE 4 TO PTS(3)
    MOVE 10 TO YV(1)  MOVE 20 TO YV(2)  MOVE 40 TO YV(3)
    MOVE 1 TO DIM  MOVE 2 TO PW  MOVE 2 TO XQ
    CALL "rm_interp_idw_value" USING BY VALUE DIM BY REFERENCE PTS(1) BY REFERENCE YV(1)
        BY VALUE N BY VALUE PW BY REFERENCE XQ BY REFERENCE OUT
        BY REFERENCE RM-INTERP-ERROR-DETAIL RETURNING RC
    MOVE OUT TO SHOW
    DISPLAY "idw_value " SHOW " status " RC
    MOVE 0.5 TO UY(1)  MOVE 0.5 TO UY(2)  MOVE 0.5 TO UY(3)  MOVE 0.5 TO UY(4)
    MOVE 4 TO N  MOVE 1.5 TO XQ
    CALL "rm_interp_linear_u" USING BY REFERENCE X4(1) BY VALUE N BY REFERENCE Y4(1)
        BY VALUE N BY REFERENCE UY(1) BY VALUE N BY VALUE XQ BY REFERENCE WORK(1)
        BY REFERENCE RM-INTERP-ERROR-DETAIL RETURNING RC
    MOVE WORK(1) TO SHOW
    DISPLAY "linear_u value " SHOW " status " RC
    MOVE WORK(2) TO SHOW
    DISPLAY "linear_u u " SHOW
    STOP RUN.
```

Output:

```
bspline_interpolate status +0000000000
bspline_value  03.3750 status +0000000000
fd_weights -00.5000 status +0000000000
idw_value  20.0000 status +0000000000
linear_u value  04.5000 status +0000000000
linear_u u  00.3535
```

## Release notes

- Floater-Hormann rational functions (`floater_hormann_weights`, `barycentric_rational_eval`, `barycentric_rational_derivative`, `floater_hormann`) are in COBOL, for `double` and `float`.
- 0.1.1: first release of the COBOL binding. It covers the functions of the C library, except those that take a struct by value (see Functions).

## Source

The source folder is https://github.com/ricemath/ricemath-interp/tree/main/cobol .

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-interp/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-interp/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
