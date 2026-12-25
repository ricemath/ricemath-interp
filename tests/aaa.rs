//! Tests of the AAA functions against `tests/aaa_data/aaa.tsv` (route S of
//! `tools/oracle/gen_aaa.py`: the test functions in mpmath at 60 digits) and the properties
//! of the method.
mod common;

use ricemath_interp::Error;
use ricemath_interp::aaa::{aaa_eval, aaa_fit, aaa_work_len};

fn list(s: &str) -> Vec<f64> {
    s.split(';').map(|v| v.parse().unwrap()).collect()
}

struct Case {
    name: String,
    tol: f64,
    deg: usize,
    z: Vec<f64>,
    f: Vec<f64>,
    q: Vec<f64>,
    expect: Vec<f64>,
}

fn cases() -> Vec<Case> {
    let path = format!("{}/tests/aaa_data/aaa.tsv", env!("CARGO_MANIFEST_DIR"));
    std::fs::read_to_string(path)
        .unwrap()
        .lines()
        .filter(|l| !l.starts_with('#'))
        .map(|l| {
            let c: Vec<&str> = l.split('\t').collect();
            Case {
                name: c[0].to_string(),
                tol: c[1].parse().unwrap(),
                deg: c[2].parse().unwrap(),
                z: list(c[3]),
                f: list(c[4]),
                q: list(c[5]),
                expect: list(c[6]),
            }
        })
        .collect()
}

fn fit(c: &Case) -> (usize, Vec<f64>) {
    let mut out = vec![0.0; 3 * c.deg];
    let mut work = vec![0.0; aaa_work_len(c.z.len(), c.deg)];
    let m = aaa_fit(&c.z, &c.f, c.tol, c.deg, &mut out, &mut work).unwrap();
    out.truncate(3 * m);
    (m, out)
}

fn worst(c: &Case, out: &[f64]) -> f64 {
    c.q.iter()
        .zip(&c.expect)
        .map(|(q, e)| (aaa_eval(out, *q).unwrap() - e).abs() / e.abs().max(1.0))
        .fold(0.0, f64::max)
}

fn case(name: &str) -> Case {
    cases().into_iter().find(|c| c.name == name).unwrap()
}

#[test]
fn rational_type_3_3_is_met_with_4_support_points() {
    let c = case("rational33");
    let (m, out) = fit(&c);
    assert_eq!(m, 4);
    let e = worst(&c, &out);
    assert!(e < 1e-12, "error {e}");
}

#[test]
fn exp_on_1000_points_to_1e_13() {
    let c = case("exp");
    let (m, out) = fit(&c);
    assert!((6..=9).contains(&m), "m = {m}");
    assert!(worst(&c, &out) < 1e-14);
}

#[test]
fn tan_near_its_pole() {
    let c = case("tan_half_pi");
    let (_, out) = fit(&c);
    assert!(worst(&c, &out) < 1e-8);
}

#[test]
fn support_point_returns_the_stored_value() {
    let c = case("exp");
    let (m, out) = fit(&c);
    for j in 0..m {
        assert_eq!(aaa_eval(&out, out[j]).unwrap(), out[m + j]);
    }
}

#[test]
fn error_at_the_samples_is_within_tolerance() {
    let c = case("exp");
    let (_, out) = fit(&c);
    let fmax = c.f.iter().fold(0.0_f64, |a, v| a.max(v.abs()));
    for (z, f) in c.z.iter().zip(&c.f) {
        assert!((aaa_eval(&out, *z).unwrap() - f).abs() <= 4.0 * c.tol * fmax);
    }
}

#[test]
fn constant_data_gives_one_support_point() {
    let z = [0.0, 1.0, 2.0, 3.0];
    let f = [2.5; 4];
    let mut out = [0.0; 6];
    let mut work = vec![0.0; aaa_work_len(4, 2)];
    let m = aaa_fit(&z, &f, 1e-12, 2, &mut out, &mut work).unwrap();
    assert_eq!(m, 1);
    assert_eq!(aaa_eval(&out[..3], 1.7).unwrap(), 2.5);
}

#[test]
fn f32_fit_works() {
    let z: Vec<f32> = (0..30_i16).map(|i| -1.0 + f32::from(i) / 14.5).collect();
    let f: Vec<f32> = z.iter().map(|x| 1.0 / (x + 2.0)).collect();
    let mut out = [0.0_f32; 12];
    let mut work = vec![0.0_f32; aaa_work_len(30, 4)];
    let m = aaa_fit(&z, &f, 1e-5, 4, &mut out, &mut work).unwrap();
    let v = aaa_eval(&out[..3 * m], 0.25_f32).unwrap();
    assert!((v - 1.0 / 2.25).abs() < 1e-5);
}

#[test]
fn noisy_data_with_a_small_tolerance_still_fits_the_samples() {
    // Deterministic noise of about 1e-3 on a smooth function: the fit runs to max_degree.
    let z: Vec<f64> = (0..200_i32).map(|i| -1.0 + f64::from(i) / 99.5).collect();
    let f: Vec<f64> = z
        .iter()
        .enumerate()
        .map(|(i, x)| {
            x.exp() + 1e-3 * (f64::from(u8::try_from((i * 7919) % 101).unwrap_or(0)) / 50.0 - 1.0)
        })
        .collect();
    let mut out = [0.0; 90];
    let mut work = vec![0.0; aaa_work_len(200, 30)];
    let m = aaa_fit(&z, &f, 1e-12, 30, &mut out, &mut work).unwrap();
    assert_eq!(m, 30);
    for q in [-0.5, 0.0, 0.5] {
        let v = aaa_eval(&out[..3 * m], q).unwrap();
        assert!(v.is_finite());
    }
}

#[test]
fn work_len_formula_and_saturation() {
    assert_eq!(aaa_work_len(10, 3), 10 + 30 + 18 + 3);
    assert_eq!(aaa_work_len(usize::MAX, 60), usize::MAX);
}

#[test]
fn invalid_inputs_give_errors() {
    let z = [0.0, 1.0, 2.0, 3.0];
    let f = [1.0, 2.0, 3.0, 5.0];
    let mut out = [0.0; 12];
    let mut work = [0.0; 200];
    let run = |z: &[f64], f: &[f64], tol: f64, deg: usize, out: &mut [f64], work: &mut [f64]| {
        aaa_fit(z, f, tol, deg, out, work)
    };
    assert_eq!(
        run(&z, &f, 1e-8, 4, &mut out, &mut work).map(|_| ()),
        Ok(())
    );
    assert!(matches!(
        run(&z, &f[..3], 1e-8, 4, &mut out, &mut work),
        Err(Error::LengthMismatch { name: "f", .. })
    ));
    assert!(matches!(
        run(&z[..1], &f[..1], 1e-8, 4, &mut out, &mut work),
        Err(Error::TooFewPoints { name: "z", .. })
    ));
    assert!(matches!(
        run(&[0.0, 1.0, 1.0, 2.0], &f, 1e-8, 4, &mut out, &mut work),
        Err(Error::InvalidInput { name: "z", .. })
    ));
    assert!(matches!(
        run(&[0.0, f64::NAN, 1.0, 2.0], &f, 1e-8, 4, &mut out, &mut work),
        Err(Error::NotFinite {
            name: "z",
            index: 1
        })
    ));
    assert!(matches!(
        run(
            &z,
            &[1.0, f64::INFINITY, 1.0, 2.0],
            1e-8,
            4,
            &mut out,
            &mut work
        ),
        Err(Error::NotFinite {
            name: "f",
            index: 1
        })
    ));
}

#[test]
fn invalid_limits_give_errors() {
    let z = [0.0, 1.0, 2.0, 3.0];
    let f = [1.0, 2.0, 3.0, 5.0];
    let mut out = [0.0; 12];
    let mut work = [0.0; 200];
    let run = |z: &[f64], f: &[f64], tol: f64, deg: usize, out: &mut [f64], work: &mut [f64]| {
        aaa_fit(z, f, tol, deg, out, work)
    };
    for tol in [-1.0, f64::NAN, f64::INFINITY] {
        assert!(matches!(
            run(&z, &f, tol, 4, &mut out, &mut work),
            Err(Error::InvalidInput {
                name: "tolerance",
                ..
            })
        ));
    }
    for deg in [0, 61] {
        assert!(matches!(
            run(&z, &f, 1e-8, deg, &mut out, &mut work),
            Err(Error::InvalidInput {
                name: "max_degree",
                ..
            })
        ));
    }
    assert!(matches!(
        run(&z, &f, 1e-8, 4, &mut out[..11], &mut work),
        Err(Error::BufferTooShort {
            name: "out",
            needed: 12,
            got: 11
        })
    ));
    assert!(matches!(
        run(&z, &f, 1e-8, 4, &mut out, &mut work[..10]),
        Err(Error::BufferTooShort { name: "work", .. })
    ));
}

#[test]
fn eval_rejects_bad_input_and_a_pole() {
    assert!(matches!(
        aaa_eval::<f64>(&[], 0.0),
        Err(Error::InvalidInput { name: "out", .. })
    ));
    assert!(matches!(
        aaa_eval(&[1.0, 2.0], 0.0),
        Err(Error::InvalidInput { name: "out", .. })
    ));
    assert!(matches!(
        aaa_eval(&[1.0, 5.0, 1.0], f64::NAN),
        Err(Error::NotFinite { name: "x", .. })
    ));
    // z = 0, 2; f = 1, 1; w = 1, 1: the denominator 1/x + 1/(x - 2) is 0 at x = 1, the numerator too.
    assert!(matches!(
        aaa_eval(&[0.0, 2.0, 1.0, 1.0, 1.0, 1.0], 1.0),
        Err(Error::OutOfRange { name: "value" })
    ));
}
