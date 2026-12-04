//! Regression coverage for core error statuses and their exported C names.

use core::ffi::CStr;
use ricemath_interp::{Error, Float};
use ricemath_interp_capi as capi;

fn assert_status(error: &Error, kind: i32, name: &CStr) {
    let status = capi::error_status(error);
    assert_eq!(status, kind);
    assert_eq!(capi::rm_interp_error_kind(status), kind);
    // SAFETY: the exported function returns a static NUL-terminated string.
    let actual = unsafe { CStr::from_ptr(capi::rm_interp_error_kind_name(status)) };
    assert_eq!(actual, name);
}

#[test]
fn every_core_error_has_its_stable_status() {
    let cases = [
        (
            Error::TooFewPoints {
                name: "x",
                count: 0,
                needed: 2,
            },
            1,
            c"too_few_points",
        ),
        (
            Error::NotIncreasing {
                name: "x",
                index: 1,
            },
            2,
            c"not_increasing",
        ),
        (
            Error::NotFinite {
                name: "y",
                index: 0,
            },
            3,
            c"not_finite",
        ),
        (
            Error::LengthMismatch {
                name: "d",
                expected: 2,
                got: 0,
            },
            4,
            c"length_mismatch",
        ),
        (
            Error::BufferTooShort {
                name: "work",
                needed: 2,
                got: 0,
            },
            5,
            c"buffer_too_short",
        ),
        (
            Error::InvalidInput {
                name: "t",
                reason: "must be finite",
            },
            6,
            c"invalid_input",
        ),
        (Error::OutsideGrid, 7, c"outside_grid"),
        (Error::OutOfRange { name: "value" }, 8, c"out_of_range"),
    ];
    for (error, kind, name) in cases {
        assert_status(&error, kind, name);
    }
}

fn length_errors<T: Float>() -> Result<(), &'static str> {
    let x = [T::ZERO, T::ONE];
    let sentinel = T::from_f64(99.0);
    for length in [0, 1, 3] {
        let mut storage = [sentinel; 3];
        let (d, _) = storage.split_at_mut(length);
        let result = ricemath_interp::pchip::pchip_slopes(&x, &x, d);
        let error = result.err().ok_or("expected a core length mismatch")?;
        assert_eq!(
            error,
            Error::LengthMismatch {
                name: "d",
                expected: 2,
                got: length
            }
        );
        assert_status(&error, 4, c"length_mismatch");
        assert!(
            storage
                .iter()
                .all(|v| v.to_f64().to_bits() == 99.0_f64.to_bits())
        );
    }
    for length in [0, 1, 2] {
        let mut storage = [sentinel; 2];
        let (work, _) = storage.split_at_mut(length);
        let mut d = [sentinel; 2];
        let result = ricemath_interp::spline::cubic_spline_slopes(
            &x,
            &x,
            ricemath_interp::spline::EndCondition::Natural,
            work,
            &mut d,
        );
        if length == 2 {
            result.map_err(|_| "exact-sized work must succeed")?;
            assert!(d.iter().all(|v| v.to_f64().to_bits() == 1.0_f64.to_bits()));
        } else {
            let error = result.err().ok_or("expected a core short buffer")?;
            assert_eq!(
                error,
                Error::BufferTooShort {
                    name: "work",
                    needed: 2,
                    got: length
                }
            );
            assert_status(&error, 5, c"buffer_too_short");
            assert!(d.iter().all(|v| v.to_f64().to_bits() == 99.0_f64.to_bits()));
            assert!(
                storage
                    .iter()
                    .all(|v| v.to_f64().to_bits() == 99.0_f64.to_bits())
            );
        }
    }
    Ok(())
}

#[test]
fn length_errors_double() -> Result<(), &'static str> {
    length_errors::<f64>()
}

#[test]
fn length_errors_single() -> Result<(), &'static str> {
    length_errors::<f32>()
}

#[test]
fn exported_names_decode_every_kind_with_argument_bits() {
    let names = [
        c"ok",
        c"too_few_points",
        c"not_increasing",
        c"not_finite",
        c"length_mismatch",
        c"buffer_too_short",
        c"invalid_input",
        c"outside_grid",
        c"out_of_range",
        c"null_pointer",
        c"panic",
        c"unknown_error",
    ];
    for (kind, name) in (0..=11).zip(names) {
        // SAFETY: the exported function has no caller preconditions.
        let pointer = unsafe { capi::rm_interp_status_name(kind) };
        // SAFETY: status_name returns a static NUL-terminated string.
        assert_eq!(unsafe { CStr::from_ptr(pointer) }, name);
        for argument_bits in [0, 256, 1536, i32::MIN, -256] {
            let code = argument_bits | kind;
            assert_eq!(capi::rm_interp_error_kind(code), kind);
            // SAFETY: the exported function returns a static NUL-terminated string.
            let actual = unsafe { CStr::from_ptr(capi::rm_interp_error_kind_name(code)) };
            assert_eq!(actual, name);
        }
    }
}
