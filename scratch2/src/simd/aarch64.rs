//! NEON kernels: 2 lanes of `f64` and 4 lanes of `f32`, each lane as the scalar code.
//!
//! NEON is part of every ARM64 processor, so no run-time check is needed. The code uses
//! separate multiply and add intrinsics and never a fused one, so every result has the scalar
//! bits. A lane that the scalar code would send to the normalized form is flagged, and the
//! caller computes that lane with the scalar code. Only the call of the kernel is `unsafe`.

use super::{Done, Lanes};
use core::arch::aarch64::{
    float32x4_t, float64x2_t, vabsq_f32, vabsq_f64, vaddq_f32, vaddq_f64, vandq_u32, vandq_u64,
    vceqq_f32, vceqq_f64, vcleq_f32, vcleq_f64, vcltq_f32, vcltq_f64, vcombine_f32, vcvt_f32_f64,
    vcvt_f64_f32, vcvt_high_f64_f32, vdivq_f32, vdivq_f64, vdupq_n_f32, vdupq_n_f64, vdupq_n_u64,
    veorq_u64, vget_low_f32, vgetq_lane_f64, vgetq_lane_u32, vgetq_lane_u64, vmulq_f32, vmulq_f64,
    vmvnq_u32, vorrq_u32, vorrq_u64, vsetq_lane_f64, vsubq_f32, vsubq_f64,
};

#[target_feature(enable = "neon")]
fn pair(a: &[f64; 8], k: usize) -> float64x2_t {
    let lo = vdupq_n_f64(a.get(k).copied().unwrap_or(0.0));
    vsetq_lane_f64::<1>(a.get(k + 1).copied().unwrap_or(0.0), lo)
}

#[target_feature(enable = "neon")]
fn ld_pd(a: &[f64; 8]) -> float64x2_t {
    pair(a, 0)
}

#[target_feature(enable = "neon")]
fn ld_ps(a: &[f64; 8]) -> float32x4_t {
    // The lanes hold widened `f32` values, so the narrowing is exact.
    vcombine_f32(vcvt_f32_f64(pair(a, 0)), vcvt_f32_f64(pair(a, 2)))
}

#[target_feature(enable = "neon")]
fn st_pd(v: float64x2_t) -> [f64; 8] {
    let mut r = [0.0; 8];
    r[0] = vgetq_lane_f64::<0>(v);
    r[1] = vgetq_lane_f64::<1>(v);
    r
}

#[target_feature(enable = "neon")]
fn st_ps(v: float32x4_t) -> [f64; 8] {
    let (lo, hi) = (vcvt_f64_f32(vget_low_f32(v)), vcvt_high_f64_f32(v));
    let mut r = [0.0; 8];
    r[0] = vgetq_lane_f64::<0>(lo);
    r[1] = vgetq_lane_f64::<1>(lo);
    r[2] = vgetq_lane_f64::<0>(hi);
    r[3] = vgetq_lane_f64::<1>(hi);
    r
}

#[target_feature(enable = "neon")]
fn mvn_u64(m: core::arch::aarch64::uint64x2_t) -> core::arch::aarch64::uint64x2_t {
    veorq_u64(m, vdupq_n_u64(u64::MAX))
}

macro_rules! kernel {
    ($name:ident, $t:ty, $v:ty, $ld:ident, $st:ident, $bits:expr, $dup:ident, $add:ident,
     $sub:ident, $mul:ident, $div:ident, $lt:ident, $le:ident, $eq:ident, $abs:ident,
     $mvn:ident, $and:ident, $or:ident) => {
        #[target_feature(enable = "neon")]
        fn $name(cubic: bool, l: &Lanes) -> Done {
            let (x0, x1, y0, y1) = ($ld(&l.x0), $ld(&l.x1), $ld(&l.y0), $ld(&l.y1));
            let (d0, d1, t) = ($ld(&l.d0), $ld(&l.d1), $ld(&l.t));
            let h = $sub(x1, x0);
            let u = $sub(t, x0);
            let dy = $sub(y1, y0);
            if !cubic {
                return ($st($add(y0, $mul($div(u, h), dy))), 0);
            }
            let (zero, two, three) = ($dup(0.0), $dup(2.0), $dup(3.0));
            let (tiny, max) = ($dup(<$t>::MIN_POSITIVE), $dup(<$t>::MAX));
            let nonzero = |a: $v| $mvn($eq(a, zero));
            let not_finite = |v: $v| $mvn($le($abs(v), max));
            let delta = $div(dy, h);
            let n2 = $sub($sub($mul(three, delta), $mul(two, d0)), d1);
            let n3 = $sub($add(d0, d1), $mul(two, delta));
            let square = $mul(h, h);
            let (c2, c3) = ($div(n2, h), $div(n3, square));
            let tiny_nonzero = |v: $v, n: $v| $and($lt($abs(v), tiny), nonzero(n));
            let mut bad = $or(not_finite(square), $lt(square, tiny));
            bad = $or(bad, $and(nonzero(dy), $lt($abs(delta), tiny)));
            bad = $or(bad, $or(not_finite(c2), not_finite(c3)));
            bad = $or(bad, $or(tiny_nonzero(c2, n2), tiny_nonzero(c3, n3)));
            let value = $add(y0, $mul(u, $add(d0, $mul(u, $add(c2, $mul(u, c3))))));
            ($st(value), $bits(bad))
        }
    };
}

#[target_feature(enable = "neon")]
fn bits_pd(m: core::arch::aarch64::uint64x2_t) -> u8 {
    u8::from(vgetq_lane_u64::<0>(m) != 0) | (u8::from(vgetq_lane_u64::<1>(m) != 0) << 1)
}

#[target_feature(enable = "neon")]
fn bits_ps(m: core::arch::aarch64::uint32x4_t) -> u8 {
    u8::from(vgetq_lane_u32::<0>(m) != 0)
        | (u8::from(vgetq_lane_u32::<1>(m) != 0) << 1)
        | (u8::from(vgetq_lane_u32::<2>(m) != 0) << 2)
        | (u8::from(vgetq_lane_u32::<3>(m) != 0) << 3)
}

kernel!(
    kernel_f64,
    f64,
    float64x2_t,
    ld_pd,
    st_pd,
    bits_pd,
    vdupq_n_f64,
    vaddq_f64,
    vsubq_f64,
    vmulq_f64,
    vdivq_f64,
    vcltq_f64,
    vcleq_f64,
    vceqq_f64,
    vabsq_f64,
    mvn_u64,
    vandq_u64,
    vorrq_u64
);
kernel!(
    kernel_f32,
    f32,
    float32x4_t,
    ld_ps,
    st_ps,
    bits_ps,
    vdupq_n_f32,
    vaddq_f32,
    vsubq_f32,
    vmulq_f32,
    vdivq_f32,
    vcltq_f32,
    vcleq_f32,
    vceqq_f32,
    vabsq_f32,
    vmvnq_u32,
    vandq_u32,
    vorrq_u32
);

/// Runs the kernel for the number type on the first 2 (`f64`) or 4 (`f32`) lanes.
pub(super) fn run(cubic: bool, single: bool, l: &Lanes) -> Done {
    if single {
        // SAFETY: NEON is part of every ARM64 processor, so the target feature is present.
        unsafe { kernel_f32(cubic, l) }
    } else {
        // SAFETY: as above, the processor has NEON.
        unsafe { kernel_f64(cubic, l) }
    }
}
