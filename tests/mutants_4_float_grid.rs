//! Tests for mutants that the earlier tests did not catch in `src/float.rs`,
//! `src/grid.rs` and `src/cubic.rs`. The survivors that no test can see are listed in
//! `docs/mutants/4-float-grid.md`.

use ricemath_interp::{find_interval, Float};

fn narrow(value: f64) -> u32 {
    <f32 as Float>::from_f64(value).to_bits()
}

// Binary64 bits from a biased exponent and a 52-bit fraction.
fn f64_bits(exponent: u64, fraction: u64) -> f64 {
    f64::from_bits((exponent << 52) | fraction)
}

#[test]
fn nan_payload_keeps_the_top_23_fraction_bits() {
    // Given a quiet binary64 NaN whose payload has bit 29 set (the lowest fraction bit that
    // binary32 keeps), when it is narrowed, then the binary32 payload has bit 0 set.
    let quiet = 1_u64 << 51;
    assert_eq!(narrow(f64_bits(0x7ff, quiet | (1 << 29))), 0x7fc0_0001);
    // Given payload bits only in the 29 low fraction bits, then they are dropped.
    assert_eq!(narrow(f64_bits(0x7ff, quiet | 0x7)), 0x7fc0_0000);
    // Given the top payload bit below the quiet bit, then it becomes binary32 bit 21.
    assert_eq!(narrow(f64_bits(0x7ff, quiet | (1 << 50))), 0x7fe0_0000);
    // Given a negative NaN, then the sign bit is kept.
    assert_eq!(
        narrow(-f64_bits(0x7ff, quiet | (1 << 29))),
        0xffc0_0001
    );
}

#[test]
fn values_just_above_half_the_smallest_subnormal_round_up() {
    // Biased exponent 873 is 2^-150, exactly half of the smallest binary32 subnormal 2^-149.
    // Given 2^-150 exactly, then the tie rounds to the even value 0.
    assert_eq!(narrow(f64_bits(873, 0)), 0);
    // Given the next binary64 value above 2^-150, then it is above the halfway point and
    // rounds up to the smallest subnormal (bits 1).
    assert_eq!(narrow(f64_bits(873, 1)), 1);
    assert_eq!(narrow(-f64_bits(873, 1)), 0x8000_0001);
    // Given the largest value with biased exponent 873, then it also rounds up to bits 1.
    assert_eq!(narrow(f64_bits(873, 0x000f_ffff_ffff_ffff)), 1);
    // Given the largest value with biased exponent 872 (below 2^-150), then it is 0.
    assert_eq!(narrow(f64_bits(872, 0x000f_ffff_ffff_ffff)), 0);
}

#[test]
fn the_smallest_normal_and_the_largest_subnormal_narrow_exactly() {
    // Biased exponent 897 is 2^-126, the smallest binary32 normal value (bits 0x0080_0000).
    assert_eq!(narrow(f64_bits(897, 0)), 0x0080_0000);
    assert_eq!(narrow(f64_bits(897, 1 << 29)), 0x0080_0001);
    // Given the binary64 value just below 2^-126, then it rounds up to 2^-126.
    assert_eq!(narrow(f64_bits(896, 0x000f_ffff_ffff_ffff)), 0x0080_0000);
}

#[test]
fn find_interval_at_boundaries_and_on_short_grids() {
    let x = [0.0_f64, 1.0, 2.0, 4.0, 8.0];
    // Given each knot, then the piece on its right is returned (the last knot: the last piece).
    for (t, expected) in [(0.0, 0), (1.0, 1), (2.0, 2), (4.0, 3), (8.0, 3)] {
        assert_eq!(find_interval(&x, t), expected, "t = {t}");
    }
    // Given values just inside each piece, then that piece is returned.
    for (t, expected) in [(0.5, 0), (1.5, 1), (3.0, 2), (7.999, 3)] {
        assert_eq!(find_interval(&x, t), expected, "t = {t}");
    }
    // Given values outside, infinities and NaN, then an end piece is returned.
    assert_eq!(find_interval(&x, -1.0), 0);
    assert_eq!(find_interval(&x, f64::NEG_INFINITY), 0);
    assert_eq!(find_interval(&x, 9.0), 3);
    assert_eq!(find_interval(&x, f64::INFINITY), 3);
    assert_eq!(find_interval(&x, f64::NAN), 0);
    // Given a grid of 0, 1 or 2 points, then the index is 0.
    assert_eq!(find_interval::<f64>(&[], 1.0), 0);
    assert_eq!(find_interval(&[1.0_f32], 1.0), 0);
    for t in [-1.0_f32, 0.0, 0.5, 1.0, 2.0] {
        assert_eq!(find_interval(&[0.0_f32, 1.0], t), 0);
    }
}
