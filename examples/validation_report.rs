//! Writes the validation report as JSON. The first argument is the output path.
//!
//! One line per fixture item, file and type (f64 then f32). `max_ratio` uses `{:.3e}`.
//! The closures match the replay tests of each item.

#![expect(
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::panic,
    clippy::too_many_lines,
    clippy::unreachable,
    reason = "lint standard v1 baseline: refactory clears it"
)]
#[path = "../tests/common/mod.rs"]
mod common;

use std::env;
use std::fs;
use std::path::Path;

use ricemath_interp::akima::{akima_slopes, makima_slopes};
use ricemath_interp::bicubic::{bicubic, bicubic_slopes};
use ricemath_interp::bilinear::bilinear;
use ricemath_interp::pchip::pchip_slopes;
use ricemath_interp::periodic::periodic_spline_slopes;
use ricemath_interp::spline::{EndCondition, cubic_spline_slopes};
use ricemath_interp::{Error, Float, Linear, PiecewiseCubic};

fn main() {
    let path = env::args()
        .nth(1)
        .expect("usage: validation_report <output-path>");
    let text = report_text();
    if let Some(parent) = Path::new(&path).parent()
        && !parent.as_os_str().is_empty()
    {
        fs::create_dir_all(parent)
            .unwrap_or_else(|e| panic!("cannot create {}: {e}", parent.display()));
    }
    fs::write(&path, text).unwrap_or_else(|e| panic!("cannot write {path}: {e}"));
}

fn report_text() -> String {
    let mut lines = Vec::new();
    push(
        &mut lines,
        "linear",
        "points",
        "f64",
        linear_points::<f64>(),
    );
    push(
        &mut lines,
        "linear",
        "points",
        "f32",
        linear_points::<f32>(),
    );
    push(
        &mut lines,
        "linear",
        "integrals",
        "f64",
        linear_integrals::<f64>(),
    );
    push(
        &mut lines,
        "linear",
        "integrals",
        "f32",
        linear_integrals::<f32>(),
    );
    push(
        &mut lines,
        "hermite",
        "points",
        "f64",
        hermite_points::<f64>(),
    );
    push(
        &mut lines,
        "hermite",
        "points",
        "f32",
        hermite_points::<f32>(),
    );
    push(
        &mut lines,
        "hermite",
        "integrals",
        "f64",
        hermite_integrals::<f64>(),
    );
    push(
        &mut lines,
        "hermite",
        "integrals",
        "f32",
        hermite_integrals::<f32>(),
    );
    for item in [
        "spline_not_a_knot",
        "spline_natural",
        "spline_clamped",
        "spline_second",
    ] {
        let s64 = |c: &common::Input<f64>| spline_d(item, c);
        let s32 = |c: &common::Input<f32>| spline_d(item, c);
        tri(&mut lines, item, &s64, &s32);
    }
    tri(
        &mut lines,
        "spline_periodic",
        &periodic_d::<f64>,
        &periodic_d::<f32>,
    );
    let p64 = slope_fn(pchip_slopes::<f64>);
    let p32 = slope_fn(pchip_slopes::<f32>);
    tri(&mut lines, "pchip", &p64, &p32);
    let a64 = slope_fn(akima_slopes::<f64>);
    let a32 = slope_fn(akima_slopes::<f32>);
    tri(&mut lines, "akima", &a64, &a32);
    let m64 = slope_fn(makima_slopes::<f64>);
    let m32 = slope_fn(makima_slopes::<f32>);
    tri(&mut lines, "makima", &m64, &m32);
    push(
        &mut lines,
        "bilinear",
        "grid2d",
        "f64",
        bilinear_rows::<f64>(),
    );
    push(
        &mut lines,
        "bilinear",
        "grid2d",
        "f32",
        bilinear_rows::<f32>(),
    );
    push(
        &mut lines,
        "bicubic",
        "grid2d",
        "f64",
        bicubic_rows::<f64>(),
    );
    push(
        &mut lines,
        "bicubic",
        "grid2d",
        "f32",
        bicubic_rows::<f32>(),
    );
    let mut text = String::from("[\n");
    text.push_str(&lines.join(",\n"));
    text.push_str("\n]\n");
    text
}

fn push(lines: &mut Vec<String>, item: &str, file: &str, ty: &str, report: common::Report) {
    let common::Report {
        rows,
        error_rows,
        max_ratio,
    } = report;
    lines.push(format!(
        "{{\"item\":\"{item}\",\"file\":\"{file}\",\"type\":\"{ty}\",\"rows\":{rows},\"error_rows\":{error_rows},\"max_ratio\":{max_ratio:.3e}}}"
    ));
}

fn tri<S64, S32>(lines: &mut Vec<String>, item: &str, s64: &S64, s32: &S32)
where
    S64: Fn(&common::Input<f64>) -> Result<Vec<f64>, Error>,
    S32: Fn(&common::Input<f32>) -> Result<Vec<f32>, Error>,
{
    push(lines, item, "slopes", "f64", slopes(item, s64));
    push(lines, item, "slopes", "f32", slopes(item, s32));
    push(lines, item, "points", "f64", points(item, s64));
    push(lines, item, "points", "f32", points(item, s32));
    push(lines, item, "integrals", "f64", integrals(item, s64));
    push(lines, item, "integrals", "f32", integrals(item, s32));
}

fn slopes<T, S>(item: &str, solve: S) -> common::Report
where
    T: Float,
    S: Fn(&common::Input<T>) -> Result<Vec<T>, Error>,
{
    common::replay_slopes(item, solve)
}

fn points<T, S>(item: &str, solve: S) -> common::Report
where
    T: Float,
    S: Fn(&common::Input<T>) -> Result<Vec<T>, Error>,
{
    common::replay_points(item, |c| {
        let d = solve(c)?;
        PiecewiseCubic::new(&c.x, &c.y, &d, c.ext)?.eval(c.t)
    })
}

fn integrals<T, S>(item: &str, solve: S) -> common::Report
where
    T: Float,
    S: Fn(&common::Input<T>) -> Result<Vec<T>, Error>,
{
    common::replay_integrals(item, |c| {
        let d = solve(c)?;
        PiecewiseCubic::new(&c.x, &c.y, &d, c.ext)?.integral(c.a, c.b)
    })
}

fn slope_fn<T, F>(f: F) -> impl Fn(&common::Input<T>) -> Result<Vec<T>, Error>
where
    T: Float,
    F: Fn(&[T], &[T], &mut [T]) -> Result<(), Error>,
{
    move |c| {
        let mut d = vec![T::ZERO; c.x.len()];
        f(&c.x, &c.y, &mut d)?;
        Ok(d)
    }
}

fn linear_points<T: Float>() -> common::Report {
    common::replay_points("linear", |c| {
        let [v, d1] = Linear::new(&c.x, &c.y, c.ext)?.eval(c.t)?;
        Ok([v, d1, T::ZERO])
    })
}

fn linear_integrals<T: Float>() -> common::Report {
    common::replay_integrals::<T, _>("linear", |c| {
        Linear::new(&c.x, &c.y, c.ext)?.integral(c.a, c.b)
    })
}

fn hermite_points<T: Float>() -> common::Report {
    common::replay_points::<T, _>("hermite", |c| {
        PiecewiseCubic::new(&c.x, &c.y, &c.extra, c.ext)?.eval(c.t)
    })
}

fn hermite_integrals<T: Float>() -> common::Report {
    common::replay_integrals::<T, _>("hermite", |c| {
        PiecewiseCubic::new(&c.x, &c.y, &c.extra, c.ext)?.integral(c.a, c.b)
    })
}

fn spline_end<T: Float>(item: &str, c: &common::Input<T>) -> EndCondition<T> {
    match item {
        "spline_not_a_knot" => EndCondition::NotAKnot,
        "spline_natural" => EndCondition::Natural,
        "spline_clamped" => EndCondition::Clamped {
            left: c.extra[0],
            right: c.extra[1],
        },
        "spline_second" => EndCondition::SecondDerivative {
            left: c.extra[0],
            right: c.extra[1],
        },
        _ => unreachable!(),
    }
}

fn spline_d<T: Float>(item: &str, c: &common::Input<T>) -> Result<Vec<T>, Error> {
    let mut d = vec![T::ZERO; c.x.len()];
    cubic_spline_slopes(
        &c.x,
        &c.y,
        spline_end(item, c),
        &mut vec![T::ZERO; c.x.len()],
        &mut d,
    )?;
    Ok(d)
}

fn periodic_d<T: Float>(c: &common::Input<T>) -> Result<Vec<T>, Error> {
    let mut d = vec![T::ZERO; c.x.len()];
    let mut work = vec![T::ZERO; 2 * c.x.len()];
    periodic_spline_slopes(&c.x, &c.y, &mut work, &mut d)?;
    Ok(d)
}

fn bilinear_rows<T: Float>() -> common::Report {
    common::replay_grid2d::<T, _>("bilinear", |c| bilinear(&c.x, &c.y, &c.z, c.p, c.ext))
}

fn bicubic_rows<T: Float>() -> common::Report {
    common::replay_grid2d("bicubic", |c| {
        let mut slopes = vec![T::ZERO; 3 * c.x.len() * c.y.len()];
        let mut work = vec![T::ZERO; 3 * c.x.len().max(c.y.len())];
        bicubic_slopes(&c.x, &c.y, &c.z, &mut work, &mut slopes)?;
        bicubic(&c.x, &c.y, &c.z, &slopes, c.p, c.ext)
    })
}
