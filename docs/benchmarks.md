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

The cost is not in the arithmetic. About 50 ns for each element goes to the code around the kernel in `src/batch.rs`: each
element is converted with `to_f64` and `from_f64`, copied into arrays of lanes, and the result of each lane is an `Option`.
This is more work than the few operations of the linear formula (cause c and cause b of the task). The cubic kernel only
ties the scalar kernel (within the noise of the machine, and slower for `f32` at 1000 elements).

No AVX2 kernel is faster than the scalar kernel at 1000 elements. So on x86-64 no kernel keeps an AVX2 path: the batch
functions use the scalar kernel (`AVX2_KERNELS_WIN` in `src/simd/mod.rs`). Their bits are the scalar bits. The kernels stay
in `src/simd/x86_64.rs`; a repair that loads slices directly in a kernel with the full loop inside can enable them again.
The AVX2 column of a new run shows the scalar kernel again. The NEON kernels were not measured here and are unchanged.

The feature `simd` is off by default. Results do not change when you turn it on.
