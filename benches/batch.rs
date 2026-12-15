//! Timing of the batch functions: a scalar loop, the scalar kernel and the SIMD kernel.
//!
//! Run `cargo bench --bench batch` for the scalar kernels, or add `--features simd` for the
//! SIMD kernels. It prints one table row per function, number type and size.

use core::hint::black_box;
use ricemath_interp::simd::{batch_kernel, force_scalar};
use ricemath_interp::{
    Extrapolate, Linear, PiecewiseCubic, cubic_values_sorted, linear_values_sorted,
};
use std::io::Write;
use std::time::Instant;

const SIZES: [usize; 3] = [64, 1_000, 100_000];

/// Best time of several runs, in nanoseconds for one element.
fn per_element(n: usize, mut run: impl FnMut()) -> f64 {
    let reps = (2_000_000 / n).max(3);
    let mut best = f64::MAX;
    for _ in 0..5 {
        let start = Instant::now();
        for _ in 0..reps {
            run();
        }
        let ns = start.elapsed().as_secs_f64() * 1e9;
        best = best.min(ns / (reps * n) as f64);
    }
    best
}

fn row(out: &mut impl Write, name: &str, ty: &str, n: usize, t: [f64; 3]) {
    let _ = writeln!(
        out,
        "| {name} | {ty} | {n} | {:.2} | {:.2} | {:.2} |",
        t[0], t[1], t[2]
    );
}

macro_rules! bench_type {
    ($out:expr, $ty:ty, $label:expr, $from:expr) => {{
        let x: Vec<$ty> = (0..64).map(|i| $from(f64::from(i))).collect();
        let y: Vec<$ty> = (0..64).map(|i| $from(f64::from(i * i % 7))).collect();
        let d: Vec<$ty> = (0..64).map(|i| $from(f64::from(i % 3))).collect();
        if let (Ok(line), Ok(cubic)) = (
            Linear::new(&x, &y, Extrapolate::EndPiece),
            PiecewiseCubic::new(&x, &y, &d, Extrapolate::EndPiece),
        ) {
            for n in SIZES {
                let t: Vec<$ty> = (0..n).map(|i| $from(63.0 * i as f64 / n as f64)).collect();
                let mut o = vec![<$ty>::default(); n];
                let a = per_element(n, || {
                    for (slot, &p) in o.iter_mut().zip(&t) {
                        *slot = line.value(black_box(p)).unwrap_or_default();
                    }
                });
                force_scalar(true);
                let b = per_element(n, || {
                    let _ = linear_values_sorted(&line, black_box(&t), &mut o);
                });
                force_scalar(false);
                let c = per_element(n, || {
                    let _ = linear_values_sorted(&line, black_box(&t), &mut o);
                });
                row($out, "linear_values_sorted", $label, n, [a, b, c]);

                let a = per_element(n, || {
                    for (slot, &p) in o.iter_mut().zip(&t) {
                        *slot = cubic.value(black_box(p)).unwrap_or_default();
                    }
                });
                force_scalar(true);
                let b = per_element(n, || {
                    let _ = cubic_values_sorted(&cubic, black_box(&t), &mut o);
                });
                force_scalar(false);
                let c = per_element(n, || {
                    let _ = cubic_values_sorted(&cubic, black_box(&t), &mut o);
                });
                row($out, "cubic_values_sorted", $label, n, [a, b, c]);
            }
        }
    }};
}

fn main() {
    let mut out = std::io::stdout().lock();
    let _ = writeln!(out, "kernel without force: {}", batch_kernel());
    let _ = writeln!(
        out,
        "| Function | Type | Elements | Scalar loop (ns) | Batch, scalar kernel (ns) | Batch, SIMD kernel (ns) |"
    );
    let _ = writeln!(out, "|---|---|---|---|---|---|");
    bench_type!(&mut out, f64, "f64", |v: f64| v);
    bench_type!(&mut out, f32, "f32", |v: f64| v as f32);
}
