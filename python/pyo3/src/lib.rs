//! Python module `pyrmathinterp._native_pyo3`: the interpolation crate through pyo3.
//!
//! The module defines the exception classes of the ctypes layer (`python/pyrmathinterp/_errors.py`)
//! with the same names, base classes, fields and kind numbers, and maps each Rust error to the
//! class that the ctypes layer raises for the same C status.
#![forbid(unsafe_code)]

use pyo3::exceptions::PyRuntimeError;
use pyo3::prelude::*;
use pyo3::types::PyDict;
use ricemath_interp::Error;

mod api;
mod keep;

/// The exception classes, written in Python so that each class can have two base classes
/// (`InterpError` and a built-in exception), as in the ctypes layer.
const CLASSES: &core::ffi::CStr = cr#"
_KIND_NAMES = (
    "ok", "too_few_points", "not_increasing", "not_finite", "length_mismatch",
    "buffer_too_short", "invalid_input", "outside_grid", "out_of_range",
    "null_pointer", "panic", "unknown_error",
)
_FIELDS = ("expected", "found", "index", "expected_value", "found_value")


class InterpError(Exception):
    """Base class of every error of the interpolation library."""

    kind_number = 0

    def __init__(self, status, detail):
        """Keep the status code and copy the detail fields that the call set."""
        self.status = status
        self.kind = status & 255
        self.kind_name = _KIND_NAMES[self.kind] if self.kind < len(_KIND_NAMES) else "unknown"
        self.name = detail.get("field", "")
        self.reason = detail.get("reason", "")
        self.position = (status >> 8) - 1 if status >= 256 else None
        for attr in _FIELDS:
            setattr(self, attr, detail.get(attr))
        super().__init__(f"{self.kind_name}: {self.name} {self.reason}".strip())


InterpError.__module__ = "pyrmathinterp._native_pyo3"


def _make(number, name, *bases):
    return type(name, (InterpError, *bases),
                {"kind_number": number, "__module__": "pyrmathinterp._native_pyo3"})


TooFewPointsError = _make(1, "TooFewPointsError", ValueError)
NotIncreasingError = _make(2, "NotIncreasingError", ValueError)
NotFiniteError = _make(3, "NotFiniteError", ValueError)
LengthMismatchError = _make(4, "LengthMismatchError", ValueError)
BufferTooShortError = _make(5, "BufferTooShortError", ValueError)
InvalidInputError = _make(6, "InvalidInputError", ValueError)
OutsideGridError = _make(7, "OutsideGridError", ValueError)
OutOfRangeError = _make(8, "OutOfRangeError", ArithmeticError)
NullPointerError = _make(9, "NullPointerError", ValueError)
PanicError = _make(10, "PanicError", RuntimeError)
UnknownError = _make(11, "UnknownError")
"#;

/// The class names by kind number (index 0 is the base class).
pub const CLASS_NAMES: [&str; 12] = [
    "InterpError",
    "TooFewPointsError",
    "NotIncreasingError",
    "NotFiniteError",
    "LengthMismatchError",
    "BufferTooShortError",
    "InvalidInputError",
    "OutsideGridError",
    "OutOfRangeError",
    "NullPointerError",
    "PanicError",
    "UnknownError",
];

/// A failed call: an error of the core crate, or a fault of the binding itself.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Failure {
    /// An error of the core crate.
    Core(Error),
    /// A required argument is missing (C status kind 9).
    NullPointer(&'static str),
    /// The computation panicked (C status kind 10).
    Panic,
    /// A status that has no other class (C status kind 11).
    Unknown,
}

/// The C status kind of a failure: the same numbers as `error_status` of the C library.
#[must_use]
pub fn status(f: &Failure) -> i32 {
    match f {
        Failure::Core(e) => match e {
            Error::TooFewPoints { .. } => 1,
            Error::NotIncreasing { .. } => 2,
            Error::NotFinite { .. } => 3,
            Error::LengthMismatch { .. } => 4,
            Error::BufferTooShort { .. } => 5,
            Error::InvalidInput { .. } => 6,
            Error::OutsideGrid => 7,
            Error::OutOfRange { .. } => 8,
            _ => 11,
        },
        Failure::NullPointer(_) => 9,
        Failure::Panic => 10,
        Failure::Unknown => 11,
    }
}

/// The detail fields of a failure, as the C library writes them.
fn detail<'py>(py: Python<'py>, f: &Failure) -> PyResult<Bound<'py, PyDict>> {
    let d = PyDict::new(py);
    match *f {
        Failure::Core(
            Error::TooFewPoints {
                name,
                count,
                needed,
            }
            | Error::BufferTooShort {
                name,
                needed,
                got: count,
            },
        ) => {
            d.set_item("field", name)?;
            d.set_item("expected", needed)?;
            d.set_item("found", count)?;
        }
        Failure::Core(Error::NotIncreasing { name, index } | Error::NotFinite { name, index }) => {
            d.set_item("field", name)?;
            d.set_item("index", index)?;
        }
        Failure::Core(Error::LengthMismatch {
            name,
            expected,
            got,
        }) => {
            d.set_item("field", name)?;
            d.set_item("expected", expected)?;
            d.set_item("found", got)?;
        }
        Failure::Core(Error::InvalidInput { name, reason }) => {
            d.set_item("field", name)?;
            d.set_item("reason", reason)?;
        }
        Failure::Core(Error::OutOfRange { name }) => d.set_item("field", name)?,
        Failure::NullPointer(name) => {
            d.set_item("field", name)?;
            d.set_item("reason", "the pointer is null")?;
        }
        Failure::Core(_) | Failure::Panic | Failure::Unknown => {}
    }
    Ok(d)
}

/// The Python exception of a failure: an instance of the class that the ctypes layer raises
/// for the same C status.
#[must_use]
pub fn to_pyerr(m: &Bound<'_, PyModule>, f: &Failure) -> PyErr {
    to_pyerr_code(m, f, status(f))
}

/// The Python exception of a failure with the complete C status `code` (kind and argument
/// position), as the C library returns it for the same call.
#[must_use]
pub fn to_pyerr_code(m: &Bound<'_, PyModule>, f: &Failure, code: i32) -> PyErr {
    let kind = status(f);
    let build = || -> PyResult<PyErr> {
        let name = usize::try_from(kind)
            .ok()
            .and_then(|k| CLASS_NAMES.get(k))
            .copied()
            .unwrap_or("UnknownError");
        let class = m.getattr(name)?;
        let instance = class.call1((code, detail(m.py(), f)?))?;
        Ok(PyErr::from_value(instance))
    };
    build().unwrap_or_else(|e| e)
}

/// A representative failure for each C status kind 1 to 11, for tests of the mapping.
fn sample(kind: i32) -> Option<Failure> {
    Some(match kind {
        1 => Failure::Core(Error::TooFewPoints {
            name: "x",
            count: 1,
            needed: 2,
        }),
        2 => Failure::Core(Error::NotIncreasing {
            name: "x",
            index: 1,
        }),
        3 => Failure::Core(Error::NotFinite {
            name: "y",
            index: 0,
        }),
        4 => Failure::Core(Error::LengthMismatch {
            name: "y",
            expected: 3,
            got: 2,
        }),
        5 => Failure::Core(Error::BufferTooShort {
            name: "work",
            needed: 4,
            got: 1,
        }),
        6 => Failure::Core(Error::InvalidInput {
            name: "t",
            reason: "is not finite",
        }),
        7 => Failure::Core(Error::OutsideGrid),
        8 => Failure::Core(Error::OutOfRange { name: "value" }),
        9 => Failure::NullPointer("x"),
        10 => Failure::Panic,
        11 => Failure::Unknown,
        _ => return None,
    })
}

/// Raise the exception of the representative failure of C status kind `kind` (1 to 11).
#[pyfunction]
#[pyo3(pass_module)]
fn raise_status(m: &Bound<'_, PyModule>, kind: i32) -> PyResult<()> {
    match sample(kind) {
        Some(f) => Err(to_pyerr(m, &f)),
        None => Err(PyRuntimeError::new_err(format!(
            "no sample failure for kind {kind}"
        ))),
    }
}

/// The module `pyrmathinterp._native_pyo3`.
#[cfg_attr(not(feature = "free-threaded"), pymodule(name = "_native_pyo3"))]
#[cfg_attr(feature = "free-threaded", pymodule(name = "_native_pyo3", gil_used = false))]
fn native_pyo3(m: &Bound<'_, PyModule>) -> PyResult<()> {
    let py = m.py();
    let globals = PyDict::new(py);
    py.run(CLASSES, Some(&globals), None)?;
    for name in CLASS_NAMES {
        m.add(name, globals.get_item(name)?)?;
    }
    m.add_function(wrap_pyfunction!(raise_status, m)?)?;
    m.add("__version__", ricemath_interp::VERSION)?;
    api::register(m)?;
    Ok(())
}
