SVERIF definitions of done, written from the inputs only, 2026-12-06, base 57727c4

## Input limits

Read: PLAN.md (scope, design points I1 to I14, input rules R1 to R7, rows), the spec file names and the fields
`name`, `status`, `signature`, `formulas`, `citations` of spec/, PROVENANCE.md, the `pub use` lines of src/lib.rs,
the C header declarations, the exported names of go/, go/cgo/, python/ricemath_interp/ (the `.pyi` stub) and wasm/.
Not read: function bodies in src/, tests/, capi/tests/, go/*_test.go, python tests, tools/oracle/. No test was run.
The upstream sources (scipy 1.16.3, mpmath 1.3.0, numpy 2.3.5) were not looked up on this machine and no download
was tried. SKIPPED: upstream module listing. The upstream names come from PLAN.md I8, I10, I12 and PROVENANCE.md:
`CubicSpline`, `CubicHermiteSpline`, `PchipInterpolator`, `Akima1DInterpolator`, `RectBivariateSpline`,
`RegularGridInterpolator`, `interp1d`-style linear. SVERIF-2 must list the public names of `scipy.interpolate`
and place each in scope or in the PLAN.md "Later, not in 0.1" list. Statements use "SVERIF-2" for the later check.
No reference value is typed here: every value comes from the oracle (route O), mpmath (S) or scipy (X) at check time.

Scope function list (PLAN.md lines 12 to 19): `Linear`, `PiecewiseCubic`, `cubic_spline_slopes`,
`periodic_spline_slopes`, `pchip_slopes`, `akima_slopes`, `makima_slopes`, `cubic_values_sorted`,
`linear_values_sorted`, `Extrapolate`, `EndCondition`, `bilinear`, `bicubic_slopes`, `bicubic`, plus the helpers
`check_grid`, `check_values`, `find_interval`, `Error`, `Float`.

## D1 Scope complete

| id | statement | input | check |
|---|---|---|---|
| D1.1 | Each of the 14 scope items above is exported at the crate root with `pub use` and exists. | PLAN.md:12-19; src/lib.rs:97-111 | `grep -n 'pub use' src/lib.rs`, compare to the list |
| D1.2 | `Error`, `Float`, `check_grid`, `check_values`, `find_interval` are exported at the crate root. | PLAN.md:44,46; src/lib.rs:97-107 | same grep |
| D1.3 | Each of the 17 spec files has `status: implemented`; none has `status: planned`. | spec/*.yaml `status` | `grep -L 'status: implemented' spec/*.yaml` prints nothing |
| D1.4 | The signature of each spec equals the `pub fn` or type in the source, for the generic `T: Float`. | spec `signature` | `grep -n 'pub fn' src/*.rs`, compare line by line |
| D1.5 | Each slope and grid function works for `f32` and `f64`: a call with each type compiles. | PLAN.md:10 | compile a probe with both types for all 14 items |
| D1.6 | No `todo!`, `unimplemented!`, `panic!("not implemented")` or stub error remains in src/. | PLAN.md:57 (I14) | `grep -rn 'todo!\|unimplemented!' src/` prints nothing |
| D1.7 | `crate::error::all_finite` has no leftover `allow(dead_code)` attribute. | PLAN.md:57 (I14) | `grep -n 'dead_code' src/error.rs` |
| D1.8 | `Float` is sealed and has only `f32` and `f64` as implementors; it has the constants `ZERO ONE TWO THREE HALF EPSILON MIN_POSITIVE MAX MANTISSA_DIGITS` and the methods `from_f64 from_u32 to_f64 abs sqrt mul_add is_nan is_finite`. | PLAN.md:44 (I1) | a probe that names each; a probe that implements `Float` for another type fails to compile |
| D1.9 | `Error` has the 8 variants `TooFewPoints NotIncreasing NotFinite LengthMismatch BufferTooShort InvalidInput OutsideGrid OutOfRange`, is `#[non_exhaustive]`, `Copy`, `Eq`, `Display` and `core::error::Error`. | PLAN.md:46 (I3) | probe: construct, copy, compare, print each variant |
| D1.10 | `PiecewiseCubic` offers value, first derivative, second derivative, definite integral and `eval`. | PLAN.md:12-13, 49 | list the `pub fn` of `PiecewiseCubic` |
| D1.11 | `Linear` offers value and definite integral. | PLAN.md:12 | list the `pub fn` of `Linear` |
| D1.12 | `EndCondition` has the variants not-a-knot, natural, clamped and second-derivative-given. | PLAN.md:13-14; spec/end_condition.yaml | `grep -n 'enum EndCondition' -A8 src/spline.rs` |
| D1.13 | `Extrapolate` has `Error` (the default) and `EndPiece`. | PLAN.md:17 | `Extrapolate::default()` equals `Extrapolate::Error` |
| D1.14 | The crate is `no_std` with default feature `std`, has no allocation, no unsafe code, no dependency on another ricemath crate, `publish = false`. | PLAN.md:21-23 | `grep -n 'forbid(unsafe_code)\|no_std' src/lib.rs`; `cargo tree`; `grep publish Cargo.toml`; build with `--no-default-features` |
| D1.15 | The licence is `MIT OR Apache-2.0` and the holder is Kevin J. Rice. | PLAN.md:21 | `grep -n license Cargo.toml`; read LICENSE files |
| D1.16 | Every public function of the upstream interpolation module is in scope or in the "Later, not in 0.1" list (B-splines, smoothing splines, N-D above 2, scattered data, monotone 2-D, 2-D integrals, inverse problem, SIMD, other languages). Any name in neither goes in the SVERIF-2 report. | PLAN.md:34-38; PROVENANCE.md | list `scipy.interpolate` public names (route X, if scipy is present, else say SKIPPED) and map each |
| D1.17 | Each name in the "Later" list has no function in the crate (no silent partial item). | PLAN.md:34-38 | `grep -n 'pub fn' src/*.rs` for B-spline, RBF, smoothing names: none |
| D1.18 | The README item table lists every scope item and says the same status as the spec. | PLAN.md:84 | read README table against spec/ |

## D2 Formula correct

SVERIF-2 draws fresh points not in tests/fixtures/ with `tools/oracle` (route O, exact rationals; route S where the
oracle has it) and with scipy (route X) where present. The tolerance is `k eps scale` of PLAN.md I13 (k a power of
two, at least 64); no wider.

| id | statement | input | check |
|---|---|---|---|
| D2.1 | `Linear` value at fresh points equals the secant line through the two knots of the piece (O). | spec/linear.yaml `formulas` | 200 fresh points, f64 and f32 |
| D2.2 | `Linear` integral over `[a, b]` equals the exact integral of the broken line (O), for `a < b`, `a == b` and `a > b` (sign change). | spec/linear.yaml | fresh `(a, b)` pairs |
| D2.3 | `PiecewiseCubic` value, d1 and d2 equal the Hermite cubic with the given slopes by the local form `y_i + u (d_i + u (c2 + u c3))` (O). | PLAN.md:49 (I6); spec/piecewise_cubic.yaml | fresh points, both outside rules |
| D2.4 | `PiecewiseCubic` integral of a whole piece equals `h (y_i + y_(i+1))/2 + h h (d_i - d_(i+1))/12`, and of a part the exact antiderivative difference (O). | PLAN.md:49 | fresh `(a, b)` |
| D2.5 | `cubic_spline_slopes` not-a-knot slopes equal the dense solution of the C2 and not-a-knot equations (O) and `CubicSpline` (X). | PLAN.md:50 (I7); spec | fresh grids of 4 to 12 points |
| D2.6 | `cubic_spline_slopes` natural, clamped and second-derivative-given slopes equal the dense solution (O) and `CubicSpline(bc_type=...)` (X). | PLAN.md:13-14 | fresh grids, fresh end values |
| D2.7 | `periodic_spline_slopes` equals the dense periodic system (O) and `CubicSpline(bc_type='periodic')` (X). | PLAN.md:50 | fresh grids of 3 to 12 points with `y_0 == y_(n-1)` |
| D2.8 | `pchip_slopes` equals the formula of spec/pchip_slopes.yaml (interior weighted harmonic mean, three-point end rule with both limits) (O) and `PchipInterpolator` (X). | PLAN.md:51 (I8) | fresh grids and fresh sign patterns |
| D2.9 | `akima_slopes` equals the Akima 1970 weights of spec/akima_slopes.yaml (O) and `Akima1DInterpolator` (X) where the scipy rule agrees (no pair with `w1 + w2` near 0). | PLAN.md:52 (I9) | fresh grids of 5 to 12 points |
| D2.10 | `makima_slopes` equals the makima weights of spec/makima_slopes.yaml (O) and `Akima1DInterpolator(method='makima')` (X). | PLAN.md:52 | fresh grids |
| D2.11 | `cubic_values_sorted` and `linear_values_sorted` give, for each sorted point, the same bits as one call of the single-point function. | PLAN.md:31 | sorted fresh points, compare bit patterns |
| D2.12 | `bilinear` returns `[value, dz/dx, dz/dy]` equal to the closed form of spec/bilinear.yaml (O) and `RegularGridInterpolator(method='linear')` for the value (X). | PLAN.md:53 (I10) | fresh grids and points |
| D2.13 | `bicubic_slopes` equals the nested 1-D not-a-knot splines `zx zy zxy` (S) and `bicubic` equals `RectBivariateSpline(kx=3, ky=3, s=0)` (X). | PLAN.md:53 | fresh grids of 4 or more points per axis |
| D2.14 | `find_interval` returns `i` with `x_i <= t < x_(i+1)`, the last piece for `t >= x_(n-1)` and the first for `t < x_0`. | PLAN.md:48 (I5) | property over fresh grids and points, against a linear scan |
| D2.15 | f32 results equal the f32 oracle within `k eps scale`, where the inputs are rounded to f32 first. | PLAN.md:56 (I13) | fresh f32 points |
| D2.16 | The two-point case of every slope function gives the line slope; three points of not-a-knot give the parabola. | PLAN.md:50, 51 | fresh 2- and 3-point inputs |

## D3 Edges

| id | statement | input | check |
|---|---|---|---|
| D3.1 | A grid with fewer than 2 points (periodic: 3; 2-D: 2 per axis) gives `TooFewPoints` with the name `x` or `y`, `count`, `needed`. | PLAN.md:63 (R1) | each of the 14 scope items with 0, 1 and 2 points |
| D3.2 | A repeated or decreasing knot gives `NotIncreasing` with the first bad index. | PLAN.md:64 (R2) | each item, bad index 1 and last |
| D3.3 | A NaN or infinite knot gives `NotFinite` with its index (the finite check comes before the order check at that index). | PLAN.md:47 (I4), 64 | each item, NaN, +inf, -inf |
| D3.4 | A NaN or infinite `y`, `z` or given slope gives `NotFinite` with its index; a wrong length gives `LengthMismatch`. | PLAN.md:65 (R3) | each item, both variants |
| D3.5 | The order of the checks is grid, values, given slopes or end values, output length, work length, method. With two bad inputs the first in that order names the error. | PLAN.md:47 (I4) | pairs of bad inputs for each item |
| D3.6 | A non-finite end value of `Clamped` or `SecondDerivative` gives `InvalidInput` with name `end`. | PLAN.md:66 (R4) | NaN and inf, both ends |
| D3.7 | Periodic with `y_0 != y_(n-1)` by one ulp gives `InvalidInput` with name `y`. | PLAN.md:67 (R5) | one-ulp neighbours |
| D3.8 | A short output slice gives `LengthMismatch` (`d`, `slopes`, `out`); a short work slice gives `BufferTooShort` (spline `n`, periodic `2 n`, bicubic `3 max(nx, ny)`). The work length at the bound passes, one less fails. | PLAN.md:45, 68 (I2, R6) | each bound and bound minus 1 |
| D3.9 | A NaN or infinite point `t`, `a`, `b` or `p` gives `InvalidInput` with the name `t`, `a`, `b` or `p`, also with `EndPiece`. | PLAN.md:48, 69 | each evaluation function |
| D3.10 | With `Extrapolate::Error` a point outside `[x_0, x_(n-1)]` gives `OutsideGrid`; both end knots themselves are accepted. | PLAN.md:48 (I5) | `x_0`, `x_(n-1)`, and one ulp outside each |
| D3.11 | With `EndPiece` the end polynomial continues: value, d1, d2 outside equal the end cubic (O). | PLAN.md:48 | points far outside, both sides |
| D3.12 | The periodic spline continues its end piece outside the grid, not periodically, and this is stated in its doc. | PLAN.md:48 | point outside; read doc |
| D3.13 | An interior knot belongs to the piece on its right: d2 at an interior knot is the right piece's value. | PLAN.md:48 (I5) | evaluate d2 at each interior knot of a fresh grid |
| D3.14 | The integral limits `a`, `b` outside the grid follow the same outside rule; `a == b` gives 0. | PLAN.md:48-49 | each rule |
| D3.15 | Inputs of 0, negative values, subnormal values and the largest finite value (`T::MAX`) in `y` and `x` give either the correct result or `OutOfRange`, never NaN, never a panic. | PLAN.md:54 (I11) | table of those values for all 14 items, f32 and f64 |
| D3.16 | A computed slope that is not finite gives `OutOfRange` with name `d` (bicubic: `slopes`); a result that is not finite gives `OutOfRange` with name `value`. | PLAN.md:54 (I11) | f32 values near 1e36 on a step near 1e-5 |
| D3.17 | A case that is finite in f64 and overflows in f32 gives `OutOfRange` in f32 and the right value in f64. | PLAN.md:54 | the same input in both types |
| D3.18 | The not-a-knot end rows and the Akima weights do not overflow in f32 where a scaled form avoids it (the two named forms of I7 and I9). | PLAN.md:50, 52 | f32 inputs with large secants |
| D3.19 | Akima with `w1 + w2 == 0` exactly gives the mean of the two secants (the crate's rule; scipy's relative threshold differs, a doc note). | PLAN.md:52 (I9) | a constant-run input |
| D3.20 | PCHIP gives slope 0 where adjacent secants change sign or one is 0, and applies both end limits (0 and `3 m_0`). | PLAN.md:51 (I8) | fresh sign patterns |
| D3.21 | Subnormal spacing: a grid step near `MIN_POSITIVE` gives a correct result or `OutOfRange`, not a wrong finite value. | PLAN.md:54 | step `MIN_POSITIVE` and `MIN_POSITIVE / 4` |
| D3.22 | Each of the 8 `Error` variants is reachable from a public call. | PLAN.md:46 | one call per variant, listed in the SVERIF-2 report |
| D3.23 | A very large grid (more than 100000 points) runs without a panic and without a stack overflow. | PLAN.md:45 (no allocation) | one call per slope function |

## D4 Properties

| id | statement | input | check |
|---|---|---|---|
| D4.1 | Interpolation: every cubic and linear curve passes through `(x_i, y_i)` for all `i`. | spec formulas | value at each knot, within the tolerance |
| D4.2 | Reproduction: a linear `y` gives slopes equal to its slope for every slope method; a quadratic gives the exact slopes for not-a-knot with 3 or more points. | PLAN.md:50 | fresh coefficients |
| D4.3 | C2 continuity: for the four spline end conditions, d1 and d2 agree from the left and right at each interior knot (within the tolerance). | PLAN.md:50 | one-ulp neighbours of each knot |
| D4.4 | End conditions: natural gives d2 = 0 at both ends; clamped gives d1 equal to the given values; second-derivative-given gives d2 equal to the given values. | PLAN.md:13-14 | fresh end values |
| D4.5 | Periodic: `d_0 == d_(n-1)` and d2 equal at the two ends. | PLAN.md:50 | fresh periodic data |
| D4.6 | PCHIP is monotone: if `y` is non-decreasing (non-increasing) the curve is non-decreasing (non-increasing) on each piece. | PLAN.md:51 | dense sampling over fresh monotone data |
| D4.7 | PCHIP does not overshoot: each piece's values lie between `y_i` and `y_(i+1)`. | PLAN.md:51 | dense sampling |
| D4.8 | Locality: Akima and makima slope `d_i` depends only on `y` within 2 knots; a change of a far `y` does not change `d_i` (equal bits). | PLAN.md:52 | perturb a far value |
| D4.9 | Integral additivity: `integral(a, c) = integral(a, b) + integral(b, c)` and `integral(b, a) = -integral(a, b)`. | PLAN.md:49 | fresh triples, within the tolerance |
| D4.10 | The integral of the derivative gives the value difference: `integral of d1 over [a, b] = value(b) - value(a)` (on the Hermite cubic, by exact quadrature in route S). | PLAN.md:49 | fresh pairs |
| D4.11 | Translation: shifting `x` by a constant and `t` by the same constant leaves values, d1, d2 unchanged within the tolerance; adding a constant to `y` shifts values only. | PLAN.md:49 (I6 local form) | fresh shifts |
| D4.12 | Scaling: `y -> c y` scales the slopes, values and integrals by `c` for every slope method (spline, PCHIP, Akima, makima), within the tolerance. | formulas of spec/ | fresh `c` |
| D4.13 | Reflection: reversing the grid (`x -> -x`, reversed order) gives mirrored slopes with the sign of `d` flipped, for the symmetric methods (spline, PCHIP interior, makima). | formulas | fresh data |
| D4.14 | Bilinear and bicubic give the node value at each node; bilinear gradient is the closed form; bicubic gradient matches the derivative of the value by central difference at the oracle's precision. | PLAN.md:53 | each node, fresh points |
| D4.15 | A 2-D function that is constant in `y` gives the same value and `dz/dx` as the 1-D method along `x` (bilinear against `Linear`; bicubic against the not-a-knot cubic), and `dz/dy = 0`. | PLAN.md:53 | fresh data |
| D4.16 | Swapping the axes (`x <-> y`, `z` transposed) swaps the first two outputs of the gradient and keeps the value. | PLAN.md:53 (I10 row-major) | fresh data |
| D4.17 | The batch functions give the same result for any chunking of the sorted points; unsorted points are rejected or documented. | PLAN.md:31 | split the input in 2 and 3 parts |
| D4.18 | Determinism: two calls with the same input give equal bits; no global state. | PLAN.md:45 | repeat 3 times; threads in the C test |

## D5 Bindings agree

Check only the binding surfaces present on the base. A function an open binding row will add is not a finding.

| id | statement | input | check |
|---|---|---|---|
| D5.1 | C (`capi/include/ricemath_interp.h`) has the f64 functions `rm_interp_{cubic_spline_slopes, periodic_spline_slopes, pchip_slopes, akima_slopes, makima_slopes, check_grid, check_values, find_interval, linear_eval, linear_integral, cubic_eval, cubic_integral, linear_values_sorted, cubic_values_sorted, bilinear, bicubic_slopes, bicubic}`. | header lines 120-203 | `grep -n 'rm_interp_' header`, compare with the Rust list |
| D5.2 | C has the same 17 functions with the suffix `_f32` for `float`. | header lines 131-203 | same grep |
| D5.3 | C has `rm_interp_error_kind`, `rm_interp_error_kind_name`, `rm_interp_status_name`, `rm_interp_version`; every status code of the header maps to one `Error` variant and the null pointer and panic codes exist. | header lines 175-178 | call each code, read the name |
| D5.4 | The C error detail (`rm_interp_error_detail`) carries name, index, count/needed/expected/got for each variant that has them. | header line 67 | one call per variant |
| D5.5 | Every Rust public function of the scope has a C function (the Rust names `new` for `Linear` and `PiecewiseCubic` map to `linear_*` and `cubic_*`). | PLAN.md:85 | table Rust name to C name in the report |
| D5.6 | Go pure (`go/`) exports `AkimaSlopes MakimaSlopes BicubicSlopes Bicubic Bilinear NewPiecewiseCubic CheckGrid CheckValues FindInterval NewLinear PchipSlopes PeriodicSplineSlopes CubicSplineSlopes NotAKnot Natural Clamped SecondDerivative`, with the batch and the value, derivative and integral methods on the two curve types. | go/*.go `func [A-Z]` | `grep -n '^func [A-Z]' go/*.go` |
| D5.7 | Go pure maps each of the 8 `Error` variants to a Go error value or type (go/errors.go). | go/errors.go | one call per variant, `errors.As` |
| D5.8 | Go cgo (`go/cgo/`) exports the f64 and `F32` forms of `CheckGrid CheckValues FindInterval CubicSplineSlopes PeriodicSplineSlopes PchipSlopes AkimaSlopes MakimaSlopes Bilinear Bicubic BicubicSlopes NewLinear NewPiecewiseCubic`. | go/cgo/interpcgo.go:250-401 | `grep -n '^func [A-Z]'` |
| D5.9 | Go cgo maps every C status to the same Go error as the pure Go binding. | go/cgo | one call per variant, compare with D5.7 |
| D5.10 | Python ctypes (`python/ricemath_interp`) exposes `check_grid check_values find_interval akima_slopes makima_slopes pchip_slopes periodic_spline_slopes cubic_spline_slopes bilinear bicubic_slopes bicubic linear_eval linear_integral cubic_eval cubic_integral linear_values_sorted cubic_values_sorted` and the `_f32` forms of each. | `__init__.pyi:53-126` | `grep -n '^def ' __init__.pyi` |
| D5.11 | Python has the exception classes `TooFewPointsError NotIncreasingError NotFiniteError LengthMismatchError BufferTooShortError InvalidInputError OutsideGridError OutOfRangeError NullPointerError PanicError UnknownError` below `InterpError`, one for each status. | `__init__.pyi:7-32` | one call per variant |
| D5.12 | wasm (`wasm/src/lib.rs`, `wasm/js/interp.js`, `interp.d.ts`) exposes the same functions as C (D5.1, D5.2) through a plain C ABI and the JavaScript wrapper has `load`, `STATUS` and `InterpError`. | wasm/js/interp.js:2-65 | `grep -n 'rm_interp_\|export' wasm/js/interp.js`; the `.d.ts` has a type for each function |
| D5.13 | The wasm wrapper maps each status to `InterpError` with the same kind name as C. | wasm/js | one call per variant under Node |
| D5.14 | Each binding replays every row of tests/fixtures/ for f64 and f32 within the same route tolerance `k eps scale` as Rust (equal bits where the doc says equal bits). | PLAN.md:85-87 | run each binding's replay command; SVERIF-2 does not edit them |
| D5.15 | For a fresh point set (D2), C, Go, Python and wasm return the same bits as Rust (they call the same code). | PLAN.md:86-87 | one fresh vector through each binding |
| D5.16 | A null pointer, a zero length and a length of the C ABI that does not match are reported as a status, not as a crash, in C, Go cgo, Python and wasm. | header; PLAN.md:85 | probe each |
| D5.17 | The pyo3 or SIMD bindings, if absent on the base, are not a finding; each binding present has a doc file in docs/ (c-api, wasm, go, python). | docs/ | `ls docs/` |
| D5.18 | The C library is thread safe: a run with threads gives equal bits. | PLAN.md:85, 87 | the thread test of capi |
| D5.19 | Binding versions equal the crate version (`rm_interp_version`). | header line 178 | compare strings |

## D6 Docs

| id | statement | input | check |
|---|---|---|---|
| D6.1 | `RUSTDOCFLAGS='-D missing_docs -D rustdoc::broken_intra_doc_links' cargo doc --no-deps` passes. | PLAN.md:57 | the command |
| D6.2 | Every public item (14 scope items, 5 helpers, each public method) states its units, valid range, error list and citation. | owner rule D6 | read each doc, table in the report |
| D6.3 | Every public item has a doc example that compiles and runs (`cargo test --doc` passes). | owner rule D6 | the command |
| D6.4 | The doc of each function says which f32 rule it uses (D45): published f64 coefficients compute in f64 and round once; general algorithms use the caller's number type. | owner decision D45 | read each doc; a function that says nothing is a finding |
| D6.5 | Each citation in a spec has a source, a locator that was read or the word `missing`, and `read: none` where not read; no locator is invented. | spec `citations`; PROVENANCE.md | read the fields |
| D6.6 | The doc of `periodic_spline_slopes` states the outside rule that differs from scipy; the doc of `akima_slopes` states the `w1 + w2 = 0` rule; the doc of `bicubic` states the difference from `RegularGridInterpolator(method='cubic')`. | PLAN.md:48, 52, 53 | read the three docs |
| D6.7 | The 2-D layout `z[i * ny + j]` is stated in `bilinear`, `bicubic_slopes` and `bicubic`, and in each binding doc. | PLAN.md:53 | read |
| D6.8 | The work-slice lengths of D3.8 are stated in the doc of each function that needs one. | PLAN.md:45 | read |
| D6.9 | docs/validation-report.json lists every scope item and its checks; its numbers come from `examples/validation_report.rs`. | PLAN.md:83 | run the example, compare |
| D6.10 | README, CHANGELOG, PLAN status and Cargo version agree on 0.1.0 and on the item list. | PLAN.md:84 | read four files |
| D6.11 | Docs, comments and code name no build machine, no development branch and no absolute machine path. | owner rule | grep the tracked files for an absolute home-folder path: none found |

## D7 Tests mean what they say

| id | statement | input | check |
|---|---|---|---|
| D7.1 | Each file in tests/fixtures/ is in MANIFEST with a hash; the hash matches. | tests/fixtures/MANIFEST | `tools/gate.sh` step, `sha256sum` |
| D7.2 | The fixtures come from `tools/oracle/gen_fixtures.py` (header line names it), not from the crate; the generator imports nothing from the crate. | PLAN.md:55 (I12) | read the header; `grep -n 'ricemath' tools/oracle/*.py` |
| D7.3 | Regenerating the fixtures with the generator gives the same files. | PLAN.md:55 | run the generator into a scratch folder, `diff` |
| D7.4 | No tolerance factor `k` in tests is below 64 or above 8192, and none is wider than the factor of its fixture row. | PLAN.md:56 (I13) | `grep -rn 'k\b\|tol' tests/common/mod.rs` and read |
| D7.5 | No test has `#[ignore]` without a reason string. | owner rule | `grep -rn '#\[ignore' tests/ src/` |
| D7.6 | Each test file checks the properties of D4 that its spec names, and each error row checks the variant and the name and index. | PLAN.md:55 (route P) | read the test names against D4 and D3 |
| D7.7 | Mutants: the surviving mutants listed in docs/mutants/ are each justified; the count is at the stated bar. | docs/mutants/ | read the list; do not run |
| D7.8 | The 2,342 route X checks and the 49 skipped rows are counted in the generator output, not typed. | PLAN.md:54-55 | run the generator, read the count |
| D7.9 | A deliberate change of one constant in a slope function (one mutation) makes at least one fixture test fail. | D7.7 | one hand mutation per slope function in a scratch copy |
| D7.10 | Each test of a binding uses the same fixtures files, not a copy. | PLAN.md:85-87 | `grep -rn 'fixtures' capi go python wasm` |
| D7.11 | `tools/gate.sh` exits 0 and its last line is `GATE GREEN`. | AGENTS.md | run with run-local temporary and cache folders |
