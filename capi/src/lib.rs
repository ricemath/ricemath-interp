//! C ABI for checked interpolation with caller-owned buffers.
#[rustfmt::skip]
#[cfg(test)]
mod tests { use super::*; use core::ffi::CStr;
    #[test]
    fn detail_layout() {
        use core::mem::offset_of;
        assert_eq!(size_of::<RmInterpErrorDetail>(), 208);
        assert_eq!([
            offset_of!(RmInterpErrorDetail, code), offset_of!(RmInterpErrorDetail, set),
            offset_of!(RmInterpErrorDetail, expected), offset_of!(RmInterpErrorDetail, found),
            offset_of!(RmInterpErrorDetail, index), offset_of!(RmInterpErrorDetail, expected_value),
            offset_of!(RmInterpErrorDetail, found_value), offset_of!(RmInterpErrorDetail, field),
            offset_of!(RmInterpErrorDetail, reason),
        ], [0, 4, 8, 16, 24, 32, 40, 48, 80]);
    }
    fn assert_detail_text<const N: usize>(text: [c_char; N], expected: &str) {
        let bytes = text.map(|b| u8::from_ne_bytes(b.to_ne_bytes()));
        let c = CStr::from_bytes_until_nul(&bytes).unwrap();
        assert_eq!(c.to_str().unwrap(), expected);
        assert!(bytes.iter().skip(expected.len()).all(|&b| b == 0));
    }
    #[test]
    fn detail_core_errors() {
        let cases = [
            (Error::NotIncreasing { name: "x", index: 1 }, 258, "x", "", 0, 0, 1, 4),
            (Error::NotFinite { name: "y", index: 0 }, 259, "y", "", 0, 0, 0, 4),
            (Error::TooFewPoints { name: "x", count: 1, needed: 2 }, 257, "x", "", 2, 1, 0, 3),
            (Error::LengthMismatch { name: "d", expected: 4, got: 3 }, 4, "d", "", 4, 3, 0, 3),
            (Error::BufferTooShort { name: "out", needed: 5, got: 2 }, 5, "out", "", 5, 2, 0, 3),
            (Error::InvalidInput { name: "end", reason: "kind must be 0 to 3" }, 1030, "end", "kind must be 0 to 3", 0, 0, 0, 0),
            (Error::OutOfRange { name: "d" }, 8, "d", "", 0, 0, 0, 0),
            (Error::OutsideGrid, 7, "", "", 0, 0, 0, 0),
            (Error::InvalidInput { name: "p", reason: "must be finite" }, 774, "p", "must be finite", 0, 0, 0, 0),
        ];
        for (error, code, field, reason, expected, found, index, set) in cases {
            let fault = fault_of(&error, code);
            assert_eq!(fault, fault_of(&error, code));
            let detail = fault.detail();
            assert_eq!(detail.code, code);
            assert_eq!((detail.expected, detail.found, detail.index, detail.set), (expected, found, index, set));
            assert_eq!(detail.expected_value.to_bits(), 0);
            assert_eq!(detail.found_value.to_bits(), 0);
            assert_detail_text(detail.field, field);
            assert_detail_text(detail.reason, reason);
        }
        assert_eq!([RM_INTERP_DETAIL_EXPECTED, RM_INTERP_DETAIL_FOUND, RM_INTERP_DETAIL_INDEX,
            RM_INTERP_DETAIL_EXPECTED_VALUE, RM_INTERP_DETAIL_FOUND_VALUE], [1, 2, 4, 8, 16]);
    }
    #[test]
    fn detail_text_boundaries() {
        const ASCII_31: &str = "1234567890123456789012345678901";
        const ASCII_32: &str = "12345678901234567890123456789012";
        const ASCII_40: &str = "1234567890123456789012345678901234567890";
        const UTF8: &str = "123456789012345678901234567890é";
        const LONG_REASON: &str = concat!(
            "12345678901234567890123456789012345678901234567890",
            "12345678901234567890123456789012345678901234567890",
            "123456789012345678901234567890");
        const CUT_REASON: &str = concat!(
            "12345678901234567890123456789012345678901234567890",
            "12345678901234567890123456789012345678901234567890",
            "123456789012345678901234567");
        for (field, expected) in [(ASCII_31, ASCII_31), (ASCII_32, ASCII_31),
            (ASCII_40, ASCII_31), (UTF8, "123456789012345678901234567890")] {
            let detail = fault_of(&Error::InvalidInput { name: field, reason: LONG_REASON }, 6).detail();
            assert_eq!(detail.code, 6);
            assert_eq!(detail.set, 0);
            assert_detail_text(detail.field, expected);
            assert_detail_text(detail.reason, CUT_REASON);
        }
    }
    fn dirty_detail() -> RmInterpErrorDetail {
        RmInterpErrorDetail { code: -1, set: u32::MAX, expected: 99, found: 99, index: 99,
            expected_value: 99., found_value: 99., field: [1; 32], reason: [1; 128] }
    }
    macro_rules! detail_cases {
        ($test:ident, $t:ty, $grid:ident, $values:ident, $cs:ident, $eval:ident, $bl:ident) => {
            #[test] fn $test() {
                let x: [$t; 4] = [0., 1., 2., 3.];
                let mut work = [0.; 4]; let mut d = [99.; 4]; let mut out = [99.; 3];
                let mut c = RmInterpCurve { x: x.as_ptr(), y: x.as_ptr(), d: x.as_ptr(), n: 4, extrapolate: 0 };
                let g = RmInterpGrid2 { x: x.as_ptr(), nx: 2, y: x.as_ptr(), ny: 2, z: x.as_ptr() };
                let end = RmInterpEnd { kind: 9, left: 0., right: 0. };
                for case in 0..8 {
                    let mut detail = dirty_detail();
                    let (code, field, reason, index, set) = match case {
                        0 => (258, "x", "", 1, 4), 1 => (259, "y", "", 0, 4),
                        2 => (1030, "end", "kind must be 0 to 3", 0, 0),
                        3 => (1289, "work", "the pointer is null", 0, 0),
                        4 => (518, "t", "must be finite", 0, 0),
                        5 => (262, "extrapolate", "must be 0 (error) or 1 (end piece)", 0, 0),
                        6 => (7, "", "", 0, 0), _ => (774, "p", "must be finite", 0, 0),
                    };
                    for details in [core::ptr::from_mut(&mut detail), core::ptr::null_mut()] {
                        c.extrapolate = if case == 5 { 5 } else { 0 };
                        let got = match case {
                            // SAFETY: input has two live elements; details is null or exclusive storage.
                            0 => unsafe { $grid([0., 0.].as_ptr(), 2, 2, details) },
                            // SAFETY: input has one live element; details is null or exclusive storage.
                            1 => unsafe { $values([<$t>::NAN].as_ptr(), 1, details) },
                            // SAFETY: arrays have four elements and writable storage is disjoint.
                            2 => unsafe { $cs(x.as_ptr(), x.as_ptr(), 4, end, work.as_mut_ptr(), d.as_mut_ptr(), details) },
                            // SAFETY: null work is rejected; other arrays and details meet their contracts.
                            3 => unsafe { $cs(x.as_ptr(), x.as_ptr(), 4, end, core::ptr::null_mut(), d.as_mut_ptr(), details) },
                            // SAFETY: descriptor is live and out has three disjoint writable elements.
                            4 => unsafe { $eval(&c, <$t>::NAN, out.as_mut_ptr(), details) },
                            // SAFETY: descriptor is live and out has three disjoint writable elements.
                            5 => unsafe { $eval(&c, 0., out.as_mut_ptr(), details) },
                            // SAFETY: descriptor is live and out has three disjoint writable elements.
                            6 => unsafe { $eval(&c, -1., out.as_mut_ptr(), details) },
                            // SAFETY: grid arrays are live; output and details are disjoint writable storage.
                            _ => unsafe { $bl(&g, 0., <$t>::NAN, 0, out.as_mut_ptr(), details) },
                        };
                        assert_eq!(got, code); assert_eq!(out, [99.; 3]); assert_eq!(d, [99.; 4]);
                    }
                    assert_eq!((detail.code, detail.index, detail.set), (code, index, set));
                    assert_eq!((detail.expected, detail.found), (0, 0));
                    assert_eq!((detail.expected_value.to_bits(), detail.found_value.to_bits()), (0, 0));
                    assert_detail_text(detail.field, field); assert_detail_text(detail.reason, reason);
                    // SAFETY: x is live; detail is exclusive storage disjoint from x.
                    assert_eq!(unsafe { $values(x.as_ptr(), 4, &raw mut detail) }, 0);
                    assert_eq!(detail, fault_of(&Error::OutsideGrid, 0).detail());
                }
            }
        };
    }
    detail_cases!(details_double, f64, rm_interp_check_grid, rm_interp_check_values, rm_interp_cubic_spline_slopes, rm_interp_cubic_eval, rm_interp_bilinear);
    detail_cases!(details_single, f32, rm_interp_check_grid_f32, rm_interp_check_values_f32, rm_interp_cubic_spline_slopes_f32, rm_interp_cubic_eval_f32, rm_interp_bilinear_f32);
    #[test] fn detail_panic() {
        let mut detail = dirty_detail(); let mut out = 99.;
        // SAFETY: no input arrays; output is live and disjoint.
        let result = unsafe { run::<f64, f64, 0>(&[], 0, [], &raw mut out, 0, |_, _| panic!("test panic")) };
        // SAFETY: detail points to exclusive writable storage.
        assert_eq!(unsafe { finish(result, &raw mut detail) }, 10);
        assert_eq!(out, 99.); assert_eq!(detail.code, 10);
        assert_detail_text(detail.field, "");
        assert_detail_text(detail.reason, "the library had an internal error");
    }
    #[test] fn detail_threads() {
        let barrier = std::sync::Arc::new(std::sync::Barrier::new(4));
        let threads: Vec<_> = (0..4).map(|case| { let barrier = barrier.clone(); std::thread::spawn(move || {
            let mut detail = dirty_detail(); barrier.wait();
            let x = [0., 0.];
            let (code, field) = match case {
                0 => {
                    // SAFETY: x has two elements and detail is exclusive writable storage.
                    (unsafe { rm_interp_check_grid(x.as_ptr(), 2, 2, &raw mut detail) }, "x")
                }
                1 => {
                    // SAFETY: input has one element and detail is exclusive writable storage.
                    (unsafe { rm_interp_check_values([f64::NAN].as_ptr(), 1, &raw mut detail) }, "y")
                }
                2 => {
                    // SAFETY: null input is rejected; detail is exclusive writable storage.
                    (unsafe { rm_interp_check_grid_f32(core::ptr::null(), 0, 2, &raw mut detail) }, "x")
                }
                _ => {
                    // SAFETY: input has one element; detail is exclusive writable storage.
                    (unsafe { rm_interp_check_grid_f32([0.].as_ptr(), 1, 2, &raw mut detail) }, "x")
                }
            };
            assert_eq!(detail.code, code); assert_detail_text(detail.field, field); code
        }) }).collect();
        let codes: Vec<_> = threads.into_iter().map(|thread| thread.join().unwrap()).collect();
        assert_eq!(codes, [258, 259, 265, 257]);
    }
    macro_rules! code_cases {
        ($test:ident, $t:ty, $grid:ident, $values:ident, $cs:ident, $eval:ident, $bl:ident) => {
            #[test] fn $test() {
                let x: [$t; 4] = [0., 1., 2., 3.]; let y = x;
                let mut work = [0.; 4]; let mut d = [99.; 4]; let mut out = [99.; 3];
                let mut c = RmInterpCurve { x: x.as_ptr(), y: y.as_ptr(), d: y.as_ptr(), n: 4, extrapolate: 0 };
                let g = RmInterpGrid2 { x: x.as_ptr(), nx: 2, y: y.as_ptr(), ny: 2, z: y.as_ptr() };
                let end = RmInterpEnd { kind: 9, left: 0., right: 0. };
                // SAFETY: live arrays have the documented lengths and disjoint writable storage.
                unsafe {
                    assert_eq!($grid([0., 0.].as_ptr(), 2, 2, core::ptr::null_mut()), 258);
                    assert_eq!($values([<$t>::NAN].as_ptr(), 1, core::ptr::null_mut()), 259);
                    assert_eq!($cs(x.as_ptr(), y.as_ptr(), 4, end, work.as_mut_ptr(), d.as_mut_ptr(), core::ptr::null_mut()), 1030);
                    assert_eq!($cs(x.as_ptr(), y.as_ptr(), 4, end, core::ptr::null_mut(), d.as_mut_ptr(), core::ptr::null_mut()), 1289);
                    assert_eq!($cs(x.as_ptr(), y.as_ptr(), 4, end, work.as_mut_ptr(), core::ptr::null_mut(), core::ptr::null_mut()), 1545);
                    assert_eq!(d, [99.; 4]);
                    assert_eq!($eval(core::ptr::null(), 0., out.as_mut_ptr(), core::ptr::null_mut()), 265); assert_eq!(out, [99.; 3]);
                    assert_eq!($eval(&c, <$t>::NAN, out.as_mut_ptr(), core::ptr::null_mut()), 518); assert_eq!(out, [99.; 3]);
                    c.extrapolate = 5;
                    assert_eq!($eval(&c, 0., out.as_mut_ptr(), core::ptr::null_mut()), 262); assert_eq!(out, [99.; 3]);
                    c.extrapolate = 0;
                    assert_eq!($eval(&c, -1., out.as_mut_ptr(), core::ptr::null_mut()), 7); assert_eq!(out, [99.; 3]);
                    for (px, py, ext, code) in [(<$t>::NAN, 0., 0, 518), (0., <$t>::NAN, 0, 774), (0., 0., 5, 1030)] {
                        assert_eq!($bl(&g, px, py, ext, out.as_mut_ptr(), core::ptr::null_mut()), code); assert_eq!(out, [99.; 3]);
                    }
                }
            }
        };
    }
    code_cases!(codes_double, f64, rm_interp_check_grid, rm_interp_check_values, rm_interp_cubic_spline_slopes, rm_interp_cubic_eval, rm_interp_bilinear);
    code_cases!(codes_single, f32, rm_interp_check_grid_f32, rm_interp_check_values_f32, rm_interp_cubic_spline_slopes_f32, rm_interp_cubic_eval_f32, rm_interp_bilinear_f32);
    #[test] fn code_names() {
        assert_eq!(rm_interp_error_kind(513), 1);
        for (kind, name) in (0..).zip([c"ok", c"too_few_points", c"not_increasing", c"not_finite", c"length_mismatch", c"buffer_too_short", c"invalid_input", c"outside_grid", c"out_of_range", c"null_pointer", c"panic", c"unknown_error"]) {
            for code in [kind, kind + 256] {
                // SAFETY: the decoder returns a static NUL-terminated string.
                assert_eq!(unsafe { CStr::from_ptr(rm_interp_error_kind_name(code)) }, name);
            }
        }
        // SAFETY: the decoder returns a static NUL-terminated string.
        assert_eq!(unsafe { CStr::from_ptr(rm_interp_error_kind_name(99)) }, c"unknown");
    }
    macro_rules! grid_batch_cases {
        ($test:ident, $t:ty, $linear:ident, $cubic:ident, $bilinear:ident, $slopes:ident, $bicubic:ident) => {
            mod $test {
                use super::*;
                #[test]
                fn batch() {
                    use ricemath_interp::batch;

                    let (x, y, d): ([$t; 3], [$t; 3], [$t; 3]) = ([0.0, 1.0, 3.0], [1.0, 3.0, 2.0], [2.0, 0.5, -1.0]);
                    let mut c = RmInterpCurve { x: x.as_ptr(), y: y.as_ptr(), d: d.as_ptr(), n: 3, extrapolate: 1 };
                    let t: [$t; 7] = [-0.5, 0.0, 0.5, 1.0, 2.5, 3.0, 3.5];
                    let line = Linear::new(&x, &y, Extrapolate::EndPiece).unwrap();
                    let cubic = PiecewiseCubic::new(&x, &y, &d, Extrapolate::EndPiece).unwrap();
                    let mut out: [$t; 7] = [99.0; 7];
                    let mut expected: [$t; 7] = [0.0; 7];
                    // SAFETY: arrays have the documented capacities and disjoint writable storage;
                    // null pointers and excessive counts are rejected before creating slices.
                    unsafe {
                        for (kind, call) in [$linear, $cubic].into_iter().enumerate() {
                            let is_cubic = kind == 1;
                            if is_cubic { batch::cubic_values_sorted(&cubic, &t, &mut expected).unwrap(); }
                            else { batch::linear_values_sorted(&line, &t, &mut expected).unwrap(); }
                            assert_eq!(call(&c, t.as_ptr(), 7, out.as_mut_ptr(), core::ptr::null_mut()), 0);
                            assert_eq!(out.map(<$t>::to_bits), expected.map(<$t>::to_bits));
                            for (i, point) in t.into_iter().enumerate() {
                                let value = if is_cubic { cubic.value(point) } else { line.value(point) }.unwrap();
                                assert_eq!(out[i].to_bits(), value.to_bits());
                            }
                            out.fill(99.0);
                            assert_eq!(call(&c, [0.5, 0.25].as_ptr(), 2, out.as_mut_ptr(), core::ptr::null_mut()), 518);
                            assert_eq!(out[0].to_bits(), expected[2].to_bits()); assert_eq!(out[1], 99.0);
                            assert_eq!(call(&c, t.as_ptr(), 0, out.as_mut_ptr(), core::ptr::null_mut()), 0);
                            for (cp, tp, op, name) in [(core::ptr::null(), t.as_ptr(), out.as_mut_ptr(), "curve"),
                                (&c, core::ptr::null(), out.as_mut_ptr(), "t"), (&c, t.as_ptr(), core::ptr::null_mut(), "out")] {
                                assert_eq!(call(cp, tp, 0, op, core::ptr::null_mut()), 9 + 256 * (if name == "curve" { 1 } else if name == "t" { 2 } else { 4 }));
                            }
                            assert_eq!(call(&c, t.as_ptr(), usize::MAX, out.as_mut_ptr(), core::ptr::null_mut()), 774);
                        }
                        c.d = core::ptr::null();
                        assert_eq!($linear(&c, t.as_ptr(), 7, out.as_mut_ptr(), core::ptr::null_mut()), 0);
                        assert_eq!($cubic(&c, t.as_ptr(), 7, out.as_mut_ptr(), core::ptr::null_mut()), 265);
                    }
                }
                #[test]
                fn grid() {
                    use ricemath_interp::bicubic;
                    type GridCall = fn(*const RmInterpGrid2<$t>, *mut $t, *mut $t, *mut $t, *mut RmInterpErrorDetail) -> i32;
                    let mut out: [$t; 7] = [99.0; 7];
                    // SAFETY: arrays have documented capacities and disjoint writable storage;
                    // null pointers and excessive counts are rejected before creating slices.
                    unsafe {
                        let (x, y, z): ([$t; 2], [$t; 2], [$t; 4]) = ([0.0, 1.0], [0.0, 2.0], [2.0, 8.0, 1.0, 7.0]);
                        let grid = RmInterpGrid2 { x: x.as_ptr(), nx: 2, y: y.as_ptr(), ny: 2, z: z.as_ptr() };
                        assert_eq!($bilinear(&grid, 0.5, 1.0, 0, out.as_mut_ptr(), core::ptr::null_mut()), 0);
                        assert_eq!(&out[..3], &[4.5, -1.0, 3.0]);
                        let (x, y): ([$t; 4], [$t; 3]) = ([0.0, 1.0, 2.0, 3.0], [0.0, 0.5, 2.0]);
                        let z: [$t; 12] = core::array::from_fn(|i| x[i / 3] * x[i / 3] * y[i % 3] + y[i % 3]);
                        let mut grid = RmInterpGrid2 { x: x.as_ptr(), nx: 4, y: y.as_ptr(), ny: 3, z: z.as_ptr() };
                        let (mut work, mut slopes, mut reference): ([$t; 12], [$t; 36], [$t; 36]) = ([0.0; 12], [0.0; 36], [0.0; 36]);
                        bicubic::bicubic_slopes(&x, &y, &z, &mut work, &mut reference).unwrap();
                        assert_eq!($slopes(&grid, work.as_mut_ptr(), slopes.as_mut_ptr(), core::ptr::null_mut()), 0);
                        assert_eq!(slopes.map(<$t>::to_bits), reference.map(<$t>::to_bits));
                        for p in [[1.5, 1.0], [3.5, -1.0]] {
                            let expected = bicubic::bicubic(&x, &y, &z, &reference, p, Extrapolate::EndPiece).unwrap();
                            assert_eq!($bicubic(&grid, slopes.as_ptr(), p[0], p[1], 1, out.as_mut_ptr(), core::ptr::null_mut()), 0);
                            assert_eq!([out[0],out[1],out[2]].map(<$t>::to_bits), expected.map(<$t>::to_bits));
                        }
                        assert_eq!($bicubic(&grid, slopes.as_ptr(), 3.5, -1.0, 0, out.as_mut_ptr(), core::ptr::null_mut()), 7);
                        assert_eq!($bilinear(&grid, 0.5, 1.0, 2, out.as_mut_ptr(), core::ptr::null_mut()), 1030);
                        grid.nx = 1;
                        assert_eq!($slopes(&grid, work.as_mut_ptr(), slopes.as_mut_ptr(), core::ptr::null_mut()), 257);
                        grid.nx = usize::MAX;
                        assert_eq!($slopes(&grid, work.as_mut_ptr(), slopes.as_mut_ptr(), core::ptr::null_mut()), 262);
                        grid.nx = 4;
                        for (gp, wp, name) in [(core::ptr::null(), work.as_mut_ptr(), "grid"), (&grid, core::ptr::null_mut(), "work")] {
                            assert_eq!($slopes(gp, wp, slopes.as_mut_ptr(), core::ptr::null_mut()), if name == "grid" { 265 } else { 521 });
                        }

                        let calls: [GridCall; 3] = [|g,_,_,o,_| $bilinear(g,3.5,-1.0,0,o, core::ptr::null_mut()),
                            |g,w,s,_,_| $slopes(g,w,s, core::ptr::null_mut()), |g,_,s,o,_| $bicubic(g,s,3.5,-1.0,0,o, core::ptr::null_mut())];
                        for (kind, call) in calls.into_iter().enumerate() {
                            grid.nx = 4;
                            if kind != 1 {
                                out.fill(99.0);
                                assert_eq!(call(&grid,work.as_mut_ptr(),slopes.as_mut_ptr(),out.as_mut_ptr(), core::ptr::null_mut()), 7);
                                assert_eq!(out, [99.0; 7]);
                                assert_eq!(call(&grid,work.as_mut_ptr(),slopes.as_mut_ptr(),core::ptr::null_mut(), core::ptr::null_mut()), if kind == 0 { 1289 } else { 1545 });
                            }
                            if kind != 0 {
                                assert_eq!(call(&grid,work.as_mut_ptr(),core::ptr::null_mut(),out.as_mut_ptr(), core::ptr::null_mut()), if kind == 1 { 777 } else { 521 });
                            }
                            for n in [0, 1] {
                                grid.nx = n;
                                assert_eq!(call(&grid,work.as_mut_ptr(),slopes.as_mut_ptr(),out.as_mut_ptr(), core::ptr::null_mut()), 257);
                            }
                            grid.nx = 4;
                            for field in 0..3 {
                                let mut bad = grid;
                                match field { 0 => { bad.x = core::ptr::null(); },
                                    1 => { bad.y = core::ptr::null(); }, _ => { bad.z = core::ptr::null(); } };
                                assert_eq!(call(&bad,work.as_mut_ptr(),slopes.as_mut_ptr(),out.as_mut_ptr(), core::ptr::null_mut()), 265);
                            }
                            for (nx,ny) in [(usize::MAX,3), (4,usize::MAX), (isize::MAX as usize / size_of::<$t>(),3)] {
                                grid.nx = nx; grid.ny = ny;
                                assert_eq!(call(&grid,work.as_mut_ptr(),slopes.as_mut_ptr(),out.as_mut_ptr(), core::ptr::null_mut()), 262);
                            }
                            grid.ny = 3;
                        }
                    }
                }
            }
        };
    }
    grid_batch_cases!(grid_batch_double, f64, rm_interp_linear_values_sorted, rm_interp_cubic_values_sorted,
        rm_interp_bilinear, rm_interp_bicubic_slopes, rm_interp_bicubic);
    grid_batch_cases!(grid_batch_single, f32, rm_interp_linear_values_sorted_f32, rm_interp_cubic_values_sorted_f32,
        rm_interp_bilinear_f32, rm_interp_bicubic_slopes_f32, rm_interp_bicubic_f32);
    macro_rules! slope_cases {
        ($test:ident, $t:ty, $cs:ident, $ps:ident, $pc:ident, $ak:ident, $mk:ident, $eval:ident) => {
            #[test]
            fn $test() {
                use ricemath_interp::{spline, periodic, pchip, akima};
                type Call = fn(*const $t, *const $t, usize, RmInterpEnd<$t>, *mut $t, *mut $t, *mut RmInterpErrorDetail) -> i32;
                let x: [$t; 5] = [0.0, 0.5, 2.0, 3.0, 4.5];
                let y: [$t; 5] = [1.0, -1.0, 2.0, 2.0, 0.0];
                let periodic_y: [$t; 5] = [1.0, -1.0, 2.0, 2.0, 1.0];
                let mut d: [$t; 5] = [99.0; 5];
                let mut expected: [$t; 5] = [0.0; 5];
                let mut work: [$t; 10] = [0.0; 10];
                // SAFETY: live arrays have the stated capacities and disjoint writable storage;
                // null pointers and excessive lengths are rejected before access.
                unsafe {
                    for method in 0..8 {
                        let values = if method == 4 { &periodic_y } else { &y };
                        let end = RmInterpEnd { kind: method, left: 0.5, right: -1.0 };
                        let status = match method {
                            0..=3 => {
                                let condition = match method {
                                    0 => spline::EndCondition::NotAKnot,
                                    1 => spline::EndCondition::Natural,
                                    2 => spline::EndCondition::Clamped { left: 0.5, right: -1.0 },
                                    _ => spline::EndCondition::SecondDerivative { left: 0.5, right: -1.0 },
                                };
                                assert_eq!(end_from_code(end.kind, end.left, end.right), Some(condition));
                                spline::cubic_spline_slopes(&x, values, condition, &mut work, &mut expected).unwrap();
                                $cs(x.as_ptr(), values.as_ptr(), 5, end, work.as_mut_ptr(), d.as_mut_ptr(), core::ptr::null_mut())
                            }
                            4 => {
                                periodic::periodic_spline_slopes(&x, values, &mut work, &mut expected).unwrap();
                                $ps(x.as_ptr(), values.as_ptr(), 5, work.as_mut_ptr(), d.as_mut_ptr(), core::ptr::null_mut())
                            }
                            _ => {
                                let calls: [(unsafe extern "C" fn(*const $t, *const $t, usize, *mut $t, *mut RmInterpErrorDetail) -> i32, fn(&[$t], &[$t], &mut [$t]) -> Result<(), Error>); 3] = [($pc, pchip::pchip_slopes::<$t>),
                                    ($ak, akima::akima_slopes::<$t>), ($mk, akima::makima_slopes::<$t>)];
                                let (c, core) = calls[usize::try_from(method - 5).unwrap()];
                                core(&x, values, &mut expected).unwrap();
                                c(x.as_ptr(), values.as_ptr(), 5, d.as_mut_ptr(), core::ptr::null_mut())
                            }
                        };
                        assert_eq!(status, 0);
                        assert_eq!(d.map(<$t>::to_bits), expected.map(<$t>::to_bits));
                        let curve = RmInterpCurve { x: x.as_ptr(), y: values.as_ptr(), d: d.as_ptr(), n: 5, extrapolate: 0 };
                        let mut out: [$t; 3] = [0.0; 3];
                        assert_eq!($eval(&curve, 1.25, out.as_mut_ptr(), core::ptr::null_mut()), 0);
                        let reference = PiecewiseCubic::new(&x, values, &expected, Extrapolate::Error).unwrap().eval(1.25).unwrap();
                        assert_eq!(out.map(<$t>::to_bits), reference.map(<$t>::to_bits));
                    }
                    let mut end = RmInterpEnd { kind: 4, left: 0.5, right: -1.0 };
                    assert!(end_from_code(end.kind, end.left, end.right).is_none());
                    assert_eq!($cs(x.as_ptr(), y.as_ptr(), 5, end, work.as_mut_ptr(), d.as_mut_ptr(), core::ptr::null_mut()), 1030);
                    end.kind = 2; end.left = <$t>::NAN;
                    let error = spline::cubic_spline_slopes(&x, &y, spline::EndCondition::Clamped { left: end.left, right: end.right }, &mut work, &mut expected).unwrap_err();
                    assert_eq!($cs(x.as_ptr(), y.as_ptr(), 5, end, work.as_mut_ptr(), d.as_mut_ptr(), core::ptr::null_mut()), error_status(&error) + 1024);
                    for kind in [RM_INTERP_END_NOT_A_KNOT, RM_INTERP_END_NATURAL] {
                        end.kind = kind;
                        assert_eq!($cs(x.as_ptr(), y.as_ptr(), 5, end, work.as_mut_ptr(), d.as_mut_ptr(), core::ptr::null_mut()), 0);
                    }
                    end = RmInterpEnd::default();
                    let bad_y: [$t; 5] = [1.0, <$t>::NAN, 2.0, 2.0, 0.0];
                    // A common call table exercises every pointer and small-count boundary.

                    let calls: [Call; 5] = [
                        |x,y,n,e,w,d,_| $cs(x,y,n,e,w,d, core::ptr::null_mut()), |x,y,n,_,w,d,_| $ps(x,y,n,w,d, core::ptr::null_mut()),
                        |x,y,n,_,_,d,_| $pc(x,y,n,d, core::ptr::null_mut()), |x,y,n,_,_,d,_| $ak(x,y,n,d, core::ptr::null_mut()), |x,y,n,_,_,d,_| $mk(x,y,n,d, core::ptr::null_mut())];
                    for (method, call) in calls.into_iter().enumerate() {
                        assert_eq!(call(x.as_ptr(), bad_y.as_ptr(), 5, end, work.as_mut_ptr(), d.as_mut_ptr(), core::ptr::null_mut()), 515);
                        d.fill(99.0);
                        assert_eq!(call(x.as_ptr(), y.as_ptr(), 5, end, work.as_mut_ptr(), core::ptr::null_mut(), core::ptr::null_mut()), if method == 0 { 1545 } else if method == 1 { 1289 } else { 1033 });
                        if method < 2 {
                            assert_eq!(call(x.as_ptr(), y.as_ptr(), 5, end, core::ptr::null_mut(), d.as_mut_ptr(), core::ptr::null_mut()), if method == 0 { 1289 } else { 1033 });
                        }
                        assert_eq!(d, [99.0; 5]);
                        for n in [0, 1] {
                            assert_eq!(call(x.as_ptr(), y.as_ptr(), n, end, work.as_mut_ptr(), d.as_mut_ptr(), core::ptr::null_mut()), 257);
                            assert_eq!(call(core::ptr::null(), y.as_ptr(), n, end, work.as_mut_ptr(), d.as_mut_ptr(), core::ptr::null_mut()), 265);
                            assert_eq!(call(x.as_ptr(), core::ptr::null(), n, end, work.as_mut_ptr(), d.as_mut_ptr(), core::ptr::null_mut()), 521);
                        }
                        assert_eq!(call(x.as_ptr(), y.as_ptr(), usize::MAX, end, work.as_mut_ptr(), d.as_mut_ptr(), core::ptr::null_mut()), 774);
                    }
                    assert_eq!($ps(x.as_ptr(), y.as_ptr(), 5, work.as_mut_ptr(), d.as_mut_ptr(), core::ptr::null_mut()), 518);
                    assert_eq!($ps(x.as_ptr(), y.as_ptr(), 2, work.as_mut_ptr(), d.as_mut_ptr(), core::ptr::null_mut()), 257);
                }
            }
        };
    }
    slope_cases!(slope_double, f64, rm_interp_cubic_spline_slopes, rm_interp_periodic_spline_slopes,
        rm_interp_pchip_slopes, rm_interp_akima_slopes, rm_interp_makima_slopes, rm_interp_cubic_eval);
    slope_cases!(slope_single, f32, rm_interp_cubic_spline_slopes_f32, rm_interp_periodic_spline_slopes_f32,
        rm_interp_pchip_slopes_f32, rm_interp_akima_slopes_f32, rm_interp_makima_slopes_f32, rm_interp_cubic_eval_f32);
    #[test]
    fn end_layout() {
        assert_eq!(size_of::<RmInterpEnd<f64>>(), 24);
        assert_eq!([core::mem::offset_of!(RmInterpEnd<f64>, left), core::mem::offset_of!(RmInterpEnd<f64>, right)], [8, 16]);
        assert_eq!(size_of::<RmInterpEnd<f32>>(), 12);
        assert_eq!([core::mem::offset_of!(RmInterpEnd<f32>, left), core::mem::offset_of!(RmInterpEnd<f32>, right)], [4, 8]);
    }
    #[test]
    fn layout_and_text() { for (i, name) in [ "ok", "too_few_points", "not_increasing", "not_finite",
            "length_mismatch", "buffer_too_short", "invalid_input", "outside_grid", "out_of_range",
            "null_pointer", "panic", "unknown_error", "unknown", ] .iter() .enumerate() {
            let status = if i == 12 { 99 } else { i32::try_from(i).unwrap() };
            // SAFETY: status names have no caller preconditions.
            let ptr = unsafe { rm_interp_status_name(status) };
            // SAFETY: status names are static NUL-terminated strings.
            let text = unsafe { CStr::from_ptr(ptr) };
            assert_eq!(text.to_str().unwrap(), *name); }
        // SAFETY: version has no caller preconditions.
        let ptr = unsafe { rm_interp_version() };
        // SAFETY: version returns a static NUL-terminated string.
        let text = unsafe { CStr::from_ptr(ptr) };
        assert_eq!(text.to_str().unwrap(), ricemath_interp::VERSION); }
    macro_rules! cases {
        ($test:ident, $t:ty, $grid:ident, $values:ident, $find:ident, $le:ident, $li:ident, $ce:ident, $ci:ident) => {
            #[test]
            fn $test() { let (x, y, d): ([$t; 3], [$t; 3], [$t; 3]) = ( [0.0, 1.0, 3.0], [1.0, 3.0, 2.0],
                    [2.0, 0.5, -1.0], ); let mut c = RmInterpCurve { x: x.as_ptr(), y: y.as_ptr(),
                    d: d.as_ptr(), n: 3, extrapolate: 0, }; let mut out = [99.0; 3];
                // SAFETY: all non-null pointers refer to live arrays with sufficient capacity; invalid inputs are rejected before dereference.
                unsafe { for rule in 0..=1 { c.extrapolate = rule;
                        let ext = extrapolate_from_code(rule).unwrap();
                        let l = Linear::new(&x, &y, ext).unwrap();
                        let p = PiecewiseCubic::new(&x, &y, &d, ext).unwrap();
                        assert_eq!($grid(x.as_ptr(), 3, 2, core::ptr::null_mut()), 0); assert_eq!($values(y.as_ptr(), 3, core::ptr::null_mut()), 0);
                        for t in [0.5, 1.0, 2.5] { let mut i = 99;
                            assert_eq!($find(x.as_ptr(), 3, t, &mut i, core::ptr::null_mut()), 0);
                            assert_eq!(i, ricemath_interp::find_interval(&x, t));
                            assert_eq!($le(&c, t, out.as_mut_ptr(), core::ptr::null_mut()), 0); let [v, d1] = l.eval(t).unwrap();
                            assert_eq!( [out[0].to_bits(), out[1].to_bits()], [v.to_bits(), d1.to_bits()] );
                            assert_eq!($ce(&c, t, out.as_mut_ptr(), core::ptr::null_mut()), 0); let [v, d1, d2] = p.eval(t).unwrap();
                            assert_eq!( out.map(<$t>::to_bits), [v.to_bits(), d1.to_bits(), d2.to_bits()] ); }
                        assert_eq!($li(&c, 0.0, 3.0, out.as_mut_ptr(), core::ptr::null_mut()), 0);
                        assert_eq!(out[0].to_bits(), l.integral(0.0, 3.0).unwrap().to_bits());
                        assert_eq!($ci(&c, 0.0, 3.0, out.as_mut_ptr(), core::ptr::null_mut()), 0);
                        assert_eq!(out[0].to_bits(), p.integral(0.0, 3.0).unwrap().to_bits()); }
                    c.extrapolate = 0; out = [99.0; 3]; assert_eq!($ce(&c, 4.0, out.as_mut_ptr(), core::ptr::null_mut()), 7);
                    assert_eq!(out, [99.0; 3]);
                    let bad = [1.0, <$t>::NAN, 2.0]; c.y = bad.as_ptr();
                    assert_eq!($le(&c, 0.5, out.as_mut_ptr(), core::ptr::null_mut()), 259);
                     c.y = y.as_ptr();
                    let bad_x = [0.0, 1.0, 1.0]; c.x = bad_x.as_ptr();
                    assert_eq!($ce(&c, 0.5, out.as_mut_ptr(), core::ptr::null_mut()), 258);
                     c.x = x.as_ptr(); c.n = 1;
                    assert_eq!($le(&c, 0.5, out.as_mut_ptr(), core::ptr::null_mut()), 257);
                     c.n = 3; c.extrapolate = 2;
                    assert_eq!($ce(&c, 0.5, out.as_mut_ptr(), core::ptr::null_mut()), 262);
                    c.y = core::ptr::null(); assert_eq!($le(&c, 0.5, out.as_mut_ptr(), core::ptr::null_mut()), 265);
                    assert_eq!($grid(x.as_ptr(), 3, 2, core::ptr::null_mut()), 0);
                    assert_eq!($le(core::ptr::null(), 0.0, out.as_mut_ptr(), core::ptr::null_mut()), 265);
                    assert_eq!($le(&c, 0.0, core::ptr::null_mut(), core::ptr::null_mut()), 265);
                    c.y = y.as_ptr(); c.extrapolate = 0; c.n = 0;
                    assert_eq!($le(&c, 0.0, out.as_mut_ptr(), core::ptr::null_mut()), 257);
                    assert_eq!($grid(core::ptr::null(), 0, 2, core::ptr::null_mut()), 265);
                    c.n = isize::MAX as usize / size_of::<$t>() + 1; c.extrapolate = 2;
                    assert_eq!($ce(&c, 0.0, out.as_mut_ptr(), core::ptr::null_mut()), 262);
                    c.n = 3; c.extrapolate = 0; c.d = core::ptr::null();
                    assert_eq!($le(&c, 0.5, out.as_mut_ptr(), core::ptr::null_mut()), 0);
                    assert_eq!($ce(&c, 0.5, out.as_mut_ptr(), core::ptr::null_mut()), 265);
 } } }; } cases!( double, f64, rm_interp_check_grid,
        rm_interp_check_values, rm_interp_find_interval, rm_interp_linear_eval, rm_interp_linear_integral,
        rm_interp_cubic_eval, rm_interp_cubic_integral ); cases!( single, f32, rm_interp_check_grid_f32,
        rm_interp_check_values_f32, rm_interp_find_interval_f32, rm_interp_linear_eval_f32,
        rm_interp_linear_integral_f32, rm_interp_cubic_eval_f32, rm_interp_cubic_integral_f32 ); }
use core::panic::AssertUnwindSafe;
use core::{ffi::c_char, mem::size_of};
use ricemath_interp::{Error, Extrapolate, Float, Linear, PiecewiseCubic};
use std::panic::catch_unwind;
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
    RM_INTERP_END_NOT_A_KNOT = 0; RM_INTERP_END_NATURAL = 1;
    RM_INTERP_END_CLAMPED = 2; RM_INTERP_END_SECOND_DERIVATIVE = 3;
}
/// Validity bit for the expected count.
pub const RM_INTERP_DETAIL_EXPECTED: u32 = 1;
/// Validity bit for the found count.
pub const RM_INTERP_DETAIL_FOUND: u32 = 2;
/// Validity bit for the first bad element's index.
pub const RM_INTERP_DETAIL_INDEX: u32 = 4;
/// Validity bit for the expected floating-point value.
pub const RM_INTERP_DETAIL_EXPECTED_VALUE: u32 = 8;
/// Validity bit for the found floating-point value.
pub const RM_INTERP_DETAIL_FOUND_VALUE: u32 = 16;

/// Caller-owned error details shared by the f64 and f32 interfaces.
/// Numeric fields are zero unless their validity bit is set.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmInterpErrorDetail {
    /// Complete error code, including the argument position.
    pub code: i32,
    /// Validity bits for the numeric fields.
    pub set: u32,
    /// Expected or minimum required count.
    pub expected: u64,
    /// Count supplied by the caller.
    pub found: u64,
    /// Index of the first bad element; zero is valid when its bit is set.
    pub index: u64,
    /// Expected value; unused by interpolation errors.
    pub expected_value: f64,
    /// Found value; unused by interpolation errors.
    pub found_value: f64,
    /// Core field or result name as NUL-terminated UTF-8, at most 31 bytes.
    pub field: [c_char; 32],
    /// Core reason as NUL-terminated UTF-8, at most 127 bytes.
    pub reason: [c_char; 128],
}

/// Compact, stateless error description before conversion to caller-owned details.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Fault {
    code: i32,
    field: &'static str,
    reason: &'static str,
    expected: Option<u64>,
    found: Option<u64>,
    index: Option<u64>,
}

/// Preserve a core error's details with the caller's complete error code.
/// Field names are kept before C argument aliasing; unrepresentable counts are omitted.
#[must_use]
pub fn fault_of(e: &Error, code: i32) -> Fault {
    let mut fault = Fault {
        code,
        field: "",
        reason: "",
        expected: None,
        found: None,
        index: None,
    };
    match *e {
        Error::TooFewPoints {
            name,
            count,
            needed,
        }
        | Error::BufferTooShort {
            name,
            needed,
            got: count,
        } => {
            fault.field = name;
            fault.expected = u64::try_from(needed).ok();
            fault.found = u64::try_from(count).ok();
        }
        Error::NotIncreasing { name, index } | Error::NotFinite { name, index } => {
            fault.field = name;
            fault.index = u64::try_from(index).ok();
        }
        Error::LengthMismatch {
            name,
            expected,
            got,
        } => {
            fault.field = name;
            fault.expected = u64::try_from(expected).ok();
            fault.found = u64::try_from(got).ok();
        }
        Error::InvalidInput { name, reason } => {
            fault.field = name;
            fault.reason = reason;
        }
        Error::OutOfRange { name } => fault.field = name,
        _ => {}
    }
    fault
}

impl Fault {
    /// Build zero-padded C details, truncating text only at UTF-8 character boundaries.
    #[must_use]
    pub fn detail(&self) -> RmInterpErrorDetail {
        let mut detail = RmInterpErrorDetail {
            code: 0,
            set: 0,
            expected: 0,
            found: 0,
            index: 0,
            expected_value: 0.0,
            found_value: 0.0,
            field: [0; 32],
            reason: [0; 128],
        };
        detail.code = self.code;
        for (value, output, bit) in [
            (
                self.expected,
                &mut detail.expected,
                RM_INTERP_DETAIL_EXPECTED,
            ),
            (self.found, &mut detail.found, RM_INTERP_DETAIL_FOUND),
            (self.index, &mut detail.index, RM_INTERP_DETAIL_INDEX),
        ] {
            if let Some(value) = value {
                *output = value;
                detail.set |= bit;
            }
        }
        copy_detail_text(self.field, &mut detail.field);
        copy_detail_text(self.reason, &mut detail.reason);
        detail
    }
}

// Copy complete UTF-8 characters into an initially zeroed buffer, reserving its final NUL.
fn copy_detail_text(text: &str, output: &mut [c_char]) {
    let capacity = output.len().saturating_sub(1);
    let mut length = 0;
    let mut destination = output.iter_mut();
    for character in text.chars() {
        if character.len_utf8() > capacity - length {
            break;
        }
        let mut bytes = [0; 4];
        for byte in character.encode_utf8(&mut bytes).bytes() {
            if let Some(slot) = destination.next() {
                *slot = c_char::from_ne_bytes([byte]);
            }
        }
        length += character.len_utf8();
    }
}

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
/// Borrowed rectilinear grid; `z[i * ny + j]` is the value at `(x[i], y[j])`.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct RmInterpGrid2<T> {
    /// Pointer to nx knots.
    pub x: *const T,
    /// Number of x knots.
    pub nx: usize,
    /// Pointer to ny knots.
    pub y: *const T,
    /// Number of y knots.
    pub ny: usize,
    /// Pointer to nx * ny values in row-major order.
    pub z: *const T,
}
/// C spline end condition. Kinds 0 and 1 ignore the endpoint values.
/// Layout: f64 size 24, left/right offsets 8/16; f32 size 12, offsets 4/8.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RmInterpEnd<T> {
    /// 0: not-a-knot, 1: natural, 2: clamped, 3: second derivative.
    pub kind: i32,
    /// Left end slope (kind 2) or second derivative (kind 3).
    pub left: T,
    /// Right end slope (kind 2) or second derivative (kind 3).
    pub right: T,
}
/// Decode an end kind; endpoint values are used only for kinds 2 and 3.
pub fn end_from_code<T: Float>(
    kind: i32,
    left: T,
    right: T,
) -> Option<ricemath_interp::spline::EndCondition<T>> {
    use ricemath_interp::spline::EndCondition;
    match kind {
        RM_INTERP_END_NOT_A_KNOT => Some(EndCondition::NotAKnot),
        RM_INTERP_END_NATURAL => Some(EndCondition::Natural),
        RM_INTERP_END_CLAMPED => Some(EndCondition::Clamped { left, right }),
        RM_INTERP_END_SECOND_DERIVATIVE => Some(EndCondition::SecondDerivative { left, right }),
        _ => None,
    }
}
// The caller supplies exclusive storage; null and byte lengths are checked before this helper.
unsafe fn slice_mut<'a, T>(p: *mut T, n: usize) -> &'a mut [T] {
    // SAFETY: caller guarantees writable, aligned, live, exclusive storage for n elements.
    unsafe { core::slice::from_raw_parts_mut(p, n) }
}
// work pairs its pointer with the number of workspace elements per knot.
unsafe fn slope_run<T: Float>(
    names: &[&str],
    n: usize,
    args: [(*const T, &'static str); 2],
    work: Option<(*mut T, usize)>,
    d: *mut T,
    f: impl FnOnce([&[T]; 2], &mut [T], &mut [T]) -> Result<(), Error>,
) -> Result<(), Fault> {
    if d.is_null() {
        return null("d", names);
    }
    let work_len = if let Some((p, factor)) = work {
        if p.is_null() {
            return null("work", names);
        }
        let Some(len) = n
            .checked_mul(factor)
            .filter(|&len| len <= isize::MAX as usize / size_of::<T>())
        else {
            return Err(fault_of(
                &Error::InvalidInput {
                    name: "n",
                    reason: "is too large",
                },
                error_code(6, "n", names),
            ));
        };
        len
    } else {
        0
    };
    let body = |inputs: [&[T]; 2], _: Extrapolate| {
        // SAFETY: run checked n; caller supplies exclusive writable d disjoint from inputs/work.
        let d = unsafe { slice_mut(d, n) };
        let work = match work {
            // SAFETY: work was checked for null and byte length; storage is exclusive and live.
            Some((p, _)) => unsafe { slice_mut(p, work_len) },
            None => &mut [],
        };
        f(inputs, work, d)
    };
    // SAFETY: caller supplies input arrays; run checks their nullness and n before creating slices.
    unsafe { run(names, n, args, &mut (), 0, body) }
}
#[rustfmt::skip]
macro_rules! slope_exports {
    ($t:ty, $cs:ident, $ps:ident, $pc:ident, $ak:ident, $mk:ident) => {
        /// Compute cubic spline slopes. n gives every length: x, y, d and work have n values.
        /// Null pointers return kind 9 even for n=0; `n=0/1` otherwise gives `TooFewPoints`.
        /// `LengthMismatch` and `BufferTooShort` cannot occur. On error, `d`/`work` are unspecified.
        /// # Safety
        /// `detail` is null, or aligned and valid for a write of one struct, and it does not
        /// overlap another argument (not checked). Each thread or task uses its own struct
        /// for each call in progress.
        /// x/y point to n readable aligned values; d/work point to n writable aligned values.
        /// d and work overlap no other array. Pointers remain live throughout the call.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $cs(x: *const $t, y: *const $t, n: usize,
            end: RmInterpEnd<$t>, work: *mut $t, d: *mut $t, detail: *mut RmInterpErrorDetail) -> i32 {
            // SAFETY: caller upholds the documented array sizes and disjoint writable storage.
            let result = unsafe { slope_run(&["x","y","n","end","work","d"], n, [(x, "x"), (y, "y")], Some((work, 1)), d, |[x,y], work, d| {
                let end = end_from_code(end.kind, end.left, end.right).ok_or(Error::InvalidInput {
                    name: "end", reason: "kind must be 0 to 3" })?;
                ricemath_interp::spline::cubic_spline_slopes(x, y, end, work, d)
            }) };
            // SAFETY: detail is null or meets the documented exclusive write contract.
            unsafe { finish(result, detail) }
        }
        /// Compute periodic slopes. n gives every length: x/y/d have n values; work has 2*n.
        /// Overflow of 2*n or a byte length returns kind 6 for n. Null pointers return kind 9 even for n=0.
        /// `n=0/1` otherwise gives `TooFewPoints`. `LengthMismatch` and `BufferTooShort` cannot occur.
        /// On error, d/work are unspecified.
        /// # Safety
        /// `detail` is null, or aligned and valid for a write of one struct, and it does not
        /// overlap another argument (not checked). Each thread or task uses its own struct
        /// for each call in progress.
        /// x/y point to n readable aligned values; d to n writable values; work to 2*n writable values.
        /// d/work are aligned, overlap no other array, and all pointers remain live throughout the call.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $ps(x: *const $t, y: *const $t, n: usize, work: *mut $t, d: *mut $t, detail: *mut RmInterpErrorDetail) -> i32 {
            // SAFETY: caller upholds the documented array sizes and disjoint writable storage.
            let result = unsafe { slope_run(&["x","y","n","work","d"], n, [(x, "x"), (y, "y")], Some((work, 2)), d, |[x,y], work, d| {
                ricemath_interp::periodic::periodic_spline_slopes(x, y, work, d)
            }) };
            // SAFETY: detail is null or meets the documented exclusive write contract.
            unsafe { finish(result, detail) }
        }
        slope_exports!(@simple $t, $pc, pchip, pchip_slopes, "Compute PCHIP slopes.");
        slope_exports!(@simple $t, $ak, akima, akima_slopes, "Compute Akima slopes.");
        slope_exports!(@simple $t, $mk, akima, makima_slopes, "Compute makima slopes.");
    };
    (@simple $t:ty, $name:ident, $module:ident, $core:ident, $doc:literal) => {
        #[doc = $doc]
        /// n gives every length: x, y and d have n values.
        /// Null pointers return kind 9 even for n=0; `n=0/1` otherwise gives `TooFewPoints`.
        /// `LengthMismatch` and `BufferTooShort` cannot occur. On error, `d` is unspecified.
        /// # Safety
        /// `detail` is null, or aligned and valid for a write of one struct, and it does not
        /// overlap another argument (not checked). Each thread or task uses its own struct
        /// for each call in progress.
        /// x/y point to n readable aligned values; d points to n writable aligned values.
        /// d overlaps no other array. Pointers remain live throughout the call.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name(x: *const $t, y: *const $t, n: usize, d: *mut $t, detail: *mut RmInterpErrorDetail) -> i32 {
            // SAFETY: caller upholds the documented array sizes and disjoint writable storage.
            let result = unsafe { slope_run(&["x","y","n","d"], n, [(x, "x"), (y, "y")], None, d, |[x,y], _, d| {
                ricemath_interp::$module::$core(x, y, d)
            }) };
            // SAFETY: detail is null or meets the documented exclusive write contract.
            unsafe { finish(result, detail) }
        }
    };
}
slope_exports!(
    f64,
    rm_interp_cubic_spline_slopes,
    rm_interp_periodic_spline_slopes,
    rm_interp_pchip_slopes,
    rm_interp_akima_slopes,
    rm_interp_makima_slopes
);
slope_exports!(
    f32,
    rm_interp_cubic_spline_slopes_f32,
    rm_interp_periodic_spline_slopes_f32,
    rm_interp_pchip_slopes_f32,
    rm_interp_akima_slopes_f32,
    rm_interp_makima_slopes_f32
);
/// Map a core error to its stable C status.
#[must_use]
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
/// Decode the C outside rule.
#[must_use]
pub fn extrapolate_from_code(code: i32) -> Option<Extrapolate> {
    match code {
        0 => Some(Extrapolate::Error),
        1 => Some(Extrapolate::EndPiece),
        _ => None,
    }
}
#[rustfmt::skip]
fn error_code(kind: i32, name: &str, names: &[&str]) -> i32 {
    let name = if names.contains(&"curve") && matches!(name, "x" | "y" | "d" | "n" | "extrapolate") {
        "curve"
    } else if names.contains(&"grid") && matches!(name, "x" | "y" | "z" | "nx" | "ny") {
        "grid"
    } else if name == "y" && names.contains(&"v") { "v" } else { name };
    let position = if matches!(kind, 0 | 7 | 8 | 10 | 11) { None }
        else { names.iter().position(|&n| n == name) };
    kind + 256 * position.and_then(|p| i32::try_from(p).ok()).map_or(0, |p| p + 1)
}
#[rustfmt::skip]
fn core_code(e: &Error, names: &[&str]) -> i32 {
    let name = match *e {
        Error::TooFewPoints { name, .. } | Error::NotIncreasing { name, .. }
        | Error::NotFinite { name, .. } | Error::LengthMismatch { name, .. }
        | Error::BufferTooShort { name, .. } | Error::InvalidInput { name, .. }
        | Error::OutOfRange { name } => name, _ => "",
    };
    error_code(error_status(e), name, names)
}
fn null(name: &'static str, names: &[&str]) -> Result<(), Fault> {
    Err(fault_of(
        &Error::InvalidInput {
            name,
            reason: "the pointer is null",
        },
        error_code(9, name, names),
    ))
}
// The C caller supplies exclusive writable storage, or a null pointer to omit details.
unsafe fn finish(result: Result<(), Fault>, detail: *mut RmInterpErrorDetail) -> i32 {
    let fault = result.err().unwrap_or(Fault {
        code: 0,
        field: "",
        reason: "",
        expected: None,
        found: None,
        index: None,
    });
    if !detail.is_null() {
        // SAFETY: the export's caller guarantees one aligned, disjoint writable struct.
        unsafe { detail.write(fault.detail()) };
    }
    fault.code
}
// Callers uphold the exported pointer contracts; validation precedes slices.
unsafe fn run<T: Float, U, const N: usize>(
    names: &[&str],
    n: usize,
    args: [(*const T, &'static str); N],
    out: *mut U,
    code: i32,
    f: impl FnOnce([&[T]; N], Extrapolate) -> Result<U, Error>,
) -> Result<(), Fault> {
    for (p, name) in args {
        if p.is_null() {
            return null(name, names);
        }
    }
    if out.is_null() {
        return null("out", names);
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
    match result {
        Ok(Ok(value)) => {
            // SAFETY: caller supplies aligned writable output storage, disjoint from inputs.
            unsafe {
                out.write(value);
            }
            Ok(())
        }
        Ok(Err(e)) => Err(fault_of(&e, core_code(&e, names))),
        Err(_) => Err(fault_of(
            &Error::InvalidInput {
                name: "",
                reason: "the library had an internal error",
            },
            10,
        )),
    }
}
unsafe fn curve<T: Float, U>(
    names: &[&str],
    p: *const RmInterpCurve<T>,
    out: *mut U,
    cubic: bool,
    f: impl FnOnce([&[T]; 3], Extrapolate) -> Result<U, Error>,
) -> Result<(), Fault> {
    if p.is_null() {
        return null("curve", names);
    }
    // SAFETY: caller supplies a readable aligned curve descriptor.
    let c = unsafe { *p };
    // SAFETY: caller upholds input/output contracts; linear calls substitute x for unused d.
    unsafe {
        run(
            names,
            c.n,
            [(c.x, "x"), (c.y, "y"), (if cubic { c.d } else { c.x }, "d")],
            out,
            c.extrapolate,
            f,
        )
    }
}
#[rustfmt::skip]
macro_rules! exports {
    ($t:ty, $grid:ident, $values:ident, $find:ident, $le:ident, $li:ident, $ce:ident, $ci:ident) => {
        /// Check n knots, requiring `min_points`.
        /// # Safety
        /// `detail` is null, or aligned and valid for a write of one struct, and it does not
        /// overlap another argument (not checked). Each thread or task uses its own struct
        /// for each call in progress.
        /// x must reference n readable aligned elements, even for n=0; null is rejected.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $grid(x: *const $t, n: usize, min_points: usize, detail: *mut RmInterpErrorDetail) -> i32 { let mut out = ();
            // SAFETY: caller provides valid input storage; local output is writable.
            let result = unsafe { run(&["x","n","min_points"], n, [(x, "x")], &mut out, 0, |[x], _| {
                    ricemath_interp::check_grid("x", x, min_points) }) };
            // SAFETY: detail is null or meets the documented exclusive write contract.
            unsafe { finish(result, detail) } }
        /// Check n finite values.
        /// # Safety
        /// `detail` is null, or aligned and valid for a write of one struct, and it does not
        /// overlap another argument (not checked). Each thread or task uses its own struct
        /// for each call in progress.
        /// v must reference n readable aligned elements, even for n=0; null is rejected.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $values(v: *const $t, n: usize, detail: *mut RmInterpErrorDetail) -> i32 { let mut out = ();
            // SAFETY: caller provides valid input storage; local output is writable.
            let result = unsafe { run(&["v","n"], n, [(v, "y")], &mut out, 0, |[v], _| { ricemath_interp::check_values("y", v, n)
                }) };
            // SAFETY: detail is null or meets the documented exclusive write contract.
            unsafe { finish(result, detail) } }
        /// Find the interval after checking the grid.
        /// # Safety
        /// `detail` is null, or aligned and valid for a write of one struct, and it does not
        /// overlap another argument (not checked). Each thread or task uses its own struct
        /// for each call in progress.
        /// x must reference n readable aligned elements; out must be writable and disjoint.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $find(x: *const $t, n: usize, t: $t, out: *mut usize, detail: *mut RmInterpErrorDetail) -> i32 {
            // SAFETY: caller upholds the documented pointer contracts.
            let result = unsafe { run(&["x","n","t","out"], n, [(x, "x")], out, 0, |[x], _| { ricemath_interp::check_grid("x", x, 2)?;
                    Ok(ricemath_interp::find_interval(x, t)) }) };
            // SAFETY: detail is null or meets the documented exclusive write contract.
            unsafe { finish(result, detail) } }
        /// Evaluate linear value and derivative into two outputs.
        /// # Safety
        /// `detail` is null, or aligned and valid for a write of one struct, and it does not
        /// overlap another argument (not checked). Each thread or task uses its own struct
        /// for each call in progress.
        /// curve and its n knots/values must be readable and aligned; out must hold two
        /// writable elements disjoint from inputs. d may be null. Null pointers are rejected.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $le(c: *const RmInterpCurve<$t>, t: $t, out: *mut $t, detail: *mut RmInterpErrorDetail) -> i32 {
            // SAFETY: caller provides the descriptor, inputs and two output elements.
            let result = unsafe { curve(&["curve","t","out"], c, out.cast::<[$t; 2]>(), false, |[x, y, _], e| { Linear::new(x, y, e)?.eval(t)
                }) };
            // SAFETY: detail is null or meets the documented exclusive write contract.
            unsafe { finish(result, detail) } }
        /// Integrate linear pieces into one output.
        /// # Safety
        /// `detail` is null, or aligned and valid for a write of one struct, and it does not
        /// overlap another argument (not checked). Each thread or task uses its own struct
        /// for each call in progress.
        /// curve and its n knots/values must be readable and aligned; out must hold one
        /// writable element disjoint from inputs. d may be null. Null pointers are rejected.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $li( c: *const RmInterpCurve<$t>, a: $t, b: $t, out: *mut $t, detail: *mut RmInterpErrorDetail) -> i32 {
            // SAFETY: caller provides the descriptor, inputs and one output element.
            let result = unsafe { curve(&["curve","a","b","out"], c, out, false, |[x, y, _], e| { Linear::new(x, y, e)?.integral(a, b) }) };
            // SAFETY: detail is null or meets the documented exclusive write contract.
            unsafe { finish(result, detail) } }
        /// Evaluate cubic value and two derivatives into three outputs.
        /// # Safety
        /// `detail` is null, or aligned and valid for a write of one struct, and it does not
        /// overlap another argument (not checked). Each thread or task uses its own struct
        /// for each call in progress.
        /// curve and its n knots/values/slopes must be readable and aligned; out must hold
        /// three writable elements disjoint from inputs. Null pointers are rejected.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $ce(c: *const RmInterpCurve<$t>, t: $t, out: *mut $t, detail: *mut RmInterpErrorDetail) -> i32 {
            // SAFETY: caller provides the descriptor, inputs and three output elements.
            let result = unsafe { curve(&["curve","t","out"], c, out.cast::<[$t; 3]>(), true, |[x, y, d], e| {
                    PiecewiseCubic::new(x, y, d, e)?.eval(t) }) };
            // SAFETY: detail is null or meets the documented exclusive write contract.
            unsafe { finish(result, detail) } }
        /// Integrate cubic pieces into one output.
        /// # Safety
        /// `detail` is null, or aligned and valid for a write of one struct, and it does not
        /// overlap another argument (not checked). Each thread or task uses its own struct
        /// for each call in progress.
        /// curve and its n knots/values/slopes must be readable and aligned; out must hold
        /// one writable element disjoint from inputs. Null pointers are rejected.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $ci( c: *const RmInterpCurve<$t>, a: $t, b: $t, out: *mut $t, detail: *mut RmInterpErrorDetail) -> i32 {
            // SAFETY: caller provides the descriptor, inputs and one output element.
            let result = unsafe { curve(&["curve","a","b","out"], c, out, true, |[x, y, d], e| { PiecewiseCubic::new(x, y, d, e)?.integral(a, b)
                }) };
            // SAFETY: detail is null or meets the documented exclusive write contract.
            unsafe { finish(result, detail) } } }; }
#[rustfmt::skip]
exports!(f64, rm_interp_check_grid, rm_interp_check_values, rm_interp_find_interval,
    rm_interp_linear_eval, rm_interp_linear_integral, rm_interp_cubic_eval, rm_interp_cubic_integral);
#[rustfmt::skip]
exports!(f32, rm_interp_check_grid_f32, rm_interp_check_values_f32, rm_interp_find_interval_f32,
    rm_interp_linear_eval_f32, rm_interp_linear_integral_f32, rm_interp_cubic_eval_f32, rm_interp_cubic_integral_f32);
/// Decode the error kind from a complete C error code.
#[must_use]
#[unsafe(no_mangle)]
pub extern "C" fn rm_interp_error_kind(code: i32) -> i32 {
    code & 255
}
/// Return the static NUL-terminated name of a complete C error code's kind.
#[must_use]
#[unsafe(no_mangle)]
pub extern "C" fn rm_interp_error_kind_name(code: i32) -> *const c_char {
    // SAFETY: the status name function has no caller preconditions.
    unsafe { rm_interp_status_name(rm_interp_error_kind(code)) }
}
/// Return a static NUL-terminated status name.
/// # Safety
/// No caller preconditions.
#[unsafe(no_mangle)]
#[rustfmt::skip]
pub unsafe extern "C" fn rm_interp_status_name(status: i32) -> *const c_char { match status { 0 => c"ok",
        1 => c"too_few_points", 2 => c"not_increasing", 3 => c"not_finite", 4 => c"length_mismatch",
        5 => c"buffer_too_short", 6 => c"invalid_input", 7 => c"outside_grid", 8 => c"out_of_range",
        9 => c"null_pointer", 10 => c"panic", 11 => c"unknown_error", _ => c"unknown", } .as_ptr() }
static VERSION: [u8; ricemath_interp::VERSION.len() + 1] = {
    let mut bytes = [0; ricemath_interp::VERSION.len() + 1];
    let mut input = ricemath_interp::VERSION.as_bytes();
    let mut output: &mut [u8] = &mut bytes;
    while let Some((byte, rest)) = input.split_first() {
        if let Some((dst, tail)) = output.split_first_mut() {
            *dst = *byte;
            output = tail;
        } else {
            break;
        }
        input = rest;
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
// Validate element and byte counts before constructing any borrowed array.
fn array_len<T>(n: Option<usize>, name: &'static str) -> Result<usize, Error> {
    n.filter(|&n| n <= isize::MAX as usize / size_of::<T>())
        .ok_or(Error::InvalidInput {
            name,
            reason: "is too large",
        })
}
// Descriptor and extra pointers are checked before the shared panic guard creates slices.
unsafe fn grid_run<T: Float, U, const N: usize>(
    names: &[&str],
    p: *const RmInterpGrid2<T>,
    extra: [(*const T, &'static str); N],
    out: *mut U,
    code: i32,
    cubic: bool,
    f: impl FnOnce([&[T]; 3], [usize; 2], Extrapolate) -> Result<U, Error>,
) -> Result<(), Fault> {
    if p.is_null() {
        return null("grid", names);
    }
    // SAFETY: caller supplies one readable aligned descriptor.
    let g = unsafe { *p };
    for (p, name) in [(g.x, "x"), (g.y, "y"), (g.z, "z")]
        .into_iter()
        .chain(extra)
    {
        if p.is_null() {
            return null(name, names);
        }
    }
    let body = |_: [&[T]; 0], ext: Extrapolate| -> Result<U, Error> {
        let nx = array_len::<T>(Some(g.nx), "nx")?;
        let ny = array_len::<T>(Some(g.ny), "ny")?;
        let n = array_len::<T>(nx.checked_mul(ny), "nx")?;
        let triple =
            |n: usize| array_len::<T>(n.checked_mul(2).and_then(|v| v.checked_add(n)), "nx");
        let lengths = if cubic {
            [triple(n)?, triple(nx.max(ny))?]
        } else {
            [0, 0]
        };
        let inputs = [(g.x, nx), (g.y, ny), (g.z, n)].map(|(p, n)| {
            // SAFETY: all pointers are non-null and lengths fit isize; caller supplies live aligned storage.
            unsafe { core::slice::from_raw_parts(p, n) }
        });
        f(inputs, lengths, ext)
    };
    // SAFETY: run uses no input slices here; caller supplies the documented output storage.
    unsafe { run::<T, U, 0>(names, 0, [], out, code, body) }
}
unsafe fn batch_run<T: Float>(
    names: &[&str],
    c: *const RmInterpCurve<T>,
    t: *const T,
    m: usize,
    out: *mut T,
    cubic: bool,
) -> Result<(), Fault> {
    if t.is_null() {
        return null("t", names);
    }
    if out.is_null() {
        return null("out", names);
    }
    let body = |[x, y, d]: [&[T]; 3], ext: Extrapolate| -> Result<(), Error> {
        let m = array_len::<T>(Some(m), "m")?;
        // SAFETY: t is non-null, m fits isize, and caller supplies a live readable array.
        let t = unsafe { core::slice::from_raw_parts(t, m) };
        // SAFETY: out is non-null, m fits isize, and caller supplies live disjoint writable storage.
        let out = unsafe { slice_mut(out, m) };
        if cubic {
            ricemath_interp::batch::cubic_values_sorted(&PiecewiseCubic::new(x, y, d, ext)?, t, out)
        } else {
            ricemath_interp::batch::linear_values_sorted(&Linear::new(x, y, ext)?, t, out)
        }
    };
    // SAFETY: curve validates descriptor and inputs; caller supplies disjoint output storage.
    unsafe { curve(names, c, &mut (), cubic, body) }
}
#[rustfmt::skip]
macro_rules! grid_batch_exports {
    ($t:ty, $linear:ident, $cubic:ident, $bilinear:ident, $slopes:ident, $bicubic:ident) => {
        grid_batch_exports!(@batch $t, $linear, false, "Evaluate linear values at sorted points; curve.d is ignored.");
        grid_batch_exports!(@batch $t, $cubic, true, "Evaluate cubic values at sorted points; curve.d has n slopes.");
        /// Evaluate [value, dz/dx, dz/dy], writing three outputs only on success.
        /// x/y have nx/ny values; z has nx*ny values. Null pointers return kind 9 even for zero counts.
        /// Overflow or excessive byte lengths return kind 6 for nx/ny with reason "is too large".
        /// Zero counts reach the core. `LengthMismatch` and `BufferTooShort` cannot occur.
        /// extrapolate must be 0 or 1; other codes return kind 6 named extrapolate.
        /// # Safety
        /// `detail` is null, or aligned and valid for a write of one struct, and it does not
        /// overlap another argument (not checked). Each thread or task uses its own struct
        /// for each call in progress.
        /// grid and its stated arrays must be readable, aligned and live; out holds three
        /// writable aligned values and overlaps no other array.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $bilinear(grid: *const RmInterpGrid2<$t>, px: $t, py: $t,
            extrapolate: i32, out: *mut $t, detail: *mut RmInterpErrorDetail) -> i32 {
            // SAFETY: caller supplies descriptor, readable grid arrays and disjoint output storage.
            let result = unsafe { grid_run(&["grid", if px.is_finite() { "px" } else { "p" }, if px.is_finite() { "p" } else { "py" }, "extrapolate", "out"], grid, [], out.cast::<[$t;3]>(), extrapolate, false, |[x,y,z], _, ext| {
                ricemath_interp::bilinear::bilinear(x,y,z,[px,py],ext)
            }) };
            // SAFETY: detail is null or meets the documented exclusive write contract.
            unsafe { finish(result, detail) }
        }
        /// Compute slopes in zx, zy, zxy blocks, each in z order.
        /// x/y have nx/ny values; z has nx*ny; slopes has 3*nx*ny; work has 3*max(nx,ny).
        /// Null pointers return kind 9 even for zero counts; zero counts otherwise reach the core.
        /// Overflow or excessive byte lengths return kind 6 for nx/ny with reason "is too large".
        /// `LengthMismatch` and `BufferTooShort` cannot occur. On error, slopes/work are unspecified.
        /// # Safety
        /// `detail` is null, or aligned and valid for a write of one struct, and it does not
        /// overlap another argument (not checked). Each thread or task uses its own struct
        /// for each call in progress.
        /// grid and its stated arrays must be readable, aligned and live. work/slopes hold the
        /// stated writable aligned counts. Each writable array overlaps no other array.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $slopes(grid: *const RmInterpGrid2<$t>, work: *mut $t, slopes: *mut $t, detail: *mut RmInterpErrorDetail) -> i32 {
            let body = |[x,y,z]: [&[$t]; 3], [ns,nw]: [usize; 2], _| {
                // SAFETY: grid_run checked nw; caller supplies disjoint writable work storage.
                let work = unsafe { slice_mut(work,nw) };
                // SAFETY: grid_run checked ns; caller supplies disjoint writable slope storage.
                let slopes = unsafe { slice_mut(slopes,ns) };
                ricemath_interp::bicubic::bicubic_slopes(x,y,z,work,slopes)
            };
            // SAFETY: caller supplies descriptor and disjoint writable arrays with the documented lengths.
            let result = unsafe { grid_run(&["grid","work","slopes"], grid, [(work.cast_const(), "work"), (slopes.cast_const(), "slopes")], &mut (), 0, true, body) };
            // SAFETY: detail is null or meets the documented exclusive write contract.
            unsafe { finish(result, detail) }
        }
        /// Evaluate [value, dz/dx, dz/dy], writing three outputs only on success.
        /// x/y have nx/ny values; z has nx*ny; slopes has 3*nx*ny in zx, zy, zxy blocks.
        /// Null pointers return kind 9 even for zero counts; zero counts otherwise reach the core.
        /// Overflow or excessive byte lengths return kind 6 for nx/ny with reason "is too large".
        /// `LengthMismatch` and `BufferTooShort` cannot occur. extrapolate must be 0 or 1 (else kind 6).
        /// # Safety
        /// `detail` is null, or aligned and valid for a write of one struct, and it does not
        /// overlap another argument (not checked). Each thread or task uses its own struct
        /// for each call in progress.
        /// grid, its stated arrays and slopes must be readable, aligned and live; out holds
        /// three writable aligned values and overlaps no other array.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $bicubic(grid: *const RmInterpGrid2<$t>, slopes: *const $t,
            px: $t, py: $t, extrapolate: i32, out: *mut $t, detail: *mut RmInterpErrorDetail) -> i32 {
            let body = |[x,y,z]: [&[$t]; 3], [ns,_]: [usize; 2], ext| {
                // SAFETY: grid_run checked ns; caller supplies live readable slope storage.
                let slopes = unsafe { core::slice::from_raw_parts(slopes,ns) };
                ricemath_interp::bicubic::bicubic(x,y,z,slopes,[px,py],ext)
            };
            // SAFETY: caller supplies descriptor, readable grid/slopes and disjoint output storage.
            let result = unsafe { grid_run(&["grid","slopes", if px.is_finite() { "px" } else { "p" }, if px.is_finite() { "p" } else { "py" }, "extrapolate", "out"], grid, [(slopes,"slopes")], out.cast::<[$t;3]>(), extrapolate, true, body) };
            // SAFETY: detail is null or meets the documented exclusive write contract.
            unsafe { finish(result, detail) }
        }
    };
    (@batch $t:ty, $name:ident, $cubic:literal, $doc:literal) => {
        #[doc = $doc]
        /// curve.x/y have n values; t/out have m values. Null pointers return kind 9 even for zero counts.
        /// n/m above `isize::MAX/size_of(T)` return 6 for n/m with reason "is too large".
        /// Zero counts reach the core. `LengthMismatch` and `BufferTooShort` cannot occur.
        /// Invalid extrapolate codes return 6. On error, values before the bad point are written.
        /// # Safety
        /// `detail` is null, or aligned and valid for a write of one struct, and it does not
        /// overlap another argument (not checked). Each thread or task uses its own struct
        /// for each call in progress.
        /// curve and its stated arrays and t must be readable, aligned and live; out holds m
        /// writable aligned values and overlaps no other array.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name(curve: *const RmInterpCurve<$t>, t: *const $t, m: usize, out: *mut $t, detail: *mut RmInterpErrorDetail) -> i32 {
            // SAFETY: caller supplies the documented descriptor and disjoint arrays.
            let result = unsafe { batch_run(&["curve","t","m","out"],curve,t,m,out,$cubic) };
            // SAFETY: detail is null or meets the documented exclusive write contract.
            unsafe { finish(result, detail) }
        }
    };
}
#[rustfmt::skip]
grid_batch_exports!(f64, rm_interp_linear_values_sorted, rm_interp_cubic_values_sorted,
    rm_interp_bilinear, rm_interp_bicubic_slopes, rm_interp_bicubic);
#[rustfmt::skip]
grid_batch_exports!(f32, rm_interp_linear_values_sorted_f32, rm_interp_cubic_values_sorted_f32,
    rm_interp_bilinear_f32, rm_interp_bicubic_slopes_f32, rm_interp_bicubic_f32);

// ---- B-splines and smoothing splines -------------------------------------------------------
// Every array has its own length argument; the core checks the length rules and reports them.
// Required pointers that are null return kind 9. A byte length above isize::MAX returns kind 6.
unsafe fn spl_check<T>(
    p: *const T,
    n: usize,
    name: &'static str,
    names: &[&str],
) -> Result<(), Fault> {
    if p.is_null() {
        return null(name, names);
    }
    if n > isize::MAX as usize / size_of::<T>() {
        return Err(fault_of(
            &Error::InvalidInput {
                name,
                reason: "is too large",
            },
            error_code(6, name, names),
        ));
    }
    Ok(())
}
// The caller supplies live, aligned storage of n elements; null and size were checked.
unsafe fn spl_rd<'a, T>(
    p: *const T,
    n: usize,
    name: &'static str,
    names: &[&str],
) -> Result<&'a [T], Fault> {
    // SAFETY: spl_check validated p and n; the caller guarantees live aligned storage.
    unsafe { spl_check(p, n, name, names)? };
    // SAFETY: same contract as above.
    Ok(unsafe { core::slice::from_raw_parts(p, n) })
}
// As spl_rd, with exclusive writable storage that overlaps no other argument.
unsafe fn spl_wr<'a, T>(
    p: *mut T,
    n: usize,
    name: &'static str,
    names: &[&str],
) -> Result<&'a mut [T], Fault> {
    // SAFETY: spl_check validated p and n; the caller guarantees exclusive writable storage.
    unsafe { spl_check(p, n, name, names)? };
    // SAFETY: same contract as above.
    Ok(unsafe { core::slice::from_raw_parts_mut(p, n) })
}
// Optional input: a null pointer with a zero count is an empty slice.
unsafe fn spl_rd_opt<'a, T>(
    p: *const T,
    n: usize,
    name: &'static str,
    names: &[&str],
) -> Result<&'a [T], Fault> {
    if p.is_null() && n == 0 {
        return Ok(&[]);
    }
    // SAFETY: same contract as spl_rd.
    unsafe { spl_rd(p, n, name, names) }
}
fn spl_core<U>(names: &[&str], r: Result<U, Error>) -> Result<U, Fault> {
    r.map_err(|e| fault_of(&e, core_code(&e, names)))
}
// Run the body, turn a panic into kind 10, and write the detail once.
unsafe fn spl_guard(
    detail: *mut RmInterpErrorDetail,
    f: impl FnOnce() -> Result<(), Fault>,
) -> i32 {
    let result = match catch_unwind(AssertUnwindSafe(f)) {
        Ok(r) => r,
        Err(_) => Err(fault_of(
            &Error::InvalidInput {
                name: "",
                reason: "the library had an internal error",
            },
            10,
        )),
    };
    // SAFETY: detail is null or meets the documented exclusive write contract.
    unsafe { finish(result, detail) }
}
fn spl_out<T>(p: *mut T, name: &'static str, names: &[&str]) -> Result<(), Fault> {
    if p.is_null() {
        null(name, names)
    } else {
        Ok(())
    }
}

/// Length of the work array of the B-spline fits (`n_coef * (3k + 2)`; `usize::MAX` on overflow).
#[unsafe(no_mangle)]
pub extern "C" fn rm_interp_bspline_work_len(n_coef: usize, k: usize) -> usize {
    k.checked_mul(3)
        .and_then(|v| v.checked_add(2))
        .and_then(|v| v.checked_mul(n_coef))
        .unwrap_or(usize::MAX)
}
/// Length of the work array of the smoothing splines (`7 * n`; `usize::MAX` on overflow).
#[unsafe(no_mangle)]
pub extern "C" fn rm_interp_smoothing_spline_work_len(n: usize) -> usize {
    n.saturating_mul(7)
}

#[rustfmt::skip]
macro_rules! spline_exports {
    ($t:ty, $sfx:literal, $basis:ident, $basis_d:ident, $value:ident, $deriv:ident, $integral:ident,
     $insert:ident, $ik:ident, $ip:ident, $ie:ident, $ls:ident, $sl:ident, $ss:ident, $sg:ident) => {
        /// Basis functions that are not 0 at x. out has nout >= k+1 values; *span gets the span index.
        /// # Safety
        /// Pointers are valid for the counts given; out overlaps no other array; detail is null or writable.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $basis(t: *const $t, nt: usize, k: usize, x: $t, out: *mut $t,
            nout: usize, span: *mut usize, detail: *mut RmInterpErrorDetail) -> i32 {
            let names = ["t", "nt", "k", "x", "out", "nout", "span"];
            // SAFETY: the caller upholds the documented pointer contracts.
            unsafe { spl_guard(detail, || {
                let t = spl_rd(t, nt, "t", &names)?;
                let out = spl_wr(out, nout, "out", &names)?;
                spl_out(span, "span", &names)?;
                let s = spl_core(&names, ricemath_interp::bspline::bspline_basis(t, k, x, out))?;
                span.write(s);
                Ok(())
            }) }
        }
        /// Basis derivatives of orders 0 to `order`; out has nout >= (order+1)*(k+1) values.
        /// # Safety
        /// As for the basis export.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $basis_d(t: *const $t, nt: usize, k: usize, x: $t, order: usize,
            out: *mut $t, nout: usize, span: *mut usize, detail: *mut RmInterpErrorDetail) -> i32 {
            let names = ["t", "nt", "k", "x", "order", "out", "nout", "span"];
            // SAFETY: the caller upholds the documented pointer contracts.
            unsafe { spl_guard(detail, || {
                let t = spl_rd(t, nt, "t", &names)?;
                let out = spl_wr(out, nout, "out", &names)?;
                spl_out(span, "span", &names)?;
                let s = spl_core(&names, ricemath_interp::bspline::bspline_basis_derivs(t, k, x, order, out))?;
                span.write(s);
                Ok(())
            }) }
        }
        /// Value of a B-spline at x.
        /// # Safety
        /// t has nt and c has nc readable values; out is writable; detail is null or writable.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $value(t: *const $t, nt: usize, c: *const $t, nc: usize, k: usize,
            x: $t, out: *mut $t, detail: *mut RmInterpErrorDetail) -> i32 {
            let names = ["t", "nt", "c", "nc", "k", "x", "out"];
            // SAFETY: the caller upholds the documented pointer contracts.
            unsafe { spl_guard(detail, || {
                let t = spl_rd(t, nt, "t", &names)?;
                let c = spl_rd(c, nc, "c", &names)?;
                spl_out(out, "out", &names)?;
                let v = spl_core(&names, ricemath_interp::bspline::bspline_value(t, c, k, x))?;
                out.write(v);
                Ok(())
            }) }
        }
        /// Derivative of order `order` of a B-spline; extrapolate is 0 (error) or 1 (end piece).
        /// # Safety
        /// As for the value export.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $deriv(t: *const $t, nt: usize, c: *const $t, nc: usize, k: usize,
            x: $t, order: usize, extrapolate: i32, out: *mut $t, detail: *mut RmInterpErrorDetail) -> i32 {
            let names = ["t", "nt", "c", "nc", "k", "x", "order", "extrapolate", "out"];
            // SAFETY: the caller upholds the documented pointer contracts.
            unsafe { spl_guard(detail, || {
                let t = spl_rd(t, nt, "t", &names)?;
                let c = spl_rd(c, nc, "c", &names)?;
                spl_out(out, "out", &names)?;
                let ext = extrapolate_from_code(extrapolate).ok_or_else(|| fault_of(
                    &Error::InvalidInput { name: "extrapolate", reason: "must be 0 (error) or 1 (end piece)" },
                    error_code(6, "extrapolate", &names)))?;
                let v = spl_core(&names, ricemath_interp::bspline::bspline_derivative(t, c, k, x, order, ext))?;
                out.write(v);
                Ok(())
            }) }
        }
        /// Integral of a B-spline from a to b.
        /// # Safety
        /// As for the value export.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $integral(t: *const $t, nt: usize, c: *const $t, nc: usize, k: usize,
            a: $t, b: $t, out: *mut $t, detail: *mut RmInterpErrorDetail) -> i32 {
            let names = ["t", "nt", "c", "nc", "k", "a", "b", "out"];
            // SAFETY: the caller upholds the documented pointer contracts.
            unsafe { spl_guard(detail, || {
                let t = spl_rd(t, nt, "t", &names)?;
                let c = spl_rd(c, nc, "c", &names)?;
                spl_out(out, "out", &names)?;
                let v = spl_core(&names, ricemath_interp::bspline::bspline_integral(t, c, k, a, b))?;
                out.write(v);
                Ok(())
            }) }
        }
        /// Insert the knot x: `t_out` has nt+1 and `c_out` has nc+1 values.
        /// # Safety
        /// Inputs are readable for their counts; outputs are writable, disjoint from every other array.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $insert(t: *const $t, nt: usize, c: *const $t, nc: usize, k: usize,
            x: $t, t_out: *mut $t, nt_out: usize, c_out: *mut $t, nc_out: usize,
            detail: *mut RmInterpErrorDetail) -> i32 {
            let names = ["t", "nt", "c", "nc", "k", "x", "t_out", "nt_out", "c_out", "nc_out"];
            // SAFETY: the caller upholds the documented pointer contracts.
            unsafe { spl_guard(detail, || {
                let t = spl_rd(t, nt, "t", &names)?;
                let c = spl_rd(c, nc, "c", &names)?;
                let t_out = spl_wr(t_out, nt_out, "t_out", &names)?;
                let c_out = spl_wr(c_out, nc_out, "c_out", &names)?;
                spl_core(&names, ricemath_interp::bspline::bspline_insert_knot(t, c, k, x, t_out, c_out))
            }) }
        }
        /// Interpolate with given knots t (nt values): c has nc = nt-k-1 values; work has nwork values.
        /// # Safety
        /// As for the insert export.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $ik(t: *const $t, nt: usize, x: *const $t, y: *const $t, n: usize,
            k: usize, c: *mut $t, nc: usize, work: *mut $t, nwork: usize,
            detail: *mut RmInterpErrorDetail) -> i32 {
            let names = ["t", "nt", "x", "y", "n", "k", "c", "nc", "work", "nwork"];
            // SAFETY: the caller upholds the documented pointer contracts.
            unsafe { spl_guard(detail, || {
                let t = spl_rd(t, nt, "t", &names)?;
                let x = spl_rd(x, n, "x", &names)?;
                let y = spl_rd(y, n, "y", &names)?;
                let c = spl_wr(c, nc, "c", &names)?;
                let work = spl_wr(work, nwork, "work", &names)?;
                spl_core(&names, ricemath_interp::bspline::bspline_interpolate_knots(t, x, y, k, c, work))
            }) }
        }
        /// Not-a-knot interpolation: t has nt = n+k+1, c has nc = n, work has nwork >= n*(3k+2) values.
        /// # Safety
        /// As for the insert export.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $ip(x: *const $t, y: *const $t, n: usize, k: usize,
            t: *mut $t, nt: usize, c: *mut $t, nc: usize, work: *mut $t, nwork: usize,
            detail: *mut RmInterpErrorDetail) -> i32 {
            let names = ["x", "y", "n", "k", "t", "nt", "c", "nc", "work", "nwork"];
            // SAFETY: the caller upholds the documented pointer contracts.
            unsafe { spl_guard(detail, || {
                let x = spl_rd(x, n, "x", &names)?;
                let y = spl_rd(y, n, "y", &names)?;
                let t = spl_wr(t, nt, "t", &names)?;
                let c = spl_wr(c, nc, "c", &names)?;
                let work = spl_wr(work, nwork, "work", &names)?;
                spl_core(&names, ricemath_interp::bspline::bspline_interpolate(x, y, k, t, c, work))
            }) }
        }
        /// Interpolation with an end condition: end 0 not-a-knot, 1 natural, 2 clamped (odd k).
        /// left and right have nend = (k-1)/2 values for end 2; they may be null when nend is 0.
        /// For end 1 and 2: nt = n+2k and nc = n+k-1.
        /// # Safety
        /// As for the insert export.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $ie(x: *const $t, y: *const $t, n: usize, k: usize, end: i32,
            left: *const $t, right: *const $t, nend: usize, t: *mut $t, nt: usize,
            c: *mut $t, nc: usize, work: *mut $t, nwork: usize,
            detail: *mut RmInterpErrorDetail) -> i32 {
            let names = ["x", "y", "n", "k", "end", "left", "right", "nend", "t", "nt", "c", "nc", "work", "nwork"];
            // SAFETY: the caller upholds the documented pointer contracts.
            unsafe { spl_guard(detail, || {
                let x = spl_rd(x, n, "x", &names)?;
                let y = spl_rd(y, n, "y", &names)?;
                let left = spl_rd_opt(left, nend, "left", &names)?;
                let right = spl_rd_opt(right, nend, "right", &names)?;
                let t = spl_wr(t, nt, "t", &names)?;
                let c = spl_wr(c, nc, "c", &names)?;
                let work = spl_wr(work, nwork, "work", &names)?;
                let end = match end {
                    0 => ricemath_interp::bspline::BsplineEnd::NotAKnot,
                    1 => ricemath_interp::bspline::BsplineEnd::Natural,
                    2 => ricemath_interp::bspline::BsplineEnd::Clamped { left, right },
                    _ => return Err(fault_of(
                        &Error::InvalidInput { name: "end", reason: "kind must be 0 to 2" },
                        error_code(6, "end", &names))),
                };
                spl_core(&names, ricemath_interp::bspline::bspline_interpolate_end(x, y, k, end, t, c, work))
            }) }
        }
        /// Least-squares fit with given knots t (nt values): c has nc = nt-k-1 values.
        /// # Safety
        /// As for the insert export.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $ls(t: *const $t, nt: usize, x: *const $t, y: *const $t, n: usize,
            k: usize, c: *mut $t, nc: usize, work: *mut $t, nwork: usize,
            detail: *mut RmInterpErrorDetail) -> i32 {
            let names = ["t", "nt", "x", "y", "n", "k", "c", "nc", "work", "nwork"];
            // SAFETY: the caller upholds the documented pointer contracts.
            unsafe { spl_guard(detail, || {
                let t = spl_rd(t, nt, "t", &names)?;
                let x = spl_rd(x, n, "x", &names)?;
                let y = spl_rd(y, n, "y", &names)?;
                let c = spl_wr(c, nc, "c", &names)?;
                let work = spl_wr(work, nwork, "work", &names)?;
                spl_core(&names, ricemath_interp::bspline::bspline_least_squares(t, x, y, k, c, work))
            }) }
        }
        spline_exports!(@smooth $t, $sl, "lambda", lambda,
            "Smoothing spline for a given lambda (0 or more). w may be null (unit weights).");
        spline_exports!(@smooth $t, $ss, "target", target,
            "Smoothing spline whose squared error equals target.");
        spline_exports!(@smooth $t, $sg, "", gcv,
            "Smoothing spline with lambda chosen by generalized cross-validation.");
    };
    (@smooth $t:ty, $name:ident, $param:literal, $kind:ident, $doc:literal) => {
        #[doc = $doc]
        /// fit and slopes have n values; work has nwork >= 7*n; info gets 3 values: lambda, edf, sse.
        /// The parameter argument is absent for the gcv export.
        /// # Safety
        /// Inputs are readable for n values (w may be null); outputs are writable and disjoint.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name(x: *const $t, y: *const $t, w: *const $t, n: usize,
            param: $t, fit: *mut $t, slopes: *mut $t, work: *mut $t, nwork: usize,
            info: *mut $t, detail: *mut RmInterpErrorDetail) -> i32 {
            let names = ["x", "y", "w", "n", $param, "fit", "slopes", "work", "nwork", "info"];
            // SAFETY: the caller upholds the documented pointer contracts.
            unsafe { spl_guard(detail, || {
                let x = spl_rd(x, n, "x", &names)?;
                let y = spl_rd(y, n, "y", &names)?;
                let w = if w.is_null() { None } else { Some(spl_rd(w, n, "w", &names)?) };
                let fit = spl_wr(fit, n, "fit", &names)?;
                let slopes = spl_wr(slopes, n, "slopes", &names)?;
                let work = spl_wr(work, nwork, "work", &names)?;
                spl_out(info, "info", &names)?;
                let r = spline_exports!(@call $kind, x, y, w, param, fit, slopes, work);
                let r = spl_core(&names, r)?;
                info.write(r.lambda());
                info.add(1).write(r.edf());
                info.add(2).write(r.sse());
                Ok(())
            }) }
        }
    };
    (@call lambda, $x:ident, $y:ident, $w:ident, $p:ident, $f:ident, $s:ident, $k:ident) => {
        ricemath_interp::smoothing::smoothing_spline_lambda($x, $y, $w, $p, $f, $s, $k)
    };
    (@call target, $x:ident, $y:ident, $w:ident, $p:ident, $f:ident, $s:ident, $k:ident) => {
        ricemath_interp::smoothing::smoothing_spline_sse($x, $y, $w, $p, $f, $s, $k)
    };
    (@call gcv, $x:ident, $y:ident, $w:ident, $p:ident, $f:ident, $s:ident, $k:ident) => {{
        let _ = $p;
        ricemath_interp::smoothing::smoothing_spline_gcv($x, $y, $w, $f, $s, $k)
    }};
}
spline_exports!(
    f64,
    "",
    rm_interp_bspline_basis,
    rm_interp_bspline_basis_derivs,
    rm_interp_bspline_value,
    rm_interp_bspline_derivative,
    rm_interp_bspline_integral,
    rm_interp_bspline_insert_knot,
    rm_interp_bspline_interpolate_knots,
    rm_interp_bspline_interpolate,
    rm_interp_bspline_interpolate_end,
    rm_interp_bspline_least_squares,
    rm_interp_smoothing_spline_lambda,
    rm_interp_smoothing_spline_sse,
    rm_interp_smoothing_spline_gcv
);
spline_exports!(
    f32,
    "_f32",
    rm_interp_bspline_basis_f32,
    rm_interp_bspline_basis_derivs_f32,
    rm_interp_bspline_value_f32,
    rm_interp_bspline_derivative_f32,
    rm_interp_bspline_integral_f32,
    rm_interp_bspline_insert_knot_f32,
    rm_interp_bspline_interpolate_knots_f32,
    rm_interp_bspline_interpolate_f32,
    rm_interp_bspline_interpolate_end_f32,
    rm_interp_bspline_least_squares_f32,
    rm_interp_smoothing_spline_lambda_f32,
    rm_interp_smoothing_spline_sse_f32,
    rm_interp_smoothing_spline_gcv_f32
);
// ---- Derivatives and values with uncertainty ----------------------------------------------
/// Generates the finite-difference and uncertainty exports for one float type.
macro_rules! deriv_exports {
    ($t:ty, $fd_weights:ident, $fd_weights_all_orders:ident, $fd_stencil_uniform:ident, $derivative_sampled:ident, $derivative_at:ident, $derivative_sampled_u:ident, $derivative_at_u:ident, $noise_gain:ident, $influence_weights_linear:ident, $influence_weights_cubic:ident, $linear_u:ident, $linear_u_cov:ident, $linear_u_xq:ident, $covariance_between_linear:ident, $cubic_u:ident, $cubic_u_cov:ident, $cubic_u_xq:ident, $covariance_between_cubic:ident) => {
        /// Weights of the derivative of order `derivative_order` at x0 for the nodes: out has `n_nodes` values.
        /// Null pointers return kind 9; the core reports length and value errors.
        /// # Safety
        /// As for the other exports: pointers are live and aligned; writable arrays are disjoint; `detail` is null or exclusive.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $fd_weights(
            x0: $t,
            nodes: *const $t,
            n_nodes: usize,
            derivative_order: usize,
            out: *mut $t,
            n_out: usize,
            work: *mut $t,
            n_work: usize,
            detail: *mut RmInterpErrorDetail,
        ) -> i32 {
            let names = [
                "x0",
                "nodes",
                "n_nodes",
                "derivative_order",
                "out",
                "n_out",
                "work",
                "n_work",
            ];
            // SAFETY: the caller upholds the documented pointer contracts.
            unsafe {
                spl_guard(detail, || {
                    let nodes = spl_rd(nodes, n_nodes, "nodes", &names)?;
                    let out = spl_wr(out, n_out, "out", &names)?;
                    let work = spl_wr(work, n_work, "work", &names)?;
                    spl_core(
                        &names,
                        ricemath_interp::fd_weights::fd_weights(
                            x0,
                            nodes,
                            derivative_order,
                            out,
                            work,
                        ),
                    )?;
                    Ok(())
                })
            }
        }
        /// Weights of all orders 0..=`max_order`: out has (`max_order`+1)*`n_nodes` values, row m for order m.
        /// Null pointers return kind 9; the core reports length and value errors.
        /// # Safety
        /// As for the other exports: pointers are live and aligned; writable arrays are disjoint; `detail` is null or exclusive.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $fd_weights_all_orders(
            x0: $t,
            nodes: *const $t,
            n_nodes: usize,
            max_order: usize,
            out: *mut $t,
            n_out: usize,
            detail: *mut RmInterpErrorDetail,
        ) -> i32 {
            let names = ["x0", "nodes", "n_nodes", "max_order", "out", "n_out"];
            // SAFETY: the caller upholds the documented pointer contracts.
            unsafe {
                spl_guard(detail, || {
                    let nodes = spl_rd(nodes, n_nodes, "nodes", &names)?;
                    let out = spl_wr(out, n_out, "out", &names)?;
                    spl_core(
                        &names,
                        ricemath_interp::fd_weights::fd_weights_all_orders(
                            x0, nodes, max_order, out,
                        ),
                    )?;
                    Ok(())
                })
            }
        }
        /// Weights of a standard stencil on spacing 1 (kind 0 central, 1 forward, 2 backward); *count gets the number of points.
        /// Null pointers return kind 9; the core reports length and value errors.
        /// # Safety
        /// As for the other exports: pointers are live and aligned; writable arrays are disjoint; `detail` is null or exclusive.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $fd_stencil_uniform(
            derivative_order: usize,
            accuracy_order: usize,
            kind: i32,
            out: *mut $t,
            n_out: usize,
            count: *mut usize,
            detail: *mut RmInterpErrorDetail,
        ) -> i32 {
            let names = [
                "derivative_order",
                "accuracy_order",
                "kind",
                "out",
                "n_out",
                "count",
            ];
            // SAFETY: the caller upholds the documented pointer contracts.
            unsafe {
                spl_guard(detail, || {
                    let out = spl_wr(out, n_out, "out", &names)?;
                    spl_out(count, "count", &names)?;
                    let kind = match kind {
                        0 => ricemath_interp::fd_weights::StencilKind::Central,
                        1 => ricemath_interp::fd_weights::StencilKind::Forward,
                        2 => ricemath_interp::fd_weights::StencilKind::Backward,
                        _ => {
                            return spl_core(
                                &names,
                                Err(Error::InvalidInput {
                                    name: "kind",
                                    reason: "must be 0 (central), 1 (forward) or 2 (backward)",
                                }),
                            );
                        }
                    };
                    let m = spl_core(
                        &names,
                        ricemath_interp::fd_weights::fd_stencil_uniform(
                            derivative_order,
                            accuracy_order,
                            kind,
                            out,
                        ),
                    )?;
                    count.write(m);
                    Ok(())
                })
            }
        }
        /// Derivative of sampled data at every sample: out has `n_x` values.
        /// Null pointers return kind 9; the core reports length and value errors.
        /// # Safety
        /// As for the other exports: pointers are live and aligned; writable arrays are disjoint; `detail` is null or exclusive.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $derivative_sampled(
            x: *const $t,
            n_x: usize,
            y: *const $t,
            n_y: usize,
            derivative_order: usize,
            points: usize,
            out: *mut $t,
            n_out: usize,
            detail: *mut RmInterpErrorDetail,
        ) -> i32 {
            let names = [
                "x",
                "n_x",
                "y",
                "n_y",
                "derivative_order",
                "points",
                "out",
                "n_out",
            ];
            // SAFETY: the caller upholds the documented pointer contracts.
            unsafe {
                spl_guard(detail, || {
                    let x = spl_rd(x, n_x, "x", &names)?;
                    let y = spl_rd(y, n_y, "y", &names)?;
                    let out = spl_wr(out, n_out, "out", &names)?;
                    spl_core(
                        &names,
                        ricemath_interp::fd_weights::derivative_sampled(
                            x,
                            y,
                            derivative_order,
                            points,
                            out,
                        ),
                    )?;
                    Ok(())
                })
            }
        }
        /// Derivative of sampled data at xq (inside the data); out: 1 value.
        /// Null pointers return kind 9; the core reports length and value errors.
        /// # Safety
        /// As for the other exports: pointers are live and aligned; writable arrays are disjoint; `detail` is null or exclusive.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $derivative_at(
            x: *const $t,
            n_x: usize,
            y: *const $t,
            n_y: usize,
            xq: $t,
            derivative_order: usize,
            points: usize,
            out: *mut $t,
            detail: *mut RmInterpErrorDetail,
        ) -> i32 {
            let names = [
                "x",
                "n_x",
                "y",
                "n_y",
                "xq",
                "derivative_order",
                "points",
                "out",
            ];
            // SAFETY: the caller upholds the documented pointer contracts.
            unsafe {
                spl_guard(detail, || {
                    let x = spl_rd(x, n_x, "x", &names)?;
                    let y = spl_rd(y, n_y, "y", &names)?;
                    spl_out(out, "out", &names)?;
                    let r = spl_core(
                        &names,
                        ricemath_interp::fd_weights::derivative_at(
                            x,
                            y,
                            xq,
                            derivative_order,
                            points,
                        ),
                    )?;
                    out.write(r);
                    Ok(())
                })
            }
        }
        /// Derivative and its uncertainty at every sample: out and `out_u` have `n_x` values.
        /// Null pointers return kind 9; the core reports length and value errors.
        /// # Safety
        /// As for the other exports: pointers are live and aligned; writable arrays are disjoint; `detail` is null or exclusive.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $derivative_sampled_u(
            x: *const $t,
            n_x: usize,
            y: *const $t,
            n_y: usize,
            u_y: *const $t,
            n_u_y: usize,
            derivative_order: usize,
            points: usize,
            out: *mut $t,
            n_out: usize,
            out_u: *mut $t,
            n_out_u: usize,
            detail: *mut RmInterpErrorDetail,
        ) -> i32 {
            let names = [
                "x",
                "n_x",
                "y",
                "n_y",
                "u_y",
                "n_u_y",
                "derivative_order",
                "points",
                "out",
                "n_out",
                "out_u",
                "n_out_u",
            ];
            // SAFETY: the caller upholds the documented pointer contracts.
            unsafe {
                spl_guard(detail, || {
                    let x = spl_rd(x, n_x, "x", &names)?;
                    let y = spl_rd(y, n_y, "y", &names)?;
                    let u_y = spl_rd(u_y, n_u_y, "u_y", &names)?;
                    let out = spl_wr(out, n_out, "out", &names)?;
                    let out_u = spl_wr(out_u, n_out_u, "out_u", &names)?;
                    spl_core(
                        &names,
                        ricemath_interp::fd_weights::derivative_sampled_u(
                            x,
                            y,
                            u_y,
                            derivative_order,
                            points,
                            out,
                            out_u,
                        ),
                    )?;
                    Ok(())
                })
            }
        }
        /// Derivative and its uncertainty at xq; out: 2 values (value, uncertainty).
        /// Null pointers return kind 9; the core reports length and value errors.
        /// # Safety
        /// As for the other exports: pointers are live and aligned; writable arrays are disjoint; `detail` is null or exclusive.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $derivative_at_u(
            x: *const $t,
            n_x: usize,
            y: *const $t,
            n_y: usize,
            u_y: *const $t,
            n_u_y: usize,
            xq: $t,
            derivative_order: usize,
            points: usize,
            out: *mut $t,
            detail: *mut RmInterpErrorDetail,
        ) -> i32 {
            let names = [
                "x",
                "n_x",
                "y",
                "n_y",
                "u_y",
                "n_u_y",
                "xq",
                "derivative_order",
                "points",
                "out",
            ];
            // SAFETY: the caller upholds the documented pointer contracts.
            unsafe {
                spl_guard(detail, || {
                    let x = spl_rd(x, n_x, "x", &names)?;
                    let y = spl_rd(y, n_y, "y", &names)?;
                    let u_y = spl_rd(u_y, n_u_y, "u_y", &names)?;
                    spl_out(out, "out", &names)?;
                    let r = spl_core(
                        &names,
                        ricemath_interp::fd_weights::derivative_at_u(
                            x,
                            y,
                            u_y,
                            xq,
                            derivative_order,
                            points,
                        ),
                    )?;
                    out.write(r.0);
                    out.add(1).write(r.1);
                    Ok(())
                })
            }
        }
        /// Noise gain sqrt(sum w^2) of a weight table; out: 1 value.
        /// Null pointers return kind 9; the core reports length and value errors.
        /// # Safety
        /// As for the other exports: pointers are live and aligned; writable arrays are disjoint; `detail` is null or exclusive.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $noise_gain(
            weights: *const $t,
            n_weights: usize,
            out: *mut $t,
            detail: *mut RmInterpErrorDetail,
        ) -> i32 {
            let names = ["weights", "n_weights", "out"];
            // SAFETY: the caller upholds the documented pointer contracts.
            unsafe {
                spl_guard(detail, || {
                    let weights = spl_rd(weights, n_weights, "weights", &names)?;
                    spl_out(out, "out", &names)?;
                    out.write(ricemath_interp::fd_weights::noise_gain(weights));
                    Ok(())
                })
            }
        }
        /// Weights of the table values for linear interpolation at xq: out has `n_x` values.
        /// Null pointers return kind 9; the core reports length and value errors.
        /// # Safety
        /// As for the other exports: pointers are live and aligned; writable arrays are disjoint; `detail` is null or exclusive.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $influence_weights_linear(
            x: *const $t,
            n_x: usize,
            xq: $t,
            out: *mut $t,
            n_out: usize,
            detail: *mut RmInterpErrorDetail,
        ) -> i32 {
            let names = ["x", "n_x", "xq", "out", "n_out"];
            // SAFETY: the caller upholds the documented pointer contracts.
            unsafe {
                spl_guard(detail, || {
                    let x = spl_rd(x, n_x, "x", &names)?;
                    let out = spl_wr(out, n_out, "out", &names)?;
                    spl_core(
                        &names,
                        ricemath_interp::uncertain::influence_weights_linear(x, xq, out),
                    )?;
                    Ok(())
                })
            }
        }
        /// Weights of the table values for the cubic spline at xq: out has `n_x` values; work needs 3*`n_x`.
        /// Null pointers return kind 9; the core reports length and value errors.
        /// # Safety
        /// As for the other exports: pointers are live and aligned; writable arrays are disjoint; `detail` is null or exclusive.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $influence_weights_cubic(
            x: *const $t,
            n_x: usize,
            end: RmInterpEnd<$t>,
            xq: $t,
            out: *mut $t,
            n_out: usize,
            work: *mut $t,
            n_work: usize,
            detail: *mut RmInterpErrorDetail,
        ) -> i32 {
            let names = ["x", "n_x", "end", "xq", "out", "n_out", "work", "n_work"];
            // SAFETY: the caller upholds the documented pointer contracts.
            unsafe {
                spl_guard(detail, || {
                    let x = spl_rd(x, n_x, "x", &names)?;
                    let end =
                        end_from_code(end.kind, end.left, end.right).ok_or(Error::InvalidInput {
                            name: "end",
                            reason: "kind must be 0 to 3",
                        });
                    let end = spl_core(&names, end)?;
                    let out = spl_wr(out, n_out, "out", &names)?;
                    let work = spl_wr(work, n_work, "work", &names)?;
                    spl_core(
                        &names,
                        ricemath_interp::uncertain::influence_weights_cubic(x, end, xq, out, work),
                    )?;
                    Ok(())
                })
            }
        }
        /// Linear interpolation with uncertainty from independent `u_y`; out: 2 values (value, uncertainty).
        /// Null pointers return kind 9; the core reports length and value errors.
        /// # Safety
        /// As for the other exports: pointers are live and aligned; writable arrays are disjoint; `detail` is null or exclusive.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $linear_u(
            x: *const $t,
            n_x: usize,
            y: *const $t,
            n_y: usize,
            u_y: *const $t,
            n_u_y: usize,
            xq: $t,
            out: *mut $t,
            detail: *mut RmInterpErrorDetail,
        ) -> i32 {
            let names = ["x", "n_x", "y", "n_y", "u_y", "n_u_y", "xq", "out"];
            // SAFETY: the caller upholds the documented pointer contracts.
            unsafe {
                spl_guard(detail, || {
                    let x = spl_rd(x, n_x, "x", &names)?;
                    let y = spl_rd(y, n_y, "y", &names)?;
                    let u_y = spl_rd(u_y, n_u_y, "u_y", &names)?;
                    spl_out(out, "out", &names)?;
                    let r = spl_core(&names, ricemath_interp::uncertain::linear_u(x, y, u_y, xq))?;
                    out.write(r.0);
                    out.add(1).write(r.1);
                    Ok(())
                })
            }
        }
        /// Linear interpolation with uncertainty from a covariance matrix (`n_x`*`n_x`, row-major); out: 2 values.
        /// Null pointers return kind 9; the core reports length and value errors.
        /// # Safety
        /// As for the other exports: pointers are live and aligned; writable arrays are disjoint; `detail` is null or exclusive.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $linear_u_cov(
            x: *const $t,
            n_x: usize,
            y: *const $t,
            n_y: usize,
            cov: *const $t,
            n_cov: usize,
            xq: $t,
            out: *mut $t,
            detail: *mut RmInterpErrorDetail,
        ) -> i32 {
            let names = ["x", "n_x", "y", "n_y", "cov", "n_cov", "xq", "out"];
            // SAFETY: the caller upholds the documented pointer contracts.
            unsafe {
                spl_guard(detail, || {
                    let x = spl_rd(x, n_x, "x", &names)?;
                    let y = spl_rd(y, n_y, "y", &names)?;
                    let cov = spl_rd(cov, n_cov, "cov", &names)?;
                    spl_out(out, "out", &names)?;
                    let r = spl_core(
                        &names,
                        ricemath_interp::uncertain::linear_u_cov(x, y, cov, xq),
                    )?;
                    out.write(r.0);
                    out.add(1).write(r.1);
                    Ok(())
                })
            }
        }
        /// Linear interpolation with uncertainty of the table and of xq; out: 2 values.
        /// Null pointers return kind 9; the core reports length and value errors.
        /// # Safety
        /// As for the other exports: pointers are live and aligned; writable arrays are disjoint; `detail` is null or exclusive.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $linear_u_xq(
            x: *const $t,
            n_x: usize,
            y: *const $t,
            n_y: usize,
            u_y: *const $t,
            n_u_y: usize,
            xq: $t,
            u_xq: $t,
            out: *mut $t,
            detail: *mut RmInterpErrorDetail,
        ) -> i32 {
            let names = ["x", "n_x", "y", "n_y", "u_y", "n_u_y", "xq", "u_xq", "out"];
            // SAFETY: the caller upholds the documented pointer contracts.
            unsafe {
                spl_guard(detail, || {
                    let x = spl_rd(x, n_x, "x", &names)?;
                    let y = spl_rd(y, n_y, "y", &names)?;
                    let u_y = spl_rd(u_y, n_u_y, "u_y", &names)?;
                    spl_out(out, "out", &names)?;
                    let r = spl_core(
                        &names,
                        ricemath_interp::uncertain::linear_u_xq(x, y, u_y, xq, u_xq),
                    )?;
                    out.write(r.0);
                    out.add(1).write(r.1);
                    Ok(())
                })
            }
        }
        /// Covariance of the linear values at xq1 and xq2; out: 1 value.
        /// Null pointers return kind 9; the core reports length and value errors.
        /// # Safety
        /// As for the other exports: pointers are live and aligned; writable arrays are disjoint; `detail` is null or exclusive.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $covariance_between_linear(
            x: *const $t,
            n_x: usize,
            u_y: *const $t,
            n_u_y: usize,
            xq1: $t,
            xq2: $t,
            out: *mut $t,
            detail: *mut RmInterpErrorDetail,
        ) -> i32 {
            let names = ["x", "n_x", "u_y", "n_u_y", "xq1", "xq2", "out"];
            // SAFETY: the caller upholds the documented pointer contracts.
            unsafe {
                spl_guard(detail, || {
                    let x = spl_rd(x, n_x, "x", &names)?;
                    let u_y = spl_rd(u_y, n_u_y, "u_y", &names)?;
                    spl_out(out, "out", &names)?;
                    let r = spl_core(
                        &names,
                        ricemath_interp::uncertain::covariance_between_linear(x, u_y, xq1, xq2),
                    )?;
                    out.write(r);
                    Ok(())
                })
            }
        }
        /// Cubic spline value with uncertainty; work needs 4*`n_x`; out: 2 values.
        /// Null pointers return kind 9; the core reports length and value errors.
        /// # Safety
        /// As for the other exports: pointers are live and aligned; writable arrays are disjoint; `detail` is null or exclusive.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $cubic_u(
            x: *const $t,
            n_x: usize,
            y: *const $t,
            n_y: usize,
            u_y: *const $t,
            n_u_y: usize,
            end: RmInterpEnd<$t>,
            xq: $t,
            work: *mut $t,
            n_work: usize,
            out: *mut $t,
            detail: *mut RmInterpErrorDetail,
        ) -> i32 {
            let names = [
                "x", "n_x", "y", "n_y", "u_y", "n_u_y", "end", "xq", "work", "n_work", "out",
            ];
            // SAFETY: the caller upholds the documented pointer contracts.
            unsafe {
                spl_guard(detail, || {
                    let x = spl_rd(x, n_x, "x", &names)?;
                    let y = spl_rd(y, n_y, "y", &names)?;
                    let u_y = spl_rd(u_y, n_u_y, "u_y", &names)?;
                    let end =
                        end_from_code(end.kind, end.left, end.right).ok_or(Error::InvalidInput {
                            name: "end",
                            reason: "kind must be 0 to 3",
                        });
                    let end = spl_core(&names, end)?;
                    let work = spl_wr(work, n_work, "work", &names)?;
                    spl_out(out, "out", &names)?;
                    let r = spl_core(
                        &names,
                        ricemath_interp::uncertain::cubic_u(x, y, u_y, end, xq, work),
                    )?;
                    out.write(r.0);
                    out.add(1).write(r.1);
                    Ok(())
                })
            }
        }
        /// Cubic spline value with uncertainty from a covariance matrix (`n_x`*`n_x`); work needs 4*`n_x`; out: 2 values.
        /// Null pointers return kind 9; the core reports length and value errors.
        /// # Safety
        /// As for the other exports: pointers are live and aligned; writable arrays are disjoint; `detail` is null or exclusive.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $cubic_u_cov(
            x: *const $t,
            n_x: usize,
            y: *const $t,
            n_y: usize,
            cov: *const $t,
            n_cov: usize,
            end: RmInterpEnd<$t>,
            xq: $t,
            work: *mut $t,
            n_work: usize,
            out: *mut $t,
            detail: *mut RmInterpErrorDetail,
        ) -> i32 {
            let names = [
                "x", "n_x", "y", "n_y", "cov", "n_cov", "end", "xq", "work", "n_work", "out",
            ];
            // SAFETY: the caller upholds the documented pointer contracts.
            unsafe {
                spl_guard(detail, || {
                    let x = spl_rd(x, n_x, "x", &names)?;
                    let y = spl_rd(y, n_y, "y", &names)?;
                    let cov = spl_rd(cov, n_cov, "cov", &names)?;
                    let end =
                        end_from_code(end.kind, end.left, end.right).ok_or(Error::InvalidInput {
                            name: "end",
                            reason: "kind must be 0 to 3",
                        });
                    let end = spl_core(&names, end)?;
                    let work = spl_wr(work, n_work, "work", &names)?;
                    spl_out(out, "out", &names)?;
                    let r = spl_core(
                        &names,
                        ricemath_interp::uncertain::cubic_u_cov(x, y, cov, end, xq, work),
                    )?;
                    out.write(r.0);
                    out.add(1).write(r.1);
                    Ok(())
                })
            }
        }
        /// Cubic spline value with uncertainty of the table and of xq; work needs 4*`n_x`; out: 2 values.
        /// Null pointers return kind 9; the core reports length and value errors.
        /// # Safety
        /// As for the other exports: pointers are live and aligned; writable arrays are disjoint; `detail` is null or exclusive.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $cubic_u_xq(
            x: *const $t,
            n_x: usize,
            y: *const $t,
            n_y: usize,
            u_y: *const $t,
            n_u_y: usize,
            end: RmInterpEnd<$t>,
            xq: $t,
            u_xq: $t,
            work: *mut $t,
            n_work: usize,
            out: *mut $t,
            detail: *mut RmInterpErrorDetail,
        ) -> i32 {
            let names = [
                "x", "n_x", "y", "n_y", "u_y", "n_u_y", "end", "xq", "u_xq", "work", "n_work",
                "out",
            ];
            // SAFETY: the caller upholds the documented pointer contracts.
            unsafe {
                spl_guard(detail, || {
                    let x = spl_rd(x, n_x, "x", &names)?;
                    let y = spl_rd(y, n_y, "y", &names)?;
                    let u_y = spl_rd(u_y, n_u_y, "u_y", &names)?;
                    let end =
                        end_from_code(end.kind, end.left, end.right).ok_or(Error::InvalidInput {
                            name: "end",
                            reason: "kind must be 0 to 3",
                        });
                    let end = spl_core(&names, end)?;
                    let work = spl_wr(work, n_work, "work", &names)?;
                    spl_out(out, "out", &names)?;
                    let r = spl_core(
                        &names,
                        ricemath_interp::uncertain::cubic_u_xq(x, y, u_y, end, xq, u_xq, work),
                    )?;
                    out.write(r.0);
                    out.add(1).write(r.1);
                    Ok(())
                })
            }
        }
        /// Covariance of the cubic spline values at xq1 and xq2; work needs 5*`n_x`; out: 1 value.
        /// Null pointers return kind 9; the core reports length and value errors.
        /// # Safety
        /// As for the other exports: pointers are live and aligned; writable arrays are disjoint; `detail` is null or exclusive.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $covariance_between_cubic(
            x: *const $t,
            n_x: usize,
            u_y: *const $t,
            n_u_y: usize,
            end: RmInterpEnd<$t>,
            xq1: $t,
            xq2: $t,
            work: *mut $t,
            n_work: usize,
            out: *mut $t,
            detail: *mut RmInterpErrorDetail,
        ) -> i32 {
            let names = [
                "x", "n_x", "u_y", "n_u_y", "end", "xq1", "xq2", "work", "n_work", "out",
            ];
            // SAFETY: the caller upholds the documented pointer contracts.
            unsafe {
                spl_guard(detail, || {
                    let x = spl_rd(x, n_x, "x", &names)?;
                    let u_y = spl_rd(u_y, n_u_y, "u_y", &names)?;
                    let end =
                        end_from_code(end.kind, end.left, end.right).ok_or(Error::InvalidInput {
                            name: "end",
                            reason: "kind must be 0 to 3",
                        });
                    let end = spl_core(&names, end)?;
                    let work = spl_wr(work, n_work, "work", &names)?;
                    spl_out(out, "out", &names)?;
                    let r = spl_core(
                        &names,
                        ricemath_interp::uncertain::covariance_between_cubic(
                            x, u_y, end, xq1, xq2, work,
                        ),
                    )?;
                    out.write(r);
                    Ok(())
                })
            }
        }
    };
}

deriv_exports!(
    f64,
    rm_interp_fd_weights,
    rm_interp_fd_weights_all_orders,
    rm_interp_fd_stencil_uniform,
    rm_interp_derivative_sampled,
    rm_interp_derivative_at,
    rm_interp_derivative_sampled_u,
    rm_interp_derivative_at_u,
    rm_interp_noise_gain,
    rm_interp_influence_weights_linear,
    rm_interp_influence_weights_cubic,
    rm_interp_linear_u,
    rm_interp_linear_u_cov,
    rm_interp_linear_u_xq,
    rm_interp_covariance_between_linear,
    rm_interp_cubic_u,
    rm_interp_cubic_u_cov,
    rm_interp_cubic_u_xq,
    rm_interp_covariance_between_cubic
);
/// Generates the PCHIP and Akima value-with-uncertainty exports (`plain`: table uncertainty; `xq`: also of xq).
macro_rules! uq_export {
    (@body [$(#[$m:meta])*] $name:ident, $t:ty, $core:ident, [$($u:ident)?]) => {
        $(#[$m])*
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name(
            x: *const $t, n_x: usize, y: *const $t, n_y: usize, u_y: *const $t, n_u_y: usize,
            xq: $t, $($u: $t,)? work: *mut $t, n_work: usize, out: *mut $t,
            rule_switch: *mut i32, detail: *mut RmInterpErrorDetail,
        ) -> i32 {
            let names = [
                "x", "n_x", "y", "n_y", "u_y", "n_u_y", "xq", $(stringify!($u),)?
                "work", "n_work", "out", "rule_switch",
            ];
            // SAFETY: the caller upholds the documented pointer contracts.
            unsafe {
                spl_guard(detail, || {
                    let x = spl_rd(x, n_x, "x", &names)?;
                    let y = spl_rd(y, n_y, "y", &names)?;
                    let u_y = spl_rd(u_y, n_u_y, "u_y", &names)?;
                    let work = spl_wr(work, n_work, "work", &names)?;
                    spl_out(out, "out", &names)?;
                    spl_out(rule_switch, "rule_switch", &names)?;
                    let r = spl_core(&names, ricemath_interp::uncertain::$core(x, y, u_y, xq, $($u,)? work))?;
                    out.write(r.0);
                    out.add(1).write(r.1);
                    rule_switch.write(i32::from(r.2));
                    Ok(())
                })
            }
        }
    };
    ($(#[$m:meta])* plain, $name:ident, $t:ty, $core:ident) => { uq_export!(@body [$(#[$m])*] $name, $t, $core, []); };
    ($(#[$m:meta])* xq, $name:ident, $t:ty, $core:ident) => { uq_export!(@body [$(#[$m])*] $name, $t, $core, [u_xq]); };
}
uq_export!(
    /// PCHIP value with uncertainty; work needs 3*`n_x`; out: 2 values; *`rule_switch` is 1 when the slope rule switches.
    /// Null pointers return kind 9; the core reports length and value errors.
    /// # Safety
    /// As for the other exports: pointers are live and aligned; writable arrays are disjoint; `detail` is null or exclusive.
    plain,
    rm_interp_pchip_u,
    f64,
    pchip_u
);
uq_export!(
    /// PCHIP value with uncertainty of the table and of xq; out: 2 values; *`rule_switch` as for `pchip_u`.
    /// Null pointers return kind 9; the core reports length and value errors.
    /// # Safety
    /// As for the other exports: pointers are live and aligned; writable arrays are disjoint; `detail` is null or exclusive.
    xq,
    rm_interp_pchip_u_xq,
    f64,
    pchip_u_xq
);
uq_export!(
    /// Akima value with uncertainty; work needs 3*`n_x`; out: 2 values; *`rule_switch` is 1 when the slope rule switches.
    /// Null pointers return kind 9; the core reports length and value errors.
    /// # Safety
    /// As for the other exports: pointers are live and aligned; writable arrays are disjoint; `detail` is null or exclusive.
    plain,
    rm_interp_akima_u,
    f64,
    akima_u
);
uq_export!(
    /// Akima value with uncertainty of the table and of xq; out: 2 values; *`rule_switch` as for `akima_u`.
    /// Null pointers return kind 9; the core reports length and value errors.
    /// # Safety
    /// As for the other exports: pointers are live and aligned; writable arrays are disjoint; `detail` is null or exclusive.
    xq,
    rm_interp_akima_u_xq,
    f64,
    akima_u_xq
);
deriv_exports!(
    f32,
    rm_interp_fd_weights_f32,
    rm_interp_fd_weights_all_orders_f32,
    rm_interp_fd_stencil_uniform_f32,
    rm_interp_derivative_sampled_f32,
    rm_interp_derivative_at_f32,
    rm_interp_derivative_sampled_u_f32,
    rm_interp_derivative_at_u_f32,
    rm_interp_noise_gain_f32,
    rm_interp_influence_weights_linear_f32,
    rm_interp_influence_weights_cubic_f32,
    rm_interp_linear_u_f32,
    rm_interp_linear_u_cov_f32,
    rm_interp_linear_u_xq_f32,
    rm_interp_covariance_between_linear_f32,
    rm_interp_cubic_u_f32,
    rm_interp_cubic_u_cov_f32,
    rm_interp_cubic_u_xq_f32,
    rm_interp_covariance_between_cubic_f32
);
uq_export!(
    /// PCHIP value with uncertainty; work needs 3*`n_x`; out: 2 values; *`rule_switch` is 1 when the slope rule switches.
    /// Null pointers return kind 9; the core reports length and value errors.
    /// # Safety
    /// As for the other exports: pointers are live and aligned; writable arrays are disjoint; `detail` is null or exclusive.
    plain,
    rm_interp_pchip_u_f32,
    f32,
    pchip_u
);
uq_export!(
    /// PCHIP value with uncertainty of the table and of xq; out: 2 values; *`rule_switch` as for `pchip_u`.
    /// Null pointers return kind 9; the core reports length and value errors.
    /// # Safety
    /// As for the other exports: pointers are live and aligned; writable arrays are disjoint; `detail` is null or exclusive.
    xq,
    rm_interp_pchip_u_xq_f32,
    f32,
    pchip_u_xq
);
uq_export!(
    /// Akima value with uncertainty; work needs 3*`n_x`; out: 2 values; *`rule_switch` is 1 when the slope rule switches.
    /// Null pointers return kind 9; the core reports length and value errors.
    /// # Safety
    /// As for the other exports: pointers are live and aligned; writable arrays are disjoint; `detail` is null or exclusive.
    plain,
    rm_interp_akima_u_f32,
    f32,
    akima_u
);
uq_export!(
    /// Akima value with uncertainty of the table and of xq; out: 2 values; *`rule_switch` as for `akima_u`.
    /// Null pointers return kind 9; the core reports length and value errors.
    /// # Safety
    /// As for the other exports: pointers are live and aligned; writable arrays are disjoint; `detail` is null or exclusive.
    xq,
    rm_interp_akima_u_xq_f32,
    f32,
    akima_u_xq
);

// ---- Floater-Hormann rational interpolation ------------------------------------------------
// Each array has n elements; w is n weights (output of the weights call or the work array).
unsafe fn fh_ext(code: i32, names: &[&str]) -> Result<Extrapolate, Fault> {
    extrapolate_from_code(code).ok_or_else(|| {
        let e = Error::InvalidInput {
            name: "extrapolate",
            reason: "must be 0 (error) or 1 (end piece)",
        };
        fault_of(&e, core_code(&e, names))
    })
}
macro_rules! rational_exports {
    ($t:ty, $wts:ident, $eval:ident, $deriv:ident, $fh:ident) => {
        /// Floater-Hormann weights of blending degree d for the nodes x; w has n values.
        /// # Safety
        /// x has n readable values; w has n writable values; detail is null or writable.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $wts(
            x: *const $t,
            n: usize,
            d: usize,
            w: *mut $t,
            detail: *mut RmInterpErrorDetail,
        ) -> i32 {
            let names = ["x", "n", "d", "w"];
            // SAFETY: the caller upholds the documented pointer contracts.
            unsafe {
                spl_guard(detail, || {
                    let x = spl_rd(x, n, "x", &names)?;
                    let w = spl_wr(w, n, "w", &names)?;
                    spl_core(
                        &names,
                        ricemath_interp::rational::floater_hormann_weights(x, d, w),
                    )
                })
            }
        }
        /// Value of the barycentric rational interpolant with weights w at t.
        /// # Safety
        /// x, y, w have n readable values; out is writable; detail is null or writable.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $eval(
            x: *const $t,
            y: *const $t,
            w: *const $t,
            n: usize,
            t: $t,
            extrapolate: i32,
            out: *mut $t,
            detail: *mut RmInterpErrorDetail,
        ) -> i32 {
            let names = ["x", "y", "w", "n", "t", "extrapolate", "out"];
            // SAFETY: the caller upholds the documented pointer contracts.
            unsafe {
                spl_guard(detail, || {
                    let x = spl_rd(x, n, "x", &names)?;
                    let y = spl_rd(y, n, "y", &names)?;
                    let w = spl_rd(w, n, "w", &names)?;
                    spl_out(out, "out", &names)?;
                    let ext = fh_ext(extrapolate, &names)?;
                    let v = spl_core(
                        &names,
                        ricemath_interp::rational::barycentric_rational_eval(x, y, w, t, ext),
                    )?;
                    out.write(v);
                    Ok(())
                })
            }
        }
        /// First derivative of the barycentric rational interpolant with weights w at t.
        /// # Safety
        /// As for the eval export.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $deriv(
            x: *const $t,
            y: *const $t,
            w: *const $t,
            n: usize,
            t: $t,
            extrapolate: i32,
            out: *mut $t,
            detail: *mut RmInterpErrorDetail,
        ) -> i32 {
            let names = ["x", "y", "w", "n", "t", "extrapolate", "out"];
            // SAFETY: the caller upholds the documented pointer contracts.
            unsafe {
                spl_guard(detail, || {
                    let x = spl_rd(x, n, "x", &names)?;
                    let y = spl_rd(y, n, "y", &names)?;
                    let w = spl_rd(w, n, "w", &names)?;
                    spl_out(out, "out", &names)?;
                    let ext = fh_ext(extrapolate, &names)?;
                    let v = spl_core(
                        &names,
                        ricemath_interp::rational::barycentric_rational_derivative(x, y, w, t, ext),
                    )?;
                    out.write(v);
                    Ok(())
                })
            }
        }
        /// Floater-Hormann interpolant at t: weights go to the work array w (n values), then the value to out.
        /// # Safety
        /// x, y have n readable values; w has n writable values; out is writable; detail is null or writable.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $fh(
            x: *const $t,
            y: *const $t,
            n: usize,
            d: usize,
            w: *mut $t,
            t: $t,
            extrapolate: i32,
            out: *mut $t,
            detail: *mut RmInterpErrorDetail,
        ) -> i32 {
            let names = ["x", "y", "n", "d", "w", "t", "extrapolate", "out"];
            // SAFETY: the caller upholds the documented pointer contracts.
            unsafe {
                spl_guard(detail, || {
                    let x = spl_rd(x, n, "x", &names)?;
                    let y = spl_rd(y, n, "y", &names)?;
                    let w = spl_wr(w, n, "w", &names)?;
                    spl_out(out, "out", &names)?;
                    let ext = fh_ext(extrapolate, &names)?;
                    let v = spl_core(
                        &names,
                        ricemath_interp::rational::floater_hormann(x, y, d, w, t, ext),
                    )?;
                    out.write(v);
                    Ok(())
                })
            }
        }
    };
}
rational_exports!(
    f64,
    rm_interp_floater_hormann_weights,
    rm_interp_barycentric_rational_eval,
    rm_interp_barycentric_rational_derivative,
    rm_interp_floater_hormann
);
rational_exports!(
    f32,
    rm_interp_floater_hormann_weights_f32,
    rm_interp_barycentric_rational_eval_f32,
    rm_interp_barycentric_rational_derivative_f32,
    rm_interp_floater_hormann_f32
);

// ---- Grids in 3 and more dimensions, and scattered points ----------------------------------
// The axes of an N-dimensional grid are passed as one array `axes` that holds every axis in turn,
// and `axis_len`, `ndim` lengths. Same rules as the spline exports: null pointers are kind 9.
fn nd_outside(code: i32, names: &[&str]) -> Result<ricemath_interp::ndgrid::Outside, Fault> {
    use ricemath_interp::ndgrid::Outside;
    match code {
        0 => Ok(Outside::Error),
        1 => Ok(Outside::Edge),
        2 => Ok(Outside::Extend),
        _ => Err(fault_of(
            &Error::InvalidInput {
                name: "outside",
                reason: "must be 0 (error), 1 (edge) or 2 (extend)",
            },
            error_code(6, "outside", names),
        )),
    }
}
fn rbf_kernel(code: i32, names: &[&str]) -> Result<ricemath_interp::scattered::Kernel, Fault> {
    use ricemath_interp::scattered::Kernel;
    match code {
        0 => Ok(Kernel::ThinPlate),
        1 => Ok(Kernel::Cubic),
        2 => Ok(Kernel::Gaussian),
        3 => Ok(Kernel::Multiquadric),
        _ => Err(fault_of(
            &Error::InvalidInput {
                name: "kernel",
                reason: "must be 0 to 3",
            },
            error_code(6, "kernel", names),
        )),
    }
}
fn p3<T: Copy>(p: &[T], names: &[&str]) -> Result<[T; 3], Fault> {
    <[T; 3]>::try_from(p).map_err(|_| {
        fault_of(
            &Error::InvalidInput {
                name: "p",
                reason: "needs 3 values",
            },
            error_code(6, "p", names),
        )
    })
}
// Split the packed axes into slices. The total length must equal the sum of axis_len.
unsafe fn nd_axes<'a, T>(
    axes: *const T,
    axis_len: *const usize,
    ndim: usize,
    names: &[&str],
) -> Result<Vec<&'a [T]>, Fault> {
    // SAFETY: the caller guarantees ndim readable lengths; null and size are checked first.
    let lens = unsafe { spl_rd(axis_len, ndim, "axis_len", names)? };
    if ndim == 0 || ndim > 8 {
        return Err(fault_of(
            &Error::InvalidInput {
                name: "axes",
                reason: "needs 1 to 8 axes",
            },
            error_code(6, "ndim", names),
        ));
    }
    let mut total = 0usize;
    for &l in lens {
        total = total.checked_add(l).ok_or_else(|| {
            fault_of(
                &Error::InvalidInput {
                    name: "axes",
                    reason: "is too large",
                },
                error_code(6, "axis_len", names),
            )
        })?;
    }
    // SAFETY: the caller guarantees `total` readable values in axes.
    let all = unsafe { spl_rd(axes, total, "axes", names)? };
    let mut out = Vec::with_capacity(ndim);
    let mut at = 0usize;
    for &l in lens {
        out.push(all.get(at..at + l).unwrap_or(&[]));
        at += l;
    }
    Ok(out)
}

/// Number of slope values of `rm_interp_tricubic_slopes` (`7 nx ny nw`; `usize::MAX` on overflow).
#[unsafe(no_mangle)]
pub extern "C" fn rm_interp_tricubic_slopes_len(nx: usize, ny: usize, nw: usize) -> usize {
    ricemath_interp::ndgrid::tricubic_slopes_len(nx, ny, nw)
}
/// Number of tail values of an RBF fit for a kernel code (0 thin-plate, 1 cubic, 2 Gaussian,
/// 3 multiquadric) and dim; `usize::MAX` for a bad kernel code.
#[unsafe(no_mangle)]
pub extern "C" fn rm_interp_rbf_tail_len(kernel: i32, dim: usize) -> usize {
    match rbf_kernel(kernel, &[]) {
        Ok(k) => ricemath_interp::scattered::rbf_tail_len(k, dim),
        Err(_) => usize::MAX,
    }
}
/// Length of `coef` of an RBF fit (`n` weights and the tail); `usize::MAX` on a bad kernel code.
#[unsafe(no_mangle)]
pub extern "C" fn rm_interp_rbf_coef_len(kernel: i32, dim: usize, n: usize) -> usize {
    match rbf_kernel(kernel, &[]) {
        Ok(k) => ricemath_interp::scattered::rbf_coef_len(k, dim, n),
        Err(_) => usize::MAX,
    }
}
/// Length of `work` of an RBF fit; `usize::MAX` on a bad kernel code.
#[unsafe(no_mangle)]
pub extern "C" fn rm_interp_rbf_work_len(kernel: i32, dim: usize, n: usize) -> usize {
    match rbf_kernel(kernel, &[]) {
        Ok(k) => ricemath_interp::scattered::rbf_work_len(k, dim, n),
        Err(_) => usize::MAX,
    }
}

#[rustfmt::skip]
macro_rules! nd_exports {
    ($t:ty, $lin:ident, $grad:ident, $lin3:ident, $near:ident, $tcs:ident, $tc:ident,
     $rfit:ident, $rval:ident, $idw:ident) => {
        /// Multilinear value at p (ndim values). `axes` holds the axes one after the other, `axis_len` their lengths;
        /// z is row-major, last axis fastest; outside is 0 error, 1 edge, 2 extend.
        /// # Safety
        /// Every pointer is valid for its count; out is writable; detail is null or writable.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $lin(axes: *const $t, axis_len: *const usize, ndim: usize,
            z: *const $t, nz: usize, p: *const $t, np: usize, outside: i32, out: *mut $t,
            detail: *mut RmInterpErrorDetail) -> i32 {
            let names = ["axes", "axis_len", "ndim", "z", "nz", "p", "np", "outside", "out"];
            // SAFETY: the caller upholds the documented pointer contracts.
            unsafe { spl_guard(detail, || {
                let a = nd_axes(axes, axis_len, ndim, &names)?;
                let z = spl_rd(z, nz, "z", &names)?;
                let p = spl_rd(p, np, "p", &names)?;
                spl_out(out, "out", &names)?;
                let o = nd_outside(outside, &names)?;
                let v = spl_core(&names, ricemath_interp::ndgrid::linear_nd(&a, z, p, o))?;
                out.write(v);
                Ok(())
            }) }
        }
        /// As the linear export, and grad (ngrad = ndim values) gets the partial derivatives.
        /// # Safety
        /// As for the linear export; grad is writable and disjoint from every other array.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $grad(axes: *const $t, axis_len: *const usize, ndim: usize,
            z: *const $t, nz: usize, p: *const $t, np: usize, outside: i32, out: *mut $t,
            grad: *mut $t, ngrad: usize, detail: *mut RmInterpErrorDetail) -> i32 {
            let names = ["axes", "axis_len", "ndim", "z", "nz", "p", "np", "outside", "out", "grad", "ngrad"];
            // SAFETY: the caller upholds the documented pointer contracts.
            unsafe { spl_guard(detail, || {
                let a = nd_axes(axes, axis_len, ndim, &names)?;
                let z = spl_rd(z, nz, "z", &names)?;
                let p = spl_rd(p, np, "p", &names)?;
                spl_out(out, "out", &names)?;
                let g = spl_wr(grad, ngrad, "grad", &names)?;
                let o = nd_outside(outside, &names)?;
                let v = spl_core(&names, ricemath_interp::ndgrid::linear_nd_grad(&a, z, p, o, g))?;
                out.write(v);
                Ok(())
            }) }
        }
        /// Trilinear value and partials: out has 4 values (value, d/dx, d/dy, d/dw); p has 3 values.
        /// # Safety
        /// As for the linear export; out has 4 writable values.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $lin3(x: *const $t, nx: usize, y: *const $t, ny: usize,
            w: *const $t, nw: usize, z: *const $t, nz: usize, p: *const $t, outside: i32,
            out: *mut $t, detail: *mut RmInterpErrorDetail) -> i32 {
            let names = ["x", "nx", "y", "ny", "w", "nw", "z", "nz", "p", "outside", "out"];
            // SAFETY: the caller upholds the documented pointer contracts.
            unsafe { spl_guard(detail, || {
                let x = spl_rd(x, nx, "x", &names)?;
                let y = spl_rd(y, ny, "y", &names)?;
                let w = spl_rd(w, nw, "w", &names)?;
                let z = spl_rd(z, nz, "z", &names)?;
                let p = spl_rd(p, 3, "p", &names)?;
                spl_out(out, "out", &names)?;
                let o = nd_outside(outside, &names)?;
                let v = spl_core(&names, ricemath_interp::ndgrid::linear3(x, y, w, z, p3(p, &names)?, o))?;
                for (i, s) in v.iter().enumerate() { out.add(i).write(*s); }
                Ok(())
            }) }
        }
        /// Value of the nearest grid knot at p (ndim values).
        /// # Safety
        /// As for the linear export.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $near(axes: *const $t, axis_len: *const usize, ndim: usize,
            z: *const $t, nz: usize, p: *const $t, np: usize, outside: i32, out: *mut $t,
            detail: *mut RmInterpErrorDetail) -> i32 {
            let names = ["axes", "axis_len", "ndim", "z", "nz", "p", "np", "outside", "out"];
            // SAFETY: the caller upholds the documented pointer contracts.
            unsafe { spl_guard(detail, || {
                let a = nd_axes(axes, axis_len, ndim, &names)?;
                let z = spl_rd(z, nz, "z", &names)?;
                let p = spl_rd(p, np, "p", &names)?;
                spl_out(out, "out", &names)?;
                let o = nd_outside(outside, &names)?;
                let v = spl_core(&names, ricemath_interp::ndgrid::nearest_nd(&a, z, p, o))?;
                out.write(v);
                Ok(())
            }) }
        }
        /// Tricubic slopes: slopes has nslopes >= `rm_interp_tricubic_slopes_len` values; work has nwork >= 3 * longest axis.
        /// # Safety
        /// Inputs are readable for their counts; work and slopes are writable and disjoint.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $tcs(x: *const $t, nx: usize, y: *const $t, ny: usize,
            w: *const $t, nw: usize, z: *const $t, nz: usize, work: *mut $t, nwork: usize,
            slopes: *mut $t, nslopes: usize, detail: *mut RmInterpErrorDetail) -> i32 {
            let names = ["x", "nx", "y", "ny", "w", "nw", "z", "nz", "work", "nwork", "slopes", "nslopes"];
            // SAFETY: the caller upholds the documented pointer contracts.
            unsafe { spl_guard(detail, || {
                let x = spl_rd(x, nx, "x", &names)?;
                let y = spl_rd(y, ny, "y", &names)?;
                let w = spl_rd(w, nw, "w", &names)?;
                let z = spl_rd(z, nz, "z", &names)?;
                let work = spl_wr(work, nwork, "work", &names)?;
                let s = spl_wr(slopes, nslopes, "slopes", &names)?;
                spl_core(&names, ricemath_interp::ndgrid::tricubic_slopes(x, y, w, z, work, s))
            }) }
        }
        /// Tricubic value and partials at p (3 values): out has 4 values (value, d/dx, d/dy, d/dw).
        /// # Safety
        /// As for the linear3 export; slopes comes from the slopes export.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $tc(x: *const $t, nx: usize, y: *const $t, ny: usize,
            w: *const $t, nw: usize, z: *const $t, nz: usize, slopes: *const $t, nslopes: usize,
            p: *const $t, outside: i32, out: *mut $t, detail: *mut RmInterpErrorDetail) -> i32 {
            let names = ["x", "nx", "y", "ny", "w", "nw", "z", "nz", "slopes", "nslopes", "p", "outside", "out"];
            // SAFETY: the caller upholds the documented pointer contracts.
            unsafe { spl_guard(detail, || {
                let x = spl_rd(x, nx, "x", &names)?;
                let y = spl_rd(y, ny, "y", &names)?;
                let w = spl_rd(w, nw, "w", &names)?;
                let z = spl_rd(z, nz, "z", &names)?;
                let s = spl_rd(slopes, nslopes, "slopes", &names)?;
                let p = spl_rd(p, 3, "p", &names)?;
                spl_out(out, "out", &names)?;
                let o = nd_outside(outside, &names)?;
                let v = spl_core(&names, ricemath_interp::ndgrid::tricubic(x, y, w, z, s, p3(p, &names)?, o))?;
                for (i, s) in v.iter().enumerate() { out.add(i).write(*s); }
                Ok(())
            }) }
        }
        /// Fit an RBF. pts: n*dim values; y: n; work: nwork >= `rm_interp_rbf_work_len`; coef: ncoef >= `rm_interp_rbf_coef_len`;
        /// *cond gets the condition estimate. kernel: 0 thin-plate, 1 cubic, 2 Gaussian, 3 multiquadric.
        /// # Safety
        /// Inputs are readable for their counts; work, coef and cond are writable and disjoint.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $rfit(kernel: i32, dim: usize, pts: *const $t, y: *const $t, n: usize,
            shape: $t, smoothing: $t, work: *mut $t, nwork: usize, coef: *mut $t, ncoef: usize,
            cond: *mut $t, detail: *mut RmInterpErrorDetail) -> i32 {
            let names = ["kernel", "dim", "pts", "y", "n", "shape", "smoothing", "work", "nwork", "coef", "ncoef", "cond"];
            // SAFETY: the caller upholds the documented pointer contracts.
            unsafe { spl_guard(detail, || {
                let k = rbf_kernel(kernel, &names)?;
                let m = n.checked_mul(dim).ok_or_else(|| fault_of(
                    &Error::InvalidInput { name: "n", reason: "is too large" }, error_code(6, "n", &names)))?;
                let pts = spl_rd(pts, m, "pts", &names)?;
                let y = spl_rd(y, n, "y", &names)?;
                let work = spl_wr(work, nwork, "work", &names)?;
                let coef = spl_wr(coef, ncoef, "coef", &names)?;
                spl_out(cond, "cond", &names)?;
                let c = spl_core(&names, ricemath_interp::scattered::rbf_fit(k, dim, pts, y, shape, smoothing, work, coef))?;
                cond.write(c);
                Ok(())
            }) }
        }
        /// Value of a fitted RBF at p (dim values). coef has ncoef values; pts has n*dim values.
        /// # Safety
        /// Inputs are readable for their counts; out is writable.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $rval(kernel: i32, dim: usize, pts: *const $t, n: usize,
            coef: *const $t, ncoef: usize, shape: $t, p: *const $t, out: *mut $t,
            detail: *mut RmInterpErrorDetail) -> i32 {
            let names = ["kernel", "dim", "pts", "n", "coef", "ncoef", "shape", "p", "out"];
            // SAFETY: the caller upholds the documented pointer contracts.
            unsafe { spl_guard(detail, || {
                let k = rbf_kernel(kernel, &names)?;
                let m = n.checked_mul(dim).ok_or_else(|| fault_of(
                    &Error::InvalidInput { name: "n", reason: "is too large" }, error_code(6, "n", &names)))?;
                let pts = spl_rd(pts, m, "pts", &names)?;
                let coef = spl_rd(coef, ncoef, "coef", &names)?;
                let p = spl_rd(p, dim, "p", &names)?;
                spl_out(out, "out", &names)?;
                let v = spl_core(&names, ricemath_interp::scattered::rbf_value(k, dim, pts, coef, shape, p))?;
                out.write(v);
                Ok(())
            }) }
        }
        /// Inverse-distance-weighted value at p (dim values); pts has n*dim values, y has n.
        /// # Safety
        /// Inputs are readable for their counts; out is writable.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $idw(dim: usize, pts: *const $t, y: *const $t, n: usize,
            power: u32, p: *const $t, out: *mut $t, detail: *mut RmInterpErrorDetail) -> i32 {
            let names = ["dim", "pts", "y", "n", "power", "p", "out"];
            // SAFETY: the caller upholds the documented pointer contracts.
            unsafe { spl_guard(detail, || {
                let m = n.checked_mul(dim).ok_or_else(|| fault_of(
                    &Error::InvalidInput { name: "n", reason: "is too large" }, error_code(6, "n", &names)))?;
                let pts = spl_rd(pts, m, "pts", &names)?;
                let y = spl_rd(y, n, "y", &names)?;
                let p = spl_rd(p, dim, "p", &names)?;
                spl_out(out, "out", &names)?;
                let v = spl_core(&names, ricemath_interp::scattered::idw_value(dim, pts, y, power, p))?;
                out.write(v);
                Ok(())
            }) }
        }
    };
}
nd_exports!(
    f64,
    rm_interp_linear_nd,
    rm_interp_linear_nd_grad,
    rm_interp_linear3,
    rm_interp_nearest_nd,
    rm_interp_tricubic_slopes,
    rm_interp_tricubic,
    rm_interp_rbf_fit,
    rm_interp_rbf_value,
    rm_interp_idw_value
);
nd_exports!(
    f32,
    rm_interp_linear_nd_f32,
    rm_interp_linear_nd_grad_f32,
    rm_interp_linear3_f32,
    rm_interp_nearest_nd_f32,
    rm_interp_tricubic_slopes_f32,
    rm_interp_tricubic_f32,
    rm_interp_rbf_fit_f32,
    rm_interp_rbf_value_f32,
    rm_interp_idw_value_f32
);

/// Length of the work array of the AAA fit (`n + n D + 2 D^2 + D`; `usize::MAX` on overflow).
#[unsafe(no_mangle)]
pub extern "C" fn rm_interp_aaa_work_len(n: usize, max_degree: usize) -> usize {
    if max_degree > 60 {
        return usize::MAX;
    }
    ricemath_interp::aaa::aaa_work_len(n, max_degree)
}

macro_rules! aaa_exports {
    ($t:ty, $fit:ident, $eval:ident) => {
        /// AAA rational fit: z and f have n values; out has nout >= `3 * max_degree`; work has nwork
        /// >= `rm_interp_aaa_work_len`. *m gets the number of support points.
        /// # Safety
        /// Pointers are valid for the counts given; out and work overlap no other array.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $fit(
            z: *const $t,
            f: *const $t,
            n: usize,
            tolerance: $t,
            max_degree: usize,
            out: *mut $t,
            nout: usize,
            work: *mut $t,
            nwork: usize,
            m: *mut usize,
            detail: *mut RmInterpErrorDetail,
        ) -> i32 {
            let names = [
                "z",
                "f",
                "n",
                "tolerance",
                "max_degree",
                "out",
                "nout",
                "work",
                "nwork",
                "m",
            ];
            // SAFETY: the caller upholds the documented pointer contracts.
            unsafe {
                spl_guard(detail, || {
                    let z = spl_rd(z, n, "z", &names)?;
                    let f = spl_rd(f, n, "f", &names)?;
                    let out = spl_wr(out, nout, "out", &names)?;
                    let work = spl_wr(work, nwork, "work", &names)?;
                    spl_out(m, "m", &names)?;
                    let r = spl_core(
                        &names,
                        ricemath_interp::aaa::aaa_fit(z, f, tolerance, max_degree, out, work),
                    )?;
                    m.write(r);
                    Ok(())
                })
            }
        }
        /// Value of the fitted rational at x: fit has nfit = 3*m values (support points, values, weights).
        /// # Safety
        /// fit is readable for nfit values; out is writable.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $eval(
            fit: *const $t,
            nfit: usize,
            x: $t,
            out: *mut $t,
            detail: *mut RmInterpErrorDetail,
        ) -> i32 {
            let names = ["fit", "nfit", "x", "out"];
            // SAFETY: the caller upholds the documented pointer contracts.
            unsafe {
                spl_guard(detail, || {
                    let fit = spl_rd(fit, nfit, "fit", &names)?;
                    spl_out(out, "out", &names)?;
                    let v = spl_core(&names, ricemath_interp::aaa::aaa_eval(fit, x))?;
                    out.write(v);
                    Ok(())
                })
            }
        }
    };
}
#[rustfmt::skip]
aaa_exports!(f64, rm_interp_aaa_fit, rm_interp_aaa_eval);
#[rustfmt::skip]
aaa_exports!(f32, rm_interp_aaa_fit_f32, rm_interp_aaa_eval_f32);

mod number_forms;
pub use number_forms::*;
