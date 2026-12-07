# @ricemath/interp

JavaScript wrapper of the ricemath-interp WebAssembly module: linear and cubic splines, monotone PCHIP,
Akima, makima, bilinear and bicubic grids, with derivatives and integrals, in f64 and f32. The package
contains the `.wasm` module; the wrapper computes nothing itself.

## Install

```sh
npm install @ricemath/interp
```

Node 22 or later. ES module only.

## Example (Node)

```js
import { load } from "@ricemath/interp";

// With no argument, load() reads the .wasm file packaged with this module.
const m = await load();
const x = [0, 1, 2, 4];
const y = [1, 3, 2, 5];
const d = m.f64.pchipSlopes(x, y);
const p = m.f64.cubicEval(x, y, d, 3);
console.log(p.value, p.d1, p.d2);
```

`load(bytes)` still accepts WebAssembly bytes or a compiled `WebAssembly.Module` when you serve the module
yourself. In a browser, `load()` with no argument fetches the packaged `.wasm` file next to `interp.js`.

The functions, the argument rules and the errors are described in
[docs/wasm.md](https://github.com/ricemath/ricemath-interp-rust/blob/HEAD/docs/wasm.md).

## Licence

MIT OR Apache-2.0, at your option. See `LICENSE-MIT`, `LICENSE-APACHE` and `NOTICE`.
