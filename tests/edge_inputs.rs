//! Edge inputs: NaN, infinity, -0.0, the smallest and the largest numbers in each argument of each plain function,
//! and wrong lengths. The result is an error or a value without NaN, never a panic. The message names the function.
//!
//! // not here: batch_kernel: gives a text and has no argument
//! // not here: force_scalar: has one flag and no number
//! // not here: error_kind: C-only wrapper that maps an error to a number
//! // not here: error_kind_name: C-only wrapper that gives a text
//! // not here: status_name: C-only wrapper that gives a text
//! // not here: version: C-only wrapper that gives a text
//! // not here: cubic_eval: C-only wrapper of `PiecewiseCubic::eval`, which has its sweep here
//! // not here: cubic_integral: C-only wrapper of `PiecewiseCubic::integral`, which has its sweep here
//! // not here: linear_eval: C-only wrapper of `Linear::eval`, which has its sweep here
//! // not here: linear_integral: C-only wrapper of `Linear::integral`, which has its sweep here

use core::fmt::Debug;
use core::panic::AssertUnwindSafe;
use ricemath_interp::aaa::*;
use ricemath_interp::akima::*;
use ricemath_interp::batch::*;
use ricemath_interp::bicubic::*;
use ricemath_interp::bilinear::*;
use ricemath_interp::bspline::*;
use ricemath_interp::cubic::*;
use ricemath_interp::fd_weights::*;
use ricemath_interp::grid::*;
use ricemath_interp::linear::*;
use ricemath_interp::ndgrid::*;
use ricemath_interp::pchip::*;
use ricemath_interp::periodic::*;
use ricemath_interp::rational::*;
use ricemath_interp::scattered::*;
use ricemath_interp::smoothing::*;
use ricemath_interp::spline::*;
use ricemath_interp::uncertain::*;
use std::panic::catch_unwind;

const SPECIAL: [f64; 12] = [
    f64::NAN,
    f64::INFINITY,
    f64::NEG_INFINITY,
    0.0,
    -0.0,
    5.0e-324,
    -5.0e-324,
    f64::MIN_POSITIVE,
    f64::MAX,
    f64::MIN,
    1.0,
    -1.0,
];

/// Runs the call; a panic gives the name of the function. Gives the fault, if any.
fn run<R: Debug, E: Debug>(
    name: &str,
    a: &[f64],
    call: impl FnOnce() -> Result<R, E>,
) -> Option<String> {
    let Ok(result) = catch_unwind(AssertUnwindSafe(call)) else {
        return Some(format!("panic in {name}{a:?}"));
    };
    let value = result.ok()?;
    if a.iter().any(|x| x.is_nan()) {
        return Some(format!("{name}{a:?}: NaN was accepted"));
    }
    let text = format!("{value:?}");
    text.contains("NaN").then(|| format!("{name}{a:?} gave {text}"))
}

/// The same as `run` for a function whose documentation permits NaN: NaN in, NaN out is not a fault.
/// Only a panic is a fault.
fn run_nan_permitted<R: Debug, E: Debug>(
    name: &str,
    a: &[f64],
    call: impl FnOnce() -> Result<R, E>,
) -> Option<String> {
    catch_unwind(AssertUnwindSafe(call))
        .is_err()
        .then(|| format!("panic in {name}{a:?}"))
}

/// Puts each special value in each argument, alone and in two arguments at the same time.
/// Gives the first fault of the function.
fn sweep<const N: usize, R: Debug, E: Debug>(
    name: &str,
    good: [f64; N],
    runner: fn(&str, &[f64], &mut dyn FnMut() -> Result<R, E>) -> Option<String>,
    call: impl Fn([f64; N]) -> Result<R, E>,
) -> Option<String> {
    if call(good).is_err() {
        return Some(format!("{name}: the good input fails"));
    }
    for i in 0..N {
        for j in i..N {
            for x in SPECIAL {
                for y in SPECIAL {
                    let mut a = good;
                    a[j] = y;
                    a[i] = x;
                    if let Some(fault) = runner(name, &a, &mut || call(a)) {
                        return Some(fault);
                    }
                }
            }
        }
    }
    None
}

fn strict<R: Debug, E: Debug>(
    name: &str,
    a: &[f64],
    call: &mut dyn FnMut() -> Result<R, E>,
) -> Option<String> {
    run(name, a, call)
}

fn permitted<R: Debug, E: Debug>(
    name: &str,
    a: &[f64],
    call: &mut dyn FnMut() -> Result<R, E>,
) -> Option<String> {
    run_nan_permitted(name, a, call)
}

macro_rules! sweeps {
    ($($name:ident($($a:ident = $good:expr),+) => $call:expr;)+) => {{
        let mut faults: Vec<String> = Vec::new();
        $(faults.extend(sweep(stringify!($name), [$($good),+], strict, |[$($a),+]| $call));)+
        assert!(faults.is_empty(), "{}", faults.join("\n"));
    }};
}

/// For a function whose documentation permits NaN (the reason is in a comment at the call).
macro_rules! sweeps_nan_permitted {
    ($($name:ident($($a:ident = $good:expr),+) => $call:expr;)+) => {{
        let mut faults: Vec<String> = Vec::new();
        $(faults.extend(sweep(stringify!($name), [$($good),+], permitted, |[$($a),+]| $call));)+
        assert!(faults.is_empty(), "{}", faults.join("\n"));
    }};
}

fn xs(a: f64) -> [f64; 6] {
    [0.0, a, 2.0, 3.0, 4.0, 5.0]
}

fn ys(b: f64) -> [f64; 6] {
    [0.5, b, 0.25, 2.0, 1.0, 3.0]
}

const GRID3: [f64; 3] = [0.0, 1.0, 2.0];
const Z9: [f64; 9] = [0.5, 1.5, 0.25, 2.0, 1.0, 3.0, 0.75, 1.25, 2.25];
const Z27: [f64; 27] = [
    0.5, 1.5, 0.25, 2.0, 1.0, 3.0, 0.75, 1.25, 2.25, 0.5, 1.75, 0.5, 2.5, 1.5, 3.5, 1.0, 1.5, 2.0,
    0.25, 1.25, 0.75, 2.25, 1.25, 2.75, 0.5, 1.0, 1.5,
];
const NAK: EndCondition<f64> = EndCondition::NotAKnot;

#[test]
fn grid_cubic_and_linear() {
    sweeps! {
        check_grid(a = 1.0) => check_grid("x", &xs(a), 2);
        check_values(a = 1.0) => check_values("y", &[a, 1.0], 2);
        cubic_new(a = 1.0, b = 1.5, d = 0.5) =>
            PiecewiseCubic::new(&xs(a), &ys(b), &[0.1, d, 0.2, 0.3, 0.4, 0.5], Extrapolate::Error).map(|c| c.knots().len());
        cubic_eval(a = 1.0, b = 1.5, d = 0.5, t = 2.5) =>
            PiecewiseCubic::new(&xs(a), &ys(b), &[0.1, d, 0.2, 0.3, 0.4, 0.5], Extrapolate::EndPiece).and_then(|c| c.eval(t));
        cubic_value(a = 1.0, b = 1.5, d = 0.5, t = 2.5) =>
            PiecewiseCubic::new(&xs(a), &ys(b), &[0.1, d, 0.2, 0.3, 0.4, 0.5], Extrapolate::EndPiece).and_then(|c| c.value(t));
        cubic_derivative(a = 1.0, b = 1.5, d = 0.5, t = 2.5) =>
            PiecewiseCubic::new(&xs(a), &ys(b), &[0.1, d, 0.2, 0.3, 0.4, 0.5], Extrapolate::EndPiece).and_then(|c| c.derivative(t));
        cubic_second_derivative(a = 1.0, b = 1.5, d = 0.5, t = 2.5) =>
            PiecewiseCubic::new(&xs(a), &ys(b), &[0.1, d, 0.2, 0.3, 0.4, 0.5], Extrapolate::EndPiece).and_then(|c| c.second_derivative(t));
        cubic_integral(a = 1.0, b = 1.5, d = 0.5, s = 0.5, t = 2.5) =>
            PiecewiseCubic::new(&xs(a), &ys(b), &[0.1, d, 0.2, 0.3, 0.4, 0.5], Extrapolate::EndPiece).and_then(|c| c.integral(s, t));
        linear_new(a = 1.0, b = 1.5) => Linear::new(&xs(a), &ys(b), Extrapolate::Error).map(|l| l.knots().len());
        linear_eval(a = 1.0, b = 1.5, t = 2.5) =>
            Linear::new(&xs(a), &ys(b), Extrapolate::EndPiece).and_then(|l| l.eval(t));
        linear_value(a = 1.0, b = 1.5, t = 2.5) =>
            Linear::new(&xs(a), &ys(b), Extrapolate::EndPiece).and_then(|l| l.value(t));
        linear_derivative(a = 1.0, b = 1.5, t = 2.5) =>
            Linear::new(&xs(a), &ys(b), Extrapolate::EndPiece).and_then(|l| l.derivative(t));
        linear_integral(a = 1.0, b = 1.5, s = 0.5, t = 2.5) =>
            Linear::new(&xs(a), &ys(b), Extrapolate::EndPiece).and_then(|l| l.integral(s, t));
        cubic_values_sorted(a = 1.0, b = 1.5, d = 0.5, t = 2.5) => {
            let mut out = [0.0; 2];
            PiecewiseCubic::new(&xs(a), &ys(b), &[0.1, d, 0.2, 0.3, 0.4, 0.5], Extrapolate::EndPiece)
                .and_then(|c| cubic_values_sorted(&c, &[0.5, t], &mut out)).map(|()| out)
        };
        linear_values_sorted(a = 1.0, b = 1.5, t = 2.5) => {
            let mut out = [0.0; 2];
            Linear::new(&xs(a), &ys(b), Extrapolate::EndPiece)
                .and_then(|l| linear_values_sorted(&l, &[0.5, t], &mut out)).map(|()| out)
        };
    }
}

#[test]
fn slopes() {
    sweeps! {
        pchip_slopes(a = 1.0, b = 1.5) => { let mut d = [0.0; 6]; pchip_slopes(&xs(a), &ys(b), &mut d).map(|()| d) };
        akima_slopes(a = 1.0, b = 1.5) => { let mut d = [0.0; 6]; akima_slopes(&xs(a), &ys(b), &mut d).map(|()| d) };
        makima_slopes(a = 1.0, b = 1.5) => { let mut d = [0.0; 6]; makima_slopes(&xs(a), &ys(b), &mut d).map(|()| d) };
        cubic_spline_slopes(a = 1.0, b = 1.5) => {
            let mut d = [0.0; 6];
            cubic_spline_slopes(&xs(a), &ys(b), NAK, &mut [0.0; 64], &mut d).map(|()| d)
        };
        cubic_spline_slopes_natural(a = 1.0, b = 1.5) => {
            let mut d = [0.0; 6];
            cubic_spline_slopes(&xs(a), &ys(b), EndCondition::Natural, &mut [0.0; 64], &mut d).map(|()| d)
        };
        cubic_spline_slopes_clamped(l = 0.5, r = -0.5) => {
            let mut d = [0.0; 6];
            cubic_spline_slopes(&xs(1.0), &ys(1.5), EndCondition::Clamped { left: l, right: r }, &mut [0.0; 64], &mut d).map(|()| d)
        };
        cubic_spline_slopes_second(l = 0.5, r = -0.5) => {
            let mut d = [0.0; 6];
            cubic_spline_slopes(&xs(1.0), &ys(1.5), EndCondition::SecondDerivative { left: l, right: r }, &mut [0.0; 64], &mut d).map(|()| d)
        };
        periodic_spline_slopes(a = 1.0, b = 1.5) => {
            let mut d = [0.0; 6];
            periodic_spline_slopes(&xs(a), &[b, 1.5, 0.25, 2.0, 1.0, b], &mut [0.0; 64], &mut d).map(|()| d)
        };
        bilinear(a = 1.0, b = 1.5, p = 0.5, q = 0.5) =>
            bilinear(&[0.0, a, 2.0], &[0.0, b, 2.0], &Z9, [p, q], Extrapolate::EndPiece);
        bicubic_slopes(a = 1.0, b = 1.5) => {
            let mut s = [0.0; 27];
            bicubic_slopes(&[0.0, a, 2.0], &[0.0, b, 2.0], &Z9, &mut [0.0; 256], &mut s).map(|()| s)
        };
        bicubic(a = 1.0, b = 1.5, p = 0.5, q = 0.5) => {
            let (x, y) = ([0.0, a, 2.0], [0.0, b, 2.0]);
            let mut s = [0.0; 27];
            bicubic_slopes(&x, &y, &Z9, &mut [0.0; 256], &mut s)
                .and_then(|()| bicubic(&x, &y, &Z9, &s, [p, q], Extrapolate::EndPiece))
        };
    }
}

#[test]
fn grids_of_many_axes() {
    let n = tricubic_slopes_len(3, 3, 3);
    sweeps! {
        tricubic_slopes(a = 1.0, w = 1.0) => {
            let mut s = vec![0.0; n];
            tricubic_slopes(&[0.0, a, 2.0], &GRID3, &[0.0, w, 2.0], &Z27, &mut vec![0.0; 1024], &mut s).map(|()| s)
        };
        tricubic(a = 1.0, p = 0.5, q = 0.5, r = 0.5) => {
            let x = [0.0, a, 2.0];
            let mut s = vec![0.0; n];
            tricubic_slopes(&x, &GRID3, &GRID3, &Z27, &mut vec![0.0; 1024], &mut s)
                .and_then(|()| tricubic(&x, &GRID3, &GRID3, &Z27, &s, [p, q, r], Outside::Extend))
        };
        linear3(a = 1.0, p = 0.5, q = 0.5, r = 0.5) =>
            linear3(&[0.0, a, 2.0], &GRID3, &GRID3, &Z27, [p, q, r], Outside::Extend);
        linear_nd(a = 1.0, p = 0.5, q = 0.5) =>
            linear_nd(&[&[0.0, a, 2.0], &GRID3], &Z9, &[p, q], Outside::Extend);
        linear_nd_grad(a = 1.0, p = 0.5, q = 0.5) => {
            let mut g = [0.0; 2];
            linear_nd_grad(&[&[0.0, a, 2.0], &GRID3], &Z9, &[p, q], Outside::Extend, &mut g).map(|v| (v, g))
        };
        nearest_nd(a = 1.0, p = 0.5, q = 0.5) =>
            nearest_nd(&[&[0.0, a, 2.0], &GRID3], &Z9, &[p, q], Outside::Edge);
    }
}

#[test]
fn b_splines() {
    let t = |a: f64| [0.0, 0.0, 0.0, 0.0, a, 3.0, 5.0, 5.0, 5.0, 5.0];
    let c = |b: f64| [0.5, b, 0.25, 2.0, 1.0, 3.0];
    sweeps! {
        bspline_basis(a = 2.0, x = 2.5) => { let mut o = [0.0; 6]; bspline_basis(&t(a), 3, x, &mut o).map(|i| (i, o)) };
        bspline_basis_derivs(a = 2.0, x = 2.5) => {
            let mut o = [0.0; 24];
            bspline_basis_derivs(&t(a), 3, x, 2, &mut o).map(|i| (i, o))
        };
        bspline_value(a = 2.0, b = 1.5, x = 2.5) => bspline_value(&t(a), &c(b), 3, x);
        bspline_derivative(a = 2.0, b = 1.5, x = 2.5) => bspline_derivative(&t(a), &c(b), 3, x, 1, Extrapolate::EndPiece);
        bspline_integral(a = 2.0, b = 1.5, s = 0.5, x = 2.5) => bspline_integral(&t(a), &c(b), 3, s, x);
        bspline_insert_knot(a = 2.0, b = 1.5, x = 2.5) => {
            let (mut to, mut co) = ([0.0; 11], [0.0; 7]);
            bspline_insert_knot(&t(a), &c(b), 3, x, &mut to, &mut co).map(|()| (to, co))
        };
        bspline_interpolate_knots(a = 2.0, b = 1.5) => {
            let mut co = [0.0; 6];
            bspline_interpolate_knots(&t(a), &xs(1.0), &ys(b), 3, &mut co, &mut [0.0; 256]).map(|()| co)
        };
        bspline_interpolate(a = 1.0, b = 1.5) => {
            let (mut to, mut co) = ([0.0; 10], [0.0; 6]);
            bspline_interpolate(&xs(a), &ys(b), 3, &mut to, &mut co, &mut [0.0; 256]).map(|()| (to, co))
        };
        bspline_interpolate_end(a = 1.0, b = 1.5) => {
            let (mut to, mut co) = ([0.0; 12], [0.0; 8]);
            bspline_interpolate_end(&xs(a), &ys(b), 3, BsplineEnd::Natural, &mut to, &mut co, &mut [0.0; 256]).map(|()| (to, co))
        };
        bspline_least_squares(a = 2.0, b = 1.5) => {
            let mut co = [0.0; 6];
            bspline_least_squares(&t(a), &xs(1.0), &ys(b), 3, &mut co, &mut [0.0; 256]).map(|()| co)
        };
    }
}

#[test]
fn finite_differences_and_rational() {
    let w = [1.0, -1.0, 1.0, -1.0, 1.0, -1.0];
    sweeps! {
        fd_weights(x0 = 1.5, n = 1.0) => {
            let mut o = [0.0; 3];
            fd_weights(x0, &[0.0, n, 3.0], 1, &mut o, &mut [0.0; 64]).map(|()| o)
        };
        fd_weights_all_orders(x0 = 1.5, n = 1.0) => {
            let mut o = [0.0; 9];
            fd_weights_all_orders(x0, &[0.0, n, 3.0], 2, &mut o).map(|()| o)
        };
        derivative_sampled(a = 1.0, b = 1.5) => {
            let mut o = [0.0; 6];
            derivative_sampled(&xs(a), &ys(b), 1, 3, &mut o).map(|()| o)
        };
        derivative_sampled_u(a = 1.0, b = 1.5, u = 0.5) => {
            let (mut o, mut ou) = ([0.0; 6], [0.0; 6]);
            derivative_sampled_u(&xs(a), &ys(b), &[0.1, u, 0.1, 0.1, 0.1, 0.1], 1, 3, &mut o, &mut ou).map(|()| (o, ou))
        };
        derivative_at(a = 1.0, b = 1.5, t = 2.5) => derivative_at(&xs(a), &ys(b), t, 1, 3);
        derivative_at_u(a = 1.0, b = 1.5, u = 0.5, t = 2.5) =>
            derivative_at_u(&xs(a), &ys(b), &[0.1, u, 0.1, 0.1, 0.1, 0.1], t, 1, 3);
        floater_hormann_weights(a = 1.0) => { let mut o = [0.0; 6]; floater_hormann_weights(&xs(a), 2, &mut o).map(|()| o) };
        floater_hormann(a = 1.0, b = 1.5, t = 2.5) =>
            floater_hormann(&xs(a), &ys(b), 2, &mut [0.0; 6], t, Extrapolate::EndPiece);
        barycentric_rational_eval(a = 1.0, b = 1.5, v = 1.0, t = 2.5) =>
            barycentric_rational_eval(&xs(a), &ys(b), &[v, -1.0, 1.0, -1.0, 1.0, -1.0], t, Extrapolate::EndPiece);
        barycentric_rational_derivative(a = 1.0, b = 1.5, v = 1.0, t = 2.5) =>
            barycentric_rational_derivative(&xs(a), &ys(b), &[v, -1.0, 1.0, -1.0, 1.0, -1.0], t, Extrapolate::EndPiece);
        aaa_fit(a = 1.0, b = 1.5, tol = 1.0e-9) => {
            let mut o = [0.0; 64];
            aaa_fit(&xs(a), &ys(b), tol, 4, &mut o, &mut [0.0; 512]).map(|m| (m, o))
        };
        aaa_eval(a = 1.0, b = 1.5, t = 2.5) => {
            let mut o = [0.0; 64];
            aaa_fit(&xs(a), &ys(b), 1.0e-9, 4, &mut o, &mut [0.0; 512]).and_then(|m| aaa_eval(&o[..3 * m], t))
        };
    }
    let _ = w;
}

#[test]
fn scattered_and_smoothing() {
    let pts = |a: f64| [0.0, 0.0, a, 0.0, 0.0, 1.0, 1.0, 1.5, 2.0, 2.5];
    sweeps! {
        rbf_fit(a = 1.0, smooth = 0.0) => {
            let mut c = [0.0; 8];
            rbf_fit(Kernel::Cubic, 2, &pts(a), &[0.5, 1.5, 0.25, 2.0, 1.0], 1.0, smooth, &mut [0.0; 256], &mut c).map(|r| (r, c))
        };
        rbf_fit_gaussian(a = 1.0, shape = 0.8, smooth = 0.0) => {
            let mut c = [0.0; 5];
            rbf_fit(Kernel::Gaussian, 2, &pts(a), &[0.5, 1.5, 0.25, 2.0, 1.0], shape, smooth, &mut [0.0; 256], &mut c).map(|r| (r, c))
        };
        rbf_value(a = 1.0, shape = 0.8, p = 0.5, q = 0.5) =>
            rbf_value(Kernel::Gaussian, 2, &pts(a), &[0.1, 0.2, 0.3, 0.4, 0.5], shape, &[p, q]);
        idw_value(a = 1.0, y = 1.5, p = 0.5, q = 0.5) =>
            idw_value(2, &pts(a), &[0.5, y, 0.25, 2.0, 1.0], 2, &[p, q]);
        smoothing_spline_lambda(a = 1.0, b = 1.5, l = 0.5, w = 1.0) => {
            let (mut f, mut s) = ([0.0; 6], [0.0; 6]);
            smoothing_spline_lambda(&xs(a), &ys(b), Some(&[w, 1.0, 1.0, 1.0, 1.0, 1.0]), l, &mut f, &mut s, &mut [0.0; 256])
                .map(|r| (r.lambda(), r.edf(), r.sse(), f, s))
        };
        smoothing_spline_sse(a = 1.0, b = 1.5, target = 0.5) => {
            let (mut f, mut s) = ([0.0; 6], [0.0; 6]);
            smoothing_spline_sse(&xs(a), &ys(b), None, target, &mut f, &mut s, &mut [0.0; 256])
                .map(|r| (r.lambda(), r.edf(), r.sse(), f, s))
        };
        smoothing_spline_gcv(a = 1.0, b = 1.5, w = 1.0) => {
            let (mut f, mut s) = ([0.0; 6], [0.0; 6]);
            smoothing_spline_gcv(&xs(a), &ys(b), Some(&[w, 1.0, 1.0, 1.0, 1.0, 1.0]), &mut f, &mut s, &mut [0.0; 256])
                .map(|r| (r.lambda(), r.edf(), r.sse(), f, s))
        };
    }
}

#[test]
fn uncertainty() {
    let u = |v: f64| [0.1, v, 0.1, 0.1, 0.1, 0.1];
    let cov = |v: f64| {
        let mut c = [0.0; 36];
        for i in 0..6 {
            c[i * 6 + i] = 0.01;
        }
        c[7] = v;
        c
    };
    sweeps! {
        influence_weights_linear(a = 1.0, t = 2.5) => { let mut o = [0.0; 6]; influence_weights_linear(&xs(a), t, &mut o).map(|()| o) };
        influence_weights_cubic(a = 1.0, t = 2.5) => {
            let mut o = [0.0; 6];
            influence_weights_cubic(&xs(a), NAK, t, &mut o, &mut [0.0; 256]).map(|()| o)
        };
        linear_u(a = 1.0, b = 1.5, v = 0.1, t = 2.5) => linear_u(&xs(a), &ys(b), &u(v), t);
        linear_u_cov(a = 1.0, b = 1.5, v = 0.01, t = 2.5) => linear_u_cov(&xs(a), &ys(b), &cov(v), t);
        linear_u_xq(a = 1.0, v = 0.1, t = 2.5, ux = 0.1) => linear_u_xq(&xs(a), &ys(1.5), &u(v), t, ux);
        covariance_between_linear(a = 1.0, v = 0.1, s = 2.5, t = 3.5) => covariance_between_linear(&xs(a), &u(v), s, t);
        cubic_u(a = 1.0, b = 1.5, v = 0.1, t = 2.5) => cubic_u(&xs(a), &ys(b), &u(v), NAK, t, &mut [0.0; 512]);
        cubic_u_cov(a = 1.0, b = 1.5, v = 0.01, t = 2.5) => cubic_u_cov(&xs(a), &ys(b), &cov(v), NAK, t, &mut [0.0; 512]);
        cubic_u_xq(a = 1.0, v = 0.1, t = 2.5, ux = 0.1) => cubic_u_xq(&xs(a), &ys(1.5), &u(v), NAK, t, ux, &mut [0.0; 512]);
        covariance_between_cubic(a = 1.0, v = 0.1, s = 2.5, t = 3.5) =>
            covariance_between_cubic(&xs(a), &u(v), NAK, s, t, &mut [0.0; 512]);
        pchip_u(a = 1.0, b = 1.5, v = 0.1, t = 2.5) => pchip_u(&xs(a), &ys(b), &u(v), t, &mut [0.0; 512]);
        pchip_u_xq(a = 1.0, v = 0.1, t = 2.5, ux = 0.1) => pchip_u_xq(&xs(a), &ys(1.5), &u(v), t, ux, &mut [0.0; 512]);
        akima_u(a = 1.0, b = 1.5, v = 0.1, t = 2.5) => akima_u(&xs(a), &ys(b), &u(v), t, &mut [0.0; 512]);
        akima_u_xq(a = 1.0, v = 0.1, t = 2.5, ux = 0.1) => akima_u_xq(&xs(a), &ys(1.5), &u(v), t, ux, &mut [0.0; 512]);
    }
}

#[test]
fn functions_that_permit_nan() {
    // `find_interval` has no error type; its documentation says that a NaN `t` gives 0.
    // `noise_gain` has no error type; a NaN weight gives a NaN result, as its documentation says.
    sweeps_nan_permitted! {
        find_interval(a = 1.0, t = 2.5) => Ok::<_, ()>(find_interval(&xs(a), t));
        noise_gain(a = 0.5, b = 0.25) => Ok::<_, ()>(noise_gain(&[a, b, 0.25]));
    }
}
