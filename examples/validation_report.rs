//! Writes the validation report as JSON. The first argument is the output path.
//!
//! One line per fixture item, file and type, in that fixed order. `max_ratio` uses
//! `{:.3e}`, so two runs write the same bytes. The closures are the ones in
//! `tests/linear.rs`, `tests/cubic.rs`, `tests/spline.rs`, `tests/periodic.rs`,
//! `tests/pchip.rs`, `tests/akima.rs`, `tests/bilinear.rs` and `tests/bicubic.rs`.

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
    if let Some(parent) = Path::new(&path).parent() {
        if !parent.as_os_str().is_empty() {
            fs::create_dir_all(parent).unwrap_or_else(|e| {
                panic!("cannot create {}: {e}", parent.display());
            });
        }
    }
    fs::write(&path, text).unwrap_or_else(|e| panic!("cannot write {path}: {e}"));
}

fn report_text() -> String {
    let mut lines = Vec::new();
    push_ends(
        &mut lines,
        "linear",
        linear_points::<f64>(),
        linear_points::<f32>(),
        linear_integrals::<f64>(),
        linear_integrals::<f32>(),
    );
    push_ends(
        &mut lines,
        "hermite",
        hermite_points::<f64>(),
        hermite_points::<f32>(),
        hermite_integrals::<f64>(),
        hermite_integrals::<f32>(),
    );
    for item in [
        "spline_not_a_knot",
        "spline_natural",
        "spline_clamped",
        "spline_second",
    ] {
        push_spline(&mut lines, item);
    }
    push_periodic(&mut lines);
    push_slope_item(
        &mut lines,
        "pchip",
        pchip_slopes::<f64>,
        pchip_slopes::<f32>,
    );
    push_slope_item(
        &mut lines,
        "akima",
        akima_slopes::<f64>,
        akima_slopes::<f32>,
    );
    push_slope_item(
        &mut lines,
        "makima",
        makima_slopes::<f64>,
        makima_slopes::<f32>,
    );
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

fn push_ends(
    lines: &mut Vec<String>,
    item: &str,
    points64: common::Report,
    points32: common::Report,
    integrals64: common::Report,
    integrals32: common::Report,
) {
    push(lines, item, "points", "f64", points64);
    push(lines, item, "points", "f32", points32);
    push(lines, item, "integrals", "f64", integrals64);
    push(lines, item, "integrals", "f32", integrals32);
}

fn push_spline(lines: &mut Vec<String>, item: &str) {
    push(lines, item, "slopes", "f64", spline_slopes::<f64>(item));
    push(lines, item, "slopes", "f32", spline_slopes::<f32>(item));
    push(lines, item, "points", "f64", spline_points::<f64>(item));
    push(lines, item, "points", "f32", spline_points::<f32>(item));
    push(
        lines,
        item,
        "integrals",
        "f64",
        spline_integrals::<f64>(item),
    );
    push(
        lines,
        item,
        "integrals",
        "f32",
        spline_integrals::<f32>(item),
    );
}

fn push_periodic(lines: &mut Vec<String>) {
    let item = "spline_periodic";
    push(lines, item, "slopes", "f64", periodic_slopes::<f64>());
    push(lines, item, "slopes", "f32", periodic_slopes::<f32>());
    push(lines, item, "points", "f64", periodic_points::<f64>());
    push(lines, item, "points", "f32", periodic_points::<f32>());
    push(lines, item, "integrals", "f64", periodic_integrals::<f64>());
    push(lines, item, "integrals", "f32", periodic_integrals::<f32>());
}

fn push_slope_item<F64, F32>(lines: &mut Vec<String>, item: &str, f64_slopes: F64, f32_slopes: F32)
where
    F64: Fn(&[f64], &[f64], &mut [f64]) -> Result<(), Error>,
    F32: Fn(&[f32], &[f32], &mut [f32]) -> Result<(), Error>,
{
    push(lines, item, "slopes", "f64", slope_rows(item, &f64_slopes));
    push(lines, item, "slopes", "f32", slope_rows(item, &f32_slopes));
    push(lines, item, "points", "f64", point_rows(item, &f64_slopes));
    push(lines, item, "points", "f32", point_rows(item, &f32_slopes));
    push(
        lines,
        item,
        "integrals",
        "f64",
        integral_rows(item, &f64_slopes),
    );
    push(
        lines,
        item,
        "integrals",
        "f32",
        integral_rows(item, &f32_slopes),
    );
}

fn linear_points<T: Float>() -> common::Report {
    common::replay_points::<T, _>("linear", |c| {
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

fn spline_solve<T: Float>(item: &str, c: &common::Input<T>) -> Result<Vec<T>, Error> {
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

fn spline_slopes<T: Float>(item: &str) -> common::Report {
    common::replay_slopes::<T, _>(item, |c| spline_solve(item, c))
}

fn spline_points<T: Float>(item: &str) -> common::Report {
    common::replay_points::<T, _>(item, |c| {
        let d = spline_solve(item, c)?;
        PiecewiseCubic::new(&c.x, &c.y, &d, c.ext)?.eval(c.t)
    })
}

fn spline_integrals<T: Float>(item: &str) -> common::Report {
    common::replay_integrals::<T, _>(item, |c| {
        let d = spline_solve(item, c)?;
        PiecewiseCubic::new(&c.x, &c.y, &d, c.ext)?.integral(c.a, c.b)
    })
}

fn periodic_solve<T: Float>(x: &[T], y: &[T]) -> Result<Vec<T>, Error> {
    let mut d = vec![T::ZERO; x.len()];
    let mut work = vec![T::ZERO; 2 * x.len()];
    periodic_spline_slopes(x, y, &mut work, &mut d)?;
    Ok(d)
}

fn periodic_slopes<T: Float>() -> common::Report {
    common::replay_slopes::<T, _>("spline_periodic", |c| periodic_solve(&c.x, &c.y))
}

fn periodic_points<T: Float>() -> common::Report {
    common::replay_points::<T, _>("spline_periodic", |c| {
        let d = periodic_solve(&c.x, &c.y)?;
        PiecewiseCubic::new(&c.x, &c.y, &d, c.ext)?.eval(c.t)
    })
}

fn periodic_integrals<T: Float>() -> common::Report {
    common::replay_integrals::<T, _>("spline_periodic", |c| {
        let d = periodic_solve(&c.x, &c.y)?;
        PiecewiseCubic::new(&c.x, &c.y, &d, c.ext)?.integral(c.a, c.b)
    })
}

fn slope_rows<T, F>(item: &str, f: F) -> common::Report
where
    T: Float,
    F: Fn(&[T], &[T], &mut [T]) -> Result<(), Error>,
{
    common::replay_slopes::<T, _>(item, |c| {
        let mut d = vec![T::ZERO; c.x.len()];
        f(&c.x, &c.y, &mut d)?;
        Ok(d)
    })
}

fn point_rows<T, F>(item: &str, f: F) -> common::Report
where
    T: Float,
    F: Fn(&[T], &[T], &mut [T]) -> Result<(), Error>,
{
    common::replay_points::<T, _>(item, |c| {
        let mut d = vec![T::ZERO; c.x.len()];
        f(&c.x, &c.y, &mut d)?;
        PiecewiseCubic::new(&c.x, &c.y, &d, c.ext)?.eval(c.t)
    })
}

fn integral_rows<T, F>(item: &str, f: F) -> common::Report
where
    T: Float,
    F: Fn(&[T], &[T], &mut [T]) -> Result<(), Error>,
{
    common::replay_integrals::<T, _>(item, |c| {
        let mut d = vec![T::ZERO; c.x.len()];
        f(&c.x, &c.y, &mut d)?;
        PiecewiseCubic::new(&c.x, &c.y, &d, c.ext)?.integral(c.a, c.b)
    })
}

fn bilinear_rows<T: Float>() -> common::Report {
    common::replay_grid2d::<T, _>("bilinear", |c| bilinear(&c.x, &c.y, &c.z, c.p, c.ext))
}

fn bicubic_rows<T: Float>() -> common::Report {
    common::replay_grid2d::<T, _>("bicubic", |c| {
        let mut slopes = vec![T::ZERO; 3 * c.x.len() * c.y.len()];
        let mut work = vec![T::ZERO; 3 * c.x.len().max(c.y.len())];
        bicubic_slopes(&c.x, &c.y, &c.z, &mut work, &mut slopes)?;
        bicubic(&c.x, &c.y, &c.z, &slopes, c.p, c.ext)
    })
}
