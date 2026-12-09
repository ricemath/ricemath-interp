# @ricemath/interp

Interpolation in JavaScript: linear and cubic splines, monotone PCHIP, Akima, makima, and bilinear and bicubic grids.
It gives values, derivatives and integrals in f64 and f32. Every number comes from the packaged `.wasm` file.
The JavaScript wrapper computes nothing itself.

## Install

```sh
npm install @ricemath/interp
```

Use Node 22 or later. The package is an ES module only. It has no dependencies.

## Example (Node)

```js
import { load } from "@ricemath/interp";

// With no argument, load() reads the .wasm file packaged with this module.
const m = await load();
const x = [0, 1, 2, 4];
const y = [1, 3, 2, 5];
const p = m.f64.linearEval(x, y, 3);
console.log(p.value, p.d1); // 3.5 1.5
console.log(m.f64.linearIntegral(x, y, 0, 4)); // 11.5
try {
  m.f64.linearEval(x, y, 9);
} catch (e) {
  console.log(e.name, e.code, e.status); // InterpError outside_grid 7
}
```

## Example (browser)

With no argument, `load()` fetches `ricemath_interp_wasm.wasm` from the folder of `interp.js`.
A bundler can move the file. Then give the bytes or a compiled `WebAssembly.Module` to `load()`.
With a source, `load()` does no fetch and no file access.

```js
import { load } from "@ricemath/interp";

const bytes = await (await fetch("/assets/ricemath_interp_wasm.wasm")).arrayBuffer();
const m = await load(bytes);
```

## Functions

`load()` returns an object with `version`, `exports`, `functionNames`, `f64` and `f32`.
Both `f64` and `f32` have the same functions. Array arguments are number arrays or numeric typed arrays.

| Function | Use |
|---|---|
| `linearEval`, `linearIntegral` | Linear value, first derivative and integral. |
| `cubicEval`, `cubicIntegral` | Cubic Hermite value, derivatives and integral from given slopes. |
| `cubicSplineSlopes`, `periodicSplineSlopes` | Slopes of a cubic spline. The `end` argument sets the end condition. |
| `pchipSlopes`, `akimaSlopes`, `makimaSlopes` | Slopes of PCHIP, Akima and makima. |
| `linearValuesSorted`, `cubicValuesSorted` | Values at many sorted points. |
| `bilinear` | Bilinear value and partial derivatives on a grid. |
| `bicubicSlopes`, `bicubic` | Bicubic slopes and value on a grid. |
| `findInterval`, `checkGrid`, `checkValues` | Find an interval and check inputs. |
| `call` | Call a module function by its ABI name. |

The `extrapolate` argument is `"error"` (default) or `"endPiece"`.
The `end` argument is `"notAKnot"` (default), `"natural"`, `{ kind: "clamped", left, right }`
or `{ kind: "secondDerivative", left, right }`.

## Errors

Each module failure throws `InterpError`. It has `status`, `code`, `input`, `reason`, `expected`, `found` and `index`.
The `STATUS` export holds the numeric codes.

| Status | Code |
|---|---|
| 0 | `ok` |
| 1 | `too_few_points` |
| 2 | `not_increasing` |
| 3 | `not_finite` |
| 4 | `length_mismatch` |
| 5 | `buffer_too_short` |
| 6 | `invalid_input` |
| 7 | `outside_grid` |
| 8 | `out_of_range` |
| 9 | `null_pointer` |
| 10 | `panic` |
| 11 | `unknown_error` |
| 100 | `bad_call` |

An unknown function name, outside rule or end kind gives status 100 (`bad_call`).
A Rust panic in the module is a `WebAssembly.RuntimeError` (a trap).

## Numbers and accuracy

All arguments and results are JavaScript numbers. Array results are `Float64Array` copies.
The `f64` object uses double precision. The `f32` object rounds each argument to f32 and gives f32 values.
A count must be a whole number from 0 to 16777216.
The module gives the same bits on every platform, because all math that is not exact in IEEE 754 goes through `libm`.
One instance is for one thread.

## Documentation

The functions, the argument rules and the errors are in
[the full document](https://github.com/ricemath/ricemath-interp/blob/HEAD/docs/wasm.md).

## Licence

MIT OR Apache-2.0, at your option. See `LICENSE-MIT`, `LICENSE-APACHE` and `NOTICE`.
