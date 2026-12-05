# Excel add-in

The Office.js add-in exposes the interpolation library as worksheet formulas in the
`INTERP` namespace. It uses the [WebAssembly wrapper](wasm.md) and computes in double
precision only; there is no single-precision worksheet API.

## Status

Nothing is published: no AppSource listing and no npm release. The Office.js chain
includes custom functions, generated metadata, a manifest, a shared runtime page,
a build tool and Node tests. The native XLL chain follows this Office.js chain.
Sideloading and online manifest validation remain owner checks in Excel.

## Functions

Use `=INTERP.<ID>(...)`. All ranges are flattened row by row, regardless of their
worksheet orientation. Array results spill into adjacent cells: slopes and batch
values form columns; evaluation results form one row. Leave the spill area empty.

The library assigns no physical units and performs no unit conversion. In 1-D,
`U` is the coordinate unit and `V` is the value unit. In 2-D, `X` and `Y` are axis
units and `Z` is the value unit. Counts, indices and selector codes are dimensionless.
All numeric inputs must be finite except where the interval lookup is described below.

These argument conventions apply to the table:

- `x,y` for 1-D: `x` has `n >= 2` strictly increasing knots (`U`); `y` has exactly
  `n` finite values (`V`). A periodic spline needs `n >= 3` and exactly equal end values.
- `d`: exactly `n` finite Hermite slopes (`V/U`). Obtain these from a slope function,
  then pass them to the cubic evaluation, integral or batch function.
- `t`: a query (`U`), or a range of nondecreasing queries for a batch. Repeated
  queries and empty batches are accepted. `a,b` are integral limits (`U`);
  reversing them reverses the sign of the integral.
- Optional `extrapolate` defaults to `0`: reject queries or integral limits outside
  the grid. `1` extends the first or last polynomial piece. Periodic queries do
  not wrap. Other values, including fractions, are invalid.
- In 2-D, `x` and `y` are strictly increasing axis ranges (`X`,`Y`), each with at
  least two knots. `z` has exactly `nx*ny` finite entries (`Z`), in row order
  `z[i*ny+j]` for `(x[i],y[j])`. A worksheet matrix with `nx` rows and `ny` columns
  has this order. `p` contains exactly two finite coordinates `[px,py]` (`X`,`Y`),
  inside both axes for rule `0`.
- `slopes` for bicubic evaluation contains exactly `3*nx*ny` finite entries:
  all `zx`, then all `zy`, then all `zxy` (`Z/X`, `Z/Y`, `Z/(X*Y)`).

Arguments below are in formula order. Names in the last column are core Rust
functions or methods; worksheet formulas allocate the output and work buffers.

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

At an interior knot the interval belongs to the piece on its right; this also
selects the second derivative of a cubic. `FIND_INTERVAL` assumes a valid grid;
use `CHECK_GRID` first if you need validation. Counts, products and WebAssembly
argument, result and work lists are limited to 16777216 values.

## Errors

| Failure | Worksheet error |
|---|---|
| Core statuses 1..8: too few points, nonincreasing knots, nonfinite values, length mismatch, short work buffer, invalid input, outside grid, result out of range | `#NUM!` |
| Other `InterpError` statuses, including bad selector codes (`bad_call`, status 100) | `#VALUE!` |

The adapter passes the message to `CustomFunctions.Error`; hover over the error
cell to inspect it. The message is `<input>: <wrapper message>`, where the wrapper
message starts with the status name and number, then any input name and reason.
The input can be empty for errors without an argument name. `CHECK_GRID` and
`CHECK_VALUES` use the caller's `name` in their error details.

The Office adapter also supports `#N/A` (`notAvailable`), but no current
interpolation status maps to it. Exceptions that are not `InterpError` pass
through; a WebAssembly panic is a trap, not a returned interpolation error.

## How it works

The manifest declares namespace `INTERP` and a long-lived shared runtime page,
`excel/src/functions.html`. This page loads Office.js and the compiled
`register.js` ES module. After `Office.onReady`, registration fetches
`ricemath_interp_wasm.wasm`, calls the wrapper's `load` and `setEngine`, installs
the Office error adapter and associates each metadata id with its function.

`excel/generated/functions.json` is generated from `@customfunction`, `@param`
and return types in the JSDoc of `excel/src/functions.ts`. Do not edit it by hand.
After an authorized change to those declarations, regenerate and check it with:

```sh
node excel/tools/addin.mjs functions-json
node excel/tools/addin.mjs functions-json --check
```

The TypeScript functions flatten worksheet ranges and call `engine().f64` in
`wasm/js/interp.js`. The Rust `wasm/` crate dispatches to the interpolation core;
results return through WebAssembly memory as JavaScript numbers. The add-in uses
the same Rust double-precision calculations as the wrapper, with no JavaScript
interpolation implementation. A single shared runtime uses one module instance.

## Build and sideload

These are owner steps, not run by the gate: installing tools, serving HTTPS,
uploading the manifest into Excel and online manifest validation. The gate
checks the local build and manifest but does not launch Excel or a server.

1. Install the `wasm32-unknown-unknown` Rust target if needed, then build the module
   and copy it to the path consumed by the add-in builder (the gate also does this):

   ```sh
   rustup target add wasm32-unknown-unknown
   cargo build --offline --locked --release --target wasm32-unknown-unknown -p ricemath-interp-wasm -j 2
   mkdir -p target/wasm
   cp target/wasm32-unknown-unknown/release/ricemath_interp_wasm.wasm target/wasm/ricemath_interp_wasm.wasm
   ```

2. Put the TypeScript host tools on PATH as shown below, then build the assets:

   ```sh
   node excel/tools/addin.mjs build target/excel/dist
   ```

   The build compiles TypeScript to JavaScript and copies the wrapper, page,
   metadata and manifest while preserving their paths. It copies the module to
   `target/excel/dist/excel/src/ricemath_interp_wasm.wasm` when available. A
   `SKIPPED` module-copy message means the assets are not ready for sideloading.

3. Serve `target/excel/dist` as the HTTPS document root on `localhost:3000`, using
   a locally trusted certificate and a server configured by the owner. The page
   URL is `https://localhost:3000/excel/src/functions.html`. All localhost URLs
   in `excel/manifest.xml` are placeholders for local sideloading; they are not
   a hosted service. Keep the path layout and use HTTPS.

4. In Excel with the required CustomFunctionsRuntime and SharedRuntime support,
   choose **Insert > Add-ins > Upload My Add-in** and select
   `target/excel/dist/excel/manifest.xml`. Check formulas and spilled results in
   the workbook. Availability of the upload control depends on the Excel host
   and the owner's organization settings.

5. The online `office-addin-manifest validate` check is an owner check, outside
   the offline gate. With that tool installed, run:

   ```sh
   office-addin-manifest validate target/excel/dist/excel/manifest.xml
   ```

## Lint and tests

Host tools are installed outside the repository. This is an owner setup step;
the gate never runs `npm install` and the add-in has no runtime npm dependency.

```sh
npm install --prefix ~/.local/share/ricemath-js-tools typescript eslint typescript-eslint prettier @types/node
export PATH="$HOME/.local/share/ricemath-js-tools/node_modules/.bin:$PATH"
```

`RICEMATH_JS_TOOLS` can override that host prefix. The gate uses Node 22's
erasable TypeScript support; the source has no runtime TypeScript constructs.
Run the repository checks with:

```sh
nice -n 10 tools/gate.sh
```

The Excel steps check generated metadata against JSDoc, run strict TypeScript
checks on the functions and tests, check lint exception reasons, run ESLint with
`typescript-eslint` strict type checking and Prettier on `excel/`, validate the
local manifest, run every `excel/tests/*.test.ts` through `node:test`, and build
the add-in assets. Tests need no Excel process. The preceding WebAssembly steps
build the module and native reference traces used by the Excel replay tests.
Optional Excel tool checks print explicit `SKIPPED` messages if unavailable.
The complete gate must exit zero and end with `GATE GREEN`.

Lint exceptions use only `// eslint-disable-next-line <rule> -- <reason>`.
Keep a specific rule and a reason on that line. New example source must also
remain TypeScript, ESLint and Prettier clean.

`dispatch.test.ts` checks range packing, initialization and error mapping;
`replay.test.ts` compares every native f64 trace with the worksheet functions;
`addin.test.ts` checks metadata, manifest, registration and build assets.
`docs.test.ts` runs the example against `RICEMATH_INTERP_WASM`, compares each
output line and the source block below, checks every metadata id is documented,
and verifies that an altered output line reports its document line number.
Each new documentation test runs in less than one minute.

## Example

Run from the repository root after building the module:

```sh
node --experimental-strip-types excel/examples/example.ts target/wasm/ricemath_interp_wasm.wasm
```

The first argument is the module path. The formulas use English names and US
array-constant separators: commas across columns, semicolons down rows. Adapt
separators to the workbook locale. Each number is printed with 12 significant
digits; full computations use double precision. The last two formulas show
error cells, including the message available on hover. Node uses the engine's
error adapter to display that message without requiring Office.js.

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
