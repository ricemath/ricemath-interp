# C library

Build the C library with `cargo build --offline --release -p ricemath-interp-capi`.
Include `capi/include/ricemath_interp.h`. Callers own all arrays and buffers.
See [the C API page](../docs/c-api.md) for the pointer and error contracts.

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
without real inputs, are in [the C number-form table](../docs/c-number-forms.tsv).
