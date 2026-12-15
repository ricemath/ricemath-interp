# Release notes

This file lists what is new in each release for a user of `ricemath-interp`.

## Python 0.1.2 (2026-12-14)

- New pages. Each function has a section in plain words with its inputs, its result, its errors and an example.
- No change to the functions or their results.

## Rust 0.1.2 (2026-12-14)

- New pages. Each function has a section in plain words with its inputs, its result, its errors and an example.
- New feature `simd`, off by default. With it, `linear_values_sorted` and `cubic_values_sorted` use AVX2 (x86-64) or NEON (ARM64) kernels. Each result has the same bits as before. The new module `simd` has `batch_kernel`, which names the kernel in use, and `force_scalar`, a test hook.
- Short pages for the languages that do not have a package yet: `docs/pages/under-construction.md`.
- No change to the other functions or their results.

## Python 0.1.1 (2026-12-13)

- The Python package `pyrmathinterp` is on PyPI. It calls the C library with `ctypes`.
- A checked example is in `docs/python.md`.

## JavaScript 0.1.1 (2026-12-10)

- The JavaScript package `@ricemath/interp` is on npm. It wraps a WebAssembly build of the library.
- Results have the same bits as the native Rust build.

## Rust 0.1.1 (2026-12-08)

- A fix release of 0.1.0. The functions are the same.

## Rust 0.1.0 (2026-12-08)

- First release of the crate `ricemath-interp` on crates.io.
- Interpolation for `f32` and `f64`, with `no_std` support and no memory allocation. Bad inputs give an `Error`.
- Grid helpers `check_grid`, `check_values` and `find_interval`, and the outside-grid rule `Extrapolate`.
- `Linear` and `PiecewiseCubic`: values, derivatives (also second derivatives for cubics) and integrals.
- Spline slopes: `EndCondition` and `cubic_spline_slopes` (not-a-knot, natural, clamped, second derivative given) and `periodic_spline_slopes` for repeating data.
- Monotone `pchip_slopes`, and `akima_slopes` and `makima_slopes`.
- Sorted batch evaluation with `cubic_values_sorted` and `linear_values_sorted`.
- Grid surfaces: `bilinear`, and the smooth `bicubic_slopes` and `bicubic`.
- A [validation report](docs/validation-report.json) with measured errors for both number types.

## In this repository only (no package registry)

- A C library in `capi/` with a header, for `f64` and `f32`: see `docs/c-api.md`.
- Perl, MATLAB and Octave, and Excel: build from a checkout, see `docs/perl.md`, `docs/matlab.md` and `docs/excel.md`.
- Go: no release yet. Build from a checkout, see `docs/go.md`.
