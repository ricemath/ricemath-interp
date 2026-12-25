//! Functions 43 to 64: finite-difference weights, derivatives of sampled data, and interpolated
//! values with uncertainty. Every call takes one list of f64 numbers: the header numbers first
//! (the last one is the point count `n`), then the lists. `code` is the end condition (52, 57 to 60)
//! or the stencil kind (45): 0 not-a-knot or central, 1 natural or forward, 2 clamped or backward,
//! 3 second derivative.
use super::{Fault, count, length, take};
use ricemath_interp::{
    Error, Float,
    fd_weights::{self as fd, StencilKind},
    spline::EndCondition,
    uncertain as un,
};

/// Most values in one result table.
const MAX_TABLE: usize = 16_777_216;

fn end<T: Float>(code: i32, left: f64, right: f64) -> Result<EndCondition<T>, Fault> {
    ricemath_interp_capi::end_from_code(code, T::from_f64(left), T::from_f64(right))
        .ok_or(Fault::BadCall("end kind must be from 0 to 3"))
}
fn put<T: Float>(out: &mut Vec<f64>, values: &[T]) {
    out.extend(values.iter().map(|v| v.to_f64()));
}
fn pair<T: Float>(out: &mut Vec<f64>, (v, u): (T, T)) {
    out.push(v.to_f64());
    out.push(u.to_f64());
}
fn triple<T: Float>(out: &mut Vec<f64>, (v, u, s): (T, T, bool)) {
    out.push(v.to_f64());
    out.push(u.to_f64());
    out.push(if s { 1.0 } else { 0.0 });
}

/// Run one of the functions 43 to 64.
pub(crate) fn call<T: Float>(
    function: u32,
    code: i32,
    args: &[f64],
    out: &mut Vec<f64>,
) -> Result<(), Fault> {
    length(Some(args.len()))?;
    // Header length: the numbers before the lists; the last one is the point count `n`.
    let header = match function {
        50 => 0,
        51 | 53 | 54 | 61 | 63 => 2,
        43 | 44 | 46 | 48 | 55 | 56 | 62 | 64 => 3,
        47 | 49 | 52 | 57 | 58 => 4,
        59 | 60 => 5,
        _ => return Err(Fault::BadCall("unsupported function")),
    };
    if args.len() < header {
        return Err(Fault::BadCall("too few fixed arguments"));
    }
    let a = |i: usize| args.get(i).copied().unwrap_or(0.0);
    let values: Vec<T> = args.iter().skip(header).map(|&v| T::from_f64(v)).collect();
    let t = |i: usize| T::from_f64(a(i));
    if function == 50 {
        out.push(fd::noise_gain(&values).to_f64());
        return Ok(());
    }
    let (x, rest) = take(&values, count(a(header - 1))?);
    let n = x.len();
    match function {
        43..=49 => fd_group(function, (x, rest), [a(0), a(1), a(2)], out)?,
        51 => {
            let mut w = vec![T::ZERO; n];
            un::influence_weights_linear(x, t(0), &mut w)?;
            put(out, &w);
        }
        52 => {
            let mut w = vec![T::ZERO; n];
            let mut work = vec![T::ZERO; 3 * n];
            un::influence_weights_cubic(x, end(code, a(1), a(2))?, t(0), &mut w, &mut work)?;
            put(out, &w);
        }
        53 | 54 | 55 | 61 | 62 | 63 | 64 => linear_group(function, (x, rest), (t(0), t(1)), out)?,
        56 => {
            let u = take(rest, n).0;
            out.push(un::covariance_between_linear(x, u, t(0), t(1))?.to_f64());
        }
        57..=60 => cubic_group(
            function,
            code,
            (x, rest),
            t(0),
            t(1),
            [a(1), a(2), a(3)],
            out,
        )?,
        _ => return Err(Fault::BadCall("unsupported function")),
    }
    Ok(())
}

/// Functions 43 to 49: finite-difference weights and derivatives. `p` holds `a(0)`, `a(1)`, `a(2)`.
fn fd_group<T: Float>(
    function: u32,
    (x, rest): (&[T], &[T]),
    p: [f64; 3],
    out: &mut Vec<f64>,
) -> Result<(), Fault> {
    let n = x.len();
    let t0 = T::from_f64(p[0]);
    match function {
        43 => {
            let mut w = vec![T::ZERO; n];
            let mut work = vec![T::ZERO; n];
            fd::fd_weights(t0, x, count(p[1])?, &mut w, &mut work)?;
            put(out, &w);
        }
        44 => {
            let rows = count(p[1])?.checked_add(1).and_then(|r| r.checked_mul(n));
            let rows = rows
                .filter(|&r| r <= MAX_TABLE)
                .ok_or(Fault::BadCall("table too large"))?;
            let mut w = vec![T::ZERO; rows];
            fd::fd_weights_all_orders(t0, x, count(p[1])?, &mut w)?;
            put(out, &w);
        }
        46 | 48 => {
            let (y, rest) = take(rest, n);
            let (order, points) = (count(p[0])?, count(p[1])?);
            let mut d = vec![T::ZERO; n];
            if function == 46 {
                fd::derivative_sampled(x, y, order, points, &mut d)?;
                put(out, &d);
            } else {
                let u = take(rest, n).0;
                let mut du = vec![T::ZERO; n];
                fd::derivative_sampled_u(x, y, u, order, points, &mut d, &mut du)?;
                put(out, &d);
                put(out, &du);
            }
        }
        47 | 49 => {
            let (y, rest) = take(rest, n);
            let (order, points) = (count(p[1])?, count(p[2])?);
            if function == 47 {
                out.push(fd::derivative_at(x, y, t0, order, points)?.to_f64());
            } else {
                let u = take(rest, n).0;
                pair(out, fd::derivative_at_u(x, y, u, t0, order, points)?);
            }
        }
        _ => return Err(Fault::BadCall("unsupported function")),
    }
    Ok(())
}

/// Functions 53 to 55 and 61 to 64: linear, PCHIP and Akima values with uncertainty.
fn linear_group<T: Float>(
    function: u32,
    (x, rest): (&[T], &[T]),
    (t0, t1): (T, T),
    out: &mut Vec<f64>,
) -> Result<(), Fault> {
    let n = x.len();
    let (y, rest) = take(rest, n);
    let mut work = vec![T::ZERO; 4 * n];
    match function {
        53 => pair(out, un::linear_u(x, y, take(rest, n).0, t0)?),
        54 => pair(
            out,
            un::linear_u_cov(x, y, take(rest, n.saturating_mul(n)).0, t0)?,
        ),
        55 => pair(out, un::linear_u_xq(x, y, take(rest, n).0, t0, t1)?),
        61 => triple(out, un::pchip_u(x, y, take(rest, n).0, t0, &mut work)?),
        62 => triple(
            out,
            un::pchip_u_xq(x, y, take(rest, n).0, t0, t1, &mut work)?,
        ),
        63 => triple(out, un::akima_u(x, y, take(rest, n).0, t0, &mut work)?),
        _ => triple(
            out,
            un::akima_u_xq(x, y, take(rest, n).0, t0, t1, &mut work)?,
        ),
    }
    Ok(())
}

/// Functions 57 to 60: cubic spline values and covariances. `e1` holds `a(1)`, `a(2)`, `a(3)`.
fn cubic_group<T: Float>(
    function: u32,
    code: i32,
    (x, rest): (&[T], &[T]),
    t0: T,
    t1: T,
    e1: [f64; 3],
    out: &mut Vec<f64>,
) -> Result<(), Fault> {
    let n = x.len();
    let mut work = vec![T::ZERO; 5 * n];
    if function == 60 {
        let u = take(rest, n).0;
        let e = end(code, e1[1], e1[2])?;
        out.push(un::covariance_between_cubic(x, u, e, t0, t1, &mut work)?.to_f64());
    } else {
        let (y, rest) = take(rest, n);
        match function {
            57 => pair(
                out,
                un::cubic_u(
                    x,
                    y,
                    take(rest, n).0,
                    end(code, e1[0], e1[1])?,
                    t0,
                    &mut work,
                )?,
            ),
            58 => pair(
                out,
                un::cubic_u_cov(
                    x,
                    y,
                    take(rest, n.saturating_mul(n)).0,
                    end(code, e1[0], e1[1])?,
                    t0,
                    &mut work,
                )?,
            ),
            _ => pair(
                out,
                un::cubic_u_xq(
                    x,
                    y,
                    take(rest, n).0,
                    end(code, e1[1], e1[2])?,
                    t0,
                    t1,
                    &mut work,
                )?,
            ),
        }
    }
    Ok(())
}

/// Function 45: weights of a standard stencil. `code` 0 central, 1 forward, 2 backward;
/// the header is `derivative order, accuracy order`.
pub(crate) fn stencil(code: i32, args: &[f64], out: &mut Vec<f64>) -> Result<(), Fault> {
    if args.len() < 2 {
        return Err(Fault::BadCall("too few fixed arguments"));
    }
    let kind = match code {
        0 => StencilKind::Central,
        1 => StencilKind::Forward,
        2 => StencilKind::Backward,
        _ => return Err(Fault::BadCall("stencil kind must be 0, 1 or 2")),
    };
    let mut w = [0.0_f64; 64];
    let (Some(&a0), Some(&a1)) = (args.first(), args.get(1)) else {
        return Err(Fault::BadCall("too few fixed arguments"));
    };
    let n = fd::fd_stencil_uniform(count(a0)?, count(a1)?, kind, &mut w)
        .map_err(|e: Error| Fault::Core(e))?;
    out.extend_from_slice(w.get(..n.min(64)).unwrap_or(&[]));
    Ok(())
}
