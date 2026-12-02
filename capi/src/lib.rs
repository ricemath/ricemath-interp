//! C ABI for checked interpolation with caller-owned buffers.
#[rustfmt::skip]
#[cfg(test)]
#[expect(
    clippy::too_many_lines,
    clippy::items_after_statements,
    clippy::cast_sign_loss,
    reason = "lint standard v1 baseline: macro-generated slope tests, refactory clears it"
)]
#[expect(
    trivial_casts,
    trivial_numeric_casts,
    reason = "lint standard v1 baseline: casts select the macro type, refactory clears it"
)]
mod tests { use super::*; use core::ffi::CStr;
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
                    assert_eq!($grid([0., 0.].as_ptr(), 2, 2), 258);
                    assert_eq!($values([<$t>::NAN].as_ptr(), 1), 259);
                    assert_eq!($cs(x.as_ptr(), y.as_ptr(), 4, end, work.as_mut_ptr(), d.as_mut_ptr()), 1030);
                    assert_eq!($cs(x.as_ptr(), y.as_ptr(), 4, end, core::ptr::null_mut(), d.as_mut_ptr()), 1289);
                    assert_eq!($cs(x.as_ptr(), y.as_ptr(), 4, end, work.as_mut_ptr(), core::ptr::null_mut()), 1545);
                    assert_eq!(d, [99.; 4]);
                    assert_eq!($eval(core::ptr::null(), 0., out.as_mut_ptr()), 265); assert_eq!(out, [99.; 3]);
                    assert_eq!($eval(&c, <$t>::NAN, out.as_mut_ptr()), 518); assert_eq!(out, [99.; 3]);
                    c.extrapolate = 5;
                    assert_eq!($eval(&c, 0., out.as_mut_ptr()), 262); assert_eq!(out, [99.; 3]);
                    c.extrapolate = 0;
                    assert_eq!($eval(&c, -1., out.as_mut_ptr()), 7); assert_eq!(out, [99.; 3]);
                    for (px, py, ext, code) in [(<$t>::NAN, 0., 0, 518), (0., <$t>::NAN, 0, 774), (0., 0., 5, 1030)] {
                        assert_eq!($bl(&g, px, py, ext, out.as_mut_ptr()), code); assert_eq!(out, [99.; 3]);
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
            #[test]
            fn $test() {
                use ricemath_interp::{batch, bicubic};
                let (x, y, d) = ([0.0 as $t, 1.0, 3.0], [1.0 as $t, 3.0, 2.0], [2.0 as $t, 0.5, -1.0]);
                let mut c = RmInterpCurve { x: x.as_ptr(), y: y.as_ptr(), d: d.as_ptr(), n: 3, extrapolate: 1 };
                let t = [-0.5 as $t, 0.0, 0.5, 1.0, 2.5, 3.0, 3.5];
                let line = Linear::new(&x, &y, Extrapolate::EndPiece).unwrap();
                let cubic = PiecewiseCubic::new(&x, &y, &d, Extrapolate::EndPiece).unwrap();
                let mut out = [99.0 as $t; 7];
                let mut expected = [0.0 as $t; 7];
                let mut record = ZERO;
                // SAFETY: arrays have the documented capacities and disjoint writable storage;
                // null pointers and excessive counts are rejected before creating slices.
                unsafe {
                    for (kind, call) in [$linear, $cubic].into_iter().enumerate() {
                        let is_cubic = kind == 1;
                        if is_cubic { batch::cubic_values_sorted(&cubic, &t, &mut expected).unwrap(); }
                        else { batch::linear_values_sorted(&line, &t, &mut expected).unwrap(); }
                        assert_eq!(call(&c, t.as_ptr(), 7, out.as_mut_ptr()), 0);
                        assert_eq!(out.map(<$t>::to_bits), expected.map(<$t>::to_bits));
                        for (i, point) in t.into_iter().enumerate() {
                            let value = if is_cubic { cubic.value(point) } else { line.value(point) }.unwrap();
                            assert_eq!(out[i].to_bits(), value.to_bits());
                        }
                        out.fill(99.0);
                        assert_eq!(call(&c, [0.5 as $t, 0.25].as_ptr(), 2, out.as_mut_ptr()), 6);
                        rm_interp_last_error(&mut record);
                        assert_eq!(CStr::from_ptr(record.name.as_ptr()).to_bytes(), b"t");
                        assert_eq!(out[0].to_bits(), expected[2].to_bits()); assert_eq!(out[1], 99.0);
                        assert_eq!(call(&c, t.as_ptr(), 0, out.as_mut_ptr()), 0);
                        for (cp, tp, op, name) in [(core::ptr::null(), t.as_ptr(), out.as_mut_ptr(), "curve"),
                            (&c, core::ptr::null(), out.as_mut_ptr(), "t"), (&c, t.as_ptr(), core::ptr::null_mut(), "out")] {
                            assert_eq!(call(cp, tp, 0, op), 9); rm_interp_last_error(&mut record);
                            assert_eq!(CStr::from_ptr(record.name.as_ptr()).to_bytes(), name.as_bytes());
                        }
                        assert_eq!(call(&c, t.as_ptr(), usize::MAX, out.as_mut_ptr()), 6);
                    }
                    c.d = core::ptr::null();
                    assert_eq!($linear(&c, t.as_ptr(), 7, out.as_mut_ptr()), 0);
                    assert_eq!($cubic(&c, t.as_ptr(), 7, out.as_mut_ptr()), 9);
                    rm_interp_last_error(&mut record); assert_eq!(CStr::from_ptr(record.name.as_ptr()).to_bytes(), b"d");
                    let (x, y, z) = ([0.0 as $t, 1.0], [0.0 as $t, 2.0], [2.0 as $t, 8.0, 1.0, 7.0]);
                    let grid = RmInterpGrid2 { x: x.as_ptr(), nx: 2, y: y.as_ptr(), ny: 2, z: z.as_ptr() };
                    assert_eq!($bilinear(&grid, 0.5, 1.0, 0, out.as_mut_ptr()), 0);
                    assert_eq!(&out[..3], &[4.5, -1.0, 3.0]);
                    let (x, y) = ([0.0 as $t, 1.0, 2.0, 3.0], [0.0 as $t, 0.5, 2.0]);
                    let z: [$t; 12] = core::array::from_fn(|i| x[i / 3] * x[i / 3] * y[i % 3] + y[i % 3]);
                    let mut grid = RmInterpGrid2 { x: x.as_ptr(), nx: 4, y: y.as_ptr(), ny: 3, z: z.as_ptr() };
                    let (mut work, mut slopes, mut reference) = ([0.0 as $t; 12], [0.0 as $t; 36], [0.0 as $t; 36]);
                    bicubic::bicubic_slopes(&x, &y, &z, &mut work, &mut reference).unwrap();
                    assert_eq!($slopes(&grid, work.as_mut_ptr(), slopes.as_mut_ptr()), 0);
                    assert_eq!(slopes.map(<$t>::to_bits), reference.map(<$t>::to_bits));
                    for p in [[1.5 as $t, 1.0], [3.5, -1.0]] {
                        let expected = bicubic::bicubic(&x, &y, &z, &reference, p, Extrapolate::EndPiece).unwrap();
                        assert_eq!($bicubic(&grid, slopes.as_ptr(), p[0], p[1], 1, out.as_mut_ptr()), 0);
                        assert_eq!([out[0],out[1],out[2]].map(<$t>::to_bits), expected.map(<$t>::to_bits));
                    }
                    assert_eq!($bicubic(&grid, slopes.as_ptr(), 3.5, -1.0, 0, out.as_mut_ptr()), 7);
                    assert_eq!($bilinear(&grid, 0.5, 1.0, 2, out.as_mut_ptr()), 6);
                    rm_interp_last_error(&mut record); assert_eq!(CStr::from_ptr(record.name.as_ptr()).to_bytes(), b"extrapolate");
                    grid.nx = 1;
                    assert_eq!($slopes(&grid, work.as_mut_ptr(), slopes.as_mut_ptr()), 1);
                    rm_interp_last_error(&mut record); assert_eq!((record.expected, record.found), (2, 1));
                    assert_eq!(CStr::from_ptr(record.name.as_ptr()).to_bytes(), b"x");
                    grid.nx = usize::MAX;
                    assert_eq!($slopes(&grid, work.as_mut_ptr(), slopes.as_mut_ptr()), 6);
                    rm_interp_last_error(&mut record);
                    assert_eq!(record, error_record(&Error::InvalidInput { name: "nx", reason: "is too large" }));
                    grid.nx = 4;
                    for (gp, wp, name) in [(core::ptr::null(), work.as_mut_ptr(), "grid"), (&grid, core::ptr::null_mut(), "work")] {
                        assert_eq!($slopes(gp, wp, slopes.as_mut_ptr()), 9); rm_interp_last_error(&mut record);
                        assert_eq!(CStr::from_ptr(record.name.as_ptr()).to_bytes(), name.as_bytes());
                    }
                    type GridCall = fn(*const RmInterpGrid2<$t>, *mut $t, *mut $t, *mut $t) -> i32;
                    let calls: [GridCall; 3] = [|g,_,_,o| $bilinear(g,3.5,-1.0,0,o),
                        |g,w,s,_| $slopes(g,w,s), |g,_,s,o| $bicubic(g,s,3.5,-1.0,0,o)];
                    for (kind, call) in calls.into_iter().enumerate() {
                        grid.nx = 4;
                        if kind != 1 {
                            out.fill(99.0);
                            assert_eq!(call(&grid,work.as_mut_ptr(),slopes.as_mut_ptr(),out.as_mut_ptr()), 7);
                            assert_eq!(out, [99.0; 7]);
                            assert_eq!(call(&grid,work.as_mut_ptr(),slopes.as_mut_ptr(),core::ptr::null_mut()), 9);
                            rm_interp_last_error(&mut record); assert_eq!(CStr::from_ptr(record.name.as_ptr()).to_bytes(), b"out");
                        }
                        if kind != 0 {
                            assert_eq!(call(&grid,work.as_mut_ptr(),core::ptr::null_mut(),out.as_mut_ptr()), 9);
                            rm_interp_last_error(&mut record); assert_eq!(CStr::from_ptr(record.name.as_ptr()).to_bytes(), b"slopes");
                        }
                        for n in [0, 1] {
                            grid.nx = n;
                            assert_eq!(call(&grid,work.as_mut_ptr(),slopes.as_mut_ptr(),out.as_mut_ptr()), 1);
                            rm_interp_last_error(&mut record); assert_eq!((record.expected, record.found), (2,n as u64));
                        }
                        grid.nx = 4;
                        for field in 0..3 {
                            let mut bad = grid;
                            let name = match field { 0 => { bad.x = core::ptr::null(); "x" },
                                1 => { bad.y = core::ptr::null(); "y" }, _ => { bad.z = core::ptr::null(); "z" } };
                            assert_eq!(call(&bad,work.as_mut_ptr(),slopes.as_mut_ptr(),out.as_mut_ptr()), 9);
                            rm_interp_last_error(&mut record); assert_eq!(CStr::from_ptr(record.name.as_ptr()).to_bytes(), name.as_bytes());
                        }
                        for (nx,ny) in [(usize::MAX,3), (4,usize::MAX), (isize::MAX as usize / size_of::<$t>(),3)] {
                            grid.nx = nx; grid.ny = ny;
                            assert_eq!(call(&grid,work.as_mut_ptr(),slopes.as_mut_ptr(),out.as_mut_ptr()), 6);
                            rm_interp_last_error(&mut record); assert_eq!(CStr::from_ptr(record.reason.as_ptr()).to_bytes(), b"is too large");
                        }
                        grid.ny = 3;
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
                let x = [0.0 as $t, 0.5, 2.0, 3.0, 4.5];
                let y = [1.0 as $t, -1.0, 2.0, 2.0, 0.0];
                let periodic_y = [1.0 as $t, -1.0, 2.0, 2.0, 1.0];
                let mut d = [99.0 as $t; 5];
                let mut expected = [0.0 as $t; 5];
                let mut work = [0.0 as $t; 10];
                let mut record = ZERO;
                // SAFETY: live arrays have the stated capacities and disjoint writable storage;
                // null pointers and excessive lengths are rejected before access.
                unsafe {
                    for method in 0..8 {
                        let values = if method == 4 { &periodic_y } else { &y };
                        let end = RmInterpEnd { kind: method, left: 0.5 as $t, right: -1.0 };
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
                                $cs(x.as_ptr(), values.as_ptr(), 5, end, work.as_mut_ptr(), d.as_mut_ptr())
                            }
                            4 => {
                                periodic::periodic_spline_slopes(&x, values, &mut work, &mut expected).unwrap();
                                $ps(x.as_ptr(), values.as_ptr(), 5, work.as_mut_ptr(), d.as_mut_ptr())
                            }
                            _ => {
                                let calls = [($pc as unsafe extern "C" fn(_, _, _, _) -> _, pchip::pchip_slopes::<$t> as fn(_, _, _) -> _),
                                    ($ak, akima::akima_slopes::<$t>), ($mk, akima::makima_slopes::<$t>)];
                                let (c, core) = calls[(method - 5) as usize];
                                core(&x, values, &mut expected).unwrap();
                                c(x.as_ptr(), values.as_ptr(), 5, d.as_mut_ptr())
                            }
                        };
                        assert_eq!(status, 0);
                        assert_eq!(d.map(<$t>::to_bits), expected.map(<$t>::to_bits));
                        rm_interp_last_error(&mut record); assert_eq!(record, ZERO);
                        let curve = RmInterpCurve { x: x.as_ptr(), y: values.as_ptr(), d: d.as_ptr(), n: 5, extrapolate: 0 };
                        let mut out = [0.0 as $t; 3];
                        assert_eq!($eval(&curve, 1.25, out.as_mut_ptr()), 0);
                        let reference = PiecewiseCubic::new(&x, values, &expected, Extrapolate::Error).unwrap().eval(1.25).unwrap();
                        assert_eq!(out.map(<$t>::to_bits), reference.map(<$t>::to_bits));
                    }
                    let mut end = RmInterpEnd { kind: 4, left: 0.5 as $t, right: -1.0 };
                    assert!(end_from_code(end.kind, end.left, end.right).is_none());
                    assert_eq!($cs(x.as_ptr(), y.as_ptr(), 5, end, work.as_mut_ptr(), d.as_mut_ptr()), 6);
                    rm_interp_last_error(&mut record);
                    assert_eq!(CStr::from_ptr(record.name.as_ptr()).to_bytes(), b"end");
                    assert_eq!(CStr::from_ptr(record.reason.as_ptr()).to_bytes(), b"kind must be 0 to 3");
                    end.kind = 2; end.left = <$t>::NAN;
                    let error = spline::cubic_spline_slopes(&x, &y, spline::EndCondition::Clamped { left: end.left, right: end.right }, &mut work, &mut expected).unwrap_err();
                    assert_eq!($cs(x.as_ptr(), y.as_ptr(), 5, end, work.as_mut_ptr(), d.as_mut_ptr()), error_status(&error));
                    rm_interp_last_error(&mut record); assert_eq!(record, error_record(&error));
                    for kind in [RM_INTERP_END_NOT_A_KNOT, RM_INTERP_END_NATURAL] {
                        end.kind = kind;
                        assert_eq!($cs(x.as_ptr(), y.as_ptr(), 5, end, work.as_mut_ptr(), d.as_mut_ptr()), 0);
                    }
                    end = RmInterpEnd::default();
                    let bad_y = [1.0 as $t, <$t>::NAN, 2.0, 2.0, 0.0];
                    // A common call table exercises every pointer and small-count boundary.
                    type Call = fn(*const $t, *const $t, usize, RmInterpEnd<$t>, *mut $t, *mut $t) -> i32;
                    let calls: [Call; 5] = [
                        |x,y,n,e,w,d| $cs(x,y,n,e,w,d), |x,y,n,_,w,d| $ps(x,y,n,w,d),
                        |x,y,n,_,_,d| $pc(x,y,n,d), |x,y,n,_,_,d| $ak(x,y,n,d), |x,y,n,_,_,d| $mk(x,y,n,d)];
                    for (method, call) in calls.into_iter().enumerate() {
                        assert_eq!(call(x.as_ptr(), bad_y.as_ptr(), 5, end, work.as_mut_ptr(), d.as_mut_ptr()), 3);
                        rm_interp_last_error(&mut record);
                        assert_eq!(record, error_record(&Error::NotFinite { name: "y", index: 1 }));
                        d.fill(99.0);
                        assert_eq!(call(x.as_ptr(), y.as_ptr(), 5, end, work.as_mut_ptr(), core::ptr::null_mut()), 9);
                        rm_interp_last_error(&mut record);
                        assert_eq!(CStr::from_ptr(record.name.as_ptr()).to_bytes(), b"d");
                        if method < 2 {
                            assert_eq!(call(x.as_ptr(), y.as_ptr(), 5, end, core::ptr::null_mut(), d.as_mut_ptr()), 9);
                            rm_interp_last_error(&mut record);
                            assert_eq!(CStr::from_ptr(record.name.as_ptr()).to_bytes(), b"work");
                        }
                        assert_eq!(d, [99.0; 5]);
                        for n in [0, 1] {
                            assert_eq!(call(x.as_ptr(), y.as_ptr(), n, end, work.as_mut_ptr(), d.as_mut_ptr()), 1);
                            rm_interp_last_error(&mut record);
                            assert_eq!((record.expected, record.found), (if method == 1 { 3 } else { 2 }, n as u64));
                            assert_eq!(call(core::ptr::null(), y.as_ptr(), n, end, work.as_mut_ptr(), d.as_mut_ptr()), 9);
                            assert_eq!(call(x.as_ptr(), core::ptr::null(), n, end, work.as_mut_ptr(), d.as_mut_ptr()), 9);
                        }
                        assert_eq!(call(x.as_ptr(), y.as_ptr(), usize::MAX, end, work.as_mut_ptr(), d.as_mut_ptr()), 6);
                        rm_interp_last_error(&mut record);
                        assert_eq!(record, error_record(&Error::InvalidInput { name: "n", reason: "is too large" }));
                    }
                    assert_eq!($ps(x.as_ptr(), y.as_ptr(), 5, work.as_mut_ptr(), d.as_mut_ptr()), 6);
                    rm_interp_last_error(&mut record);
                    assert_eq!(CStr::from_ptr(record.name.as_ptr()).to_bytes(), b"y");
                    assert_eq!($ps(x.as_ptr(), y.as_ptr(), 2, work.as_mut_ptr(), d.as_mut_ptr()), 1);
                    rm_interp_last_error(&mut record);
                    assert_eq!((record.expected, record.found), (3, 2));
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
    fn layout_and_text() { assert_eq!(size_of::<RmInterpError>(), 128); assert_eq!( [
                core::mem::offset_of!(RmInterpError, expected), core::mem::offset_of!(RmInterpError, found),
                core::mem::offset_of!(RmInterpError, index), core::mem::offset_of!(RmInterpError, status),
                core::mem::offset_of!(RmInterpError, name), core::mem::offset_of!(RmInterpError, reason) ],
            [0, 8, 16, 24, 28, 48] ); for (i, name) in [ "ok", "too_few_points", "not_increasing", "not_finite",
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
                let mut record = ZERO;
                // SAFETY: all non-null pointers refer to live arrays with sufficient capacity; invalid inputs are rejected before dereference.
                unsafe { for rule in 0..=1 { c.extrapolate = rule;
                        let ext = extrapolate_from_code(rule).unwrap();
                        let l = Linear::new(&x, &y, ext).unwrap();
                        let p = PiecewiseCubic::new(&x, &y, &d, ext).unwrap();
                        assert_eq!($grid(x.as_ptr(), 3, 2), 0); assert_eq!($values(y.as_ptr(), 3), 0);
                        for t in [0.5, 1.0, 2.5] { let mut i = 99;
                            assert_eq!($find(x.as_ptr(), 3, t, &mut i), 0);
                            assert_eq!(i, ricemath_interp::find_interval(&x, t));
                            assert_eq!($le(&c, t, out.as_mut_ptr()), 0); let [v, d1] = l.eval(t).unwrap();
                            assert_eq!( [out[0].to_bits(), out[1].to_bits()], [v.to_bits(), d1.to_bits()] );
                            assert_eq!($ce(&c, t, out.as_mut_ptr()), 0); let [v, d1, d2] = p.eval(t).unwrap();
                            assert_eq!( out.map(<$t>::to_bits), [v.to_bits(), d1.to_bits(), d2.to_bits()] ); }
                        assert_eq!($li(&c, 0.0, 3.0, out.as_mut_ptr()), 0);
                        assert_eq!(out[0].to_bits(), l.integral(0.0, 3.0).unwrap().to_bits());
                        assert_eq!($ci(&c, 0.0, 3.0, out.as_mut_ptr()), 0);
                        assert_eq!(out[0].to_bits(), p.integral(0.0, 3.0).unwrap().to_bits()); }
                    c.extrapolate = 0; out = [99.0; 3]; assert_eq!($ce(&c, 4.0, out.as_mut_ptr()), 7);
                    assert_eq!(out, [99.0; 3]); assert_eq!(rm_interp_last_error(&mut record), 0);
                    assert_eq!(record, RmInterpError { status: 7, ..ZERO });
                    let bad = [1.0, <$t>::NAN, 2.0]; c.y = bad.as_ptr();
                    assert_eq!($le(&c, 0.5, out.as_mut_ptr()), 3); rm_interp_last_error(&mut record);
                    assert_eq!((record.name[0], record.index), (c_char::try_from(b'y').unwrap(), 1)); c.y = y.as_ptr();
                    let bad_x = [0.0, 1.0, 1.0]; c.x = bad_x.as_ptr();
                    assert_eq!($ce(&c, 0.5, out.as_mut_ptr()), 2); rm_interp_last_error(&mut record);
                    assert_eq!(record.index, 2); c.x = x.as_ptr(); c.n = 1;
                    assert_eq!($le(&c, 0.5, out.as_mut_ptr()), 1); rm_interp_last_error(&mut record);
                    assert_eq!((record.expected, record.found), (2, 1)); c.n = 3; c.extrapolate = 2;
                    assert_eq!($ce(&c, 0.5, out.as_mut_ptr()), 6); rm_interp_last_error(&mut record);
                    assert_eq!( CStr::from_ptr(record.name.as_ptr()).to_bytes(), b"extrapolate" );
                    c.y = core::ptr::null(); assert_eq!($le(&c, 0.5, out.as_mut_ptr()), 9);
                    rm_interp_last_error(&mut record); assert_eq!(record.name[0], c_char::try_from(b'y').unwrap());
                    assert_eq!(rm_interp_last_error(core::ptr::null_mut()), 9); let mut again = ZERO;
                    rm_interp_last_error(&mut again); assert_eq!(again, record);
                    assert_eq!($grid(x.as_ptr(), 3, 2), 0); rm_interp_last_error(&mut record);
                    assert_eq!(record, ZERO);
                    assert_eq!($le(core::ptr::null(), 0.0, out.as_mut_ptr()), 9);
                    assert_eq!($le(&c, 0.0, core::ptr::null_mut()), 9);
                    c.y = y.as_ptr(); c.extrapolate = 0; c.n = 0;
                    assert_eq!($le(&c, 0.0, out.as_mut_ptr()), 1);
                    assert_eq!($grid(core::ptr::null(), 0, 2), 9);
                    c.n = isize::MAX as usize / size_of::<$t>() + 1; c.extrapolate = 2;
                    assert_eq!($ce(&c, 0.0, out.as_mut_ptr()), 6); rm_interp_last_error(&mut record);
                    assert_eq!(CStr::from_ptr(record.name.as_ptr()).to_bytes(), b"n");
                    c.n = 3; c.extrapolate = 0; c.d = core::ptr::null();
                    assert_eq!($le(&c, 0.5, out.as_mut_ptr()), 0);
                    assert_eq!($ce(&c, 0.5, out.as_mut_ptr()), 9);
 } } }; } cases!( double, f64, rm_interp_check_grid,
        rm_interp_check_values, rm_interp_find_interval, rm_interp_linear_eval, rm_interp_linear_integral,
        rm_interp_cubic_eval, rm_interp_cubic_integral ); cases!( single, f32, rm_interp_check_grid_f32,
        rm_interp_check_values_f32, rm_interp_find_interval_f32, rm_interp_linear_eval_f32,
        rm_interp_linear_integral_f32, rm_interp_cubic_eval_f32, rm_interp_cubic_integral_f32 ); }
use core::panic::AssertUnwindSafe;
use core::{cell::Cell, ffi::c_char, mem::size_of};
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
/// Calling-thread error record. Start with all fields zero, then set status.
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
#[expect(
    clippy::multiple_unsafe_ops_per_block,
    reason = "one unsafe region wraps the checked run helper and its slice closure"
)]
unsafe fn slope_run<T: Float>(
    n: usize,
    args: [(*const T, &str); 2],
    work: Option<(*mut T, usize)>,
    d: *mut T,
    f: impl FnOnce([&[T]; 2], &mut [T], &mut [T]) -> Result<(), Error>,
) -> i32 {
    if d.is_null() {
        return null("d");
    }
    let work_len = if let Some((p, factor)) = work {
        if p.is_null() {
            return null("work");
        }
        let Some(len) = n
            .checked_mul(factor)
            .filter(|&len| len <= isize::MAX as usize / size_of::<T>())
        else {
            return finish(error_record(&Error::InvalidInput {
                name: "n",
                reason: "is too large",
            }));
        };
        len
    } else {
        0
    };
    // SAFETY: caller supplies input arrays; run checks their nullness and n before creating slices.
    unsafe {
        run(n, args, &mut (), 0, |inputs, _| {
            // SAFETY: run checked n; caller supplies exclusive writable d storage disjoint from inputs/work.
            let d = slice_mut(d, n);
            // SAFETY: work was checked for null and byte length; caller supplies exclusive writable storage.
            let work = match work {
                Some((p, _)) => slice_mut(p, work_len),
                None => &mut [],
            };
            f(inputs, work, d)
        })
    }
}
#[rustfmt::skip]
macro_rules! slope_exports {
    ($t:ty, $cs:ident, $ps:ident, $pc:ident, $ak:ident, $mk:ident) => {
        /// Compute cubic spline slopes. n gives every length: x, y, d and work have n values.
        /// Null pointers return 9 even for n=0; `n=0/1` otherwise gives `TooFewPoints`.
        /// `LengthMismatch` and `BufferTooShort` cannot occur. On error, `d`/`work` are unspecified.
        /// # Safety
        /// x/y point to n readable aligned values; d/work point to n writable aligned values.
        /// d and work overlap no other array. Pointers remain live throughout the call.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $cs(x: *const $t, y: *const $t, n: usize,
            end: RmInterpEnd<$t>, work: *mut $t, d: *mut $t) -> i32 {
            // SAFETY: caller upholds the documented array sizes and disjoint writable storage.
            unsafe { slope_run(n, [(x, "x"), (y, "y")], Some((work, 1)), d, |[x,y], work, d| {
                let end = end_from_code(end.kind, end.left, end.right).ok_or(Error::InvalidInput {
                    name: "end", reason: "kind must be 0 to 3" })?;
                ricemath_interp::spline::cubic_spline_slopes(x, y, end, work, d)
            }) }
        }
        /// Compute periodic slopes. n gives every length: x/y/d have n values; work has 2*n.
        /// Overflow of 2*n or a byte length returns 6 for n. Null pointers return 9 even for n=0.
        /// `n=0/1` otherwise gives `TooFewPoints`. `LengthMismatch` and `BufferTooShort` cannot occur.
        /// On error, d/work are unspecified.
        /// # Safety
        /// x/y point to n readable aligned values; d to n writable values; work to 2*n writable values.
        /// d/work are aligned, overlap no other array, and all pointers remain live throughout the call.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $ps(x: *const $t, y: *const $t, n: usize, work: *mut $t, d: *mut $t) -> i32 {
            // SAFETY: caller upholds the documented array sizes and disjoint writable storage.
            unsafe { slope_run(n, [(x, "x"), (y, "y")], Some((work, 2)), d, |[x,y], work, d| {
                ricemath_interp::periodic::periodic_spline_slopes(x, y, work, d)
            }) }
        }
        slope_exports!(@simple $t, $pc, pchip, pchip_slopes, "Compute PCHIP slopes.");
        slope_exports!(@simple $t, $ak, akima, akima_slopes, "Compute Akima slopes.");
        slope_exports!(@simple $t, $mk, akima, makima_slopes, "Compute makima slopes.");
    };
    (@simple $t:ty, $name:ident, $module:ident, $core:ident, $doc:literal) => {
        #[doc = $doc]
        /// n gives every length: x, y and d have n values.
        /// Null pointers return 9 even for n=0; `n=0/1` otherwise gives `TooFewPoints`.
        /// `LengthMismatch` and `BufferTooShort` cannot occur. On error, `d` is unspecified.
        /// # Safety
        /// x/y point to n readable aligned values; d points to n writable aligned values.
        /// d overlaps no other array. Pointers remain live throughout the call.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name(x: *const $t, y: *const $t, n: usize, d: *mut $t) -> i32 {
            // SAFETY: caller upholds the documented array sizes and disjoint writable storage.
            unsafe { slope_run(n, [(x, "x"), (y, "y")], None, d, |[x,y], _, d| {
                ricemath_interp::$module::$core(x, y, d)
            }) }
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
fn text<const N: usize>(out: &mut [c_char; N], s: &str) {
    for (dst, byte) in out.iter_mut().take(N - 1).zip(s.bytes()) {
        *dst = c_char::from_ne_bytes([byte]);
    }
}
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
/// Decode the C outside rule.
#[must_use]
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
#[rustfmt::skip]
macro_rules! exports {
    ($t:ty, $grid:ident, $values:ident, $find:ident, $le:ident, $li:ident, $ce:ident, $ci:ident) => {
        /// Check n knots, requiring `min_points`.
        /// # Safety
        /// x must reference n readable aligned elements, even for n=0; null is rejected.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $grid(x: *const $t, n: usize, min_points: usize) -> i32 { let mut out = ();
            // SAFETY: caller provides valid input storage; local output is writable.
            unsafe { run(n, [(x, "x")], &mut out, 0, |[x], _| {
                    ricemath_interp::check_grid("x", x, min_points) }) } }
        /// Check n finite values.
        /// # Safety
        /// v must reference n readable aligned elements, even for n=0; null is rejected.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $values(v: *const $t, n: usize) -> i32 { let mut out = ();
            // SAFETY: caller provides valid input storage; local output is writable.
            unsafe { run(n, [(v, "y")], &mut out, 0, |[v], _| { ricemath_interp::check_values("y", v, n)
                }) } }
        /// Find the interval after checking the grid.
        /// # Safety
        /// x must reference n readable aligned elements; out must be writable and disjoint.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $find(x: *const $t, n: usize, t: $t, out: *mut usize) -> i32 {
            // SAFETY: caller upholds the documented pointer contracts.
            unsafe { run(n, [(x, "x")], out, 0, |[x], _| { ricemath_interp::check_grid("x", x, 2)?;
                    Ok(ricemath_interp::find_interval(x, t)) }) } }
        /// Evaluate linear value and derivative into two outputs.
        /// # Safety
        /// curve and its n knots/values must be readable and aligned; out must hold two
        /// writable elements disjoint from inputs. d may be null. Null pointers are rejected.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $le(c: *const RmInterpCurve<$t>, t: $t, out: *mut $t) -> i32 {
            // SAFETY: caller provides the descriptor, inputs and two output elements.
            unsafe { curve(c, out.cast::<[$t; 2]>(), false, |[x, y, _], e| { Linear::new(x, y, e)?.eval(t)
                }) } }
        /// Integrate linear pieces into one output.
        /// # Safety
        /// curve and its n knots/values must be readable and aligned; out must hold one
        /// writable element disjoint from inputs. d may be null. Null pointers are rejected.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $li( c: *const RmInterpCurve<$t>, a: $t, b: $t, out: *mut $t, ) -> i32 {
            // SAFETY: caller provides the descriptor, inputs and one output element.
            unsafe { curve(c, out, false, |[x, y, _], e| { Linear::new(x, y, e)?.integral(a, b) }) } }
        /// Evaluate cubic value and two derivatives into three outputs.
        /// # Safety
        /// curve and its n knots/values/slopes must be readable and aligned; out must hold
        /// three writable elements disjoint from inputs. Null pointers are rejected.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $ce(c: *const RmInterpCurve<$t>, t: $t, out: *mut $t) -> i32 {
            // SAFETY: caller provides the descriptor, inputs and three output elements.
            unsafe { curve(c, out.cast::<[$t; 3]>(), true, |[x, y, d], e| {
                    PiecewiseCubic::new(x, y, d, e)?.eval(t) }) } }
        /// Integrate cubic pieces into one output.
        /// # Safety
        /// curve and its n knots/values/slopes must be readable and aligned; out must hold
        /// one writable element disjoint from inputs. Null pointers are rejected.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $ci( c: *const RmInterpCurve<$t>, a: $t, b: $t, out: *mut $t, ) -> i32 {
            // SAFETY: caller provides the descriptor, inputs and one output element.
            unsafe { curve(c, out, true, |[x, y, d], e| { PiecewiseCubic::new(x, y, d, e)?.integral(a, b)
                }) } } }; }
#[rustfmt::skip]
exports!(f64, rm_interp_check_grid, rm_interp_check_values, rm_interp_find_interval,
    rm_interp_linear_eval, rm_interp_linear_integral, rm_interp_cubic_eval, rm_interp_cubic_integral);
#[rustfmt::skip]
exports!(f32, rm_interp_check_grid_f32, rm_interp_check_values_f32, rm_interp_find_interval_f32,
    rm_interp_linear_eval_f32, rm_interp_linear_integral_f32, rm_interp_cubic_eval_f32, rm_interp_cubic_integral_f32);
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
    p: *const RmInterpGrid2<T>,
    extra: [(*const T, &str); N],
    out: *mut U,
    code: i32,
    cubic: bool,
    f: impl FnOnce([&[T]; 3], [usize; 2], Extrapolate) -> Result<U, Error>,
) -> i32 {
    if p.is_null() {
        return null("grid");
    }
    // SAFETY: caller supplies one readable aligned descriptor.
    let g = unsafe { *p };
    for (p, name) in [(g.x, "x"), (g.y, "y"), (g.z, "z")]
        .into_iter()
        .chain(extra)
    {
        if p.is_null() {
            return null(name);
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
    unsafe { run::<T, U, 0>(0, [], out, code, body) }
}
unsafe fn batch_run<T: Float>(
    c: *const RmInterpCurve<T>,
    t: *const T,
    m: usize,
    out: *mut T,
    cubic: bool,
) -> i32 {
    if t.is_null() {
        return null("t");
    }
    if out.is_null() {
        return null("out");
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
    unsafe { curve(c, &mut (), cubic, body) }
}
#[rustfmt::skip]
macro_rules! grid_batch_exports {
    ($t:ty, $linear:ident, $cubic:ident, $bilinear:ident, $slopes:ident, $bicubic:ident) => {
        grid_batch_exports!(@batch $t, $linear, false, "Evaluate linear values at sorted points; curve.d is ignored.");
        grid_batch_exports!(@batch $t, $cubic, true, "Evaluate cubic values at sorted points; curve.d has n slopes.");
        /// Evaluate [value, dz/dx, dz/dy], writing three outputs only on success.
        /// x/y have nx/ny values; z has nx*ny values. Null pointers return 9 even for zero counts.
        /// Overflow or excessive byte lengths return 6 for nx/ny with reason "is too large".
        /// Zero counts reach the core. `LengthMismatch` and `BufferTooShort` cannot occur.
        /// extrapolate must be 0 or 1; other codes return 6 named extrapolate.
        /// # Safety
        /// grid and its stated arrays must be readable, aligned and live; out holds three
        /// writable aligned values and overlaps no other array.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $bilinear(grid: *const RmInterpGrid2<$t>, px: $t, py: $t,
            extrapolate: i32, out: *mut $t) -> i32 {
            // SAFETY: caller supplies descriptor, readable grid arrays and disjoint output storage.
            unsafe { grid_run(grid, [], out.cast::<[$t;3]>(), extrapolate, false, |[x,y,z], _, ext| {
                ricemath_interp::bilinear::bilinear(x,y,z,[px,py],ext)
            }) }
        }
        /// Compute slopes in zx, zy, zxy blocks, each in z order.
        /// x/y have nx/ny values; z has nx*ny; slopes has 3*nx*ny; work has 3*max(nx,ny).
        /// Null pointers return 9 even for zero counts; zero counts otherwise reach the core.
        /// Overflow or excessive byte lengths return 6 for nx/ny with reason "is too large".
        /// `LengthMismatch` and `BufferTooShort` cannot occur. On error, slopes/work are unspecified.
        /// # Safety
        /// grid and its stated arrays must be readable, aligned and live. work/slopes hold the
        /// stated writable aligned counts. Each writable array overlaps no other array.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $slopes(grid: *const RmInterpGrid2<$t>, work: *mut $t, slopes: *mut $t) -> i32 {
            // SAFETY: caller supplies descriptor and disjoint writable arrays with the documented lengths.
            unsafe { grid_run(grid, [(work.cast_const(), "work"), (slopes.cast_const(), "slopes")],
                &mut (), 0, true, |[x,y,z], [ns,nw], _| {
                    ricemath_interp::bicubic::bicubic_slopes(x,y,z,slice_mut(work,nw),slice_mut(slopes,ns))
                }) }
        }
        /// Evaluate [value, dz/dx, dz/dy], writing three outputs only on success.
        /// x/y have nx/ny values; z has nx*ny; slopes has 3*nx*ny in zx, zy, zxy blocks.
        /// Null pointers return 9 even for zero counts; zero counts otherwise reach the core.
        /// Overflow or excessive byte lengths return 6 for nx/ny with reason "is too large".
        /// `LengthMismatch` and `BufferTooShort` cannot occur. extrapolate must be 0 or 1 (else 6).
        /// # Safety
        /// grid, its stated arrays and slopes must be readable, aligned and live; out holds
        /// three writable aligned values and overlaps no other array.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $bicubic(grid: *const RmInterpGrid2<$t>, slopes: *const $t,
            px: $t, py: $t, extrapolate: i32, out: *mut $t) -> i32 {
            // SAFETY: caller supplies descriptor, readable grid/slopes and disjoint output storage.
            unsafe { grid_run(grid, [(slopes,"slopes")], out.cast::<[$t;3]>(), extrapolate, true,
                |[x,y,z], [ns,_], ext| {
                    ricemath_interp::bicubic::bicubic(x,y,z,core::slice::from_raw_parts(slopes,ns),[px,py],ext)
                }) }
        }
    };
    (@batch $t:ty, $name:ident, $cubic:literal, $doc:literal) => {
        #[doc = $doc]
        /// curve.x/y have n values; t/out have m values. Null pointers return 9 even for zero counts.
        /// n/m above `isize::MAX/size_of(T)` return 6 for n/m with reason "is too large".
        /// Zero counts reach the core. `LengthMismatch` and `BufferTooShort` cannot occur.
        /// Invalid extrapolate codes return 6. On error, values before the bad point are written.
        /// # Safety
        /// curve and its stated arrays and t must be readable, aligned and live; out holds m
        /// writable aligned values and overlaps no other array.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name(curve: *const RmInterpCurve<$t>, t: *const $t, m: usize, out: *mut $t) -> i32 {
            // SAFETY: caller supplies the documented descriptor and disjoint arrays.
            unsafe { batch_run(curve,t,m,out,$cubic) }
        }
    };
}
#[rustfmt::skip]
grid_batch_exports!(f64, rm_interp_linear_values_sorted, rm_interp_cubic_values_sorted,
    rm_interp_bilinear, rm_interp_bicubic_slopes, rm_interp_bicubic);
#[rustfmt::skip]
grid_batch_exports!(f32, rm_interp_linear_values_sorted_f32, rm_interp_cubic_values_sorted_f32,
    rm_interp_bilinear_f32, rm_interp_bicubic_slopes_f32, rm_interp_bicubic_f32);
