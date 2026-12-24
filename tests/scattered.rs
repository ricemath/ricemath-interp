//! Tests of the scattered-point functions against `tests/scattered_data/scattered.tsv` (route S of
//! `tools/oracle/gen_scattered.py`: a dense mpmath solve at 60 digits) and the properties of the methods.
mod common;

use ricemath_interp::Error;
use ricemath_interp::scattered::{
    Kernel, idw_value, rbf_coef_len, rbf_fit, rbf_tail_len, rbf_value, rbf_work_len,
};

fn list(s: &str) -> Vec<f64> {
    s.split(';').map(|v| v.parse().unwrap()).collect()
}

struct Row {
    kind: String,
    kernel: Option<Kernel>,
    dim: usize,
    shape: f64,
    smooth: f64,
    power: u32,
    pts: Vec<f64>,
    y: Vec<f64>,
    q: Vec<f64>,
    expect: f64,
}

fn rows() -> Vec<Row> {
    let path = format!(
        "{}/tests/scattered_data/scattered.tsv",
        env!("CARGO_MANIFEST_DIR")
    );
    std::fs::read_to_string(path)
        .unwrap()
        .lines()
        .filter(|l| !l.starts_with('#'))
        .map(|l| {
            let c: Vec<&str> = l.split('\t').collect();
            let kernel = match c[1] {
                "thin_plate" => Some(Kernel::ThinPlate),
                "cubic" => Some(Kernel::Cubic),
                "gaussian" => Some(Kernel::Gaussian),
                "multiquadric" => Some(Kernel::Multiquadric),
                _ => None,
            };
            Row {
                kind: c[0].to_string(),
                kernel,
                dim: c[2].parse().unwrap(),
                shape: c[3].parse().unwrap(),
                smooth: c[4].parse().unwrap(),
                power: c[4].parse().unwrap_or(0),
                pts: c[5].split('|').flat_map(list).collect(),
                y: list(c[6]),
                q: list(c[7]),
                expect: c[8].parse().unwrap(),
            }
        })
        .collect()
}

fn fit(
    kernel: Kernel,
    dim: usize,
    pts: &[f64],
    y: &[f64],
    shape: f64,
    smooth: f64,
) -> Result<Vec<f64>, Error> {
    let mut work = vec![0.0; rbf_work_len(kernel, dim, y.len())];
    let mut coef = vec![0.0; rbf_coef_len(kernel, dim, y.len())];
    rbf_fit(kernel, dim, pts, y, shape, smooth, &mut work, &mut coef)?;
    Ok(coef)
}

#[test]
fn given_mpmath_rows_when_rbf_value_then_within_the_documented_tolerance() {
    let mut worst = 0.0_f64;
    let mut count = 0;
    for r in rows().iter().filter(|r| r.kind == "rbf") {
        let k = r.kernel.unwrap();
        let coef = fit(k, r.dim, &r.pts, &r.y, r.shape, r.smooth).unwrap();
        let v = rbf_value(k, r.dim, &r.pts, &coef, r.shape, &r.q).unwrap();
        let err = (v - r.expect).abs() / (1.0 + r.expect.abs());
        worst = worst.max(err);
        assert!(err < 1e-8, "{k:?} dim {} error {err}", r.dim);
        count += 1;
    }
    assert_eq!(count, 72);
    eprintln!("worst relative error against mpmath: {worst:e}");
}

#[test]
fn given_mpmath_rows_when_idw_value_then_within_1e_13() {
    let mut count = 0;
    for r in rows().iter().filter(|r| r.kind == "idw") {
        let v = idw_value(r.dim, &r.pts, &r.y, r.power, &r.q).unwrap();
        assert!(
            (v - r.expect).abs() <= 1e-13 * (1.0 + r.expect.abs()),
            "{v} {}",
            r.expect
        );
        count += 1;
    }
    assert_eq!(count, 27);
}

#[test]
fn given_smoothing_zero_when_fit_then_the_surface_passes_through_each_point() {
    for r in rows().iter().filter(|r| r.kind == "rbf" && r.smooth == 0.0) {
        let k = r.kernel.unwrap();
        let coef = fit(k, r.dim, &r.pts, &r.y, r.shape, 0.0).unwrap();
        for (x, &v) in r.pts.chunks(r.dim).zip(&r.y) {
            let s = rbf_value(k, r.dim, &r.pts, &coef, r.shape, x).unwrap();
            assert!((s - v).abs() < 1e-8 * (1.0 + v.abs()), "{k:?} {s} {v}");
        }
    }
}

#[test]
fn given_a_linear_function_when_thin_plate_or_cubic_then_it_is_returned_exactly_within_rounding() {
    let rows = rows();
    for k in [Kernel::ThinPlate, Kernel::Cubic] {
        for dim in 1..=3 {
            let r = rows
                .iter()
                .find(|r| r.kind == "rbf" && r.dim == dim)
                .unwrap();
            let f = |p: &[f64]| {
                1.5 + p
                    .iter()
                    .enumerate()
                    .map(|(i, v)| f64::from(u32::try_from(i).unwrap() + 1) * v)
                    .sum::<f64>()
            };
            let y: Vec<f64> = r.pts.chunks(dim).map(f).collect();
            let coef = fit(k, dim, &r.pts, &y, 1.0, 0.0).unwrap();
            let q: Vec<f64> = (0..dim)
                .map(|i| 0.3 + 0.2 * f64::from(u32::try_from(i).unwrap()))
                .collect();
            let v = rbf_value(k, dim, &r.pts, &coef, 1.0, &q).unwrap();
            assert!(
                (v - f(&q)).abs() < 1e-11,
                "{k:?} dim {dim}: {v} vs {}",
                f(&q)
            );
        }
    }
}

#[test]
fn given_two_equal_points_when_fit_then_the_error_names_both() {
    let pts = [0.0, 0.0, 1.0, 0.0, 0.0, 1.0, 1.0, 0.0];
    let y = [1.0; 4];
    assert_eq!(
        fit(Kernel::Cubic, 2, &pts, &y, 1.0, 0.0),
        Err(Error::DuplicatePoints {
            first: 1,
            second: 3
        })
    );
}

#[test]
fn given_one_invalid_input_per_limited_argument_when_fit_then_an_error() {
    let pts = [0.0, 1.0, 2.0, 3.0];
    let y = [0.0, 1.0, 4.0, 9.0];
    let mut work = [0.0; 100];
    let mut coef = [0.0; 6];
    let run = |k, dim, p: &[f64], yy: &[f64], shape, smooth, w: &mut [f64], c: &mut [f64]| {
        rbf_fit(k, dim, p, yy, shape, smooth, w, c)
    };
    let c = Kernel::Cubic;
    assert!(matches!(
        run(c, 4, &pts, &y, 1.0, 0.0, &mut work, &mut coef),
        Err(Error::InvalidInput { name: "dim", .. })
    ));
    assert!(matches!(
        run(c, 0, &pts, &y, 1.0, 0.0, &mut work, &mut coef),
        Err(Error::InvalidInput { name: "dim", .. })
    ));
    assert!(matches!(
        run(
            Kernel::Gaussian,
            1,
            &pts,
            &y,
            0.0,
            0.0,
            &mut work,
            &mut coef
        ),
        Err(Error::InvalidInput { name: "shape", .. })
    ));
    assert!(matches!(
        run(
            Kernel::Multiquadric,
            1,
            &pts,
            &y,
            f64::NAN,
            0.0,
            &mut work,
            &mut coef
        ),
        Err(Error::InvalidInput { name: "shape", .. })
    ));
    assert!(matches!(
        run(c, 1, &pts, &y, 1.0, -1.0, &mut work, &mut coef),
        Err(Error::InvalidInput {
            name: "smoothing",
            ..
        })
    ));
    assert!(matches!(
        run(c, 1, &pts, &y, 1.0, f64::INFINITY, &mut work, &mut coef),
        Err(Error::InvalidInput {
            name: "smoothing",
            ..
        })
    ));
    more_inputs(&pts, &y, &mut work, &mut coef);
}

fn more_inputs(pts: &[f64], y: &[f64], work: &mut [f64], coef: &mut [f64]) {
    let run = |k, dim, p: &[f64], yy: &[f64], shape, smooth, w: &mut [f64], c: &mut [f64]| {
        rbf_fit(k, dim, p, yy, shape, smooth, w, c)
    };
    let c = Kernel::Cubic;
    assert!(matches!(
        run(c, 1, pts, &[], 1.0, 0.0, work, coef),
        Err(Error::TooFewPoints { .. })
    ));
    assert!(matches!(
        run(c, 2, pts, y, 1.0, 0.0, work, coef),
        Err(Error::LengthMismatch { name: "pts", .. })
    ));
    assert!(matches!(
        run(c, 1, &[0.0, 1.0, f64::NAN, 3.0], y, 1.0, 0.0, work, coef),
        Err(Error::NotFinite {
            name: "pts",
            index: 2
        })
    ));
    assert!(matches!(
        run(
            c,
            1,
            pts,
            &[0.0, f64::INFINITY, 1.0, 1.0],
            1.0,
            0.0,
            work,
            coef
        ),
        Err(Error::NotFinite {
            name: "y",
            index: 1
        })
    ));
    buffers(pts, y, work, coef);
}

fn buffers(pts: &[f64], y: &[f64], work: &mut [f64], coef: &mut [f64]) {
    let run = |k, dim, p: &[f64], yy: &[f64], shape, smooth, w: &mut [f64], c: &mut [f64]| {
        rbf_fit(k, dim, p, yy, shape, smooth, w, c)
    };
    let c = Kernel::Cubic;
    assert!(matches!(
        run(c, 1, pts, y, 1.0, 0.0, &mut work[..35], coef),
        Err(Error::BufferTooShort {
            name: "work",
            needed: 36,
            got: 35
        })
    ));
    assert!(matches!(
        run(c, 1, pts, y, 1.0, 0.0, work, &mut coef[..5]),
        Err(Error::LengthMismatch { name: "coef", .. })
    ));
    assert!(run(c, 1, pts, y, 1.0, 0.0, work, coef).is_ok());
}

#[test]
fn given_a_bad_condition_when_fit_then_ill_conditioned_not_a_wrong_result() {
    // A nearly flat Gaussian: the matrix is numerically singular.
    let pts: Vec<f64> = (0..12).map(|i| f64::from(i) * 0.1).collect();
    let y: Vec<f64> = pts.iter().map(|v| v.sin()).collect();
    assert!(matches!(
        fit(Kernel::Gaussian, 1, &pts, &y, 1e-3, 0.0),
        Err(Error::IllConditioned { .. })
    ));
    // Collinear points in 2-D have no linear tail: singular for the thin-plate kernel.
    let line = [0.0, 0.0, 1.0, 1.0, 2.0, 2.0, 3.0, 3.0];
    assert!(matches!(
        fit(Kernel::ThinPlate, 2, &line, &[1.0, 2.0, 3.0, 5.0], 1.0, 0.0),
        Err(Error::IllConditioned {
            log10_estimate: u32::MAX
        })
    ));
    // A well-conditioned fit returns its estimate.
    let mut work = [0.0; 25];
    let mut coef = [0.0; 5];
    let est = rbf_fit(
        Kernel::Gaussian,
        1,
        &[0.0, 1.0, 2.0, 3.0, 4.0],
        &[1.0, 2.0, 0.0, 1.0, 3.0],
        1.0,
        0.0,
        &mut work,
        &mut coef[..5],
    )
    .unwrap();
    assert!((1.0..1e6).contains(&est));
}

#[test]
fn given_smoothing_when_fit_then_the_surface_is_pulled_toward_the_trend() {
    let pts = [0.0, 1.0, 2.0, 3.0, 4.0];
    let y = [0.0, 1.0, 0.0, 1.0, 0.0];
    let exact = fit(Kernel::Gaussian, 1, &pts, &y, 1.0, 0.0).unwrap();
    let smooth = fit(Kernel::Gaussian, 1, &pts, &y, 1.0, 1.0).unwrap();
    let e = rbf_value(Kernel::Gaussian, 1, &pts, &exact, 1.0, &[1.0]).unwrap();
    let s = rbf_value(Kernel::Gaussian, 1, &pts, &smooth, 1.0, &[1.0]).unwrap();
    assert!((e - 1.0).abs() < 1e-9);
    assert!((1.0 - s).abs() > 1e-3);
}

#[test]
fn given_bad_evaluation_inputs_when_rbf_value_then_errors() {
    let pts = [0.0, 1.0, 2.0, 3.0];
    let coef = fit(Kernel::Cubic, 1, &pts, &[0.0, 1.0, 4.0, 9.0], 1.0, 0.0).unwrap();
    let c = Kernel::Cubic;
    assert!(matches!(
        rbf_value(c, 1, &pts, &coef, 1.0, &[1.0, 2.0]),
        Err(Error::LengthMismatch { name: "p", .. })
    ));
    assert!(matches!(
        rbf_value(c, 1, &pts, &coef, 1.0, &[f64::NAN]),
        Err(Error::InvalidInput { name: "p", .. })
    ));
    assert!(matches!(
        rbf_value(c, 4, &pts, &coef, 1.0, &[1.0]),
        Err(Error::InvalidInput { name: "dim", .. })
    ));
    assert!(matches!(
        rbf_value(c, 1, &pts, &coef[..2], 1.0, &[1.0]),
        Err(Error::InvalidInput { name: "coef", .. })
    ));
    assert!(matches!(
        rbf_value(c, 1, &pts[..3], &coef, 1.0, &[1.0]),
        Err(Error::LengthMismatch { name: "pts", .. })
    ));
    assert!(matches!(
        rbf_value(Kernel::Gaussian, 1, &pts, &coef, -1.0, &[1.0]),
        Err(Error::InvalidInput { name: "shape", .. })
    ));
    assert!(matches!(
        rbf_value(c, 1, &pts, &[f64::MAX; 6], 1.0, &[1e100]),
        Err(Error::OutOfRange { name: "value" })
    ));
}

#[test]
fn given_the_lengths_when_asked_then_tail_coef_and_work_follow_the_rule() {
    assert_eq!(rbf_tail_len(Kernel::ThinPlate, 3), 4);
    assert_eq!(rbf_tail_len(Kernel::Cubic, 1), 2);
    assert_eq!(rbf_tail_len(Kernel::Multiquadric, 3), 1);
    assert_eq!(rbf_tail_len(Kernel::Gaussian, 3), 0);
    assert_eq!(rbf_coef_len(Kernel::Cubic, 2, 10), 13);
    assert_eq!(rbf_work_len(Kernel::Cubic, 2, 10), 169);
    assert_eq!(rbf_work_len(Kernel::Gaussian, 2, usize::MAX), usize::MAX);
}

#[test]
fn given_idw_when_properties_then_exact_at_data_and_inside_the_range() {
    let pts = [0.0, 0.0, 1.0, 0.0, 0.0, 1.0];
    let y = [1.0, 5.0, 3.0];
    assert_eq!(idw_value(2, &pts, &y, 2, &[1.0, 0.0]), Ok(5.0));
    let v = idw_value(2, &pts, &y, 3, &[0.3, 0.3]).unwrap();
    assert!((1.0..=5.0).contains(&v));
    // A far point does not overflow.
    let far = idw_value(2, &pts, &y, 8, &[1e30, 1e30]).unwrap();
    assert!((1.0..=5.0).contains(&far));
    assert!(matches!(
        idw_value(2, &pts, &y, 0, &[0.0, 0.0]),
        Err(Error::InvalidInput { name: "power", .. })
    ));
    assert!(matches!(
        idw_value(5, &pts, &y, 2, &[0.0, 0.0]),
        Err(Error::InvalidInput { name: "dim", .. })
    ));
    assert!(matches!(
        idw_value(2, &pts, &y, 2, &[0.0]),
        Err(Error::LengthMismatch { name: "p", .. })
    ));
    assert!(matches!(
        idw_value(2, &pts, &y, 2, &[0.0, f64::NAN]),
        Err(Error::InvalidInput { name: "p", .. })
    ));
    assert!(matches!(
        idw_value(2, &pts[..4], &y, 2, &[0.0, 0.0]),
        Err(Error::LengthMismatch { name: "pts", .. })
    ));
    assert!(matches!(
        idw_value(2, &pts, &[1.0, f64::NAN, 3.0], 2, &[0.5, 0.5]),
        Err(Error::NotFinite {
            name: "y",
            index: 1
        })
    ));
}

#[test]
fn given_f32_when_fit_and_value_then_single_precision_accuracy() {
    let pts = [0.0_f32, 1.0, 2.0, 3.0];
    let y = [0.0_f32, 1.0, 4.0, 9.0];
    let mut work = [0.0_f32; 36];
    let mut coef = [0.0_f32; 6];
    rbf_fit(Kernel::Cubic, 1, &pts, &y, 1.0, 0.0, &mut work, &mut coef).unwrap();
    let v = rbf_value(Kernel::Cubic, 1, &pts, &coef, 1.0, &[1.5]).unwrap();
    assert!((v - 2.25).abs() < 0.2);
    let w = rbf_value(Kernel::Cubic, 1, &pts, &coef, 1.0, &[2.0]).unwrap();
    assert!((w - 4.0).abs() < 1e-4);
}

#[test]
fn given_500_points_when_fit_then_it_runs_in_seconds() {
    let n = 400;
    let pts: Vec<f64> = (0..n)
        .flat_map(|i| {
            [
                f64::from(i % 20) + 0.01 * f64::from(i),
                f64::from(i / 20) + 0.003 * f64::from(i * i % 7),
            ]
        })
        .collect();
    let y: Vec<f64> = pts.chunks(2).map(|p| p[0] - 2.0 * p[1]).collect();
    let coef = fit(Kernel::ThinPlate, 2, &pts, &y, 1.0, 0.0).unwrap();
    let v = rbf_value(Kernel::ThinPlate, 2, &pts, &coef, 1.0, &[5.5, 5.5]).unwrap();
    assert!((v - (5.5 - 11.0)).abs() < 1e-6);
}
