//! The plain calls and their results do not change: `tests/data/plain_api.tsv` has each call and its result.
//! `{:?}` of a float is the shortest text that gives the same bits. The gate runs this test on x86-64 and on
//! ARM64, so the file also proves the same bits on both. After a wanted change run it with `WRITE_PINS=1`.
//!
//! // not here: batch_kernel: the text names the CPU kernel of the machine, so it differs between machines
//! // not here: force_scalar: sets a switch and returns nothing
//! // not here: error_kind: C-only wrapper that maps an error to a number
//! // not here: error_kind_name: C-only wrapper that gives a text
//! // not here: status_name: C-only wrapper that gives a text
//! // not here: version: C-only wrapper that gives a text
//! // not here: cubic_eval: C-only wrapper of `PiecewiseCubic::eval`
//! // not here: cubic_integral: C-only wrapper of `PiecewiseCubic::integral`
//! // not here: linear_eval: C-only wrapper of `Linear::eval`
//! // not here: linear_integral: C-only wrapper of `Linear::integral`

use core::fmt::Debug;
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
use std::collections::BTreeMap;

static X: [f64; 6] = [0.13, 0.71, 1.93, 3.07, 4.31, 5.89];
static Y: [f64; 6] = [0.37, 1.13, 0.41, 2.71, 1.87, 3.29];
static U: [f64; 6] = [0.053, 0.117, 0.071, 0.139, 0.097, 0.061];
static D: [f64; 6] = [0.41, 0.97, -0.63, 1.31, 0.29, 0.83];
static W: [f64; 6] = [1.1, 0.9, 1.3, 0.7, 1.7, 0.8];
static GX: [f64; 3] = [0.13, 1.71, 3.37];
static GY: [f64; 4] = [0.23, 1.19, 2.43, 3.61];
static GW: [f64; 3] = [0.31, 0.93, 2.17];
static GZ2: [f64; 12] = [
    0.37, 1.13, 0.41, 2.71, 1.87, 3.29, 0.57, 1.43, 2.11, 0.79, 1.61, 2.39,
];
static GZ3: [f64; 36] = [
    0.37, 1.13, 0.41, 2.71, 1.87, 3.29, 0.57, 1.43, 2.11, 0.79, 1.61, 2.39, 0.47, 1.33, 0.91, 2.17,
    1.57, 2.99, 0.67, 1.23, 1.81, 0.69, 1.31, 2.09, 0.43, 1.37, 0.97, 2.23, 1.51, 3.07, 0.61, 1.29,
    1.87, 0.73, 1.41, 2.19,
];
static PTS: [f64; 10] = [0.13, 0.27, 1.71, 0.93, 3.37, 2.11, 0.59, 3.01, 2.23, 1.77];
static PY: [f64; 5] = [0.37, 1.13, 0.41, 2.71, 1.87];
static KNOTS: [f64; 10] = [0.13, 0.13, 0.13, 0.13, 1.93, 3.07, 5.89, 5.89, 5.89, 5.89];
static COEF: [f64; 6] = [0.37, 1.13, 0.41, 2.71, 1.87, 3.29];

/// The call as text, and its result. A buffer that the call fills is a part of the result.
macro_rules! pins {
    ($($call:expr;)+) => { [$((stringify!($call), text(&$call))),+] };
}

fn text(value: &impl Debug) -> String {
    format!("{value:?}")
}

/// Runs a call that fills `out`, and returns both.
fn with<T: Clone, R>(out: &[T], call: impl FnOnce(&mut [T]) -> R) -> (R, Vec<T>) {
    let mut out = out.to_vec();
    (call(&mut out), out)
}

fn table(text: &str) -> BTreeMap<String, String> {
    text.lines()
        .filter_map(|line| line.split_once('\t'))
        .map(|(call, result)| (call.to_string(), result.to_string()))
        .collect()
}

/// The calls of `old` that are absent or have another result in `new`. A new call is not a change.
fn changes(old: &str, new: &str) -> Vec<String> {
    let new = table(new);
    table(old)
        .into_iter()
        .filter(|(call, result)| new.get(call) != Some(result))
        .map(|(call, result)| format!("{call}: was {result}, is {:?}", new.get(&call)))
        .collect()
}

fn cubic() -> PiecewiseCubic<'static, f64> {
    PiecewiseCubic::new(&X, &Y, &D, Extrapolate::EndPiece).unwrap()
}

fn line() -> Linear<'static, f64> {
    Linear::new(&X, &Y, Extrapolate::EndPiece).unwrap()
}

fn grid_calls() -> Vec<(&'static str, String)> {
    pins! {
        check_grid("x", &X, 2);
        check_values("y", &Y, 6);
        find_interval(&X, 2.37);
        find_interval(&X, -0.41);
        find_interval(&X, 7.13);
        PiecewiseCubic::new(&X, &Y, &D, Extrapolate::Error).map(|c| c.knots().len());
        cubic().eval(2.37);
        cubic().eval(6.41);
        cubic().value(2.37);
        cubic().derivative(2.37);
        cubic().second_derivative(2.37);
        cubic().integral(0.37, 5.71);
        line().eval(2.37);
        line().eval(-0.41);
        line().value(3.71);
        line().derivative(2.37);
        line().integral(0.37, 5.71);
        Linear::new(&X, &Y[..5], Extrapolate::Error).map(|l| l.knots().len());
        with(&[0.0; 4], |out| cubic_values_sorted(&cubic(), &[0.29, 1.37, 2.71, 5.11], out));
        with(&[0.0; 4], |out| linear_values_sorted(&line(), &[0.29, 1.37, 2.71, 5.11], out));
    }
    .to_vec()
}

fn slope_calls() -> Vec<(&'static str, String)> {
    pins! {
        with(&[0.0; 6], |d| pchip_slopes(&X, &Y, d));
        with(&[0.0; 6], |d| akima_slopes(&X, &Y, d));
        with(&[0.0; 6], |d| makima_slopes(&X, &Y, d));
        with(&[0.0; 6], |d| cubic_spline_slopes(&X, &Y, EndCondition::NotAKnot, &mut [0.0; 64], d));
        with(&[0.0; 6], |d| cubic_spline_slopes(&X, &Y, EndCondition::Natural, &mut [0.0; 64], d));
        with(&[0.0; 6], |d| cubic_spline_slopes(&X, &Y, EndCondition::Clamped { left: 0.37, right: -0.61 }, &mut [0.0; 64], d));
        with(&[0.0; 6], |d| cubic_spline_slopes(&X, &Y, EndCondition::SecondDerivative { left: 0.37, right: -0.61 }, &mut [0.0; 64], d));
        with(&[0.0; 6], |d| periodic_spline_slopes(&X, &[0.37, 1.13, 0.41, 2.71, 1.87, 0.37], &mut [0.0; 64], d));
        bilinear(&GX, &GY, &GZ2, [1.37, 2.11], Extrapolate::Error);
        bilinear(&GX, &GY, &GZ2, [3.9, -0.3], Extrapolate::EndPiece);
        with(&[0.0; 36], |s| bicubic_slopes(&GX, &GY, &GZ2, &mut [0.0; 128], s));
        with(&vec![0.0; tricubic_slopes_len(3, 4, 3)], |s| tricubic_slopes(&GX, &GY, &GW, &GZ3, &mut [0.0; 1024], s));
        tricubic_slopes_len(3, 4, 3);
    }
    .to_vec()
}

fn grid_nd_calls() -> Vec<(&'static str, String)> {
    let mut slopes2 = [0.0; 36];
    bicubic_slopes(&GX, &GY, &GZ2, &mut [0.0; 128], &mut slopes2).unwrap();
    let mut slopes3 = vec![0.0; tricubic_slopes_len(3, 4, 3)];
    tricubic_slopes(&GX, &GY, &GW, &GZ3, &mut [0.0; 1024], &mut slopes3).unwrap();
    pins! {
        bicubic(&GX, &GY, &GZ2, &slopes2, [1.37, 2.11], Extrapolate::Error);
        bicubic(&GX, &GY, &GZ2, &slopes2, [3.1, 3.9], Extrapolate::EndPiece);
        tricubic(&GX, &GY, &GW, &GZ3, &slopes3, [1.37, 2.11, 1.19], Outside::Error);
        tricubic(&GX, &GY, &GW, &GZ3, &slopes3, [3.9, 2.11, 2.5], Outside::Extend);
        linear3(&GX, &GY, &GW, &GZ3, [1.37, 2.11, 1.19], Outside::Error);
        linear3(&GX, &GY, &GW, &GZ3, [4.37, 2.11, 1.19], Outside::Edge);
        linear_nd(&[&GX, &GY, &GW], &GZ3, &[1.37, 2.11, 1.19], Outside::Error);
        linear_nd(&[&GX, &GY], &GZ2, &[3.9, 2.11], Outside::Extend);
        with(&[0.0; 2], |g| linear_nd_grad(&[&GX, &GY], &GZ2, &[1.37, 2.11], Outside::Error, g));
        nearest_nd(&[&GX, &GY], &GZ2, &[1.37, 2.11], Outside::Error);
        nearest_nd(&[&GX, &GY], &GZ2, &[9.37, 2.11], Outside::Edge);
    }
    .to_vec()
}

fn spline_calls() -> Vec<(&'static str, String)> {
    pins! {
        bspline_work_len(6, 3);
        with(&[0.0; 6], |o| bspline_basis(&KNOTS, 3, 2.37, o));
        with(&[0.0; 24], |o| bspline_basis_derivs(&KNOTS, 3, 2.37, 2, o));
        bspline_value(&KNOTS, &COEF, 3, 2.37);
        bspline_derivative(&KNOTS, &COEF, 3, 2.37, 1, Extrapolate::Error);
        bspline_derivative(&KNOTS, &COEF, 3, 6.37, 2, Extrapolate::EndPiece);
        bspline_integral(&KNOTS, &COEF, 3, 0.37, 5.71);
        with(&[0.0; 11], |t| {
            let mut c = [0.0; 7];
            bspline_insert_knot(&KNOTS, &COEF, 3, 2.37, t, &mut c).map(|()| c)
        });
        with(&[0.0; 6], |c| bspline_interpolate_knots(&KNOTS, &X, &Y, 3, c, &mut [0.0; 128]));
        with(&[0.0; 10], |t| {
            let mut c = [0.0; 6];
            bspline_interpolate(&X, &Y, 3, t, &mut c, &mut [0.0; 128]).map(|()| c)
        });
        with(&[0.0; 12], |t| {
            let mut c = [0.0; 8];
            bspline_interpolate_end(&X, &Y, 3, BsplineEnd::Natural, t, &mut c, &mut [0.0; 128]).map(|()| c)
        });
        with(&[0.0; 5], |c| bspline_least_squares(&[0.13, 0.13, 0.13, 0.13, 3.07, 5.89, 5.89, 5.89, 5.89], &X, &Y, 3, c, &mut [0.0; 128]));
    }
    .to_vec()
}

fn fd_rational_calls() -> Vec<(&'static str, String)> {
    pins! {
        with(&[0.0; 5], |o| fd_weights(1.37, &[0.13, 0.71, 1.93, 3.07, 4.31], 1, o, &mut [0.0; 64]));
        with(&[0.0; 15], |o| fd_weights_all_orders(1.37, &[0.13, 0.71, 1.93, 3.07, 4.31], 2, o));
        with(&[0.0; 9], |o| fd_stencil_uniform(1, 4, StencilKind::Central, o));
        with(&[0.0; 6], |o| derivative_sampled(&X, &Y, 1, 3, o));
        with(&[0.0; 6], |o| derivative_sampled(&X, &Y, 2, 4, o));
        derivative_at(&X, &Y, 2.37, 1, 3);
        derivative_at(&X, &Y, 2.37, 2, 4);
        noise_gain(&[0.17, -0.43, 0.71, 0.29]);
        with(&[0.0; 6], |w| floater_hormann_weights(&X, 2, w));
        floater_hormann(&X, &Y, 2, &mut [0.0; 6], 2.37, Extrapolate::Error);
        barycentric_rational_eval(&X, &Y, &[1.0, -1.0, 1.0, -1.0, 1.0, -1.0], 2.37, Extrapolate::Error);
        barycentric_rational_derivative(&X, &Y, &[1.0, -1.0, 1.0, -1.0, 1.0, -1.0], 2.37, Extrapolate::Error);
        aaa_work_len(6, 4);
        {
            let mut out = [0.0; 64];
            let n = aaa_fit(&X, &Y, 1.0e-9, 4, &mut out, &mut [0.0; 512]);
            (n, out.to_vec())
        };
        {
            let mut out = [0.0; 64];
            aaa_fit(&X, &Y, 1.0e-9, 4, &mut out, &mut [0.0; 512]).and_then(|m| aaa_eval(&out[..3 * m], 2.37))
        };
    }
    .to_vec()
}

fn scattered_calls() -> Vec<(&'static str, String)> {
    pins! {
        rbf_tail_len(Kernel::Cubic, 2);
        rbf_coef_len(Kernel::Cubic, 2, 5);
        rbf_work_len(Kernel::Cubic, 2, 5);
        {
            let mut coef = [0.0; 8];
            let r = rbf_fit(Kernel::Cubic, 2, &PTS, &PY, 1.0, 0.0, &mut [0.0; 256], &mut coef);
            (r, coef)
        };
        {
            let mut coef = [0.0; 5];
            rbf_fit(Kernel::Gaussian, 2, &PTS, &PY, 0.83, 1.0e-6, &mut [0.0; 256], &mut coef)
                .and_then(|_| rbf_value(Kernel::Gaussian, 2, &PTS, &coef, 0.83, &[1.13, 1.47]))
        };
        idw_value(2, &PTS, &PY, 2, &[1.13, 1.47]);
        smoothing_spline_work_len(6);
        {
            let (mut f, mut s) = ([0.0; 6], [0.0; 6]);
            let r = smoothing_spline_lambda(&X, &Y, None, 0.37, &mut f, &mut s, &mut [0.0; 128]);
            (r, f, s)
        };
        {
            let (mut f, mut s) = ([0.0; 6], [0.0; 6]);
            let r = smoothing_spline_sse(&X, &Y, Some(&W), 0.9, &mut f, &mut s, &mut [0.0; 128]);
            (r, f, s)
        };
        {
            let (mut f, mut s) = ([0.0; 6], [0.0; 6]);
            let r = smoothing_spline_gcv(&X, &Y, None, &mut f, &mut s, &mut [0.0; 128]);
            (r.map(|r| (r.lambda(), r.edf(), r.sse())), f, s)
        };
    }
    .to_vec()
}

fn uncertain_calls() -> Vec<(&'static str, String)> {
    let nak = EndCondition::NotAKnot;
    let mut cov = [0.0; 36];
    for i in 0..6 {
        for j in 0..6 {
            cov[i * 6 + j] = if i == j {
                U[i] * U[i]
            } else {
                0.0013 * U[i] * U[j] / 0.01
            };
        }
    }
    pins! {
        with(&[0.0; 6], |o| influence_weights_linear(&X, 2.37, o));
        with(&[0.0; 6], |o| influence_weights_cubic(&X, nak, 2.37, o, &mut [0.0; 128]));
        linear_u(&X, &Y, &U, 2.37);
        linear_u_cov(&X, &Y, &cov, 2.37);
        linear_u_xq(&X, &Y, &U, 2.37, 0.043);
        covariance_between_linear(&X, &U, 2.37, 3.11);
        cubic_u(&X, &Y, &U, nak, 2.37, &mut [0.0; 256]);
        cubic_u_cov(&X, &Y, &cov, nak, 2.37, &mut [0.0; 256]);
        cubic_u_xq(&X, &Y, &U, nak, 2.37, 0.043, &mut [0.0; 256]);
        covariance_between_cubic(&X, &U, nak, 2.37, 3.11, &mut [0.0; 256]);
        pchip_u(&X, &Y, &U, 2.37, &mut [0.0; 256]);
        pchip_u_xq(&X, &Y, &U, 2.37, 0.043, &mut [0.0; 256]);
        akima_u(&X, &Y, &U, 2.37, &mut [0.0; 256]);
        akima_u_xq(&X, &Y, &U, 2.37, 0.043, &mut [0.0; 256]);
    }
    .to_vec()
}

fn calls() -> String {
    let mut out = String::new();
    let all = [
        grid_calls(),
        slope_calls(),
        grid_nd_calls(),
        spline_calls(),
        fd_rational_calls(),
        scattered_calls(),
        uncertain_calls(),
    ];
    for (call, result) in all.concat() {
        let call: Vec<&str> = call.split_whitespace().collect();
        out += &(call.join(" ") + "\t" + &result + "\n");
    }
    out
}

#[test]
fn the_plain_calls_and_their_bits_are_unchanged() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/data/plain_api.tsv");
    if std::env::var_os("WRITE_PINS").is_some() {
        std::fs::write(path, calls()).unwrap();
    }
    let changed = changes(&std::fs::read_to_string(path).unwrap(), &calls());
    assert!(changed.is_empty(), "{}", changed.join("\n"));
}

#[test]
fn a_changed_or_absent_call_is_named() {
    assert_eq!(
        changes("f(1.0)\t2.0\n", "f(1.0)\t2.0\ng(1.0)\t3.0\n"),
        [""; 0]
    );
    for new in ["f(1.0)\t2.0000000000000004\n", ""] {
        assert!(changes("f(1.0)\t2.0\n", new)[0].starts_with("f(1.0): was 2.0"));
    }
}

#[test]
fn the_version_of_libm_is_exact() {
    let cargo = include_str!("../Cargo.toml");
    assert!(
        cargo.contains("\"=0.2.16\""),
        "libm needs `=0.2.16` in Cargo.toml"
    );
}
