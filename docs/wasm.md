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
| `rm_interp_wasm_function_count` | none | 17 |
| `rm_interp_wasm_function_name` | function | static NUL-terminated name address; 0 above 16 |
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
| 17 | bspline_basis | k, x, 0, nt, 0, 0, t... | index, k + 1 values | not read |
| 18 | bspline_basis_derivs | k, x, order, nt, 0, 0, t... | index, (order + 1)(k + 1) values | not read |
| 19 | bspline_value | k, x, 0, nt, nc, 0, t..., c... | value | not read |
| 20 | bspline_derivative | k, x, order, nt, nc, 0, t..., c... | derivative | outside rule |
| 21 | bspline_integral | k, a, b, nt, nc, 0, t..., c... | integral | not read |
| 22 | bspline_insert_knot | k, x, 0, nt, nc, 0, t..., c... | nt + 1 knots, nc + 1 coefficients | not read |
| 23 | bspline_interpolate_knots | k, 0, 0, nt, nx, ny, t..., x..., y... | coefficients | not read |
| 24 | bspline_interpolate | k, 0, 0, nx, ny, 0, x..., y... | nx + k + 1 knots, nx coefficients | not read |
| 25 | bspline_interpolate_end | k, 0, 0, nx, ny, ne, x..., y..., left..., right... | knots, coefficients | end kind |
| 26 | bspline_least_squares | k, 0, 0, nt, nx, ny, t..., x..., y... | coefficients | not read |
| 27 | smoothing_spline_lambda | lambda, 0, 0, nx, ny, nw, x..., y..., w... | lambda, edf, sse, n fit, n slopes | not read |
| 28 | smoothing_spline_sse | target, 0, 0, nx, ny, nw, x..., y..., w... | lambda, edf, sse, n fit, n slopes | not read |
| 29 | smoothing_spline_gcv | 0, 0, 0, nx, ny, nw, x..., y..., w... | lambda, edf, sse, n fit, n slopes | not read |

Functions 17 to 29 have six header values, then the lists in the order shown; the header gives the
length of each list, and the lists must have exactly these lengths. For function 25 the end kind is
0 for not-a-knot, 1 for natural or 2 for clamped (`left` then `right`, each ne / 2 values). For 27
to 29, `nw` is 0 for unit weights.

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
| `bsplineBasis` | t, k, x | { index, values } |
| `bsplineBasisDerivs` | t, k, x, order | { index, values } |
| `bsplineValue` | t, c, k, x | number |
| `bsplineDerivative` | t, c, k, x, order, extrapolate | number |
| `bsplineIntegral` | t, c, k, a, b | number |
| `bsplineInsertKnot` | t, c, k, x | { t, c } |
| `bsplineInterpolateKnots` | t, x, y, k | Float64Array |
| `bsplineInterpolate` | x, y, k | { t, c } |
| `bsplineInterpolateEnd` | x, y, k, end | { t, c } |
| `bsplineLeastSquares` | t, x, y, k | Float64Array |
| `smoothingSplineLambda` | x, y, lambda, w | { lambda, edf, sse, fit, slopes } |
| `smoothingSplineSse` | x, y, target, w | { lambda, edf, sse, fit, slopes } |
| `smoothingSplineGcv` | x, y, w | { lambda, edf, sse, fit, slopes } |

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
`wasm/tests/splines.mjs` replays the B-spline and smoothing spline reference files of `tests/bspline_data` and
`tests/smoothing_data` with the tolerances of the Rust tests, and tests invalid input.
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
b-spline value at 1.5: 0.500000000000000
smoothing spline fit: 0.214286 0.512987 0.545455 0.512987 0.214286
error: status=7 code=outside_grid input="" reason=""
```
