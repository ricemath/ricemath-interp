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
    }
}

#[test]
fn invalid_numbers_are_refused() {
    {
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

#[test]
fn grid_conversion_handles_edges_without_writing_failed_outputs() {
    let none = core::ptr::null_mut();
    let x = [0_i64, 1, 3];
    let mut out = 99;
    for point in [-9, 0, 1, 3, 9] {
        assert_eq!(
            call!(rm_interp_find_interval_i64(
                x.as_ptr(),
                3,
                point,
                &raw mut out,
                none
            )),
            0
        );
        let mut plain = 99;
        let doubles = [0., 1., 3.];
        let point = ricemath_interp::ExactNumber::to_f64(point).unwrap();
        assert_eq!(
            call!(rm_interp_find_interval(
                doubles.as_ptr(),
                3,
                point,
                &raw mut plain,
                none
            )),
            0
        );
        assert_eq!(out, plain);
    }
    out = 99;
    assert_eq!(
        call!(rm_interp_find_interval_i64(
            x.as_ptr(),
            3,
            9_007_199_254_740_993,
            &raw mut out,
            none
        )),
        774
    );
    assert_eq!(out, 99);
    let ratios = [RmRatio { num: 0, den: -1 }, RmRatio { num: -1, den: -1 }];
    assert_eq!(
        call!(rm_interp_check_grid_ratio(ratios.as_ptr(), 2, 2, none)),
        0
    );
    let bad = [RmRatio {
        num: 9_007_199_254_740_993,
        den: 1,
    }];
    assert_eq!(
        call!(rm_interp_check_values_ratio(bad.as_ptr(), 1, none)),
        262
    );
    assert_eq!(
        call!(rm_interp_check_grid_i64(core::ptr::null(), 0, 2, none)),
        265
    );
    assert_eq!(call!(rm_interp_check_grid_i64(x.as_ptr(), 1, 2, none)), 257);
    assert_eq!(
        call!(rm_interp_check_values_i64(x.as_ptr(), usize::MAX, none)),
        518
    );
    assert_eq!(
        call!(rm_interp_find_interval_i64(
            x.as_ptr(),
            3,
            0,
            core::ptr::null_mut(),
            none
        )),
        1033
    );
}

#[test]
fn error_details_are_written_once_with_the_grid_index() {
    let mut detail = core::mem::MaybeUninit::<RmInterpErrorDetail>::uninit();
    assert_eq!(
        call!(rm_interp_check_grid_i64(
            [1_i64, 1].as_ptr(),
            2,
            2,
            detail.as_mut_ptr()
        )),
        258
    );
    // SAFETY: the preceding call initialized the entire detail record.
    let detail = unsafe { detail.assume_init() };
    assert_eq!(detail.index, 1);
    assert_eq!(detail.set, RM_INTERP_DETAIL_INDEX);
}

#[test]
fn native_f32_grid_examples_keep_the_plain_results() {
    let none = core::ptr::null_mut();
    assert_eq!(
        call!(rm_interp_check_grid_f32([0., 1., 3.].as_ptr(), 3, 2, none)),
        0
    );
    assert_eq!(
        call!(rm_interp_check_values_f32(
            [20., 18.5, 21.].as_ptr(),
            3,
            none
        )),
        0
    );
    let mut out = 99;
    assert_eq!(
        call!(rm_interp_find_interval_f32(
            [0., 1., 2.].as_ptr(),
            3,
            0.5,
            &raw mut out,
            none
        )),
        0
    );
    assert_eq!(out, 0);
}

#[test]
fn ratio_examples_and_each_rounded_form_reject_unrepresentable_integers() {
    let none = core::ptr::null_mut();
    let values = [
        RmRatio { num: 20, den: 1 },
        RmRatio { num: 37, den: 2 },
        RmRatio { num: 21, den: 1 },
    ];
    assert_eq!(
        call!(rm_interp_check_values_ratio(values.as_ptr(), 3, none)),
        0
    );
    let big = RmRatio {
        num: 9_007_199_254_740_993,
        den: 1,
    };
    let zero = RmRatio { num: 0, den: 1 };
    let grid = [zero, big];
    assert_eq!(
        call!(rm_interp_check_grid_ratio(grid.as_ptr(), 2, 2, none)),
        262
    );
    assert_eq!(
        call!(rm_interp_check_values_ratio(grid.as_ptr(), 2, none)),
        262
    );
    let grid = [zero, RmRatio { num: 1, den: 1 }];
    let mut out = 99;
    assert_eq!(
        call!(rm_interp_find_interval_ratio(
            grid.as_ptr(),
            2,
            big,
            &raw mut out,
            none
        )),
        774
    );
    assert_eq!(out, 99);
    assert_eq!(core::mem::size_of::<RmRatio>(), 16);
}

#[test]
fn generated_coverage_rejects_a_missing_form() {
    use std::{fs, process::Command};
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let scratch = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("c-number-forms");
    let paths = [
        "tools/gen_c_number_forms.py",
        "docs/number-forms.tsv",
        "docs/c-number-forms.tsv",
        "capi/include/ricemath_interp.h",
        "capi/src/number_forms/generated.rs",
    ];
    for name in paths {
        let target = scratch.join(name);
        fs::create_dir_all(target.parent().unwrap()).unwrap();
        fs::copy(root.join(name), target).unwrap();
    }
    let run = || {
        Command::new("python3")
            .arg("-I")
            .arg(scratch.join("tools/gen_c_number_forms.py"))
            .arg("--check")
            .output()
            .unwrap()
    };
    assert!(run().status.success());
    let file = scratch.join("capi/src/number_forms/generated.rs");
    fs::write(
        &file,
        fs::read_to_string(&file)
            .unwrap()
            .replace("rm_interp_check_grid_ratio", "missing_form"),
    )
    .unwrap();
    let result = run();
    assert!(!result.status.success());
    assert!(
        String::from_utf8(result.stdout)
            .unwrap()
            .contains("stale files")
    );
}
