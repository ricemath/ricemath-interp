//! Kernel choice for the batch functions: the scalar kernel, AVX2 or NEON with the feature `simd`.
//!
//! The scalar function is the definition. A vector kernel does the same operations in the
//! same order on each lane, with no fused multiply-add, so every result has the scalar bits.

use crate::Error;
use crate::grid::get_mut;
use core::sync::atomic::{AtomicBool, Ordering};

#[cfg(all(feature = "simd", any(target_arch = "x86_64", target_arch = "aarch64")))]
#[cfg_attr(target_arch = "x86_64", path = "x86_64.rs")]
#[cfg_attr(target_arch = "aarch64", path = "aarch64.rs")]
#[expect(
    unsafe_code,
    reason = "vector kernels need a call to a target-feature function"
)]
mod native;

static FORCE_SCALAR: AtomicBool = AtomicBool::new(false);

/// Test hook: `true` forces the scalar kernel, `false` restores the run-time choice.
///
/// # Usage
///
/// Call it in a test to compare the vector kernel with the scalar kernel. Results have the
/// same bits for both. A common mistake is to leave it on after the test.
///
/// # Examples
///
/// ```
/// ricemath_interp::simd::force_scalar(true);
/// assert_eq!(ricemath_interp::simd::batch_kernel(), "scalar");
/// ricemath_interp::simd::force_scalar(false);
/// ```
///
/// # How it fits
///
/// It changes the kernel that [`cubic_values_sorted`](crate::cubic_values_sorted) and
/// [`linear_values_sorted`](crate::linear_values_sorted) use. Read the kernel in use with
/// [`batch_kernel`].
///
/// # See also
///
/// - [`batch_kernel`]: the name of the kernel in use.
///
/// # References
///
/// - Method: `docs/methods/simd.md#force_scalar`.
pub fn force_scalar(on: bool) {
    FORCE_SCALAR.store(on, Ordering::Relaxed);
}

/// The name of the kernel that the batch functions use now: `"avx2"`, `"neon"` or `"scalar"`.
///
/// # Usage
///
/// Use it to see which kernel runs. It says `"avx2"` only with the feature `simd`, the
/// feature `std`, an x86-64 processor with AVX2, and no forced scalar kernel.
///
/// # Examples
///
/// ```
/// let name = ricemath_interp::simd::batch_kernel();
/// assert!(name == "avx2" || name == "neon" || name == "scalar");
/// ```
///
/// # How it fits
///
/// It names the kernel that [`cubic_values_sorted`](crate::cubic_values_sorted) and
/// [`linear_values_sorted`](crate::linear_values_sorted) use. Force the scalar kernel with
/// [`force_scalar`].
///
/// # See also
///
/// - [`force_scalar`]: the test hook.
///
/// # References
///
/// - Method: `docs/methods/simd.md#batch_kernel`.
#[must_use]
pub fn batch_kernel() -> &'static str {
    if avx2() {
        "avx2"
    } else if neon() {
        "neon"
    } else {
        "scalar"
    }
}

#[cfg(all(feature = "simd", feature = "std", target_arch = "x86_64"))]
fn avx2() -> bool {
    !FORCE_SCALAR.load(Ordering::Relaxed) && std::is_x86_feature_detected!("avx2")
}

#[cfg(not(all(feature = "simd", feature = "std", target_arch = "x86_64")))]
fn avx2() -> bool {
    false
}

#[cfg(all(feature = "simd", target_arch = "aarch64"))]
fn neon() -> bool {
    !FORCE_SCALAR.load(Ordering::Relaxed)
}

#[cfg(not(all(feature = "simd", target_arch = "aarch64")))]
fn neon() -> bool {
    false
}

/// Eight lanes of coefficients, widened to `f64` (exact for `f32`).
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Lanes {
    pub x0: [f64; 8],
    pub x1: [f64; 8],
    pub y0: [f64; 8],
    pub y1: [f64; 8],
    pub d0: [f64; 8],
    pub d1: [f64; 8],
    pub t: [f64; 8],
}

impl Lanes {
    /// Sets lane `k` to `[x0, x1, y0, y1, d0, d1, t]`.
    pub(crate) fn set(&mut self, k: usize, v: [f64; 7]) -> Result<(), Error> {
        *get_mut(&mut self.x0, k)? = v[0];
        *get_mut(&mut self.x1, k)? = v[1];
        *get_mut(&mut self.y0, k)? = v[2];
        *get_mut(&mut self.y1, k)? = v[3];
        *get_mut(&mut self.d0, k)? = v[4];
        *get_mut(&mut self.d1, k)? = v[5];
        *get_mut(&mut self.t, k)? = v[6];
        Ok(())
    }
}

/// Lane results and a bit mask of the lanes that the scalar code must redo.
pub(crate) type Done = ([f64; 8], u8);

/// Number of lanes of one vector for the number type (4 of `f64`, 8 of `f32`), 0 for scalar.
pub(crate) fn width(single: bool) -> usize {
    // On x86-64 no AVX2 kernel beat the scalar kernel at 1000 elements (docs/benchmarks.md),
    // so the batch functions use the scalar kernel there. NEON is unchanged.
    if neon() {
        return if single { 4 } else { 2 };
    }
    if AVX2_KERNELS_WIN {
        width_avx2(single)
    } else {
        0
    }
}

/// `true` when an AVX2 kernel is faster than the scalar kernel at 1000 elements.
/// The median of five runs on the benchmark machine says no for all four kernels.
const AVX2_KERNELS_WIN: bool = false;

fn width_avx2(single: bool) -> usize {
    if !avx2() {
        0
    } else if single {
        8
    } else {
        4
    }
}

/// Runs the vector kernel on `width(single)` lanes; `None` when the scalar kernel is chosen.
pub(crate) fn run(cubic: bool, single: bool, l: &Lanes) -> Option<Done> {
    #[cfg(all(feature = "simd", target_arch = "aarch64"))]
    if neon() {
        return Some(native::run(cubic, single, l));
    }
    if !AVX2_KERNELS_WIN || !avx2() {
        return None;
    }
    #[cfg(all(feature = "simd", target_arch = "x86_64"))]
    {
        Some(native::run(cubic, single, l))
    }
    #[cfg(not(all(feature = "simd", target_arch = "x86_64")))]
    {
        let _ = (cubic, single, l);
        None
    }
}
