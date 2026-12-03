# Changelog

## Unreleased

- Python package `python/ricemath_interp` over the C library with `ctypes` (not published); fixture replay, thread test and a checked example in `docs/python.md`.
- C library `capi/` (static and shared library, header `capi/include/ricemath_interp.h`, every function in f64 and f32, not published).
- WebAssembly module `wasm/` and JavaScript wrapper `wasm/js/` (`@ricemath/interp`, private, not published); every fixture row replays under Node with the bits of the native build.

## 0.1.0 (not yet published)

- Allocation-free interpolation for `f32` and `f64`, with `no_std` support, a sealed
  `Float` trait backed by `libm`, and checked inputs through `Error`.
- Grid helpers `check_grid`, `check_values`, `find_interval`, and the outside-grid
  policy `Extrapolate`.
- `Linear` and `PiecewiseCubic`: values, derivatives (including second derivatives
  for cubics), and definite integrals.
- `EndCondition` and `cubic_spline_slopes`: not-a-knot, natural, clamped, and given
  second derivatives; `periodic_spline_slopes` for periodic endpoint data.
- Monotone `pchip_slopes`, Akima `akima_slopes`, and modified Akima `makima_slopes`.
- Sorted batch evaluation with `cubic_values_sorted` and `linear_values_sorted`.
- Rectilinear-grid `bilinear`, and not-a-knot tensor spline `bicubic_slopes` and `bicubic`.
- Public item re-exports at the crate root and per-item specifications.
- Generated fixtures checked by exact rational arithmetic, a second calculation at
  60 digits, a coarse scipy check in the generator, and Rust property tests.
- [Validation report](docs/validation-report.json) with measured route O error ratios
  for both types; the gate compares its generated output with the committed report.
- [Owner release checklist](docs/release-checklist-0.1.md). Publishing remains disabled.
