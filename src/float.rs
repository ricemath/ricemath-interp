//! The float trait of the crate: the operations that the interpolation methods need, for
//! `f32` and `f64`.
//!
//! Design point I1 (`PLAN.md`): the trait is sealed, so only `f32` and `f64` implement it.
//! The interpolation methods use only `+`, `-`, `*`, `/`, `abs` and comparisons, which are
//! exact IEEE 754 operations. The two functions that are not (`sqrt`, `mul_add`) go through the
//! crate `libm`, so a function gives the same bits on every platform.

use core::fmt::{Debug, Display};
use core::ops::{Add, AddAssign, Div, Mul, Neg, Sub, SubAssign};

mod private {
    pub trait Sealed {}
    impl Sealed for f32 {}
    impl Sealed for f64 {}
}

/// A binary floating-point type that the functions accept: `f32` or `f64`.
///
/// The trait is sealed: other crates cannot implement it.
///
/// # Citation
/// - source: `no formula: the shared API of the crate (no spec in spec/)`
/// - locator: `missing`
/// - read: `none`
pub trait Float:
    Copy
    + Debug
    + Display
    + PartialOrd
    + Add<Output = Self>
    + Sub<Output = Self>
    + Mul<Output = Self>
    + Div<Output = Self>
    + Neg<Output = Self>
    + AddAssign
    + SubAssign
    + private::Sealed
{
    /// 0.
    const ZERO: Self;
    /// 1.
    const ONE: Self;
    /// 2.
    const TWO: Self;
    /// 3.
    const THREE: Self;
    /// 0.5.
    const HALF: Self;
    /// The machine epsilon (the distance from 1 to the next larger value).
    const EPSILON: Self;
    /// The smallest positive normal value.
    const MIN_POSITIVE: Self;
    /// The largest finite value.
    const MAX: Self;
    /// The number of significand bits, the hidden bit included (24 or 53).
    const MANTISSA_DIGITS: u32;

    /// The value nearest to `v`.
    fn from_f64(v: f64) -> Self;
    /// The value nearest to `v`.
    fn from_u32(v: u32) -> Self;
    /// The value as `f64` (exact).
    fn to_f64(self) -> f64;
    /// The absolute value.
    #[must_use]
    fn abs(self) -> Self;
    /// The square root (libm).
    #[must_use]
    fn sqrt(self) -> Self;
    /// `self * a + b` with one rounding (libm).
    #[must_use]
    fn mul_add(self, a: Self, b: Self) -> Self;
    /// The exponential function (libm).
    #[must_use]
    fn exp(self) -> Self;
    /// The natural logarithm (libm).
    #[must_use]
    fn ln(self) -> Self;
    /// True for NaN.
    fn is_nan(self) -> bool;
    /// True when the value is neither infinite nor NaN.
    fn is_finite(self) -> bool;
}

macro_rules! impl_float {
    ($t:ty, $bits:ty, $sqrt:path, $fma:path, $exp:path, $ln:path, $from_f64:expr) => {
        impl Float for $t {
            const ZERO: Self = 0.0;
            const ONE: Self = 1.0;
            const TWO: Self = 2.0;
            const THREE: Self = 3.0;
            const HALF: Self = 0.5;
            const EPSILON: Self = <$t>::EPSILON;
            const MIN_POSITIVE: Self = <$t>::MIN_POSITIVE;
            const MAX: Self = <$t>::MAX;
            const MANTISSA_DIGITS: u32 = <$t>::MANTISSA_DIGITS;

            #[inline]
            fn from_f64(v: f64) -> Self {
                ($from_f64)(v)
            }
            #[inline]
            fn from_u32(v: u32) -> Self {
                Self::from_f64(f64::from(v))
            }
            #[inline]
            fn to_f64(self) -> f64 {
                f64::from(self)
            }
            #[inline]
            fn abs(self) -> Self {
                <$t>::from_bits(self.to_bits() & !(1 << (<$bits>::BITS - 1)))
            }
            #[inline]
            fn sqrt(self) -> Self {
                $sqrt(self)
            }
            #[inline]
            fn mul_add(self, a: Self, b: Self) -> Self {
                $fma(self, a, b)
            }
            #[inline]
            fn exp(self) -> Self {
                $exp(self)
            }
            #[inline]
            fn ln(self) -> Self {
                $ln(self)
            }
            #[inline]
            fn is_nan(self) -> bool {
                <$t>::is_nan(self)
            }
            #[inline]
            fn is_finite(self) -> bool {
                <$t>::is_finite(self)
            }
        }
    };
}

// Round a nonnegative significand to nearest, with ties to even.
fn round_shift(value: u64, shift: u32) -> u64 {
    let kept = value >> shift;
    let remainder = value & ((1_u64 << shift) - 1);
    let half = 1_u64 << (shift - 1);
    kept + u64::from(remainder > half || (remainder == half && kept & 1 != 0))
}

// The caller supplies at most 32 significant bits.
fn low_word(value: u64) -> u32 {
    let [a, b, c, d, _, _, _, _] = value.to_le_bytes();
    u32::from_le_bytes([a, b, c, d])
}

// IEEE binary64 to binary32, round to nearest with ties to even. Integer
// significand rounding also covers gradual underflow and overflow to infinity.
fn narrow_f64(value: f64) -> f32 {
    let bits = value.to_bits();
    let sign = low_word(bits >> 32) & 0x8000_0000;
    let exponent = low_word((bits >> 52) & 0x7ff);
    let fraction = bits & 0x000f_ffff_ffff_ffff;
    let magnitude = if exponent == 0x7ff {
        if fraction == 0 {
            0x7f80_0000
        } else {
            0x7fc0_0000 | low_word(fraction >> 29)
        }
    } else if exponent > 1150 {
        0x7f80_0000
    } else if exponent < 873 {
        0
    } else {
        let significand = fraction | (1_u64 << 52);
        if exponent < 897 {
            low_word(round_shift(significand, 29 + 897 - exponent))
        } else {
            ((exponent - 897) << 23) + low_word(round_shift(significand, 29))
        }
    };
    f32::from_bits(sign | magnitude)
}

impl_float!(
    f32,
    u32,
    libm::sqrtf,
    libm::fmaf,
    libm::expf,
    libm::logf,
    narrow_f64
);
impl_float!(
    f64,
    u64,
    libm::sqrt,
    libm::fma,
    libm::exp,
    libm::log,
    core::convert::identity
);

#[cfg(test)]
mod tests {
    use super::Float;

    #[test]
    fn libm_functions_and_abs() {
        assert_eq!(Float::sqrt(4.0_f64), 2.0);
        assert_eq!(Float::sqrt(9.0_f32), 3.0);
        assert_eq!(Float::mul_add(2.0_f64, 3.0, 1.0), 7.0);
        assert_eq!(Float::mul_add(2.0_f32, 3.0, 1.0), 7.0);
        assert_eq!(Float::abs(-0.0_f64).to_bits(), 0);
        assert_eq!(Float::abs(-2.5_f32), 2.5);
    }

    #[test]
    fn narrowing_preserves_binary32_and_rounds_halfway_to_even() {
        // Given representable values, widening and narrowing preserves their bits.
        for exponent in 0..255_u32 {
            for fraction in [0, 1, 0x003f_ffff, 0x007f_ffff] {
                for sign in [0, 0x8000_0000] {
                    let bits = sign | (exponent << 23) | fraction;
                    let value = f32::from_bits(bits);
                    assert_eq!(<f32 as Float>::from_f64(f64::from(value)).to_bits(), bits);
                }
            }
        }
        // Given adjacent values, exact halfway inputs choose the even significand.
        for bits in [0, 1, 0x007f_ffff, 0x0080_0000, 0x3f80_0000, 0x3f80_0001] {
            let lo = f64::from(f32::from_bits(bits));
            let hi = f64::from(f32::from_bits(bits + 1));
            let midpoint = lo.midpoint(hi);
            let even = bits + (bits & 1);
            assert_eq!(<f32 as Float>::from_f64(midpoint).to_bits(), even);
            assert_eq!(
                <f32 as Float>::from_f64(-midpoint).to_bits(),
                even | 0x8000_0000
            );
        }
        assert_eq!(
            <f32 as Float>::from_f64(f64::MAX).to_bits(),
            f32::INFINITY.to_bits()
        );
        assert_eq!(<f32 as Float>::from_f64(f64::MIN_POSITIVE).to_bits(), 0);
        assert!(<f32 as Float>::from_f64(f64::NAN).is_nan());
        for (value, expected) in [
            (0, 0.0_f32),
            (16_777_217, 16_777_216.0),
            (u32::MAX, f32::from_bits(0x4f80_0000)),
        ] {
            assert_eq!(
                <f32 as Float>::from_u32(value).to_bits(),
                expected.to_bits()
            );
        }
    }

    #[test]
    fn constants_conversions_and_flags() {
        assert_eq!(<f32 as Float>::from_f64(0.1), 0.1_f32);
        assert_eq!(<f64 as Float>::from_u32(7), 7.0);
        assert_eq!(Float::to_f64(0.5_f32), 0.5);
        assert!(Float::is_nan(f64::NAN));
        assert!(!Float::is_finite(f32::INFINITY));
        assert_eq!(<f64 as Float>::MANTISSA_DIGITS, 53);
        assert_eq!(<f32 as Float>::THREE.to_bits(), 3.0_f32.to_bits());
        assert_eq!(
            <f64 as Float>::MIN_POSITIVE.to_bits(),
            f64::MIN_POSITIVE.to_bits()
        );
        assert_eq!(<f32 as Float>::MAX.to_bits(), f32::MAX.to_bits());
        assert_eq!(
            (<f64 as Float>::HALF + <f64 as Float>::HALF).to_bits(),
            1.0_f64.to_bits()
        );
    }
}
