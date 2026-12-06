# MATLAB and Octave functions

## Status

The `ricemath.interp` functions are not published. There is no Octave Forge or
MATLAB File Exchange upload. One MEX gateway calls the Rust core through the
[C library](c-api.md); the numerical algorithms are not implemented a second time.
The Octave package requires Octave 8.0.0 or later and contains a compiled gateway
for the platform and Octave ABI on which it was built.

## Build with Octave

From the repository root, with Rust, Python 3, Octave and `mkoctfile` installed,
run the same build commands as the gate:

```sh
nice -n 10 cargo build --offline --locked -j 2 --release -p ricemath-interp-capi
mkdir -p target/matlab
CFLAGS="-std=c99 -Wall -Wextra -Werror" mkoctfile --mex \
  -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c \
  target/release/libricemath_interp_capi.a -ldl -lpthread -lm \
  -o target/matlab/ricemath_interp_mex.mex
```

In Octave, still from the repository root:

```matlab
addpath(fullfile(pwd(), 'matlab/src'), fullfile(pwd(), 'matlab/generated'), ...
        fullfile(pwd(), 'target/matlab'));
run('matlab/examples/example.m');
addpath('matlab/pkg');
archive = build_pkg(tempname(), fullfile(pwd(), 'target/matlab/ricemath_interp_mex.mex'));
pkg('install', '-local', archive);
pkg('load', 'ricemath-interp');
```

`build_pkg(out_dir, mex_file)` returns the absolute path of
`ricemath-interp-0.1.0.tar.gz`. It stages the MATLAB sources, generated package
wrappers, supplied MEX file, DESCRIPTION, generated INDEX and both licences
under `out_dir`, removes its staging directory, and leaves the tarball there.
It rejects output directories inside the checkout, including existing symlink
paths into the checkout. Python 3 supplies the generator's `--list` when building; installing
and using the resulting package needs neither Python nor Rust. The installer uses
Octave's usual local prefix and package list unless the caller sets `pkg prefix`
and `pkg local_list`. Use `pkg uninstall -local ricemath-interp` to remove it.

## Build with MATLAB

Build the C static library with the cargo command above. On a Linux MATLAB host,
from the repository root:

```matlab
mex('-R2017b', '-Icapi/include', '-Imatlab/src', '-Imatlab/generated', ...
    'matlab/src/mex_core.c', 'target/release/libricemath_interp_capi.a', ...
    '-ldl', '-lpthread', '-lm', '-outdir', 'target/matlab', ...
    '-output', 'ricemath_interp_mex');
addpath(fullfile(pwd(), 'matlab/src'), fullfile(pwd(), 'matlab/generated'), ...
        fullfile(pwd(), 'target/matlab'));
```

Adapt the static-library filename and system link libraries for other platforms.
The gate does not run MATLAB: no MATLAB licence is available to it. MATLAB
`checkcode` is an owner step (D54). The package builder and `%!test` runner use
Octave; MATLAB users load the checkout paths directly.

## API

All calls below have the prefix `ricemath.interp`. The table writes the complete
MATLAB call so that it can also be searched by name. Each numerical C export has
both the displayed double name and a name with the suffix `_f32` for single.
`version` calls `rm_interp_version` only. The gateway manages lengths, work
buffers, descriptors and C error details; callers do not supply pointers.

| C export (double; also `_f32`) | MATLAB call and arguments | Result fields or value |
|---|---|---|
| `rm_interp_check_grid` | `ricemath.interp.check_grid(x, min_points)` | logical `true` on success |
| `rm_interp_check_values` | `ricemath.interp.check_values(v)` | logical `true` on success |
| `rm_interp_find_interval` | `ricemath.interp.find_interval(x, t)` | zero-based interval index, array shaped like `t` |
| `rm_interp_cubic_spline_slopes` | `ricemath.interp.cubic_spline_slopes(x, y, kind, left, right)` | column of knot slopes |
| `rm_interp_periodic_spline_slopes` | `ricemath.interp.periodic_spline_slopes(x, y)` | column of knot slopes |
| `rm_interp_pchip_slopes` | `ricemath.interp.pchip_slopes(x, y)` | column of knot slopes |
| `rm_interp_akima_slopes` | `ricemath.interp.akima_slopes(x, y)` | column of knot slopes |
| `rm_interp_makima_slopes` | `ricemath.interp.makima_slopes(x, y)` | column of knot slopes |
| `rm_interp_linear_eval` | `ricemath.interp.linear_eval(x, y, t, extrapolate)` | struct with `value`, `derivative` arrays |
| `rm_interp_cubic_eval` | `ricemath.interp.cubic_eval(x, y, d, t, extrapolate)` | struct with `value`, `first_derivative`, `second_derivative` arrays |
| `rm_interp_linear_integral` | `ricemath.interp.linear_integral(x, y, a, b, extrapolate)` | integral array |
| `rm_interp_cubic_integral` | `ricemath.interp.cubic_integral(x, y, d, a, b, extrapolate)` | integral array |
| `rm_interp_linear_values_sorted` | `ricemath.interp.linear_values_sorted(x, y, t, extrapolate)` | column of values |
| `rm_interp_cubic_values_sorted` | `ricemath.interp.cubic_values_sorted(x, y, d, t, extrapolate)` | column of values |
| `rm_interp_bilinear` | `ricemath.interp.bilinear(x, y, z, px, py, extrapolate)` | struct with `value`, `dz_dx`, `dz_dy` arrays |
| `rm_interp_bicubic_slopes` | `ricemath.interp.bicubic_slopes(x, y, z)` | column of row-major `zx`, `zy`, `zxy` blocks |
| `rm_interp_bicubic` | `ricemath.interp.bicubic(x, y, z, slopes, px, py, extrapolate)` | struct with `value`, `dz_dx`, `dz_dy` arrays |
| `rm_interp_version` | `ricemath.interp.version()` | core version string |

The C-only status and kind name helpers are represented through error structs;
they have no separate MATLAB functions. `ricemath_interp_call` is the internal
wrapper helper and `ricemath_interp_mex` is the gateway.

Inputs must be real, full floating-point arrays (logical inputs are also accepted).
Integer, complex, sparse and text inputs raise an error. If any argument is
`single`, the wrapper selects the f32 C export and returns single numeric results;
otherwise it uses double. Validation results remain logical, and error details
retain their own types. The same names serve both precisions.

`x`, `y`, `d` and `slopes` are vectors except that grid `z` must be an
`numel(x)`-by-`numel(y)` matrix with `z(i,j)` at `(x(i),y(j))`. Wrappers transpose
`z` for the C row-major layout. Bicubic slopes remain in the opaque column layout
returned by `bicubic_slopes`; pass them back unchanged. Grids must be finite and
strictly increasing, with at least two points (three for periodic splines).
Periodic endpoint values must match exactly; queries do not wrap.

Spline `kind` is 0 for not-a-knot, 1 for natural, 2 for clamped first derivatives,
or 3 for specified second derivatives. Supply scalar `left` and `right` in all
four cases (zero is suitable for the unused values of kinds 0 and 1).
`extrapolate` is optional and defaults to 0 (error outside); 1 evaluates the end
piece. Scalar query arguments broadcast against arrays of matching size:
`t` determines evaluation shape, while `a,b` or `px,py` share the first nonscalar
argument's shape. The structs are scalar structs containing arrays. Sorted batch
queries must be nondecreasing vectors; batch and slope results are columns.
Use consistent physical units; the binding does not convert them.

With one output, `out = ricemath.interp.linear_eval(x,y,t)` throws on failure
with the Rust Display message. Identifiers have the prefix `ricemath:interp:`
and a kind from `too_few_points`, `not_increasing`, `not_finite`,
`length_mismatch`, `buffer_too_short`, `invalid_input`, `outside_grid`,
`out_of_range`, `null_pointer`, `panic`, or `unknown_error`.

With two outputs, `[out,err] = ricemath.interp.linear_eval(x,y,t)` returns
`err = []` on success. A C failure returns `out = []` and an error struct with
`status`, `code` (the complete C code), `kind_name`, `message`, `set`, `field`, and
`reason`. Optional fields `expected`, `found`, `index` are uint64 counts or
zero-based indices; `expected_value`, `found_value` are double values. A field
is present only when its bit in `set` is set. See [C error details](c-api.md#error-details)
for masks and code encoding. Argument type, shape and gateway validation errors
still throw in the two-output form. `version` supports both output forms too.

## Bits

The gateway calls the same compiled Rust core as the C library. Double results
keep the Rust f64 bits; single inputs are rounded to f32 for the C call and
results return as single with the Rust f32 bits. The fixture replay checks both
precisions, codes, detail fields, messages and bits against the native trace.
It does not infer expected values by calling the binding itself.

## Lint and tests

Run `nice -n 10 tools/gate.sh` from the checkout. Its MATLAB steps check:

- Generated files against the C header with `python3 -I tools/matlab/gen_mex.py --check`.
- `mh_style matlab`, `mh_lint matlab`, and `mh_metric --ci matlab` (MISS_HIT).
- Gateway C lint with strict GCC warnings and analyzer, clang-tidy and cppcheck.
- The MEX build and `matlab/tests/run_tests.m`, including the native fixture
  replay, array shapes, both error forms, documentation and package installation.

A lint exception must be `% mh:ignore_style -- <reason>` or
`%| pragma Justify(mh_metric, "<metric>", "<reason>");`. Generated files come
from the generator; do not edit them by hand.

The documentation test captures the example with `evalc`, compares every output
line, reports the first differing line, checks the script block exactly, and
checks every name from `--list`. The package test builds and installs into a
temporary prefix and package list in an isolated Octave process, loads the
package without checkout binding paths, makes a call, then uninstalls. An
`onCleanup` handler removes the temporary folders even if a check fails.
The new tests run in under one minute.

## Example

Run [matlab/examples/example.m](../matlab/examples/example.m) after adding the
checkout paths or loading the package. The script is reproduced verbatim below.

```matlab
% Example calls through the MATLAB/Octave MEX binding.
% Copyright (c) 2026 Kevin J. Rice
x = [0 1 2 4];
y = [0 2 1 5];
d = ricemath.interp.cubic_spline_slopes(x, y, 0, 0, 0);
fprintf('spline slopes: %.12g %.12g %.12g %.12g\n', d);
r = ricemath.interp.cubic_eval(x, y, d, 3);
fprintf('cubic value, d1, d2: %.12g %.12g %.12g\n', ...
        r.value, r.first_derivative, r.second_derivative);
d = ricemath.interp.pchip_slopes(single(x), single(y));
fprintf('pchip single slopes: %.12g %.12g %.12g %.12g\n', d);
v = ricemath.interp.linear_values_sorted(x, y, [1 3 4]);
fprintf('linear values: %.12g %.12g %.12g\n', v);
r = ricemath.interp.bilinear([0 2], [0 3], [0 9; -2 7], 0.5, 1.5);
fprintf('bilinear value, dx, dy: %.12g %.12g %.12g\n', r.value, r.dz_dx, r.dz_dy);
[~, err] = ricemath.interp.linear_eval(x, y, -1);
fprintf('outside: code=%.12g %s\n', err.code, err.kind_name);
```

<!-- expected output of matlab/examples/example.m -->
```text
spline slopes: 4.75 -0.125 -1.25 7.75
cubic value, d1, d2: 0.75 1.375 4.5
pchip single slopes: 3.5 0 0 4
linear values: 2 3 5
bilinear value, dx, dy: 4 -1 3
outside: code=7 outside_grid
```
