# Python package

## Install

```sh
pip install pyrmathinterp
```

```python
import pyrmathinterp
```

The package supports CPython 3.11 and later versions (`requires-python = ">=3.11"`).
Each wheel is one abi3 wheel, so one wheel works for all these Python versions.
`.github/workflows/wheels.yml` builds wheels for Linux x86_64 and aarch64 (manylinux and musllinux), macOS x86_64 and arm64, and Windows amd64.
A wheel has no runtime dependency.
An installed wheel needs no build step and no environment variable: `import pyrmathinterp` uses `pyrmathinterp._native_pyo3`.

To build a wheel from source, you need `cargo` and `maturin`.
In the `python/` folder of a checkout, run this command:

```sh
maturin build --release -o ../target/wheels
```

Then install the wheel from `target/wheels/` with `pip install`.

## Package contents

The package `pyrmathinterp` in `python/` is built with maturin as one abi3 wheel per platform.
The wheel holds the pyo3 module `pyrmathinterp._native_pyo3` and the Python files of the package, the ctypes layer included.

## pyo3 and ctypes

The pyo3 module and the ctypes layer have the same public names, parameters, defaults, error classes and result bits.
The import uses the pyo3 module when it is present; else it falls back to the ctypes layer over the C library of [docs/c-api.md](c-api.md).
The ctypes layer needs no compiler step, but the wheel does not hold the C library: set `RICEMATH_INTERP_LIB` (see Setup) to use it.

Call overhead, measured on one x86_64 Linux box with CPython 3.14 (best of 5 runs, release builds):

| call | ctypes | pyo3 |
| --- | --- | --- |
| `cubic_eval`, 5 points | 27.0 us | 3.1 us |
| `pchip_slopes`, 5 points | 14.2 us | 2.3 us |
| `pchip_slopes`, 1001 points | 695 us | 73 us |

The ctypes layer pays for argument conversion and array copies in Python on each call; pyo3 converts in Rust.
Both run the same Rust core, so the numbers differ only in call cost, not in results.

## Setup

1. Build the C library: `cargo build --release -p ricemath-interp-capi`. This writes `target/release/libricemath_interp_capi.so` (`.dylib` or `.dll` on other systems).
2. Put the package on the path: `PYTHONPATH=python`.
3. To load the library from another place, set `RICEMATH_INTERP_LIB` to its full path.

The import loads the library from `RICEMATH_INTERP_LIB` if it is set, else from `_lib/` next to `_native.py` (installed wheel), else from `target/release/`.
If the library is not found, the import raises `LibraryNotFoundError`.

## API

Every function has a double precision name and a single precision name with the suffix `_f32`.
An argument that is a sequence of numbers is copied to a C array; a result array is a `list`.
`extrapolate` is `Extrapolate.ERROR` unless the call gives `Extrapolate.END_PIECE`.
`end` of a cubic spline is an `EndKind` value, or a tuple `(kind, left, right)`.

| Python function (f64, f32) | C function | Result |
|---|---|---|
| `check_grid`, `check_values`, `find_interval` | `rm_interp_check_grid`, `rm_interp_check_values`, `rm_interp_find_interval` | `None`, `None`, `int` |
| `check_grid_f32`, `check_values_f32`, `find_interval_f32` | the same with the suffix `_f32` | `None`, `None`, `int` |
| `akima_slopes`, `akima_slopes_f32` | `rm_interp_akima_slopes` | `list` of slopes |
| `makima_slopes`, `makima_slopes_f32` | `rm_interp_makima_slopes` | `list` of slopes |
| `pchip_slopes`, `pchip_slopes_f32` | `rm_interp_pchip_slopes` | `list` of slopes |
| `periodic_spline_slopes`, `periodic_spline_slopes_f32` | `rm_interp_periodic_spline_slopes` | `list` of slopes |
| `cubic_spline_slopes`, `cubic_spline_slopes_f32` | `rm_interp_cubic_spline_slopes` | `list` of slopes |
| `linear_eval`, `linear_eval_f32` | `rm_interp_linear_eval` | `tuple` (value, slope) |
| `linear_integral`, `linear_integral_f32` | `rm_interp_linear_integral` | `float` |
| `cubic_eval`, `cubic_eval_f32` | `rm_interp_cubic_eval` | `tuple` (value, d1, d2) |
| `cubic_integral`, `cubic_integral_f32` | `rm_interp_cubic_integral` | `float` |
| `linear_values_sorted`, `linear_values_sorted_f32` | `rm_interp_linear_values_sorted` | `list` of values |
| `cubic_values_sorted`, `cubic_values_sorted_f32` | `rm_interp_cubic_values_sorted` | `list` of values |
| `bilinear`, `bilinear_f32` | `rm_interp_bilinear` | `Gradient` |
| `bicubic_slopes`, `bicubic_slopes_f32` | `rm_interp_bicubic_slopes` | `list` of the zx, zy and zxy blocks |
| `bicubic`, `bicubic_f32` | `rm_interp_bicubic` | `Gradient` |
| `bspline_basis`, `bspline_basis_f32` | `rm_interp_bspline_basis` | `tuple` (basis values, span) |
| `bspline_basis_derivs`, `bspline_basis_derivs_f32` | `rm_interp_bspline_basis_derivs` | `tuple` (values of orders 0 to `order`, span) |
| `bspline_value`, `bspline_value_f32` | `rm_interp_bspline_value` | `float` |
| `bspline_derivative`, `bspline_derivative_f32` | `rm_interp_bspline_derivative` | `float` |
| `bspline_integral`, `bspline_integral_f32` | `rm_interp_bspline_integral` | `float` |
| `bspline_insert_knot`, `bspline_insert_knot_f32` | `rm_interp_bspline_insert_knot` | `tuple` (knots, coefficients) |
| `bspline_interpolate_knots`, `bspline_interpolate_knots_f32` | `rm_interp_bspline_interpolate_knots` | `list` of coefficients |
| `bspline_interpolate`, `bspline_interpolate_f32` | `rm_interp_bspline_interpolate` | `tuple` (knots, coefficients) |
| `bspline_interpolate_end`, `bspline_interpolate_end_f32` | `rm_interp_bspline_interpolate_end` | `tuple` (knots, coefficients) |
| `bspline_least_squares`, `bspline_least_squares_f32` | `rm_interp_bspline_least_squares` | `list` of coefficients |
| `smoothing_spline_lambda`, `smoothing_spline_lambda_f32` | `rm_interp_smoothing_spline_lambda` | `SmoothingFit` |
| `smoothing_spline_sse`, `smoothing_spline_sse_f32` | `rm_interp_smoothing_spline_sse` | `SmoothingFit` |
| `smoothing_spline_gcv`, `smoothing_spline_gcv_f32` | `rm_interp_smoothing_spline_gcv` | `SmoothingFit` |
| `fd_weights`, `fd_weights_f32` | `rm_interp_fd_weights` | `list` of numbers |
| `fd_weights_all_orders`, `fd_weights_all_orders_f32` | `rm_interp_fd_weights_all_orders` | `list` of numbers |
| `fd_stencil_uniform`, `fd_stencil_uniform_f32` | `rm_interp_fd_stencil_uniform` | `list` of weights |
| `derivative_sampled`, `derivative_sampled_f32` | `rm_interp_derivative_sampled` | `list` of numbers |
| `derivative_at`, `derivative_at_f32` | `rm_interp_derivative_at` | `float` |
| `derivative_sampled_u`, `derivative_sampled_u_f32` | `rm_interp_derivative_sampled_u` | `tuple` of two lists (values, uncertainties) |
| `derivative_at_u`, `derivative_at_u_f32` | `rm_interp_derivative_at_u` | `tuple` (value, uncertainty); two lists for many `xq` |
| `noise_gain`, `noise_gain_f32` | `rm_interp_noise_gain` | `float` |
| `influence_weights_linear`, `influence_weights_linear_f32` | `rm_interp_influence_weights_linear` | `list` of numbers |
| `influence_weights_cubic`, `influence_weights_cubic_f32` | `rm_interp_influence_weights_cubic` | `list` of numbers |
| `linear_u`, `linear_u_f32` | `rm_interp_linear_u` | `tuple` (value, uncertainty); two lists for many `xq` |
| `linear_u_cov`, `linear_u_cov_f32` | `rm_interp_linear_u_cov` | `tuple` (value, uncertainty); two lists for many `xq` |
| `linear_u_xq`, `linear_u_xq_f32` | `rm_interp_linear_u_xq` | `tuple` (value, uncertainty); two lists for many `xq` |
| `covariance_between_linear`, `covariance_between_linear_f32` | `rm_interp_covariance_between_linear` | `float` |
| `cubic_u`, `cubic_u_f32` | `rm_interp_cubic_u` | `tuple` (value, uncertainty); two lists for many `xq` |
| `cubic_u_cov`, `cubic_u_cov_f32` | `rm_interp_cubic_u_cov` | `tuple` (value, uncertainty); two lists for many `xq` |
| `cubic_u_xq`, `cubic_u_xq_f32` | `rm_interp_cubic_u_xq` | `tuple` (value, uncertainty); two lists for many `xq` |
| `covariance_between_cubic`, `covariance_between_cubic_f32` | `rm_interp_covariance_between_cubic` | `float` |
| `pchip_u`, `pchip_u_f32` | `rm_interp_pchip_u` | `tuple` (value, uncertainty, rule switch) |
| `pchip_u_xq`, `pchip_u_xq_f32` | `rm_interp_pchip_u_xq` | `tuple` (value, uncertainty, rule switch) |
| `akima_u`, `akima_u_f32` | `rm_interp_akima_u` | `tuple` (value, uncertainty, rule switch) |
| `akima_u_xq`, `akima_u_xq_f32` | `rm_interp_akima_u_xq` | `tuple` (value, uncertainty, rule switch) |
| `aaa_work_len`, `aaa_fit`, `aaa_eval` (and `_f32`) | `rm_interp_aaa_work_len`, `rm_interp_aaa_fit`, `rm_interp_aaa_eval` | list of numbers, float |
| `linear_nd`, `linear_nd_f32` | `rm_interp_linear_nd` | `float` |
| `linear_nd_grad`, `linear_nd_grad_f32` | `rm_interp_linear_nd_grad` | `tuple` (value, gradient list) |
| `nearest_nd`, `nearest_nd_f32` | `rm_interp_nearest_nd` | `float` |
| `linear3`, `linear3_f32` | `rm_interp_linear3` | `list` of value, d/dx, d/dy, d/dw |
| `tricubic_slopes`, `tricubic_slopes_f32` | `rm_interp_tricubic_slopes` | `list` of `7 * nx * ny * nw` slopes |
| `tricubic`, `tricubic_f32` | `rm_interp_tricubic` | `list` of value, d/dx, d/dy, d/dw |
| `rbf_fit`, `rbf_fit_f32` | `rm_interp_rbf_fit` | `RbfFit` |
| `rbf_value`, `rbf_value_f32` | `rm_interp_rbf_value` | `float` |
| `idw_value`, `idw_value_f32` | `rm_interp_idw_value` | `float` |

The derivative and uncertainty functions take lists or NumPy arrays (a NumPy array of the right type is not copied). A query point `xq` may be a number or a sequence. The `end` argument is an `EndKind` number or a tuple `(kind, left, right)`. Each call checks its input and raises the error class of the failure. Weights come from `tests/fd_weights_data` and `tests/uncertain_data` in the tests. No callback is used. The pyo3 module does not have these functions yet.

Result and option types:

| Name | Meaning |
|---|---|
| `Gradient` | Frozen dataclass with `value`, `dx` and `dy`. |
| `EndKind` | `NOT_A_KNOT`, `NATURAL`, `CLAMPED`, `SECOND_DERIVATIVE`. |
| `SmoothingFit` | Named tuple `fit`, `slopes`, `lam`, `edf`, `sse` of a smoothing spline. |
| `Extrapolate` | `ERROR`, `END_PIECE`. |
| `Outside` | `ERROR`, `EDGE`, `EXTEND`: what a grid function does outside the grid. |
| `Kernel` | `THIN_PLATE`, `CUBIC`, `GAUSSIAN`, `MULTIQUADRIC`. |
| `RbfFit` | Frozen dataclass with `coefficients` and `condition` of a fit. |
| `LibraryNotFoundError` | The C library was not found at import. |

Errors. Every error of the C library is an `InterpError`. A failed call raises the class of its kind:

| Class | Kind | Also a |
|---|---|---|
| `TooFewPointsError` | 1 | `ValueError` |
| `NotIncreasingError` | 2 | `ValueError` |
| `NotFiniteError` | 3 | `ValueError` |
| `LengthMismatchError` | 4 | `ValueError` |
| `BufferTooShortError` | 5 | `ValueError` |
| `InvalidInputError` | 6 | `ValueError` |
| `OutsideGridError` | 7 | `ValueError` |
| `OutOfRangeError` | 8 | `ArithmeticError` |
| `NullPointerError` | 9 | `ValueError` |
| `PanicError` | 10 | `RuntimeError` |
| `UnknownError` | 11 | none |

An error has these fields: `status` (the C status code), `kind`, `kind_name`, `name` (the input at fault),
`reason`, `position` (the index in the status code, or `None`), and `expected`, `found`, `index`,
`expected_value` and `found_value`, each `None` when the call did not set it.

## Splines

The B-spline and smoothing-spline functions call the C library through ctypes in both backends. The pyo3 module does not have them yet, because its Rust glue is a later row.
Each call checks its lengths in the C library and raises the usual error class, for example `InvalidInputError` for a degree above 7 or a negative `lam`.
`python/tests/test_splines.py` replays `tests/bspline_data` and `tests/smoothing_data` and tests invalid inputs.

```python
import pyrmathinterp as rm

print(rm.bspline_value([0.0, 0.0, 1.0, 1.0], [0.0, 1.0], 1, 0.25))
```

```text
0.25
```

## Threads

The functions may be called from many threads at the same time.
The C library has no state, each call makes its own detail struct, and ctypes releases the interpreter lock during the C call.
`python/tests/test_threads.py` runs every fixture call 4 times on 8 threads and compares each result with the serial run.

## Equal bits

A float result has the bits of the Rust core, because the same machine code computes it.
`python/tests/test_replay.py` replays every row of the native fixture trace and compares status, error name and the 64 bits of each result.
An error from a thread has the same class, `status` and `name` as in a serial run.

## Example

The program [python/examples/example.py](../python/examples/example.py) does the calls of the C example and prints the same lines.
Run it with `PYTHONPATH=python python3 python/examples/example.py`.
`python/tests/test_example.py` compares its output with this block, which equals the block of [docs/c-api.md](c-api.md):

<!-- expected output of python/examples/example.py -->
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

## Grids in 3 and more dimensions, and scattered points

These functions use the C library in both backends; the pyo3 module does not have them yet, so with a wheel you set `RICEMATH_INTERP_LIB` to the C library. Each has a `_f32` form.

`linear_nd(axes, z, p)` reads a straight-line blend of the grid values at the point `p`. `axes` is a list with one list of rising knots for each axis (1 to 8 axes). `z` holds the values with the last axis changing fastest. A point outside the grid raises `OutsideGridError`; give `outside=Outside.EDGE` or `Outside.EXTEND` to change that.

```python
import pyrmathinterp as rm
print(rm.linear_nd([[0, 1], [0, 2]], [0, 1, 2, 3], [0.5, 1]))
```

The output is `1.5`.

`linear_nd_grad` also gives the slope along each axis. `nearest_nd` gives the value of the nearest knot. `linear3` is the form for 3 axes. `tricubic_slopes` prepares a smooth 3-axis surface once; `tricubic` then reads it. `rbf_fit(kernel, dim, pts, y)` fits a smooth surface through scattered points (`dim` is 1, 2 or 3, `pts` holds the points one after the other); read it with `rbf_value`. `idw_value(dim, pts, y, power, p)` averages the values with the near points counting more. Two equal points, or a fit that is too ill-conditioned, raise an `InterpError`.
