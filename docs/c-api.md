# C library `ricemath_interp`, for C

**Languages:** [Rust](https://github.com/ricemath/ricemath-interp/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-interp/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-interp/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-interp/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-interp/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-interp/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-interp/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-interp/blob/main/docs/pages/under-construction.md#java) | [Ada (under construction)](https://github.com/ricemath/ricemath-interp/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-interp/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-interp/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-interp/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-interp/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-interp/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-interp/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-interp/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-interp/blob/main/docs/pages/under-construction.md#vb)

Sometimes you know a value at only a few places. For example, you measure the temperature at 8:00, 12:00 and 16:00. You want to know the temperature at 10:30. This library works out that missing value. This is called interpolation. It also tells you how fast the value changes, and the total amount that builds up over a range. Engineers, scientists and programmers use it for sensor data, tables and curves. Example: you have the speed of a car at every 10 seconds. You ask the library for the speed at 25 seconds, and for the distance that the car drove in the first minute. The library checks your numbers and gives you an error, not a wrong answer, when they are bad.

In this library the functions are C functions in a static library and a shared library. They work with `double` and `float` numbers and use no memory of their own: you give each array. The header also works in C++ (C++11).


## Install

The C library is in this repository only. It is in no package registry. Build it from a checkout, on Linux:

```sh
cargo build --release -p ricemath-interp-capi
```

- You need a Rust toolchain and a C compiler for C99 (or C++11).
- The build makes `target/release/libricemath_interp_capi.a` (static) and the shared library in the same folder.
- Include the header with `#include "ricemath_interp.h"` and give the folder `capi/include` to the compiler with `-I`.

Link a program `prog.c` with the static library:

```sh
cc -std=c99 -I capi/include prog.c target/release/libricemath_interp_capi.a -ldl -lpthread -lm -o prog
./prog
```

Or link and run with the shared library:

```sh
cc -std=c99 -I capi/include prog.c -L target/release -lricemath_interp_capi -lm -o prog
LD_LIBRARY_PATH=target/release ./prog
```

## Quick start

A program that gets a result:

```c
#include "ricemath_interp.h"
#include <stdio.h>

int main(void)
{
    const double x[] = {0, 1, 2, 4};
    const double y[] = {1, 3, 2, 5};
    rm_interp_curve curve = {x, y, NULL, 4, RM_INTERP_EXT_ERROR};
    double out[2];
    double area;

    if (rm_interp_linear_eval(&curve, 3.0, out, NULL) != RM_INTERP_OK) return 1;
    printf("value=%g d1=%g\n", out[0], out[1]);
    if (rm_interp_linear_integral(&curve, 0.0, 4.0, &area, NULL) != RM_INTERP_OK) return 1;
    printf("area=%g\n", area);
    return 0;
}
```

```text
value=3.5 d1=1.5
area=11.5
```

A program that shows an error. The point is outside the knots. The call returns a code that is not 0. The code holds the kind (`code & 255`) and the position of the bad argument plus 1 (`code >> 8`):

```c
#include "ricemath_interp.h"
#include <stdio.h>

int main(void)
{
    const double x[] = {0, 1, 2, 4};
    const double y[] = {1, 3, 2, 5};
    rm_interp_curve curve = {x, y, NULL, 4, RM_INTERP_EXT_ERROR};
    rm_interp_error_detail detail;
    double out[2];
    int32_t code = rm_interp_linear_eval(&curve, 9.0, out, &detail);

    if (code != RM_INTERP_OK) {
        printf("code=%d kind=%s argument=%d\n", (int)code, rm_interp_error_kind_name(code), (int)((code >> 8) - 1));
        printf("detail.code=%d\n", (int)detail.code);
    }
    return 0;
}
```

```text
code=7 kind=outside_grid argument=-1
detail.code=7
```

The C99 program [capi/examples/example.c](https://github.com/ricemath/ricemath-interp/blob/main/capi/examples/example.c) prints
spline slopes, a cubic evaluation and integral, f32 PCHIP slopes, sorted linear
values, a bilinear evaluation, and an outside-grid error code. Build it using
the commands above with `capi/examples/example.c` in place of `prog.c`.
The gate builds both static and shared versions and compares their output with
this block, copied from an actual run:

<!-- expected output of capi/examples/example.c -->
```text
spline slopes: 4.66666666666667 -0.083333333333333 -1.33333333333333 6.66666666666667
cubic value, d1, d2: 1.5 0.916666666666666 4
cubic integral: 9.33333333333333
pchip f32 slopes: 3.5 0 0 3.16667
linear values: 2 2.5 3.5
bilinear value, dx, dy: 4.5 -1 3
outside: code=7 kind=7 outside_grid position=-1
outside detail: code=7 field= reason=
```

## Functions

- The name rule is `rm_interp_<function>` for `double`. The ending `_f32` gives the `float` form.
- Every function returns an `int32_t` status: 0 for success.
- Every function takes a last argument `rm_interp_error_detail *detail`. It may be `NULL`.
- You own all memory. The library borrows your arrays for one call. It never keeps a pointer and never frees one.
- A pointer may be null only where the Inputs table says so (`detail`, and `d` of a linear call).
- `const char *rm_interp_status_name(int32_t status)` and `const char *rm_interp_version(void)` return static strings. Do not free them.

Two small structs describe the data:

- `rm_interp_curve`: `const double *x, *y, *d; size_t n; int32_t extrapolate;`. `d` is the slopes (cubic calls) and may be null for linear calls.
- `rm_interp_grid2`: `const double *x; size_t nx; const double *y; size_t ny; const double *z;`. The values are row by row: `z[i * ny + j]` is the value at `(x[i], y[j])`.
- `rm_interp_end`: `int32_t kind; double left, right;`. The kinds are `RM_INTERP_END_NOT_A_KNOT` (0), `RM_INTERP_END_NATURAL` (1), `RM_INTERP_END_CLAMPED` (2) and `RM_INTERP_END_SECOND_DERIVATIVE` (3).
- Each struct has an `_f32` form with `float` in place of `double`.

Every example below runs after these lines, inside `main`:

<!-- example prelude -->
```c
#include "ricemath_interp.h"
#include <stdio.h>

const double x[] = {0, 1, 2, 4};
const double y[] = {1, 3, 2, 5};
```

| Function | Use |
|---|---|
| [`rm_interp_check_grid`](#check_grid) | Check a list of knots. |
| [`rm_interp_check_values`](#check_values) | Check a list of values. |
| [`rm_interp_find_interval`](#find_interval) | Find the piece that holds a point. |
| [`rm_interp_linear_eval`](#linear_eval) | Straight-line value and slope. |
| [`rm_interp_linear_integral`](#linear_integral) | Straight-line area. |
| [`rm_interp_cubic_eval`](#cubic_eval) | Cubic value, slope and bend from given slopes. |
| [`rm_interp_cubic_integral`](#cubic_integral) | Cubic area. |
| [`rm_interp_cubic_spline_slopes`](#cubic_spline_slopes) | Slopes of a cubic spline. |
| [`rm_interp_periodic_spline_slopes`](#periodic_spline_slopes) | Slopes of a repeating spline. |
| [`rm_interp_pchip_slopes`](#pchip_slopes) | Slopes that never overshoot. |
| [`rm_interp_akima_slopes`](#akima_slopes) | Akima slopes. |
| [`rm_interp_makima_slopes`](#makima_slopes) | Modified Akima slopes. |
| [`rm_interp_linear_values_sorted`](#linear_values_sorted) | Straight-line values at many sorted points. |
| [`rm_interp_cubic_values_sorted`](#cubic_values_sorted) | Cubic values at many sorted points. |
| [`rm_interp_bilinear`](#bilinear) | Surface value on a grid, with creases. |
| [`rm_interp_bicubic_slopes`](#bicubic_slopes) | Slopes that `bicubic` needs. |
| [`rm_interp_bicubic`](#bicubic) | Smooth surface value on a grid. |

Not in this language: Linear::new, Linear::value, Linear::derivative, PiecewiseCubic::new, PiecewiseCubic::eval, PiecewiseCubic::integral, PiecewiseCubic::value, PiecewiseCubic::derivative, PiecewiseCubic::second_derivative

### `check_grid`

- **In plain words:** Tells you if a list of knots is good to use. Use it when the list comes from a file or a user.

- **Call:**

```c
int32_t rm_interp_check_grid(const double *x, size_t n, size_t min_points, rm_interp_error_detail *detail);
```

- **Inputs:** the last argument of every call is `detail`, which may be `NULL`.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `const double *` | any unit | the knots to check | not null; `n` elements |
| `n` | `size_t` | count | the number of knots | array length |
| `min_points` | `size_t` | count | the least number of knots that you accept | whole number |
| `detail` | `rm_interp_error_detail *` | - | where the call writes the details of an error | may be `NULL` |

- **Result:** `int32_t` status: 0 when the knots are good, otherwise an error code. For single precision call `rm_interp_check_grid_f32`: the same call with `float` in place of `double`, and the `_f32` forms of the descriptors.
- **Errors:** the call returns a status code that is not 0 when:
  - `too_few_points`: there are fewer knots than the function needs. Correct it: give more knots.
  - `not_increasing`: a knot is not larger than the knot before it. Correct it: sort the knots and remove repeated knots.
  - `not_finite`: a number is NaN or infinite. Correct it: replace it with a finite number.

- **Example:**

```c
    int32_t status = rm_interp_check_grid(x, 4, 2, NULL);
    printf("status=%d\n", (int)status);
```

```text
status=0
```

- **Method:** It counts the knots, then looks at each knot once.

### `check_values`

- **In plain words:** Tells you if a list of values is good to use with a list of knots. Use it before you give the values to a function.

- **Call:**

```c
int32_t rm_interp_check_values(const double *v, size_t n, rm_interp_error_detail *detail);
```

- **Inputs:** the last argument of every call is `detail`, which may be `NULL`.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `v` | `const double *` | any unit | the values to check | not null; `n` elements |
| `n` | `size_t` | count | the number of values | array length |
| `detail` | `rm_interp_error_detail *` | - | where the call writes the details of an error | may be `NULL` |

- **Result:** `int32_t` status: 0 when the values are good, otherwise an error code. For single precision call `rm_interp_check_values_f32`: the same call with `float` in place of `double`, and the `_f32` forms of the descriptors.
- **Errors:** the call returns a status code that is not 0 when:
  - `null_pointer`: a required pointer is `NULL`. Correct it: give a pointer to an array; see the Inputs table.
  - `not_finite`: a number is NaN or infinite. Correct it: replace it with a finite number.

- **Example:**

```c
    int32_t status = rm_interp_check_values(y, 4, NULL);
    printf("status=%d\n", (int)status);
```

```text
status=0
```

- **Method:** It compares the length, then looks at each value once.

### `find_interval`

- **In plain words:** Tells you which piece of the knot list holds your point. Use it when you write your own code to pick a piece.

- **Call:**

```c
int32_t rm_interp_find_interval(const double *x, size_t n, double t, size_t *out, rm_interp_error_detail *detail);
```

- **Inputs:** the last argument of every call is `detail`, which may be `NULL`.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `const double *` | any unit | the knots | not null; `n` elements; at least 2, increasing |
| `n` | `size_t` | count | the number of knots | array length |
| `t` | `double` | unit of `x` | the point | a number |
| `out` | `size_t *` | count | where the call writes the piece number | not null; 1 element |
| `detail` | `rm_interp_error_detail *` | - | where the call writes the details of an error | may be `NULL` |

- **Result:** `int32_t` status. On success `*out` is the piece number, counted from 0. For single precision call `rm_interp_find_interval_f32`: the same call with `float` in place of `double`, and the `_f32` forms of the descriptors.
- **Errors:** the call returns a status code that is not 0 when:
  - `too_few_points`: there are fewer knots than the function needs. Correct it: give more knots.
  - `not_increasing`: a knot is not larger than the knot before it. Correct it: sort the knots and remove repeated knots.
  - `not_finite`: a number is NaN or infinite. Correct it: replace it with a finite number.

- **Example:**

```c
    size_t piece = 99;
    int32_t status = rm_interp_find_interval(x, 4, 3.0, &piece, NULL);
    printf("status=%d piece=%zu\n", (int)status, piece);
```

```text
status=0 piece=2
```

- **Method:** It does a binary search (it halves the search range again and again).

### `linear_eval`

- **In plain words:** Gives you the value and the steepness of the line at one point, in one call.

- **Call:**

```c
int32_t rm_interp_linear_eval(const rm_interp_curve *curve, double t, double *out, rm_interp_error_detail *detail);
```

- **Inputs:** the last argument of every call is `detail`, which may be `NULL`.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `curve` | `const rm_interp_curve *` | - | the knots, values, slopes and outside rule: fields `x`, `y`, `d`, `n`, `extrapolate` | not null; `n` at least 2; the arrays stay valid during the call; `d` may be null for a linear call |
| `t` | `double` | unit of `x` | the point | finite |
| `out` | `double *` | - | where the call writes the result | not null; 2 elements |
| `detail` | `rm_interp_error_detail *` | - | where the call writes the details of an error | may be `NULL` |

The outside rule is the field `extrapolate` of `curve`: `RM_INTERP_EXT_ERROR` (0) or `RM_INTERP_EXT_END_PIECE` (1).

- **Result:** `int32_t` status. On success `out[0]` is the value (unit of `y`) and `out[1]` is the first derivative. For single precision call `rm_interp_linear_eval_f32`: the same call with `float` in place of `double`, and the `_f32` forms of the descriptors.
- **Errors:** the call returns a status code that is not 0 when:
  - `too_few_points`: there are fewer knots than the function needs. Correct it: give more knots.
  - `not_increasing`: a knot is not larger than the knot before it. Correct it: sort the knots and remove repeated knots.
  - `not_finite`: a number is NaN or infinite. Correct it: replace it with a finite number.
  - `null_pointer`: a required pointer is `NULL`. Correct it: give a pointer to an array; see the Inputs table.
  - `outside_grid`: the point is outside the knots and the rule is `RM_INTERP_EXT_ERROR`. Correct it: move the point inside the knots, or use `RM_INTERP_EXT_END_PIECE`.
  - `out_of_range`: the result is too large for the number type. Correct it: scale the data.
  - `invalid_input`: an outside code or an end code is not one of the listed values. Correct it: use one of the listed values.

- **Example:**

```c
    rm_interp_curve curve = {x, y, NULL, 4, RM_INTERP_EXT_ERROR};
    double out[2];
    int32_t status = rm_interp_linear_eval(&curve, 3.0, out, NULL);
    printf("status=%d value=%g d1=%g\n", (int)status, out[0], out[1]);
```

```text
status=0 value=3.5 d1=1.5
```

- **Method:** It finds the piece, then uses the line of that piece.

### `linear_integral`

- **In plain words:** Tells you the area under the line between two points. Use it for a total, such as the distance when you know the speed.

- **Call:**

```c
int32_t rm_interp_linear_integral(const rm_interp_curve *curve, double a, double b, double *out, rm_interp_error_detail *detail);
```

- **Inputs:** the last argument of every call is `detail`, which may be `NULL`.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `curve` | `const rm_interp_curve *` | - | the knots, values, slopes and outside rule: fields `x`, `y`, `d`, `n`, `extrapolate` | not null; `n` at least 2; the arrays stay valid during the call; `d` may be null for a linear call |
| `a` | `double` | unit of `x` | the start point | finite |
| `b` | `double` | unit of `x` | the end point | finite; may be smaller than `a` |
| `out` | `double *` | - | where the call writes the area | not null; 1 element |
| `detail` | `rm_interp_error_detail *` | - | where the call writes the details of an error | may be `NULL` |

The outside rule is the field `extrapolate` of `curve`: `RM_INTERP_EXT_ERROR` (0) or `RM_INTERP_EXT_END_PIECE` (1).

- **Result:** `int32_t` status. On success `out[0]` is the area (unit of `y` times unit of `x`). For single precision call `rm_interp_linear_integral_f32`: the same call with `float` in place of `double`, and the `_f32` forms of the descriptors.
- **Errors:** the call returns a status code that is not 0 when:
  - `too_few_points`: there are fewer knots than the function needs. Correct it: give more knots.
  - `not_increasing`: a knot is not larger than the knot before it. Correct it: sort the knots and remove repeated knots.
  - `not_finite`: a number is NaN or infinite. Correct it: replace it with a finite number.
  - `null_pointer`: a required pointer is `NULL`. Correct it: give a pointer to an array; see the Inputs table.
  - `outside_grid`: the point is outside the knots and the rule is `RM_INTERP_EXT_ERROR`. Correct it: move the point inside the knots, or use `RM_INTERP_EXT_END_PIECE`.
  - `out_of_range`: the result is too large for the number type. Correct it: scale the data.
  - `invalid_input`: an outside code or an end code is not one of the listed values. Correct it: use one of the listed values.

- **Example:**

```c
    rm_interp_curve curve = {x, y, NULL, 4, RM_INTERP_EXT_ERROR};
    double area;
    int32_t status = rm_interp_linear_integral(&curve, 0.0, 4.0, &area, NULL);
    printf("status=%d area=%g\n", (int)status, area);
```

```text
status=0 area=11.5
```

- **Method:** It adds the exact area of each piece (a trapezoid) between the two points.

### `cubic_eval`

- **In plain words:** Gives you the value, the slope and the bend of the curve at one point, in one call.

- **Call:**

```c
int32_t rm_interp_cubic_eval(const rm_interp_curve *curve, double t, double *out, rm_interp_error_detail *detail);
```

- **Inputs:** the last argument of every call is `detail`, which may be `NULL`.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `curve` | `const rm_interp_curve *` | - | the knots, values, slopes and outside rule: fields `x`, `y`, `d`, `n`, `extrapolate` | not null; `n` at least 2; `d` must not be null (the slopes); the arrays stay valid during the call |
| `t` | `double` | unit of `x` | the point | finite |
| `out` | `double *` | - | where the call writes the result | not null; 3 elements |
| `detail` | `rm_interp_error_detail *` | - | where the call writes the details of an error | may be `NULL` |

The outside rule is the field `extrapolate` of `curve`: `RM_INTERP_EXT_ERROR` (0) or `RM_INTERP_EXT_END_PIECE` (1).

- **Result:** `int32_t` status. On success `out[0]` is the value, `out[1]` the first derivative and `out[2]` the second derivative. For single precision call `rm_interp_cubic_eval_f32`: the same call with `float` in place of `double`, and the `_f32` forms of the descriptors.
- **Errors:** the call returns a status code that is not 0 when:
  - `too_few_points`: there are fewer knots than the function needs. Correct it: give more knots.
  - `not_increasing`: a knot is not larger than the knot before it. Correct it: sort the knots and remove repeated knots.
  - `not_finite`: a number is NaN or infinite. Correct it: replace it with a finite number.
  - `null_pointer`: a required pointer is `NULL`. Correct it: give a pointer to an array; see the Inputs table.
  - `outside_grid`: the point is outside the knots and the rule is `RM_INTERP_EXT_ERROR`. Correct it: move the point inside the knots, or use `RM_INTERP_EXT_END_PIECE`.
  - `out_of_range`: the result is too large for the number type. Correct it: scale the data.
  - `invalid_input`: an outside code or an end code is not one of the listed values. Correct it: use one of the listed values.

- **Example:**

```c
    double d[4];
    int32_t status = rm_interp_pchip_slopes(x, y, 4, d, NULL);
    if (status != RM_INTERP_OK) return 1;
    rm_interp_curve curve = {x, y, d, 4, RM_INTERP_EXT_ERROR};
    double out[3];
    status = rm_interp_cubic_eval(&curve, 3.0, out, NULL);
    printf("status=%d value=%g d1=%g d2=%g\n", (int)status, out[0], out[1], out[2]);
```

```text
status=0 value=2.70833 d1=1.45833 d2=1.58333
```

- **Method:** It finds the piece and evaluates its cubic and the derivatives of the cubic.

### `cubic_integral`

- **In plain words:** Tells you the area under the curve between two points.

- **Call:**

```c
int32_t rm_interp_cubic_integral(const rm_interp_curve *curve, double a, double b, double *out, rm_interp_error_detail *detail);
```

- **Inputs:** the last argument of every call is `detail`, which may be `NULL`.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `curve` | `const rm_interp_curve *` | - | the knots, values, slopes and outside rule: fields `x`, `y`, `d`, `n`, `extrapolate` | not null; `n` at least 2; `d` must not be null (the slopes); the arrays stay valid during the call |
| `a` | `double` | unit of `x` | the start point | finite |
| `b` | `double` | unit of `x` | the end point | finite; may be smaller than `a` |
| `out` | `double *` | - | where the call writes the area | not null; 1 element |
| `detail` | `rm_interp_error_detail *` | - | where the call writes the details of an error | may be `NULL` |

The outside rule is the field `extrapolate` of `curve`: `RM_INTERP_EXT_ERROR` (0) or `RM_INTERP_EXT_END_PIECE` (1).

- **Result:** `int32_t` status. On success `out[0]` is the area. For single precision call `rm_interp_cubic_integral_f32`: the same call with `float` in place of `double`, and the `_f32` forms of the descriptors.
- **Errors:** the call returns a status code that is not 0 when:
  - `too_few_points`: there are fewer knots than the function needs. Correct it: give more knots.
  - `not_increasing`: a knot is not larger than the knot before it. Correct it: sort the knots and remove repeated knots.
  - `not_finite`: a number is NaN or infinite. Correct it: replace it with a finite number.
  - `null_pointer`: a required pointer is `NULL`. Correct it: give a pointer to an array; see the Inputs table.
  - `outside_grid`: the point is outside the knots and the rule is `RM_INTERP_EXT_ERROR`. Correct it: move the point inside the knots, or use `RM_INTERP_EXT_END_PIECE`.
  - `out_of_range`: the result is too large for the number type. Correct it: scale the data.
  - `invalid_input`: an outside code or an end code is not one of the listed values. Correct it: use one of the listed values.

- **Example:**

```c
    double d[4];
    int32_t status = rm_interp_pchip_slopes(x, y, 4, d, NULL);
    if (status != RM_INTERP_OK) return 1;
    rm_interp_curve curve = {x, y, d, 4, RM_INTERP_EXT_ERROR};
    double area;
    status = rm_interp_cubic_integral(&curve, 0.0, 4.0, &area, NULL);
    printf("status=%d area=%g\n", (int)status, area);
```

```text
status=0 area=10.7361
```

- **Method:** It adds the exact integral of the cubic of each piece between the two points.

### `cubic_spline_slopes`

- **In plain words:** Makes the slopes of the smoothest curve through your points (a cubic spline: the curve bends without a jump in its slope or its bend). Use it for smooth data without noise.

- **Call:**

```c
int32_t rm_interp_cubic_spline_slopes(const double *x, const double *y, size_t n, rm_interp_end end, double *work, double *d, rm_interp_error_detail *detail);
```

- **Inputs:** the last argument of every call is `detail`, which may be `NULL`.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `const double *` | any unit | the knots | not null; `n` elements; at least 2, finite, increasing |
| `y` | `const double *` | any unit | the known values | not null; `n` elements; finite |
| `n` | `size_t` | count | the number of knots | array length |
| `end` | `rm_interp_end` | - | how the curve ends: field `kind` is `RM_INTERP_END_NOT_A_KNOT` (0), `RM_INTERP_END_NATURAL` (1), `RM_INTERP_END_CLAMPED` (2) or `RM_INTERP_END_SECOND_DERIVATIVE` (3); `left` and `right` matter for the last two | passed by value; any other `kind` gives `invalid_input` |
| `work` | `double *` | - | a buffer for temporary numbers | not null; at least `n` elements; must not overlap another array |
| `d` | `double *` | unit of `y` per unit of `x` | where the call writes the slopes | not null; `n` elements; must not overlap another array |
| `detail` | `rm_interp_error_detail *` | - | where the call writes the details of an error | may be `NULL` |

- **Result:** `int32_t` status. On success `d` holds the slopes. For single precision call `rm_interp_cubic_spline_slopes_f32`: the same call with `float` in place of `double`, and the `_f32` forms of the descriptors.
- **Errors:** the call returns a status code that is not 0 when:
  - `too_few_points`: there are fewer knots than the function needs. Correct it: give more knots.
  - `not_increasing`: a knot is not larger than the knot before it. Correct it: sort the knots and remove repeated knots.
  - `not_finite`: a number is NaN or infinite. Correct it: replace it with a finite number.
  - `null_pointer`: a required pointer is `NULL`. Correct it: give a pointer to an array; see the Inputs table.
  - `out_of_range`: the result is too large for the number type. Correct it: scale the data.
  - `invalid_input`: an outside code or an end code is not one of the listed values. Correct it: use one of the listed values.

- **Example:**

```c
    double d[4], work[4];
    rm_interp_end end = {RM_INTERP_END_NOT_A_KNOT, 0, 0};
    int32_t status = rm_interp_cubic_spline_slopes(x, y, 4, end, work, d, NULL);
    printf("status=%d slopes=%g %g %g %g\n", (int)status, d[0], d[1], d[2], d[3]);
```

```text
status=0 slopes=4.66667 -0.0833333 -1.33333 6.66667
```

- **Method:** It solves a tridiagonal system of equations for the slopes (the Thomas method).

### `periodic_spline_slopes`

- **In plain words:** Makes the slopes for data that repeat, such as the hour of the day or an angle. The curve joins smoothly where the data wrap around.

- **Call:**

```c
int32_t rm_interp_periodic_spline_slopes(const double *x, const double *y, size_t n, double *work, double *d, rm_interp_error_detail *detail);
```

- **Inputs:** the last argument of every call is `detail`, which may be `NULL`.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `const double *` | any unit | the knots | not null; `n` elements; at least 2, finite, increasing |
| `y` | `const double *` | any unit | the known values | not null; `n` elements; finite |
| `n` | `size_t` | count | the number of knots | array length |
| `work` | `double *` | - | a buffer for temporary numbers | not null; at least `2 * n` elements; must not overlap another array |
| `d` | `double *` | unit of `y` per unit of `x` | where the call writes the slopes | not null; `n` elements; must not overlap another array |
| `detail` | `rm_interp_error_detail *` | - | where the call writes the details of an error | may be `NULL` |

- **Result:** `int32_t` status. On success `d` holds the slopes. For single precision call `rm_interp_periodic_spline_slopes_f32`: the same call with `float` in place of `double`, and the `_f32` forms of the descriptors.
- **Errors:** the call returns a status code that is not 0 when:
  - `too_few_points`: there are fewer knots than the function needs. Correct it: give more knots.
  - `not_increasing`: a knot is not larger than the knot before it. Correct it: sort the knots and remove repeated knots.
  - `not_finite`: a number is NaN or infinite. Correct it: replace it with a finite number.
  - `null_pointer`: a required pointer is `NULL`. Correct it: give a pointer to an array; see the Inputs table.
  - `out_of_range`: the result is too large for the number type. Correct it: scale the data.
  - `invalid_input`: an outside code or an end code is not one of the listed values. Correct it: use one of the listed values.
  - `invalid_input`: an argument breaks a rule that no other code names. Correct it: read `reason`, then change the argument.

- **Example:**

```c
    const double yp[] = {1, 3, 2, 1};
    double d[4], work[8];
    int32_t status = rm_interp_periodic_spline_slopes(x, yp, 4, work, d, NULL);
    printf("status=%d slopes=%g %g %g %g\n", (int)status, d[0], d[1], d[2], d[3]);
```

```text
status=0 slopes=1.8 0.75 -1.8 1.8
```

- **Method:** It solves a cyclic tridiagonal system of equations for the slopes.

### `pchip_slopes`

- **In plain words:** Makes slopes that never let the curve overshoot your data. Use it when the data only go up or only go down, such as a running total.

- **Call:**

```c
int32_t rm_interp_pchip_slopes(const double *x, const double *y, size_t n, double *d, rm_interp_error_detail *detail);
```

- **Inputs:** the last argument of every call is `detail`, which may be `NULL`.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `const double *` | any unit | the knots | not null; `n` elements; at least 2, finite, increasing |
| `y` | `const double *` | any unit | the known values | not null; `n` elements; finite |
| `n` | `size_t` | count | the number of knots | array length |
| `d` | `double *` | unit of `y` per unit of `x` | where the call writes the slopes | not null; `n` elements; must not overlap another array |
| `detail` | `rm_interp_error_detail *` | - | where the call writes the details of an error | may be `NULL` |

- **Result:** `int32_t` status. On success `d` holds the slopes. For single precision call `rm_interp_pchip_slopes_f32`: the same call with `float` in place of `double`, and the `_f32` forms of the descriptors.
- **Errors:** the call returns a status code that is not 0 when:
  - `too_few_points`: there are fewer knots than the function needs. Correct it: give more knots.
  - `not_increasing`: a knot is not larger than the knot before it. Correct it: sort the knots and remove repeated knots.
  - `not_finite`: a number is NaN or infinite. Correct it: replace it with a finite number.
  - `null_pointer`: a required pointer is `NULL`. Correct it: give a pointer to an array; see the Inputs table.
  - `out_of_range`: the result is too large for the number type. Correct it: scale the data.

- **Example:**

```c
    double d[4];
    int32_t status = rm_interp_pchip_slopes(x, y, 4, d, NULL);
    printf("status=%d slopes=%g %g %g %g\n", (int)status, d[0], d[1], d[2], d[3]);
```

```text
status=0 slopes=3.5 0 0 3.16667
```

- **Method:** It uses a weighted mean of the neighbour secants (the lines between points), and it sets a slope to 0 where the data change direction.

### `akima_slopes`

- **In plain words:** Makes slopes that follow local changes of the data and are not pulled by a far point. Use it for data with a bump.

- **Call:**

```c
int32_t rm_interp_akima_slopes(const double *x, const double *y, size_t n, double *d, rm_interp_error_detail *detail);
```

- **Inputs:** the last argument of every call is `detail`, which may be `NULL`.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `const double *` | any unit | the knots | not null; `n` elements; at least 2, finite, increasing |
| `y` | `const double *` | any unit | the known values | not null; `n` elements; finite |
| `n` | `size_t` | count | the number of knots | array length |
| `d` | `double *` | unit of `y` per unit of `x` | where the call writes the slopes | not null; `n` elements; must not overlap another array |
| `detail` | `rm_interp_error_detail *` | - | where the call writes the details of an error | may be `NULL` |

- **Result:** `int32_t` status. On success `d` holds the slopes. For single precision call `rm_interp_akima_slopes_f32`: the same call with `float` in place of `double`, and the `_f32` forms of the descriptors.
- **Errors:** the call returns a status code that is not 0 when:
  - `too_few_points`: there are fewer knots than the function needs. Correct it: give more knots.
  - `not_increasing`: a knot is not larger than the knot before it. Correct it: sort the knots and remove repeated knots.
  - `not_finite`: a number is NaN or infinite. Correct it: replace it with a finite number.
  - `null_pointer`: a required pointer is `NULL`. Correct it: give a pointer to an array; see the Inputs table.
  - `out_of_range`: the result is too large for the number type. Correct it: scale the data.

- **Example:**

```c
    double d[4];
    int32_t status = rm_interp_akima_slopes(x, y, 4, d, NULL);
    printf("status=%d slopes=%g %g %g %g\n", (int)status, d[0], d[1], d[2], d[3]);
```

```text
status=0 slopes=3.5 0.363636 0.363636 2.75
```

- **Method:** It uses the Akima (1970) weighted mean of the nearby secants.

### `makima_slopes`

- **In plain words:** Makes slopes like Akima, with less overshoot on flat parts. Use it for data with flat parts and bumps.

- **Call:**

```c
int32_t rm_interp_makima_slopes(const double *x, const double *y, size_t n, double *d, rm_interp_error_detail *detail);
```

- **Inputs:** the last argument of every call is `detail`, which may be `NULL`.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `const double *` | any unit | the knots | not null; `n` elements; at least 2, finite, increasing |
| `y` | `const double *` | any unit | the known values | not null; `n` elements; finite |
| `n` | `size_t` | count | the number of knots | array length |
| `d` | `double *` | unit of `y` per unit of `x` | where the call writes the slopes | not null; `n` elements; must not overlap another array |
| `detail` | `rm_interp_error_detail *` | - | where the call writes the details of an error | may be `NULL` |

- **Result:** `int32_t` status. On success `d` holds the slopes. For single precision call `rm_interp_makima_slopes_f32`: the same call with `float` in place of `double`, and the `_f32` forms of the descriptors.
- **Errors:** the call returns a status code that is not 0 when:
  - `too_few_points`: there are fewer knots than the function needs. Correct it: give more knots.
  - `not_increasing`: a knot is not larger than the knot before it. Correct it: sort the knots and remove repeated knots.
  - `not_finite`: a number is NaN or infinite. Correct it: replace it with a finite number.
  - `null_pointer`: a required pointer is `NULL`. Correct it: give a pointer to an array; see the Inputs table.
  - `out_of_range`: the result is too large for the number type. Correct it: scale the data.

- **Example:**

```c
    double d[4];
    int32_t status = rm_interp_makima_slopes(x, y, 4, d, NULL);
    printf("status=%d slopes=%g %g %g %g\n", (int)status, d[0], d[1], d[2], d[3]);
```

```text
status=0 slopes=2.80769 -0.108108 0 2.15476
```

- **Method:** It uses the modified Akima weights.

### `linear_values_sorted`

- **In plain words:** Gives you the values of a `Linear` curve at many points that are already in order.

- **Call:**

```c
int32_t rm_interp_linear_values_sorted(const rm_interp_curve *curve, const double *t, size_t m, double *out, rm_interp_error_detail *detail);
```

- **Inputs:** the last argument of every call is `detail`, which may be `NULL`.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `curve` | `const rm_interp_curve *` | - | the knots, values, slopes and outside rule: fields `x`, `y`, `d`, `n`, `extrapolate` | not null; `n` at least 2; the arrays stay valid during the call; `d` may be null for a linear call |
| `t` | `const double *` | unit of `x` | the points | not null; `m` elements; finite, in order from small to large |
| `m` | `size_t` | count | the number of points | 0 is allowed |
| `out` | `double *` | unit of `y` | where the call writes the values | not null; `m` elements; must not overlap another array |
| `detail` | `rm_interp_error_detail *` | - | where the call writes the details of an error | may be `NULL` |

The outside rule is the field `extrapolate` of `curve`: `RM_INTERP_EXT_ERROR` (0) or `RM_INTERP_EXT_END_PIECE` (1).

- **Result:** `int32_t` status. On success `out` holds `m` values. On an error, the values before the bad point are written. For single precision call `rm_interp_linear_values_sorted_f32`: the same call with `float` in place of `double`, and the `_f32` forms of the descriptors.
- **Errors:** the call returns a status code that is not 0 when:
  - `too_few_points`: there are fewer knots than the function needs. Correct it: give more knots.
  - `not_increasing`: a knot is not larger than the knot before it. Correct it: sort the knots and remove repeated knots.
  - `not_finite`: a number is NaN or infinite. Correct it: replace it with a finite number.
  - `null_pointer`: a required pointer is `NULL`. Correct it: give a pointer to an array; see the Inputs table.
  - `outside_grid`: the point is outside the knots and the rule is `RM_INTERP_EXT_ERROR`. Correct it: move the point inside the knots, or use `RM_INTERP_EXT_END_PIECE`.
  - `out_of_range`: the result is too large for the number type. Correct it: scale the data.
  - `invalid_input`: an outside code or an end code is not one of the listed values. Correct it: use one of the listed values.
  - `invalid_input`: an argument breaks a rule that no other code names. Correct it: read `reason`, then change the argument.

- **Example:**

```c
    const double t[] = {0.5, 1.5, 3.0};
    double out[3];
    rm_interp_curve curve = {x, y, NULL, 4, RM_INTERP_EXT_ERROR};
    int32_t status = rm_interp_linear_values_sorted(&curve, t, 3, out, NULL);
    printf("status=%d values=%g %g %g\n", (int)status, out[0], out[1], out[2]);
```

```text
status=0 values=2 2.5 3.5
```

- **Method:** It walks forward along the knots once, so it needs time in proportion to the knots plus the points.

### `cubic_values_sorted`

- **In plain words:** Gives you the values of a `PiecewiseCubic` curve at many points that are already in order.

- **Call:**

```c
int32_t rm_interp_cubic_values_sorted(const rm_interp_curve *curve, const double *t, size_t m, double *out, rm_interp_error_detail *detail);
```

- **Inputs:** the last argument of every call is `detail`, which may be `NULL`.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `curve` | `const rm_interp_curve *` | - | the knots, values, slopes and outside rule: fields `x`, `y`, `d`, `n`, `extrapolate` | not null; `n` at least 2; `d` must not be null (the slopes); the arrays stay valid during the call |
| `t` | `const double *` | unit of `x` | the points | not null; `m` elements; finite, in order from small to large |
| `m` | `size_t` | count | the number of points | 0 is allowed |
| `out` | `double *` | unit of `y` | where the call writes the values | not null; `m` elements; must not overlap another array |
| `detail` | `rm_interp_error_detail *` | - | where the call writes the details of an error | may be `NULL` |

The outside rule is the field `extrapolate` of `curve`: `RM_INTERP_EXT_ERROR` (0) or `RM_INTERP_EXT_END_PIECE` (1).

- **Result:** `int32_t` status. On success `out` holds `m` values. On an error, the values before the bad point are written. For single precision call `rm_interp_cubic_values_sorted_f32`: the same call with `float` in place of `double`, and the `_f32` forms of the descriptors.
- **Errors:** the call returns a status code that is not 0 when:
  - `too_few_points`: there are fewer knots than the function needs. Correct it: give more knots.
  - `not_increasing`: a knot is not larger than the knot before it. Correct it: sort the knots and remove repeated knots.
  - `not_finite`: a number is NaN or infinite. Correct it: replace it with a finite number.
  - `null_pointer`: a required pointer is `NULL`. Correct it: give a pointer to an array; see the Inputs table.
  - `outside_grid`: the point is outside the knots and the rule is `RM_INTERP_EXT_ERROR`. Correct it: move the point inside the knots, or use `RM_INTERP_EXT_END_PIECE`.
  - `out_of_range`: the result is too large for the number type. Correct it: scale the data.
  - `invalid_input`: an outside code or an end code is not one of the listed values. Correct it: use one of the listed values.
  - `invalid_input`: an argument breaks a rule that no other code names. Correct it: read `reason`, then change the argument.

- **Example:**

```c
    double d[4];
    int32_t status = rm_interp_pchip_slopes(x, y, 4, d, NULL);
    if (status != RM_INTERP_OK) return 1;
    rm_interp_curve curve = {x, y, d, 4, RM_INTERP_EXT_ERROR};
    const double t[] = {0.5, 1.5, 3.0};
    double out[3];
    status = rm_interp_cubic_values_sorted(&curve, t, 3, out, NULL);
    printf("status=%d values=%g %g %g\n", (int)status, out[0], out[1], out[2]);
```

```text
status=0 values=2.4375 2.5 2.70833
```

- **Method:** It walks forward along the knots once, so it needs time in proportion to the knots plus the points.

### `bilinear`

- **In plain words:** Tells you the height of a surface at one point when you know the heights on a grid. It is simple and fast, and the surface has creases.

- **Call:**

```c
int32_t rm_interp_bilinear(const rm_interp_grid2 *grid, double px, double py, int32_t extrapolate, double *out, rm_interp_error_detail *detail);
```

- **Inputs:** the last argument of every call is `detail`, which may be `NULL`.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `grid` | `const rm_interp_grid2 *` | - | the grid: fields `x`, `nx`, `y`, `ny`, `z`; `z[i * ny + j]` is the value at `(x[i], y[j])` | not null; each axis has at least 2 finite, increasing knots; `z` has `nx * ny` finite values |
| `px` | `double` | unit of `x` | the point, first direction | finite |
| `py` | `double` | unit of `y` | the point, second direction | finite |
| `extrapolate` | `int32_t` | - | the outside rule: `RM_INTERP_EXT_ERROR` (0) or `RM_INTERP_EXT_END_PIECE` (1) | any other value gives `invalid_input` |
| `out` | `double *` | - | where the call writes the result | not null; 3 elements |
| `detail` | `rm_interp_error_detail *` | - | where the call writes the details of an error | may be `NULL` |

- **Result:** `int32_t` status. On success `out[0]` is the value, `out[1]` the slope in the `x` direction and `out[2]` the slope in the `y` direction. For single precision call `rm_interp_bilinear_f32`: the same call with `float` in place of `double`, and the `_f32` forms of the descriptors.
- **Errors:** the call returns a status code that is not 0 when:
  - `too_few_points`: there are fewer knots than the function needs. Correct it: give more knots.
  - `not_increasing`: a knot is not larger than the knot before it. Correct it: sort the knots and remove repeated knots.
  - `not_finite`: a number is NaN or infinite. Correct it: replace it with a finite number.
  - `null_pointer`: a required pointer is `NULL`. Correct it: give a pointer to an array; see the Inputs table.
  - `outside_grid`: the point is outside the knots and the rule is `RM_INTERP_EXT_ERROR`. Correct it: move the point inside the knots, or use `RM_INTERP_EXT_END_PIECE`.
  - `out_of_range`: the result is too large for the number type. Correct it: scale the data.
  - `invalid_input`: an outside code or an end code is not one of the listed values. Correct it: use one of the listed values.

- **Example:**

```c
    const double gx[] = {0, 1};
    const double gy[] = {0, 2};
    const double z[] = {2, 8, 1, 7};
    rm_interp_grid2 grid = {gx, 2, gy, 2, z};
    double out[3];
    int32_t status = rm_interp_bilinear(&grid, 0.5, 1.0, RM_INTERP_EXT_ERROR, out, NULL);
    printf("status=%d value=%g dx=%g dy=%g\n", (int)status, out[0], out[1], out[2]);
```

```text
status=0 value=4.5 dx=-1 dy=3
```

- **Method:** It does linear interpolation in one direction, then in the other.

### `bicubic_slopes`

- **In plain words:** Makes the slopes that `bicubic` needs. Call it once for each grid.

- **Call:**

```c
int32_t rm_interp_bicubic_slopes(const rm_interp_grid2 *grid, double *work, double *slopes, rm_interp_error_detail *detail);
```

- **Inputs:** the last argument of every call is `detail`, which may be `NULL`.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `grid` | `const rm_interp_grid2 *` | - | the grid: fields `x`, `nx`, `y`, `ny`, `z`; `z[i * ny + j]` is the value at `(x[i], y[j])` | not null; each axis has at least 2 finite, increasing knots; `z` has `nx * ny` finite values |
| `work` | `double *` | - | a buffer for temporary numbers | not null; at least `3 * max(nx, ny)` elements |
| `slopes` | `double *` | - | where the call writes the slopes: three blocks of `nx * ny` (slope in x, slope in y, cross slope) | not null; `3 * nx * ny` elements |
| `detail` | `rm_interp_error_detail *` | - | where the call writes the details of an error | may be `NULL` |

- **Result:** `int32_t` status. On success `slopes` holds the numbers that `rm_interp_bicubic` needs. For single precision call `rm_interp_bicubic_slopes_f32`: the same call with `float` in place of `double`, and the `_f32` forms of the descriptors.
- **Errors:** the call returns a status code that is not 0 when:
  - `too_few_points`: there are fewer knots than the function needs. Correct it: give more knots.
  - `not_increasing`: a knot is not larger than the knot before it. Correct it: sort the knots and remove repeated knots.
  - `not_finite`: a number is NaN or infinite. Correct it: replace it with a finite number.
  - `null_pointer`: a required pointer is `NULL`. Correct it: give a pointer to an array; see the Inputs table.
  - `out_of_range`: the result is too large for the number type. Correct it: scale the data.
  - `invalid_input`: an outside code or an end code is not one of the listed values. Correct it: use one of the listed values.

- **Example:**

```c
    const double gx[] = {0, 1};
    const double gy[] = {0, 2};
    const double z[] = {2, 8, 1, 7};
    rm_interp_grid2 grid = {gx, 2, gy, 2, z};
    double work[6], slopes[12];
    int32_t status = rm_interp_bicubic_slopes(&grid, work, slopes, NULL);
    printf("status=%d first=%g last=%g\n", (int)status, slopes[0], slopes[11]);
```

```text
status=0 first=-1 last=0
```

- **Method:** It fits a not-a-knot cubic spline along each row and each column.

### `bicubic`

- **In plain words:** Tells you the height of a smooth surface at one point when you know the heights on a grid. Use it when a surface with creases is not good enough.

- **Call:**

```c
int32_t rm_interp_bicubic(const rm_interp_grid2 *grid, const double *slopes, double px, double py, int32_t extrapolate, double *out, rm_interp_error_detail *detail);
```

- **Inputs:** the last argument of every call is `detail`, which may be `NULL`.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `grid` | `const rm_interp_grid2 *` | - | the grid: fields `x`, `nx`, `y`, `ny`, `z`; `z[i * ny + j]` is the value at `(x[i], y[j])` | not null; each axis has at least 2 finite, increasing knots; `z` has `nx * ny` finite values |
| `slopes` | `const double *` | - | the numbers from `rm_interp_bicubic_slopes` for the same grid | not null; `3 * nx * ny` elements |
| `px` | `double` | unit of `x` | the point, first direction | finite |
| `py` | `double` | unit of `y` | the point, second direction | finite |
| `extrapolate` | `int32_t` | - | the outside rule: `RM_INTERP_EXT_ERROR` (0) or `RM_INTERP_EXT_END_PIECE` (1) | any other value gives `invalid_input` |
| `out` | `double *` | - | where the call writes the result | not null; 3 elements |
| `detail` | `rm_interp_error_detail *` | - | where the call writes the details of an error | may be `NULL` |

- **Result:** `int32_t` status. On success `out[0]` is the value, `out[1]` the slope in the `x` direction and `out[2]` the slope in the `y` direction. For single precision call `rm_interp_bicubic_f32`: the same call with `float` in place of `double`, and the `_f32` forms of the descriptors.
- **Errors:** the call returns a status code that is not 0 when:
  - `too_few_points`: there are fewer knots than the function needs. Correct it: give more knots.
  - `not_increasing`: a knot is not larger than the knot before it. Correct it: sort the knots and remove repeated knots.
  - `not_finite`: a number is NaN or infinite. Correct it: replace it with a finite number.
  - `null_pointer`: a required pointer is `NULL`. Correct it: give a pointer to an array; see the Inputs table.
  - `outside_grid`: the point is outside the knots and the rule is `RM_INTERP_EXT_ERROR`. Correct it: move the point inside the knots, or use `RM_INTERP_EXT_END_PIECE`.
  - `out_of_range`: the result is too large for the number type. Correct it: scale the data.
  - `invalid_input`: an outside code or an end code is not one of the listed values. Correct it: use one of the listed values.

- **Example:**

```c
    const double gx[] = {0, 1};
    const double gy[] = {0, 2};
    const double z[] = {2, 8, 1, 7};
    rm_interp_grid2 grid = {gx, 2, gy, 2, z};
    double work[6], slopes[12], out[3];
    int32_t status = rm_interp_bicubic_slopes(&grid, work, slopes, NULL);
    if (status != RM_INTERP_OK) return 1;
    status = rm_interp_bicubic(&grid, slopes, 0.5, 1.0, RM_INTERP_EXT_ERROR, out, NULL);
    printf("status=%d value=%g dx=%g dy=%g\n", (int)status, out[0], out[1], out[2]);
```

```text
status=0 value=4.5 dx=-1 dy=3
```

- **Method:** It evaluates a cubic patch (a small surface piece) built from the values and the slopes at the four corners of the cell.

## Errors

Each function returns 0 on success. On an error it returns `kind + 256 * (position + 1)`, where `position` counts the arguments of the call from 0, outputs included. With no matching argument the code is the kind alone.

- Kind: `rm_interp_error_kind(code)` (same as `code & 255`). Name of the kind: `rm_interp_error_kind_name(code)`.
- Position: `(code >> 8) - 1`. The value -1 means that no argument applies.
- On an error the outputs are not written (a batch call writes the values before the bad point). Check the status before you read an output.

| Kind | Macro | Name | Meaning |
|---|---|---|---|
| 0 | `RM_INTERP_OK` | `ok` | Success. |
| 1 | `RM_INTERP_TOO_FEW_POINTS` | `too_few_points` | Too few knots. |
| 2 | `RM_INTERP_NOT_INCREASING` | `not_increasing` | The knots do not increase. |
| 3 | `RM_INTERP_NOT_FINITE` | `not_finite` | A number is NaN or infinite. |
| 4 | `RM_INTERP_LENGTH_MISMATCH` | `length_mismatch` | Reserved. The functions do not give it. |
| 5 | `RM_INTERP_BUFFER_TOO_SHORT` | `buffer_too_short` | Reserved. The functions do not give it. |
| 6 | `RM_INTERP_INVALID_INPUT` | `invalid_input` | A code, count, end value or point is not valid. |
| 7 | `RM_INTERP_OUTSIDE_GRID` | `outside_grid` | The point is outside the knots and the rule is `RM_INTERP_EXT_ERROR`. |
| 8 | `RM_INTERP_OUT_OF_RANGE` | `out_of_range` | The result is too large for the number type. |
| 9 | `RM_INTERP_NULL_POINTER` | `null_pointer` | A required pointer is `NULL`. |
| 10 | `RM_INTERP_PANIC` | `panic` | The library caught a Rust panic. |
| 11 | `RM_INTERP_UNKNOWN_ERROR` | `unknown_error` | Another error of the library. |

For more detail, pass a pointer to `rm_interp_error_detail` (208 bytes) as the last argument. The call writes the whole struct on every outcome. Members:

- `code`: the full returned code. `set`: a mask of the numeric members that are valid (`RM_INTERP_DETAIL_EXPECTED` 1, `_FOUND` 2, `_INDEX` 4, `_EXPECTED_VALUE` 8, `_FOUND_VALUE` 16).
- `expected`, `found`, `index`: counts and the place of the first bad element. Check the `set` bit: an index of 0 is a real place.
- `field`: the name of the bad argument (31 characters at most). `reason`: a short text for `invalid_input` (127 characters at most). Both end with a zero byte.
- Use one struct for each call in progress, also on other threads.

## Number types

- `double` is the main type. The `_f32` functions use `float`: the same names with the ending `_f32`.
- Counts are `size_t`. A count that is too large for the arrays gives `invalid_input`.
- An array must be live, aligned, and long enough for the count that the Inputs table gives. The library cannot detect a short array.
- An output or work array must not overlap another array.
- The library keeps no state. Calls on different threads are safe when their output arrays are different.

## Accuracy

Each result has the bits of the Rust result for the same input, on every platform. A test replays the test data of the crate through the C functions and compares every bit. The Rust crate was compared with exact arithmetic. The largest error was 0.1254 (`f64`) and 0.1215 (`f32`) of the error that the tests allow. A value of 1 or less passes.

## Release notes

- **Unreleased:** a plain-language page for each function (this page and the Rust page).
- The C library has no release in a package registry. Build it from a checkout.

The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-interp/blob/main/CHANGELOG.md).

## Help

Ask a question or report a fault on [the issues page](https://github.com/ricemath/ricemath-interp/issues).

## Technical notes

Build the static and shared libraries from the repository root:

```sh
cargo build --release -p ricemath-interp-capi
```

For a program named `prog.c`, link the static library:

```sh
cc -std=c99 -I capi/include prog.c target/release/libricemath_interp_capi.a -ldl -lpthread -lm -o prog
./prog
```

Or link and run with the shared library:

```sh
cc -std=c99 -I capi/include prog.c -L target/release -lricemath_interp_capi -lm -o prog
LD_LIBRARY_PATH=target/release ./prog
```

A `no_std` build of the C library is not made yet. The Rust core supports
`no_std`; the C boundary uses the standard library for panic handling. Unsafe code is confined to the C boundary; the core
forbids unsafe code.

#### Functions and descriptors

The name rule is `rm_interp_<function>` for f64 (`double`), with the ending
`_f32` for f32 (`float`). All 17 computational functions below return `int32_t`
status. The table gives the C arguments in declaration order for f64; f32
replaces `double` with `float` and descriptor types with their `_f32` forms.
Each function also takes a final `rm_interp_error_detail *detail`, omitted
from the tables below; pass `NULL` to omit details.
Rust item paths are relative to `ricemath_interp`.

| Group | C function | C arguments | Rust item called |
|---|---|---|---|
| Grid | `rm_interp_check_grid` | `const double *x, size_t n, size_t min_points` | `grid::check_grid` |
| Grid | `rm_interp_check_values` | `const double *v, size_t n` | `grid::check_values` |
| Grid | `rm_interp_find_interval` | `const double *x, size_t n, double t, size_t *out` | `grid::check_grid`, then `grid::find_interval` |
| Curve | `rm_interp_linear_eval` | `const rm_interp_curve *curve, double t, double *out` | `linear::Linear::new`, `Linear::eval` |
| Curve | `rm_interp_linear_integral` | `const rm_interp_curve *curve, double a, double b, double *out` | `linear::Linear::new`, `Linear::integral` |
| Curve | `rm_interp_cubic_eval` | `const rm_interp_curve *curve, double t, double *out` | `cubic::PiecewiseCubic::new`, `PiecewiseCubic::eval` |
| Curve | `rm_interp_cubic_integral` | `const rm_interp_curve *curve, double a, double b, double *out` | `cubic::PiecewiseCubic::new`, `PiecewiseCubic::integral` |
| Slopes | `rm_interp_cubic_spline_slopes` | `const double *x, const double *y, size_t n, rm_interp_end end, double *work, double *d` | `spline::cubic_spline_slopes` |
| Slopes | `rm_interp_periodic_spline_slopes` | `const double *x, const double *y, size_t n, double *work, double *d` | `periodic::periodic_spline_slopes` |
| Slopes | `rm_interp_pchip_slopes` | `const double *x, const double *y, size_t n, double *d` | `pchip::pchip_slopes` |
| Slopes | `rm_interp_akima_slopes` | `const double *x, const double *y, size_t n, double *d` | `akima::akima_slopes` |
| Slopes | `rm_interp_makima_slopes` | `const double *x, const double *y, size_t n, double *d` | `akima::makima_slopes` |
| Batch | `rm_interp_linear_values_sorted` | `const rm_interp_curve *curve, const double *t, size_t m, double *out` | `batch::linear_values_sorted` on `Linear::new` |
| Batch | `rm_interp_cubic_values_sorted` | `const rm_interp_curve *curve, const double *t, size_t m, double *out` | `batch::cubic_values_sorted` on `PiecewiseCubic::new` |
| 2-D | `rm_interp_bilinear` | `const rm_interp_grid2 *grid, double px, double py, int32_t extrapolate, double *out` | `bilinear::bilinear` |
| 2-D | `rm_interp_bicubic_slopes` | `const rm_interp_grid2 *grid, double *work, double *slopes` | `bicubic::bicubic_slopes` |
| 2-D | `rm_interp_bicubic` | `const rm_interp_grid2 *grid, const double *slopes, double px, double py, int32_t extrapolate, double *out` | `bicubic::bicubic` |

`rm_interp_curve` holds `const double *x, *y, *d`, `size_t n`, and
`int32_t extrapolate`. Linear calls ignore `d`, which may be null. Cubic calls
require the knot slopes in `d`. The descriptor borrows the arrays for the call.

`rm_interp_end` holds `int32_t kind` and `double left, right`; it is passed by
value. `rm_interp_grid2` holds `const double *x`, `size_t nx`,
`const double *y`, `size_t ny`, and `const double *z`. Grid values are row-major:
`z[i * ny + j]` is the value at `(x[i], y[j])`. Each descriptor has an `_f32`
form with the same fields and `float` in place of `double`.

| Outside code (`extrapolate`) | Value | Rust rule |
|---|---|---|
| `RM_INTERP_EXT_ERROR` | 0 | `Extrapolate::Error`: reject points outside the grid |
| `RM_INTERP_EXT_END_PIECE` | 1 | `Extrapolate::EndPiece`: evaluate the end piece outside the grid |

| End code (`kind`) | Value | Rust condition; meaning of `left`, `right` |
|---|---|---|
| `RM_INTERP_END_NOT_A_KNOT` | 0 | `EndCondition::NotAKnot`; ignored |
| `RM_INTERP_END_NATURAL` | 1 | `EndCondition::Natural`; ignored |
| `RM_INTERP_END_CLAMPED` | 2 | `EndCondition::Clamped`; endpoint slopes |
| `RM_INTERP_END_SECOND_DERIVATIVE` | 3 | `EndCondition::SecondDerivative`; endpoint second derivatives |

Other outside or end codes return kind `RM_INTERP_INVALID_INPUT`.

#### Storage and lengths

Counts give all array lengths. Callers must supply live, correctly aligned,
readable input storage and writable output/work storage for at least the
following element counts. The library cannot detect an undersized allocation.
An output or work array must not overlap another array, including a descriptor.
Required null pointers return kind `RM_INTERP_NULL_POINTER`, even for zero counts.
The ignored `d` of a linear call is the exception.

| Calls / arrays | Element count |
|---|---|
| Grid checks: `x` or `v`; interval lookup: `x` | `n` |
| All 1-D slope calls: `x`, `y`, `d` | `n` each |
| Cubic spline `work` | `n` |
| Periodic spline `work` | `2 n` |
| Curve and batch descriptor: `x`, `y`, and cubic `d` | `n` each |
| Linear eval `out` | 2: value, first derivative |
| Cubic eval `out` | 3: value, first derivative, second derivative |
| Linear or cubic integral `out` | 1 |
| Interval lookup `out` | 1 `size_t` interval index |
| Sorted batch `t`, `out` | `m` each |
| Every 2-D call: `x`, `y` | `nx`, `ny` respectively |
| Every 2-D call: `z` | `nx * ny` |
| Bicubic `slopes` (written by `bicubic_slopes`, read by `bicubic`) | `3 * nx * ny` |
| Bicubic slope `work` | `3 * max(nx, ny)` |
| Bilinear or bicubic `out` | 3: value, derivative in x, derivative in y |

The bicubic slope array contains three consecutive blocks of `nx * ny` elements:
`zx`, `zy`, `zxy`, each in the same row-major order as `z`.
1-D interpolation requires `n >= 2`; periodic slopes require `n >= 3` and
exact equality of the first and last values. Each 2-D axis requires at least
two knots. Grids must be finite and strictly increasing; values and given
slopes must be finite. Sorted batch points must be nondecreasing; `m = 0` is
allowed with non-null pointers. Excessive counts, multiplication overflow, or
array byte lengths exceeding `isize::MAX` return kind `RM_INTERP_INVALID_INPUT`.
`check_grid` uses the caller's `min_points`; interval lookup checks at least
two knots before calling the Rust lookup.

#### Status and error handling

| Macro | Value | `rm_interp_status_name` | Meaning |
|---|---|---|---|
| `RM_INTERP_OK` | 0 | `ok` | Success |
| `RM_INTERP_TOO_FEW_POINTS` | 1 | `too_few_points` | Too few knots |
| `RM_INTERP_NOT_INCREASING` | 2 | `not_increasing` | Grid order fails |
| `RM_INTERP_NOT_FINITE` | 3 | `not_finite` | Nonfinite array element |
| `RM_INTERP_LENGTH_MISMATCH` | 4 | `length_mismatch` | Reserved length error |
| `RM_INTERP_BUFFER_TOO_SHORT` | 5 | `buffer_too_short` | Reserved work capacity error |
| `RM_INTERP_INVALID_INPUT` | 6 | `invalid_input` | Invalid code, count, endpoint or query |
| `RM_INTERP_OUTSIDE_GRID` | 7 | `outside_grid` | Query outside with the error rule |
| `RM_INTERP_OUT_OF_RANGE` | 8 | `out_of_range` | Computed result is not finite |
| `RM_INTERP_NULL_POINTER` | 9 | `null_pointer` | Required pointer is null |
| `RM_INTERP_PANIC` | 10 | `panic` | Caught Rust panic |
| `RM_INTERP_UNKNOWN_ERROR` | 11 | `unknown_error` | Other Rust error |

The statuses `LENGTH_MISMATCH` and `BUFFER_TOO_SHORT` are not given by these
functions: counts determine the slices' lengths. They cannot protect against
incorrect storage supplied by the caller. Unknown status numbers have the name
`unknown`. `const char *rm_interp_status_name(int32_t status)` and
`const char *rm_interp_version(void)` return static NUL-terminated strings;
do not free them. The latter reports the Rust core version.

On success, outputs are written. On error, scalar and point outputs remain
unwritten (all two or three entries of a point output). Slopes and work arrays
are unspecified after an error. A batch writes the prefix before the bad point;
outputs from the bad point onward remain unwritten. Check the status before
using outputs.

Each computing call returns 0 on success, otherwise `kind + 256 * (position + 1)`. The kind numbers above stay fixed. Position is the
zero-based argument position among **all** C arguments, including outputs.
Without an applicable argument the code is the kind alone. Decode with
`rm_interp_error_kind(code)` (`code & 255`),
`rm_interp_error_kind_name(code)` (static kind text), and `(code >> 8) - 1`
(position, or -1 when absent). Unknown kinds have the name `unknown`.
`rm_interp_status_name` takes a kind, rather than a complete code.

| Calls (also `_f32`) | Arguments in position order, starting at 0 |
|---|---|
| `cubic_spline_slopes` | x, y, n, end, work, d |
| `periodic_spline_slopes` | x, y, n, work, d |
| `pchip_slopes`, `akima_slopes`, `makima_slopes` | x, y, n, d |
| `check_grid` | x, n, min_points |
| `check_values` | v, n |
| `find_interval` | x, n, t, out |
| `linear_eval`, `cubic_eval` | curve, t, out |
| `linear_integral`, `cubic_integral` | curve, a, b, out |
| `linear_values_sorted`, `cubic_values_sorted` | curve, t, m, out |
| `bilinear` | grid, px, py, extrapolate, out |
| `bicubic_slopes` | grid, work, slopes |
| `bicubic` | grid, slopes, px, py, extrapolate, out |

The core names x, y, d, n and extrapolate alias curve in curve calls, including
null fields. The names x, y, z, nx and ny alias grid in grid calls, including
null fields. In check_values, y aliases v. The core name p aliases px when px
is nonfinite, otherwise py; px is checked first. Unmatched names have no position.
Out-of-range always carries kind 8 alone, even for d or slopes: it names a result.
Outside-grid, panic and unknown core errors likewise carry only their kinds.
Null pointers carry kind 9 and their argument position; the null-check order is unchanged.

The code alone can be passed to and decoded on any thread. No error is stored. It does not carry which field of *curve or *grid is wrong, the index of the first
bad element, expected/found counts, the result name of out_of_range, or reason text.

Rust unwinding panics are caught at the boundary and return `RM_INTERP_PANIC`;
no unwind crosses into C. An aborting panic terminates the process. Invalid
non-null pointers or overlapping arrays violate the caller contract and are
not made safe by panic handling.

Threads share no mutable library state;
callers must synchronize shared arrays, and each call's writable arrays must
be exclusive for the call.

#### Error details

All 34 fallible functions take `rm_interp_error_detail *detail` as their last
argument. It may be `NULL`. `rm_interp_status_name`, `rm_interp_error_kind`,
`rm_interp_error_kind_name` and `rm_interp_version` have no detail argument.
The same C layout serves both precisions and has size **208 bytes**:

| C member | Offset in bytes |
|---|---|
| `int32_t code` | 0 |
| `uint32_t set` | 4 |
| `uint64_t expected` | 8 |
| `uint64_t found` | 16 |
| `uint64_t index` | 24 |
| `double expected_value` | 32 |
| `double found_value` | 40 |
| `char field[32]` | 48 |
| `char reason[128]` | 80 |

`code` is the complete returned code. `set` is a mask of valid numeric fields:

| Bit macro (`RM_INTERP_DETAIL_` prefix) | Value | Member |
|---|---|---|
| `EXPECTED` | 1 | `expected` |
| `FOUND` | 2 | `found` |
| `INDEX` | 4 | `index` |
| `EXPECTED_VALUE` | 8 | `expected_value` |
| `FOUND_VALUE` | 16 | `found_value` |

For core interpolation errors, `TooFewPoints` and `BufferTooShort` set
`expected` to `needed` and `found` to the supplied count. `LengthMismatch`
sets `expected` to the required count and `found` to `got`. `NotIncreasing`
and `NotFinite` set `index` to the first bad element, including index 0:
check the bit rather than treating zero as absent. Counts that cannot fit in
`uint64_t` are omitted. Interpolation errors never set the two value bits;
the corresponding doubles stay zero. Unset numeric fields are zero.

The code identifies the C argument, while `field` preserves the core name
before aliasing: for example, `x` for a bad grid in `*curve`, `p` for a bad
`px` or `py`, and the result name (`d`, `slopes` or `value`) for
`out_of_range`. `check_values` reports core field `y` for C argument `v`.
`InvalidInput` also supplies its core `reason`. `OutsideGrid` has empty
field and reason text. Both strings are NUL-terminated UTF-8, truncated only
at character boundaries to 31 and 127 bytes respectively, then zero-filled.

Each call writes the whole struct once on every outcome without reading its
previous contents. Success clears every byte to zero. Validation and computation
precede successful output writes; detail is written last before returning the code.
Supply aligned writable storage that overlaps no argument, array or descriptor.
Use one struct per call in progress, including concurrent calls, and read it
after the call returns. The library keeps no stored error or mutable state;
the caller owns the result and may pass it between threads.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-interp/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-interp/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
