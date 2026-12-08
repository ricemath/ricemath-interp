# pyrmathinterp

pyrmathinterp interpolates one-dimensional and two-dimensional data in Python.
It calculates linear and cubic splines, monotone PCHIP, Akima, makima, bilinear and bicubic grids.
It also gives derivatives and integrals, in `f64` (double precision) and `f32` (single precision).
It is for scientists and engineers who need results that are the same on every platform.
A compiled Rust core does the calculation, so the results have the same bits as the Rust crate.

## Install

```sh
pip install pyrmathinterp
```

The package supports CPython 3.11 and later versions.
Each wheel is one abi3 wheel, so one wheel works for all these Python versions.
Wheels are built for these platforms:

- Linux x86_64 and aarch64 (manylinux and musllinux)
- macOS x86_64 and arm64
- Windows amd64

A wheel has no runtime dependency.
An installed wheel needs no build step and no environment variable.
Read the [install guide](https://github.com/ricemath/ricemath-interp/blob/main/docs/python-install.md), the [wheel notes](https://github.com/ricemath/ricemath-interp/blob/main/docs/python-wheels.md) and the [notes for Python users](https://github.com/ricemath/ricemath-interp/blob/main/docs/python-notes.md).

## Example

```python
import pyrmathinterp as rm

x = [0.0, 1.0, 2.0, 4.0]
y = [1.0, 3.0, 2.0, 5.0]
d = rm.cubic_spline_slopes(x, y, (rm.EndKind.NOT_A_KNOT, 0.0, 0.0))
value, d1, d2 = rm.cubic_eval(x, y, d, 3.0)
print(f"value {value:.6g}, slope {d1:.6g}, second derivative {d2:.6g}")
print(f"integral on [0, 4]: {rm.cubic_integral(x, y, d, 0.0, 4.0):.6g}")
print("pchip slopes:", [round(s, 4) for s in rm.pchip_slopes(x, y)])
try:
    rm.cubic_eval(x, y, d, 5.0)
except rm.OutsideGridError as error:
    print("error:", error.kind_name)
```

Output:

```text
value 1.5, slope 0.916667, second derivative 4
integral on [0, 4]: 9.33333
pchip slopes: [3.5, 0.0, 0.0, 3.1667]
error: outside_grid
```

## What you can calculate

Each function has a double precision name and a single precision name with the suffix `_f32`.

- Grid checks: `check_grid` and `check_values` check the input; `find_interval` gives the piece index of a point.
- Cubic slopes: `cubic_spline_slopes` (end conditions of `EndKind`), `periodic_spline_slopes`,
  `pchip_slopes` (monotone), `akima_slopes` and `makima_slopes`.
- Linear interpolation: `linear_eval` gives the value and the slope; `linear_integral` gives the integral.
- Cubic interpolation: `cubic_eval` gives the value and two derivatives; `cubic_integral` gives the integral.
- Many sorted points: `linear_values_sorted` and `cubic_values_sorted` give a list of values.
- Two-dimensional grids: `bilinear`, `bicubic_slopes` and `bicubic`. `bilinear` and `bicubic` give a `Gradient`.

These types control the calls and hold the results:

- `Gradient`: a frozen dataclass with `value`, `dx` and `dy`.
- `EndKind`: `NOT_A_KNOT`, `NATURAL`, `CLAMPED`, `SECOND_DERIVATIVE`.
- `Extrapolate`: `ERROR` (the default) or `END_PIECE`.

## Errors and number types

An argument that is a sequence of numbers (for example a `list` of `float`) is copied to an array.
A result array is a `list`.
A `_f32` function calculates in single precision.

Every calculation error is an `InterpError`.
A failed call raises the class of its kind:

- `TooFewPointsError`, `NotIncreasingError`, `NotFiniteError`, `LengthMismatchError`,
  `BufferTooShortError`, `InvalidInputError`, `OutsideGridError` and `NullPointerError` are also a `ValueError`.
- `OutOfRangeError` is also an `ArithmeticError`.
- `PanicError` is also a `RuntimeError`.
- `UnknownError` is only an `InterpError`.

An error has these fields: `status`, `kind`, `kind_name`, `name` (the input at fault), `reason` and `position`.
It also has `expected`, `found`, `index`, `expected_value` and `found_value`.
A field is `None` when the call did not set it.
`LibraryNotFoundError` occurs at import only when the compiled module and the C library are both missing.

## Accuracy

The test fixtures compare each result with exact rational arithmetic (route O) and with mpmath at 60 digits (route S).
The validation report has 60 item, file and type entries: 5,872 replayed rows, with 939 expected-error rows.
The largest route O ratios are 0.1254 (`f64`) and 0.1215 (`f32`), where ratio = `abs(result - oracle) / (k * eps * scale)`.
A ratio of at most 1 passes.
These numbers are fixture measurements, not a uniform relative-error guarantee.
The Python package replays the fixture rows and gets the same 64 bits as the Rust core.
See [the validation report](https://github.com/ricemath/ricemath-interp/blob/main/docs/validation-report.json)
and [the Python documentation](https://github.com/ricemath/ricemath-interp/blob/main/docs/python.md).

## Rust core

The package calls the Rust crate [ricemath-interp](https://crates.io/crates/ricemath-interp).
The source is at [github.com/ricemath/ricemath-interp](https://github.com/ricemath/ricemath-interp).
Report a problem at [the issue tracker](https://github.com/ricemath/ricemath-interp/issues).

## Licence

`MIT OR Apache-2.0`
