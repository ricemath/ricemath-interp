//! WebAssembly call ABI. One instance is for one thread; a Rust panic is a trap.
//! The module allocates its argument and result lists.

#[cfg(test)]
#[rustfmt::skip]
mod tests {
    use super::*;
    use ricemath_interp::{linear::Linear, cubic::PiecewiseCubic};
    fn invoke<T: Float>(function: u32, code: i32, args: &[f64]) -> (i32, Vec<f64>, RmInterpError) {
        STATE.with_borrow_mut(|s| { s.0 = args.to_vec(); s.1 = vec![99.0]; });
        let status = run::<T>(function, code);
        STATE.with_borrow(|s| (status, s.1.clone(), s.2))
    }
    fn first_name_byte(record: &RmInterpError) -> u8 { u8::try_from(record.name[0]).unwrap() }
    fn bits(actual: &[f64], expected: &[f64]) {
        assert_eq!(actual.iter().map(|x| x.to_bits()).collect::<Vec<_>>(),
                   expected.iter().map(|x| x.to_bits()).collect::<Vec<_>>());
    }
    fn curves<T: Float>() {
        let x = [0.0, 1.0, 3.0].map(T::from_f64);
        let y = [1.0, 3.0, 2.0].map(T::from_f64);
        let d = [2.0, 0.5, -1.0].map(T::from_f64);
        for code in 0..=1 {
            let ext = extrapolate_from_code(code).unwrap();
            let l = Linear::new(&x, &y, ext).unwrap();
            let c = PiecewiseCubic::new(&x, &y, &d, ext).unwrap();
            for t in [0.5, 2.5, 0.500_000_000_1] {
                let q = T::from_f64(t);
                for (f, expected) in [(2, vec![index_f64(grid::find_interval(&x, q))]),
                    (3, l.eval(q).unwrap().map(T::to_f64).to_vec()),
                    (5, c.eval(q).unwrap().map(T::to_f64).to_vec())] {
                    let mut a = vec![t];
                    if f != 2 { a.push(3.0); }
                    a.extend([0.0, 1.0, 3.0]);
                    if f != 2 { a.extend([1.0, 3.0, 2.0]); }
                    if f == 5 { a.extend([2.0, 0.5, -1.0]); }
                    let (status, out, record) = invoke::<T>(f, code, &a);
                    assert_eq!((status, record), (0, ZERO)); bits(&out, &expected);
                    let mut safe = vec![]; call::<T>(f, code, &a, &mut safe).unwrap(); bits(&safe, &expected);
                }
            }
            for (f, expected) in [(4, l.integral(T::ZERO, T::from_f64(3.0)).unwrap()),
                                  (6, c.integral(T::ZERO, T::from_f64(3.0)).unwrap())] {
                let mut a = vec![0.0, 3.0, 3.0, 0.0, 1.0, 3.0, 1.0, 3.0, 2.0];
                if f == 6 { a.extend([2.0, 0.5, -1.0]); }
                let (status, out, _) = invoke::<T>(f, code, &a);
                assert_eq!(status, 0); bits(&out, &[expected.to_f64()]);
            }
        }
    }
    #[test] fn double_curves() { curves::<f64>(); }
    #[test] fn single_curves() { curves::<f32>(); }
    #[test] fn errors_and_reset() {
        let (status, out, _) = invoke::<f64>(5, 0, &[4., 3., 0., 1., 3., 1., 3., 2., 2., 0.5, -1.]);
        assert_eq!(status, 7); assert_eq!(out, Vec::<f64>::new());
        let (status, out, record) = invoke::<f64>(3, 0, &[0.5, 3., 0., 1., 3., 1., f64::NAN, 2.]);
        assert_eq!((status, first_name_byte(&record), record.index), (3, b'y', 1)); assert_eq!(out, Vec::<f64>::new());
        let (status, out, record) = invoke::<f64>(3, 0, &[0.5, 3., 0., 1., 3., 1., 2.]);
        assert_eq!((status, first_name_byte(&record), record.expected, record.found), (4, b'y', 3, 2));
        assert_eq!(out, Vec::<f64>::new());
        for (f, code, a) in [(17, 0, &[][..]), (7, 0, &[]), (3, 2, &[0.5, 3.]),
            (3, 0, &[0.5, 1.5]), (5, 0, &[]), (0, 0, &[-1.]), (0, 0, &[f64::from(MAX_COUNT + 1)]),
            (0, 0, &[f64::NAN]), (0, 0, &[f64::INFINITY])] {
            let (status, out, record) = invoke::<f64>(f, code, a);
            assert_eq!((status, record.status), (100, 100)); assert_eq!(out, Vec::<f64>::new());
            assert_ne!(record.reason[0], 0); assert_eq!(record.reason[79], 0);
        }
        for (f, a, expected) in [(0, &[2., 0., 1., 3.][..], 0), (1, &[1., 3., 2.], 0),
            (0, &[2., 0., 1., 1.], 2), (1, &[0., 1., 1.], 0), (1, &[0., f64::NAN, 1.], 3)] {
            let (status, out, _) = invoke::<f64>(f, 99, a);
            assert_eq!(status, expected); assert_eq!(out, Vec::<f64>::new());
        }
        assert_eq!(invoke::<f64>(1, 0, &[]).2, ZERO);
        assert!(args_ptr(MAX_COUNT + 1).is_null());
        let p = args_ptr(3); assert!(!p.is_null());
        STATE.with_borrow(|s| assert_eq!(s.0, [0.; 3]));
    }
    #[test] fn names_and_version() {
        assert_eq!(status_name(100), c"bad_call");
        assert_eq!(version().to_str().unwrap(), ricemath_interp::VERSION);
        assert_eq!(FUNCTION_NAMES.len(), 17); assert_eq!(FUNCTION_NAMES[5], c"cubic_eval");
        assert_eq!(rm_interp_wasm_function_count(), 17); assert_eq!(rm_interp_wasm_function_name(17), 0);
    }
}

use core::{
    cell::RefCell,
    ffi::{CStr, c_char},
};
use ricemath_interp::{Error, Float, cubic::PiecewiseCubic, grid, linear::Linear};
use ricemath_interp_capi::{RmInterpError, error_record, error_status, extrapolate_from_code};

/// Function numbers, including the reserved functions of part 2.
pub const FUNCTION_NAMES: [&CStr; 17] = [
    c"check_grid",
    c"check_values",
    c"find_interval",
    c"linear_eval",
    c"linear_integral",
    c"cubic_eval",
    c"cubic_integral",
    c"cubic_spline_slopes",
    c"periodic_spline_slopes",
    c"pchip_slopes",
    c"akima_slopes",
    c"makima_slopes",
    c"linear_values_sorted",
    c"cubic_values_sorted",
    c"bilinear",
    c"bicubic_slopes",
    c"bicubic",
];
/// Invalid function, outside rule, count or argument header.
pub const RM_INTERP_WASM_BAD_CALL: i32 = 100;
/// A malformed call or an error returned by the interpolation core.
#[derive(Debug)]
pub enum Fault {
    /// Invalid call shape, with its reason.
    BadCall(&'static str),
    /// Core validation or calculation error.
    Core(Error),
}
impl From<Error> for Fault {
    fn from(e: Error) -> Self {
        Self::Core(e)
    }
}
/// Largest accepted count and argument-list length.
const MAX_COUNT: u32 = 16_777_216;
fn index_f64(i: usize) -> f64 {
    f64::from(u32::try_from(i).unwrap_or(u32::MAX))
}
fn addr<T>(p: *const T) -> u32 {
    u32::try_from(p as usize).unwrap_or(0)
}
fn len_u32(n: usize) -> u32 {
    u32::try_from(n).unwrap_or(u32::MAX)
}
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "lint standard v1 baseline: range and integrality are checked first, refactory clears it"
)]
fn count(v: f64) -> Result<usize, Fault> {
    if (0.0..=f64::from(MAX_COUNT)).contains(&v) && v.trunc().to_bits() == v.to_bits() {
        Ok(v as usize)
    } else {
        Err(Fault::BadCall(
            "count must be an integer from 0 to 16777216",
        ))
    }
}
/// Dispatch a numbered call through the core, converting each float input to `T`.
/// Results are replaced on success and cleared on error.
/// # Errors
/// Returns `BadCall` for unsupported calls or malformed headers, otherwise `Core`.
pub fn call<T: Float>(
    function: u32,
    code: i32,
    args: &[f64],
    out: &mut Vec<f64>,
) -> Result<(), Fault> {
    out.clear();
    let fixed = match function {
        0 | 2 => 1,
        1 => 0,
        3 | 5 => 2,
        4 | 6 => 3,
        _ => return Err(Fault::BadCall("unsupported function")),
    };
    if args.len() < fixed {
        return Err(Fault::BadCall("too few fixed arguments"));
    }
    let (head, tail) = args.split_at(fixed);
    let arg = |i: usize| head.get(i).copied().unwrap_or(0.0);
    let values: Vec<T> = tail.iter().map(|&v| T::from_f64(v)).collect();
    match function {
        0 => grid::check_grid("x", &values, count(arg(0))?)?,
        1 => grid::check_values("y", &values, values.len())?,
        2 => {
            grid::check_grid("x", &values, 2)?;
            out.push(index_f64(grid::find_interval(&values, T::from_f64(arg(0)))));
        }
        _ => {
            let ext =
                extrapolate_from_code(code).ok_or(Fault::BadCall("outside rule must be 0 or 1"))?;
            let n = count(arg(fixed - 1))?;
            let (x, rest) = values.split_at(n.min(values.len()));
            let a = T::from_f64(arg(0));
            if function <= 4 {
                let curve = Linear::new(x, rest, ext)?;
                if function == 3 {
                    out.extend(curve.eval(a)?.map(T::to_f64));
                } else {
                    out.push(curve.integral(a, T::from_f64(arg(1)))?.to_f64());
                }
            } else {
                let (y, d) = rest.split_at(n.min(rest.len()));
                let curve = PiecewiseCubic::new(x, y, d, ext)?;
                if function == 5 {
                    out.extend(curve.eval(a)?.map(T::to_f64));
                } else {
                    out.push(curve.integral(a, T::from_f64(arg(1)))?.to_f64());
                }
            }
        }
    }
    Ok(())
}
const ZERO: RmInterpError = RmInterpError {
    expected: 0,
    found: 0,
    index: 0,
    status: 0,
    name: [0; 20],
    reason: [0; 80],
};
std::thread_local! {
    static STATE: RefCell<(Vec<f64>, Vec<f64>, RmInterpError)> = const {
        RefCell::new((Vec::new(), Vec::new(), ZERO))
    };
}
fn args_ptr(count: u32) -> *mut f64 {
    if count > MAX_COUNT {
        return core::ptr::null_mut();
    }
    STATE.with_borrow_mut(|s| {
        s.0.clear();
        s.0.resize(count as usize, 0.0);
        s.0.as_mut_ptr()
    })
}
fn run<T: Float>(function: u32, code: i32) -> i32 {
    STATE.with_borrow_mut(|s| {
        let (args, out, record) = s;
        *record = match call::<T>(function, code, args, out) {
            Ok(()) => ZERO,
            Err(Fault::Core(e)) => {
                let mut r = error_record(&e);
                r.status = error_status(&e);
                r
            }
            Err(Fault::BadCall(reason)) => {
                let mut r = RmInterpError {
                    status: RM_INTERP_WASM_BAD_CALL,
                    ..ZERO
                };
                for (dst, byte) in r.reason.iter_mut().take(79).zip(reason.bytes()) {
                    *dst = c_char::try_from(byte).unwrap_or(0);
                }
                r
            }
        };
        if record.status != 0 {
            out.clear();
        }
        record.status
    })
}
fn status_name(status: i32) -> &'static CStr {
    if status == RM_INTERP_WASM_BAD_CALL {
        return c"bad_call";
    }
    // SAFETY: the C helper has no preconditions.
    let text = unsafe { ricemath_interp_capi::rm_interp_status_name(status) };
    // SAFETY: the helper returns static NUL-terminated text.
    unsafe { CStr::from_ptr(text) }
}
fn version() -> &'static CStr {
    // SAFETY: the C helper has no preconditions.
    let text = unsafe { ricemath_interp_capi::rm_interp_version() };
    // SAFETY: the helper returns static NUL-terminated text.
    unsafe { CStr::from_ptr(text) }
}
macro_rules! exports {
    ($($(#[$doc:meta])* fn $name:ident($($arg:ident: $ty:ty),*) -> $ret:ty $body:block)*) => {$(
        $(#[$doc])*
        // SAFETY: each symbol is unique and exposes the documented WebAssembly ABI.
        #[unsafe(no_mangle)]
        pub extern "C" fn $name($($arg: $ty),*) -> $ret $body
    )*};
}
exports! {
    /// Allocate and zero the argument list; return its address, or 0 for an excessive count.
    fn rm_interp_wasm_args(count: u32) -> u32 { addr(args_ptr(count)) }
    /// Execute a call in double precision.
    fn rm_interp_wasm_call(function: u32, code: i32) -> i32 { run::<f64>(function, code) }
    /// Execute a call with float inputs rounded to single precision.
    fn rm_interp_wasm_call_f32(function: u32, code: i32) -> i32 { run::<f32>(function, code) }
    /// Address of the current f64 result list.
    fn rm_interp_wasm_result_ptr() -> u32 { STATE.with_borrow(|s| addr(s.1.as_ptr())) }
    /// Number of f64 results.
    fn rm_interp_wasm_result_len() -> u32 { STATE.with_borrow(|s| len_u32(s.1.len())) }
    /// Address of the current 128-byte error record.
    fn rm_interp_wasm_error_ptr() -> u32 { STATE.with_borrow(|s| addr(core::ptr::from_ref(&s.2))) }
    /// Number of assigned function numbers, including reserved calls.
    fn rm_interp_wasm_function_count() -> u32 { len_u32(FUNCTION_NAMES.len()) }
    /// Address of a static NUL-terminated function name; 0 for an invalid number.
    fn rm_interp_wasm_function_name(function: u32) -> u32 {
        FUNCTION_NAMES.get(function as usize).map_or(0, |s| addr(s.as_ptr()))
    }
    /// Address of a static NUL-terminated status name.
    fn rm_interp_wasm_status_name(status: i32) -> u32 { addr(status_name(status).as_ptr()) }
    /// Address of the static NUL-terminated core version.
    fn rm_interp_wasm_version() -> u32 { addr(version().as_ptr()) }
}
