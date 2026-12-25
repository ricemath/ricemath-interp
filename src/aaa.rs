//! Rational approximation of real data with the AAA method (adaptive Antoulas-Anderson).
//!
//! **Model.** The approximant is the barycentric form
//! `r(x) = (sum_j w_j f_j / (x - z_j)) / (sum_j w_j / (x - z_j))` with `m` support points
//! `z_j` taken from the samples, their values `f_j` and weights `w_j`. At a support point `r`
//! has the stored value `f_j`. `r` is a rational function of type `(m - 1, m - 1)`.
//!
//! **Fit.** [`aaa_fit`] starts with `r` equal to the mean of the data. Each step adds the
//! sample with the largest `|f_i - r(z_i)|` to the support points, forms the matrix
//! `A_ij = (f_i - f_j) / (z_i - z_j)` for the other samples `i` and the support points `j`,
//! and takes for `w` the right singular vector of the smallest singular value of `A`
//! (`|w| = 1`). It stops when the largest error at the other samples is at or below
//! `tolerance * max|f|`, or when `max_degree` support points exist (`max_degree` is at most
//! 60), or when only one sample is left over. The singular vector comes from a Householder
//! factorisation `A = Q R` and one-sided Jacobi rotations on the square triangular factor `R`
//! (the columns of `R V` become orthogonal; the column of smallest norm gives the vector).
//!
//! **Memory.** The crate allocates nothing. `out` holds `3 * max_degree` numbers (the result is
//! the first `3 * m`); `work` holds [`aaa_work_len`] numbers. The fit costs about `O(M m^3)`
//! operations for `M` samples and `m` support points at the end.
//!
//! **Result layout.** `out[..m]` are the support points, `out[m..2 m]` their values and
//! `out[2 m..3 m]` the weights. Pass `&out[..3 * m]` to [`aaa_eval`].
//!
//! **Noise.** A tolerance below the noise level of the data gives poles that mean nothing:
//! the fit then follows the noise with pairs of a pole and a nearly equal zero (false pole
//! pairs, Froissart doublets). This first version does not remove them. Use a tolerance
//! at or above the noise.
//!
//! **Left out.** `aaa_poles` (the finite eigenvalues of the pencil of the paper) is not written:
//! the crate has no eigenvalue code. Versions with uncertainties (`_u`, `_propagate`) are not
//! added: the crate has none for any function, and the weights come from a singular vector,
//! which has no useful first-order rule in the data. `_f32` versions are not needed:
//! every function is generic over `f32` and `f64`.
//!
//! The samples `z` are real and all different; the values `f` are real. Units are those of
//! the data; `z` and `f` may have different units.
#![expect(
    clippy::indexing_slicing,
    reason = "every index is below a length that aaa_fit and aaa_eval check at entry (n, max_degree, out, work)"
)]

use crate::error::Error;
use crate::float::Float;

/// The largest number of support points.
const MAX_DEGREE: usize = 60;
/// The largest number of Jacobi sweeps.
const MAX_SWEEPS: usize = 40;

/// The length of the `work` slice that [`aaa_fit`] needs for `n` samples and at most
/// `max_degree` support points: `n + n * D + 2 * D * D + D` with `D = max_degree`
/// (saturating).
///
/// # Usage
/// Allocate `work` with this length before [`aaa_fit`].
///
/// ```
/// use ricemath_interp::aaa::aaa_work_len;
/// assert_eq!(aaa_work_len(10, 3), 10 + 30 + 18 + 3);
/// ```
///
/// # Citation
/// - source: `Nakatsukasa, Sete, Trefethen, The AAA algorithm for rational approximation, https://arxiv.org/abs/1612.00337`
/// - locator: `missing`
/// - read: `via`
/// - via: `INTERP-AAA-RATIONAL-APPROXIMATION-RS task text (the equations given there)`
///
/// # Examples
///
/// The example under Usage is run as a test.
///
/// # See also
///
/// - [`aaa_fit`]: the fit that uses `work`.
#[must_use]
pub fn aaa_work_len(n: usize, max_degree: usize) -> usize {
    n.saturating_add(n.saturating_mul(max_degree))
        .saturating_add(max_degree.saturating_mul(max_degree).saturating_mul(2))
        .saturating_add(max_degree)
}

fn invalid(name: &'static str, reason: &'static str) -> Error {
    Error::InvalidInput { name, reason }
}

fn dot<T: Float>(a: &[T], b: &[T]) -> T {
    let mut s = T::ZERO;
    for (x, y) in a.iter().zip(b) {
        s = x.mul_add(*y, s);
    }
    s
}

/// Householder factorisation of the `n x m` column-major matrix `a` (leading dimension `ld`)
/// into the `m x m` upper triangular `u` (column-major; rows beyond `n` are zero).
fn triangular<T: Float>(a: &mut [T], ld: usize, n: usize, m: usize, u: &mut [T]) {
    for k in 0..n.min(m) {
        let col = k * ld;
        let norm = dot(&a[col + k..col + n], &a[col + k..col + n]).sqrt();
        if norm == T::ZERO {
            continue;
        }
        let alpha = if a[col + k] > T::ZERO { -norm } else { norm };
        a[col + k] -= alpha;
        let vv = dot(&a[col + k..col + n], &a[col + k..col + n]);
        if vv == T::ZERO {
            a[col + k] = alpha;
            continue;
        }
        for c in (k + 1)..m {
            let cc = c * ld;
            let s = T::TWO * dot(&a[col + k..col + n], &a[cc + k..cc + n]) / vv;
            for i in k..n {
                let vi = a[col + i];
                a[cc + i] -= s * vi;
            }
        }
        a[col + k] = alpha;
        for i in (k + 1)..n {
            a[col + i] = T::ZERO;
        }
    }
    for j in 0..m {
        for i in 0..m {
            u[i + j * m] = if i <= j && i < n {
                a[i + j * ld]
            } else {
                T::ZERO
            };
        }
    }
}

/// One-sided Jacobi rotations on the columns of the `m x m` matrix `u`, with `v` starting at
/// the identity. Returns the index of the column of smallest norm; its column in `v` is the
/// right singular vector of the smallest singular value.
fn smallest_vector<T: Float>(u: &mut [T], v: &mut [T], m: usize) -> usize {
    for (i, slot) in v.iter_mut().enumerate().take(m * m) {
        *slot = if i % (m + 1) == 0 { T::ONE } else { T::ZERO };
    }
    let eps = T::EPSILON;
    for _ in 0..MAX_SWEEPS {
        let mut rotated = false;
        for p in 0..m {
            for q in (p + 1)..m {
                let (cp, cq) = (p * m, q * m);
                let alpha = dot(&u[cp..cp + m], &u[cp..cp + m]);
                let beta = dot(&u[cq..cq + m], &u[cq..cq + m]);
                let gamma = dot(&u[cp..cp + m], &u[cq..cq + m]);
                if gamma == T::ZERO || gamma.abs() <= eps * alpha.sqrt() * beta.sqrt() {
                    continue;
                }
                rotated = true;
                let zeta = (beta - alpha) / (T::TWO * gamma);
                let t0 = T::ONE / (zeta.abs() + (T::ONE + zeta * zeta).sqrt());
                let t = if zeta < T::ZERO { -t0 } else { t0 };
                let c = T::ONE / (T::ONE + t * t).sqrt();
                let s = c * t;
                for i in 0..m {
                    let (a, b) = (u[cp + i], u[cq + i]);
                    u[cp + i] = c * a - s * b;
                    u[cq + i] = s * a + c * b;
                    let (a, b) = (v[cp + i], v[cq + i]);
                    v[cp + i] = c * a - s * b;
                    v[cq + i] = s * a + c * b;
                }
            }
        }
        if !rotated {
            break;
        }
    }
    let mut best = 0;
    let mut best_norm = T::MAX;
    for j in 0..m {
        let nj = dot(&u[j * m..j * m + m], &u[j * m..j * m + m]);
        if nj < best_norm {
            best_norm = nj;
            best = j;
        }
    }
    best
}

/// Fits a rational approximation to the samples `(z_i, f_i)` and returns the number `m` of
/// support points.
///
/// - `z`: the sample points, finite and all different, at least 2.
/// - `f`: the values, finite, same length as `z`.
/// - `tolerance`: finite, 0 or more. The fit stops when the largest error at the samples is at
///   or below `tolerance * max|f|`.
/// - `max_degree`: 1 to 60: the largest number of support points. A value of `n` or more is
///   cut to `n - 1`.
/// - `out`: at least `3 * max_degree` numbers; the result is the first `3 * m` (support points,
///   values, weights).
/// - `work`: at least [`aaa_work_len`]`(z.len(), max_degree)` numbers.
///
/// # Usage
/// Call once, then pass `&out[..3 * m]` to [`aaa_eval`].
///
/// ```
/// use ricemath_interp::aaa::{aaa_eval, aaa_fit, aaa_work_len};
/// // f(x) = 1 / (x + 2) at 20 points of [-1, 1].
/// let z: Vec<f64> = (0..20).map(|i| -1.0 + i as f64 / 9.5).collect();
/// let f: Vec<f64> = z.iter().map(|x| 1.0 / (x + 2.0)).collect();
/// let mut out = [0.0; 12];
/// let mut work = vec![0.0; aaa_work_len(20, 4)];
/// let m = aaa_fit(&z, &f, 1e-13, 4, &mut out, &mut work)?;
/// let v = aaa_eval(&out[..3 * m], 0.25)?;
/// assert!((v - 1.0 / 2.25).abs() < 1e-12);
/// # Ok::<(), ricemath_interp::Error>(())
/// ```
///
/// # Errors
/// [`Error::LengthMismatch`] (`f` or `z` length), [`Error::TooFewPoints`] (fewer than 2
/// samples), [`Error::NotFinite`], [`Error::InvalidInput`] (equal sample points, `tolerance`
/// negative or not finite, `max_degree` 0 or above 60), [`Error::BufferTooShort`] (`out` or
/// `work`), [`Error::OutOfRange`] (a fitted value is not finite: a pole at a sample).
///
/// # Citation
/// - source: `Nakatsukasa, Sete, Trefethen, The AAA algorithm for rational approximation, https://arxiv.org/abs/1612.00337`
/// - locator: `missing`
/// - read: `via`
/// - via: `INTERP-AAA-RATIONAL-APPROXIMATION-RS task text (the equations given there)`
///
/// # Examples
///
/// The example under Usage is run as a test.
///
/// # See also
///
/// - [`aaa_eval`]: the value of the fit.
/// - [`aaa_work_len`]: the length of `work`.
#[expect(
    clippy::too_many_lines,
    reason = "one loop of the method; the steps share many slices"
)]
pub fn aaa_fit<T: Float>(
    z: &[T],
    f: &[T],
    tolerance: T,
    max_degree: usize,
    out: &mut [T],
    work: &mut [T],
) -> Result<usize, Error> {
    let n = z.len();
    if f.len() != n {
        return Err(Error::LengthMismatch {
            name: "f",
            expected: n,
            got: f.len(),
        });
    }
    if n < 2 {
        return Err(Error::TooFewPoints {
            name: "z",
            count: n,
            needed: 2,
        });
    }
    if let Some(index) = z.iter().position(|v| !v.is_finite()) {
        return Err(Error::NotFinite { name: "z", index });
    }
    if let Some(index) = f.iter().position(|v| !v.is_finite()) {
        return Err(Error::NotFinite { name: "f", index });
    }
    if !tolerance.is_finite() || tolerance < T::ZERO {
        return Err(invalid("tolerance", "must be finite and 0 or more"));
    }
    if max_degree == 0 || max_degree > MAX_DEGREE {
        return Err(invalid("max_degree", "must be 1 to 60"));
    }
    if out.len() < 3 * max_degree {
        return Err(Error::BufferTooShort {
            name: "out",
            needed: 3 * max_degree,
            got: out.len(),
        });
    }
    let need = aaa_work_len(n, max_degree);
    if work.len() < need {
        return Err(Error::BufferTooShort {
            name: "work",
            needed: need,
            got: work.len(),
        });
    }
    for i in 1..n {
        if z[..i].contains(&z[i]) {
            return Err(invalid("z", "sample points must be all different"));
        }
    }

    let dmax = max_degree.min(n - 1);
    let (r, rest) = work.split_at_mut(n);
    let (a, rest) = rest.split_at_mut(n * max_degree);
    let (u, rest) = rest.split_at_mut(max_degree * max_degree);
    let (v, rest) = rest.split_at_mut(max_degree * max_degree);
    let w = &mut rest[..max_degree];

    let mut fmax = T::ZERO;
    let mut mean = T::ZERO;
    for &x in f {
        fmax = if x.abs() > fmax { x.abs() } else { fmax };
        mean += x;
    }
    mean = mean / T::from_f64(f64::from(u32::try_from(n).unwrap_or(u32::MAX)));
    r.fill(mean);
    let threshold = tolerance * fmax;

    let mut idx = [0usize; MAX_DEGREE];
    let mut m = 0usize;
    loop {
        // Add the sample with the largest error.
        let mut pick = 0;
        let mut worst = -T::ONE;
        for i in 0..n {
            let e = (f[i] - r[i]).abs();
            if e > worst {
                worst = e;
                pick = i;
            }
        }
        idx[m] = pick;
        m += 1;
        // The matrix A of the other samples.
        let mut rows = 0;
        for i in 0..n {
            if idx[..m].contains(&i) {
                continue;
            }
            for (j, &sj) in idx[..m].iter().enumerate() {
                a[rows + j * n] = (f[i] - f[sj]) / (z[i] - z[sj]);
            }
            rows += 1;
        }
        triangular(a, n, rows, m, u);
        let best = smallest_vector(u, v, m);
        w[..m].copy_from_slice(&v[best * m..best * m + m]);
        // The error at the other samples.
        let mut err = T::ZERO;
        for i in 0..n {
            if idx[..m].contains(&i) {
                r[i] = f[i];
                continue;
            }
            let (mut num, mut den) = (T::ZERO, T::ZERO);
            for (j, &sj) in idx[..m].iter().enumerate() {
                let c = w[j] / (z[i] - z[sj]);
                num += c * f[sj];
                den += c;
            }
            let value = num / den;
            if !value.is_finite() {
                return Err(Error::OutOfRange { name: "value" });
            }
            r[i] = value;
            let e = (f[i] - value).abs();
            err = if e > err { e } else { err };
        }
        if err <= threshold || m >= dmax {
            break;
        }
    }
    for (j, &sj) in idx[..m].iter().enumerate() {
        out[j] = z[sj];
        out[m + j] = f[sj];
        out[2 * m + j] = w[j];
    }
    Ok(m)
}

/// Evaluates the barycentric form at `x`. `out` is the result of [`aaa_fit`] cut to `3 * m`
/// numbers: the support points, the values, the weights. At a support point the stored value
/// is returned.
///
/// # Usage
/// Cut `out` of [`aaa_fit`] to `3 * m` numbers.
///
/// ```
/// use ricemath_interp::aaa::aaa_eval;
/// // One support point (z = 1, f = 5, w = 1): the constant 5.
/// assert_eq!(aaa_eval(&[1.0_f64, 5.0, 1.0], 3.0)?, 5.0);
/// # Ok::<(), ricemath_interp::Error>(())
/// ```
///
/// # Errors
/// [`Error::InvalidInput`] when `out` is empty or its length is not a multiple of 3, or `x` is
/// not finite; [`Error::OutOfRange`] when the value is not finite (`x` is at a pole).
///
/// # Citation
/// - source: `Nakatsukasa, Sete, Trefethen, The AAA algorithm for rational approximation, https://arxiv.org/abs/1612.00337`
/// - locator: `missing`
/// - read: `via`
/// - via: `INTERP-AAA-RATIONAL-APPROXIMATION-RS task text (the equations given there)`
///
/// # Examples
///
/// The example under Usage is run as a test.
///
/// # See also
///
/// - [`aaa_fit`]: makes `out`.
pub fn aaa_eval<T: Float>(out: &[T], x: T) -> Result<T, Error> {
    if out.is_empty() || out.len() % 3 != 0 {
        return Err(invalid("out", "length must be 3 * m with m at least 1"));
    }
    if !x.is_finite() {
        return Err(Error::NotFinite {
            name: "x",
            index: 0,
        });
    }
    let m = out.len() / 3;
    let (zs, rest) = out.split_at(m);
    let (fs, ws) = rest.split_at(m);
    let (mut num, mut den) = (T::ZERO, T::ZERO);
    for j in 0..m {
        if x == zs[j] {
            return Ok(fs[j]);
        }
        let c = ws[j] / (x - zs[j]);
        num += c * fs[j];
        den += c;
    }
    let value = num / den;
    if value.is_finite() {
        Ok(value)
    } else {
        Err(Error::OutOfRange { name: "value" })
    }
}
