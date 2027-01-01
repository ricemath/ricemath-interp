//! Number forms preserve exact integer inputs and the existing C results.
use ricemath_interp_capi::*;

macro_rules! call {
    ($function:ident($($arg:expr),* $(,)?)) => {{
        // SAFETY: test arrays are live, output storage is disjoint, and details are omitted.
        unsafe { $function($($arg),*) }
    }};
}

#[test]
fn grid_forms_match_the_shared_examples_and_refuse_loss() {
    let x = [
        RmRatio { num: 0, den: 1 },
        RmRatio { num: 1, den: 1 },
        RmRatio { num: 3, den: 1 },
    ];
    let mut out = usize::MAX;
    // SAFETY: arrays are live; out is exclusive, and details are omitted.
    {
        assert_eq!(
            call!(rm_interp_check_grid_ratio(
                x.as_ptr(),
                3,
                2,
                core::ptr::null_mut()
            )),
            0
        );
        assert_eq!(
            call!(rm_interp_check_values_ratio(
                x.as_ptr(),
                3,
                core::ptr::null_mut()
            )),
            0
        );
        assert_eq!(
            call!(rm_interp_find_interval_ratio(
                x.as_ptr(),
                3,
                RmRatio { num: 1, den: 2 },
                &raw mut out,
                core::ptr::null_mut()
            )),
            0
        );
        assert_eq!(out, 0);
        let integers = [0_i64, 1, 3];
        assert_eq!(
            call!(rm_interp_check_grid_i64(
                integers.as_ptr(),
                3,
                2,
                core::ptr::null_mut()
            )),
            0
        );
        assert_eq!(
            call!(rm_interp_check_values_i64(
                integers.as_ptr(),
                3,
                core::ptr::null_mut()
            )),
            0
        );
        assert_eq!(
            call!(rm_interp_find_interval_i64(
                integers.as_ptr(),
                3,
                1,
                &raw mut out,
                core::ptr::null_mut()
            )),
            0
        );
        assert_eq!(out, 1);
        let big = [9_007_199_254_740_993_i64];
        assert_eq!(
            call!(rm_interp_check_values_i64(
                big.as_ptr(),
                1,
                core::ptr::null_mut()
            )) & 255,
            RM_INTERP_INVALID_INPUT
        );
        let bad = [RmRatio { num: 1, den: 0 }];
        assert_eq!(
            call!(rm_interp_check_values_ratio(
                bad.as_ptr(),
                1,
                core::ptr::null_mut()
            )) & 255,
            RM_INTERP_INVALID_INPUT
        );
        let large = [f32::INFINITY];
        assert_eq!(
            call!(rm_interp_check_values_f32(
                large.as_ptr(),
                1,
                core::ptr::null_mut()
            )) & 255,
            RM_INTERP_NOT_FINITE
        );
    }
}
