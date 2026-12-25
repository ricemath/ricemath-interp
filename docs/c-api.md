# ricemath-interp, for C

**Languages:** [Rust](https://github.com/ricemath/ricemath-interp/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-interp/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-interp/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-interp/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-interp/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-interp/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-interp/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-interp/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-interp/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-interp/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-interp/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-interp/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-interp/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-interp/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-interp/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-interp/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-interp/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-interp/blob/main/docs/pages/under-construction.md#vb)

Interpolation in C: find a value between the points that you know, with checked inputs. The library is a thin C layer over the Rust crate. Each result has the bits of the corresponding Rust result.

Sometimes you know a value at only a few places. For example, you measure the temperature at 8:00, 12:00 and 16:00. You want to know the temperature at 10:30. This library works out that missing value. This is called interpolation. It also tells you how fast the value changes, and the total amount that builds up over a range. Engineers, scientists and programmers use it for sensor data, tables and curves. Example: you have the speed of a car at every 10 seconds. You ask the library for the speed at 25 seconds, and for the distance that the car drove in the first minute. The library checks your numbers and gives you an error, not a wrong answer, when they are bad.

Every function has a double precision form (`double`, name `rm_interp_<function>`) and a single precision form (`float`, name ending in `_f32`). The header `capi/include/ricemath_interp.h` also works in C++ (C++11 or later).

Words to know: a **knot** is a place where you know the value. A **grid** is the list of all knots, and it must increase. A **slope** (derivative) is how fast the value changes. An **integral** is the area under the curve. **Extrapolation** is finding a value outside the knots.

## Install

The library is in this repository. It is in no package registry. Build it from a checkout, from the repository root:

```sh
cargo build --release -p ricemath-interp-capi
```

- You need a Rust toolchain (version 1.85 or later) and a C99 compiler (or a C++11 compiler). The commands below are for Linux.
- The build makes a static library, `target/release/libricemath_interp_capi.a`, and a shared library, `target/release/libricemath_interp_capi.so`.
- Add the header to your program:

```h
#include "ricemath_interp.h"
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

## Prebuilt archives

Prebuilt archives are on the releases page: <https://github.com/ricemath/ricemath-interp/releases>.

- A tag that starts with `v` or `c-v` makes the release workflow build the archives.
- The archive name is `ricemath-interp-capi-<version>-<target>.tar.gz`. On Windows it is `ricemath-interp-capi-<version>-<target>.zip`.
- Each archive holds `include/ricemath_interp.h`, the shared and static libraries in `lib/`, `LICENSE-MIT`, `LICENSE-APACHE` and `NOTICE`.
- The supported targets are:
  - `x86_64-unknown-linux-gnu`
  - `aarch64-unknown-linux-gnu`
  - `x86_64-apple-darwin`
  - `aarch64-apple-darwin`
  - `x86_64-pc-windows-msvc`
  - `aarch64-pc-windows-msvc`
- Each release has a file `SHA256SUMS.txt`. Download it into the same folder as the archives. Then verify the archives:

```sh
sha256sum -c SHA256SUMS.txt
```

### Archive table

A release has 10 archives. The normal archive of each target comes first. It runs on every processor of its family, and it is the recommended one. The other archives are for a fixed processor level.

| Archive | Target | Level | Use |
| --- | --- | --- | --- |
| `ricemath-interp-capi-<version>-<target>` | all 6 targets | baseline | Normal and recommended. |
| `ricemath-interp-capi-<version>-x86_64-unknown-linux-gnu-x86-64-v3` | Linux x86-64 | x86-64-v3 | Processors with AVX2. |
| `ricemath-interp-capi-<version>-x86_64-unknown-linux-gnu-x86-64-v4` | Linux x86-64 | x86-64-v4 | Processors with AVX-512. |
| `ricemath-interp-capi-<version>-x86_64-pc-windows-msvc-x86-64-v3` | Windows x86-64 | x86-64-v3 | Processors with AVX2. |
| `ricemath-interp-capi-<version>-x86_64-pc-windows-msvc-x86-64-v4` | Windows x86-64 | x86-64-v4 | Processors with AVX-512. |

The level builds use `-C target-cpu=<level> -C target-feature=-fma`, so no fused multiply-add changes a result bit. Each one is replayed against the results of the baseline build before it is packed. If the build machine has no AVX-512, the v4 archive is built and not run. The release text then has a line `<target> <level>: built and not run`.

To see the level of a processor on Linux, run `/lib64/ld-linux-x86-64.so.2 --help`. The end of the output lists `x86-64-v3 (supported, searched)` and `x86-64-v4 (supported, searched)` for the levels that the processor has.

A program stops on a processor below the level of its archive (illegal instruction). Use the baseline archive when you do not know the processor.

## Quick start

A program that gets a result:

```c
#include <stdio.h>
#include "ricemath_interp.h"

int main(void)
{
    const double x[] = {0, 1, 2, 4};
    const double y[] = {1, 3, 2, 5};
    rm_interp_curve curve = { .x = x, .y = y, .d = NULL, .n = 4, .extrapolate = RM_INTERP_EXT_ERROR };
    double out[2];
    int32_t code = rm_interp_linear_eval(&curve, 3.0, out, NULL);
    if (code != RM_INTERP_OK) {
        printf("error %d\n", (int)code);
        return 1;
    }
    printf("value %g, slope %g\n", out[0], out[1]);
    return 0;
}
```

```text
value 3.5, slope 1.5
```

A program that shows an error. The point 9 is outside the knots, so the call returns an error code. The detail record tells more:

```c
#include <stdio.h>
#include "ricemath_interp.h"

int main(void)
{
    const double x[] = {0, 1, 2, 4};
    const double y[] = {1, 3, 2, 5};
    rm_interp_curve curve = { .x = x, .y = y, .d = NULL, .n = 4, .extrapolate = RM_INTERP_EXT_ERROR };
    double out[2];
    rm_interp_error_detail detail;
    int32_t code = rm_interp_linear_eval(&curve, 9.0, out, &detail);
    printf("code %d, kind %s, position %d\n", (int)code, rm_interp_error_kind_name(code), (code >> 8) - 1);
    printf("detail: code %d, field '%s', reason '%s'\n", (int)detail.code, detail.field, detail.reason);
    return 0;
}
```

```text
code 7, kind outside_grid, position -1
detail: code 7, field '', reason ''
```

## Functions

All 17 computing functions return `int32_t`: 0 (`RM_INTERP_OK`) on success, otherwise an error code (see Errors). Each function takes a last argument `rm_interp_error_detail *detail`. It may be `NULL`. The tables below leave it out.
The single precision form of a function has the same name with `_f32`, and `float` in place of `double`. The descriptor types have `_f32` forms too.

| Function | Use |
|---|---|
| [`check_grid`](#check_grid), [`check_values`](#check_values), [`find_interval`](#find_interval) | Check inputs and find an interval. |
| [`linear_eval`](#linear_eval), [`linear_integral`](#linear_integral) | Linear value, first derivative and integral. |
| [`cubic_eval`](#cubic_eval), [`cubic_integral`](#cubic_integral) | Cubic Hermite value, derivatives and integral from given slopes. |
| [`cubic_spline_slopes`](#cubic_spline_slopes), [`periodic_spline_slopes`](#periodic_spline_slopes) | Slopes of a cubic spline. |
| [`pchip_slopes`](#pchip_slopes), [`akima_slopes`](#akima_slopes), [`makima_slopes`](#makima_slopes) | Slopes of PCHIP, Akima and makima. |
| [`linear_values_sorted`](#linear_values_sorted), [`cubic_values_sorted`](#cubic_values_sorted) | Values at many sorted points. |
| [`bilinear`](#bilinear) | Bilinear value and partial derivatives on a grid. |
| [`bicubic_slopes`](#bicubic_slopes), [`bicubic`](#bicubic) | Bicubic slopes and value on a grid. |

In C, `linear_eval` and `cubic_eval` take a curve descriptor and give the value and the derivatives together. So there is no curve object and no separate value or derivative call. `cubic_eval` and `cubic_integral` are the C forms of `PiecewiseCubic::eval` and `PiecewiseCubic::integral`. Their sections give the plain words of those functions.

Not in this language: Linear::new, Linear::value, Linear::derivative, PiecewiseCubic::new, PiecewiseCubic::eval, PiecewiseCubic::integral, PiecewiseCubic::value, PiecewiseCubic::derivative, PiecewiseCubic::second_derivative

### Types and memory

- `rm_interp_curve` holds `const double *x, *y, *d`, `size_t n` and `int32_t extrapolate`. The arrays have `n` elements. Linear calls ignore `d`, which may be null. Cubic calls need the slopes in `d`. The descriptor borrows the arrays for the call.
- `rm_interp_grid2` holds `const double *x`, `size_t nx`, `const double *y`, `size_t ny` and `const double *z`. The values are row by row: `z[i * ny + j]` is the value at `(x[i], y[j])`.
- `rm_interp_end` holds `int32_t kind` and `double left, right`. It is passed by value.
- The outside rule (`extrapolate`): `RM_INTERP_EXT_ERROR` (0) rejects points outside the grid. `RM_INTERP_EXT_END_PIECE` (1) continues the end piece. Other values give `invalid_input`.
- The end kind (`kind`): `RM_INTERP_END_NOT_A_KNOT` (0) and `RM_INTERP_END_NATURAL` (1) ignore `left` and `right`. `RM_INTERP_END_CLAMPED` (2) takes the slopes at the ends. `RM_INTERP_END_SECOND_DERIVATIVE` (3) takes the second derivatives at the ends. Other values give `invalid_input`.
- **Who owns the memory:** you do. The library keeps no pointer after the call and allocates no memory that you must free. You give live, aligned input arrays and writable output and work arrays of the sizes below. The library cannot detect an array that is too small. An output or work array must not overlap another array or a descriptor.
- **Null pointers:** every pointer must be non-null, with these exceptions: `detail` may be `NULL`, and `d` of a linear call may be `NULL`. A null pointer gives `null_pointer`, even when the count is 0.
- The strings that `rm_interp_status_name`, `rm_interp_error_kind_name` and `rm_interp_version` return are static. Do not free them.

Array sizes (number of elements):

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

The bicubic slope array has three blocks of `nx * ny` elements: `zx`, `zy`, `zxy`, each in the same order as `z`.
1-D interpolation needs `n >= 2`. Periodic slopes need `n >= 3` and equal first and last values. Each 2-D axis needs at least two knots. Grids must be finite and strictly increasing. Values and given slopes must be finite. Sorted batch points must not decrease. `m = 0` is allowed with non-null pointers. A count that is too large gives `invalid_input`.
Each example below is a block of statements that has its own arrays. The test wraps it in `main` with `stdio.h` and the header.

### `check_grid`

- **In plain words:** Tells you if a list of knots is good to use. Use it when the list comes from a file or a user.

- **Call:** `int32_t rm_interp_check_grid(const double *x, size_t n, size_t min_points, rm_interp_error_detail *detail);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `const double *` | any | The knots to check. | Not null; `n` elements. |
| `n` | `size_t` | count | The number of knots. | Not too large. |
| `min_points` | `size_t` | count | The least number of knots that you accept. | A whole number. |

- **Result:** `int32_t` status. 0 means that the list is good.
- **Errors:** `too_few_points` (fewer than `min_points` knots: give more knots), `not_finite` (a knot is `NaN` or infinite: remove it), `not_increasing` (a knot is not larger than the knot before it: sort the knots and remove repeats), `null_pointer` (`x` is null).
- **Example:**

```c
const double x[] = {0, 1, 2, 4};
int32_t status = rm_interp_check_grid(x, 4, 2, NULL);
printf("%d %s\n", (int)status, rm_interp_status_name(status));
```

```text
0 ok
```

- **Method:** It counts the knots, then looks at each knot once.

### `check_values`

- **In plain words:** Tells you if a list of values is good to use with a list of knots. Use it before you give the values to a function.

- **Call:** `int32_t rm_interp_check_values(const double *v, size_t n, rm_interp_error_detail *detail);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `v` | `const double *` | any | The values to check. | Not null; `n` elements. |
| `n` | `size_t` | count | The number of values. | Normally the number of knots. |

- **Result:** `int32_t` status. 0 means that the list is good.
- **Errors:** `not_finite` (a value is `NaN` or infinite: replace it), `null_pointer` (`v` is null).
- **Example:**

```c
const double v[] = {1, 3, 2, 5};
int32_t status = rm_interp_check_values(v, 4, NULL);
printf("%d %s\n", (int)status, rm_interp_status_name(status));
```

```text
0 ok
```

- **Method:** It compares the length, then looks at each value once.

### `find_interval`

- **In plain words:** Tells you which piece of the knot list holds your point. Use it when you write your own code to pick a piece.

- **Call:** `int32_t rm_interp_find_interval(const double *x, size_t n, double t, size_t *out, rm_interp_error_detail *detail);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `const double *` | any | The knots. | Not null; at least 2, increasing. |
| `n` | `size_t` | count | The number of knots. | At least 2. |
| `t` | `double` | same as `x` | The point. | None. |
| `out` | `size_t *` | count | Where the function writes the piece number. | Not null; 1 element. |

- **Result:** The piece number is in `*out`, counted from 0. A point on an inner knot belongs to the piece on its right. A point left of the first knot gives 0. A point at or right of the last knot gives the last piece.
- **Errors:** `too_few_points`, `not_increasing` or `not_finite` when the knots are bad: correct the knots. `null_pointer` when a pointer is null. A point outside the knots gives an end piece, not an error, so do not use the answer as proof that the point is inside.
- **Example:**

```c
const double x[] = {0, 1, 2, 4};
size_t piece = 0;
int32_t status = rm_interp_find_interval(x, 4, 3.0, &piece, NULL);
printf("%d %zu\n", (int)status, piece);
```

```text
0 2
```

- **Method:** It does a binary search (it halves the search range again and again).

### `linear_eval`

- **In plain words:** Gives you the value and the steepness of the line at one point, in one call.

- **Call:** `int32_t rm_interp_linear_eval(const rm_interp_curve *curve, double t, double *out, rm_interp_error_detail *detail);` The single precision form is `rm_interp_linear_eval_f32` with `rm_interp_curve_f32`, `float t` and `float *out`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `curve` | `const rm_interp_curve *` | none | The knots and values, and the outside rule. `d` is ignored and may be null. | Not null; at least 2 knots, finite, increasing. |
| `t` | `double` | same as `curve->x` | The point. | Finite. |
| `out` | `double *` | none | Where the function writes the result. | Not null; 2 elements. |

- **Result:** `out[0]` is the value, in the unit of `y`. `out[1]` is the slope, in the unit of `y` divided by the unit of `x`. At a knot you get the slope of the piece on its right.
- **Errors:** `too_few_points`, `not_increasing`, `not_finite` (correct the knots or values), `invalid_input` (`t` is not finite, or the outside rule is not 0 or 1), `outside_grid` (`t` is outside the knots and the rule is `RM_INTERP_EXT_ERROR`: give a point inside or use `RM_INTERP_EXT_END_PIECE`), `out_of_range` (the result is too large for the number type), `null_pointer`.
- **Example:**

```c
const double x[] = {0, 1, 2, 4};
const double y[] = {1, 3, 2, 5};
rm_interp_curve curve = { .x = x, .y = y, .d = NULL, .n = 4, .extrapolate = RM_INTERP_EXT_ERROR };
double out[2];
rm_interp_linear_eval(&curve, 3.3, out, NULL);
printf("f64: %.17g %g\n", out[0], out[1]);
const float xf[] = {0, 1, 2, 4};
const float yf[] = {1, 3, 2, 5};
rm_interp_curve_f32 curvef = { .x = xf, .y = yf, .d = NULL, .n = 4, .extrapolate = RM_INTERP_EXT_ERROR };
float outf[2];
rm_interp_linear_eval_f32(&curvef, 3.3f, outf, NULL);
printf("f32: %.9g %g\n", outf[0], outf[1]);
```

```text
f64: 3.9499999999999997 1.5
f32: 3.94999981 1.5
```

- **Method:** It finds the piece, then uses the line of that piece.

### `linear_integral`

- **In plain words:** Tells you the area under the line between two points. Use it for a total, such as the distance when you know the speed.

- **Call:** `int32_t rm_interp_linear_integral(const rm_interp_curve *curve, double a, double b, double *out, rm_interp_error_detail *detail);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `curve` | `const rm_interp_curve *` | none | The knots and values, and the outside rule. | Not null; at least 2 knots, finite, increasing. |
| `a` | `double` | same as `x` | The start point. | Finite. |
| `b` | `double` | same as `x` | The end point. | Finite. It may be smaller than `a`; then the sign changes. |
| `out` | `double *` | none | Where the function writes the area. | Not null; 1 element. |

- **Result:** `out[0]` is the area, in the unit of `y` times the unit of `x`.
- **Errors:** The errors of `linear_eval`. `invalid_input` means that `a` or `b` is not finite. `outside_grid` means that a point is outside the knots and the rule is `RM_INTERP_EXT_ERROR`.
- **Example:**

```c
const double x[] = {0, 1, 2, 4};
const double y[] = {1, 3, 2, 5};
rm_interp_curve curve = { .x = x, .y = y, .d = NULL, .n = 4, .extrapolate = RM_INTERP_EXT_ERROR };
double area;
rm_interp_linear_integral(&curve, 0.0, 4.0, &area, NULL);
printf("%g\n", area);
```

```text
11.5
```

- **Method:** It adds the exact area of each piece (a trapezoid) between the two points.

### `cubic_eval`

- **In plain words:** Gives you the value, the slope and the bend of the curve at one point, in one call.

- **Call:** `int32_t rm_interp_cubic_eval(const rm_interp_curve *curve, double t, double *out, rm_interp_error_detail *detail);` The single precision form is `rm_interp_cubic_eval_f32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `curve` | `const rm_interp_curve *` | none | The knots, values, slopes `d` and the outside rule. | Not null; `d` not null, finite, `n` elements; at least 2 knots, finite, increasing. |
| `t` | `double` | same as `x` | The point. | Finite. |
| `out` | `double *` | none | Where the function writes the result. | Not null; 3 elements. |

- **Result:** `out[0]` is the value, in the unit of `y`. `out[1]` is the slope. `out[2]` is the second derivative (how fast the slope changes, the bend), in the unit of `y` divided by the unit of `x` twice.
- **Errors:** The errors of `linear_eval`. `null_pointer` also means that `d` is null.
- **Example:**

```c
const double x[] = {0, 1, 2, 4};
const double y[] = {1, 3, 2, 5};
double work[4], d[4];
rm_interp_end end = { RM_INTERP_END_NOT_A_KNOT, 0, 0 };
rm_interp_cubic_spline_slopes(x, y, 4, end, work, d, NULL);
rm_interp_curve curve = { .x = x, .y = y, .d = d, .n = 4, .extrapolate = RM_INTERP_EXT_ERROR };
double out[3];
rm_interp_cubic_eval(&curve, 3.0, out, NULL);
printf("%.4f %.4f %.4f\n", out[0], out[1], out[2]);
```

```text
1.5000 0.9167 4.0000
```

- **Method:** It finds the piece and evaluates its cubic and the derivatives of the cubic.

### `cubic_integral`

- **In plain words:** Tells you the area under the curve between two points.

- **Call:** `int32_t rm_interp_cubic_integral(const rm_interp_curve *curve, double a, double b, double *out, rm_interp_error_detail *detail);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `curve` | `const rm_interp_curve *` | none | The knots, values, slopes `d` and the outside rule. | Not null; `d` not null, finite. |
| `a` | `double` | same as `x` | The start point. | Finite. |
| `b` | `double` | same as `x` | The end point. | Finite. It may be smaller than `a`; then the sign changes. |
| `out` | `double *` | none | Where the function writes the area. | Not null; 1 element. |

- **Result:** `out[0]` is the area, in the unit of `y` times the unit of `x`.
- **Errors:** The errors of `linear_integral`. `null_pointer` also means that `d` is null.
- **Example:**

```c
const double x[] = {0, 1, 2, 4};
const double y[] = {1, 3, 2, 5};
double work[4], d[4];
rm_interp_end end = { RM_INTERP_END_NOT_A_KNOT, 0, 0 };
rm_interp_cubic_spline_slopes(x, y, 4, end, work, d, NULL);
rm_interp_curve curve = { .x = x, .y = y, .d = d, .n = 4, .extrapolate = RM_INTERP_EXT_ERROR };
double area;
rm_interp_cubic_integral(&curve, 0.0, 4.0, &area, NULL);
printf("%.4f\n", area);
```

```text
9.3333
```

- **Method:** It adds the exact integral of the cubic of each piece between the two points.

### `cubic_spline_slopes`

- **In plain words:** Makes the slopes of the smoothest curve through your points (a cubic spline: the curve bends without a jump in its slope or its bend). Use it for smooth data without noise.

- **Call:** `int32_t rm_interp_cubic_spline_slopes(const double *x, const double *y, size_t n, rm_interp_end end, double *work, double *d, rm_interp_error_detail *detail);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `const double *` | any | The knots. | Not null; `n` elements, at least 2, finite, increasing. |
| `y` | `const double *` | any | The known values. | Not null; `n` elements, finite. |
| `n` | `size_t` | count | The number of knots. | At least 2. |
| `end` | `rm_interp_end` | none | How the curve ends. | `kind` 0 to 3; `left` and `right` finite for kinds 2 and 3. |
| `work` | `double *` | none | A buffer for temporary numbers. | Not null; `n` elements. |
| `d` | `double *` | unit of `y` per unit of `x` | Where the function writes the slopes. | Not null; `n` elements. |

- **Result:** One slope for each knot in `d`. After an error, `d` and `work` have no defined content.
- **Errors:** `too_few_points`, `not_increasing`, `not_finite` (correct the data), `invalid_input` (the end kind is unknown, or an end value is not finite), `out_of_range` (a slope is too large for the number type), `null_pointer`.
- **Example:**

```c
const double x[] = {0, 1, 2, 4};
const double y[] = {1, 3, 2, 5};
double work[4], d[4];
rm_interp_end end = { RM_INTERP_END_NOT_A_KNOT, 0, 0 };
int32_t status = rm_interp_cubic_spline_slopes(x, y, 4, end, work, d, NULL);
printf("%d: %.4f %.4f %.4f %.4f\n", (int)status, d[0], d[1], d[2], d[3]);
```

```text
0: 4.6667 -0.0833 -1.3333 6.6667
```

- **Method:** It solves a tridiagonal system of equations for the slopes (the Thomas method).

### `periodic_spline_slopes`

- **In plain words:** Makes the slopes for data that repeat, such as the hour of the day or an angle. The curve joins smoothly where the data wrap around.

- **Call:** `int32_t rm_interp_periodic_spline_slopes(const double *x, const double *y, size_t n, double *work, double *d, rm_interp_error_detail *detail);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `const double *` | any | The knots. The period is the last knot minus the first. | Not null; `n` elements, at least 3, finite, increasing. |
| `y` | `const double *` | any | The known values. | Not null; `n` elements. The first and the last value must be equal. |
| `n` | `size_t` | count | The number of knots. | At least 3. |
| `work` | `double *` | none | A buffer. | Not null; `2 n` elements. |
| `d` | `double *` | unit of `y` per unit of `x` | Where the function writes the slopes. | Not null; `n` elements. |

- **Result:** One slope for each knot in `d`.
- **Errors:** `too_few_points` (fewer than 3 knots), `invalid_input` (the first and last value differ: make them equal), plus `not_increasing`, `not_finite`, `out_of_range` and `null_pointer` as for `cubic_spline_slopes`.
- **Example:**

```c
const double x[] = {0, 1, 2, 3};
const double y[] = {1, 3, 2, 1};
double work[8], d[4];
int32_t status = rm_interp_periodic_spline_slopes(x, y, 4, work, d, NULL);
printf("%d: %.4f %.4f %.4f %.4f\n", (int)status, d[0], d[1], d[2], d[3]);
```

```text
0: 1.0000 1.0000 -2.0000 1.0000
```

- **Method:** It solves a cyclic tridiagonal system of equations for the slopes.

### `pchip_slopes`

- **In plain words:** Makes slopes that never let the curve overshoot your data. Use it when the data only go up or only go down, such as a running total.

- **Call:** `int32_t rm_interp_pchip_slopes(const double *x, const double *y, size_t n, double *d, rm_interp_error_detail *detail);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `const double *` | any | The knots. | Not null; `n` elements, at least 2, finite, increasing. |
| `y` | `const double *` | any | The known values. | Not null; `n` elements, finite. |
| `n` | `size_t` | count | The number of knots. | At least 2. |
| `d` | `double *` | unit of `y` per unit of `x` | Where the function writes the slopes. | Not null; `n` elements. |

- **Result:** One slope for each knot in `d`.
- **Errors:** `too_few_points`, `not_increasing`, `not_finite` (correct the data), `out_of_range` (a slope is too large for the number type), `null_pointer`.
- **Example:**

```c
const double x[] = {0, 1, 2, 4};
const double y[] = {1, 3, 2, 5};
double d[4];
int32_t status = rm_interp_pchip_slopes(x, y, 4, d, NULL);
printf("%d: %.4f %.4f %.4f %.4f\n", (int)status, d[0], d[1], d[2], d[3]);
```

```text
0: 3.5000 0.0000 0.0000 3.1667
```

- **Method:** It uses a weighted mean of the neighbour secants (the lines between points), and it sets a slope to 0 where the data change direction.

### `akima_slopes`

- **In plain words:** Makes slopes that follow local changes of the data and are not pulled by a far point. Use it for data with a bump.

- **Call:** `int32_t rm_interp_akima_slopes(const double *x, const double *y, size_t n, double *d, rm_interp_error_detail *detail);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `const double *` | any | The knots. | Not null; `n` elements, at least 2, finite, increasing. |
| `y` | `const double *` | any | The known values. | Not null; `n` elements, finite. |
| `n` | `size_t` | count | The number of knots. | At least 2. |
| `d` | `double *` | unit of `y` per unit of `x` | Where the function writes the slopes. | Not null; `n` elements. |

- **Result:** One slope for each knot in `d`.
- **Errors:** The errors of `pchip_slopes`.
- **Example:**

```c
const double x[] = {0, 1, 2, 4};
const double y[] = {1, 3, 2, 5};
double d[4];
int32_t status = rm_interp_akima_slopes(x, y, 4, d, NULL);
printf("%d: %.4f %.4f %.4f %.4f\n", (int)status, d[0], d[1], d[2], d[3]);
```

```text
0: 3.5000 0.3636 0.3636 2.7500
```

- **Method:** It uses the Akima (1970) weighted mean of the nearby secants.

### `makima_slopes`

- **In plain words:** Makes slopes like Akima, with less overshoot on flat parts. Use it for data with flat parts and bumps.

- **Call:** `int32_t rm_interp_makima_slopes(const double *x, const double *y, size_t n, double *d, rm_interp_error_detail *detail);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `const double *` | any | The knots. | Not null; `n` elements, at least 2, finite, increasing. |
| `y` | `const double *` | any | The known values. | Not null; `n` elements, finite. |
| `n` | `size_t` | count | The number of knots. | At least 2. |
| `d` | `double *` | unit of `y` per unit of `x` | Where the function writes the slopes. | Not null; `n` elements. |

- **Result:** One slope for each knot in `d`.
- **Errors:** The errors of `pchip_slopes`.
- **Example:**

```c
const double x[] = {0, 1, 2, 4};
const double y[] = {1, 3, 2, 5};
double d[4];
int32_t status = rm_interp_makima_slopes(x, y, 4, d, NULL);
printf("%d: %.4f %.4f %.4f %.4f\n", (int)status, d[0], d[1], d[2], d[3]);
```

```text
0: 2.8077 -0.1081 0.0000 2.1548
```

- **Method:** It uses the modified Akima weights.

### `linear_values_sorted`

- **In plain words:** Gives you the values of a `Linear` curve at many points that are already in order.

- **Call:** `int32_t rm_interp_linear_values_sorted(const rm_interp_curve *curve, const double *t, size_t m, double *out, rm_interp_error_detail *detail);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `curve` | `const rm_interp_curve *` | none | The knots, values and the outside rule. | Not null; at least 2 knots, finite, increasing. |
| `t` | `const double *` | same as `x` | The points. | Not null; `m` elements, finite and in order from small to large. |
| `m` | `size_t` | count | The number of points. | 0 is allowed. |
| `out` | `double *` | same as `y` | Where the function writes the values. | Not null; `m` elements. |

- **Result:** One value for each point in `out`. After an error, the values before the first bad point are written. The values from the bad point onward are not written.
- **Errors:** The errors of `linear_eval`. `invalid_input` also means that the points are not in order: sort them.
- **Example:**

```c
const double x[] = {0, 1, 2, 4};
const double y[] = {1, 3, 2, 5};
rm_interp_curve curve = { .x = x, .y = y, .d = NULL, .n = 4, .extrapolate = RM_INTERP_EXT_ERROR };
const double t[] = {0.5, 1.5, 3};
double out[3];
int32_t status = rm_interp_linear_values_sorted(&curve, t, 3, out, NULL);
printf("%d: %g %g %g\n", (int)status, out[0], out[1], out[2]);
```

```text
0: 2 2.5 3.5
```

- **Method:** It walks forward along the knots once, so it needs time in proportion to the knots plus the points.

### `cubic_values_sorted`

- **In plain words:** Gives you the values of a `PiecewiseCubic` curve at many points that are already in order.

- **Call:** `int32_t rm_interp_cubic_values_sorted(const rm_interp_curve *curve, const double *t, size_t m, double *out, rm_interp_error_detail *detail);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `curve` | `const rm_interp_curve *` | none | The knots, values, slopes `d` and the outside rule. | Not null; `d` not null, finite. |
| `t` | `const double *` | same as `x` | The points. | Not null; `m` elements, finite and in order from small to large. |
| `m` | `size_t` | count | The number of points. | 0 is allowed. |
| `out` | `double *` | same as `y` | Where the function writes the values. | Not null; `m` elements. |

- **Result:** One value for each point in `out`. After an error, the values before the first bad point are written.
- **Errors:** The errors of `linear_values_sorted`. `null_pointer` also means that `d` is null.
- **Example:**

```c
const double x[] = {0, 1, 2, 4};
const double y[] = {1, 3, 2, 5};
double work[4], d[4];
rm_interp_end end = { RM_INTERP_END_NOT_A_KNOT, 0, 0 };
rm_interp_cubic_spline_slopes(x, y, 4, end, work, d, NULL);
rm_interp_curve curve = { .x = x, .y = y, .d = d, .n = 4, .extrapolate = RM_INTERP_EXT_ERROR };
const double t[] = {0.5, 1.5, 3};
double out[3];
int32_t status = rm_interp_cubic_values_sorted(&curve, t, 3, out, NULL);
printf("%d: %.4f %.4f %.4f\n", (int)status, out[0], out[1], out[2]);
```

```text
0: 2.5938 2.6562 1.5000
```

- **Method:** It walks forward along the knots once, so it needs time in proportion to the knots plus the points.

### `bilinear`

- **In plain words:** Tells you the height of a surface at one point when you know the heights on a grid. It is simple and fast, and the surface has creases.

- **Call:** `int32_t rm_interp_bilinear(const rm_interp_grid2 *grid, double px, double py, int32_t extrapolate, double *out, rm_interp_error_detail *detail);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `grid` | `const rm_interp_grid2 *` | none | The knots in both directions, and the values. | Not null; `nx` and `ny` at least 2; knots finite, increasing; `z` has `nx * ny` finite numbers. |
| `px` | `double` | same as `grid->x` | The point, first direction. | Finite. |
| `py` | `double` | same as `grid->y` | The point, second direction. | Finite. |
| `extrapolate` | `int32_t` | none | What to do outside the grid. | `RM_INTERP_EXT_ERROR` or `RM_INTERP_EXT_END_PIECE`. |
| `out` | `double *` | none | Where the function writes the result. | Not null; 3 elements. |

- **Result:** `out[0]` is the value, in the unit of `z`. `out[1]` is the slope in the `x` direction. `out[2]` is the slope in the `y` direction.
- **Errors:** `too_few_points`, `not_increasing`, `not_finite` (correct the grid or `z`), `invalid_input` (a point is not finite, or the outside rule is bad), `outside_grid` (the point is outside the grid and the rule is `RM_INTERP_EXT_ERROR`), `out_of_range` (the result is too large), `null_pointer`.
- **Example:**

```c
const double gx[] = {0, 1};
const double gy[] = {0, 2};
const double gz[] = {2, 8, 1, 7};
rm_interp_grid2 grid = { .x = gx, .nx = 2, .y = gy, .ny = 2, .z = gz };
double out[3];
int32_t status = rm_interp_bilinear(&grid, 0.5, 1.0, RM_INTERP_EXT_ERROR, out, NULL);
printf("%d: %g %g %g\n", (int)status, out[0], out[1], out[2]);
```

```text
0: 4.5 -1 3
```

- **Method:** It does linear interpolation in one direction, then in the other.

### `bicubic_slopes`

- **In plain words:** Makes the slopes that `bicubic` needs. Call it once for each grid.

- **Call:** `int32_t rm_interp_bicubic_slopes(const rm_interp_grid2 *grid, double *work, double *slopes, rm_interp_error_detail *detail);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `grid` | `const rm_interp_grid2 *` | none | The knots in both directions, and the values. | Not null; `nx` and `ny` at least 2; `z` has `nx * ny` finite numbers. |
| `work` | `double *` | none | A buffer. | Not null; `3 * max(nx, ny)` elements. |
| `slopes` | `double *` | per unit | Where the function writes the slopes. | Not null; `3 * nx * ny` elements. |

- **Result:** `3 * nx * ny` numbers in `slopes`: first the slope in `x`, then in `y`, then the cross slope. Give them to `bicubic` as they are.
- **Errors:** The errors of `bilinear` for the grid and `z`. `out_of_range` means that a slope is too large for the number type.
- **Example:**

```c
const double gx[] = {0, 1};
const double gy[] = {0, 2};
const double gz[] = {2, 8, 1, 7};
rm_interp_grid2 grid = { .x = gx, .nx = 2, .y = gy, .ny = 2, .z = gz };
double work[6], slopes[12];
int32_t status = rm_interp_bicubic_slopes(&grid, work, slopes, NULL);
printf("%d:", (int)status);
for (int i = 0; i < 12; ++i) {
    printf(" %g", slopes[i] + 0.0);
}
printf("\n");
```

```text
0: -1 -1 -1 -1 3 3 3 3 0 0 0 0
```

- **Method:** It fits a not-a-knot cubic spline along each row and each column.

### `bicubic`

- **In plain words:** Tells you the height of a smooth surface at one point when you know the heights on a grid. Use it when a surface with creases is not good enough.

- **Call:** `int32_t rm_interp_bicubic(const rm_interp_grid2 *grid, const double *slopes, double px, double py, int32_t extrapolate, double *out, rm_interp_error_detail *detail);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `grid` | `const rm_interp_grid2 *` | none | The knots in both directions, and the values. | Not null; as for `bilinear`. |
| `slopes` | `const double *` | per unit | The numbers from `bicubic_slopes` for the same grid. | Not null; `3 * nx * ny` finite elements. |
| `px` | `double` | same as `grid->x` | The point, first direction. | Finite. |
| `py` | `double` | same as `grid->y` | The point, second direction. | Finite. |
| `extrapolate` | `int32_t` | none | What to do outside the grid. | `RM_INTERP_EXT_ERROR` or `RM_INTERP_EXT_END_PIECE`. |
| `out` | `double *` | none | Where the function writes the result. | Not null; 3 elements. |

- **Result:** `out[0]` is the value, in the unit of `z`. `out[1]` is the slope in the `x` direction. `out[2]` is the slope in the `y` direction.
- **Errors:** The errors of `bilinear`. `not_finite` also covers `slopes`.
- **Example:**

```c
const double gx[] = {0, 1};
const double gy[] = {0, 2};
const double gz[] = {2, 8, 1, 7};
rm_interp_grid2 grid = { .x = gx, .nx = 2, .y = gy, .ny = 2, .z = gz };
double work[6], slopes[12], out[3];
rm_interp_bicubic_slopes(&grid, work, slopes, NULL);
int32_t status = rm_interp_bicubic(&grid, slopes, 0.5, 1.0, RM_INTERP_EXT_ERROR, out, NULL);
printf("%d: %g %g %g\n", (int)status, out[0], out[1], out[2]);
```

```text
0: 4.5 -1 3
```

- **Method:** It evaluates a cubic patch (a small surface piece) built from the values and the slopes at the four corners of the cell.

## Derivatives and values with uncertainty

The header has 44 more functions (22 for `double`, 22 with the suffix `_f32`). They give finite-difference weights (`rm_interp_fd_weights`, `rm_interp_fd_weights_all_orders`, `rm_interp_fd_stencil_uniform`), derivatives of sampled data (`rm_interp_derivative_sampled`, `rm_interp_derivative_at`, and the forms `_u` with uncertainty), `rm_interp_noise_gain`, the influence weights of linear and cubic interpolation, and linear, cubic, PCHIP and Akima values with uncertainty (`rm_interp_linear_u`, `rm_interp_cubic_u`, `rm_interp_pchip_u`, `rm_interp_akima_u` with the forms `_cov` and `_xq`), and the covariance of two values.

Every array has its own length `n_<name>`. The function returns a status code and fills `detail` as the other functions do. A result with an uncertainty goes to `out` with 2 values (value, uncertainty). PCHIP and Akima also write `*rule_switch` (1 when the slope rule switches). A null pointer gives kind 9. The units are those of the Rust functions: a derivative of order `m` is in `Y/X^m`. The tests `capi/tests/derivs_uncertain.rs` replay `tests/fd_weights_data` and `tests/uncertain_data`.
## Rational interpolation without poles

**In plain words:** A Floater-Hormann curve passes through your points and has no pole, for any spacing of the points. Make the weights once from the knots `x` (strictly increasing, in one unit) and the degree `d` (a whole number from 0 to n - 1; 3 is a good start). Then read the value or the first derivative at a point `t` (the unit of `x`). The value has the unit of `y`; the derivative has the unit of `y` per unit of `x`; the weights have no unit. A point `t` outside the knots is an `outside_grid` error unless you ask to extrapolate; `d` above n - 1 or vectors of different length are errors too.

| C function | Result |
|---|---|
| `rm_interp_floater_hormann_weights(x, n, d, w, detail)` | fills `w[n]` |
| `rm_interp_barycentric_rational_eval(x, y, w, n, t, extrapolate, out, detail)` | `*out` is the value at `t` |
| `rm_interp_barycentric_rational_derivative(x, y, w, n, t, extrapolate, out, detail)` | `*out` is the first derivative |
| `rm_interp_floater_hormann(x, y, n, d, w, t, extrapolate, out, detail)` | `*out` is the value; `w[n]` is work space |

Each function has an `_f32` version with `float`. `extrapolate` is 0 or 1. A function returns a status; 0 is good. `detail` may be NULL. The tests are in `capi/tests/rational.rs`.

**Example:**

```c
double x[] = {0, 1, 2, 3, 4}, y[] = {0, 1, 4, 9, 16}, w[5], v;
rm_interp_floater_hormann(x, y, 5, 4, w, 2.5, 0, &v, NULL);
printf("%.6f\n", v);
```

```text
6.250000
```

## Errors

Each computing call returns 0 on success. On error it returns `kind + 256 * (position + 1)`. The kind is the status number below. The position is the zero-based place of the bad argument in the argument list of the C function, including the outputs. When no argument fits, the code is the kind alone.
Decode a code with `rm_interp_error_kind(code)` (`code & 255`), `rm_interp_error_kind_name(code)` (the kind text) and `(code >> 8) - 1` (the position, or -1 when absent). `const char *rm_interp_status_name(int32_t status)` takes a kind, not a complete code. Unknown numbers have the name `unknown`. `const char *rm_interp_version(void)` returns the version of the Rust core. All three return static strings.

| Macro | Value | `rm_interp_status_name` | Meaning |
|---|---|---|---|
| `RM_INTERP_OK` | 0 | `ok` | Success. |
| `RM_INTERP_TOO_FEW_POINTS` | 1 | `too_few_points` | Too few knots. |
| `RM_INTERP_NOT_INCREASING` | 2 | `not_increasing` | The knots do not increase. |
| `RM_INTERP_NOT_FINITE` | 3 | `not_finite` | An array element is `NaN` or infinite. |
| `RM_INTERP_LENGTH_MISMATCH` | 4 | `length_mismatch` | Reserved: no function gives it. |
| `RM_INTERP_BUFFER_TOO_SHORT` | 5 | `buffer_too_short` | Reserved: no function gives it. |
| `RM_INTERP_INVALID_INPUT` | 6 | `invalid_input` | A code, count, end value or point is bad. |
| `RM_INTERP_OUTSIDE_GRID` | 7 | `outside_grid` | A point is outside the knots and the rule is the error rule. |
| `RM_INTERP_OUT_OF_RANGE` | 8 | `out_of_range` | A computed result is not finite. |
| `RM_INTERP_NULL_POINTER` | 9 | `null_pointer` | A required pointer is null. |
| `RM_INTERP_PANIC` | 10 | `panic` | A Rust panic was caught. |
| `RM_INTERP_UNKNOWN_ERROR` | 11 | `unknown_error` | Another Rust error. |

On success, the function writes its outputs. On error, a scalar or point output is not written. Slope and work arrays have no defined content. A batch call writes the values before the bad point. Check the status before you use an output.
The code alone can be passed to any thread and decoded there. It does not say which field of `*curve` or `*grid` is wrong. For that, use the detail record.

Position of each argument (also for `_f32`):

| Calls | Arguments in position order, starting at 0 |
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

An error in a field of the curve gives the position of `curve`. An error in `x`, `y`, `z`, `nx` or `ny` of a grid gives the position of `grid`. `out_of_range`, `outside_grid`, `panic` and `unknown_error` carry the kind alone. A null pointer carries kind 9 and its position.

### The detail record

Pass a pointer to a `rm_interp_error_detail` as the last argument to get more facts. Use one record for each call in progress, with aligned writable storage that overlaps no other argument. Each call writes the whole record on every outcome, and success sets every byte to zero. Read it after the call returns. The record has the size **208 bytes**:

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

`code` is the complete returned code. `set` is a mask that tells which numeric fields are valid:

| Bit macro (`RM_INTERP_DETAIL_` prefix) | Value | Member |
|---|---|---|
| `EXPECTED` | 1 | `expected` |
| `FOUND` | 2 | `found` |
| `INDEX` | 4 | `index` |
| `EXPECTED_VALUE` | 8 | `expected_value` |
| `FOUND_VALUE` | 16 | `found_value` |

- `too_few_points` sets `expected` to the needed count and `found` to the supplied count.
- `not_increasing` and `not_finite` set `index` to the first bad element. Index 0 is possible: check the bit, not the number.
- Interpolation errors never set the two value bits. Unset numeric fields are zero.
- `field` is the name of the bad argument in the core. For example it is `x` for a bad grid in `*curve`, `p` for a bad `px` or `py`, and `d`, `slopes` or `value` for `out_of_range`. `invalid_input` also gives a `reason`. `outside_grid` has an empty field and reason.
- Both strings end with a zero byte, are UTF-8 and are cut to 31 and 127 bytes.

## Number types

- Double precision functions use `double` (about 16 digits). Single precision functions use `float` (about 7 digits). The single precision form of every function and descriptor ends in `_f32`.
- Counts are `size_t`. Statuses and codes are `int32_t`. A piece number is `size_t`.
- Each single precision result has the bits of the Rust `f32` result.
- The detail record is the same for both precisions.

## Accuracy

Each result has the bits of the Rust result. The tests compare the results of the C functions with the reference results for both number types, and the largest error against the reference values is in the [validation report](https://github.com/ricemath/ricemath-interp/blob/main/docs/validation-report.json).

## Release notes

Newest first. The [full list](https://github.com/ricemath/ricemath-interp/blob/main/CHANGELOG.md) is in `CHANGELOG.md`.

- Next release: plain-language pages for the library and for every function.
- The C library is in this repository, with a header, for `f64` and `f32`. It is in no package registry, so build it from a checkout as shown under Install.

## Help

Ask a question or report a fault on the [issues page](https://github.com/ricemath/ricemath-interp/issues).

## Technical notes

`capi/` has no formula of its own. Unsafe code is confined to the C boundary. The default build of the Rust core forbids unsafe code. The optional feature `simd` uses unsafe code in `src/simd/` only. A `no_std` build of the C library is not made yet: the C boundary uses the standard library for panic handling.

Rust unwinding panics are caught at the boundary and return `RM_INTERP_PANIC`. No unwind crosses into C. An aborting panic ends the process. Invalid non-null pointers or overlapping arrays break the caller contract, and panic handling does not make them safe.

Threads share no mutable library state. Callers must lock shared arrays, and the writable arrays of each call must be exclusive for the call. The library stores no error.

Names that the core uses for the aliasing of fields: x, y, d, n and extrapolate alias `curve` in curve calls, including null fields. x, y, z, nx and ny alias `grid` in grid calls. In `check_values`, `y` aliases `v`. The core name `p` aliases `px` when `px` is not finite, otherwise `py`. The argument `px` is checked first. The null-check order does not change.

The C99 program [capi/examples/example.c](https://github.com/ricemath/ricemath-interp/blob/main/capi/examples/example.c) prints spline slopes, a cubic evaluation and integral, f32 PCHIP slopes, sorted linear values, a bilinear evaluation, and an outside-grid error code. Build it with the commands under Install, with `capi/examples/example.c` in place of `prog.c`.
The gate builds both static and shared versions and compares their output with this block, copied from an actual run:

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

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-interp/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-interp/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
