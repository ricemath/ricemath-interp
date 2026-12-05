# Excel add-in

## Status

The Office.js add-in exposes worksheet formulas in namespace `INTERP` through the
[WebAssembly wrapper](wasm.md), in double precision only. Nothing is published
(no AppSource or npm release). The native XLL chain follows this Office.js chain.
Sideloading and online manifest validation remain owner checks.

## Functions

Use `=INTERP.<ID>(...)`. Ranges flatten row by row. Slopes and batch results spill
as columns; evaluation results spill as rows. Leave the spill area empty.
The library assigns no physical units and performs no conversion: `U,V` denote
1-D coordinate and value units; `X,Y,Z` denote 2-D axis and value units.
Counts, indices and selector codes are dimensionless. Argument conventions:

- `x,y` in 1-D: `n >= 2` finite, strictly increasing knots (`U`), with exactly
  `n` finite values (`V`). Periodic splines require `n >= 3` and equal end values.
- `d`: exactly `n` finite Hermite slopes (`V/U`), supplied by a slope function.
- `t`: finite query (`U`), or nondecreasing query range for batches (repeats and
  empty batches accepted). Finite integral limits `a,b` (`U`) may be reversed.
- `extrapolate=0` rejects queries and limits outside the grid; `1` extends the end
  polynomial pieces. Periodic queries do not wrap. Other codes are invalid.
- In 2-D, `x,y` are finite, strictly increasing axes (`X,Y`), each with at least
  two knots; `z` has `nx*ny` finite entries (`Z`), ordered `z[i*ny+j]` at
  `(x[i],y[j])`. An `nx` by `ny` worksheet matrix has this order. `p=[px,py]`
  has two finite coordinates (`X,Y`), inside both axes when `extrapolate=0`.
- Bicubic `slopes`: `3*nx*ny` finite entries, all `zx`, then `zy`, then `zxy`
  (`Z/X`, `Z/Y`, `Z/(X*Y)`).

Arguments below are in formula order; formulas allocate output and work buffers.

| Excel name | Arguments, ranges and units | Result | Rust function or method |
|---|---|---|---|
| `INTERP.CHECK_GRID` | `name` (text for errors), `x` (finite increasing range in one unit), `min_points` (integer 0..16777216; normally 2, or 3 for periodic) | TRUE if valid | `check_grid` |
| `INTERP.CHECK_VALUES` | `name` (text for errors), `v` (finite range in one unit, any order), `len` (integer 0..16777216, exact count of `v`) | TRUE if valid | `check_values` |
| `INTERP.FIND_INTERVAL` | `x` (valid increasing grid, at least two knots in `U`), `t` (`U`; outside points use end pieces, NaN gives zero) | Zero-based piece index | `find_interval` |
| `INTERP.AKIMA_SLOPES` | `x,y` (1-D rules above) | Column of `n` slopes (`V/U`) | `akima_slopes` |
| `INTERP.MAKIMA_SLOPES` | `x,y` (1-D rules above) | Column of `n` slopes (`V/U`) | `makima_slopes` |
| `INTERP.PCHIP_SLOPES` | `x,y` (1-D rules above) | Column of `n` slopes (`V/U`) | `pchip_slopes` |
| `INTERP.PERIODIC_SPLINE_SLOPES` | `x,y` (periodic rules above) | Column of `n` slopes (`V/U`) | `periodic_spline_slopes` |
| `INTERP.CUBIC_SPLINE_SLOPES` | `x,y,end=0,left=0,right=0`; `end` integer 0 not-a-knot, 1 natural, 2 clamped, 3 given second derivative; finite `left,right` in `V/U` for 2 or `V/U²` for 3, unused otherwise | Column of `n` slopes (`V/U`) | `cubic_spline_slopes` |
| `INTERP.BICUBIC_SLOPES` | `x,y,z` (2-D rules above) | Column of `3*nx*ny` derivatives in the layout above | `bicubic_slopes` |
| `INTERP.BILINEAR` | `x,y,z,p,extrapolate=0` (2-D rules above) | Row `[value,dx,dy]` (`Z`,`Z/X`,`Z/Y`) | `bilinear` |
| `INTERP.BICUBIC` | `x,y,z,slopes,p,extrapolate=0` (2-D rules above) | Row `[value,dx,dy]` (`Z`,`Z/X`,`Z/Y`) | `bicubic` |
| `INTERP.LINEAR_EVAL` | `x,y,t,extrapolate=0` (1-D rules above) | Row `[value,d1]` (`V`,`V/U`) | `Linear::eval` |
| `INTERP.LINEAR_INTEGRAL` | `x,y,a,b,extrapolate=0` (1-D rules above) | Integral (`V*U`) | `Linear::integral` |
| `INTERP.LINEAR_VALUES_SORTED` | `x,y,t,extrapolate=0` (`t` is a nondecreasing range) | Column of values (`V`) | `linear_values_sorted` |
| `INTERP.CUBIC_EVAL` | `x,y,d,t,extrapolate=0` (1-D rules above) | Row `[value,d1,d2]` (`V`,`V/U`,`V/U²`) | `PiecewiseCubic::eval` |
| `INTERP.CUBIC_INTEGRAL` | `x,y,d,a,b,extrapolate=0` (1-D rules above) | Integral (`V*U`) | `PiecewiseCubic::integral` |
| `INTERP.CUBIC_VALUES_SORTED` | `x,y,d,t,extrapolate=0` (`t` is a nondecreasing range) | Column of values (`V`) | `cubic_values_sorted` |

At an interior knot, the piece on its right supplies the cubic second derivative.
`FIND_INTERVAL` assumes a valid grid; use `CHECK_GRID` for validation. Counts,
products and WebAssembly argument, result and work lists are limited to 16777216 values.

## Errors

| Failure | Worksheet error |
|---|---|
| Core statuses 1..8: too few points, nonincreasing knots, nonfinite values, length mismatch, short work buffer, invalid input, outside grid, result out of range | `#NUM!` |
| Other `InterpError` statuses, including bad selector codes (`bad_call`, status 100) | `#VALUE!` |

Hover over an error cell to inspect the message passed to `CustomFunctions.Error`:
`<input>: <wrapper message>`. The wrapper message starts with the status name and
number, followed by any input name and reason. Input may be empty; `CHECK_GRID`
and `CHECK_VALUES` preserve the caller's `name`. The adapter supports `#N/A`, but
no current status maps to it. Other exceptions pass through; a wasm panic traps.

## How it works

The manifest declares `INTERP` and the shared runtime page `excel/src/functions.html`.
The page loads Office.js and compiled `register.js`. After `Office.onReady`, it
fetches `ricemath_interp_wasm.wasm`, calls `load` and `setEngine`, installs the
Office error adapter and associates every metadata id with its function.
`excel/generated/functions.json` comes from the JSDoc `@customfunction`, `@param`
and return types in `excel/src/functions.ts`. After authorized declaration changes:

```sh
node excel/tools/addin.mjs functions-json
node excel/tools/addin.mjs functions-json --check
```

Do not edit generated metadata by hand. Worksheet functions flatten ranges and
call `engine().f64` in `wasm/js/interp.js`. The Rust `wasm/` crate dispatches to
the core and returns numbers through WebAssembly memory. One shared runtime uses
one module instance and the Rust calculations.

## Build and sideload

These are owner steps: install tools, serve HTTPS, upload into Excel and validate
online. The gate checks the local build and manifest; it launches no Excel or server.

1. Install the Rust target if needed, then build and copy the module:

   ```sh
   rustup target add wasm32-unknown-unknown
   cargo build --offline --locked --release --target wasm32-unknown-unknown -p ricemath-interp-wasm -j 2
   mkdir -p target/wasm
   cp target/wasm32-unknown-unknown/release/ricemath_interp_wasm.wasm target/wasm/ricemath_interp_wasm.wasm
   ```

2. Put the host tools below on PATH, then build:

   ```sh
   node excel/tools/addin.mjs build target/excel/dist
   ```

   The builder compiles TypeScript and copies the wrapper, page, metadata and
   manifest, preserving paths. The module goes under `excel/src/` in the output;
   a `SKIPPED` module-copy message means the assets are not ready for sideloading.
3. Serve `target/excel/dist` over HTTPS on `localhost:3000` with a locally trusted
   certificate. The page is `https://localhost:3000/excel/src/functions.html`.
   Manifest URLs are placeholders for local sideloading; keep their path layout.
4. In Excel with CustomFunctionsRuntime and SharedRuntime support, choose
   **Insert > Add-ins > Upload My Add-in**, select
   `target/excel/dist/excel/manifest.xml`, and check formulas and spills.
   Upload availability depends on the host and organization settings.
5. Online `office-addin-manifest validate` is an owner check outside the gate:

   ```sh
   office-addin-manifest validate target/excel/dist/excel/manifest.xml
   ```

## Lint and tests

Install host tools outside the repository (owner setup; never run by the gate):

```sh
npm install --prefix ~/.local/share/ricemath-js-tools typescript eslint typescript-eslint prettier @types/node
export PATH="$HOME/.local/share/ricemath-js-tools/node_modules/.bin:$PATH"
nice -n 10 tools/gate.sh
```

`RICEMATH_JS_TOOLS` overrides the prefix. Node 22 runs erasable TypeScript;
the add-in has no runtime npm dependency. Excel gate steps check generated
metadata, strict types, lint exception reasons, ESLint with `typescript-eslint`,
Prettier, the local manifest, every `excel/tests/*.test.ts` through `node:test`,
and the asset build. Tests need no Excel. Earlier WebAssembly steps build the
module and native reference traces. Unavailable optional tools print `SKIPPED`;
the complete gate must exit zero and end with `GATE GREEN`.
Lint exceptions use only `// eslint-disable-next-line <rule> -- <reason>`.

`dispatch.test.ts` checks packing, initialization and errors; `replay.test.ts`
checks native f64 traces; `addin.test.ts` checks metadata, manifest and runtime.
`docs.test.ts` compares the example output and source below, checks every metadata
id is documented, and checks that altered output reports its document line.
Each documentation test runs in less than one minute.

## Example

After building the module, run from the repository root:

```sh
node --experimental-strip-types excel/examples/example.ts target/wasm/ricemath_interp_wasm.wasm
```

The first argument is the module path. Formulas use English names and US array
separators (commas across columns, semicolons down rows); adapt to workbook locale.
Numbers print with 12 significant digits; calculations use double precision.
The last two rows show error cells with hover messages. Node uses the engine's
default Error adapter; Excel installs the Office adapter described above.

<!-- expected output of excel/examples/example.ts -->

```text
Formula | Result (commas across columns; semicolons down rows)
=INTERP.LINEAR_EVAL({0,1,2},{0,1,4},0.5) | 0.500000000000, 1.00000000000
=INTERP.CUBIC_INTEGRAL({0,1,2},{0,1,4},{0,2,4},0,2) | 2.66666666667
=INTERP.PCHIP_SLOPES({0,1,2},{0,1,4}) | 0.00000000000; 1.50000000000; 4.00000000000
=INTERP.AKIMA_SLOPES({0,1,2},{0,1,4}) | 0.00000000000; 2.00000000000; 4.00000000000
=INTERP.BILINEAR({0,1},{0,1},{0,2;1,3},{0.25,0.5}) | 1.25000000000, 1.00000000000, 2.00000000000
=INTERP.LINEAR_EVAL({0,1,2},{0,1,4},3) | #NUM!: : outside_grid (status 7)
=INTERP.LINEAR_EVAL({0,1,2},{0,1,4},0.5,2) | #VALUE!: enum: bad_call (status 100): enum
```

```ts
import { readFile } from "node:fs/promises";
import { pathToFileURL } from "node:url";
import { load } from "../../wasm/js/interp.js";
import { setEngine } from "../src/engine.ts";
import * as interp from "../src/functions.ts";

/** Format scalar and spilled cells with 12 significant digits. */
export function formatCell(value: number | number[][]): string {
  if (typeof value === "number") return value.toPrecision(12);
  return value
    .map((row): string => row.map((v): string => v.toPrecision(12)).join(", "))
    .join("; ");
}

async function main(): Promise<void> {
  const path = process.argv[2];
  if (!path) throw new Error("Usage: node excel/examples/example.ts <module.wasm>");
  setEngine(await load(await readFile(path)));
  const x = [[0, 1, 2]];
  const y = [[0, 1, 4]];
  const rows: [string, () => number | number[][]][] = [
    ["=INTERP.LINEAR_EVAL({0,1,2},{0,1,4},0.5)", (): number[][] => interp.linear_eval(x, y, 0.5)],
    [
      "=INTERP.CUBIC_INTEGRAL({0,1,2},{0,1,4},{0,2,4},0,2)",
      (): number => interp.cubic_integral(x, y, [[0, 2, 4]], 0, 2),
    ],
    ["=INTERP.PCHIP_SLOPES({0,1,2},{0,1,4})", (): number[][] => interp.pchip_slopes(x, y)],
    ["=INTERP.AKIMA_SLOPES({0,1,2},{0,1,4})", (): number[][] => interp.akima_slopes(x, y)],
    [
      "=INTERP.BILINEAR({0,1},{0,1},{0,2;1,3},{0.25,0.5})",
      (): number[][] =>
        interp.bilinear(
          [[0, 1]],
          [[0, 1]],
          [
            [0, 2],
            [1, 3],
          ],
          [[0.25, 0.5]],
        ),
    ],
    ["=INTERP.LINEAR_EVAL({0,1,2},{0,1,4},3)", (): number[][] => interp.linear_eval(x, y, 3)],
    [
      "=INTERP.LINEAR_EVAL({0,1,2},{0,1,4},0.5,2)",
      (): number[][] => interp.linear_eval(x, y, 0.5, 2),
    ],
  ];
  console.log("Formula | Result (commas across columns; semicolons down rows)");
  for (const [formula, evaluate] of rows) {
    let result: string;
    try {
      result = formatCell(evaluate());
    } catch (error: unknown) {
      if (!(error instanceof Error) || !/^#(?:NUM|VALUE)!:/.test(error.message)) throw error;
      result = error.message;
    }
    console.log(`${formula} | ${result}`);
  }
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) await main();
```
