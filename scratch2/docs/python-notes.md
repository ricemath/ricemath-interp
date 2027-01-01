# pyrmathinterp: notes for Python users

## Number types

A number argument can be a `float` or an `int`.
A `str` in a sequence of numbers raises `TypeError`.
Each function has a single precision form with the suffix `_f32`, for example `linear_eval_f32`.
An `_f32` function calculates in single precision and returns Python `float` values.

```python
import pyrmathinterp as rm

value, slope = rm.linear_eval_f32([0, 1, 2], [0.0, 0.1, 1.0], 1)
assert value != 0.1
assert abs(value - 0.1) < 1e-8
```

## Sequences and buffers

Pass a `list`, a `tuple`, an `array.array` or a `memoryview` of numbers.
The package copies each input, and it does not change your data.
An array result is a new `list`.
NumPy is not necessary.
Do not pass a generator, because the ctypes layer needs the length of each input.

```python
from array import array

import pyrmathinterp as rm

slopes = rm.pchip_slopes(array("d", [0, 1, 2]), (0, 1, 4))
assert isinstance(slopes, list)
```

## Two-dimensional grids

Give `z` as one flat sequence, not as nested lists.
The value at `(x[i], y[j])` is `z[i * len(y) + j]`.
The point `p` is a pair `(px, py)`.

```python
import pyrmathinterp as rm

result = rm.bilinear([0, 1], [0, 1, 2], [0, 1, 2, 10, 11, 12], (1, 0))
assert result == rm.Gradient(value=10.0, dx=10.0, dy=1.0)
```

## NaN and infinity

NaN or infinity in the grid or in the values raises `NotFiniteError`.
NaN or infinity as a query point raises `InvalidInputError`.
A value that is too large for single precision is infinity in an `_f32` function.

```python
import math

import pyrmathinterp as rm

try:
    rm.pchip_slopes([0, 1, 2], [0, math.nan, 1])
except rm.NotFiniteError as error:
    assert (error.name, error.index) == ("y", 1)
else:
    raise AssertionError("no error")
```

## Errors

A failed calculation raises a subclass of `InterpError`.
The table shows the class, the status kind of the C library and the variant of the Rust `Error`.

| Python class | Kind | Rust variant | Also a |
|---|---|---|---|
| `TooFewPointsError` | 1 | `TooFewPoints` | `ValueError` |
| `NotIncreasingError` | 2 | `NotIncreasing` | `ValueError` |
| `NotFiniteError` | 3 | `NotFinite` | `ValueError` |
| `LengthMismatchError` | 4 | `LengthMismatch` | `ValueError` |
| `BufferTooShortError` | 5 | `BufferTooShort` | `ValueError` |
| `InvalidInputError` | 6 | `InvalidInput` | `ValueError` |
| `OutsideGridError` | 7 | `OutsideGrid` | `ValueError` |
| `OutOfRangeError` | 8 | `OutOfRange` | `ArithmeticError` |
| `NullPointerError` | 9 | none | `ValueError` |
| `PanicError` | 10 | none | `RuntimeError` |
| `UnknownError` | 11 | any other variant | none |

The field `kind` holds the kind number.
The field `status` also holds the position of the argument at fault, when it is known.

## Queries outside the grid

By default, a query outside the grid raises `OutsideGridError`.
Pass `Extrapolate.END_PIECE` to extend the end piece.

```python
import pyrmathinterp as rm

try:
    rm.linear_eval([0, 1], [0, 2], 3)
except rm.OutsideGridError as error:
    assert error.kind_name == "outside_grid"
else:
    raise AssertionError("no error")
assert rm.linear_eval([0, 1], [0, 2], 3, extrapolate=rm.Extrapolate.END_PIECE) == (6.0, 2.0)
```

## Keyword arguments and defaults

You can pass each argument by position or by name.
Only `extrapolate` has a default, and the default is `Extrapolate.ERROR`.
The argument `end` of `cubic_spline_slopes` is an `EndKind` value or a tuple `(kind, left, right)`.

```python
import pyrmathinterp as rm

d = rm.cubic_spline_slopes(x=[0, 1, 2], y=[0, 1, 4], end=(rm.EndKind.CLAMPED, 0.0, 4.0))
assert len(d) == 3
```

## Threads and the GIL

You can call the functions from many threads at the same time.
The compiled module copies the inputs, and then releases the GIL for the calculation.
The ctypes layer releases the GIL during each call of the C library.
A test runs the fixture calls on 8 threads and compares them with a serial run.

## The compiled module and the ctypes layer

The package uses the pyo3 module `pyrmathinterp._native_pyo3` when it can import it.
If it cannot, it uses the ctypes layer and the C library.
An installed wheel uses the pyo3 module.
The private name `_BACKEND` shows the choice, so use it only to find a problem.

```python
import pyrmathinterp

print(pyrmathinterp._BACKEND)  # pyo3 or ctypes
```

## Differences from the Rust API

You do not make output buffers or work buffers, because each function returns its result.
The curve functions take `x`, `y` (and `d`) in each call, so you make no curve object.
`linear_eval` returns a tuple `(value, slope)`.
`cubic_eval` returns a tuple `(value, first derivative, second derivative)`.
`bilinear` and `bicubic` return a frozen dataclass `Gradient`.
`Extrapolate` and `EndKind` are `IntEnum` classes.

## Same bits as Rust

A test replays the fixture rows and compares the 64 bits of each result with the Rust results.
See [the Python documentation](python.md) for the list of functions.

## Source package and free-threaded Python

The workflow builds a source package with `maturin sdist`. It holds the Rust sources and no built C library, and the pyo3 module file keeps the C functions, so the install on any platform with Rust needs no other file.
The ctypes layer looks for the C library in this order: `RICEMATH_INTERP_LIB`, the `_lib` folder, the `target` folder of the repository, and last the file of the pyo3 module.
A free-threaded wheel for Python 3.14t is built with `--no-default-features --features free-threaded`, because PyO3 supports the free-threaded build only from 3.14 and it cannot use the abi3 wheels.
