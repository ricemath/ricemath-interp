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

## Results

| Function | Type | Elements | Scalar loop (ns) | Batch, scalar kernel (ns) | Batch, SIMD kernel (ns) |
|---|---|---|---|---|---|
| linear_values_sorted | f64 | 64 | 52.24 | 19.19 | 39.81 |
| cubic_values_sorted | f64 | 64 | 79.80 | 54.91 | 51.32 |
| linear_values_sorted | f64 | 1000 | 28.62 | 21.49 | 41.36 |
| cubic_values_sorted | f64 | 1000 | 61.96 | 57.00 | 54.16 |
| linear_values_sorted | f64 | 100000 | 26.12 | 25.75 | 52.52 |
| cubic_values_sorted | f64 | 100000 | 56.67 | 65.56 | 59.84 |
| linear_values_sorted | f32 | 64 | 53.44 | 28.92 | 51.56 |
| cubic_values_sorted | f32 | 64 | 84.20 | 56.57 | 59.93 |
| linear_values_sorted | f32 | 1000 | 33.99 | 26.49 | 44.43 |
| cubic_values_sorted | f32 | 1000 | 61.43 | 44.87 | 47.38 |
| linear_values_sorted | f32 | 100000 | 22.14 | 22.79 | 38.61 |
| cubic_values_sorted | f32 | 100000 | 57.81 | 50.01 | 45.86 |

## Reading the table

The gain is small. It is smaller than expected.

- For `linear_values_sorted`, the SIMD kernel is slower than the scalar kernel. The scalar work is only a few operations for each point. The cost to load and store the lanes is larger than the gain.
- For `cubic_values_sorted`, the SIMD kernel is at most about 10 percent faster than the scalar kernel in most rows. In two rows it is slower.
- The batch function with the scalar kernel is often faster than a loop over the scalar function. This is not an effect of SIMD.
- The numbers change from run to run. Repeat the command on your own processor before you decide.

The feature `simd` is off by default. Results do not change when you turn it on.
