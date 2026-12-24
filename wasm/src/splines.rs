//! Functions 17 to 29: B-splines and smoothing splines.
//!
//! Every call has the six header values `p0 p1 p2 n1 n2 n3`, then the lists A (n1 values),
//! B (n2 values) and C (n3 values). The result list is stated for each function in
//! `wasm/js/README.md`.
use super::{Fault, count, outside_rule, take};
use ricemath_interp::Float;
use ricemath_interp::bspline::{self, BsplineEnd};
use ricemath_interp::smoothing;

/// Number of header values.
pub(crate) const HEADER: usize = 6;

fn small(v: f64, name: &'static str) -> Result<usize, Fault> {
    if (0.0..=64.0).contains(&v) && (v.trunc() - v).abs() < f64::EPSILON {
        count(v)
    } else {
        Err(Fault::BadCall(name))
    }
}
fn index(i: usize) -> Result<f64, Fault> {
    u32::try_from(i)
        .map(f64::from)
        .map_err(|_| Fault::BadCall("index too large"))
}
fn z<T: Float>(n: usize) -> Result<Vec<T>, Fault> {
    if n > 16_777_216 {
        return Err(Fault::BadCall("length exceeds 16777216 values"));
    }
    Ok(vec![T::ZERO; n])
}
fn push<T: Float>(out: &mut Vec<f64>, v: &[T]) {
    out.extend(v.iter().map(|&x| x.to_f64()));
}

/// Run one spline function.
pub(crate) fn call_spline<T: Float>(
    function: u32,
    code: i32,
    args: &[f64],
    out: &mut Vec<f64>,
) -> Result<(), Fault> {
    if args.len() < HEADER {
        return Err(Fault::BadCall("too few fixed arguments"));
    }
    let p = |i: usize| args.get(i).copied().unwrap_or(0.0);
    let n1 = count(p(3))?;
    let n2 = count(p(4))?;
    let n3 = count(p(5))?;
    let values: Vec<T> = args.iter().skip(HEADER).map(|&v| T::from_f64(v)).collect();
    if values.len() != n1.saturating_add(n2).saturating_add(n3) {
        return Err(Fault::BadCall("list lengths do not match the header"));
    }
    let (a, rest) = take(&values, n1);
    let (b, c) = take(rest, n2);
    let (v0, v1, v2) = (T::from_f64(p(0)), T::from_f64(p(1)), T::from_f64(p(2)));
    if function >= 27 {
        return call_smoothing(function, p(0), (a, b, c), out, v0);
    }
    let k = small(p(0), "degree must be an integer from 0 to 64")?;
    let ncoef = n1.saturating_sub(k + 1);
    match function {
        17 => {
            let mut o = z::<T>(k + 1)?;
            let i = bspline::bspline_basis(a, k, v1, &mut o)?;
            out.push(index(i)?);
            push(out, &o);
        }
        18 => {
            let order = small(p(2), "order must be an integer from 0 to 64")?;
            let mut o = z::<T>((order + 1) * (k + 1))?;
            let i = bspline::bspline_basis_derivs(a, k, v1, order, &mut o)?;
            out.push(index(i)?);
            push(out, &o);
        }
        19 => out.push(bspline::bspline_value(a, b, k, v1)?.to_f64()),
        20 => {
            let order = small(p(2), "order must be an integer from 0 to 64")?;
            let ext = outside_rule(code)?;
            out.push(bspline::bspline_derivative(a, b, k, v1, order, ext)?.to_f64());
        }
        21 => out.push(bspline::bspline_integral(a, b, k, v1, v2)?.to_f64()),
        22 => {
            let mut t = z::<T>(n1 + 1)?;
            let mut cc = z::<T>(n2 + 1)?;
            bspline::bspline_insert_knot(a, b, k, v1, &mut t, &mut cc)?;
            push(out, &t);
            push(out, &cc);
        }
        23 | 26 => {
            let mut co = z::<T>(ncoef)?;
            let mut work = z::<T>(bspline::bspline_work_len(ncoef, k))?;
            if function == 23 {
                bspline::bspline_interpolate_knots(a, b, c, k, &mut co, &mut work)?;
            } else {
                bspline::bspline_least_squares(a, b, c, k, &mut co, &mut work)?;
            }
            push(out, &co);
        }
        24 | 25 => interpolate(function, code, k, (a, b, c), out)?,
        _ => return Err(Fault::BadCall("unsupported function")),
    }
    Ok(())
}

/// Functions 24 and 25: interpolation with a chosen end kind.
fn interpolate<T: Float>(
    function: u32,
    code: i32,
    k: usize,
    (a, b, c): (&[T], &[T], &[T]),
    out: &mut Vec<f64>,
) -> Result<(), Fault> {
    let (n1, n3) = (a.len(), c.len());
    let (nc, nk) = match (function, code) {
        (24, _) | (25, 0) => (n1, n1 + k + 1),
        (25, 1 | 2) => (n1 + k.saturating_sub(1), n1 + 2 * k),
        _ => return Err(Fault::BadCall("end kind must be 0, 1 or 2")),
    };
    let mut t = z::<T>(nk)?;
    let mut co = z::<T>(nc)?;
    let mut work = z::<T>(bspline::bspline_work_len(nc, k))?;
    if function == 24 {
        bspline::bspline_interpolate(a, b, k, &mut t, &mut co, &mut work)?;
    } else {
        let end = match code {
            0 => BsplineEnd::NotAKnot,
            1 => BsplineEnd::Natural,
            _ => {
                let (l, r) = take(c, n3 / 2);
                BsplineEnd::Clamped { left: l, right: r }
            }
        };
        bspline::bspline_interpolate_end(a, b, k, end, &mut t, &mut co, &mut work)?;
    }
    push(out, &t);
    push(out, &co);
    Ok(())
}

/// Functions 27 to 29: result is lambda, edf, sse, then the fitted values and the slopes.
fn call_smoothing<T: Float>(
    function: u32,
    _p0: f64,
    (x, y, w): (&[T], &[T], &[T]),
    out: &mut Vec<f64>,
    param: T,
) -> Result<(), Fault> {
    let n = x.len();
    let mut fit = z::<T>(n)?;
    let mut slopes = z::<T>(n)?;
    let mut work = z::<T>(smoothing::smoothing_spline_work_len(n))?;
    let w = if w.is_empty() { None } else { Some(w) };
    let r = match function {
        27 => smoothing::smoothing_spline_lambda(x, y, w, param, &mut fit, &mut slopes, &mut work)?,
        28 => smoothing::smoothing_spline_sse(x, y, w, param, &mut fit, &mut slopes, &mut work)?,
        29 => smoothing::smoothing_spline_gcv(x, y, w, &mut fit, &mut slopes, &mut work)?,
        _ => return Err(Fault::BadCall("unsupported function")),
    };
    out.extend([r.lambda().to_f64(), r.edf().to_f64(), r.sse().to_f64()]);
    push(out, &fit);
    push(out, &slopes);
    Ok(())
}
