//! Interpolation on a rectilinear grid in 3 and more dimensions.
//!
//! Every function takes the axes as a slice of slices. Each axis is strictly increasing with at
//! least 2 knots. The grid may have uneven spacing. The crate allocates nothing: the caller gives
//! every work slice.
//!
//! **Order of the values in memory.** `z` is stored in row-major order: the last axis varies
//! fastest. The value at the knots `(axes[0][i0], axes[1][i1], ..., axes[N-1][iN])` is
//! `z[((i0 * n1 + i1) * n2 + i2) * ... + iN]`, where `nk = axes[k].len()`. Example for 3 axes with
//! 2, 3 and 2 knots: `z[(i0 * 3 + i1) * 2 + i2]`, so `z[0]` is at `(0, 0, 0)`, `z[1]` at
//! `(0, 0, 1)`, `z[2]` at `(0, 1, 0)` and `z[6]` at `(1, 0, 0)`. This is the order of
//! [`bilinear`](crate::bilinear()) (`z[i * ny + j]`).
//!
//! **Outside the grid.** The caller chooses with [`Outside`]: an error, the edge value, or the
//! continuation of the end cell.
//!
//! Units: the knots and the point have the units of the axes; values and results have the units
//! of `z`; a gradient component has the units of `z` per unit of its axis.

use crate::cubic::hermite_local;
use crate::error::{all_finite, check_point, finite};
use crate::grid::{get, get_mut};
use crate::spline::{EndCondition, cubic_spline_slopes};
use crate::{Error, Float, check_grid, check_values, find_interval};

// The most axes that the N-dimensional functions accept.
const MAX_AXES: usize = 8;

const NAMES: [&str; MAX_AXES] = [
    "axes[0]", "axes[1]", "axes[2]", "axes[3]", "axes[4]", "axes[5]", "axes[6]", "axes[7]",
];

/// What to do for a point outside the grid.
///
/// # Citation
/// - source: `no formula: the input rules of PLAN.md`
/// - locator: `missing`
/// - read: `none`
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Outside {
    /// Return [`Error::OutsideGrid`].
    #[default]
    Error,
    /// Use the nearest point of the grid: each coordinate outside an axis is moved to the end of
    /// that axis. The gradient component of such an axis is 0.
    Edge,
    /// Continue the polynomial of the end cell (linear or cubic) outside the axis.
    Extend,
}

// The coordinate to use on one axis, and whether it was moved to the edge.
fn place<T: Float>(x: &[T], t: T, mode: Outside) -> Result<(T, bool), Error> {
    let first = *get(x, 0)?;
    let last = *get(x, x.len() - 1)?;
    if t >= first && t <= last {
        return Ok((t, false));
    }
    match mode {
        Outside::Error => Err(Error::OutsideGrid),
        Outside::Extend => Ok((t, false)),
        Outside::Edge => Ok((if t < first { first } else { last }, true)),
    }
}

// Checks the axes and `z`; returns the number of values.
fn check_axes<T: Float>(axes: &[&[T]], z: &[T]) -> Result<usize, Error> {
    if axes.is_empty() || axes.len() > MAX_AXES {
        return Err(Error::InvalidInput {
            name: "axes",
            reason: "the number of axes must be from 1 to 8",
        });
    }
    let mut n = 1_usize;
    for (k, a) in axes.iter().enumerate() {
        check_grid(get(&NAMES, k)?, a, 2)?;
        n = n.checked_mul(a.len()).ok_or(Error::InvalidInput {
            name: "axes",
            reason: "the number of grid values is too large",
        })?;
    }
    check_values("z", z, n)?;
    Ok(n)
}

fn check_p<T: Float>(axes: &[&[T]], p: &[T]) -> Result<(), Error> {
    if p.len() != axes.len() {
        return Err(Error::LengthMismatch {
            name: "p",
            expected: axes.len(),
            got: p.len(),
        });
    }
    p.iter().try_for_each(|&t| check_point("p", t))
}

/// Linear interpolation at `p` on an N-dimensional grid, with the gradient written to `grad`.
/// Returns the value.
fn linear_core<T: Float>(
    axes: &[&[T]],
    z: &[T],
    p: &[T],
    outside: Outside,
    grad: Option<&mut [T]>,
) -> Result<T, Error> {
    check_axes(axes, z)?;
    check_p(axes, p)?;
    let dims = axes.len();
    if let Some(g) = grad.as_deref() {
        if g.len() != dims {
            return Err(Error::LengthMismatch {
                name: "grad",
                expected: dims,
                got: g.len(),
            });
        }
    }
    let mut cell = [0_usize; MAX_AXES];
    let mut s = [T::ZERO; MAX_AXES];
    let mut h = [T::ONE; MAX_AXES];
    let mut moved = [false; MAX_AXES];
    let mut stride = [0_usize; MAX_AXES];
    let mut acc = 1_usize;
    for k in (0..dims).rev() {
        *get_mut(&mut stride, k)? = acc;
        acc *= get(axes, k)?.len();
    }
    let mut base = 0_usize;
    for k in 0..dims {
        let x = *get(axes, k)?;
        let (t, edge) = place(x, *get(p, k)?, outside)?;
        let i = find_interval(x, t);
        let lo = *get(x, i)?;
        let hk = *get(x, i + 1)? - lo;
        *get_mut(&mut cell, k)? = i;
        *get_mut(&mut h, k)? = hk;
        *get_mut(&mut s, k)? = (t - lo) / hk;
        *get_mut(&mut moved, k)? = edge;
        base += i * *get(&stride, k)?;
    }
    let corners = 1_usize << dims;
    let mut buf = [T::ZERO; 1 << MAX_AXES];
    // Corner c has bit (dims - 1 - k) set when it is the upper knot of axis k, so c is the
    // row-major order of the 2 x 2 x ... block.
    for c in 0..corners {
        let mut off = base;
        for k in 0..dims {
            if (c >> (dims - 1 - k)) & 1 == 1 {
                off += *get(&stride, k)?;
            }
        }
        *get_mut(&mut buf, c)? = *get(z, off)?;
    }
    if let Some(g) = grad {
        let mut work = [T::ZERO; 1 << MAX_AXES];
        for want in 0..dims {
            work.copy_from_slice(&buf);
            let mut size = corners;
            for k in 0..dims {
                size /= 2;
                for c in 0..size {
                    let a = *get(&work, c)?;
                    let b = *get(&work, c + size)?;
                    *get_mut(&mut work, c)? = if k == want {
                        if *get(&moved, k)? {
                            T::ZERO
                        } else {
                            (b - a) / *get(&h, k)?
                        }
                    } else {
                        a + *get(&s, k)? * (b - a)
                    };
                }
            }
            *get_mut(g, want)? = finite("value", *get(&work, 0)?)?;
        }
    }
    let mut size = corners;
    for k in 0..dims {
        size /= 2;
        for c in 0..size {
            let a = *get(&buf, c)?;
            let b = *get(&buf, c + size)?;
            *get_mut(&mut buf, c)? = a + *get(&s, k)? * (b - a);
        }
    }
    finite("value", *get(&buf, 0)?)
}

/// Linear interpolation on an N-dimensional grid (N from 1 to 8), value only.
///
/// `axes[k]` holds the knots of axis `k`: at least 2, finite, strictly increasing, any unit. `z`
/// has `axes[0].len() * axes[1].len() * ...` values, last axis fastest (see the module doc).
/// `p` has one coordinate for each axis. In the cell of `p`, with `s_k = (p_k - lo_k) / h_k`, the
/// function folds the `2^N` corner values one axis at a time, `a + s_k (b - a)`, first axis
/// first. A function that is linear in each axis is returned within rounding. For 2 axes the
/// result is the value of [`bilinear`](crate::bilinear()), bit for bit.
///
/// # Usage
///
/// Use it for a table in 4 or more dimensions, or when you need no gradient. Call
/// [`linear3`] for 3 axes with the gradient, or [`linear_nd_grad`] for N axes with the gradient.
///
/// # Errors
///
/// [`Error::InvalidInput`] named `"axes"` when there are 0 or more than 8 axes, or the grid has
/// more values than `usize` holds; [`Error::TooFewPoints`], [`Error::NotFinite`] or
/// [`Error::NotIncreasing`] for an axis (named `"axes[k]"`); [`Error::LengthMismatch`] for `z`
/// or `p`; [`Error::NotFinite`] for `z`; [`Error::InvalidInput`] named `"p"` for a coordinate
/// that is not finite; [`Error::OutsideGrid`] with [`Outside::Error`]; [`Error::OutOfRange`]
/// named `"value"` for a result that is not finite.
///
/// # Number type (D45)
///
/// Runs in the caller's number type `T` (`f32` or `f64`). No published f64 coefficient is used.
///
/// # Citation
/// - source: `Multilinear interpolation on a rectilinear grid (derived from the definition: linear in each axis, equal to z at the knots)`
/// - locator: `missing`
/// - read: `none`
///
/// # Examples
///
/// ```
/// use ricemath_interp::ndgrid::{Outside, linear_nd};
/// let x = [0.0_f64, 1.0];
/// let y = [0.0, 2.0];
/// let w = [0.0, 4.0];
/// // z = 1 + x + 2 y + 3 w, last axis fastest.
/// let z = [1.0, 13.0, 5.0, 17.0, 2.0, 14.0, 6.0, 18.0];
/// let v = linear_nd(&[&x, &y, &w], &z, &[0.5, 1.0, 2.0], Outside::Error)?;
/// assert_eq!(v, 9.5);
/// # Ok::<(), ricemath_interp::Error>(())
/// ```
///
/// # See also
///
/// - [`linear_nd_grad`]: the same with the gradient.
/// - [`linear3`]: 3 axes, value and gradient in one array.
/// - [`nearest_nd`]: the value of the nearest knot.
///
/// # References
///
/// - Method: `docs/methods/ndgrid.md#linear_nd`.
pub fn linear_nd<T: Float>(axes: &[&[T]], z: &[T], p: &[T], outside: Outside) -> Result<T, Error> {
    linear_core(axes, z, p, outside, None)
}

/// Linear interpolation on an N-dimensional grid (N from 1 to 8), with the gradient.
///
/// The same as [`linear_nd`]. The function writes the partial derivatives of the interpolant to
/// `grad` (length N, units of `z` per unit of the axis) and returns the value. Inside the cell
/// the partial of axis `k` is the difference of the two folded values along `k`, divided by
/// `h_k`. At a cell face the gradient jumps; the cell on the right is used. With
/// [`Outside::Edge`] the component of a moved axis is 0.
///
/// # Usage
///
/// Use it when you need the slope of a table in N dimensions. Common mistake: `grad` of the wrong
/// length.
///
/// # Errors
///
/// The errors of [`linear_nd`], and [`Error::LengthMismatch`] named `"grad"` when
/// `grad.len() != axes.len()`.
///
/// # Number type (D45)
///
/// Runs in the caller's number type `T` (`f32` or `f64`). No published f64 coefficient is used.
///
/// # Citation
/// - source: `Multilinear interpolation on a rectilinear grid (derived from the definition: linear in each axis, equal to z at the knots)`
/// - locator: `missing`
/// - read: `none`
///
/// # Examples
///
/// ```
/// use ricemath_interp::ndgrid::{Outside, linear_nd_grad};
/// let x = [0.0_f64, 1.0];
/// let y = [0.0, 2.0];
/// let z = [1.0, 5.0, 2.0, 6.0]; // z = 1 + x + 2 y
/// let mut grad = [0.0; 2];
/// let v = linear_nd_grad(&[&x, &y], &z, &[0.5, 1.0], Outside::Error, &mut grad)?;
/// assert_eq!((v, grad), (3.5, [1.0, 2.0]));
/// # Ok::<(), ricemath_interp::Error>(())
/// ```
///
/// # See also
///
/// - [`linear_nd`]: value only.
/// - [`linear3`]: 3 axes in one array.
///
/// # References
///
/// - Method: `docs/methods/ndgrid.md#linear_nd_grad`.
pub fn linear_nd_grad<T: Float>(
    axes: &[&[T]],
    z: &[T],
    p: &[T],
    outside: Outside,
    grad: &mut [T],
) -> Result<T, Error> {
    linear_core(axes, z, p, outside, Some(grad))
}

/// Linear interpolation on a 3-D grid: `[value, dz/dx, dz/dy, dz/dw]`.
///
/// The axes are `x`, `y` and `w`; `z[(i * ny + j) * nw + k]` is the value at `(x[i], y[j], w[k])`.
/// The method and the errors are those of [`linear_nd_grad`] with 3 axes.
///
/// # Usage
///
/// Use it for a table of values on a 3-D grid with uneven spacing, for example a temperature by
/// height, latitude and longitude. The point `p = [x, y, w]` has the units of the axes.
///
/// # Errors
///
/// The errors of [`linear_nd_grad`]; the axis names are `"axes[0]"` to `"axes[2]"`.
///
/// # Number type (D45)
///
/// Runs in the caller's number type `T` (`f32` or `f64`). No published f64 coefficient is used.
///
/// # Citation
/// - source: `Multilinear interpolation on a rectilinear grid (derived from the definition: linear in each axis, equal to z at the knots)`
/// - locator: `missing`
/// - read: `none`
///
/// # Examples
///
/// ```
/// use ricemath_interp::ndgrid::{Outside, linear3};
/// let a = [0.0_f64, 1.0];
/// let z = [0.0, 3.0, 2.0, 5.0, 1.0, 4.0, 3.0, 6.0]; // z = x + 2 y + 3 w
/// let r = linear3(&a, &a, &a, &z, [0.5, 0.5, 0.5], Outside::Error)?;
/// assert_eq!(r, [3.0, 1.0, 2.0, 3.0]);
/// # Ok::<(), ricemath_interp::Error>(())
/// ```
///
/// # See also
///
/// - [`linear_nd_grad`]: N axes.
/// - [`tricubic`]: a smooth function on the same grid.
///
/// # References
///
/// - Same method as `linear_nd_grad`.
pub fn linear3<T: Float>(
    x: &[T],
    y: &[T],
    w: &[T],
    z: &[T],
    p: [T; 3],
    outside: Outside,
) -> Result<[T; 4], Error> {
    let mut g = [T::ZERO; 3];
    let v = linear_core(&[x, y, w], z, &p, outside, Some(&mut g))?;
    Ok([v, g[0], g[1], g[2]])
}

/// The value of the nearest knot of an N-dimensional grid (N from 1 to 8).
///
/// On each axis the function takes the knot nearest to the coordinate; at the middle of two
/// knots it takes the lower one. The result is the value `z` at that grid point.
/// [`Outside::Edge`] and [`Outside::Extend`] give the value at the nearest edge knot.
///
/// # Usage
///
/// Use it for classes or codes that must not be mixed (for example a land-use table).
///
/// # Errors
///
/// The errors of [`linear_nd`].
///
/// # Number type (D45)
///
/// Runs in the caller's number type `T` (`f32` or `f64`). No published f64 coefficient is used.
///
/// # Citation
/// - source: `Nearest-neighbour lookup (derived from the definition: the value at the knot of least distance on each axis)`
/// - locator: `missing`
/// - read: `none`
///
/// # Examples
///
/// ```
/// use ricemath_interp::ndgrid::{Outside, nearest_nd};
/// let x = [0.0_f64, 1.0, 4.0];
/// let y = [0.0, 1.0];
/// let z = [1.0, 2.0, 3.0, 4.0, 5.0, 6.0];
/// assert_eq!(nearest_nd(&[&x, &y], &z, &[3.0, 0.2], Outside::Error)?, 5.0);
/// # Ok::<(), ricemath_interp::Error>(())
/// ```
///
/// # See also
///
/// - [`linear_nd`]: the smooth form.
///
/// # References
///
/// - Method: `docs/methods/ndgrid.md#nearest_nd`.
pub fn nearest_nd<T: Float>(axes: &[&[T]], z: &[T], p: &[T], outside: Outside) -> Result<T, Error> {
    check_axes(axes, z)?;
    check_p(axes, p)?;
    let mut off = 0_usize;
    for (k, &x) in axes.iter().enumerate() {
        let (t, _) = place(x, *get(p, k)?, outside)?;
        let i = find_interval(x, t);
        let lo = *get(x, i)?;
        let hi = *get(x, i + 1)?;
        let pick = if t - lo <= hi - t { i } else { i + 1 };
        off = off * x.len() + pick;
    }
    Ok(*get(z, off)?)
}

/// The length of the `slopes` slice of [`tricubic_slopes`] for 3 axes of `nx`, `ny`, `nw` knots.
///
/// # Usage
///
/// Use it to size the slice. The result is `7 * nx * ny * nw`.
///
/// # Citation
/// - source: `no formula: size of the slopes storage`
/// - locator: `missing`
/// - read: `none`
///
/// # Examples
///
/// ```
/// assert_eq!(ricemath_interp::ndgrid::tricubic_slopes_len(2, 3, 4), 168);
/// ```
///
/// # See also
///
/// - [`tricubic_slopes`]: fills the slice.
///
/// # References
///
/// - Method: `docs/methods/ndgrid.md#tricubic_slopes_len`.
#[must_use]
pub fn tricubic_slopes_len(nx: usize, ny: usize, nw: usize) -> usize {
    7 * nx * ny * nw
}

// Slopes along axis `axis` (0, 1 or 2) of the 3-D array `src` into `dst`.
fn along<T: Float>(
    x: &[T],
    stride: usize,
    src: &[T],
    dst: &mut [T],
    work: &mut [T],
) -> Result<(), Error> {
    let len = x.len();
    let m = len;
    let (line, rest) = work.split_at_mut(m);
    let (scratch, d) = rest.split_at_mut(m);
    let lines = src.len() / len;
    let range = |_| Error::OutOfRange { name: "slopes" };
    for o in 0..lines {
        let start = (o / stride) * (stride * len) + (o % stride);
        for i in 0..len {
            *get_mut(line, i)? = *get(src, start + i * stride)?;
        }
        cubic_spline_slopes(
            x,
            get(line, ..len)?,
            EndCondition::NotAKnot,
            scratch,
            get_mut(d, ..len)?,
        )
        .map_err(range)?;
        for i in 0..len {
            *get_mut(dst, start + i * stride)? = *get(d, i)?;
        }
    }
    Ok(())
}

/// The slopes that [`tricubic`] needs: the tensor form of [`bicubic_slopes`](crate::bicubic_slopes).
///
/// `z[(i * ny + j) * nw + k]` is the value at `(x[i], y[j], w[k])`. `slopes` has exactly
/// [`tricubic_slopes_len`] `= 7 n` values (`n = nx * ny * nw`), in 7 blocks of `n`: `zx`, `zy`,
/// `zxy`, `zw`, `zxw`, `zyw`, `zxyw`. Each block is made by a not-a-knot cubic spline along the
/// axis of its lowest letter, of the block without that letter (for example `zxy` is the slope along
/// `y` of `zx`). `work` has at least 3 times the longest axis.
///
/// # Usage
///
/// Call it once for each grid, then call [`tricubic`] for each point. Each axis needs at least
/// 2 knots; with 4 or more knots a function that is a cubic in each variable is reproduced.
///
/// # Errors
///
/// [`Error::TooFewPoints`], [`Error::NotFinite`] or [`Error::NotIncreasing`] for an axis (named
/// `"axes[0]"` to `"axes[2]"`); [`Error::LengthMismatch`] for `z` or `slopes`;
/// [`Error::BufferTooShort`] named `"work"`; [`Error::OutOfRange`] named `"slopes"`.
///
/// # Number type (D45)
///
/// Runs in the caller's number type `T` (`f32` or `f64`). No published f64 coefficient is used.
///
/// # Citation
/// - source: `Tensor-product cubic Hermite interpolation (derived from the bicubic method of this crate by one more factor)`
/// - locator: `missing`
/// - read: `none`
///
/// # Examples
///
/// ```
/// use ricemath_interp::ndgrid::{Outside, tricubic, tricubic_slopes, tricubic_slopes_len};
/// let a = [0.0_f64, 1.0];
/// let z = [0.0, 3.0, 2.0, 5.0, 1.0, 4.0, 3.0, 6.0]; // z = x + 2 y + 3 w
/// let mut slopes = [0.0; 56];
/// assert_eq!(tricubic_slopes_len(2, 2, 2), 56);
/// tricubic_slopes(&a, &a, &a, &z, &mut [0.0; 6], &mut slopes)?;
/// let r = tricubic(&a, &a, &a, &z, &slopes, [0.5, 0.5, 0.5], Outside::Error)?;
/// assert_eq!(r, [3.0, 1.0, 2.0, 3.0]);
/// # Ok::<(), ricemath_interp::Error>(())
/// ```
///
/// # See also
///
/// - [`tricubic`]: uses the slopes.
/// - [`bicubic_slopes`](crate::bicubic_slopes): the 2-D form.
///
/// # References
///
/// - Method: `docs/methods/ndgrid.md#tricubic_slopes`.
/// - Note: The spec derives it from the bicubic method; de Boor was not read; no ref is made.
/// - Gap: source not read: the register has no read ref with a locator.
pub fn tricubic_slopes<T: Float>(
    x: &[T],
    y: &[T],
    w: &[T],
    z: &[T],
    work: &mut [T],
    slopes: &mut [T],
) -> Result<(), Error> {
    let axes = [x, y, w];
    let n = check_axes(&axes, z)?;
    if slopes.len() != 7 * n {
        return Err(Error::LengthMismatch {
            name: "slopes",
            expected: 7 * n,
            got: slopes.len(),
        });
    }
    let m = x.len().max(y.len()).max(w.len());
    if work.len() < 3 * m {
        return Err(Error::BufferTooShort {
            name: "work",
            needed: 3 * m,
            got: work.len(),
        });
    }
    let strides = [y.len() * w.len(), w.len(), 1];
    // Block q (0..7) has the mask q + 1: bit 0 = x, bit 1 = y, bit 2 = w. It is made from the
    // block with the lowest bit removed, by the slope along the axis of that bit.
    for mask in 1_usize..8 {
        let bit = mask.trailing_zeros() as usize;
        let from = mask & (mask - 1);
        let (before, after) = slopes.split_at_mut((mask - 1) * n);
        let dst = get_mut(after, ..n)?;
        let src: &[T] = if from == 0 {
            z
        } else {
            get(before, (from - 1) * n..from * n)?
        };
        along(get(&axes, bit)?, *get(&strides, bit)?, src, dst, work)?;
    }
    all_finite("slopes", slopes)
}

/// Tricubic interpolation on a 3-D grid: `[value, dz/dx, dz/dy, dz/dw]`.
///
/// In the cell of `p` the function does cubic Hermite interpolation along `x` on the four edges
/// of the cell, then along `y`, then along `w`, using the 8 numbers at each corner (`z`, `zx`,
/// `zy`, `zxy`, `zw`, `zxw`, `zyw`, `zxyw`). This is the tensor form of
/// [`bicubic`](crate::bicubic()). The gradient comes from the derivatives of the same steps. A
/// function that is a cubic in each variable is returned within rounding when each axis has at
/// least 4 knots.
///
/// # Usage
///
/// Use it for a smooth function of 3 variables on a table. `slopes` comes from
/// [`tricubic_slopes`] for the same `x`, `y`, `w`, `z`. Use [`linear3`] when a function with
/// creases is good enough.
///
/// # Errors
///
/// The errors of [`tricubic_slopes`] for the axes and `z`; [`Error::LengthMismatch`] for `slopes`
/// (length `7 n`); [`Error::InvalidInput`] named `"p"`; [`Error::OutsideGrid`] with
/// [`Outside::Error`]; [`Error::OutOfRange`] named `"value"`. With [`Outside::Edge`] the gradient
/// component of a moved axis is 0.
///
/// # Number type (D45)
///
/// Runs in the caller's number type `T` (`f32` or `f64`). No published f64 coefficient is used.
///
/// # Citation
/// - source: `Tensor-product cubic Hermite interpolation (derived from the bicubic method of this crate by one more factor)`
/// - locator: `missing`
/// - read: `none`
///
/// # Examples
///
/// ```
/// use ricemath_interp::ndgrid::{Outside, tricubic, tricubic_slopes};
/// let a = [0.0_f64, 1.0, 2.0, 3.0];
/// let z: Vec<f64> = (0..64).map(|i| (i / 16) as f64 + 2.0 * ((i / 4) % 4) as f64).collect();
/// let mut slopes = [0.0; 448];
/// tricubic_slopes(&a, &a, &a, &z, &mut [0.0; 12], &mut slopes)?;
/// let r = tricubic(&a, &a, &a, &z, &slopes, [1.5, 0.5, 2.5], Outside::Error)?;
/// assert!((r[0] - 2.5).abs() < 1e-12 && (r[2] - 2.0).abs() < 1e-12);
/// # Ok::<(), ricemath_interp::Error>(())
/// ```
///
/// # See also
///
/// - [`tricubic_slopes`]: makes `slopes`.
/// - [`linear3`]: the linear form.
///
/// # References
///
/// - Method: `docs/methods/ndgrid.md#tricubic`.
/// - Note: The spec derives it from the bicubic method; de Boor was not read; no ref is made.
/// - Gap: source not read: the register has no read ref with a locator.
pub fn tricubic<T: Float>(
    x: &[T],
    y: &[T],
    w: &[T],
    z: &[T],
    slopes: &[T],
    p: [T; 3],
    outside: Outside,
) -> Result<[T; 4], Error> {
    let axes = [x, y, w];
    let n = check_axes(&axes, z)?;
    check_values("slopes", slopes, 7 * n)?;
    check_p(&axes, &p)?;
    let mut t = [T::ZERO; 3];
    let mut moved = [false; 3];
    let mut cell = [0_usize; 3];
    for k in 0..3 {
        let (v, e) = place(get(&axes, k)?, *get(&p, k)?, outside)?;
        *get_mut(&mut t, k)? = v;
        *get_mut(&mut moved, k)? = e;
        *get_mut(&mut cell, k)? = find_interval(get(&axes, k)?, v);
    }
    let [i, j, k] = cell;
    let (ny, nw) = (y.len(), w.len());
    let xs = [*get(x, i)?, *get(x, i + 1)?];
    let ys = [*get(y, j)?, *get(y, j + 1)?];
    let ws = [*get(w, k)?, *get(w, k + 1)?];
    let at = |ix: usize, iy: usize, iw: usize| ((i + ix) * ny + (j + iy)) * nw + (k + iw);
    // Hermite value and derivative on one cell edge of an axis.
    let hv = |s: [T; 2], a: [T; 2], b: [T; 2], q: T| {
        let [v, d, _] = hermite_local(s, a, b, q);
        [v, d]
    };
    // Per w edge (iw), the folded numbers after the x and y steps.
    let mut fw = [[T::ZERO; 6]; 2];
    for (iw, out) in fw.iter_mut().enumerate() {
        // After the y step: [F, Fy, Fx, Fw, Fwy, Fwx] with Fw meaning the w slope field.
        let mut ex = [[[T::ZERO; 2]; 4]; 2]; // [iy][quantity][value, d/dx]
        for (iy, e) in ex.iter_mut().enumerate() {
            let (a, b) = (at(0, iy, iw), at(1, iy, iw));
            // Value field and its x slope: z/zx, zy/zxy, zw/zxw, zyw/zxyw (block numbers).
            let pairs: [(Option<usize>, usize); 4] =
                [(None, 0), (Some(1), 2), (Some(3), 4), (Some(5), 6)];
            for (q, &(vblk, dblk)) in pairs.iter().enumerate() {
                let (va, vb) = match vblk {
                    None => (*get(z, a)?, *get(z, b)?),
                    Some(m) => (*get(slopes, m * n + a)?, *get(slopes, m * n + b)?),
                };
                let (da, db) = (*get(slopes, dblk * n + a)?, *get(slopes, dblk * n + b)?);
                *get_mut(e, q)? = hv(xs, [va, vb], [da, db], t[0]);
            }
        }
        // ex[iy][0] = f, [1] = fy, [2] = fw, [3] = fyw, each as [value, d/dx].
        let r0 = hv(
            ys,
            [ex[0][0][0], ex[1][0][0]],
            [ex[0][1][0], ex[1][1][0]],
            t[1],
        );
        let r1 = hv(
            ys,
            [ex[0][0][1], ex[1][0][1]],
            [ex[0][1][1], ex[1][1][1]],
            t[1],
        );
        let r2 = hv(
            ys,
            [ex[0][2][0], ex[1][2][0]],
            [ex[0][3][0], ex[1][3][0]],
            t[1],
        );
        let r3 = hv(
            ys,
            [ex[0][2][1], ex[1][2][1]],
            [ex[0][3][1], ex[1][3][1]],
            t[1],
        );
        *out = [r0[0], r0[1], r1[0], r2[0], r2[1], r3[0]];
    }
    let [f0, fy0, fx0, g0, gy0, gx0] = fw[0];
    let [f1, fy1, fx1, g1, gy1, gx1] = fw[1];
    let [v, dw] = hv(ws, [f0, f1], [g0, g1], t[2]);
    let [dx, _] = hv(ws, [fx0, fx1], [gx0, gx1], t[2]);
    let [dy, _] = hv(ws, [fy0, fy1], [gy0, gy1], t[2]);
    let zero = |m: bool, g: T| if m { T::ZERO } else { g };
    let result = [
        v,
        zero(moved[0], dx),
        zero(moved[1], dy),
        zero(moved[2], dw),
    ];
    all_finite("value", &result)?;
    Ok(result)
}
