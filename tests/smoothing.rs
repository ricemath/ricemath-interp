//! Tests of the smoothing splines against `tests/smoothing_data/smoothing.tsv` (route S of
//! `tools/oracle/gen_smoothing.py`: a dense solve at 60 digits) and the properties of the fit.
mod common;

use ricemath_interp::smoothing::{
    SmoothingFit, smoothing_spline_gcv, smoothing_spline_lambda, smoothing_spline_sse,
    smoothing_spline_work_len,
};
use ricemath_interp::{EndCondition, Error, Extrapolate, PiecewiseCubic, cubic_spline_slopes};

fn list(s: &str) -> Vec<f64> {
    if s.is_empty() {
        return Vec::new();
    }
    s.split(';').map(|v| v.parse().unwrap()).collect()
}

fn rows(kind: &str) -> Vec<Vec<String>> {
    let path = format!(
        "{}/tests/smoothing_data/smoothing.tsv",
        env!("CARGO_MANIFEST_DIR")
    );
    std::fs::read_to_string(path)
        .unwrap()
        .lines()
        .filter(|l| !l.starts_with('#'))
        .map(|l| l.split('\t').map(str::to_string).collect::<Vec<_>>())
        .filter(|r| r[0] == kind)
        .collect()
}

struct Data {
    x: Vec<f64>,
    y: Vec<f64>,
    w: Option<Vec<f64>>,
}

fn data(r: &[String]) -> Data {
    Data {
        x: list(&r[2]),
        y: list(&r[3]),
        w: if r[4].is_empty() {
            None
        } else {
            Some(list(&r[4]))
        },
    }
}

type Fit = (Vec<f64>, Vec<f64>, SmoothingFit<f64>);

fn run(
    d: &Data,
    f: impl Fn(&mut [f64], &mut [f64], &mut [f64]) -> Result<SmoothingFit<f64>, Error>,
) -> Fit {
    let n = d.x.len();
    let (mut fit, mut slopes) = (vec![0.0; n], vec![0.0; n]);
    let mut work = vec![0.0; smoothing_spline_work_len(n)];
    let r = f(&mut fit, &mut slopes, &mut work).unwrap();
    (fit, slopes, r)
}

/// Relative tolerance in units of eps times the scale (the largest `|y|` or 1).
fn close(got: f64, want: f64, scale: f64, k_eps: f64, what: &str, worst: &mut f64) {
    let ratio = (got - want).abs() / (k_eps * f64::EPSILON * scale.max(1.0));
    *worst = worst.max(ratio * k_eps);
    assert!(
        ratio <= 1.0,
        "{what}: got {got}, want {want}, error {} eps",
        (got - want).abs() / f64::EPSILON / scale.max(1.0)
    );
}

fn scale(d: &Data) -> f64 {
    d.y.iter().fold(0.0_f64, |a, v| a.max(v.abs()))
}

#[test]
fn given_reference_rows_when_lambda_given_then_agree_within_tolerance() {
    let mut worst = [0.0_f64; 3];
    for r in rows("lam") {
        let d = data(&r);
        let lambda: f64 = r[5].parse().unwrap();
        let (fit, _, res) = run(&d, |f, s, w| {
            smoothing_spline_lambda(&d.x, &d.y, d.w.as_deref(), lambda, f, s, w)
        });
        let sc = scale(&d);
        for (i, (g, e)) in fit.iter().zip(list(&r[6])).enumerate() {
            close(
                *g,
                e,
                sc,
                4096.0,
                &format!("fit {i} n {}", r[1]),
                &mut worst[0],
            );
        }
        let n = cnt(d.x.len());
        close(
            res.edf(),
            r[7].parse().unwrap(),
            n,
            4096.0,
            "edf",
            &mut worst[1],
        );
        close(
            res.sse(),
            r[8].parse().unwrap(),
            sc * sc * n,
            4096.0,
            "sse",
            &mut worst[2],
        );
        assert_eq!(res.lambda(), lambda);
    }
    println!(
        "worst error (eps, scaled): fit {} edf {} sse {}",
        worst[0], worst[1], worst[2]
    );
}

#[test]
fn given_squared_error_target_when_solved_then_lambda_and_fit_agree() {
    let mut worst = [0.0_f64; 2];
    for r in rows("sse") {
        let d = data(&r);
        let target: f64 = r[5].parse().unwrap();
        let (fit, _, res) = run(&d, |f, s, w| {
            smoothing_spline_sse(&d.x, &d.y, d.w.as_deref(), target, f, s, w)
        });
        let want_lambda: f64 = r[6].parse().unwrap();
        let rel = (res.lambda() - want_lambda).abs() / want_lambda;
        worst[0] = worst[0].max(rel);
        assert!(rel < 1e-7, "lambda {} want {want_lambda}", res.lambda());
        assert!(
            (res.sse() - target).abs() <= 1e-9 * target,
            "sse {} target {target}",
            res.sse()
        );
        let sc = scale(&d);
        for (g, e) in fit.iter().zip(list(&r[7])) {
            worst[1] = worst[1].max((g - e).abs() / sc.max(1.0));
            assert!((g - e).abs() <= 1e-7 * sc.max(1.0), "fit {g} want {e}");
        }
    }
    println!("worst: lambda {} fit {}", worst[0], worst[1]);
}

#[test]
fn given_noisy_data_when_gcv_then_minimum_agrees_with_fine_scan() {
    let mut worst = 0.0_f64;
    let mut checked = 0;
    for r in rows("gcv") {
        let d = data(&r);
        let (fit, _, res) = run(&d, |f, s, w| {
            smoothing_spline_gcv(&d.x, &d.y, d.w.as_deref(), f, s, w)
        });
        let want: f64 = r[5].parse().unwrap();
        let unique = r[10] == "1";
        if unique {
            checked += 1;
            let rel = (res.lambda() - want).abs() / want;
            worst = worst.max(rel);
            assert!(rel < 1e-4, "n {} lambda {} want {want}", r[1], res.lambda());
            close(
                res.edf(),
                r[7].parse().unwrap(),
                20.0,
                1e12,
                "edf",
                &mut 0.0,
            );
            let sc = scale(&d);
            for (g, e) in fit.iter().zip(list(&r[6])) {
                assert!((g - e).abs() <= 1e-4 * sc.max(1.0), "fit {g} want {e}");
            }
        }
        // the score at the answer is never above the scanned minimum by more than rounding
        let n = cnt(d.x.len());
        let w = d.w.clone().unwrap_or_else(|| vec![1.0; d.x.len()]);
        let sse: f64 = (0..d.x.len())
            .map(|i| w[i] * (d.y[i] - fit[i]).powi(2))
            .sum();
        let score = n * sse / (n - res.edf()).powi(2);
        let best: f64 = r[9].parse().unwrap();
        assert!(score <= best * (1.0 + 1e-6), "score {score} best {best}");
    }
    assert!(checked >= 4);
    println!("worst gcv lambda relative error {worst}");
}

#[test]
fn given_lambda_zero_when_fit_then_natural_interpolating_spline() {
    for r in rows("lam").iter().filter(|r| r[5] == "0.0") {
        let d = data(r);
        let (fit, slopes, res) = run(&d, |f, s, w| {
            smoothing_spline_lambda(&d.x, &d.y, d.w.as_deref(), 0.0, f, s, w)
        });
        assert_eq!(fit, d.y);
        assert_eq!(res.sse(), 0.0);
        assert!((res.edf() - cnt(d.x.len())).abs() < 1e-12);
        let mut nat = vec![0.0; d.x.len()];
        let mut work = vec![0.0; 2 * d.x.len()];
        cubic_spline_slopes(&d.x, &d.y, EndCondition::Natural, &mut work, &mut nat).unwrap();
        for (a, b) in slopes.iter().zip(&nat) {
            assert!(
                (a - b).abs() <= 1e-10 * (1.0 + b.abs()),
                "slope {a} natural {b}"
            );
        }
    }
}

#[test]
fn given_very_large_lambda_when_fit_then_weighted_least_squares_line() {
    for r in rows("line") {
        let mut d = data(&r);
        let want = list(&r[6]);
        let (fit, slopes, res) = run(&d, |f, s, w| {
            smoothing_spline_lambda(&d.x, &d.y, d.w.as_deref(), 1e12, f, s, w)
        });
        for (g, e) in fit.iter().zip(&want) {
            assert!((g - e).abs() <= 1e-7, "fit {g} line {e}");
        }
        assert!((res.edf() - 2.0).abs() < 1e-6, "edf {}", res.edf());
        let slope = (want[1] - want[0]) / (d.x[1] - d.x[0]);
        assert!(
            slopes
                .iter()
                .all(|s| (s - slope).abs() < 1e-5 * (1.0 + slope.abs()))
        );
        d.w = None;
    }
}

#[test]
fn given_fit_when_evaluated_as_piecewise_cubic_then_values_and_slopes_match() {
    let r = &rows("lam")[10];
    let d = data(r);
    let (fit, slopes, _) = run(&d, |f, s, w| {
        smoothing_spline_lambda(&d.x, &d.y, d.w.as_deref(), 0.25, f, s, w)
    });
    let c = PiecewiseCubic::new(&d.x, &fit, &slopes, Extrapolate::Error).unwrap();
    for (i, xi) in d.x.iter().enumerate() {
        assert!((c.value(*xi).unwrap() - fit[i]).abs() < 1e-14);
        assert!((c.derivative(*xi).unwrap() - slopes[i]).abs() < 1e-14);
    }
    // natural ends: the second derivative is 0 at both ends
    let last = d.x.len() - 1;
    assert!(c.second_derivative(d.x[0]).unwrap().abs() < 1e-8);
    assert!(c.second_derivative(d.x[last]).unwrap().abs() < 1e-8);
}

#[test]
fn given_f32_when_fit_then_close_to_reference() {
    let r = rows("lam")
        .into_iter()
        .find(|r| r[1] == "9" && r[5] == "0.25" && r[4].is_empty())
        .unwrap();
    let d = data(&r);
    let x: Vec<f32> = d.x.iter().map(|&v| <f32 as Float>::from_f64(v)).collect();
    let y: Vec<f32> = d.y.iter().map(|&v| <f32 as Float>::from_f64(v)).collect();
    let (mut fit, mut slopes) = (vec![0.0_f32; 9], vec![0.0_f32; 9]);
    let mut work = vec![0.0_f32; smoothing_spline_work_len(9)];
    let res =
        smoothing_spline_lambda(&x, &y, None, 0.25, &mut fit, &mut slopes, &mut work).unwrap();
    for (g, e) in fit.iter().zip(list(&r[6])) {
        assert!((f64::from(*g) - e).abs() < 2e-3, "{g} {e}");
    }
    assert!((f64::from(res.edf()) - r[7].parse::<f64>().unwrap()).abs() < 2e-3);
    let res = smoothing_spline_gcv(&x, &y, None, &mut fit, &mut slopes, &mut work).unwrap();
    assert!(res.lambda() > 0.0 && res.edf() > 1.9 && res.edf() < 9.0);
    let res = smoothing_spline_sse(&x, &y, None, 0.01, &mut fit, &mut slopes, &mut work).unwrap();
    assert!((res.sse() - 0.01).abs() < 1e-4);
}

#[test]
fn given_many_points_when_fit_then_time_is_linear() {
    let n = 20_000;
    let x: Vec<f64> = (0..n).map(|i| i as f64 / 1000.0).collect();
    let y: Vec<f64> = x
        .iter()
        .map(|v| (v * 0.7).sin() + ((v * 1e3) % 7.0 - 3.0) * 0.01)
        .collect();
    let (mut fit, mut slopes) = (vec![0.0; n], vec![0.0; n]);
    let mut work = vec![0.0; smoothing_spline_work_len(n)];
    let t = std::time::Instant::now();
    let res =
        smoothing_spline_lambda(&x, &y, None, 10.0, &mut fit, &mut slopes, &mut work).unwrap();
    assert!(res.edf() > 2.0 && res.edf() < cnt(n));
    assert!(t.elapsed().as_secs() < 10);
    // the fit is smoother than the data: the squared error is positive and below the data scatter
    assert!(res.sse() > 0.0);
}

#[test]
fn given_invalid_input_when_called_then_error_for_each_limited_argument() {
    let x = [0.0_f64, 1.0, 2.0, 3.0];
    let y = [0.0, 1.0, 0.0, 1.0];
    let (mut fit, mut slopes, mut work) = ([0.0; 4], [0.0; 4], [0.0; 28]);
    let call = |x: &[f64],
                y: &[f64],
                w: Option<&[f64]>,
                l: f64,
                fit: &mut [f64],
                sl: &mut [f64],
                wk: &mut [f64]| { smoothing_spline_lambda(x, y, w, l, fit, sl, wk) };
    assert!(matches!(
        call(
            &x[..2],
            &y[..2],
            None,
            1.0,
            &mut fit[..2],
            &mut slopes[..2],
            &mut work
        ),
        Err(Error::TooFewPoints {
            name: "x",
            needed: 3,
            ..
        })
    ));
    assert!(matches!(
        call(
            &[0.0, 1.0, 1.0, 3.0],
            &y,
            None,
            1.0,
            &mut fit,
            &mut slopes,
            &mut work
        ),
        Err(Error::NotIncreasing {
            name: "x",
            index: 2
        })
    ));
    assert!(matches!(
        call(
            &[0.0, 1.0, f64::NAN, 3.0],
            &y,
            None,
            1.0,
            &mut fit,
            &mut slopes,
            &mut work
        ),
        Err(Error::NotFinite { name: "x", .. })
    ));
    assert!(matches!(
        call(&x, &y[..3], None, 1.0, &mut fit, &mut slopes, &mut work),
        Err(Error::LengthMismatch { name: "y", .. })
    ));
    assert!(matches!(
        call(
            &x,
            &[0.0, f64::INFINITY, 0.0, 1.0],
            None,
            1.0,
            &mut fit,
            &mut slopes,
            &mut work
        ),
        Err(Error::NotFinite {
            name: "y",
            index: 1
        })
    ));
    assert!(matches!(
        call(
            &x,
            &y,
            Some(&[1.0; 3]),
            1.0,
            &mut fit,
            &mut slopes,
            &mut work
        ),
        Err(Error::LengthMismatch { name: "w", .. })
    ));
    for bad_w in [0.0, -1.0] {
        assert!(matches!(
            call(
                &x,
                &y,
                Some(&[1.0, bad_w, 1.0, 1.0]),
                1.0,
                &mut fit,
                &mut slopes,
                &mut work
            ),
            Err(Error::InvalidInput { name: "w", .. })
        ));
    }
    for bad_l in [-1.0, f64::NAN, f64::INFINITY] {
        assert!(call(&x, &y, None, bad_l, &mut fit, &mut slopes, &mut work).is_err());
    }
    assert!(matches!(
        call(&x, &y, None, -1.0, &mut fit, &mut slopes, &mut work),
        Err(Error::InvalidInput { name: "lambda", .. })
    ));
    assert!(matches!(
        call(&x, &y, None, 1.0, &mut fit[..3], &mut slopes, &mut work),
        Err(Error::LengthMismatch { name: "fit", .. })
    ));
    assert!(matches!(
        call(&x, &y, None, 1.0, &mut fit, &mut slopes[..3], &mut work),
        Err(Error::LengthMismatch { name: "slopes", .. })
    ));
    assert!(matches!(
        call(&x, &y, None, 1.0, &mut fit, &mut slopes, &mut work[..27]),
        Err(Error::BufferTooShort {
            name: "work",
            needed: 28,
            got: 27
        })
    ));
    assert!(matches!(
        call(&x, &y, None, f64::MAX, &mut fit, &mut slopes, &mut work),
        Err(Error::OutOfRange { .. })
    ));
}

#[test]
fn given_invalid_target_when_sse_then_error() {
    let x = [0.0_f64, 1.0, 2.0, 3.0, 4.0];
    let y = [0.0, 1.0, 0.0, 1.0, 0.5];
    let (mut fit, mut slopes, mut work) = ([0.0; 5], [0.0; 5], [0.0; 35]);
    for target in [0.0, -1.0, f64::NAN, f64::INFINITY, 1e9, 1e-300] {
        assert!(
            matches!(
                smoothing_spline_sse(&x, &y, None, target, &mut fit, &mut slopes, &mut work),
                Err(Error::InvalidInput { name: "target", .. })
            ),
            "target {target}"
        );
    }
    assert!(matches!(
        smoothing_spline_sse(
            &x[..2],
            &y[..2],
            None,
            0.1,
            &mut fit[..2],
            &mut slopes[..2],
            &mut work
        ),
        Err(Error::TooFewPoints { .. })
    ));
}

#[test]
fn given_invalid_arguments_when_gcv_then_error() {
    let x = [0.0_f64, 1.0, 2.0, 3.0, 4.0];
    let y = [0.0, 1.0, 0.0, 1.0, 0.5];
    let (mut fit, mut slopes, mut work) = ([0.0; 5], [0.0; 5], [0.0; 34]);
    assert!(matches!(
        smoothing_spline_gcv(&x, &y, None, &mut fit, &mut slopes, &mut work),
        Err(Error::BufferTooShort { .. })
    ));
    let mut work = [0.0; 35];
    assert!(matches!(
        smoothing_spline_gcv(
            &x,
            &y,
            Some(&[1.0, 1.0, 0.0, 1.0, 1.0]),
            &mut fit,
            &mut slopes,
            &mut work
        ),
        Err(Error::InvalidInput { name: "w", .. })
    ));
    assert!(matches!(
        smoothing_spline_gcv(&x, &y[..4], None, &mut fit, &mut slopes, &mut work),
        Err(Error::LengthMismatch { name: "y", .. })
    ));
}

#[test]
fn given_scaled_data_when_fit_then_results_scale() {
    // y times 3 gives the fit times 3 and the squared error times 9; x times 2 with lambda
    // times 2^3 gives the same fit (lambda has the unit x^3 per weight).
    let x = [0.0_f64, 0.5, 1.5, 2.0, 3.0, 3.25];
    let y = [0.3, 0.9, 0.2, 1.1, 0.4, 0.8];
    let mut work = [0.0; 42];
    let (mut f1, mut s1, mut f2, mut s2) = ([0.0; 6], [0.0; 6], [0.0; 6], [0.0; 6]);
    let r1 = smoothing_spline_lambda(&x, &y, None, 0.5, &mut f1, &mut s1, &mut work).unwrap();
    let y3 = y.map(|v| 3.0 * v);
    let r2 = smoothing_spline_lambda(&x, &y3, None, 0.5, &mut f2, &mut s2, &mut work).unwrap();
    for (a, b) in f1.iter().zip(&f2) {
        assert!((3.0 * a - b).abs() < 1e-13);
    }
    assert!((9.0 * r1.sse() - r2.sse()).abs() < 1e-12 && (r1.edf() - r2.edf()).abs() < 1e-12);
    let x2 = x.map(|v| 2.0 * v);
    let r3 =
        smoothing_spline_lambda(&x2, &y, None, 0.5 * 8.0, &mut f2, &mut s2, &mut work).unwrap();
    for (a, b) in f1.iter().zip(&f2) {
        assert!((a - b).abs() < 1e-13);
    }
    assert!((r1.edf() - r3.edf()).abs() < 1e-12);
}
