# WebAssembly module and JavaScript wrapper

The `wasm/` crate exposes a plain C ABI for JavaScript users through WebAssembly linear memory.
It builds with cargo and `wasm32-unknown-unknown`, with no imports, wasm-bindgen, wasm-pack or npm.

## Status

| Part | Content | Status |
|---|---|---|
| 1 | crate `wasm/`, call exports, grid checks and curves | done |
| 2 | slope routines, batch, 2-D grids | done |
| 3 | JavaScript wrapper `wasm/js/` with types | done |
| 4 | gate step: build, types check, fixture replay under Node with equal bits | done |
| 5 | document, Node example, README | done |
| 6 | grids in 3 and more dimensions, scattered points (calls 17 to 25) | done |

## Install from npm

```sh
npm install @ricemath/interp
```

Use Node 22 or later. The npm page is https://www.npmjs.com/package/@ricemath/interp.

## Build

Add the target once. This is an owner step; the gate does not install it.

```sh
rustup target add wasm32-unknown-unknown
```

Build the module in the repository:

```sh
cargo build --release --target wasm32-unknown-unknown -p ricemath-interp-wasm
```

The output is `target/wasm32-unknown-unknown/release/ricemath_interp_wasm.wasm`.
The build needs no wasm-bindgen, no wasm-pack and no npm.

## Module ABI

Addresses are u32 byte offsets in exported `memory`; counts and function numbers are u32, statuses and rule codes are i32.
All argument and result elements occupy eight bytes (f64, little endian), including single-precision calls.
The f32 call rounds each float argument to f32 before invoking the core and widens results to f64.
Counts must be integers from 0 through 16777216; counts are not rounded to f32.
| Export | Parameters | Result |
|---|---|---|
| `rm_interp_wasm_args` | count | argument address; 0 if count exceeds 16777216 |
| `rm_interp_wasm_call` | function, code | f64 call status |
| `rm_interp_wasm_call_f32` | function, code | f32 call status |
| `rm_interp_wasm_result_ptr` | none | result address |
| `rm_interp_wasm_result_len` | none | result count |
| `rm_interp_wasm_error_ptr` | none | error record address |
| `rm_interp_wasm_function_count` | none | 26 |
| `rm_interp_wasm_function_name` | function | static NUL-terminated name address; 0 above 25 |
| `rm_interp_wasm_status_name` | status | static NUL-terminated status name address |
| `rm_interp_wasm_version` | none | static NUL-terminated core version address |

Call order: allocate arguments with `args(count)`, refresh views of memory, fill the argument list,
then call `call` or `call_f32`. Refresh memory views again after calls that may allocate, and read
results on status 0 or the error record otherwise. Consume results before the next call; argument
addresses remain valid only until the next argument allocation. Do not retain JavaScript views
across memory growth. One instance is for one thread; a Rust panic is a trap. The module allocates
its lists. Success clears the error record; every error empties the result list.

| Error field | Byte offset | Type |
|---|---|---|
| expected | 0 | u64 |
| found | 8 | u64 |
| index | 16 | u64 |
| status | 24 | i32 |
| name | 28 | 20 NUL-terminated bytes |
| reason | 48 | 80 NUL-terminated bytes |

The record is 128 bytes, with these fill rules: required/supplied counts, first invalid index,
argument name and reason as appropriate. Bad calls set status and reason only; unused fields are zero.
Statuses match `capi/`: 0 `ok`, 1 `too_few_points`, 2 `not_increasing`, 3 `not_finite`,
4 `length_mismatch`, 5 `buffer_too_short`, 6 `invalid_input`, 7 `outside_grid`, 8 `out_of_range`,
9 `null_pointer`, 10 `panic`, 11 `unknown_error`; 100 is `bad_call`. Other status names are `unknown`.
A wasm panic traps rather than returning status 10.
| Number | Function | Arguments | Results | `code` |
|---|---|---|---|---|
| 0 | check_grid | min_points, x... | none | not read |
| 1 | check_values | v... | none | not read |
| 2 | find_interval | t, x... | index | not read |
| 3 | linear_eval | t, n, x..., y... | value, d1 | outside rule |
| 4 | linear_integral | a, b, n, x..., y... | integral | outside rule |
| 5 | cubic_eval | t, n, x..., y..., d... | value, d1, d2 | outside rule |
| 6 | cubic_integral | a, b, n, x..., y..., d... | integral | outside rule |
| 7 | cubic_spline_slopes | left, right, n, x..., y... | n slopes | end kind |
| 8 | periodic_spline_slopes | n, x..., y... | n slopes | not read |
| 9 | pchip_slopes | n, x..., y... | n slopes | not read |
| 10 | akima_slopes | n, x..., y... | n slopes | not read |
| 11 | makima_slopes | n, x..., y... | n slopes | not read |
| 12 | linear_values_sorted | n, x..., y..., t... | one value per t | outside rule |
| 13 | cubic_values_sorted | n, x..., y..., d..., t... | one value per t | outside rule |
| 14 | bilinear | px, py, nx, ny, x..., y..., z... | value, dz/dx, dz/dy | outside rule |
| 15 | bicubic_slopes | nx, ny, x..., y..., z... | 3 nx ny slopes | not read |
| 16 | bicubic | px, py, nx, ny, x..., y..., z..., slopes... | value, dz/dx, dz/dy | outside rule |
| 17 | linear_nd | ndim, n1..nN, p1..pN, axis knots..., z... | value | outside rule (0 to 2) |
| 18 | linear_nd_grad | ndim, n1..nN, p1..pN, axis knots..., z... | value, N partials | outside rule (0 to 2) |
| 19 | linear3 | px, py, pw, nx, ny, nw, x..., y..., w..., z... | value, dx, dy, dw | outside rule (0 to 2) |
| 20 | nearest_nd | ndim, n1..nN, p1..pN, axis knots..., z... | value | outside rule (0 to 2) |
| 21 | tricubic_slopes | nx, ny, nw, x..., y..., w..., z... | 7 nx ny nw slopes | not read |
| 22 | tricubic | px, py, pw, nx, ny, nw, x..., y..., w..., z..., slopes... | value, dx, dy, dw | outside rule (0 to 2) |
| 23 | rbf_fit | dim, n, shape, smoothing, points..., y... | condition, then the weights and tail | kernel (0 to 3) |
| 24 | rbf_value | dim, n, shape, p1..pdim, points..., coef... | value | kernel (0 to 3) |
| 25 | idw_value | dim, n, power, p1..pdim, points..., y... | value | not read |

The outside rule is 0 to reject points outside the grid or 1 to extend the end piece.
The end kind is 0 for not-a-knot, 1 for natural, 2 for clamped first derivatives,
or 3 for given second derivatives; the latter two use left and right.
Other codes give bad_call for calls that read code.

After fixed arguments, each slice except the last takes min(count, remaining values);
the last consumes the remainder. The count is n for 1-D x, y and d; nx for 2-D x,
ny for 2-D y, and nx ny for z when slopes follows. Malformed lengths therefore
reach the core checks. Missing fixed arguments give bad_call. Counts, products,
argument lists, result lists and work lists are limited to 16777216 values;
length arithmetic is checked before allocating results or work. Overflow or an
excessive length gives bad_call. The module allocates n work values for call 7,
2 n for call 8, and 3 max(nx, ny) for call 15. Slopes from call 15 are in the core's
layout: nx ny values of dz/dx, then nx ny of dz/dy, then nx ny mixed derivatives;
z uses index i ny + j for node (x[i], y[j]). Batch errors leave no results.

Calls 17 to 25 (grids in 3 and more dimensions, and scattered points) follow the same packing rule.
`ndim` is 1 to 8; the axis knots of the N axes follow one after the other, and `z` has the last axis
fastest (`z[(i*n2+j)*n3+k]`). The outside rule of calls 17 to 20 and 22 is 0 (reject), 1 (edge)
or 2 (extend the end cell). The kernel of calls 23 and 24 is 0 thin-plate, 1 cubic, 2 Gaussian,
3 multiquadric. A point set has `dim` (1, 2 or 3) numbers per point, `points[i*dim+k]`. Call 23
accepts at most 4096 points and gives the coefficients of `rbf_coef_len` values after the condition
estimate; call 24 reads those coefficients. Call 21 allocates 7 nx ny nw slopes and 3 max(nx, ny, nw)
work values. A repeated point or an ill-conditioned fit gives status 11 (`unknown_error`). The wrapper
names are `linearNd`, `linearNdGrad`, `nearestNd`, `linear3`, `tricubicSlopes`, `tricubic`, `rbfFit`,
`rbfValue` and `idwValue`. `wasm/tests/grids.mjs` replays `tests/ndgrid_data/ndgrid.tsv` and
`tests/scattered_data/scattered.tsv` through them and tests invalid input.

## JavaScript wrapper

`wasm/js/interp.js` is an ES module for Node 22 and browsers. Its exports are the frozen
`STATUS` codes, `InterpError`, and `load`. Hand-written types are in `interp.d.ts`.
The npm package `@ricemath/interp` has no dependencies. `wasm/build-npm.sh` builds the module and
copies `ricemath_interp_wasm.wasm` and the licence files into `wasm/js/` (git-ignored) for `npm pack`.

`await load(source)` accepts an ArrayBuffer, a numeric typed array (including a Node Buffer),
or a WebAssembly.Module. It instantiates with `{}` and returns exactly `version`, `exports`
(the raw instance exports), `functionNames` (the frozen array of 17 ABI names), `f64`, and `f32`.
With a source, the wrapper performs no network or filesystem access. `await load()` with no argument
reads the packaged `ricemath_interp_wasm.wasm` next to `interp.js` (node:fs in Node, fetch in a browser).

Both precision objects have the following 18 members. Slice arguments accept number arrays
or numeric typed arrays. All interpolation results come from the module; returned Float64Arrays
are independent copies, valid after later calls and memory growth.

| Member | Arguments | Result |
|---|---|---|
| `call` | name, args, code = 0 | Float64Array; name is an ABI name such as `linear_eval` |
| `checkGrid` | x, minPoints | void |
| `checkValues` | v | void |
| `findInterval` | x, t | number |
| `linearEval` | x, y, t, extrapolate | { value, d1 } |
| `linearIntegral` | x, y, a, b, extrapolate | number |
| `cubicEval` | x, y, d, t, extrapolate | { value, d1, d2 } |
| `cubicIntegral` | x, y, d, a, b, extrapolate | number |
| `cubicSplineSlopes` | x, y, end | Float64Array |
| `periodicSplineSlopes` | x, y | Float64Array |
| `pchipSlopes` | x, y | Float64Array |
| `akimaSlopes` | x, y | Float64Array |
| `makimaSlopes` | x, y | Float64Array |
| `linearValuesSorted` | x, y, t, extrapolate | Float64Array |
| `cubicValuesSorted` | x, y, d, t, extrapolate | Float64Array |
| `bilinear` | x, y, z, px, py, extrapolate | { value, dx, dy } |
| `bicubicSlopes` | x, y, z | Float64Array |
| `bicubic` | x, y, z, slopes, px, py, extrapolate | { value, dx, dy } |

`extrapolate` is `"error"` (default) or `0`, or `"endPiece"` or `1`.
`end` is `"notAKnot"` (default), `"natural"`, `{ kind: "clamped", left, right }`,
or `{ kind: "secondDerivative", left, right }`. Unknown function names, outside rules,
and end kinds throw `InterpError` with status 100 before invoking an interpolation call.
Slice lengths follow the ABI splitting rules above; core validation reports malformed inputs.

Every module failure throws `InterpError`: `name` is `"InterpError"`, `status` is numeric,
`code` is the module's status text, `input` is the record's argument name (or `""`),
and `reason`, `expected`, `found`, and `index` carry the error details. The message starts
with `code (status N)` and appends nonempty input and reason after `: `.
The u64 record fields are read as BigInt and converted to JavaScript numbers.

The `f32` object uses the module's single-precision entry point: the module rounds each float
argument to f32 and each result is an f32 value, widened to a JavaScript number. Counts remain
integers. Both precision objects return Float64Arrays for array results.

```js
import { load } from "./wasm/js/interp.js";
// bytes is an ArrayBuffer or typed array supplied by the application.
const interp = await load(bytes);
const point = interp.f64.linearEval([0, 1, 3], [1, 3, 2], 0.5);
console.log(point); // { value: 2, d1: 2 }
```

## Use from Node

Read the bytes of the module with `readFileSync` and give them to `load`.
The paths in this ES module are relative to the repository root.

```js
import { readFileSync } from "node:fs";
import { load } from "./wasm/js/interp.js";

const path = "target/wasm32-unknown-unknown/release/ricemath_interp_wasm.wasm";
const interp = await load(readFileSync(path));
console.log(interp.version);
console.log(interp.f64.linearEval([0, 1, 3], [1, 3, 2], 0.5));
```

## Rational approximation (AAA)

The module has the functions 43 to 45: `aaa_work_len`, `aaa_fit` and `aaa_eval`. In JavaScript they are `aaaWorkLen(n, maxDegree)`, `aaaFit(z, f, tolerance, maxDegree)` and `aaaEval(fit, x)`. `z` are finite and all different; `f` has the same length; `tolerance` is finite and 0 or more; `maxDegree` is 1 to 60. `aaaFit` gives a `Float64Array` of 3 m numbers: the support points, their values, then the weights. `aaaEval` gives the value at `x`. The errors are those of the Rust functions. Example: `m.f64.aaaEval(m.f64.aaaFit([0,1,2,3,4,5],[1,1/2,1/3,1/4,1/5,1/6],1e-12,5),2.5).toFixed(6)` gives `0.285714`. The test is `wasm/tests/aaa.mjs`; it replays `tests/aaa_data/aaa.tsv` and checks this example.


## Rational interpolation without poles

The module has the functions 39 to 42: `floater_hormann_weights`, `barycentric_rational_eval`, `barycentric_rational_derivative` and `floater_hormann`. In JavaScript they are `floaterHormannWeights(x, d)`, `barycentricRationalEval(x, y, w, t, extrapolate)`, `barycentricRationalDerivative(...)` and `floaterHormann(x, y, d, t, extrapolate)`. `x` is strictly increasing; `d` is an integer from 0 to n-1. The errors are those of the Rust functions. Example: `m.f64.floaterHormann([0,1,2,3,4],[0,1,4,9,16],4,2.5)` gives `6.25`. The test is `wasm/tests/rational.mjs`.

## Derivatives of sampled data and values with uncertainty

The module has the functions 43 to 64: `fd_weights`, `fd_weights_all_orders`, `fd_stencil_uniform` (code 0 central, 1 forward, 2 backward), `derivative_sampled`, `derivative_at`, `derivative_sampled_u`, `derivative_at_u`, `noise_gain`, `influence_weights_linear`, `influence_weights_cubic`, `linear_u`, `linear_u_cov`, `linear_u_xq`, `covariance_between_linear`, `cubic_u`, `cubic_u_cov`, `cubic_u_xq`, `covariance_between_cubic`, `pchip_u`, `pchip_u_xq`, `akima_u` and `akima_u_xq`. In JavaScript they are the same names in camel case, for example `f64.fdWeights(x0, nodes, order)`, `f64.derivativeAt(x, y, xq, order, points)` and `f64.linearU(x, y, u, xq)`. The cubic functions take an optional end condition as `cubicSplineSlopes` does. A result with a value and an uncertainty is `{ value, uncertainty }`; PCHIP and Akima add `ruleSwitch`. A weight of order m is in 1/X^m and a derivative in Y/X^m. The errors are those of the Rust functions; two equal nodes give an `InterpError` with the status `unknown_error`. Example: `m.f64.fdWeights(0, [-1, 0, 1], 1)` gives `[-0.5, 0, 0.5]`, and `m.f64.linearU([0,1,2,3],[1,3,5,7],[0.1,0.1,0.1,0.1],1.5)` gives the value 4 and the uncertainty 0.0707. The test is `wasm/tests/derivs.mjs`: it replays `tests/fd_weights_data/fd_weights.tsv` and `tests/uncertain_data/weights.tsv` and tests invalid input.

## Rules

- One instance is for one thread.
- The module has no import.
- The `f32` object rounds each float argument to f32 and gives f32 values.
- A count must be a whole number from 0 to 16777216.
- Counts, products, argument lists, result lists and work lists have a limit of 16777216 values.
- A batch that meets a bad point gives an error and no values. The Rust and C batch write the values
  before the bad point.
- A Rust panic is a `WebAssembly.RuntimeError` (a trap).
- `.github/workflows/npm.yml` publishes `@ricemath/interp` on a tag `npm-v*` with npm trusted publishing.
- A browser example page is not made yet.

## Tests and proof of equal bits

After the C library checks, `tools/gate.sh` builds the release wasm32 module and copies it to
`target/wasm/ricemath_interp_wasm.wasm`. It skips this step with an explicit message when Node
or the `wasm32-unknown-unknown` target is absent. No npm packages are needed.

`wasm/examples/fixture_results.rs` reads all rows of the eight slopes, points, integrals and
grid2d fixture files, including their f32 forms. It checks expected core errors and writes
native call traces to `target/wasm/fixture_results.tsv`. Short Hermite value lists omit the
slopes from the packed tail so that the core reports the value-length error first.
Each trace line has ten tab-separated fields:
`C`, precision (`f64` or `f32`), file stem, case, ABI function name, rule code, arguments,
status, results, and error record input name. Arguments and results are comma-separated
16-digit hexadecimal f64 bit patterns; `-` means an empty list or absent error name.
Errors have no results. The final line is `END <number of C lines>`.

`wasm/tests/check-types.mjs` compares JavaScript exports, TypeScript value declarations and
the loaded instance members, and checks the package metadata (no `private` key).
`wasm/tests/package.mjs` (`node --test`) runs `wasm/build-npm.sh`, `npm pack`, installs the tarball
offline and checks `load()` and `load(bytes)` against a recorded result.
`wasm/tests/replay.mjs` verifies that the module has no imports, replays every native call,
compares status, result count, result bits and error input names, and checks all 15 ABI
names other than the two validation helpers in both precisions. It also checks wrapper
packing, errors and the version. The scripts print:

```text
types check: 3 exports, 9 declarations, 41 members match
wasm replay: 14059 calls with equal bits (f64 7210, f32 6849), 15 wrapper checks
```

## Example

The program `wasm/js/example.mjs` calls the wrapper. The gate runs it and compares its output
with the block below. Build the module first, and copy it to `target/wasm/` (the gate does this).

```sh
node wasm/js/example.mjs target/wasm/ricemath_interp_wasm.wasm
```

<!-- expected output of wasm/js/example.mjs -->

```text
cubic spline slopes: 4.66666666666667 -0.0833333333333330 -1.33333333333333 6.66666666666667
cubic at t = 3 (value, d1, d2): 1.50000000000000 0.916666666666666 4.00000000000000
cubic integral from 0 to 4: 9.33333333333333
f32 pchip slopes: 3.50000 0.00000 0.00000 3.16667
linear values: 2.00000000000000 2.50000000000000 3.50000000000000
bilinear (value, dx, dy): 4.50000000000000 -1.00000000000000 3.00000000000000
error: status=7 code=outside_grid input="" reason=""
```
