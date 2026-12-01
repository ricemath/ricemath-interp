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
            for t in [0.5, 2.5, 0.5000000001] {
                let q = T::from_f64(t);
                for (f, expected) in [(2, vec![ricemath_interp::grid::find_interval(&x, q) as f64]),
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
        assert_eq!(status, 7); assert!(out.is_empty());
        let (status, out, record) = invoke::<f64>(3, 0, &[0.5, 3., 0., 1., 3., 1., f64::NAN, 2.]);
        assert_eq!((status, record.name[0] as u8, record.index), (3, b'y', 1)); assert!(out.is_empty());
        let (status, out, record) = invoke::<f64>(3, 0, &[0.5, 3., 0., 1., 3., 1., 2.]);
        assert_eq!((status, record.name[0] as u8, record.expected, record.found), (4, b'y', 3, 2));
        assert!(out.is_empty());
        for (f, code, a) in [(17, 0, &[][..]), (7, 0, &[]), (3, 2, &[0.5, 3.]),
            (3, 0, &[0.5, 1.5]), (5, 0, &[]), (0, 0, &[-1.]), (0, 0, &[16777217.]),
            (0, 0, &[f64::NAN]), (0, 0, &[f64::INFINITY])] {
            let (status, out, record) = invoke::<f64>(f, code, a);
            assert_eq!((status, record.status), (100, 100)); assert!(out.is_empty());
            assert_ne!(record.reason[0], 0); assert_eq!(record.reason[79], 0);
        }
        for (f, a, expected) in [(0, &[2., 0., 1., 3.][..], 0), (1, &[1., 3., 2.], 0),
            (0, &[2., 0., 1., 1.], 2), (1, &[0., 1., 1.], 0), (1, &[0., f64::NAN, 1.], 3)] {
            let (status, out, _) = invoke::<f64>(f, 99, a);
            assert_eq!(status, expected); assert!(out.is_empty());
        }
        assert_eq!(invoke::<f64>(1, 0, &[]).2, ZERO);
        assert!(args_ptr(16777217).is_null());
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
