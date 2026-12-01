//! Bilinear fixture replay and rectilinear grid properties.
mod common;

use ricemath_interp::bilinear::bilinear;
use ricemath_interp::{Error, Extrapolate, Float, Linear};

fn replay<T: Float>() -> common::Report {
    common::replay_grid2d::<T, _>("bilinear", |c| bilinear(&c.x, &c.y, &c.z, c.p, c.ext))
}

#[test]
fn replay_f64() {
    let r = replay::<f64>();
    assert_eq!((r.rows, r.error_rows), (140, 17));
}

#[test]
fn replay_f32() {
    let r = replay::<f32>();
    assert_eq!((r.rows, r.error_rows), (140, 17));
}
