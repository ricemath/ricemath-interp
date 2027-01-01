//! Finite-difference weights on any grid, and derivatives of sampled data with uncertainty.
//!
//! For distinct nodes `x_0 .. x_{n-1}`, a point `x0` and a derivative order `m < n`, the weights
//! `c_j` are the numbers with `sum_j c_j p(x_j) = p^(m)(x0)` for every polynomial `p` of degree
//! below `n`. Then `c_j = L_j^(m)(x0)`, the `m`-th derivative at `x0` of the Lagrange basis
//! polynomial `L_j` of the nodes (the same definition written two ways; derived for this module).
//!
//! Method: for each `j` the code builds the coefficients of `L_j` in powers of `(x - x0)`. It
//! starts with the constant 1 and multiplies by `((x - x0) - (x_i - x0)) / (x_j - x_i)` for each
//! `i != j`. The weight is `m!` times the coefficient of `(x - x0)^m`. The cost is `n^2` for each
//! `j`, so `n^3` in all. The limit is 32 nodes.
//!
//! Units: if `x` has the unit `X` and `y` has the unit `Y`, a weight for the derivative of order
//! `m` has the unit `1 / X^m` and the derivative has the unit `Y / X^m`. A stencil for spacing 1
//! is divided by `h^m` for the spacing `h`.
//!
//! Every function runs in the caller's float type `T` (`f32` or `f64`), so the `f32` versions
//! are the same functions. The crate allocates nothing: the caller gives the output and work
//! slices, and the module uses only small arrays on the stack.
//!
//! Not built: `fd_weights_exact` (weights as exact fractions). The crate has no exact number type
//! and no dependency that has one.

use crate::grid::{get, get_mut};
use crate::{Error, Float, check_grid, check_values};

/// The largest number of nodes (or points of a window) that the functions of this module accept.
const MAX_NODES: usize = 32;

/// The kind of a stencil for uniform spacing.
///
/// # Citation
/// - source: `no formula: a selector of fd_stencil_uniform`
/// - locator: `missing`
/// - read: `none`
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum StencilKind {
    /// Nodes `-k .. k` around the point (an odd number of nodes).
    Central,
    /// Nodes `0 .. n-1` (the point is the first node).
    Forward,
    /// Nodes `-(n-1) .. 0` (the point is the last node).
    Backward,
}

fn invalid(name: &'static str, reason: &'static str) -> Error {
    Error::InvalidInput { name, reason }
}

fn check_nodes<T: Float>(x0: T, nodes: &[T]) -> Result<(), Error> {
    let n = nodes.len();
    if n == 0 {
        return Err(Error::TooFewPoints {
            name: "nodes",
            count: 0,
            needed: 1,
        });
    }
    if n > MAX_NODES {
        return Err(invalid("nodes", "at most 32 nodes"));
    }
    if !x0.is_finite() {
        return Err(invalid("x0", "must be finite"));
    }
    for (index, v) in nodes.iter().enumerate() {
        if !v.is_finite() {
            return Err(Error::NotFinite {
                name: "nodes",
                index,
            });
        }
    }
    for (second, v) in nodes.iter().enumerate() {
        for (first, w) in nodes.iter().take(second).enumerate() {
            if v == w {
                return Err(Error::DuplicatePoints { first, second });
            }
        }
    }
    Ok(())
}

fn factorial<T: Float>(m: usize) -> T {
    let mut r = T::ONE;
    let mut k = 2_u32;
    while (k as usize) <= m {
        r = r * T::from_u32(k);
        k += 1;
    }
    r
}

/// Coefficients of `L_j` in powers of `(x - x0)`, written to `p[0..n]` (`n = nodes.len()`).
fn lagrange_coefficients<T: Float>(x0: T, nodes: &[T], j: usize, p: &mut [T]) -> Result<(), Error> {
    let xj = *get(nodes, j)?;
    p.fill(T::ZERO);
    *get_mut(p, 0)? = T::ONE;
    let mut degree = 0_usize;
    for (i, &xi) in nodes.iter().enumerate() {
        if i == j {
            continue;
        }
        let shift = xi - x0;
        let den = xj - xi;
        for k in (0..=degree + 1).rev() {
            let lower = if k > 0 { *get(p, k - 1)? } else { T::ZERO };
            let cur = *get(p, k)?;
            *get_mut(p, k)? = (lower - shift * cur) / den;
        }
        degree += 1;
    }
    Ok(())
}

/// The weights for validated nodes: no checks of `x0` and the nodes.
fn weights_core<T: Float>(
    x0: T,
    nodes: &[T],
    m: usize,
    out: &mut [T],
    work: &mut [T],
) -> Result<(), Error> {
    let n = nodes.len();
    let scale = factorial::<T>(m);
    for (j, o) in out.iter_mut().enumerate().take(n) {
        let p = get_mut(work, ..n)?;
        lagrange_coefficients(x0, nodes, j, p)?;
        *o = scale * *get(p, m)?;
    }
    Ok(())
}

/// Computes the finite-difference weights of order `derivative_order` at `x0` for the `nodes`,
/// and writes them into `out`.
///
/// `nodes` has 1 to 32 distinct finite values in any order (a unit `X`); `x0` is finite and may
/// be on a node, between nodes or outside them. `derivative_order` must be below the number of
/// nodes. `out` must have the length of `nodes`; `work` must have at least that length. The
/// weights have the unit `1 / X^derivative_order`: the derivative of the samples `y_j` is
/// `sum_j out[j] * y_j`. It is exact for every polynomial of degree below the number of nodes.
/// The relative error of a weight is about `n^2` times the unit round-off of `T`, measured
/// against the largest weight (see `docs/expansion/finite-difference-weights-rs.md`).
///
/// # Usage
///
/// Use it to differentiate samples on an uneven grid. For equal spacing use
/// [`fd_stencil_uniform`]; for the derivative of a table use [`derivative_sampled`].
///
/// # Number type (D45)
///
/// Runs in the caller's number type `T` (`f32` or `f64`); nothing is computed in `f64` and
/// rounded once to `f32`.
///
/// # Citation
/// - source: `Lagrange basis polynomial derivative at x0: derived from the definition; no outside source read`
/// - locator: `missing`
/// - read: `none`
/// - source: `Fornberg, B. (1988), Generation of finite difference formulas on arbitrarily spaced grids, Math. Comp. 51, 699-706 (not used, not read)`
/// - locator: `missing`
/// - read: `none`
///
/// # Examples
///
/// ```
/// use ricemath_interp::fd_weights::fd_weights;
/// // First derivative at 0, three equally spaced nodes: (-1/2, 0, 1/2).
/// let mut c = [0.0_f64; 3];
/// fd_weights(0.0, &[-1.0, 0.0, 1.0], 1, &mut c, &mut [0.0; 3])?;
/// assert_eq!(c, [-0.5, 0.0, 0.5]);
/// # Ok::<(), ricemath_interp::Error>(())
/// ```
///
/// # Errors
///
/// - [`Error::TooFewPoints`]: `nodes` is empty.
/// - [`Error::InvalidInput`]: more than 32 nodes, `x0` not finite, or `derivative_order >= nodes.len()`.
/// - [`Error::NotFinite`]: a node is NaN or infinite.
/// - [`Error::DuplicatePoints`]: two nodes are equal.
/// - [`Error::LengthMismatch`]: `out` does not have the length of `nodes`.
/// - [`Error::BufferTooShort`]: `work` is shorter than `nodes`.
/// - [`Error::OutOfRange`]: a weight is not finite in `T`.
///
/// # See also
///
/// - [`fd_weights_all_orders`]: the table for all orders up to a maximum.
/// - [`fd_stencil_uniform`]: standard stencils for spacing 1.
/// - [`derivative_sampled`]: the derivative of sampled data at every sample.
///
/// # References
///
/// - Method: `docs/methods/fd_weights.md#fd_weights`.
/// - Source: Fornberg (1988), Mathematics of Computation 51(184), 699-706, doi:10.1090/s0025-5718-1988-0935077-0. Role: see-also. Locator: missing. Read: none, not read.
/// - Note: The spec says Fornberg (1988) was not used and not read; the weights are derived from the Lagrange basis.
pub fn fd_weights<T: Float>(
    x0: T,
    nodes: &[T],
    derivative_order: usize,
    out: &mut [T],
    work: &mut [T],
) -> Result<(), Error> {
    check_nodes(x0, nodes)?;
    let n = nodes.len();
    if derivative_order >= n {
        return Err(invalid(
            "derivative_order",
            "must be below the number of nodes",
        ));
    }
    if out.len() != n {
        return Err(Error::LengthMismatch {
            name: "out",
            expected: n,
            got: out.len(),
        });
    }
    if work.len() < n {
        return Err(Error::BufferTooShort {
            name: "work",
            needed: n,
            got: work.len(),
        });
    }
    weights_core(x0, nodes, derivative_order, out, work)?;
    crate::error::all_finite("out", out)
}

/// Computes the weights of every order from 0 to `max_order` at `x0`, and writes the table into
/// `out`: the weights of order `m` are `out[m * n .. (m + 1) * n]` with `n = nodes.len()`.
///
/// Order 0 gives the interpolation weights (the values of the Lagrange basis at `x0`). The rules
/// for `x0` and `nodes` are those of [`fd_weights`]. `max_order` must be below `n`; `out` must
/// have the length `(max_order + 1) * n`. The work memory is on the stack.
///
/// # Usage
///
/// Use it when you need several derivatives of the same samples at one point.
///
/// # Number type (D45)
///
/// Runs in the caller's number type `T` (`f32` or `f64`).
///
/// # Citation
/// - source: `Lagrange basis polynomial derivative at x0: derived from the definition; no outside source read`
/// - locator: `missing`
/// - read: `none`
///
/// # Examples
///
/// ```
/// use ricemath_interp::fd_weights::fd_weights_all_orders;
/// let mut table = [0.0_f64; 9];
/// fd_weights_all_orders(0.0, &[-1.0, 0.0, 1.0], 2, &mut table)?;
/// assert_eq!(table, [0.0, 1.0, 0.0, -0.5, 0.0, 0.5, 1.0, -2.0, 1.0]);
/// # Ok::<(), ricemath_interp::Error>(())
/// ```
///
/// # Errors
///
/// - [`Error::TooFewPoints`], [`Error::NotFinite`], [`Error::DuplicatePoints`]: as in [`fd_weights`].
/// - [`Error::InvalidInput`]: more than 32 nodes, `x0` not finite, or `max_order >= nodes.len()`.
/// - [`Error::LengthMismatch`]: `out` does not have the length `(max_order + 1) * nodes.len()`.
/// - [`Error::OutOfRange`]: a weight is not finite in `T`.
///
/// # See also
///
/// - [`fd_weights`]: one order, with a caller work slice.
/// - [`fd_stencil_uniform`]: standard stencils for spacing 1.
///
/// # References
///
/// - Method: `docs/methods/fd_weights.md#fd_weights_all_orders`.
pub fn fd_weights_all_orders<T: Float>(
    x0: T,
    nodes: &[T],
    max_order: usize,
    out: &mut [T],
) -> Result<(), Error> {
    check_nodes(x0, nodes)?;
    let n = nodes.len();
    if max_order >= n {
        return Err(invalid("max_order", "must be below the number of nodes"));
    }
    if out.len() != (max_order + 1) * n {
        return Err(Error::LengthMismatch {
            name: "out",
            expected: (max_order + 1) * n,
            got: out.len(),
        });
    }
    let mut buffer = [T::ZERO; MAX_NODES];
    for j in 0..n {
        let p = get_mut(&mut buffer, ..n)?;
        lagrange_coefficients(x0, nodes, j, p)?;
        for m in 0..=max_order {
            *get_mut(out, m * n + j)? = factorial::<T>(m) * *get(p, m)?;
        }
    }
    crate::error::all_finite("out", out)
}

/// Computes the weights of a standard stencil for spacing 1, writes them into `out` and returns
/// their number.
///
/// `derivative_order` and `accuracy_order` are at least 1. A central stencil has
/// `derivative_order + accuracy_order - 1` points rounded up to an odd number, at the nodes
/// `-k .. k`; the point is the middle node. A forward stencil has `derivative_order +
/// accuracy_order` points at the nodes `0 .. count-1`; a backward one has them at
/// `-(count-1) .. 0`. The number of points is at most 32 and `out` must hold it. For the spacing
/// `h` divide the weights by `h^derivative_order`.
///
/// # Usage
///
/// Use it for data on an equally spaced grid, for example `-1/2, 0, 1/2` for the central first
/// derivative with 3 points.
///
/// # Number type (D45)
///
/// Runs in the caller's number type `T` (`f32` or `f64`).
///
/// # Citation
/// - source: `Lagrange basis polynomial derivative at x0: derived from the definition; no outside source read`
/// - locator: `missing`
/// - read: `none`
///
/// # Examples
///
/// ```
/// use ricemath_interp::fd_weights::{StencilKind, fd_stencil_uniform};
/// let mut c = [0.0_f64; 8];
/// let count = fd_stencil_uniform(2, 2, StencilKind::Central, &mut c)?;
/// assert_eq!(&c[..count], &[1.0, -2.0, 1.0]);
/// # Ok::<(), ricemath_interp::Error>(())
/// ```
///
/// # Errors
///
/// - [`Error::InvalidInput`]: `derivative_order` or `accuracy_order` is 0, or the stencil would have more than 32 points.
/// - [`Error::BufferTooShort`]: `out` is shorter than the number of points.
/// - [`Error::OutOfRange`]: a weight is not finite in `T`.
///
/// # See also
///
/// - [`fd_weights`]: weights for any nodes.
/// - [`derivative_sampled`]: derivatives of sampled data.
///
/// # References
///
/// - Method: `docs/methods/fd_weights.md#fd_stencil_uniform`.
pub fn fd_stencil_uniform<T: Float>(
    derivative_order: usize,
    accuracy_order: usize,
    kind: StencilKind,
    out: &mut [T],
) -> Result<usize, Error> {
    if derivative_order == 0 {
        return Err(invalid("derivative_order", "must be at least 1"));
    }
    if accuracy_order == 0 {
        return Err(invalid("accuracy_order", "must be at least 1"));
    }
    if derivative_order.saturating_add(accuracy_order) > MAX_NODES + 1 {
        return Err(invalid(
            "accuracy_order",
            "the stencil has more than 32 points",
        ));
    }
    let count = match kind {
        StencilKind::Central => {
            let c = derivative_order + accuracy_order - 1;
            c + (1 - c % 2)
        }
        StencilKind::Forward | StencilKind::Backward => derivative_order + accuracy_order,
    };
    if count > MAX_NODES {
        return Err(invalid(
            "accuracy_order",
            "the stencil has more than 32 points",
        ));
    }
    if out.len() < count {
        return Err(Error::BufferTooShort {
            name: "out",
            needed: count,
            got: out.len(),
        });
    }
    let first: i64 = match kind {
        StencilKind::Central => -i64::try_from((count - 1) / 2).unwrap_or(0),
        StencilKind::Forward => 0,
        StencilKind::Backward => -i64::try_from(count - 1).unwrap_or(0),
    };
    let mut nodes = [T::ZERO; MAX_NODES];
    for (k, v) in nodes.iter_mut().enumerate().take(count) {
        let offset = first + i64::try_from(k).unwrap_or(0);
        *v = T::from_f64(f64::from(i32::try_from(offset).unwrap_or(0)));
    }
    let mut work = [T::ZERO; MAX_NODES];
    let nodes = get(&nodes, ..count)?;
    let out = get_mut(out, ..count)?;
    weights_core(T::ZERO, nodes, derivative_order, out, &mut work)?;
    crate::error::all_finite("out", out)?;
    Ok(count)
}

fn check_sampled<T: Float>(
    x: &[T],
    y: &[T],
    derivative_order: usize,
    points: usize,
) -> Result<(), Error> {
    check_grid("x", x, 2)?;
    check_values("y", y, x.len())?;
    if points > MAX_NODES {
        return Err(invalid("points", "at most 32 points"));
    }
    if points > x.len() {
        return Err(invalid("points", "more than the number of samples"));
    }
    if derivative_order >= points {
        return Err(invalid("derivative_order", "must be below points"));
    }
    Ok(())
}

/// The derivative at `x0` from the window that starts at sample `start`, and the root of the
/// sum of squares of the weights times `u` (when given).
fn window_value<T: Float>(
    x: &[T],
    y: &[T],
    u: Option<&[T]>,
    start: usize,
    x0: T,
    derivative_order: usize,
    points: usize,
) -> Result<(T, T), Error> {
    let nodes = get(x, start..start + points)?;
    let ys = get(y, start..start + points)?;
    let mut w = [T::ZERO; MAX_NODES];
    let mut work = [T::ZERO; MAX_NODES];
    let w = get_mut(&mut w, ..points)?;
    weights_core(x0, nodes, derivative_order, w, &mut work)?;
    let mut value = T::ZERO;
    for (c, v) in w.iter().zip(ys) {
        value += *c * *v;
    }
    let mut var = T::ZERO;
    if let Some(u) = u {
        for (c, s) in w.iter().zip(get(u, start..start + points)?) {
            let t = *c * *s;
            var += t * t;
        }
    }
    Ok((value, var.sqrt()))
}

fn centered_start(i: usize, n: usize, points: usize) -> usize {
    i.saturating_sub((points - 1) / 2).min(n - points)
}

/// Computes the derivative of order `derivative_order` of sampled data at every sample, from the
/// window of the `points` nearest samples, and writes it into `out`.
///
/// `x` is strictly increasing (unit `X`, at least 2 samples), `y` has its length (unit `Y`). For
/// the sample `i` the window starts at `i - (points - 1) / 2` (for an even number of points the
/// extra sample is on the right); near the two ends the window slides to stay inside the data,
/// so `out` has the length of `x`. The result has the unit `Y / X^derivative_order` and is exact
/// for polynomials of degree below `points`. `points` is at most 32 and at most `x.len()`;
/// `derivative_order` is below `points`.
///
/// # Usage
///
/// Use it for velocity from position or the slope of a calibration table. Noise in `y` grows
/// with the order and with a smaller spacing: see [`noise_gain`].
///
/// # Number type (D45)
///
/// Runs in the caller's number type `T` (`f32` or `f64`).
///
/// # Citation
/// - source: `Lagrange basis polynomial derivative at x0: derived from the definition; no outside source read`
/// - locator: `missing`
/// - read: `none`
///
/// # Examples
///
/// ```
/// use ricemath_interp::fd_weights::derivative_sampled;
/// let x = [0.0_f64, 1.0, 2.0, 3.0];
/// let y = [0.0, 1.0, 4.0, 9.0]; // y = x^2
/// let mut d = [0.0; 4];
/// derivative_sampled(&x, &y, 1, 3, &mut d)?;
/// assert_eq!(d, [0.0, 2.0, 4.0, 6.0]);
/// # Ok::<(), ricemath_interp::Error>(())
/// ```
///
/// # Errors
///
/// - [`Error::TooFewPoints`], [`Error::NotIncreasing`], [`Error::NotFinite`]: `x` is not a valid grid.
/// - [`Error::LengthMismatch`]: `y` or `out` does not have the length of `x`.
/// - [`Error::InvalidInput`]: `points` above 32 or above `x.len()`, or `derivative_order >= points`.
/// - [`Error::OutOfRange`]: a result is not finite in `T`.
///
/// # See also
///
/// - [`derivative_sampled_u`]: the same with the uncertainty.
/// - [`derivative_at`]: the derivative at a point between samples.
/// - [`fd_weights`]: the weights of one window.
///
/// # References
///
/// - Method: `docs/methods/fd_weights.md#derivative_sampled`.
pub fn derivative_sampled<T: Float>(
    x: &[T],
    y: &[T],
    derivative_order: usize,
    points: usize,
    out: &mut [T],
) -> Result<(), Error> {
    check_sampled(x, y, derivative_order, points)?;
    let n = x.len();
    if out.len() != n {
        return Err(Error::LengthMismatch {
            name: "out",
            expected: n,
            got: out.len(),
        });
    }
    for (i, o) in out.iter_mut().enumerate() {
        let start = centered_start(i, n, points);
        let x0 = *get(x, i)?;
        *o = window_value(x, y, None, start, x0, derivative_order, points)?.0;
    }
    crate::error::all_finite("out", out)
}

/// Computes the derivative at every sample as [`derivative_sampled`] does, and the standard
/// uncertainty of each result.
///
/// `u_y` holds the standard uncertainty of each `y` (finite, not negative, unit `Y`); the
/// samples are independent. The derivative is the weighted sum `sum_j c_j y_j`, so
/// `u^2 = sum_j c_j^2 u_j^2` (first order, exact for a linear sum). `out_u` has the unit
/// `Y / X^derivative_order`.
///
/// # Usage
///
/// Use it when the samples are measured with a known uncertainty.
///
/// # Number type (D45)
///
/// Runs in the caller's number type `T` (`f32` or `f64`).
///
/// # Citation
/// - source: `Propagation of independent uncertainties through a linear sum: derived for this module; no outside source read`
/// - locator: `missing`
/// - read: `none`
///
/// # Examples
///
/// ```
/// use ricemath_interp::fd_weights::derivative_sampled_u;
/// let x = [0.0_f64, 1.0, 2.0];
/// let y = [0.0, 1.0, 2.0];
/// let (mut d, mut u) = ([0.0; 3], [0.0; 3]);
/// derivative_sampled_u(&x, &y, &[0.1; 3], 1, 3, &mut d, &mut u)?;
/// assert_eq!(d, [1.0; 3]);
/// assert!((u[1] - 0.1 * 0.5_f64.sqrt()).abs() < 1e-15);
/// # Ok::<(), ricemath_interp::Error>(())
/// ```
///
/// # Errors
///
/// - Those of [`derivative_sampled`].
/// - [`Error::LengthMismatch`]: `u_y` or `out_u` does not have the length of `x`.
/// - [`Error::InvalidInput`]: an uncertainty is negative or not finite (name `u_y`).
///
/// # See also
///
/// - [`derivative_sampled`]: the derivative without the uncertainty.
/// - [`noise_gain`]: the factor for equal uncertainties.
///
/// # References
///
/// - Method: `docs/methods/fd_weights.md#derivative_sampled_u`.
pub fn derivative_sampled_u<T: Float>(
    x: &[T],
    y: &[T],
    u_y: &[T],
    derivative_order: usize,
    points: usize,
    out: &mut [T],
    out_u: &mut [T],
) -> Result<(), Error> {
    check_sampled(x, y, derivative_order, points)?;
    let n = x.len();
    check_uncertainty(u_y, n)?;
    for (name, len) in [("out", out.len()), ("out_u", out_u.len())] {
        if len != n {
            return Err(Error::LengthMismatch {
                name,
                expected: n,
                got: len,
            });
        }
    }
    for (i, (o, ou)) in out.iter_mut().zip(out_u.iter_mut()).enumerate() {
        let start = centered_start(i, n, points);
        let x0 = *get(x, i)?;
        (*o, *ou) = window_value(x, y, Some(u_y), start, x0, derivative_order, points)?;
    }
    crate::error::all_finite("out", out)?;
    crate::error::all_finite("out_u", out_u)
}

fn check_uncertainty<T: Float>(u_y: &[T], n: usize) -> Result<(), Error> {
    if u_y.len() != n {
        return Err(Error::LengthMismatch {
            name: "u_y",
            expected: n,
            got: u_y.len(),
        });
    }
    if u_y.iter().any(|u| !u.is_finite() || *u < T::ZERO) {
        return Err(invalid("u_y", "must be finite and not negative"));
    }
    Ok(())
}

fn at_start<T: Float>(
    x: &[T],
    xq: T,
    derivative_order: usize,
    points: usize,
) -> Result<usize, Error> {
    let n = x.len();
    if !xq.is_finite() {
        return Err(invalid("xq", "must be finite"));
    }
    if xq < *get(x, 0)? || xq > *get(x, n - 1)? {
        return Err(Error::OutsideGrid);
    }
    let _ = derivative_order;
    // The last sample not above xq, so that the interval [x_k, x_k+1] holds xq.
    let k = x.iter().take_while(|v| **v <= xq).count().saturating_sub(1);
    Ok(k.saturating_sub((points - 1) / 2).min(n - points))
}

/// Computes the derivative of order `derivative_order` at the point `xq` from the window of the
/// `points` samples nearest to the interval that holds `xq`.
///
/// `x`, `y`, `points` and `derivative_order` are as for [`derivative_sampled`]; `xq` is finite
/// and in `[x_0, x_last]` (unit `X`). The result has the unit `Y / X^derivative_order`.
///
/// # Usage
///
/// Use it for the slope of a table between its rows.
///
/// # Number type (D45)
///
/// Runs in the caller's number type `T` (`f32` or `f64`).
///
/// # Citation
/// - source: `Lagrange basis polynomial derivative at x0: derived from the definition; no outside source read`
/// - locator: `missing`
/// - read: `none`
///
/// # Examples
///
/// ```
/// use ricemath_interp::fd_weights::derivative_at;
/// let x = [0.0_f64, 1.0, 2.0, 4.0];
/// let y = [0.0, 1.0, 8.0, 64.0]; // y = x^3
/// let d = derivative_at(&x, &y, 1.5, 1, 4)?;
/// assert!((d - 6.75).abs() < 1e-12);
/// # Ok::<(), ricemath_interp::Error>(())
/// ```
///
/// # Errors
///
/// - Those of [`derivative_sampled`] for `x`, `y`, `points` and `derivative_order`.
/// - [`Error::InvalidInput`]: `xq` is not finite.
/// - [`Error::OutsideGrid`]: `xq` is outside `[x_0, x_last]`.
/// - [`Error::OutOfRange`]: the result is not finite in `T`.
///
/// # See also
///
/// - [`derivative_at_u`]: the same with the uncertainty.
/// - [`derivative_sampled`]: the derivative at every sample.
///
/// # References
///
/// - Method: `docs/methods/fd_weights.md#derivative_at`.
pub fn derivative_at<T: Float>(
    x: &[T],
    y: &[T],
    xq: T,
    derivative_order: usize,
    points: usize,
) -> Result<T, Error> {
    check_sampled(x, y, derivative_order, points)?;
    let start = at_start(x, xq, derivative_order, points)?;
    let (v, _) = window_value(x, y, None, start, xq, derivative_order, points)?;
    crate::error::finite("value", v)
}

/// Computes [`derivative_at`] and its standard uncertainty `sqrt(sum_j c_j^2 u_j^2)` for
/// independent samples with the uncertainties `u_y`. Returns `(value, uncertainty)`.
///
/// # Usage
///
/// Use it for a measured table with a known uncertainty in each `y`.
///
/// # Number type (D45)
///
/// Runs in the caller's number type `T` (`f32` or `f64`).
///
/// # Citation
/// - source: `Propagation of independent uncertainties through a linear sum: derived for this module; no outside source read`
/// - locator: `missing`
/// - read: `none`
///
/// # Examples
///
/// ```
/// use ricemath_interp::fd_weights::derivative_at_u;
/// let (d, u) = derivative_at_u(&[0.0_f64, 1.0], &[0.0, 2.0], &[0.1, 0.1], 0.5, 1, 2)?;
/// assert_eq!(d, 2.0);
/// assert!((u - 0.1 * 2.0_f64.sqrt()).abs() < 1e-15);
/// # Ok::<(), ricemath_interp::Error>(())
/// ```
///
/// # Errors
///
/// - Those of [`derivative_at`].
/// - [`Error::LengthMismatch`] or [`Error::InvalidInput`] (name `u_y`): as in [`derivative_sampled_u`].
///
/// # See also
///
/// - [`derivative_at`]: without the uncertainty.
/// - [`derivative_sampled_u`]: at every sample.
///
/// # References
///
/// - Method: `docs/methods/fd_weights.md#derivative_at_u`.
pub fn derivative_at_u<T: Float>(
    x: &[T],
    y: &[T],
    u_y: &[T],
    xq: T,
    derivative_order: usize,
    points: usize,
) -> Result<(T, T), Error> {
    check_sampled(x, y, derivative_order, points)?;
    check_uncertainty(u_y, x.len())?;
    let start = at_start(x, xq, derivative_order, points)?;
    let (v, u) = window_value(x, y, Some(u_y), start, xq, derivative_order, points)?;
    Ok((
        crate::error::finite("value", v)?,
        crate::error::finite("uncertainty", u)?,
    ))
}

/// Returns `sqrt(sum_j c_j^2)` for the `weights`: the factor by which white noise (equal,
/// independent uncertainty) in `y` grows in the derivative.
///
/// For the weights of order `m` on spacing `h` the factor grows as `1 / h^m`. An empty slice
/// gives 0. The result has the unit of the weights.
///
/// # Usage
///
/// Use it to choose `points` and the spacing: the uncertainty of the derivative is
/// `noise_gain(weights) * u` for samples with the same uncertainty `u`.
///
/// # Number type (D45)
///
/// Runs in the caller's number type `T` (`f32` or `f64`).
///
/// # Citation
/// - source: `Propagation of independent uncertainties through a linear sum: derived for this module; no outside source read`
/// - locator: `missing`
/// - read: `none`
///
/// # Examples
///
/// ```
/// use ricemath_interp::fd_weights::noise_gain;
/// assert_eq!(noise_gain(&[3.0_f64, 4.0]), 5.0);
/// ```
///
/// A NaN weight gives NaN. The function has no error type.
///
/// # See also
///
/// - [`fd_weights`]: the weights to give it.
/// - [`derivative_sampled_u`]: the uncertainty for unequal `u_y`.
///
/// # References
///
/// - Method: `docs/methods/fd_weights.md#noise_gain`.
pub fn noise_gain<T: Float>(weights: &[T]) -> T {
    let mut s = T::ZERO;
    for c in weights {
        s += *c * *c;
    }
    s.sqrt()
}

#[rustfmt::skip]
#[path = "generated/fd_weights.rs"]
mod forms;
pub use forms::*;
