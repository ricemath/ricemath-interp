# ricemath-interp, for C

**Languages:** [Rust](https://github.com/ricemath/ricemath-interp/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-interp/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-interp/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-interp/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-interp/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-interp/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-interp/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-interp/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-interp/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-interp/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-interp/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-interp/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-interp/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-interp/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-interp/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-interp/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-interp/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-interp/blob/main/vb/README.md)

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

The shared library has the short name `libricemath_interp_capi.so` (Linux) or `@rpath/libricemath_interp_capi.dylib` (macOS), so a program finds it by an rpath or in a standard folder, not in the build folder.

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

### `bspline_interpolate`

**In plain words:** Fits a smooth curve of any degree 0 to 7 through your points and gives the knots and the coefficients of the curve.

**Call:** `int32_t rm_interp_bspline_interpolate(const double *x, const double *y, size_t n, size_t k, double *t, size_t nt, double *c, size_t nc, double *work, size_t nwork, rm_interp_error_detail *detail);`

**Inputs:**

- `x`: the points, at least `k + 1`, finite, increasing; any unit.
- `y`: the known values, one for each point.
- `k`: the degree, 0 to 7.
- `t`: output, `n + k + 1` knots.
- `c`: output, `n` coefficients, in the unit of `y`.
- `work`: `bspline_work_len(n, k)` values.

**Result:** Returns the status code (0 for success); the outputs are written through the pointers. `t` and `c` are filled.

**Errors:** The call fails, with the error of the Errors section of this page, when the data are wrong, `k` is above 7, a slice has the wrong length, or the system is singular.

### `bspline_interpolate_end`

**In plain words:** Like [bspline_interpolate](#bspline_interpolate), with the end rule of your choice: not-a-knot, natural or clamped.

**Call:** `int32_t rm_interp_bspline_interpolate_end(const double *x, const double *y, size_t n, size_t k, int32_t end, const double *left, const double *right, size_t nend, double *t, size_t nt, double *c, size_t nc, double *work, size_t nwork, rm_interp_error_detail *detail);`

**Inputs:**

- `x`, `y`, `k`, `work`: as for [bspline_interpolate](#bspline_interpolate).
- `end`: `BsplineEnd::NotAKnot`, `Natural` or `Clamped { left, right }`.
- `t`: output, `n + k + 1` knots (not-a-knot) or `n + 2k`.
- `c`: output, `n` or `n + k - 1` coefficients.

**Result:** Returns the status code (0 for success); the outputs are written through the pointers. `t` and `c` are filled.

**Errors:** The call fails, with the error of the Errors section of this page, when as [bspline_interpolate](#bspline_interpolate), the degree is even with natural or clamped ends, or `left` or `right` has the wrong length.

### `bspline_interpolate_knots`

**In plain words:** Fits a curve through your points when you choose the knots.

**Call:** `int32_t rm_interp_bspline_interpolate_knots(const double *t, size_t nt, const double *x, const double *y, size_t n, size_t k, double *c, size_t nc, double *work, size_t nwork, rm_interp_error_detail *detail);`

**Inputs:**

- `t`: the knots, `n + k + 1`, never decreasing.
- `x`, `y`: `n` points and values, `x` increasing inside `[t_k, t_n]`.
- `k`, `c` (output, `n`), `work`: as before.

**Result:** Returns the status code (0 for success); the outputs are written through the pointers. `c` is filled.

**Errors:** The call fails, with the error of the Errors section of this page, when the knots or points are wrong, a slice has the wrong length, or the conditions fail.

### `bspline_least_squares`

**In plain words:** Fits a curve with the knots that you give to many noisy points, with no need to pass through them.

**Call:** `int32_t rm_interp_bspline_least_squares(const double *t, size_t nt, const double *x, const double *y, size_t n, size_t k, double *c, size_t nc, double *work, size_t nwork, rm_interp_error_detail *detail);`

**Inputs:**

- `t`: the knots; `x`, `y`: at least `n` points and values; `k`; `c` (output, `n`); `work`.

**Result:** Returns the status code (0 for success); the outputs are written through the pointers. `c` is filled.

**Errors:** The call fails, with the error of the Errors section of this page, when there are fewer points than coefficients, the data are wrong or do not meet the Schoenberg-Whitney conditions.

### `bspline_value`

**In plain words:** Gives the value of a B-spline curve at a point.

**Call:** `int32_t rm_interp_bspline_value(const double *t, size_t nt, const double *c, size_t nc, size_t k, double x, double *out, rm_interp_error_detail *detail);`

**Inputs:**

- `t`: the knots, `n + k + 1`, never decreasing.
- `c`: `n` coefficients.
- `k`: the degree, 0 to 7.
- `x`: the point, inside `[t_k, t_n]`.

**Result:** Returns the status code (0 for success); the outputs are written through the pointers. The value, in the unit of `c`.

**Errors:** The call fails, with the error of the Errors section of this page, when the knots, the coefficients or the point are wrong, or the point is outside the knots.

### `bspline_derivative`

**In plain words:** Gives the value or a derivative of any order of a B-spline curve, and can go outside the knots.

**Call:** `int32_t rm_interp_bspline_derivative(const double *t, size_t nt, const double *c, size_t nc, size_t k, double x, size_t order, int32_t extrapolate, double *out, rm_interp_error_detail *detail);`

**Inputs:**

- `t`, `c`, `k`, `x`: as for [bspline_value](#bspline_value).
- `order`: the order of the derivative.
- `ext`: `Extrapolate::Error` or `EndPiece`.

**Result:** Returns the status code (0 for success); the outputs are written through the pointers. The derivative, in the unit of `c` divided by the unit of `x` to the power `order`.

**Errors:** The call fails, with the error of the Errors section of this page, when as [bspline_value](#bspline_value); the point is outside only with `Extrapolate::Error`.

### `bspline_integral`

**In plain words:** Gives the area under a B-spline curve between two points.

**Call:** `int32_t rm_interp_bspline_integral(const double *t, size_t nt, const double *c, size_t nc, size_t k, double a, double b, double *out, rm_interp_error_detail *detail);`

**Inputs:**

- `t`, `c`, `k`: as for [bspline_value](#bspline_value).
- `a`, `b`: the limits, inside `[t_k, t_n]`.

**Result:** Returns the status code (0 for success); the outputs are written through the pointers. The integral, in the unit of `c` times the unit of `x`.

**Errors:** The call fails, with the error of the Errors section of this page, when the knots, the coefficients or a limit are wrong, or a limit is outside the knots.

### `bspline_insert_knot`

**In plain words:** Adds one knot to a curve without changing the curve.

**Call:** `int32_t rm_interp_bspline_insert_knot(const double *t, size_t nt, const double *c, size_t nc, size_t k, double x, double *t_out, size_t nt_out, double *c_out, size_t nc_out, rm_interp_error_detail *detail);`

**Inputs:**

- `t`, `c`, `k`: the curve.
- `x`: the new knot, inside `[t_k, t_n]`, at most `k` times in `t` already.
- `t_out`, `c_out`: outputs, one longer than `t` and `c`.

**Result:** Returns the status code (0 for success); the outputs are written through the pointers. `t_out` and `c_out` are filled.

**Errors:** The call fails, with the error of the Errors section of this page, when an input is wrong, a length is wrong, or the knot occurs `k + 1` times already.

### `bspline_basis`

**In plain words:** Gives the `k + 1` basis functions that are not zero at a point.

**Call:** `int32_t rm_interp_bspline_basis(const double *t, size_t nt, size_t k, double x, double *out, size_t nout, size_t *span, rm_interp_error_detail *detail);`

**Inputs:**

- `t`, `k`, `x`: as for [bspline_value](#bspline_value).
- `out`: at least `k + 1` values (output).

**Result:** Returns the status code (0 for success); the outputs are written through the pointers. The span index.

**Errors:** The call fails, with the error of the Errors section of this page, when the knots or the point are wrong, the point is outside, or `out` is too short.

### `bspline_basis_derivs`

**In plain words:** Gives the derivatives of the basis functions that are not zero at a point.

**Call:** `int32_t rm_interp_bspline_basis_derivs(const double *t, size_t nt, size_t k, double x, size_t order, double *out, size_t nout, size_t *span, rm_interp_error_detail *detail);`

**Inputs:**

- `t`, `k`, `x`: as for [bspline_basis](#bspline_basis).
- `order`: 0 to `k`.
- `out`: `(order + 1)(k + 1)` values (output).

**Result:** Returns the status code (0 for success); the outputs are written through the pointers. The span index.

**Errors:** The call fails, with the error of the Errors section of this page, when as [bspline_basis](#bspline_basis), or `order` is above `k`.

### `bspline_work_len`

**In plain words:** Tells how long the work buffer of the fitting functions must be.

**Call:** `size_t rm_interp_bspline_work_len(size_t n_coef, size_t k);`

**Inputs:**

- `n_coef`: the number of coefficients; `k`: the degree.

**Result:** Returns the status code (0 for success); the outputs are written through the pointers. The length.

**Errors:** The call fails, with the error of the Errors section of this page, when it never fails.

### `smoothing_spline_lambda`

**In plain words:** Fits a smooth curve to noisy points for a smoothing number `lambda` that you give.

**Call:** `int32_t rm_interp_smoothing_spline_lambda(const double *x, const double *y, const double *w, size_t n, double lambda, double *fit, double *slopes, double *work, size_t nwork, double *info, rm_interp_error_detail *detail);`

**Inputs:**

- `x`: the points, strictly increasing, at least 3.
- `y`: the values, in any unit.
- `w`: `None` for equal weights, or one weight above 0 for each point (for example 1 over the variance).
- `lambda`: 0 or more, in the unit of `x` cubed per weight.
- `fit`, `slopes` (output): the fitted values and the slopes at the points.
- `work`: at least `smoothing_spline_work_len(n)` values.

**Result:** Returns the status code (0 for success); the outputs are written through the pointers. `lambda`, the effective degrees of freedom `edf` (between 2 and `n`) and the weighted squared error `sse`, read with `.lambda()`, `.edf()` and `.sse()`.

**Errors:** The call fails, with the error of the Errors section of this page, when there are fewer than 3 points, the points are not in order or not finite, a length is wrong, a weight is 0 or less, `lambda` is negative or not finite, the work buffer is too short, or the number is too large for the number type.

### `smoothing_spline_sse`

**In plain words:** Fits a smooth curve whose squared error from the points is a size that you give.

**Call:** `int32_t rm_interp_smoothing_spline_sse(const double *x, const double *y, const double *w, size_t n, double target, double *fit, double *slopes, double *work, size_t nwork, double *info, rm_interp_error_detail *detail);`

**Inputs:**

- The same as [smoothing_spline_lambda](#smoothing_spline_lambda), but `target` instead of `lambda`: the weighted squared error, above 0 and below that of the least-squares line.

**Result:** Returns the status code (0 for success); the outputs are written through the pointers. The same as [smoothing_spline_lambda](#smoothing_spline_lambda); `sse` equals `target` to about 9 digits.

**Errors:** The call fails, with the error of the Errors section of this page, when the same as [smoothing_spline_lambda](#smoothing_spline_lambda), or `target` is 0 or less, not finite, as large as the error of a straight line, or smaller than the error at the smallest `lambda` of the search.

### `smoothing_spline_gcv`

**In plain words:** Fits a smooth curve and picks the smoothing number `lambda` for you from the data.

**Call:** `int32_t rm_interp_smoothing_spline_gcv(const double *x, const double *y, const double *w, size_t n, double ignored, double *fit, double *slopes, double *work, size_t nwork, double *info, rm_interp_error_detail *detail);`

**Inputs:**

- The same as [smoothing_spline_lambda](#smoothing_spline_lambda) without `lambda`.

**Result:** Returns the status code (0 for success); the outputs are written through the pointers. The same as [smoothing_spline_lambda](#smoothing_spline_lambda), with the `lambda` found.

**Errors:** The call fails, with the error of the Errors section of this page, when the same as [smoothing_spline_lambda](#smoothing_spline_lambda), apart from `lambda`.

### `smoothing_spline_work_len`

**In plain words:** Tells you how long the work buffer of the smoothing splines must be.

**Call:** `size_t rm_interp_smoothing_spline_work_len(size_t n);`

**Inputs:**

- `n`: the number of points.

**Result:** Returns the status code (0 for success); the outputs are written through the pointers. The length, a count.

**Errors:** The call fails, with the error of the Errors section of this page, when it never fails.

### `linear_nd`

**In plain words:** Tells you the value of a table with 1 to 8 axes at one point, with straight-line steps.

**Call:** `int32_t rm_interp_linear_nd(const double *axes, const size_t *axis_len, size_t ndim, const double *z, size_t nz, const double *p, size_t np, int32_t outside, double *out, rm_interp_error_detail *detail);`

**Inputs:**

- `axes`: one list of knots for each axis (1 to 8 axes), each with at least 2 finite, increasing knots; any unit.
- `z`: the values, one for each grid point, all finite. The last axis varies fastest: with 3 axes, `z[(i * n1 + j) * n2 + k]` is the value at `(axes[0][i], axes[1][j], axes[2][k])`.
- `p`: the point, one coordinate for each axis, finite.
- `outside`: what to do for a point outside the grid: `Outside::Error` (give an error), `Outside::Edge` (use the edge value) or `Outside::Extend` (continue the end cell).

**Result:** Returns the status code (0 for success); the outputs are written through the pointers. One number: the value, in the unit of `z`.

**Errors:** The call fails, with the error of the Errors section of this page, when the number of axes is not 1 to 8, `axes` or `z` is wrong, `p` has the wrong length or is not finite, `p` is outside the grid and the rule is `Outside::Error`, or the result is too large for the number type.

### `linear_nd_grad`

**In plain words:** The same as `linear_nd`, and it also gives the slope along each axis.

**Call:** `int32_t rm_interp_linear_nd_grad(const double *axes, const size_t *axis_len, size_t ndim, const double *z, size_t nz, const double *p, size_t np, int32_t outside, double *out, double *grad, size_t ngrad, rm_interp_error_detail *detail);`

**Inputs:**

- `axes`: one list of knots for each axis (1 to 8 axes), each with at least 2 finite, increasing knots; any unit.
- `z`: the values, one for each grid point, all finite. The last axis varies fastest: with 3 axes, `z[(i * n1 + j) * n2 + k]` is the value at `(axes[0][i], axes[1][j], axes[2][k])`.
- `p`: the point, one coordinate for each axis, finite.
- `outside`: what to do for a point outside the grid: `Outside::Error` (give an error), `Outside::Edge` (use the edge value) or `Outside::Extend` (continue the end cell).
- `grad`: the output, one number for each axis.

**Result:** Returns the status code (0 for success); the outputs are written through the pointers. The value. The slopes are in `grad`, in the unit of `z` per unit of the axis.

**Errors:** The call fails, with the error of the Errors section of this page, when `grad` has the wrong length, or `axes` or `z` is wrong, `p` has the wrong length or is not finite, `p` is outside the grid and the rule is `Outside::Error`, or the result is too large for the number type.

### `linear3`

**In plain words:** Tells you the value of a 3-D table at one point, with the three slopes.

**Call:** `int32_t rm_interp_linear3(const double *x, size_t nx, const double *y, size_t ny, const double *w, size_t nw, const double *z, size_t nz, const double *p, int32_t outside, double *out, rm_interp_error_detail *detail);`

**Inputs:**

- `x`, `y`, `w`: the knots of the three axes.
- `z`: the values, one for each grid point, all finite. The last axis varies fastest: with 3 axes, `z[(i * n1 + j) * n2 + k]` is the value at `(axes[0][i], axes[1][j], axes[2][k])`.
- `p`: the point `[x, y, w]`.
- `outside`: what to do for a point outside the grid: `Outside::Error` (give an error), `Outside::Edge` (use the edge value) or `Outside::Extend` (continue the end cell).

**Result:** Returns the status code (0 for success); the outputs are written through the pointers. Four numbers: the value, then the slopes along `x`, `y` and `w`.

**Errors:** The call fails, with the error of the Errors section of this page, when `axes` or `z` is wrong, `p` has the wrong length or is not finite, `p` is outside the grid and the rule is `Outside::Error`, or the result is too large for the number type.

### `nearest_nd`

**In plain words:** Gives the value of the grid point that is nearest to your point.

**Call:** `int32_t rm_interp_nearest_nd(const double *axes, const size_t *axis_len, size_t ndim, const double *z, size_t nz, const double *p, size_t np, int32_t outside, double *out, rm_interp_error_detail *detail);`

**Inputs:**

- `axes`: one list of knots for each axis (1 to 8 axes), each with at least 2 finite, increasing knots; any unit.
- `z`: the values, one for each grid point, all finite. The last axis varies fastest: with 3 axes, `z[(i * n1 + j) * n2 + k]` is the value at `(axes[0][i], axes[1][j], axes[2][k])`.
- `p`: the point, one coordinate for each axis, finite.
- `outside`: what to do for a point outside the grid: `Outside::Error` (give an error), `Outside::Edge` (use the edge value) or `Outside::Extend` (continue the end cell). With `Edge` and `Extend` the edge knot is used.

**Result:** Returns the status code (0 for success); the outputs are written through the pointers. One number: a value of `z`.

**Errors:** The call fails, with the error of the Errors section of this page, when the number of axes is not 1 to 8, `axes` or `z` is wrong, `p` has the wrong length or is not finite, `p` is outside the grid and the rule is `Outside::Error`, or the result is too large for the number type.

### `tricubic_slopes_len`

**In plain words:** Tells you how long the `slopes` buffer of `tricubic_slopes` must be.

**Call:** `size_t rm_interp_tricubic_slopes_len(size_t nx, size_t ny, size_t nw);`

**Inputs:**

- `nx`, `ny`, `nw`: the number of knots on each axis.

**Result:** Returns the status code (0 for success); the outputs are written through the pointers. The length.

**Errors:** The call fails, with the error of the Errors section of this page, when it does not fail.

### `tricubic_slopes`

**In plain words:** Makes the slopes that `tricubic` needs. Call it once for each grid.

**Call:** `int32_t rm_interp_tricubic_slopes(const double *x, size_t nx, const double *y, size_t ny, const double *w, size_t nw, const double *z, size_t nz, double *work, size_t nwork, double *slopes, size_t nslopes, rm_interp_error_detail *detail);`

**Inputs:**

- `x`, `y`, `w`: the knots of the three axes, at least 2 each.
- `z`: the values, one for each grid point, all finite. The last axis varies fastest: with 3 axes, `z[(i * n1 + j) * n2 + k]` is the value at `(axes[0][i], axes[1][j], axes[2][k])`.
- `work`: a buffer, at least 3 times the longest axis.
- `slopes`: the output, exactly `tricubic_slopes_len(nx, ny, nw)` numbers, 7 blocks in the order above.

**Result:** Returns the status code (0 for success); the outputs are written through the pointers. the slopes are in `slopes`.

**Errors:** The call fails, with the error of the Errors section of this page, when an axis or `z` is wrong, `work` is too short, `slopes` has the wrong length, or a slope is too large for the number type.

### `tricubic`

**In plain words:** Tells you the value of a smooth 3-D function at one point, with the three slopes.

**Call:** `int32_t rm_interp_tricubic(const double *x, size_t nx, const double *y, size_t ny, const double *w, size_t nw, const double *z, size_t nz, const double *slopes, size_t nslopes, const double *p, int32_t outside, double *out, rm_interp_error_detail *detail);`

**Inputs:**

- `x`, `y`, `w`: the knots of the three axes.
- `z`: the values, one for each grid point, all finite. The last axis varies fastest: with 3 axes, `z[(i * n1 + j) * n2 + k]` is the value at `(axes[0][i], axes[1][j], axes[2][k])`.
- `slopes`: the numbers made by `tricubic_slopes` for the same grid.
- `p`: the point `[x, y, w]`.
- `outside`: what to do for a point outside the grid: `Outside::Error` (give an error), `Outside::Edge` (use the edge value) or `Outside::Extend` (continue the end cell).

**Result:** Returns the status code (0 for success); the outputs are written through the pointers. Four numbers: the value, then the slopes along `x`, `y` and `w`.

**Errors:** The call fails, with the error of the Errors section of this page, when `axes` or `z` is wrong, `p` has the wrong length or is not finite, `p` is outside the grid and the rule is `Outside::Error`, or the result is too large for the number type. It also fails when `slopes` has the wrong length.

### `rbf_tail_len`

**In plain words:** Tells you how many extra terms (a flat or tilted plane) the kernel adds after the point weights.

**Call:** `size_t rm_interp_rbf_tail_len(int32_t kernel, size_t dim);`

**Inputs:**

- `kernel`: the kernel.
- `dim`: the number of dimensions, 1, 2 or 3.

**Result:** Returns the status code (0 for success); the outputs are written through the pointers. A count: `dim + 1` for `ThinPlate` and `Cubic`, 1 for `Multiquadric`, 0 for `Gaussian`.

**Errors:** The call fails, with the error of the Errors section of this page, when it never fails; `rbf_fit` rejects a bad `dim`.

### `rbf_coef_len`

**In plain words:** Tells you how long the `coef` slice must be for `n` points.

**Call:** `size_t rm_interp_rbf_coef_len(int32_t kernel, size_t dim, size_t n);`

**Inputs:**

- `kernel`, `dim`: as above.
- `n`: the number of points.

**Result:** Returns the status code (0 for success); the outputs are written through the pointers. A count of numbers: `n` plus the tail length.

**Errors:** The call fails, with the error of the Errors section of this page, when it never fails.

### `rbf_work_len`

**In plain words:** Tells you how long the `work` slice must be for the fit.

**Call:** `size_t rm_interp_rbf_work_len(int32_t kernel, size_t dim, size_t n);`

**Inputs:**

- `kernel`, `dim`, `n`: as above.

**Result:** Returns the status code (0 for success); the outputs are written through the pointers. A count of numbers: the square of `rbf_coef_len`. It stops at the largest `usize` for a huge `n`.

**Errors:** The call fails, with the error of the Errors section of this page, when it never fails.

### `rbf_fit`

**In plain words:** Fits a smooth surface to scattered points and stores its numbers in `coef`.

**Call:** `int32_t rm_interp_rbf_fit(int32_t kernel, size_t dim, const double *pts, const double *y, size_t n, double shape, double smoothing, double *work, size_t nwork, double *coef, size_t ncoef, double *cond, rm_interp_error_detail *detail);`

**Inputs:**

- `kernel`: the kernel.
- `dim`: 1, 2 or 3.
- `pts`: the coordinates, `n * dim` numbers, one point after the other.
- `y`: the `n` values.
- `shape`: for `Gaussian` and `Multiquadric`, a number above 0 (1 / length). The other kernels ignore it.
- `smoothing`: 0 or more. 0 makes the surface pass through every point; a larger number smooths it.
- `work`: scratch memory of `rbf_work_len` numbers.
- `coef`: the output, `rbf_coef_len` numbers.

**Result:** Returns the status code (0 for success); the outputs are written through the pointers. An estimate of the condition number. A large number means the result is less exact.

**Errors:** The call fails, with the error of the Errors section of this page, when `dim`, `shape` or `smoothing` is out of range, a number is not finite, a slice has the wrong length, two points are equal (the error names both), or the system is too badly conditioned for a safe answer.

### `rbf_value`

**In plain words:** Tells you the value of a fitted surface at one point.

**Call:** `int32_t rm_interp_rbf_value(int32_t kernel, size_t dim, const double *pts, size_t n, const double *coef, size_t ncoef, double shape, const double *p, double *out, rm_interp_error_detail *detail);`

**Inputs:**

- `kernel`, `dim`, `pts`, `shape`: the same as for `rbf_fit`.
- `coef`: the numbers that `rbf_fit` made.
- `p`: the point, `dim` numbers.

**Result:** Returns the status code (0 for success); the outputs are written through the pointers. One number, in the unit of `y`. Outside the points the surface is extended and can be far from the truth.

**Errors:** The call fails, with the error of the Errors section of this page, when `dim`, `shape`, `p` or `coef` is wrong, a number is not finite, or the result is too large for the number type.

### `idw_value`

**In plain words:** Tells you a value between scattered points by averaging them, near points counting more.

**Call:** `int32_t rm_interp_idw_value(size_t dim, const double *pts, const double *y, size_t n, uint32_t power, const double *p, double *out, rm_interp_error_detail *detail);`

**Inputs:**

- `dim`: 1, 2 or 3.
- `pts`, `y`: the points and values.
- `power`: a whole number of 1 or more; 2 is usual.
- `p`: the point.

**Result:** Returns the status code (0 for success); the outputs are written through the pointers. One number between the smallest and the largest `y`. At a data point it is that value.

**Errors:** The call fails, with the error of the Errors section of this page, when `dim`, `power` or `p` is wrong, there is no point, a number is not finite, or a slice has the wrong length.

### `influence_weights_linear`

**In plain words:** Tells you how much each table point counts in a linearly interpolated value.

**Call:** `int32_t rm_interp_influence_weights_linear(const double *x, size_t n_x, double xq, double *out, size_t n_out, rm_interp_error_detail *detail);`

**Inputs:**

the grid `x` (at least 2 points, rising), the table values `y` and their uncertainties `u_y` (not negative) where the function needs them, the query point `xq` inside the grid, and a work slice where the function needs one.

**Result:** Returns the status code (0 for success); the outputs are written through the pointers. The weights are written into `out`; they sum to 1.

**Errors:** The call fails, with the error of the Errors section of this page, when the grid is wrong, a slice has the wrong length or is too short, a number is not finite, an uncertainty is negative, or `xq` is outside the grid.

### `influence_weights_cubic`

**In plain words:** Tells you how much each table point counts in a cubic spline value.

**Call:** `int32_t rm_interp_influence_weights_cubic(const double *x, size_t n_x, rm_interp_end end, double xq, double *out, size_t n_out, double *work, size_t n_work, rm_interp_error_detail *detail);`

**Inputs:**

the grid `x` (at least 2 points, rising), the table values `y` and their uncertainties `u_y` (not negative) where the function needs them, the query point `xq` inside the grid, and a work slice where the function needs one.

**Result:** Returns the status code (0 for success); the outputs are written through the pointers. The weights are written into `out`; they sum to 1.

**Errors:** The call fails, with the error of the Errors section of this page, when the grid is wrong, a slice has the wrong length or is too short, a number is not finite, an uncertainty is negative, or `xq` is outside the grid.

### `linear_u`

**In plain words:** Gives the linearly interpolated value and its uncertainty from the uncertainty of each table point.

**Call:** `int32_t rm_interp_linear_u(const double *x, size_t n_x, const double *y, size_t n_y, const double *u_y, size_t n_u_y, double xq, double *out, rm_interp_error_detail *detail);`

**Inputs:**

the grid `x` (at least 2 points, rising), the table values `y` and their uncertainties `u_y` (not negative) where the function needs them, the query point `xq` inside the grid, and a work slice where the function needs one.

**Result:** Returns the status code (0 for success); the outputs are written through the pointers. A pair `(value, u)` in the unit of `y`.

**Errors:** The call fails, with the error of the Errors section of this page, when the grid is wrong, a slice has the wrong length or is too short, a number is not finite, an uncertainty is negative, or `xq` is outside the grid.

### `linear_u_cov`

**In plain words:** The same as `linear_u`, for table points whose errors are correlated.

**Call:** `int32_t rm_interp_linear_u_cov(const double *x, size_t n_x, const double *y, size_t n_y, const double *cov, size_t n_cov, double xq, double *out, rm_interp_error_detail *detail);`

**Inputs:**

the grid `x` (at least 2 points, rising), the table values `y` and their uncertainties `u_y` (not negative) where the function needs them, the query point `xq` inside the grid, and a work slice where the function needs one.

**Result:** Returns the status code (0 for success); the outputs are written through the pointers. A pair `(value, u)` in the unit of `y`.

**Errors:** The call fails, with the error of the Errors section of this page, when the grid is wrong, a slice has the wrong length or is too short, a number is not finite, an uncertainty is negative, or `xq` is outside the grid.

### `linear_u_xq`

**In plain words:** The same as `linear_u`, when the query point has an uncertainty too.

**Call:** `int32_t rm_interp_linear_u_xq(const double *x, size_t n_x, const double *y, size_t n_y, const double *u_y, size_t n_u_y, double xq, double u_xq, double *out, rm_interp_error_detail *detail);`

**Inputs:**

the grid `x` (at least 2 points, rising), the table values `y` and their uncertainties `u_y` (not negative) where the function needs them, the query point `xq` inside the grid, and a work slice where the function needs one.

**Result:** Returns the status code (0 for success); the outputs are written through the pointers. A pair `(value, u)` in the unit of `y`.

**Errors:** The call fails, with the error of the Errors section of this page, when the grid is wrong, a slice has the wrong length or is too short, a number is not finite, an uncertainty is negative, or `xq` is outside the grid.

### `covariance_between_linear`

**In plain words:** Gives the covariance of two linearly interpolated values from one table.

**Call:** `int32_t rm_interp_covariance_between_linear(const double *x, size_t n_x, const double *u_y, size_t n_u_y, double xq1, double xq2, double *out, rm_interp_error_detail *detail);`

**Inputs:**

the grid `x` (at least 2 points, rising), the table values `y` and their uncertainties `u_y` (not negative) where the function needs them, the query point `xq` inside the grid, and a work slice where the function needs one.

**Result:** Returns the status code (0 for success); the outputs are written through the pointers. One number: the covariance (unit of `y` squared).

**Errors:** The call fails, with the error of the Errors section of this page, when the grid is wrong, a slice has the wrong length or is too short, a number is not finite, an uncertainty is negative, or `xq` is outside the grid.

### `cubic_u`

**In plain words:** Gives the cubic spline value and its uncertainty from the uncertainty of each table point.

**Call:** `int32_t rm_interp_cubic_u(const double *x, size_t n_x, const double *y, size_t n_y, const double *u_y, size_t n_u_y, rm_interp_end end, double xq, double *work, size_t n_work, double *out, rm_interp_error_detail *detail);`

**Inputs:**

the grid `x` (at least 2 points, rising), the table values `y` and their uncertainties `u_y` (not negative) where the function needs them, the query point `xq` inside the grid, and a work slice where the function needs one.

**Result:** Returns the status code (0 for success); the outputs are written through the pointers. A pair `(value, u)` in the unit of `y`.

**Errors:** The call fails, with the error of the Errors section of this page, when the grid is wrong, a slice has the wrong length or is too short, a number is not finite, an uncertainty is negative, or `xq` is outside the grid.

### `cubic_u_cov`

**In plain words:** The same as `cubic_u`, for correlated table points.

**Call:** `int32_t rm_interp_cubic_u_cov(const double *x, size_t n_x, const double *y, size_t n_y, const double *cov, size_t n_cov, rm_interp_end end, double xq, double *work, size_t n_work, double *out, rm_interp_error_detail *detail);`

**Inputs:**

the grid `x` (at least 2 points, rising), the table values `y` and their uncertainties `u_y` (not negative) where the function needs them, the query point `xq` inside the grid, and a work slice where the function needs one.

**Result:** Returns the status code (0 for success); the outputs are written through the pointers. A pair `(value, u)` in the unit of `y`.

**Errors:** The call fails, with the error of the Errors section of this page, when the grid is wrong, a slice has the wrong length or is too short, a number is not finite, an uncertainty is negative, or `xq` is outside the grid.

### `cubic_u_xq`

**In plain words:** The same as `cubic_u`, when the query point has an uncertainty too.

**Call:** `int32_t rm_interp_cubic_u_xq(const double *x, size_t n_x, const double *y, size_t n_y, const double *u_y, size_t n_u_y, rm_interp_end end, double xq, double u_xq, double *work, size_t n_work, double *out, rm_interp_error_detail *detail);`

**Inputs:**

the grid `x` (at least 2 points, rising), the table values `y` and their uncertainties `u_y` (not negative) where the function needs them, the query point `xq` inside the grid, and a work slice where the function needs one.

**Result:** Returns the status code (0 for success); the outputs are written through the pointers. A pair `(value, u)` in the unit of `y`.

**Errors:** The call fails, with the error of the Errors section of this page, when the grid is wrong, a slice has the wrong length or is too short, a number is not finite, an uncertainty is negative, or `xq` is outside the grid.

### `covariance_between_cubic`

**In plain words:** Gives the covariance of two cubic spline values from one table.

**Call:** `int32_t rm_interp_covariance_between_cubic(const double *x, size_t n_x, const double *u_y, size_t n_u_y, rm_interp_end end, double xq1, double xq2, double *work, size_t n_work, double *out, rm_interp_error_detail *detail);`

**Inputs:**

the grid `x` (at least 2 points, rising), the table values `y` and their uncertainties `u_y` (not negative) where the function needs them, the query point `xq` inside the grid, and a work slice where the function needs one.

**Result:** Returns the status code (0 for success); the outputs are written through the pointers. One number: the covariance (unit of `y` squared).

**Errors:** The call fails, with the error of the Errors section of this page, when the grid is wrong, a slice has the wrong length or is too short, a number is not finite, an uncertainty is negative, or `xq` is outside the grid.

### `pchip_u`

**In plain words:** Gives the PCHIP value, its uncertainty and a flag that tells when the result is not reliable.

**Call:** `int32_t rm_interp_pchip_u(const double *x, size_t n_x, const double *y, size_t n_y, const double *u_y, size_t n_u_y, double xq, double *work, size_t n_work, double *out, int32_t *rule_switch, rm_interp_error_detail *detail);`

**Inputs:**

the grid `x` (at least 2 points, rising), the table values `y` and their uncertainties `u_y` (not negative) where the function needs them, the query point `xq` inside the grid, and a work slice where the function needs one.

**Result:** Returns the status code (0 for success); the outputs are written through the pointers. A triple `(value, u, rule_switch)`.

**Errors:** The call fails, with the error of the Errors section of this page, when the grid is wrong, a slice has the wrong length or is too short, a number is not finite, an uncertainty is negative, or `xq` is outside the grid.

### `pchip_u_xq`

**In plain words:** The same as `pchip_u`, when the query point has an uncertainty too.

**Call:** `int32_t rm_interp_pchip_u_xq(const double *x, size_t n_x, const double *y, size_t n_y, const double *u_y, size_t n_u_y, double xq, double u_xq, double *work, size_t n_work, double *out, int32_t *rule_switch, rm_interp_error_detail *detail);`

**Inputs:**

the grid `x` (at least 2 points, rising), the table values `y` and their uncertainties `u_y` (not negative) where the function needs them, the query point `xq` inside the grid, and a work slice where the function needs one.

**Result:** Returns the status code (0 for success); the outputs are written through the pointers. A triple `(value, u, rule_switch)`.

**Errors:** The call fails, with the error of the Errors section of this page, when the grid is wrong, a slice has the wrong length or is too short, a number is not finite, an uncertainty is negative, or `xq` is outside the grid.

### `akima_u`

**In plain words:** Gives the Akima value, its uncertainty and a flag that tells when the result is not reliable.

**Call:** `int32_t rm_interp_akima_u(const double *x, size_t n_x, const double *y, size_t n_y, const double *u_y, size_t n_u_y, double xq, double *work, size_t n_work, double *out, int32_t *rule_switch, rm_interp_error_detail *detail);`

**Inputs:**

the grid `x` (at least 2 points, rising), the table values `y` and their uncertainties `u_y` (not negative) where the function needs them, the query point `xq` inside the grid, and a work slice where the function needs one.

**Result:** Returns the status code (0 for success); the outputs are written through the pointers. A triple `(value, u, rule_switch)`.

**Errors:** The call fails, with the error of the Errors section of this page, when the grid is wrong, a slice has the wrong length or is too short, a number is not finite, an uncertainty is negative, or `xq` is outside the grid.

### `akima_u_xq`

**In plain words:** The same as `akima_u`, when the query point has an uncertainty too.

**Call:** `int32_t rm_interp_akima_u_xq(const double *x, size_t n_x, const double *y, size_t n_y, const double *u_y, size_t n_u_y, double xq, double u_xq, double *work, size_t n_work, double *out, int32_t *rule_switch, rm_interp_error_detail *detail);`

**Inputs:**

the grid `x` (at least 2 points, rising), the table values `y` and their uncertainties `u_y` (not negative) where the function needs them, the query point `xq` inside the grid, and a work slice where the function needs one.

**Result:** Returns the status code (0 for success); the outputs are written through the pointers. A triple `(value, u, rule_switch)`.

**Errors:** The call fails, with the error of the Errors section of this page, when the grid is wrong, a slice has the wrong length or is too short, a number is not finite, an uncertainty is negative, or `xq` is outside the grid.

### `aaa_work_len`

**In plain words:** Tells you how long the `work` slice must be for the fit.

**Call:** `size_t rm_interp_aaa_work_len(size_t n, size_t max_degree);`

**Inputs:**

- `n`: the number of samples.
- `max_degree`: the largest number of support points, 1 to 60.

**Result:** Returns the status code (0 for success); the outputs are written through the pointers. A count of numbers. It stops at the largest `usize` for a huge `n`.

**Errors:** The call fails, with the error of the Errors section of this page, when it never fails.

### `aaa_fit`

**In plain words:** Fits a rational function to your samples and stores its numbers in `out`.

**Call:** `int32_t rm_interp_aaa_fit(const double *z, const double *f, size_t n, double tolerance, size_t max_degree, double *out, size_t nout, double *work, size_t nwork, size_t *m, rm_interp_error_detail *detail);`

**Inputs:**

- `z`: the sample points, all different, at least 2 (same unit as your x values).
- `f`: the values at the points, same length as `z`.
- `tolerance`: 0 or more. The fit stops when the largest error is at or below `tolerance` times the largest `|f|`. Do not go below the noise of the data.
- `max_degree`: 1 to 60. The largest number of support points.
- `out`: the output, at least `3 * max_degree` numbers.
- `work`: scratch memory of `aaa_work_len` numbers.

**Result:** Returns the status code (0 for success); the outputs are written through the pointers. `m`, the number of support points. The first `3 * m` numbers of `out` hold the support points, their values and the weights.

**Errors:** The call fails, with the error of the Errors section of this page, when `f` has the wrong length, there are fewer than 2 samples, a number is not finite, two sample points are equal, `tolerance` is below 0, `max_degree` is 0 or above 60, `out` or `work` is too short, or a fitted value is not finite.

### `aaa_eval`

**In plain words:** Tells you the value of the fitted rational function at one point.

**Call:** `int32_t rm_interp_aaa_eval(const double *fit, size_t nfit, double x, double *out, rm_interp_error_detail *detail);`

**Inputs:**

- `out`: the first `3 * m` numbers that `aaa_fit` made.
- `x`: the point, finite.

**Result:** Returns the status code (0 for success); the outputs are written through the pointers. The value. At a support point it is the stored value.

**Errors:** The call fails, with the error of the Errors section of this page, when `out` is empty or its length is not a multiple of 3, `x` is not finite, or `x` is at a pole so that the value is not finite.

### `floater_hormann_weights`

**In plain words:** Computes the weights that make a smooth rational curve pass through your points without any pole on the real line.

**Call:** `int32_t rm_interp_floater_hormann_weights(const double *x, size_t n, size_t d, double *w, rm_interp_error_detail *detail);`

**Inputs:**

- `x`: strictly increasing points (any unit), at least 2.
- `d`: the degree, from 0 to `x.len() - 1`. 3 is a good first choice; a large `d` with equal steps is dangerous.
- `w`: a slice of at least `x.len()` entries, which receives the weights.

**Result:** Returns the status code (0 for success); the outputs are written through the pointers. Nothing; the weights are in `w`. Only their ratios matter.

**Errors:** The call fails, with the error of the Errors section of this page, when `x` is not finite or not increasing, `d` is above `x.len() - 1`, or `w` is too short.

### `barycentric_rational_eval`

**In plain words:** Gives the value of the rational interpolant at one point.

**Call:** `int32_t rm_interp_barycentric_rational_eval(const double *x, const double *y, const double *w, size_t n, double t, int32_t extrapolate, double *out, rm_interp_error_detail *detail);`

**Inputs:**

- `x`, `y`: the points and the values (same length).
- `w`: the weights from `floater_hormann_weights`.
- `t`: the point, finite.
- `extrapolate`: `Extrapolate::Error` or `Extrapolate::EndPiece`.

**Result:** Returns the status code (0 for success); the outputs are written through the pointers. The value in the unit of `y`. At a point `t = x_k` the result is `y_k` exactly.

**Errors:** The call fails, with the error of the Errors section of this page, when `x` is not valid, `y` or `w` has the wrong length, `t` is not finite, `t` is outside `[x_0, x_n]` with `Extrapolate::Error` (`OutsideGrid`), or the weights sum to zero at `t`.

### `barycentric_rational_derivative`

**In plain words:** Gives the slope of the rational interpolant at one point.

**Call:** `int32_t rm_interp_barycentric_rational_derivative(const double *x, const double *y, const double *w, size_t n, double t, int32_t extrapolate, double *out, rm_interp_error_detail *detail);`

**Inputs:**

The same arguments as `barycentric_rational_eval`.

**Result:** Returns the status code (0 for success); the outputs are written through the pointers. The slope in the unit of `y` divided by the unit of `x`.

**Errors:** The call fails, with the error of the Errors section of this page, when the same cases as `barycentric_rational_eval`, and when `t` is a knot whose weight is zero (`InvalidInput`).

### `floater_hormann`

**In plain words:** Gives the value of the rational interpolant at one point, computing the weights for you.

**Call:** `int32_t rm_interp_floater_hormann(const double *x, const double *y, size_t n, size_t d, double *w, double t, int32_t extrapolate, double *out, rm_interp_error_detail *detail);`

**Inputs:**

- `x`, `y`: the points and the values.
- `d`: the degree, from 0 to `x.len() - 1`; 3 is a good first choice.
- `w`: a work slice of at least `x.len()` entries.
- `t`: the point.
- `extrapolate`: `Extrapolate::Error` or `Extrapolate::EndPiece`.

**Result:** Returns the status code (0 for success); the outputs are written through the pointers. The value in the unit of `y`.

**Errors:** The call fails, with the error of the Errors section of this page, when any of the cases of `floater_hormann_weights` and `barycentric_rational_eval`.

### `fd_weights`

**In plain words:** Gives the weights that turn values at your points into a slope (or a higher derivative) at a place that you choose.

**Call:** `int32_t rm_interp_fd_weights(double x0, const double *nodes, size_t n_nodes, size_t derivative_order, double *out, size_t n_out, double *work, size_t n_work, rm_interp_error_detail *detail);`

**Inputs:**

- `x0`: the place, finite, in the unit of `nodes`.
- `nodes`: 1 to 32 different points, in any order.
- `derivative_order`: 0 for the value, 1 for the slope; it must be less than the number of points.
- `out` (output): one weight for each point; the unit is 1 over the unit of `nodes` to the power `derivative_order`.
- `work`: at least as many values as there are points.

**Result:** Returns the status code (0 for success); the outputs are written through the pointers. the weights are in `out`.

**Errors:** The call fails, with the error of the Errors section of this page, when there are no points or more than 32, two points are equal, a value is not finite, `derivative_order` is too large, a slice has the wrong length, or a weight is too large for the number type.

### `fd_weights_all_orders`

**In plain words:** Gives the weights for every order from 0 up to the order that you choose, in one table.

**Call:** `int32_t rm_interp_fd_weights_all_orders(double x0, const double *nodes, size_t n_nodes, size_t max_order, double *out, size_t n_out, rm_interp_error_detail *detail);`

**Inputs:**

- `x0`, `nodes`: as for [fd_weights](#fd_weights).
- `max_order`: less than the number of points.
- `out` (output): `(max_order + 1)` rows of one weight for each point.

**Result:** Returns the status code (0 for success); the outputs are written through the pointers. the table is in `out`.

**Errors:** The call fails, with the error of the Errors section of this page, when the points are wrong as for [fd_weights](#fd_weights), `max_order` is too large, or `out` has the wrong length.

### `fd_stencil_uniform`

**In plain words:** Gives the standard weights for equally spaced points, centred, or looking forward or backward.

**Call:** `int32_t rm_interp_fd_stencil_uniform(size_t derivative_order, size_t accuracy_order, int32_t kind, double *out, size_t n_out, size_t *count, rm_interp_error_detail *detail);`

**Inputs:**

- `derivative_order`: 1 or more.
- `accuracy_order`: 1 or more.
- `kind`: `StencilKind::Central`, `StencilKind::Forward` or `StencilKind::Backward`.
- `out` (output): room for the weights (at most 32).

**Result:** Returns the status code (0 for success); the outputs are written through the pointers. The number of weights, which are in `out`.

**Errors:** The call fails, with the error of the Errors section of this page, when an order is 0, the stencil needs more than 32 points, or `out` is too short.

### `derivative_sampled`

**In plain words:** Gives the slope of your data at every sample, for example the speed from measured positions.

**Call:** `int32_t rm_interp_derivative_sampled(const double *x, size_t n_x, const double *y, size_t n_y, size_t derivative_order, size_t points, double *out, size_t n_out, rm_interp_error_detail *detail);`

**Inputs:**

- `x`: the places of the samples, strictly increasing, at least 2.
- `y`: the values, one for each place, in any unit.
- `derivative_order`: less than `points`.
- `points`: the window size, at most 32 and at most the number of samples.
- `out` (output): the derivatives; the unit is the unit of `y` over the unit of `x` to the power `derivative_order`.

**Result:** Returns the status code (0 for success); the outputs are written through the pointers. the derivatives are in `out`.

**Errors:** The call fails, with the error of the Errors section of this page, when `x` does not increase, a value is not finite, `points` is more than the number of samples or more than 32, `derivative_order` is not less than `points`, or a slice has the wrong length.

### `derivative_sampled_u`

**In plain words:** Gives the slope at every sample, and how uncertain each slope is.

**Call:** `int32_t rm_interp_derivative_sampled_u(const double *x, size_t n_x, const double *y, size_t n_y, const double *u_y, size_t n_u_y, size_t derivative_order, size_t points, double *out, size_t n_out, double *out_u, size_t n_out_u, rm_interp_error_detail *detail);`

**Inputs:**

- `x`, `y`, `derivative_order`, `points`, `out`: as for [derivative_sampled](#derivative_sampled).
- `u_y`: the uncertainty of each value, 0 or more, in the unit of `y`.
- `out_u` (output): the uncertainty of each derivative.

**Result:** Returns the status code (0 for success); the outputs are written through the pointers. the derivatives and their uncertainties are in `out` and `out_u`.

**Errors:** The call fails, with the error of the Errors section of this page, when the inputs of [derivative_sampled](#derivative_sampled) are wrong, an uncertainty is negative or not finite, or a slice has the wrong length.

### `derivative_at`

**In plain words:** Gives the slope of your data at a place between samples.

**Call:** `int32_t rm_interp_derivative_at(const double *x, size_t n_x, const double *y, size_t n_y, double xq, size_t derivative_order, size_t points, double *out, rm_interp_error_detail *detail);`

**Inputs:**

- `x`, `y`, `derivative_order`, `points`: as for [derivative_sampled](#derivative_sampled).
- `xq`: the place, finite, from the first to the last of `x`.

**Result:** Returns the status code (0 for success); the outputs are written through the pointers. The derivative at `xq`.

**Errors:** The call fails, with the error of the Errors section of this page, when the inputs of [derivative_sampled](#derivative_sampled) are wrong, `xq` is not finite, or `xq` is outside the data.

### `derivative_at_u`

**In plain words:** Gives the slope at a place between samples, and how uncertain it is.

**Call:** `int32_t rm_interp_derivative_at_u(const double *x, size_t n_x, const double *y, size_t n_y, const double *u_y, size_t n_u_y, double xq, size_t derivative_order, size_t points, double *out, rm_interp_error_detail *detail);`

**Inputs:**

- `x`, `y`, `u_y`, `xq`, `derivative_order`, `points`: as for [derivative_at](#derivative_at) and [derivative_sampled_u](#derivative_sampled_u).

**Result:** Returns the status code (0 for success); the outputs are written through the pointers. The derivative and its uncertainty, as a pair.

**Errors:** The call fails, with the error of the Errors section of this page, when the inputs of [derivative_at](#derivative_at) are wrong, or an uncertainty is negative or not finite.

### `noise_gain`

**In plain words:** Tells how much random noise in the values grows in the slope.

**Call:** `int32_t rm_interp_noise_gain(const double *weights, size_t n_weights, double *out, rm_interp_error_detail *detail);`

**Inputs:**

- `weights`: any number of weights; an empty list gives 0.

**Result:** Returns the status code (0 for success); the outputs are written through the pointers. The factor, in the unit of the weights.

**Errors:** The call fails, with the error of the Errors section of this page, when it never fails.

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

Plain functions use `double`. Names ending in `_f32` use `float` for real inputs
and outputs. Each result has the bits of the corresponding Rust result. Counts
and interval results use `size_t`; statuses and codes use `int32_t`.

The generated `_ratio` and `_i64` forms are available for grid validation and
interval lookup. A ratio input is `rm_ratio { int64_t num; int64_t den; }`.
A zero denominator returns `RM_INTERP_INVALID_INPUT`. Negative denominators work.
Ratios round once to `double`; an integral value that `double` cannot hold is
rejected. `_i64` accepts `int64_t` for every real input and returns the same kind
of result as `_ratio`. Every `int32_t` fits its integer inputs without loss.
This form is necessary because C converts an `int64_t` to `double` silently,
including integers above 2^53. For example, 9007199254740993 is rejected instead
of changing to 9007199254740992. Outputs stay unwritten on error; the optional
detail record follows the same contract as the plain functions.

These calls use the same grid example as the shared number-form list:

```c
float x[] = {0, 1, 3};
int64_t integers[] = {0, 1, 3};
rm_ratio ratios[] = {{0, 1}, {1, 1}, {3, 1}};
size_t single = 99, ratio = 99, integer = 99;
int a = rm_interp_find_interval_f32(x, 3, 0.5f, &single, NULL);
int b = rm_interp_find_interval_ratio(ratios, 3, (rm_ratio){1, 2}, &ratio, NULL);
int c = rm_interp_find_interval_i64(integers, 3, 1, &integer, NULL);
printf("status: %d %d %d; intervals: %zu %zu %zu\n", a, b, c, single, ratio, integer);
```
```text
status: 0 0 0; intervals: 0 0 1
```

Ratio and integer forms are absent for these functions: `aaa_eval`, `bspline_value`, `bspline_derivative`, `bspline_integral`, `derivative_at`, `noise_gain`, `linear_nd`, `linear3`, `nearest_nd`, `barycentric_rational_eval`, `barycentric_rational_derivative`, `rbf_value`, `idw_value`, `linear_u`, `linear_u_cov`, `linear_u_xq`, `covariance_between_linear`.
Their current C signatures have no caller-owned conversion buffer for real
arrays or descriptors. Converting an arbitrarily long array would require
allocation or a new buffer argument. No such form is added here. Grid checks
and interval lookup convert one element at a time without allocation.
Functions with `-` in the shared list have no new generated form. Existing
compatibility exports stay available. Functions with no plain C binding have
no C number forms. The complete mapping and reasons, including functions
without real inputs, are in [the C number-form table](https://github.com/ricemath/ricemath-interp/blob/main/docs/c-number-forms.tsv).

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
