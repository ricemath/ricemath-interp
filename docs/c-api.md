# C library

`capi/` is a thin C layer over the Rust crate, with no formula of its own.
Each result has the bits of the corresponding Rust result. The library is not
published. Include `capi/include/ricemath_interp.h` from C99 or C++11.

## Build and link on Linux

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

## Functions and descriptors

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

## Storage and lengths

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

## Status and error handling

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

## Error details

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

## Example

The C99 program [capi/examples/example.c](../capi/examples/example.c) prints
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
