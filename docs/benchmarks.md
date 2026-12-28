# Benchmarks of the batch functions

This document shows the time of the two batch functions. They are `linear_values_sorted` and `cubic_values_sorted`.
The batch result has the same bits as the scalar function for each element.

## Setup

- Processor family: Intel Xeon (Broadwell), x86-64 with AVX2.
- Compiler: rustc 1.100.1 (20ddd0171 2026-11-25), release profile.
- Points: sorted, in a grid of 64 knots.
- Time: the best of five runs, in nanoseconds for one element. A smaller number is better.

## Command

```sh
cargo bench --bench batch --features simd
```

The program has no new dependency. It uses `force_scalar` to time the scalar kernel in the same run.
Without the feature `simd`, the last column shows the scalar kernel again.

## Results before the change

Median of five runs of the command, in nanoseconds for one element, before the change. The SIMD column is the AVX2 kernel.

| Function | Type | Elements | Scalar loop (ns) | Batch, scalar kernel (ns) | Batch, SIMD kernel (ns) |
|---|---|---|---|---|---|
| linear_values_sorted | f64 | 64 | 53.48 | 27.46 | 50.97 |
| cubic_values_sorted | f64 | 64 | 82.38 | 58.44 | 59.66 |
| linear_values_sorted | f64 | 1000 | 31.52 | 25.64 | 48.95 |
| cubic_values_sorted | f64 | 1000 | 62.47 | 57.83 | 57.25 |
| linear_values_sorted | f64 | 100000 | 25.31 | 26.62 | 53.41 |
| cubic_values_sorted | f64 | 100000 | 57.14 | 61.38 | 61.72 |
| linear_values_sorted | f32 | 64 | 53.02 | 27.72 | 50.80 |
| cubic_values_sorted | f32 | 64 | 82.33 | 57.30 | 56.38 |
| linear_values_sorted | f32 | 1000 | 31.10 | 26.42 | 50.64 |
| cubic_values_sorted | f32 | 1000 | 61.86 | 55.80 | 58.40 |
| linear_values_sorted | f32 | 100000 | 23.34 | 26.56 | 52.16 |
| cubic_values_sorted | f32 | 100000 | 58.09 | 63.09 | 58.75 |

## Cause and result

The cost is not in the arithmetic. Each element is converted with `to_f64` and `from_f64`, copied into arrays of lanes,
and the result of each lane is an `Option`. That work, in `src/batch.rs`, is more than the few operations of the linear
formula (the lane-result cost, and the per-element conversion). At 1000 elements the linear AVX2 column is about twice
the scalar kernel. The cubic AVX2 column only ties it: `f64` is 57.25 against 57.83, inside the noise of this machine,
and `f32` is slower (58.40 against 55.80).

No AVX2 kernel is faster than the scalar kernel at 1000 elements. So on x86-64 no kernel keeps an AVX2 path: the batch
functions use the scalar kernel (`AVX2_KERNELS_WIN` in `src/simd/mod.rs`). Their bits are the scalar bits. The kernels stay
in `src/simd/x86_64.rs`; a repair that loads slices directly in a kernel with the full loop inside can enable them again.
The NEON kernels were not measured here and are unchanged.

`batch_kernel` still returns `avx2` on this processor when the feature is on. That is the public report. The arithmetic
is the scalar kernel.

## Results after the change

Median of five runs of the same command after the change, on the same processor. The SIMD column is the scalar kernel,
because no AVX2 path remains. The two batch columns are that one kernel, measured one after the other. A gap between
them is the noise of the shared machine.

| Function | Type | Elements | Scalar loop (ns) | Batch, scalar kernel (ns) | Batch, SIMD kernel (ns) |
|---|---|---|---|---|---|
| linear_values_sorted | f64 | 64 | 54.15 | 21.36 | 21.12 |
| cubic_values_sorted | f64 | 64 | 83.32 | 43.23 | 55.87 |
| linear_values_sorted | f64 | 1000 | 23.84 | 14.06 | 19.12 |
| cubic_values_sorted | f64 | 1000 | 56.56 | 46.02 | 41.84 |
| linear_values_sorted | f64 | 100000 | 19.48 | 20.87 | 24.72 |
| cubic_values_sorted | f64 | 100000 | 41.44 | 46.10 | 41.81 |
| linear_values_sorted | f32 | 64 | 51.25 | 22.96 | 17.35 |
| cubic_values_sorted | f32 | 64 | 68.06 | 43.71 | 43.29 |
| linear_values_sorted | f32 | 1000 | 24.06 | 24.46 | 13.43 |
| cubic_values_sorted | f32 | 1000 | 44.63 | 36.94 | 35.38 |
| linear_values_sorted | f32 | 100000 | 14.95 | 13.84 | 14.50 |
| cubic_values_sorted | f32 | 100000 | 35.37 | 35.42 | 35.39 |

The feature `simd` is off by default. Results do not change when you turn it on.
