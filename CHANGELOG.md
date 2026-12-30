# Release notes

This file lists what is new in each release for a user of `ricemath-interp`.

## Unreleased

- Review gate: with `SKYBUILD_REVIEW_BASE` set to the base commit, `tools/gate.sh` runs only the steps of the languages that the change touches (`tools/gate_scope.py`); the merge gate runs every step as before.
- With the feature `simd` on x86-64, the batch functions use the scalar kernel, because no AVX2 kernel was faster at 1000 elements. Results are unchanged. See `docs/benchmarks.md`.
- Pages: Kotlin, PHP, Swift and Visual Basic have a page that says the package is in preparation; the Languages line links to them.
- C: the shared library now records its short name (`libricemath_interp_capi.so` on Linux, `@rpath/libricemath_interp_capi.dylib` on macOS), not the folder of the build machine, so a program linked with it starts on another computer.
- C: the smoke test helpers are named `all_finite` and `all_finite_f32`, so they no longer clash with `finite` from macOS math.h; the gate compiles the smoke program with `int finite(double);` declared (no change of result).
- Ada: the gate now finds gnatcheck in `$HOME/.local/opt/gnatcheck/gate-bin`; `ada/gnatcheck.rules` uses the four rules with names that gnatcheck knows; two subprograms above complexity 20 are split into private helpers (no change of result).

- Licences: NOTICE has the licence text of each crate that a compiled package contains (the wheel, the npm package and the C archive); the gate checks that it is current (`tools/third_party_notices.py --check`). NOTICE names libm as MIT only. The wheel and the sdist carry LICENSE-MIT, LICENSE-APACHE and NOTICE; the copies in python/ are made by the gate and are not in git.
- CI and gate: the tests of the crate run from the unpacked crate package, as a user gets it, with no python3, node or git; tests that read repository files are left out of the package
- CI: the `gate` workflow runs on push only for `main`, `dev-*`, `release/**` and tags, and on pull requests, so task branches are not gated on GitHub.
- Gate: when the Ada gnatcheck step fails, it prints each `gnatcheck.out` finding (file, line, column and rule text) and removes an older `gnatcheck.out` before the step runs.

### More functions in COBOL (unreleased)

- New in COBOL: test programs that call more functions of the C header (finite-difference weights, uncertainty forms, B-splines, smoothing splines, AAA, grids in 3 and more dimensions, scattered points). Five functions that take `rm_interp_end` by value cannot be called from COBOL; the page says why. A test reads the C header and fails when a function is not there.

### More interpolation functions in Go, Ada and Excel

- New in Go (`LinearValuesSorted`, `CubicValuesSorted`), in Ada (`Batch.Linear_Values_Sorted`, `Batch.Cubic_Values_Sorted`; `aaa_fit`, `bspline_value` and the three smoothing-spline functions are `Aaa.Fit`, `Bspline.Value_At` and `Smoothing.Fit_Lambda`, `Fit_Sse`, `Fit_Gcv`) and in Excel (the uncertainty, covariance, influence-weight, finite-difference, `derivative_sampled` and `noise_gain` functions). Each language test reads the C header and fails when a function is missing.

### More functions in Excel XLL (unreleased)

- New in the Excel XLL add-in: 50 worksheet functions (B-splines, smoothing splines, AAA, finite-difference weights, uncertainty forms, grids in 3 and more dimensions, scattered points, curve values and integrals). A test reads the C header and fails when a function is not there.

### More functions in MATLAB (unreleased)

- New in MATLAB and Octave: 33 functions of the C header (uncertainty forms, finite-difference weights, AAA, n-dimensional grids, scattered points). A test reads the C header and fails when a function is not there.

### More functions in Fortran (unreleased)

- New in Fortran (module `ricemath_interp_more`): the AAA, finite-difference, uncertainty, grid and scattered-point functions of the C header, in double precision. A test reads the C header and fails when a function is not there.

### Tests need only Rust

- `cargo test` now passes on a computer that has only Rust: a test that needs `python3`, `cc` or `git` prints a SKIP line and returns when the program is missing. The gate sets `RICEMATH_REPO_TESTS=1`, so there a missing program is an error.

### More functions in Perl, Java and C# (unreleased)

- New in Perl (module `Math::RiceMath::Interp::Extra`): the AAA, finite-difference, uncertainty, grid and scattered-point functions of the C header. New in Java and C#: `aaaFit` and `aaaEval`. Each language has a test that reads the C header.

### Uncertainty functions in Ada

- New in Ada (package `Ricemath_Interp.Uncertain`): `influence_weights_linear`, `influence_weights_cubic`, `linear_u_cov`, `linear_u_xq`, `covariance_between_linear`, `cubic_u_cov`, `cubic_u_xq`, `covariance_between_cubic`, `pchip_u_xq` and `akima_u_xq`, with a coverage test of the C header. No present function changed.

### More functions in R

- New in R: `aaa_fit`, `aaa_eval`, the finite-difference functions, the functions with an uncertainty (`linear_u`, `cubic_u`, `pchip_u`, `akima_u` and their covariance and `_xq` forms), `derivative_at`, `derivative_sampled`, the grid functions in 3 and more dimensions and the scattered-point functions. A test of the R package now reads the C header and fails when a function is not there.

### AAA rational approximation in Go, Ada, WebAssembly and Excel

- New in Go, Ada, WebAssembly and JavaScript, and Excel (`INTERP.AAA_FIT` and `INTERP.AAA_EVAL`): `aaa_fit` and `aaa_eval` (and `aaa_work_len` where the language needs it) for rational approximation with the AAA method. No present function changed.
### Derivatives and uncertainty in Go, JavaScript, Excel and Ada

- New in Go and WebAssembly/JavaScript (all functions of `fd_weights` and `uncertain`), in the Excel add-in (`INTERP.FD_WEIGHTS`, `INTERP.INTERPOLATE_U`) and in Ada (the weights and derivatives; the uncertainty functions follow). No present function changed.

### Python source package and free-threaded wheels

- New in Python: the workflow builds a source package (not on PyPI yet) and wheels for free-threaded Python 3.14t. No present function changed.

### Rational interpolation in the C library and other languages

- New in C, C#, Java, Python, Perl, R, Fortran, COBOL, MATLAB and Octave, and Excel (`INTERP.FLOATER_HORMANN` and three more): `floater_hormann_weights`, `barycentric_rational_eval`, `barycentric_rational_derivative` and `floater_hormann` for rational interpolation without poles.

- New in Go, Ada, WebAssembly and JavaScript, and the Excel add-in (Office): the four rational interpolation functions.

### C, C#, Java and Python

- New in the C library, C#, Java and Python: grids in 3 and more dimensions (`linear_nd`, `linear_nd_grad`, `linear3`, `nearest_nd`, `tricubic_slopes`, `tricubic`) and scattered points (`rbf_fit`, `rbf_value`, `idw_value`), each with a `float` form. No present function changed.

### Perl and Excel

- New in Perl: `linear_values_sorted` and `cubic_values_sorted` (and `_f32`). New in Excel: `INTERP.LINEAR_VALUES_SORTED` and `INTERP.CUBIC_VALUES_SORTED`. They evaluate many sorted points in one call. R has a user page now.

### C, Java and Python

- New in the C library, Java and Python (ctypes): the functions of `ricemath_interp::fd_weights` and `ricemath_interp::uncertain` (finite-difference weights, derivatives of sampled data and interpolated values with uncertainty), for `double` and `float`. The other languages follow.
- New in C and Python: AAA rational approximation (`rm_interp_aaa_fit`, `rm_interp_aaa_eval`, `rm_interp_aaa_work_len`; Python `aaa_fit`, `aaa_eval`, `aaa_work_len`, and `_f32` forms).

### Go, Ada, WebAssembly and Excel

- New in Go, Ada, WebAssembly (JavaScript) and the Excel add-in: interpolation on grids with 1 to 8 axes and tricubic interpolation in 3 dimensions (`LinearND`, `LinearNDGrad`, `Linear3`, `NearestND`, `TricubicSlopes`, `Tricubic`) and interpolation between scattered points (`RBFFit`, `RBFValue`, `IDWValue`; in JavaScript `linearNd`, `rbfFit` and the like; in Excel `LINEAR_ND`, `RBF_FIT` and the like; wasm calls 17 to 25). Ada has the new error values `Duplicate_Points` and `Ill_Conditioned`. The XLL does not have them yet.

### Rust

- New module `ricemath_interp::uncertain`: interpolated values with the uncertainty of the table points (linear, cubic spline, PCHIP, Akima), influence weights, covariance of two results and an uncertain query point
- New module `ricemath_interp::aaa`: rational approximation of data with the AAA method (`aaa_fit`, `aaa_eval`, `aaa_work_len`). No present function changed.
- New module `ricemath_interp::rational`: Floater-Hormann rational interpolation with no poles on the real line for any increasing points (`floater_hormann_weights`, `barycentric_rational_eval`, `barycentric_rational_derivative`, `floater_hormann`), see `docs/expansion/floater-hormann-rational.md`.
- New module `ricemath_interp::fd_weights`: finite-difference weights on any grid (`fd_weights`, `fd_weights_all_orders`, `fd_stencil_uniform`), derivatives of sampled data with uncertainty (`derivative_sampled`, `derivative_at` and their `_u` forms) and `noise_gain`; see `docs/expansion/finite-difference-weights-rs.md`
- New module `ricemath_interp::bspline`: B-splines of degree 0 to 7 (basis and derivatives, value, derivative, integral, knot insertion, interpolation with not-a-knot, natural and clamped ends, least squares). No present function changed.

- New module `ricemath_interp::smoothing`: cubic smoothing splines for noisy data with weights, with lambda given, a squared-error target, or generalised cross-validation (`smoothing_spline_lambda`, `smoothing_spline_sse`, `smoothing_spline_gcv`); they report lambda, the effective degrees of freedom and the squared error. No present function changed.
- New module `ricemath_interp::ndgrid`: linear interpolation on a rectilinear grid with 1 to 8 axes (`linear_nd`, `linear_nd_grad`, `linear3`), nearest-value lookup (`nearest_nd`) and tricubic interpolation in 3 dimensions (`tricubic_slopes`, `tricubic`), with the gradient and the choice `Outside` for points outside the grid. No present function changed.
- New module `ricemath_interp::scattered`: radial-basis interpolation of scattered points in 1, 2 and 3 dimensions (`rbf_fit`, `rbf_value`, thin-plate, cubic, Gaussian and multiquadric kernels, smoothing value) and inverse-distance weighting (`idw_value`). No present function changed.

### C

- The C release has archives for Windows on ARM64 (`aarch64-pc-windows-msvc`) and for the levels x86-64-v3 and x86-64-v4 on Linux and Windows x86-64. The normal archives stay baseline.

### Go

- New functions for B-splines of degree 0 to 7 (`BsplineInterpolate`, `BsplineValue` and the others) and for smoothing splines (`SmoothingSplineGcv`, `SmoothingSplineSse`, `SmoothingSplineLambda`). No present function changed.

### Ada

- New packages `Ricemath_Interp.Bspline` (B-splines of degree 0 to 7: `Interpolate`, `Value_At` and the others) and `Ricemath_Interp.Smoothing` (smoothing splines: `Fit_Gcv`, `Fit_Sse`, `Fit_Lambda`). No present function changed.

### .NET

- New in C, C#, Java, Python, Perl, MATLAB and Octave, R and Fortran: the B-spline and smoothing-spline functions (`bsplineValue`, `bsplineInterpolate`, `smoothingSplineLambda` and the others), each for `double` and `float`.
- The NuGet package `RiceMath.Interp` holds the C library for linux-x64, linux-arm64, osx-x64, osx-arm64 and win-x64. A tag `v*` publishes it with `.github/workflows/nuget.yml`.

### Ada 0.1.2

- The version is 0.1.2, the same as the Rust crate.
- The gate builds and runs the AUnit tests. It fails when gprbuild or AUnit is missing, and a failed test fails the gate.

## Rust 0.1.2 (2026-12-14)

- New pages. Each function has a section in plain words with its inputs, its result, its errors and an example.
- New feature `simd`, off by default. With it, `linear_values_sorted` and `cubic_values_sorted` use AVX2 (x86-64) or NEON (ARM64) kernels. Each result has the same bits as before. The new module `simd` has `batch_kernel`, which names the kernel in use, and `force_scalar`, a test hook.
- Short pages for the languages that do not have a package yet: `docs/pages/under-construction.md`.
- No change to the other functions or their results.
- JavaScript and TypeScript (npm) 0.1.2: 2026-12-17
- Go 0.1.2: 2026-12-17
- Perl (CPAN) 0.1.2: 2026-12-17
- C library archives 0.1.2: 2026-12-17

## Python 0.1.2 (2026-12-14)

- Plain-language pages for the library and for every function: `docs/pages/functions.md`.
- Short pages for the languages that do not have a package yet: `docs/pages/under-construction.md`.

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
