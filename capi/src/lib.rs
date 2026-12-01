//! C ABI for checked interpolation with caller-owned buffers.

#[cfg(test)]
mod tests {
    use super::*;
    use std::ffi::CStr;
    #[test]
    fn layout_and_text() {
        assert_eq!(size_of::<RmInterpError>(), 128);
        assert_eq!([core::mem::offset_of!(RmInterpError, expected), core::mem::offset_of!(RmInterpError, found), core::mem::offset_of!(RmInterpError, index), core::mem::offset_of!(RmInterpError, status), core::mem::offset_of!(RmInterpError, name), core::mem::offset_of!(RmInterpError, reason)], [0, 8, 16, 24, 28, 48]);
        for (i, name) in ["ok", "too_few_points", "not_increasing", "not_finite", "length_mismatch", "buffer_too_short", "invalid_input", "outside_grid", "out_of_range", "null_pointer", "panic", "unknown_error", "unknown"].iter().enumerate() {
            // SAFETY: these functions return static NUL-terminated strings.
            unsafe { assert_eq!(CStr::from_ptr(rm_interp_status_name(if i == 12 {99} else {i as i32})).to_str().unwrap(), *name); }
        }
        // SAFETY: version returns a static NUL-terminated string.
        unsafe { assert_eq!(CStr::from_ptr(rm_interp_version()).to_str().unwrap(), ricemath_interp::VERSION); }
    }
    macro_rules! cases {
        ($test:ident, $t:ty, $grid:ident, $values:ident, $find:ident, $le:ident, $li:ident, $ce:ident, $ci:ident) => {
            #[test]
            fn $test() {
                let (x, y, d) = ([0.0 as $t, 1.0, 3.0], [1.0 as $t, 3.0, 2.0], [2.0 as $t, 0.5, -1.0]);
                let mut c = RmInterpCurve { x: x.as_ptr(), y: y.as_ptr(), d: d.as_ptr(), n: 3, extrapolate: 0 };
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
                            assert_eq!([out[0].to_bits(), out[1].to_bits()], [v.to_bits(), d1.to_bits()]);
                            assert_eq!($ce(&c, t, out.as_mut_ptr()), 0);
                            let [v, d1, d2] = p.eval(t).unwrap();
                            assert_eq!(out.map(<$t>::to_bits), [v.to_bits(), d1.to_bits(), d2.to_bits()]);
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
                    assert_eq!(record, RmInterpError {status: 7, ..ZERO});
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
                    c.x = x.as_ptr(); c.n = 1;
                    assert_eq!($le(&c, 0.5, out.as_mut_ptr()), 1);
                    rm_interp_last_error(&mut record);
                    assert_eq!((record.expected, record.found), (2, 1));
                    c.n = 3; c.extrapolate = 2;
                    assert_eq!($ce(&c, 0.5, out.as_mut_ptr()), 6);
                    rm_interp_last_error(&mut record);
                    assert_eq!(CStr::from_ptr(record.name.as_ptr()).to_bytes(), b"extrapolate");
                    c.y = core::ptr::null();
                    assert_eq!($le(&c, 0.5, out.as_mut_ptr()), 9);
                    rm_interp_last_error(&mut record);
                    assert_eq!(record.name[0], b'y' as c_char);
                    assert_eq!(rm_interp_last_error(core::ptr::null_mut()), 9);
                    let mut again = ZERO; rm_interp_last_error(&mut again); assert_eq!(again, record);
                    assert_eq!($grid(x.as_ptr(), 3, 2), 0);
                    rm_interp_last_error(&mut record); assert_eq!(record, ZERO);
                }
            }
        };
    }
    cases!(double, f64, rm_interp_check_grid, rm_interp_check_values, rm_interp_find_interval, rm_interp_linear_eval, rm_interp_linear_integral, rm_interp_cubic_eval, rm_interp_cubic_integral);
    cases!(single, f32, rm_interp_check_grid_f32, rm_interp_check_values_f32, rm_interp_find_interval_f32, rm_interp_linear_eval_f32, rm_interp_linear_integral_f32, rm_interp_cubic_eval_f32, rm_interp_cubic_integral_f32);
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
const ZERO: RmInterpError = RmInterpError { expected: 0, found: 0, index: 0, status: 0, name: [0; 20], reason: [0; 80] };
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
    for (dst, byte) in out.iter_mut().take(N - 1).zip(s.bytes()) { *dst = byte as c_char; }
}
/// Map a core error to its stable C status.
pub fn error_status(e: &Error) -> i32 {
    match e {
        Error::TooFewPoints { .. } => 1, Error::NotIncreasing { .. } => 2,
        Error::NotFinite { .. } => 3, Error::LengthMismatch { .. } => 4,
        Error::BufferTooShort { .. } => 5, Error::InvalidInput { .. } => 6,
        Error::OutsideGrid => 7, Error::OutOfRange { .. } => 8, _ => 11,
    }
}
/// Convert a core error using the documented record fill rule.
pub fn error_record(e: &Error) -> RmInterpError {
    let mut r = RmInterpError { status: error_status(e), ..ZERO };
    let name = match *e {
        Error::TooFewPoints { name, needed, count } => { r.expected = needed as u64; r.found = count as u64; name }
        Error::NotIncreasing { name, index } | Error::NotFinite { name, index } => { r.index = index as u64; name }
        Error::LengthMismatch { name, expected, got } => { r.expected = expected as u64; r.found = got as u64; name }
        Error::BufferTooShort { name, needed, got } => { r.expected = needed as u64; r.found = got as u64; name }
        Error::InvalidInput { name, reason } => { text(&mut r.reason, reason); name }
        Error::OutOfRange { name } => name, _ => "",
    };
    text(&mut r.name, name); r
}
/// Decode the C outside rule.
pub fn extrapolate_from_code(code: i32) -> Option<Extrapolate> {
    match code { 0 => Some(Extrapolate::Error), 1 => Some(Extrapolate::EndPiece), _ => None }
}
fn finish(r: RmInterpError) -> i32 { LAST.set(r); r.status }
fn null(name: &str) -> i32 {
    let mut r = RmInterpError { status: 9, ..ZERO }; text(&mut r.name, name); finish(r)
}
// Callers uphold the exported functions
