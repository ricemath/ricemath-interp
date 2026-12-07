//! The public functions of the ctypes layer (`python/pyrminterp/_functions.py`) with the same
//! names, parameter names and defaults, in the f64 form and the `_f32` form.
//!
//! A slice input is read through the buffer protocol when its item type is the float type of
//! the function, else item by item (as the ctypes layer copies a sequence). The length checks
//! of the ctypes layer come first; then the pure math runs with the GIL released
//! (`Python::detach`), and a core error is raised with the complete C status (kind and argument
//! position) that the C library returns for the same call.

use pyo3::IntoPyObjectExt;
use pyo3::buffer::{Element, PyBuffer};
use pyo3::exceptions::PyValueError;
use pyo3::prelude::*;
use pyo3::types::{PyInt, PyTuple};
use ricemath_interp::spline::EndCondition;
use ricemath_interp::{Error, Extrapolate, Float, Linear, PiecewiseCubic};

use crate::{Failure, to_pyerr_code};

/// A float type of the binding: `f64` or `f32`.
trait Real: Float + Element + Send + Sync + 'static {}
impl Real for f64 {}
impl Real for f32 {}

type Module<'py> = Bound<'py, PyModule>;
type Out = PyResult<Py<PyAny>>;

/// Read a slice input: the buffer protocol for the same item type, else each item as a float.
fn read<T: Real>(obj: &Bound<'_, PyAny>) -> PyResult<Vec<T>> {
    if let Ok(buf) = PyBuffer::<T>::get(obj) {
        return buf.to_vec(obj.py());
    }
    obj.try_iter()?
        .map(|item| Ok(T::from_f64(item?.extract::<f64>()?)))
        .collect()
}

/// The status code of the C library: the kind plus 256 times (1 + the argument position).
fn error_code(kind: i32, name: &str, names: &[&str]) -> i32 {
    let name = if names.contains(&"curve") && matches!(name, "x" | "y" | "d" | "n" | "extrapolate")
    {
        "curve"
    } else if names.contains(&"grid") && matches!(name, "x" | "y" | "z" | "nx" | "ny") {
        "grid"
    } else if name == "y" && names.contains(&"v") {
        "v"
    } else {
        name
    };
    let position = if matches!(kind, 0 | 7 | 8 | 10 | 11) {
        None
    } else {
        names.iter().position(|&n| n == name)
    };
    kind + 256
        * position
            .and_then(|p| i32::try_from(p).ok())
            .map_or(0, |p| p + 1)
}

/// The field name of a core error.
fn core_name(e: &Error) -> &'static str {
    match *e {
        Error::TooFewPoints { name, .. }
        | Error::NotIncreasing { name, .. }
        | Error::NotFinite { name, .. }
        | Error::LengthMismatch { name, .. }
        | Error::BufferTooShort { name, .. }
        | Error::InvalidInput { name, .. }
        | Error::OutOfRange { name } => name,
        _ => "",
    }
}

/// The exception of a core error, for a C function with the argument names `names`.
fn fail(m: &Module<'_>, e: Error, names: &[&str]) -> PyErr {
    let f = Failure::Core(e);
    to_pyerr_code(m, &f, error_code(crate::status(&f), core_name(&e), names))
}

/// The length check of the ctypes layer (`_expect`): status 4 without a position.
fn expect(m: &Module<'_>, name: &'static str, expected: usize, found: usize) -> PyResult<()> {
    if expected == found {
        return Ok(());
    }
    let f = Failure::Core(Error::LengthMismatch {
        name,
        expected,
        got: found,
    });
    Err(to_pyerr_code(m, &f, 4))
}

/// Run pure math with the GIL released, and raise a core error as the C library reports it.
fn run<U: Send>(
    m: &Module<'_>,
    names: &[&str],
    f: impl FnOnce() -> Result<U, Error> + Send,
) -> PyResult<U> {
    m.py().detach(f).map_err(|e| fail(m, e, names))
}

/// The outside rule of a C code.
fn rule(code: i64) -> Result<Extrapolate, Error> {
    match code {
        0 => Ok(Extrapolate::Error),
        1 => Ok(Extrapolate::EndPiece),
        _ => Err(Error::InvalidInput {
            name: "extrapolate",
            reason: "must be 0 (error) or 1 (end piece)",
        }),
    }
}

fn zero<T: Real>() -> T {
    T::from_f64(0.0)
}

fn list<T: Real>(py: Python<'_>, v: &[T]) -> Out {
    v.iter()
        .map(|&t| t.to_f64())
        .collect::<Vec<f64>>()
        .into_py_any(py)
}

fn tuple<T: Real>(py: Python<'_>, v: &[T]) -> Out {
    Ok(PyTuple::new(py, v.iter().map(|&t| t.to_f64()))?
        .into_any()
        .unbind())
}

fn gradient<T: Real>(py: Python<'_>, v: [T; 3]) -> Out {
    let [value, dx, dy] = v.map(Float::to_f64);
    Ok(py
        .import("pyrminterp._types")?
        .getattr("Gradient")?
        .call1((value, dx, dy))?
        .unbind())
}

/// Unpack an iterable into exactly `N` items, with the message of Python's unpacking.
fn unpack<'py, const N: usize>(obj: &Bound<'py, PyAny>) -> PyResult<[Bound<'py, PyAny>; N]> {
    let items = obj.try_iter()?.collect::<PyResult<Vec<_>>>()?;
    let got = items.len();
    items.try_into().map_err(|_| {
        PyValueError::new_err(if got > N {
            format!("too many values to unpack (expected {N})")
        } else {
            format!("not enough values to unpack (expected {N}, got {got})")
        })
    })
}

fn point<T: Real>(p: &Bound<'_, PyAny>) -> PyResult<[T; 2]> {
    let [a, b] = unpack::<2>(p)?;
    Ok([T::from_f64(a.extract()?), T::from_f64(b.extract()?)])
}

/// The C argument names of a call with a point, as the C library names them.
fn point_names(head: &[&'static str], px: f64) -> Vec<&'static str> {
    let mut names = head.to_vec();
    if px.is_finite() {
        names.extend(["px", "p"]);
    } else {
        names.extend(["p", "py"]);
    }
    names.extend(["extrapolate", "out"]);
    names
}

fn check_grid<T: Real>(m: &Module<'_>, x: &Bound<'_, PyAny>, min_points: usize) -> Out {
    let x = read::<T>(x)?;
    run(m, &["x", "n", "min_points"], move || {
        ricemath_interp::check_grid("x", &x, min_points)
    })?;
    Ok(m.py().None())
}

fn check_values<T: Real>(m: &Module<'_>, v: &Bound<'_, PyAny>) -> Out {
    let v = read::<T>(v)?;
    run(m, &["v", "n"], move || {
        ricemath_interp::check_values("y", &v, v.len())
    })?;
    Ok(m.py().None())
}

fn find_interval<T: Real>(m: &Module<'_>, x: &Bound<'_, PyAny>, t: f64) -> Out {
    let x = read::<T>(x)?;
    let t = T::from_f64(t);
    let i = run(m, &["x", "n", "t", "out"], move || {
        ricemath_interp::check_grid("x", &x, 2)?;
        Ok(ricemath_interp::find_interval(&x, t))
    })?;
    i.into_py_any(m.py())
}

type Slopes<T> = fn(&[T], &[T], &mut [T]) -> Result<(), Error>;

fn slopes<T: Real>(
    m: &Module<'_>,
    x: &Bound<'_, PyAny>,
    y: &Bound<'_, PyAny>,
    core: Slopes<T>,
) -> Out {
    let (x, y) = (read::<T>(x)?, read::<T>(y)?);
    expect(m, "y", x.len(), y.len())?;
    let d = run(m, &["x", "y", "n", "d"], move || {
        let mut d = vec![zero::<T>(); x.len()];
        core(&x, &y, &mut d).map(|()| d)
    })?;
    list(m.py(), &d)
}

fn akima_slopes<T: Real>(m: &Module<'_>, x: &Bound<'_, PyAny>, y: &Bound<'_, PyAny>) -> Out {
    slopes::<T>(m, x, y, ricemath_interp::akima_slopes::<T>)
}

fn makima_slopes<T: Real>(m: &Module<'_>, x: &Bound<'_, PyAny>, y: &Bound<'_, PyAny>) -> Out {
    slopes::<T>(m, x, y, ricemath_interp::makima_slopes::<T>)
}

fn pchip_slopes<T: Real>(m: &Module<'_>, x: &Bound<'_, PyAny>, y: &Bound<'_, PyAny>) -> Out {
    slopes::<T>(m, x, y, ricemath_interp::pchip_slopes::<T>)
}

fn periodic_spline_slopes<T: Real>(
    m: &Module<'_>,
    x: &Bound<'_, PyAny>,
    y: &Bound<'_, PyAny>,
) -> Out {
    let (x, y) = (read::<T>(x)?, read::<T>(y)?);
    expect(m, "y", x.len(), y.len())?;
    let d = run(m, &["x", "y", "n", "work", "d"], move || {
        let n = x.len();
        let mut work = vec![zero::<T>(); n.saturating_mul(2)];
        let mut d = vec![zero::<T>(); n];
        ricemath_interp::periodic_spline_slopes(&x, &y, &mut work, &mut d).map(|()| d)
    })?;
    list(m.py(), &d)
}

/// The end condition of a C end kind; the end values count only for kinds 2 and 3.
fn end_condition<T: Real>(kind: i64, left: T, right: T) -> Result<EndCondition<T>, Error> {
    match kind {
        0 => Ok(EndCondition::NotAKnot),
        1 => Ok(EndCondition::Natural),
        2 => Ok(EndCondition::Clamped { left, right }),
        3 => Ok(EndCondition::SecondDerivative { left, right }),
        _ => Err(Error::InvalidInput {
            name: "end",
            reason: "kind must be 0 to 3",
        }),
    }
}

fn cubic_spline_slopes<T: Real>(
    m: &Module<'_>,
    x: &Bound<'_, PyAny>,
    y: &Bound<'_, PyAny>,
    end: &Bound<'_, PyAny>,
) -> Out {
    let (kind, left, right) = if end.is_instance_of::<PyInt>() {
        (end.extract::<i64>()?, zero::<T>(), zero::<T>())
    } else {
        let [kind, left, right] = unpack::<3>(end)?;
        let kind = m
            .py()
            .get_type::<PyInt>()
            .call1((kind,))?
            .extract::<i64>()?;
        (
            kind,
            T::from_f64(left.extract()?),
            T::from_f64(right.extract()?),
        )
    };
    let (x, y) = (read::<T>(x)?, read::<T>(y)?);
    expect(m, "y", x.len(), y.len())?;
    let d = run(m, &["x", "y", "n", "end", "work", "d"], move || {
        let end = end_condition(kind, left, right)?;
        let mut work = vec![zero::<T>(); x.len()];
        let mut d = vec![zero::<T>(); x.len()];
        ricemath_interp::cubic_spline_slopes(&x, &y, end, &mut work, &mut d).map(|()| d)
    })?;
    list(m.py(), &d)
}

/// The knots, values and (for a cubic curve) slopes of a curve, with the length checks of
/// the ctypes layer.
fn curve<T: Real>(
    m: &Module<'_>,
    x: &Bound<'_, PyAny>,
    y: &Bound<'_, PyAny>,
    d: Option<&Bound<'_, PyAny>>,
) -> PyResult<[Vec<T>; 3]> {
    let (x, y) = (read::<T>(x)?, read::<T>(y)?);
    expect(m, "y", x.len(), y.len())?;
    let d = match d {
        Some(d) => {
            let d = read::<T>(d)?;
            expect(m, "d", x.len(), d.len())?;
            d
        }
        None => Vec::new(),
    };
    Ok([x, y, d])
}

fn linear_eval<T: Real>(
    m: &Module<'_>,
    x: &Bound<'_, PyAny>,
    y: &Bound<'_, PyAny>,
    t: f64,
    extrapolate: i64,
) -> Out {
    let [x, y, _] = curve::<T>(m, x, y, None)?;
    let t = T::from_f64(t);
    let v = run(m, &["curve", "t", "out"], move || {
        Linear::new(&x, &y, rule(extrapolate)?)?.eval(t)
    })?;
    tuple(m.py(), &v)
}

fn linear_integral<T: Real>(
    m: &Module<'_>,
    x: &Bound<'_, PyAny>,
    y: &Bound<'_, PyAny>,
    a: f64,
    b: f64,
    extrapolate: i64,
) -> Out {
    let [x, y, _] = curve::<T>(m, x, y, None)?;
    let (a, b) = (T::from_f64(a), T::from_f64(b));
    let v = run(m, &["curve", "a", "b", "out"], move || {
        Linear::new(&x, &y, rule(extrapolate)?)?.integral(a, b)
    })?;
    v.to_f64().into_py_any(m.py())
}

fn cubic_eval<T: Real>(
    m: &Module<'_>,
    x: &Bound<'_, PyAny>,
    y: &Bound<'_, PyAny>,
    d: &Bound<'_, PyAny>,
    t: f64,
    extrapolate: i64,
) -> Out {
    let [x, y, d] = curve::<T>(m, x, y, Some(d))?;
    let t = T::from_f64(t);
    let v = run(m, &["curve", "t", "out"], move || {
        PiecewiseCubic::new(&x, &y, &d, rule(extrapolate)?)?.eval(t)
    })?;
    tuple(m.py(), &v)
}

fn cubic_integral<T: Real>(
    m: &Module<'_>,
    x: &Bound<'_, PyAny>,
    y: &Bound<'_, PyAny>,
    d: &Bound<'_, PyAny>,
    ab: [f64; 2],
    extrapolate: i64,
) -> Out {
    let [x, y, d] = curve::<T>(m, x, y, Some(d))?;
    let [a, b] = ab.map(T::from_f64);
    let v = run(m, &["curve", "a", "b", "out"], move || {
        PiecewiseCubic::new(&x, &y, &d, rule(extrapolate)?)?.integral(a, b)
    })?;
    v.to_f64().into_py_any(m.py())
}

fn linear_values_sorted<T: Real>(
    m: &Module<'_>,
    x: &Bound<'_, PyAny>,
    y: &Bound<'_, PyAny>,
    t: &Bound<'_, PyAny>,
    extrapolate: i64,
) -> Out {
    let [x, y, _] = curve::<T>(m, x, y, None)?;
    let t = read::<T>(t)?;
    let v = run(m, &["curve", "t", "m", "out"], move || {
        let line = Linear::new(&x, &y, rule(extrapolate)?)?;
        let mut out = vec![zero::<T>(); t.len()];
        ricemath_interp::batch::linear_values_sorted(&line, &t, &mut out).map(|()| out)
    })?;
    list(m.py(), &v)
}

fn cubic_values_sorted<T: Real>(
    m: &Module<'_>,
    x: &Bound<'_, PyAny>,
    y: &Bound<'_, PyAny>,
    d: &Bound<'_, PyAny>,
    t: &Bound<'_, PyAny>,
    extrapolate: i64,
) -> Out {
    let [x, y, d] = curve::<T>(m, x, y, Some(d))?;
    let t = read::<T>(t)?;
    let v = run(m, &["curve", "t", "m", "out"], move || {
        let cubic = PiecewiseCubic::new(&x, &y, &d, rule(extrapolate)?)?;
        let mut out = vec![zero::<T>(); t.len()];
        ricemath_interp::batch::cubic_values_sorted(&cubic, &t, &mut out).map(|()| out)
    })?;
    list(m.py(), &v)
}

/// The grid x, y, z with the length check of the ctypes layer.
fn grid<T: Real>(
    m: &Module<'_>,
    x: &Bound<'_, PyAny>,
    y: &Bound<'_, PyAny>,
    z: &Bound<'_, PyAny>,
) -> PyResult<[Vec<T>; 3]> {
    let (x, y, z) = (read::<T>(x)?, read::<T>(y)?, read::<T>(z)?);
    expect(m, "z", x.len().saturating_mul(y.len()), z.len())?;
    Ok([x, y, z])
}

fn bilinear<T: Real>(
    m: &Module<'_>,
    xyz: [&Bound<'_, PyAny>; 3],
    p: &Bound<'_, PyAny>,
    extrapolate: i64,
) -> Out {
    let p = point::<T>(p)?;
    let [x, y, z] = grid::<T>(m, xyz[0], xyz[1], xyz[2])?;
    let names = point_names(&["grid"], p[0].to_f64());
    let v = run(m, &names, move || {
        ricemath_interp::bilinear(&x, &y, &z, p, rule(extrapolate)?)
    })?;
    gradient(m.py(), v)
}

fn bicubic_slopes<T: Real>(
    m: &Module<'_>,
    x: &Bound<'_, PyAny>,
    y: &Bound<'_, PyAny>,
    z: &Bound<'_, PyAny>,
) -> Out {
    let [x, y, z] = grid::<T>(m, x, y, z)?;
    let v = run(m, &["grid", "work", "slopes"], move || {
        let mut work = vec![zero::<T>(); x.len().max(y.len()).saturating_mul(3)];
        let mut slopes = vec![zero::<T>(); z.len().saturating_mul(3)];
        ricemath_interp::bicubic_slopes(&x, &y, &z, &mut work, &mut slopes).map(|()| slopes)
    })?;
    list(m.py(), &v)
}

fn bicubic<T: Real>(
    m: &Module<'_>,
    xyz: [&Bound<'_, PyAny>; 3],
    slopes: &Bound<'_, PyAny>,
    p: &Bound<'_, PyAny>,
    extrapolate: i64,
) -> Out {
    let p = point::<T>(p)?;
    let slopes = read::<T>(slopes)?;
    let cells = read::<T>(xyz[0])?
        .len()
        .saturating_mul(read::<T>(xyz[1])?.len());
    expect(m, "slopes", cells.saturating_mul(3), slopes.len())?;
    let [x, y, z] = grid::<T>(m, xyz[0], xyz[1], xyz[2])?;
    let names = point_names(&["grid", "slopes"], p[0].to_f64());
    let v = run(m, &names, move || {
        ricemath_interp::bicubic(&x, &y, &z, &slopes, p, rule(extrapolate)?)
    })?;
    gradient(m.py(), v)
}

type Any<'a, 'py> = Borrowed<'a, 'py, PyAny>;
/// Check a strictly increasing finite grid.
#[pyfunction]
#[pyo3(name = "check_grid", pass_module, signature = (x, min_points))]
fn py_check_grid(m: &Module<'_>, x: Any<'_, '_>, min_points: usize) -> Out {
    check_grid::<f64>(m, &x, min_points)
}

/// Check a strictly increasing finite grid. Single precision.
#[pyfunction]
#[pyo3(name = "check_grid_f32", pass_module, signature = (x, min_points))]
fn py_check_grid_f32(m: &Module<'_>, x: Any<'_, '_>, min_points: usize) -> Out {
    check_grid::<f32>(m, &x, min_points)
}

/// Check that every value is finite.
#[pyfunction]
#[pyo3(name = "check_values", pass_module, signature = (v))]
fn py_check_values(m: &Module<'_>, v: Any<'_, '_>) -> Out {
    check_values::<f64>(m, &v)
}

/// Check that every value is finite. Single precision.
#[pyfunction]
#[pyo3(name = "check_values_f32", pass_module, signature = (v))]
fn py_check_values_f32(m: &Module<'_>, v: Any<'_, '_>) -> Out {
    check_values::<f32>(m, &v)
}

/// Return the index of the interval of `t`.
#[pyfunction]
#[pyo3(name = "find_interval", pass_module, signature = (x, t))]
fn py_find_interval(m: &Module<'_>, x: Any<'_, '_>, t: f64) -> Out {
    find_interval::<f64>(m, &x, t)
}

/// Return the index of the interval of `t`. Single precision.
#[pyfunction]
#[pyo3(name = "find_interval_f32", pass_module, signature = (x, t))]
fn py_find_interval_f32(m: &Module<'_>, x: Any<'_, '_>, t: f64) -> Out {
    find_interval::<f32>(m, &x, t)
}

/// Return the Akima slopes.
#[pyfunction]
#[pyo3(name = "akima_slopes", pass_module, signature = (x, y))]
fn py_akima_slopes(m: &Module<'_>, x: Any<'_, '_>, y: Any<'_, '_>) -> Out {
    akima_slopes::<f64>(m, &x, &y)
}

/// Return the Akima slopes. Single precision.
#[pyfunction]
#[pyo3(name = "akima_slopes_f32", pass_module, signature = (x, y))]
fn py_akima_slopes_f32(m: &Module<'_>, x: Any<'_, '_>, y: Any<'_, '_>) -> Out {
    akima_slopes::<f32>(m, &x, &y)
}

/// Return the modified Akima slopes.
#[pyfunction]
#[pyo3(name = "makima_slopes", pass_module, signature = (x, y))]
fn py_makima_slopes(m: &Module<'_>, x: Any<'_, '_>, y: Any<'_, '_>) -> Out {
    makima_slopes::<f64>(m, &x, &y)
}

/// Return the modified Akima slopes. Single precision.
#[pyfunction]
#[pyo3(name = "makima_slopes_f32", pass_module, signature = (x, y))]
fn py_makima_slopes_f32(m: &Module<'_>, x: Any<'_, '_>, y: Any<'_, '_>) -> Out {
    makima_slopes::<f32>(m, &x, &y)
}

/// Return the PCHIP slopes.
#[pyfunction]
#[pyo3(name = "pchip_slopes", pass_module, signature = (x, y))]
fn py_pchip_slopes(m: &Module<'_>, x: Any<'_, '_>, y: Any<'_, '_>) -> Out {
    pchip_slopes::<f64>(m, &x, &y)
}

/// Return the PCHIP slopes. Single precision.
#[pyfunction]
#[pyo3(name = "pchip_slopes_f32", pass_module, signature = (x, y))]
fn py_pchip_slopes_f32(m: &Module<'_>, x: Any<'_, '_>, y: Any<'_, '_>) -> Out {
    pchip_slopes::<f32>(m, &x, &y)
}

/// Return periodic cubic spline slopes.
#[pyfunction]
#[pyo3(name = "periodic_spline_slopes", pass_module, signature = (x, y))]
fn py_periodic_spline_slopes(m: &Module<'_>, x: Any<'_, '_>, y: Any<'_, '_>) -> Out {
    periodic_spline_slopes::<f64>(m, &x, &y)
}

/// Return periodic cubic spline slopes. Single precision.
#[pyfunction]
#[pyo3(name = "periodic_spline_slopes_f32", pass_module, signature = (x, y))]
fn py_periodic_spline_slopes_f32(m: &Module<'_>, x: Any<'_, '_>, y: Any<'_, '_>) -> Out {
    periodic_spline_slopes::<f32>(m, &x, &y)
}

/// Return cubic spline slopes.
#[pyfunction]
#[pyo3(name = "cubic_spline_slopes", pass_module, signature = (x, y, end))]
fn py_cubic_spline_slopes(m: &Module<'_>, x: Any<'_, '_>, y: Any<'_, '_>, end: Any<'_, '_>) -> Out {
    cubic_spline_slopes::<f64>(m, &x, &y, &end)
}

/// Return cubic spline slopes. Single precision.
#[pyfunction]
#[pyo3(name = "cubic_spline_slopes_f32", pass_module, signature = (x, y, end))]
fn py_cubic_spline_slopes_f32(m: &Module<'_>, x: Any<'_, '_>, y: Any<'_, '_>, end: Any<'_, '_>) -> Out {
    cubic_spline_slopes::<f32>(m, &x, &y, &end)
}

/// Return the value and slope of a linear interpolant at `t`.
#[pyfunction]
#[pyo3(name = "linear_eval", pass_module, signature = (x, y, t, extrapolate = 0))]
fn py_linear_eval(m: &Module<'_>, x: Any<'_, '_>, y: Any<'_, '_>, t: f64, extrapolate: i64) -> Out {
    linear_eval::<f64>(m, &x, &y, t, extrapolate)
}

/// Return the value and slope of a linear interpolant at `t`. Single precision.
#[pyfunction]
#[pyo3(name = "linear_eval_f32", pass_module, signature = (x, y, t, extrapolate = 0))]
fn py_linear_eval_f32(m: &Module<'_>, x: Any<'_, '_>, y: Any<'_, '_>, t: f64, extrapolate: i64) -> Out {
    linear_eval::<f32>(m, &x, &y, t, extrapolate)
}

/// Return the integral of a linear interpolant from `a` to `b`.
#[pyfunction]
#[pyo3(name = "linear_integral", pass_module, signature = (x, y, a, b, extrapolate = 0))]
fn py_linear_integral(
    m: &Module<'_>,
    x: Any<'_, '_>,
    y: Any<'_, '_>,
    a: f64,
    b: f64,
    extrapolate: i64,
) -> Out {
    linear_integral::<f64>(m, &x, &y, a, b, extrapolate)
}

/// Return the integral of a linear interpolant from `a` to `b`. Single precision.
#[pyfunction]
#[pyo3(name = "linear_integral_f32", pass_module, signature = (x, y, a, b, extrapolate = 0))]
fn py_linear_integral_f32(
    m: &Module<'_>,
    x: Any<'_, '_>,
    y: Any<'_, '_>,
    a: f64,
    b: f64,
    extrapolate: i64,
) -> Out {
    linear_integral::<f32>(m, &x, &y, a, b, extrapolate)
}

/// Return the value and first two derivatives of a cubic Hermite curve at `t`.
#[pyfunction]
#[pyo3(name = "cubic_eval", pass_module, signature = (x, y, d, t, extrapolate = 0))]
fn py_cubic_eval(
    m: &Module<'_>,
    x: Any<'_, '_>,
    y: Any<'_, '_>,
    d: Any<'_, '_>,
    t: f64,
    extrapolate: i64,
) -> Out {
    cubic_eval::<f64>(m, &x, &y, &d, t, extrapolate)
}

/// Return the value and first two derivatives of a cubic Hermite curve at `t`. Single precision.
#[pyfunction]
#[pyo3(name = "cubic_eval_f32", pass_module, signature = (x, y, d, t, extrapolate = 0))]
fn py_cubic_eval_f32(
    m: &Module<'_>,
    x: Any<'_, '_>,
    y: Any<'_, '_>,
    d: Any<'_, '_>,
    t: f64,
    extrapolate: i64,
) -> Out {
    cubic_eval::<f32>(m, &x, &y, &d, t, extrapolate)
}

/// Return the integral of a cubic Hermite curve from `a` to `b`.
#[pyfunction]
#[pyo3(name = "cubic_integral", pass_module, signature = (x, y, d, a, b, extrapolate = 0))]
fn py_cubic_integral(
    m: &Module<'_>,
    x: Any<'_, '_>,
    y: Any<'_, '_>,
    d: Any<'_, '_>,
    a: f64,
    b: f64,
    extrapolate: i64,
) -> Out {
    cubic_integral::<f64>(m, &x, &y, &d, [a, b], extrapolate)
}

/// Return the integral of a cubic Hermite curve from `a` to `b`. Single precision.
#[pyfunction]
#[pyo3(name = "cubic_integral_f32", pass_module, signature = (x, y, d, a, b, extrapolate = 0))]
fn py_cubic_integral_f32(
    m: &Module<'_>,
    x: Any<'_, '_>,
    y: Any<'_, '_>,
    d: Any<'_, '_>,
    a: f64,
    b: f64,
    extrapolate: i64,
) -> Out {
    cubic_integral::<f32>(m, &x, &y, &d, [a, b], extrapolate)
}

/// Evaluate a linear interpolant at sorted `t`.
#[pyfunction]
#[pyo3(name = "linear_values_sorted", pass_module, signature = (x, y, t, extrapolate = 0))]
fn py_linear_values_sorted(
    m: &Module<'_>,
    x: Any<'_, '_>,
    y: Any<'_, '_>,
    t: Any<'_, '_>,
    extrapolate: i64,
) -> Out {
    linear_values_sorted::<f64>(m, &x, &y, &t, extrapolate)
}

/// Evaluate a linear interpolant at sorted `t`. Single precision.
#[pyfunction]
#[pyo3(name = "linear_values_sorted_f32", pass_module, signature = (x, y, t, extrapolate = 0))]
fn py_linear_values_sorted_f32(
    m: &Module<'_>,
    x: Any<'_, '_>,
    y: Any<'_, '_>,
    t: Any<'_, '_>,
    extrapolate: i64,
) -> Out {
    linear_values_sorted::<f32>(m, &x, &y, &t, extrapolate)
}

/// Evaluate a cubic Hermite curve at sorted `t`.
#[pyfunction]
#[pyo3(name = "cubic_values_sorted", pass_module, signature = (x, y, d, t, extrapolate = 0))]
fn py_cubic_values_sorted(
    m: &Module<'_>,
    x: Any<'_, '_>,
    y: Any<'_, '_>,
    d: Any<'_, '_>,
    t: Any<'_, '_>,
    extrapolate: i64,
) -> Out {
    cubic_values_sorted::<f64>(m, &x, &y, &d, &t, extrapolate)
}

/// Evaluate a cubic Hermite curve at sorted `t`. Single precision.
#[pyfunction]
#[pyo3(name = "cubic_values_sorted_f32", pass_module, signature = (x, y, d, t, extrapolate = 0))]
fn py_cubic_values_sorted_f32(
    m: &Module<'_>,
    x: Any<'_, '_>,
    y: Any<'_, '_>,
    d: Any<'_, '_>,
    t: Any<'_, '_>,
    extrapolate: i64,
) -> Out {
    cubic_values_sorted::<f32>(m, &x, &y, &d, &t, extrapolate)
}

/// Evaluate a bilinear surface at `p` and return a `Gradient`.
#[pyfunction]
#[pyo3(name = "bilinear", pass_module, signature = (x, y, z, p, extrapolate = 0))]
fn py_bilinear(
    m: &Module<'_>,
    x: Any<'_, '_>,
    y: Any<'_, '_>,
    z: Any<'_, '_>,
    p: Any<'_, '_>,
    extrapolate: i64,
) -> Out {
    bilinear::<f64>(m, [&x, &y, &z], &p, extrapolate)
}

/// Evaluate a bilinear surface at `p` and return a `Gradient`. Single precision.
#[pyfunction]
#[pyo3(name = "bilinear_f32", pass_module, signature = (x, y, z, p, extrapolate = 0))]
fn py_bilinear_f32(
    m: &Module<'_>,
    x: Any<'_, '_>,
    y: Any<'_, '_>,
    z: Any<'_, '_>,
    p: Any<'_, '_>,
    extrapolate: i64,
) -> Out {
    bilinear::<f32>(m, [&x, &y, &z], &p, extrapolate)
}

/// Return the zx, zy and zxy blocks of a bicubic surface.
#[pyfunction]
#[pyo3(name = "bicubic_slopes", pass_module, signature = (x, y, z))]
fn py_bicubic_slopes(m: &Module<'_>, x: Any<'_, '_>, y: Any<'_, '_>, z: Any<'_, '_>) -> Out {
    bicubic_slopes::<f64>(m, &x, &y, &z)
}

/// Return the zx, zy and zxy blocks of a bicubic surface. Single precision.
#[pyfunction]
#[pyo3(name = "bicubic_slopes_f32", pass_module, signature = (x, y, z))]
fn py_bicubic_slopes_f32(m: &Module<'_>, x: Any<'_, '_>, y: Any<'_, '_>, z: Any<'_, '_>) -> Out {
    bicubic_slopes::<f32>(m, &x, &y, &z)
}

/// Evaluate a bicubic surface at `p` and return a `Gradient`.
#[pyfunction]
#[pyo3(name = "bicubic", pass_module, signature = (x, y, z, slopes, p, extrapolate = 0))]
fn py_bicubic(
    m: &Module<'_>,
    x: Any<'_, '_>,
    y: Any<'_, '_>,
    z: Any<'_, '_>,
    slopes: Any<'_, '_>,
    p: Any<'_, '_>,
    extrapolate: i64,
) -> Out {
    bicubic::<f64>(m, [&x, &y, &z], &slopes, &p, extrapolate)
}

/// Evaluate a bicubic surface at `p` and return a `Gradient`. Single precision.
#[pyfunction]
#[pyo3(name = "bicubic_f32", pass_module, signature = (x, y, z, slopes, p, extrapolate = 0))]
fn py_bicubic_f32(
    m: &Module<'_>,
    x: Any<'_, '_>,
    y: Any<'_, '_>,
    z: Any<'_, '_>,
    slopes: Any<'_, '_>,
    p: Any<'_, '_>,
    extrapolate: i64,
) -> Out {
    bicubic::<f32>(m, [&x, &y, &z], &slopes, &p, extrapolate)
}

/// Add the functions to the module, ordered by source module of the core crate.
pub(crate) fn register(m: &Module<'_>) -> PyResult<()> {
    macro_rules! add {
        ($($f:ident),*) => { $( m.add_function(wrap_pyfunction!($f, m)?)?; )* };
    }
    add!(
        py_check_grid,
        py_check_grid_f32,
        py_check_values,
        py_check_values_f32,
        py_find_interval,
        py_find_interval_f32,
        py_akima_slopes,
        py_akima_slopes_f32,
        py_makima_slopes,
        py_makima_slopes_f32,
        py_pchip_slopes,
        py_pchip_slopes_f32,
        py_periodic_spline_slopes,
        py_periodic_spline_slopes_f32,
        py_cubic_spline_slopes,
        py_cubic_spline_slopes_f32,
        py_linear_eval,
        py_linear_eval_f32,
        py_linear_integral,
        py_linear_integral_f32,
        py_cubic_eval,
        py_cubic_eval_f32,
        py_cubic_integral,
        py_cubic_integral_f32,
        py_linear_values_sorted,
        py_linear_values_sorted_f32,
        py_cubic_values_sorted,
        py_cubic_values_sorted_f32,
        py_bilinear,
        py_bilinear_f32,
        py_bicubic_slopes,
        py_bicubic_slopes_f32,
        py_bicubic,
        py_bicubic_f32
    );
    Ok(())
}
