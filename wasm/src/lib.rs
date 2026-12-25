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
    #[test] fn record_layout() {
        assert_eq!(size_of::<RmInterpError>(), 128);
        assert_eq!([core::mem::offset_of!(RmInterpError, expected), core::mem::offset_of!(RmInterpError, found), core::mem::offset_of!(RmInterpError, index), core::mem::offset_of!(RmInterpError, status), core::mem::offset_of!(RmInterpError, name), core::mem::offset_of!(RmInterpError, reason)], [0,8,16,24,28,48]);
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
    #[test] fn count_boundaries() {
        for n in [0, 1, 2, 3, MAX_COUNT - 1, MAX_COUNT] {
            assert_eq!(count(f64::from(n)).unwrap(), usize::try_from(n).unwrap());
        }
        assert_eq!(count(-0.0).unwrap(), 0);
        for exponent in 0..=24 {
            let n = 1_u32 << exponent;
            for n in [n - 1, n, (n + 1).min(MAX_COUNT)] {
                assert_eq!(count(f64::from(n)).unwrap(), usize::try_from(n).unwrap());
            }
            let v = f64::from(n);
            for adjacent in [f64::from_bits(v.to_bits() - 1), f64::from_bits(v.to_bits() + 1)] {
                assert!(matches!(count(adjacent), Err(Fault::BadCall(
                    "count must be an integer from 0 to 16777216"))));
            }
        }
        for v in [-1.0, 0.5, f64::from(MAX_COUNT + 1), f64::MIN_POSITIVE,
            f64::from_bits(1), -f64::from_bits(1), f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
            assert!(matches!(count(v), Err(Fault::BadCall(
                "count must be an integer from 0 to 16777216"))));
        }
    }
    #[test] fn errors_and_reset() {
        let (status, out, _) = invoke::<f64>(5, 0, &[4., 3., 0., 1., 3., 1., 3., 2., 2., 0.5, -1.]);
        assert_eq!(status, 7); assert_eq!(out, Vec::<f64>::new());
        let (status, out, record) = invoke::<f64>(3, 0, &[0.5, 3., 0., 1., 3., 1., f64::NAN, 2.]);
        assert_eq!((status, first_name_byte(&record), record.index), (3, b'y', 1)); assert_eq!(out, Vec::<f64>::new());
        let (status, out, record) = invoke::<f64>(3, 0, &[0.5, 3., 0., 1., 3., 1., 2.]);
        assert_eq!((status, first_name_byte(&record), record.expected, record.found), (4, b'y', 3, 2));
        assert_eq!(out, Vec::<f64>::new());
        for (f, code, a) in [(26, 0, &[][..]), (26, 0, &[]), (3, 2, &[0.5, 3.]),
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
    fn check<T: Float>(f: u32, code: i32, a: &[f64], expected: &[T]) {
        let (status, out, record) = invoke::<T>(f, code, a);
        assert_eq!((status, record), (0, ZERO), "function {f}");
        bits(&out, &expected.iter().copied().map(T::to_f64).collect::<Vec<_>>());
    }
    fn slopes_batch_grid<T: Float>() {
        use ricemath_interp::{akima, batch, bicubic, bilinear, pchip, periodic, spline};
        let xf = [0., 0.5, 2., 3., 4.5];
        let yf = [1., -1., 2., 2., 0.];
        let x = xf.map(T::from_f64); let y = yf.map(T::from_f64);
        let mut d = [T::ZERO; 5]; let mut work = [T::ZERO; 10];
        for code in 0..4 {
            let end = ricemath_interp_capi::end_from_code(code, T::from_f64(0.5), T::from_f64(-1.)).unwrap();
            spline::cubic_spline_slopes(&x, &y, end, &mut work, &mut d).unwrap();
            let mut args = vec![0.5, -1., 5.]; args.extend(xf); args.extend(yf);
            check::<T>(7, code, &args, &d);
        }
        for f in 8..=11 {
            let mut yy = yf; if f == 8 { yy[4] = 1.; }
            let y = yy.map(T::from_f64);
            match f {
                8 => periodic::periodic_spline_slopes(&x, &y, &mut work, &mut d),
                9 => pchip::pchip_slopes(&x, &y, &mut d),
                10 => akima::akima_slopes(&x, &y, &mut d),
                _ => akima::makima_slopes(&x, &y, &mut d),
            }.unwrap();
            let mut args = vec![5.]; args.extend(xf); args.extend(yy);
            check::<T>(f, 99, &args, &d);
        }
        let tf = [-0.5, 0.5, 2., 4.5, 5.]; let targets = tf.map(T::from_f64);
        for f in 12..=13 {
            let mut expected = [T::ZERO; 5];
            let mut args = vec![5.]; args.extend(xf); args.extend(yf);
            if f == 12 {
                let curve = Linear::new(&x, &y, grid::Extrapolate::EndPiece).unwrap();
                batch::linear_values_sorted(&curve, &targets, &mut expected).unwrap();
            } else {
                let curve = PiecewiseCubic::new(&x, &y, &d, grid::Extrapolate::EndPiece).unwrap();
                batch::cubic_values_sorted(&curve, &targets, &mut expected).unwrap();
                args.extend(d.map(T::to_f64));
            }
            args.extend(tf); check::<T>(f, 1, &args, &expected);
        }
        let x2 = [0., 1.].map(T::from_f64); let y2 = [0., 2.].map(T::from_f64);
        let z2 = [2., 8., 1., 7.].map(T::from_f64);
        let expected = bilinear(&x2, &y2, &z2,
            [T::from_f64(0.5), T::ONE], grid::Extrapolate::Error).unwrap();
        bits(&expected.map(T::to_f64), &[4.5, -1., 3.]);
        check::<T>(14, 0, &[0.5, 1., 2., 2., 0., 1., 0., 2., 2., 8., 1., 7.], &expected);
        let xf = [0., 1., 2., 3.]; let yf = [0., 0.5, 2.];
        let zf = [1., -2., 4., 3., 0.5, 7., -1., 2., 9., 5., -3., 6.];
        let x = xf.map(T::from_f64); let y = yf.map(T::from_f64); let z = zf.map(T::from_f64);
        let mut slopes = [T::ZERO; 36]; let mut work = [T::ZERO; 12];
        bicubic::bicubic_slopes(&x, &y, &z, &mut work, &mut slopes).unwrap();
        let mut args = vec![4., 3.]; args.extend(xf); args.extend(yf); args.extend(zf);
        check::<T>(15, 99, &args, &slopes);
        args.splice(..0, [1.5, 1.]); args.extend(slopes.map(T::to_f64));
        let expected = bicubic(&x, &y, &z, &slopes,
            [T::from_f64(1.5), T::ONE], grid::Extrapolate::Error).unwrap();
        check::<T>(16, 0, &args, &expected);
    }
    fn new_errors<T: Float>() {
        let mut a = vec![5., 0., 0.5, 2., 3., 4.5, 1., -1., 2., 2., 0.];
        let (status, out, record) = invoke::<T>(8, 99, &a);
        assert_eq!((status, first_name_byte(&record)), (6, b'y')); assert_eq!(out, Vec::<f64>::new());
        a.extend([0.5, 0.25]);
        for f in [12, 13] {
            let mut args = a.clone(); if f == 13 { args.splice(11..11, [0.; 5]); }
            let (status, out, record) = invoke::<T>(f, 1, &args);
            assert_eq!((status, first_name_byte(&record)), (6, b't')); assert_eq!(out, Vec::<f64>::new());
        }
        let (status, out, record) = invoke::<T>(15, 0, &[2., 3., 0., 1., 0., 1., 2., 1., 2., 3., 4., 5.]);
        assert_eq!((status, first_name_byte(&record), record.expected, record.found), (4, b'z', 6, 5));
        assert_eq!(out, Vec::<f64>::new());
        let (status, out, _) = invoke::<T>(14, 0, &[3., 1., 2., 2., 0., 1., 0., 2., 2., 8., 1., 7.]);
        assert_eq!(status, 7); assert_eq!(out, Vec::<f64>::new());
        let max = f64::from(MAX_COUNT);
        for (f, code, args) in [(7, 4, vec![0.5, -1., 5.]),
            (15, 0, vec![max, max]), (8, 0, vec![max]),
            (15, 0, vec![4096., 2048.]), (16, 0, vec![0., 0., max, max])] {
            let (status, out, record) = invoke::<T>(f, code, &args);
            assert_eq!((status, record.status), (100, 100)); assert_eq!(out, Vec::<f64>::new());
        }
    }
    #[test] fn double_slopes_batch_grid() { slopes_batch_grid::<f64>(); }
    #[test] fn single_slopes_batch_grid() { slopes_batch_grid::<f32>(); }
    #[test] fn double_new_errors() { new_errors::<f64>(); }
    #[test] fn single_new_errors() { new_errors::<f32>(); }
    #[test] fn names_and_version() {
        assert_eq!(status_name(100), c"bad_call");
        assert_eq!(version().to_str().unwrap(), ricemath_interp::VERSION);
<<<<<<< HEAD
        assert_eq!(FUNCTION_NAMES.len(), 46); assert_eq!(FUNCTION_NAMES[5], c"cubic_eval");
        assert_eq!(rm_interp_wasm_function_count(), 46); assert_eq!(rm_interp_wasm_function_name(46), 0);
=======
        assert_eq!(FUNCTION_NAMES.len(), 65); assert_eq!(FUNCTION_NAMES[5], c"cubic_eval");
        assert_eq!(rm_interp_wasm_function_count(), 65); assert_eq!(rm_interp_wasm_function_name(65), 0);
>>>>>>> origin/dev-002
    }
}

use core::{
    cell::RefCell,
    ffi::{CStr, c_char},
};
mod derivs;
mod grids;
use ricemath_interp::{Error, Float, cubic::PiecewiseCubic, grid, linear::Linear};
use ricemath_interp_capi::{error_status, extrapolate_from_code};

/// WebAssembly error record. Start with all fields zero, then set status.
/// `TooFewPoints` sets name, expected=needed, found=count; `NotIncreasing`/`NotFinite` set
/// name and index; `LengthMismatch` sets name, expected, found=got; `BufferTooShort`
/// sets name, expected=needed, found=got; `InvalidInput` sets name and reason;
/// `OutOfRange` sets name; `OutsideGrid` sets only status. Text is truncated to 19/79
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
fn text<const N: usize>(out: &mut [c_char; N], s: &str) {
    for (dst, byte) in out.iter_mut().take(N - 1).zip(s.bytes()) {
        *dst = c_char::from_ne_bytes([byte]);
    }
}
/// Convert a core error using the documented record fill rule.
#[rustfmt::skip]
#[must_use]
pub fn error_record(e: &Error) -> RmInterpError { let mut r = RmInterpError { status: error_status(e), ..ZERO };
    let name = match *e { Error::TooFewPoints { name, needed, count, } => { r.expected = needed as u64;
            r.found = count as u64; name }
        Error::NotIncreasing { name, index } | Error::NotFinite { name, index } => { r.index = index as u64;
            name } Error::LengthMismatch { name, expected, got, } => { r.expected = expected as u64;
            r.found = got as u64; name } Error::BufferTooShort { name, needed, got } => {
            r.expected = needed as u64; r.found = got as u64; name } Error::InvalidInput { name, reason } => {
            text(&mut r.reason, reason); name } Error::OutOfRange { name } => name, _ => "", };
    text(&mut r.name, name); r }

/// Function numbers for the interpolation core.
<<<<<<< HEAD
pub const FUNCTION_NAMES: [&CStr; 46] = [
=======
pub const FUNCTION_NAMES: [&CStr; 65] = [
>>>>>>> origin/dev-002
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
    c"linear_nd",
    c"linear_nd_grad",
    c"linear3",
    c"nearest_nd",
    c"tricubic_slopes",
    c"tricubic",
    c"rbf_fit",
    c"rbf_value",
    c"idw_value",
    c"bspline_basis",
    c"bspline_basis_derivs",
    c"bspline_value",
    c"bspline_derivative",
    c"bspline_integral",
    c"bspline_insert_knot",
    c"bspline_interpolate_knots",
    c"bspline_interpolate",
    c"bspline_interpolate_end",
    c"bspline_least_squares",
    c"smoothing_spline_lambda",
    c"smoothing_spline_sse",
    c"smoothing_spline_gcv",
    c"floater_hormann_weights",
    c"barycentric_rational_eval",
    c"barycentric_rational_derivative",
    c"floater_hormann",
<<<<<<< HEAD
    c"aaa_work_len",
    c"aaa_fit",
    c"aaa_eval",
=======
    c"fd_weights",
    c"fd_weights_all_orders",
    c"fd_stencil_uniform",
    c"derivative_sampled",
    c"derivative_at",
    c"derivative_sampled_u",
    c"derivative_at_u",
    c"noise_gain",
    c"influence_weights_linear",
    c"influence_weights_cubic",
    c"linear_u",
    c"linear_u_cov",
    c"linear_u_xq",
    c"covariance_between_linear",
    c"cubic_u",
    c"cubic_u_cov",
    c"cubic_u_xq",
    c"covariance_between_cubic",
    c"pchip_u",
    c"pchip_u_xq",
    c"akima_u",
    c"akima_u_xq",
>>>>>>> origin/dev-002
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
fn count(v: f64) -> Result<usize, Fault> {
    if (0.0..=f64::from(MAX_COUNT)).contains(&v) && v.trunc().to_bits() == v.to_bits() {
        if v == 0.0 {
            return Ok(0);
        }
        // A nonzero validated count is a normal f64 in [1, 2^24]. Recover
        // its integer significand and shift by 52 minus its unbiased exponent.
        // The shift is in [28, 52], and no fractional bits remain after validation.
        let bits = v.to_bits();
        let significand = (bits & ((1_u64 << 52) - 1)) | (1_u64 << 52);
        let integer = significand >> (1075 - (bits >> 52));
        usize::try_from(integer)
            .map_err(|_| Fault::BadCall("count must be an integer from 0 to 16777216"))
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
    if (17..=25).contains(&function) {
        return grids::call::<T>(function, code, args, out);
    }
    if (7..=16).contains(&function) {
        return call_extra::<T>(function, code, args, out);
    }
    if (26..=38).contains(&function) {
        // The spline functions are numbered 26 to 38 in the call table; the code below counts them from 17.
        return call_splines::<T>(function - 9, code, args, out);
    }
<<<<<<< HEAD
    if (43..=45).contains(&function) {
        return call_aaa::<T>(function, args, out);
=======
    if function == 45 {
        return derivs::stencil(code, args, out);
    }
    if (43..=64).contains(&function) {
        return derivs::call::<T>(function, code, args, out);
>>>>>>> origin/dev-002
    }
    if (39..=42).contains(&function) {
        return call_rational::<T>(function, code, args, out);
    }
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
/// Functions 39 to 42: Floater-Hormann rational interpolation. The header is `d, n` (30),
/// `t, n` (40 and 41) or `t, d, n` (42), then `x`, `y` and `w` as the function needs.
/// The result is the weights (39), or the value or slope.
fn call_rational<T: Float>(
    function: u32,
    code: i32,
    args: &[f64],
    out: &mut Vec<f64>,
) -> Result<(), Fault> {
    use ricemath_interp::rational as r;
    let fixed = if function == 42 { 3 } else { 2 };
    if args.len() < fixed {
        return Err(Fault::BadCall("too few fixed arguments"));
    }
    length(Some(args.len()))?;
    let arg = |i: usize| args.get(i).copied().unwrap_or(0.0);
    let values: Vec<T> = args.iter().skip(fixed).map(|&v| T::from_f64(v)).collect();
    let (x, rest) = take(&values, count(arg(fixed - 1))?);
    let n = x.len();
    let (y, rest) = take(rest, n);
    let t = T::from_f64(arg(0));
    match function {
        39 => {
            // The header is `d, n`, then only `x`: `y` and `w` are not read.
            let mut w = vec![T::ZERO; n];
            r::floater_hormann_weights(x, count(arg(0))?, &mut w)?;
            out.extend(w.into_iter().map(T::to_f64));
        }
        40 | 41 => {
            let w = take(rest, n).0;
            let ext = outside_rule(code)?;
            let v = if function == 40 {
                r::barycentric_rational_eval(x, y, w, t, ext)?
            } else {
                r::barycentric_rational_derivative(x, y, w, t, ext)?
            };
            out.push(v.to_f64());
        }
        _ => {
            let ext = outside_rule(code)?;
            let mut w = vec![T::ZERO; n];
            out.push(r::floater_hormann(x, y, count(arg(1))?, &mut w, t, ext)?.to_f64());
        }
    }
    Ok(())
}
/// Functions 43 to 45: AAA rational approximation. The header is `n, max_degree` (43),
/// `tolerance, max_degree, n` (44, then `z` and `f`) or `x` (45, then the `3 m` numbers of a fit).
/// The result is the length of `work` (43), the `3 m` numbers of the fit (44) or the value (45).
fn call_aaa<T: Float>(function: u32, args: &[f64], out: &mut Vec<f64>) -> Result<(), Fault> {
    use ricemath_interp::aaa;
    let fixed = match function {
        43 => 2,
        44 => 3,
        _ => 1,
    };
    if args.len() < fixed {
        return Err(Fault::BadCall("too few fixed arguments"));
    }
    length(Some(args.len()))?;
    let arg = |i: usize| args.get(i).copied().unwrap_or(0.0);
    let values: Vec<T> = args.iter().skip(fixed).map(|&v| T::from_f64(v)).collect();
    match function {
        43 => out.push(f64::from(
            u32::try_from(aaa::aaa_work_len(count(arg(0))?, count(arg(1))?)).unwrap_or(u32::MAX),
        )),
        44 => {
            let max_degree = count(arg(1))?;
            let (z, rest) = take(&values, count(arg(2))?);
            let f = take(rest, z.len()).0;
            let mut res = vec![T::ZERO; 3 * max_degree.min(60)];
            let mut work = vec![T::ZERO; aaa::aaa_work_len(z.len(), max_degree.min(60))];
            let m = aaa::aaa_fit(z, f, T::from_f64(arg(0)), max_degree, &mut res, &mut work)?;
            out.extend(res.into_iter().take(3 * m).map(T::to_f64));
        }
        _ => out.push(aaa::aaa_eval(&values, T::from_f64(arg(0)))?.to_f64()),
    }
    Ok(())
}
fn length(n: Option<usize>) -> Result<usize, Fault> {
    n.filter(|&n| n <= 16_777_216)
        .ok_or(Fault::BadCall("length exceeds 16777216 values"))
}
fn take<T>(values: &[T], n: usize) -> (&[T], &[T]) {
    values.split_at(n.min(values.len()))
}
fn call_extra<T: Float>(
    function: u32,
    code: i32,
    args: &[f64],
    out: &mut Vec<f64>,
) -> Result<(), Fault> {
    let fixed = match function {
        7 => 3,
        8..=13 => 1,
        15 => 2,
        _ => 4,
    };
    if args.len() < fixed {
        return Err(Fault::BadCall("too few fixed arguments"));
    }
    length(Some(args.len()))?;
    let arg = |i: usize| args.get(i).copied().unwrap_or(0.0);
    let nx = count(arg(if function >= 14 { fixed - 2 } else { fixed - 1 }))?;
    let ny = if function >= 14 {
        count(arg(fixed - 1))?
    } else {
        0
    };
    let nodes = if function >= 14 {
        length(nx.checked_mul(ny))?
    } else {
        nx
    };
    let slopes_len = if function >= 15 {
        length(nodes.checked_mul(3))?
    } else {
        nodes
    };
    let work_len = match function {
        7 => nx,
        8 => length(nx.checked_add(nx))?,
        15 => length(nx.max(ny).checked_mul(3))?,
        _ => 0,
    };
    let head = [T::from_f64(arg(0)), T::from_f64(arg(1))];
    let values: Vec<T> = args.iter().skip(fixed).map(|&v| T::from_f64(v)).collect();
    let (x, rest) = take(&values, nx);
    if function <= 11 {
        let mut work = vec![T::ZERO; work_len];
        call_slopes(function, code, head, (x, rest), &mut work, out)
    } else if function <= 13 {
        call_batch(function, code, (x, rest), out)
    } else if function == 15 {
        let (y, z) = take(rest, ny);
        let mut slopes = vec![T::ZERO; slopes_len];
        let mut work = vec![T::ZERO; work_len];
        ricemath_interp::bicubic::bicubic_slopes(x, y, z, &mut work, &mut slopes)?;
        out.extend(slopes.into_iter().map(T::to_f64));
        Ok(())
    } else {
        let (y, rest) = take(rest, ny);
        let ext = outside_rule(code)?;
        let result = if function == 14 {
            ricemath_interp::bilinear::bilinear(x, y, rest, head, ext)?
        } else {
            let (z, slopes) = take(rest, nodes);
            ricemath_interp::bicubic::bicubic(x, y, z, slopes, head, ext)?
        };
        out.extend(result.map(T::to_f64));
        Ok(())
    }
}
/// Functions 17 to 29: B-splines and smoothing splines. A header of counts, then the lists.
/// The result is `[span, values]` for the basis, the curve values, `t_out, c_out`, `t, c` or `c`
/// for the fits, and `fit, slopes, lambda, edf, sse` for the smoothing splines.
fn call_splines<T: Float>(
    function: u32,
    code: i32,
    args: &[f64],
    out: &mut Vec<f64>,
) -> Result<(), Fault> {
    use ricemath_interp::bspline as b;
    let fixed = match function {
        17 | 19 | 22 | 23 | 25 | 26 | 27 | 28 => 3,
        18 | 20 | 21 => 4,
        _ => 2,
    };
    if args.len() < fixed {
        return Err(Fault::BadCall("too few fixed arguments"));
    }
    length(Some(args.len()))?;
    let arg = |i: usize| args.get(i).copied().unwrap_or(0.0);
    let values: Vec<T> = args.iter().skip(fixed).map(|&v| T::from_f64(v)).collect();
    let real = |i: usize| T::from_f64(arg(i));
    if function >= 27 {
        return call_smoothing(function, args, &values, out);
    }
    let k = count(arg(0))?;
    let ksize = k.min(8);
    let nt = |i: usize| count(arg(i));
    match function {
        17 | 18 => {
            let order = if function == 18 { nt(2)?.min(8) } else { 0 };
            let (t, _) = take(&values, nt(fixed - 1)?);
            let mut row = vec![T::ZERO; length((order + 1).checked_mul(ksize + 1))?];
            let span = if function == 17 {
                b::bspline_basis(t, k, real(1), &mut row)?
            } else {
                b::bspline_basis_derivs(t, k, real(1), count(arg(2))?, &mut row)?
            };
            out.push(index_f64(span));
            out.extend(row.into_iter().map(T::to_f64));
        }
        19..=22 => {
            let (t, c) = take(&values, nt(fixed - 1)?);
            let ext = if function == 20 {
                outside_rule(code)?
            } else {
                grid::Extrapolate::Error
            };
            match function {
                19 => out.push(b::bspline_value(t, c, k, real(1))?.to_f64()),
                20 => {
                    out.push(b::bspline_derivative(t, c, k, real(1), nt(2)?, ext)?.to_f64());
                }
                21 => out.push(b::bspline_integral(t, c, k, real(1), real(2))?.to_f64()),
                _ => {
                    let mut t_out = vec![T::ZERO; length(t.len().checked_add(1))?];
                    let mut c_out = vec![T::ZERO; length(c.len().checked_add(1))?];
                    b::bspline_insert_knot(t, c, k, real(1), &mut t_out, &mut c_out)?;
                    out.extend(t_out.into_iter().chain(c_out).map(T::to_f64));
                }
            }
        }
        23 | 26 => {
            let (t, rest) = take(&values, nt(1)?);
            let nx = nt(2)?;
            let (x, rest) = take(rest, nx);
            let (y, _) = take(rest, nx);
            let n_coef = t.len().saturating_sub(k + 1);
            let mut c = vec![T::ZERO; n_coef];
            let mut work = vec![T::ZERO; length(n_coef.checked_mul(3 * ksize + 2))?];
            if function == 23 {
                b::bspline_interpolate_knots(t, x, y, k, &mut c, &mut work)?;
            } else {
                b::bspline_least_squares(t, x, y, k, &mut c, &mut work)?;
            }
            out.extend(c.into_iter().map(T::to_f64));
        }
        _ => {
            let side = if function == 25 { nt(2)? } else { 0 };
            let end_code = if function == 24 { 0 } else { code };
            call_interpolate(k, (nt(1)?, side), end_code, &values, out)?;
        }
    }
    Ok(())
}
/// Functions 24 and 25: interpolation with knots from the data; `sizes` is `(nx, side)`.
fn call_interpolate<T: Float>(
    k: usize,
    (nx, side): (usize, usize),
    code: i32,
    values: &[T],
    out: &mut Vec<f64>,
) -> Result<(), Fault> {
    use ricemath_interp::bspline as b;
    let ksize = k.min(8);
    let (x, rest) = take(values, nx);
    let (y, rest) = take(rest, nx);
    let (left, rest) = take(rest, side);
    let (right, _) = take(rest, side);
    let end = match code {
        0 => b::BsplineEnd::NotAKnot,
        1 => b::BsplineEnd::Natural,
        2 => b::BsplineEnd::Clamped { left, right },
        _ => return Err(Fault::BadCall("end kind must be from 0 to 2")),
    };
    let n_coef = if code == 0 {
        nx
    } else {
        length(nx.checked_add(ksize.max(1) - 1))?
    };
    let mut t = vec![T::ZERO; length(n_coef.checked_add(ksize + 1))?];
    let mut c = vec![T::ZERO; n_coef];
    let mut work = vec![T::ZERO; length(n_coef.checked_mul(3 * ksize + 2))?];
    b::bspline_interpolate_end(x, y, k, end, &mut t, &mut c, &mut work)?;
    out.extend(t.into_iter().chain(c).map(T::to_f64));
    Ok(())
}
/// Functions 27 to 29: the smoothing splines; `values` is the argument list after the header.
fn call_smoothing<T: Float>(
    function: u32,
    args: &[f64],
    values: &[T],
    out: &mut Vec<f64>,
) -> Result<(), Fault> {
    use ricemath_interp::smoothing as s;
    let arg = |i: usize| args.get(i).copied().unwrap_or(0.0);
    let (lead, n, nw) = if function == 29 {
        (0.0, arg(0), arg(1))
    } else {
        (arg(0), arg(1), arg(2))
    };
    let (n, nw) = (count(n)?, count(nw)?);
    let (x, rest) = take(values, n);
    let (y, rest) = take(rest, n);
    let w = (nw > 0).then(|| take(rest, nw).0);
    let (mut fit, mut slopes) = (vec![T::ZERO; n], vec![T::ZERO; n]);
    let mut work = vec![T::ZERO; length(n.checked_mul(7))?];
    let lead = T::from_f64(lead);
    let r = match function {
        27 => s::smoothing_spline_lambda(x, y, w, lead, &mut fit, &mut slopes, &mut work)?,
        28 => s::smoothing_spline_sse(x, y, w, lead, &mut fit, &mut slopes, &mut work)?,
        _ => s::smoothing_spline_gcv(x, y, w, &mut fit, &mut slopes, &mut work)?,
    };
    out.extend(fit.into_iter().chain(slopes).map(T::to_f64));
    out.extend([r.lambda(), r.edf(), r.sse()].map(T::to_f64));
    Ok(())
}
fn outside_rule(code: i32) -> Result<grid::Extrapolate, Fault> {
    extrapolate_from_code(code).ok_or(Fault::BadCall("outside rule must be 0 or 1"))
}
/// Functions 7 to 11: slopes from the nodes.
fn call_slopes<T: Float>(
    function: u32,
    code: i32,
    ends: [T; 2],
    (x, rest): (&[T], &[T]),
    work: &mut [T],
    out: &mut Vec<f64>,
) -> Result<(), Fault> {
    let mut d = vec![T::ZERO; x.len()];
    match function {
        7 => {
            let [first, last] = ends;
            let end = ricemath_interp_capi::end_from_code(code, first, last)
                .ok_or(Fault::BadCall("end kind must be from 0 to 3"))?;
            ricemath_interp::spline::cubic_spline_slopes(x, rest, end, work, &mut d)?;
        }
        8 => ricemath_interp::periodic::periodic_spline_slopes(x, rest, work, &mut d)?,
        9 => ricemath_interp::pchip::pchip_slopes(x, rest, &mut d)?,
        10 => ricemath_interp::akima::akima_slopes(x, rest, &mut d)?,
        _ => ricemath_interp::akima::makima_slopes(x, rest, &mut d)?,
    }
    out.extend(d.into_iter().map(T::to_f64));
    Ok(())
}
/// Functions 12 and 13: values at a sorted list of targets.
fn call_batch<T: Float>(
    function: u32,
    code: i32,
    (x, rest): (&[T], &[T]),
    out: &mut Vec<f64>,
) -> Result<(), Fault> {
    let ext = outside_rule(code)?;
    let (y, rest) = take(rest, x.len());
    let result = if function == 12 {
        let curve = Linear::new(x, y, ext)?;
        let mut result = vec![T::ZERO; rest.len()];
        ricemath_interp::batch::linear_values_sorted(&curve, rest, &mut result)?;
        result
    } else {
        let (d, t) = take(rest, x.len());
        let curve = PiecewiseCubic::new(x, y, d, ext)?;
        let mut result = vec![T::ZERO; t.len()];
        ricemath_interp::batch::cubic_values_sorted(&curve, t, &mut result)?;
        result
    };
    out.extend(result.into_iter().map(T::to_f64));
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
