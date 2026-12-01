//! C ABI for checked interpolation with caller-owned buffers.

#[cfg(test)]
mod tests {
    use super::*;
    use std::ffi::CStr;
    #[test]
    fn layout_and_text() {
        assert_eq!(size_of::<RmInterpError>(), 128);
        assert_eq!(
            [
                core::mem::offset_of!(RmInterpError, expected),
                core::mem::offset_of!(RmInterpError, found),
                core::mem::offset_of!(RmInterpError, index),
                core::mem::offset_of!(RmInterpError, status),
                core::mem::offset_of!(RmInterpError, name),
                core::mem::offset_of!(RmInterpError, reason)
            ],
            [0, 8, 16, 24, 28, 48]
        );
        for (i, name) in [
            "ok",
            "too_few_points",
            "not_increasing",
            "not_finite",
            "length_mismatch",
            "buffer_too_short",
            "invalid_input",
            "outside_grid",
            "out_of_range",
            "null_pointer",
            "panic",
            "unknown_error",
            "unknown",
        ]
        .iter()
        .enumerate()
        {
            // SAFETY: these functions return static NUL-terminated strings.
            unsafe {
                assert_eq!(
                    CStr::from_ptr(rm_interp_status_name(if i == 12 { 99 } else { i as i32 }))
                        .to_str()
                        .unwrap(),
                    *name
                );
            }
        }
        // SAFETY: version returns a static NUL-terminated string.
        unsafe {
            assert_eq!(
                CStr::from_ptr(rm_interp_version()).to_str().unwrap(),
                ricemath_interp::VERSION
            );
        }
    }
    macro_rules! cases {
        ($test:ident, $t:ty, $grid:ident, $values:ident, $find:ident, $le:ident, $li:ident, $ce:ident, $ci:ident) => {
            #[test]
            fn $test() {
                let (x, y, d) = (
                    [0.0 as $t, 1.0, 3.0],
                    [1.0 as $t, 3.0, 2.0],
                    [2.0 as $t, 0.5, -1.0],
                );
                let mut c = RmInterpCurve {
                    x: x.as_ptr(),
                    y: y.as_ptr(),
                    d: d.as_ptr(),
                    n: 3,
                    extrapolate: 0,
                };
                let mut out = [99.0 as $t; 3];
                let mut record = ZERO;
                // SAFETY: all non-null pointers refer to live arrays with sufficient capacity; invalid inputs are rejected before dereference.
                unsafe {
                    for rule in 0..=1 {
                        c.extrapolate = rule;
                        let ext = extrapolate_from_code(rule).unwrap();
                        let l = Linear::new(&x, &y, ext).unwrap();
                        let p = PiecewiseCubic::new(&x, &y, &d, ext).unwrap();
                        assert_eq!($grid(x.as_ptr(), 3, 2), 0);
                        assert_eq!($values(y.as_ptr(), 3), 0);
                        for t in [0.5 as $t, 1.0, 2.5] {
                            let mut i = 99;
                            assert_eq!($find(x.as_ptr(), 3, t, &mut i), 0);
                            assert_eq!(i, ricemath_interp::find_interval(&x, t));
                            assert_eq!($le(&c, t, out.as_mut_ptr()), 0);
                            let [v, d1] = l.eval(t).unwrap();
                            assert_eq!(
                                [out[0].to_bits(), out[1].to_bits()],
                                [v.to_bits(), d1.to_bits()]
                            );
                            assert_eq!($ce(&c, t, out.as_mut_ptr()), 0);
                            let [v, d1, d2] = p.eval(t).unwrap();
                            assert_eq!(
                                out.map(<$t>::to_bits),
                                [v.to_bits(), d1.to_bits(), d2.to_bits()]
                            );
                        }
                        assert_eq!($li(&c, 0.0, 3.0, out.as_mut_ptr()), 0);
                        assert_eq!(out[0].to_bits(), l.integral(0.0, 3.0).unwrap().to_bits());
                        assert_eq!($ci(&c, 0.0, 3.0, out.as_mut_ptr()), 0);
                        assert_eq!(out[0].to_bits(), p.integral(0.0, 3.0).unwrap().to_bits());
                    }
                    c.extrapolate = 0;
                    out = [99.0; 3];
                    assert_eq!($ce(&c, 4.0, out.as_mut_ptr()), 7);
                    assert_eq!(out, [99.0; 3]);
                    assert_eq!(rm_interp_last_error(&mut record), 0);
                    assert_eq!(record, RmInterpError { status: 7, ..ZERO });
                    let bad = [1.0 as $t, <$t>::NAN, 2.0];
                    c.y = bad.as_ptr();
                    assert_eq!($le(&c, 0.5, out.as_mut_ptr()), 3);
                    rm_interp_last_error(&mut record);
                    assert_eq!((record.name[0], record.index), (b'y' as c_char, 1));
                    c.y = y.as_ptr();
                    let bad_x = [0.0 as $t, 1.0, 1.0];
                    c.x = bad_x.as_ptr();
                    assert_eq!($ce(&c, 0.5, out.as_mut_ptr()), 2);
                    rm_interp_last_error(&mut record);
                    assert_eq!(record.index, 2);
                    c.x = x.as_ptr();
                    c.n = 1;
                    assert_eq!($le(&c, 0.5, out.as_mut_ptr()), 1);
                    rm_interp_last_error(&mut record);
                    assert_eq!((record.expected, record.found), (2, 1));
                    c.n = 3;
                    c.extrapolate = 2;
                    assert_eq!($ce(&c, 0.5, out.as_mut_ptr()), 6);
                    rm_interp_last_error(&mut record);
                    assert_eq!(
                        CStr::from_ptr(record.name.as_ptr()).to_bytes(),
                        b"extrapolate"
                    );
                    c.y = core::ptr::null();
                    assert_eq!($le(&c, 0.5, out.as_mut_ptr()), 9);
                    rm_interp_last_error(&mut record);
                    assert_eq!(record.name[0], b'y' as c_char);
                    assert_eq!(rm_interp_last_error(core::ptr::null_mut()), 9);
                    let mut again = ZERO;
                    rm_interp_last_error(&mut again);
                    assert_eq!(again, record);
                    assert_eq!($grid(x.as_ptr(), 3, 2), 0);
                    rm_interp_last_error(&mut record);
                    assert_eq!(record, ZERO);
                }
            }
        };
    }
    cases!(
        double,
        f64,
        rm_interp_check_grid,
        rm_interp_check_values,
        rm_interp_find_interval,
        rm_interp_linear_eval,
        rm_interp_linear_integral,
        rm_interp_cubic_eval,
        rm_interp_cubic_integral
    );
    cases!(
        single,
        f32,
        rm_interp_check_grid_f32,
        rm_interp_check_values_f32,
        rm_interp_find_interval_f32,
        rm_interp_linear_eval_f32,
        rm_interp_linear_integral_f32,
        rm_interp_cubic_eval_f32,
        rm_interp_cubic_integral_f32
    );
}

use core::{cell::Cell, ffi::c_char, mem::size_of};
use ricemath_interp::{Error, Extrapolate, Float, Linear, PiecewiseCubic};
use std::panic::{AssertUnwindSafe, catch_unwind};

macro_rules! codes {
    ($($name:ident = $value:expr;)*) => {$(
        #[doc = concat!("C status or extrapolation code: `", stringify!($name), "`.")]
        pub const $name: i32 = $value;
    )*};
}
codes! {
    RM_INTERP_OK = 0; RM_INTERP_TOO_FEW_POINTS = 1; RM_INTERP_NOT_INCREASING = 2;
    RM_INTERP_NOT_FINITE = 3; RM_INTERP_LENGTH_MISMATCH = 4; RM_INTERP_BUFFER_TOO_SHORT = 5;
    RM_INTERP_INVALID_INPUT = 6; RM_INTERP_OUTSIDE_GRID = 7; RM_INTERP_OUT_OF_RANGE = 8;
    RM_INTERP_NULL_POINTER = 9; RM_INTERP_PANIC = 10; RM_INTERP_UNKNOWN_ERROR = 11;
    RM_INTERP_EXT_ERROR = 0; RM_INTERP_EXT_END_PIECE = 1;
}
/// Calling-thread error record. Start with all fields zero, then set status.
/// TooFewPoints sets name, expected=needed, found=count; NotIncreasing/NotFinite set
/// name and index; LengthMismatch sets name, expected, found=got; BufferTooShort
/// sets name, expected=needed, found=got; InvalidInput sets name and reason;
/// OutOfRange sets name; OutsideGrid sets only status. Text is truncated to 19/79
/// bytes and NUL terminated. Layout: size 128, offsets 0, 8, 16, 24, 28, 48.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmInterpError {
    /// Required count.
    pub expected: u64,
    /// Supplied count.
    pub found: u64,
    /// First invalid element.
    pub index: u64,
    /// Status code.
    pub status: i32,
    /// Argument name, NUL terminated.
    pub name: [c_char; 20],
    /// Explanation, NUL terminated.
    pub reason: [c_char; 80],
}
const ZERO: RmInterpError = RmInterpError {
    expected: 0,
    found: 0,
    index: 0,
    status: 0,
    name: [0; 20],
    reason: [0; 80],
};
std::thread_local! { static LAST: Cell<RmInterpError> = const { Cell::new(ZERO) }; }
/// Borrowed knots, values and slopes; linear calls do not read `d`.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct RmInterpCurve<T> {
    /// Pointer to n knots.
    pub x: *const T,
    /// Pointer to n values.
    pub y: *const T,
    /// Pointer to n slopes (may be null for linear calls).
    pub d: *const T,
    /// Knot count.
    pub n: usize,
    /// Outside rule: 0 for error, 1 for end piece.
    pub extrapolate: i32,
}
fn text<const N: usize>(out: &mut [c_char; N], s: &str) {
    for (dst, byte) in out.iter_mut().take(N - 1).zip(s.bytes()) {
        *dst = byte as c_char;
    }
}
/// Map a core error to its stable C status.
pub fn error_status(e: &Error) -> i32 {
    match e {
        Error::TooFewPoints { .. } => 1,
        Error::NotIncreasing { .. } => 2,
        Error::NotFinite { .. } => 3,
        Error::LengthMismatch { .. } => 4,
        Error::BufferTooShort { .. } => 5,
        Error::InvalidInput { .. } => 6,
        Error::OutsideGrid => 7,
        Error::OutOfRange { .. } => 8,
        _ => 11,
    }
}
/// Convert a core error using the documented record fill rule.
pub fn error_record(e: &Error) -> RmInterpError {
    let mut r = RmInterpError {
        status: error_status(e),
        ..ZERO
    };
    let name = match *e {
        Error::TooFewPoints {
            name,
            needed,
            count,
        } => {
            r.expected = needed as u64;
            r.found = count as u64;
            name
        }
        Error::NotIncreasing { name, index } | Error::NotFinite { name, index } => {
            r.index = index as u64;
            name
        }
        Error::LengthMismatch {
            name,
            expected,
            got,
        } => {
            r.expected = expected as u64;
            r.found = got as u64;
            name
        }
        Error::BufferTooShort { name, needed, got } => {
            r.expected = needed as u64;
            r.found = got as u64;
            name
        }
        Error::InvalidInput { name, reason } => {
            text(&mut r.reason, reason);
            name
        }
        Error::OutOfRange { name } => name,
        _ => "",
    };
    text(&mut r.name, name);
    r
}
/// Decode the C outside rule.
pub fn extrapolate_from_code(code: i32) -> Option<Extrapolate> {
    match code {
        0 => Some(Extrapolate::Error),
        1 => Some(Extrapolate::EndPiece),
        _ => None,
    }
}
fn finish(r: RmInterpError) -> i32 {
    LAST.set(r);
    r.status
}
fn null(name: &str) -> i32 {
    let mut r = RmInterpError { status: 9, ..ZERO };
    text(&mut r.name, name);
    finish(r)
}
// Callers uphold the exported pointer contracts; validation precedes slices.
unsafe fn run<T: Float, U, const N: usize>(
    n: usize,
    args: [(*const T, &str); N],
    out: *mut U,
    code: i32,
    f: impl FnOnce([&[T]; N], Extrapolate) -> Result<U, Error>,
) -> i32 {
    for (p, name) in args {
        if p.is_null() {
            return null(name);
        }
    }
    if out.is_null() {
        return null("out");
    }
    let result = catch_unwind(AssertUnwindSafe(|| {
        if n > isize::MAX as usize / size_of::<T>() {
            return Err(Error::InvalidInput {
                name: "n",
                reason: "is too large",
            });
        }
        let ext = extrapolate_from_code(code).ok_or(Error::InvalidInput {
            name: "extrapolate",
            reason: "must be 0 (error) or 1 (end piece)",
        })?;
        // SAFETY: caller supplies readable, aligned, live arrays of n elements; null and length were checked.
        let slices = args.map(|(p, _)| unsafe { core::slice::from_raw_parts(p, n) });
        f(slices, ext)
    }));
    finish(match result {
        Ok(Ok(value)) => {
            // SAFETY: caller supplies aligned writable output storage, disjoint from inputs.
            unsafe {
                out.write(value);
            }
            ZERO
        }
        Ok(Err(e)) => error_record(&e),
        Err(_) => RmInterpError { status: 10, ..ZERO },
    })
}
unsafe fn curve<T: Float, U>(
    p: *const RmInterpCurve<T>,
    out: *mut U,
    cubic: bool,
    f: impl FnOnce([&[T]; 3], Extrapolate) -> Result<U, Error>,
) -> i32 {
    if p.is_null() {
        return null("curve");
    }
    // SAFETY: caller supplies a readable aligned curve descriptor.
    let c = unsafe { *p };
    // SAFETY: caller upholds input/output contracts; linear calls substitute x for unused d.
    unsafe {
        run(
            c.n,
            [(c.x, "x"), (c.y, "y"), (if cubic { c.d } else { c.x }, "d")],
            out,
            c.extrapolate,
            f,
        )
    }
}
macro_rules! exports {
    ($t:ty, $grid:ident, $values:ident, $find:ident, $le:ident, $li:ident, $ce:ident, $ci:ident) => {
        /// Check n knots, requiring min_points.
        /// # Safety
        /// x must reference n readable aligned elements, even for n=0; null is rejected.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $grid(x: *const $t, n: usize, min_points: usize) -> i32 {
            let mut out = ();
            // SAFETY: caller provides valid input storage; local output is writable.
            unsafe {
                run(n, [(x, "x")], &mut out, 0, |[x], _| {
                    ricemath_interp::check_grid("x", x, min_points)
                })
            }
        }
        /// Check n finite values.
        /// # Safety
        /// v must reference n readable aligned elements, even for n=0; null is rejected.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $values(v: *const $t, n: usize) -> i32 {
            let mut out = ();
            // SAFETY: caller provides valid input storage; local output is writable.
            unsafe {
                run(n, [(v, "y")], &mut out, 0, |[v], _| {
                    ricemath_interp::check_values("y", v, n)
                })
            }
        }
        /// Find the interval after checking the grid.
        /// # Safety
        /// x must reference n readable aligned elements; out must be writable and disjoint.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $find(x: *const $t, n: usize, t: $t, out: *mut usize) -> i32 {
            // SAFETY: caller upholds the documented pointer contracts.
            unsafe {
                run(n, [(x, "x")], out, 0, |[x], _| {
                    ricemath_interp::check_grid("x", x, 2)?;
                    Ok(ricemath_interp::find_interval(x, t))
                })
            }
        }
        /// Evaluate linear value and derivative into two outputs.
        /// # Safety
        /// curve and its n knots/values must be readable and aligned; out must hold two
        /// writable elements disjoint from inputs. d may be null. Null pointers are rejected.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $le(c: *const RmInterpCurve<$t>, t: $t, out: *mut $t) -> i32 {
            // SAFETY: caller provides the descriptor, inputs and two output elements.
            unsafe {
                curve(c, out.cast::<[$t; 2]>(), false, |[x, y, _], e| {
                    Linear::new(x, y, e)?.eval(t)
                })
            }
        }
        /// Integrate linear pieces into one output.
        /// # Safety
        /// curve and its n knots/values must be readable and aligned; out must hold one
        /// writable element disjoint from inputs. d may be null. Null pointers are rejected.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $li(
            c: *const RmInterpCurve<$t>,
            a: $t,
            b: $t,
            out: *mut $t,
        ) -> i32 {
            // SAFETY: caller provides the descriptor, inputs and one output element.
            unsafe {
                curve(c, out, false, |[x, y, _], e| {
                    Linear::new(x, y, e)?.integral(a, b)
                })
            }
        }
        /// Evaluate cubic value and two derivatives into three outputs.
        /// # Safety
        /// curve and its n knots/values/slopes must be readable and aligned; out must hold
        /// three writable elements disjoint from inputs. Null pointers are rejected.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $ce(c: *const RmInterpCurve<$t>, t: $t, out: *mut $t) -> i32 {
            // SAFETY: caller provides the descriptor, inputs and three output elements.
            unsafe {
                curve(c, out.cast::<[$t; 3]>(), true, |[x, y, d], e| {
                    PiecewiseCubic::new(x, y, d, e)?.eval(t)
                })
            }
        }
        /// Integrate cubic pieces into one output.
        /// # Safety
        /// curve and its n knots/values/slopes must be readable and aligned; out must hold
        /// one writable element disjoint from inputs. Null pointers are rejected.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $ci(
            c: *const RmInterpCurve<$t>,
            a: $t,
            b: $t,
            out: *mut $t,
        ) -> i32 {
            // SAFETY: caller provides the descriptor, inputs and one output element.
            unsafe {
                curve(c, out, true, |[x, y, d], e| {
                    PiecewiseCubic::new(x, y, d, e)?.integral(a, b)
                })
            }
        }
    };
}
exports!(
    f64,
    rm_interp_check_grid,
    rm_interp_check_values,
    rm_interp_find_interval,
    rm_interp_linear_eval,
    rm_interp_linear_integral,
    rm_interp_cubic_eval,
    rm_interp_cubic_integral
);
exports!(
    f32,
    rm_interp_check_grid_f32,
    rm_interp_check_values_f32,
    rm_interp_find_interval_f32,
    rm_interp_linear_eval_f32,
    rm_interp_linear_integral_f32,
    rm_interp_cubic_eval_f32,
    rm_interp_cubic_integral_f32
);
/// Copy the calling thread error without changing it; null returns 9.
/// # Safety
/// A non-null out must point to writable aligned storage for one error record.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_interp_last_error(out: *mut RmInterpError) -> i32 {
    if out.is_null() {
        return 9;
    }
    // SAFETY: caller supplies writable aligned error storage.
    unsafe {
        out.write(LAST.get());
    }
    0
}
/// Return a static NUL-terminated status name.
/// # Safety
/// No caller preconditions.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_interp_status_name(status: i32) -> *const c_char {
    match status {
        0 => c"ok",
        1 => c"too_few_points",
        2 => c"not_increasing",
        3 => c"not_finite",
        4 => c"length_mismatch",
        5 => c"buffer_too_short",
        6 => c"invalid_input",
        7 => c"outside_grid",
        8 => c"out_of_range",
        9 => c"null_pointer",
        10 => c"panic",
        11 => c"unknown_error",
        _ => c"unknown",
    }
    .as_ptr()
}
static VERSION: [u8; ricemath_interp::VERSION.len() + 1] = {
    let mut bytes = [0; ricemath_interp::VERSION.len() + 1];
    let mut i = 0;
    while i < ricemath_interp::VERSION.len() {
        bytes[i] = ricemath_interp::VERSION.as_bytes()[i];
        i += 1;
    }
    bytes
};
/// Return the static NUL-terminated core version.
/// # Safety
/// No caller preconditions.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_interp_version() -> *const c_char {
    VERSION.as_ptr().cast()
}
