//! AVX2 kernels: 4 lanes of `f64` and 8 lanes of `f32`, each lane as the scalar code.
//!
//! The intrinsics are plain `+ - * /` and comparisons. The feature `fma` is not enabled, so
//! no multiply and add is fused. A lane that the scalar code would send to the normalized
//! form is flagged, and the caller computes that lane with the scalar code.

use super::{Done, Lanes};
use core::arch::x86_64::{
    __m256, __m256d, _CMP_LT_OQ, _CMP_NEQ_UQ, _CMP_NLE_UQ, _mm256_add_pd, _mm256_add_ps,
    _mm256_and_pd, _mm256_and_ps, _mm256_andnot_pd, _mm256_andnot_ps, _mm256_castps256_ps128,
    _mm256_cmp_pd, _mm256_cmp_ps, _mm256_cvtpd_ps, _mm256_cvtps_pd, _mm256_div_pd, _mm256_div_ps,
    _mm256_extractf128_ps, _mm256_movemask_pd, _mm256_movemask_ps, _mm256_mul_pd, _mm256_mul_ps,
    _mm256_or_pd, _mm256_or_ps, _mm256_set_m128, _mm256_set_pd, _mm256_set1_pd, _mm256_set1_ps,
    _mm256_storeu_pd, _mm256_sub_pd, _mm256_sub_ps,
};

macro_rules! kernel {
    ($name:ident, $t:ty, $v:ty, $ld:ident, $st:ident, $mm:ident, $set1:ident, $add:ident,
     $sub:ident, $mul:ident, $div:ident, $cmp:ident, $andn:ident, $and:ident, $or:ident) => {
        #[target_feature(enable = "avx2")]
        fn $name(cubic: bool, l: &Lanes) -> Done {
            let (x0, x1, y0, y1) = ($ld(&l.x0), $ld(&l.x1), $ld(&l.y0), $ld(&l.y1));
            let (d0, d1, t) = ($ld(&l.d0), $ld(&l.d1), $ld(&l.t));
            let h = $sub(x1, x0);
            let u = $sub(t, x0);
            let dy = $sub(y1, y0);
            if !cubic {
                return ($st($add(y0, $mul($div(u, h), dy))), 0);
            }
            let c = |a: $t| -> $v { $set1(a) };
            let (zero, two, three) = (c(0.0), c(2.0), c(3.0));
            let (tiny, max) = (c(<$t>::MIN_POSITIVE), c(<$t>::MAX));
            let abs = |v: $v| -> $v { $andn(c(-0.0), v) };
            let lt = |a: $v, b: $v| -> $v { $cmp::<_CMP_LT_OQ>(a, b) };
            let nonzero = |a: $v| -> $v { $cmp::<_CMP_NEQ_UQ>(a, zero) };
            let not_finite = |v: $v| -> $v { $cmp::<_CMP_NLE_UQ>(abs(v), max) };
            let delta = $div(dy, h);
            let n2 = $sub($sub($mul(three, delta), $mul(two, d0)), d1);
            let n3 = $sub($add(d0, d1), $mul(two, delta));
            let square = $mul(h, h);
            let (c2, c3) = ($div(n2, h), $div(n3, square));
            let tiny_nonzero = |v: $v, n: $v| -> $v { $and(lt(abs(v), tiny), nonzero(n)) };
            let mut bad = $or(not_finite(square), lt(square, tiny));
            bad = $or(bad, $and(nonzero(dy), lt(abs(delta), tiny)));
            bad = $or(bad, $or(not_finite(c2), not_finite(c3)));
            bad = $or(bad, $or(tiny_nonzero(c2, n2), tiny_nonzero(c3, n3)));
            let value = $add(y0, $mul(u, $add(d0, $mul(u, $add(c2, $mul(u, c3))))));
            ($st(value), u8::try_from($mm(bad) & 0xff).unwrap_or(0xff))
        }
    };
}

#[target_feature(enable = "avx2")]
fn ld_pd(a: &[f64; 8]) -> __m256d {
    _mm256_set_pd(a[3], a[2], a[1], a[0])
}

#[target_feature(enable = "avx2")]
fn ld_ps(a: &[f64; 8]) -> __m256 {
    // The lanes hold widened `f32` values, so the narrowing is exact.
    let lo = _mm256_cvtpd_ps(_mm256_set_pd(a[3], a[2], a[1], a[0]));
    let hi = _mm256_cvtpd_ps(_mm256_set_pd(a[7], a[6], a[5], a[4]));
    _mm256_set_m128(hi, lo)
}

#[target_feature(enable = "avx2")]
fn store_pd(v: __m256d) -> [f64; 4] {
    let mut dst = [0.0; 4];
    // SAFETY: `dst` is a valid, writable array of 4 `f64`; the store is unaligned.
    unsafe { _mm256_storeu_pd(dst.as_mut_ptr(), v) }
    dst
}

#[target_feature(enable = "avx2")]
fn st_pd(v: __m256d) -> [f64; 8] {
    let [a, b, c, d] = store_pd(v);
    [a, b, c, d, 0.0, 0.0, 0.0, 0.0]
}

#[target_feature(enable = "avx2")]
fn st_ps(v: __m256) -> [f64; 8] {
    let [a, b, c, d] = store_pd(_mm256_cvtps_pd(_mm256_castps256_ps128(v)));
    let [e, f, g, h] = store_pd(_mm256_cvtps_pd(_mm256_extractf128_ps::<1>(v)));
    [a, b, c, d, e, f, g, h]
}

kernel!(
    kernel_f64,
    f64,
    __m256d,
    ld_pd,
    st_pd,
    _mm256_movemask_pd,
    _mm256_set1_pd,
    _mm256_add_pd,
    _mm256_sub_pd,
    _mm256_mul_pd,
    _mm256_div_pd,
    _mm256_cmp_pd,
    _mm256_andnot_pd,
    _mm256_and_pd,
    _mm256_or_pd
);
kernel!(
    kernel_f32,
    f32,
    __m256,
    ld_ps,
    st_ps,
    _mm256_movemask_ps,
    _mm256_set1_ps,
    _mm256_add_ps,
    _mm256_sub_ps,
    _mm256_mul_ps,
    _mm256_div_ps,
    _mm256_cmp_ps,
    _mm256_andnot_ps,
    _mm256_and_ps,
    _mm256_or_ps
);

/// Runs the kernel for the number type. The caller has checked that the processor has AVX2.
pub(super) fn run(cubic: bool, single: bool, l: &Lanes) -> Done {
    if single {
        // SAFETY: `super::run` calls this function only after `is_x86_feature_detected!("avx2")`
        // returned true, so the target feature of the kernel is present.
        unsafe { kernel_f32(cubic, l) }
    } else {
        // SAFETY: as above, the processor has AVX2.
        unsafe { kernel_f64(cubic, l) }
    }
}
