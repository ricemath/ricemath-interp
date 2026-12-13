# `INTERP`, for Excel

**Languages:** [Rust](https://github.com/ricemath/ricemath-interp/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-interp/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-interp/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-interp/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-interp/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-interp/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-interp/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-interp/blob/main/docs/pages/under-construction.md#java) | [Ada (under construction)](https://github.com/ricemath/ricemath-interp/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-interp/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-interp/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-interp/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-interp/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-interp/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-interp/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-interp/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-interp/blob/main/docs/pages/under-construction.md#vb)

Sometimes you know a value at only a few places. For example, you measure the temperature at 8:00, 12:00 and 16:00. You want to know the temperature at 10:30. This library works out that missing value. This is called interpolation. It also tells you how fast the value changes, and the total amount that builds up over a range. Engineers, scientists and programmers use it for sensor data, tables and curves. Example: you have the speed of a car at every 10 seconds. You ask the library for the speed at 25 seconds, and for the distance that the car drove in the first minute. The library checks your numbers and gives you an error, not a wrong answer, when they are bad.

## Install

There are two add-ins. Both give the same formula names `INTERP.<NAME>`, so load only one at a time. Neither is in a package registry or in an app store.

- **Choose the Office add-in** for Excel on the web, on Mac, or on Windows. It uses JavaScript and WebAssembly and has all 17 functions. It needs an Excel with the custom-function runtime.
- **Choose the XLL add-in** for 64-bit Excel on Windows only. It needs no web server. It has 11 functions (the slope functions, `BILINEAR`, `BICUBIC`, `CHECK_GRID`, `CHECK_VALUES`, `FIND_INTERVAL`). It is not signed. See the [XLL page](https://github.com/ricemath/ricemath-interp/blob/main/docs/excel-xll.md) for its install steps and its technical text.

### Install the Office add-in

The steps below are owner steps: install tools, serve HTTPS, upload into Excel and validate online. Nothing in this repository launches Excel or a server.

1. Follow the [WebAssembly build steps](https://github.com/ricemath/ricemath-interp/blob/main/docs/wasm.md) to produce
   `target/wasm/ricemath_interp_wasm.wasm` (the gate also builds it).
2. Put the host tools (see Lint and tests in the Technical notes below) on PATH, then build:

   ```sh
   node excel/tools/addin.mjs build target/excel/dist
   ```

   The builder compiles TypeScript and copies assets, preserving paths. A
   `SKIPPED` module-copy message means the assets are not ready for sideloading.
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

## Quick start

Type a formula in a cell. Use English function names and US list separators (commas across columns, semicolons down rows); adapt them if your workbook uses another locale. The first formula gives a result: the value and the slope of a broken line at 3.

<!-- example -->
```text
=INTERP.LINEAR_EVAL({0,1,2,4},{0,2,1,5},3)
```

```text
3.00000000000, 2.00000000000
```

The next formula gives an error: the point -1 is outside the knots, so the cell shows `#NUM!` and the hover text names the cause.

<!-- example -->
```text
=INTERP.LINEAR_EVAL({0,1,2,4},{0,2,1,5},-1)
```

```text
#NUM!: : outside_grid (status 7)
```

A program that shows more formulas with their results is in [excel/examples/example.ts](https://github.com/ricemath/ricemath-interp/blob/main/excel/examples/example.ts). Run it from the repository root after you build the module:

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

## Functions

Each name links to its section. The XLL add-in has only some of these functions (see Install).

| Formula | What it does |
|---|---|
| [`INTERP.CHECK_GRID`](#check_grid) | Tells you if a list of knots is good to use. |
| [`INTERP.CHECK_VALUES`](#check_values) | Tells you if a list of values is good to use with a list of knots. |
| [`INTERP.FIND_INTERVAL`](#find_interval) | Tells you which piece of the knot list holds your point. |
| [`INTERP.LINEAR_EVAL`](#linear_eval) | Gives you the value and the steepness of the line at one point, in one call. |
| [`INTERP.LINEAR_INTEGRAL`](#linear_integral) | Tells you the area under the line between two points. |
| [`INTERP.CUBIC_EVAL`](#cubic_eval) | Gives you the value, the slope and the bend of the curve at one point, in one call. |
| [`INTERP.CUBIC_INTEGRAL`](#cubic_integral) | Tells you the area under the curve between two points. |
| [`INTERP.CUBIC_SPLINE_SLOPES`](#cubic_spline_slopes) | Makes the slopes of the smoothest curve through your points (a cubic spline: the curve bends without a jump in its slope or its bend). |
| [`INTERP.PERIODIC_SPLINE_SLOPES`](#periodic_spline_slopes) | Makes the slopes for data that repeat, such as the hour of the day or an angle. |
| [`INTERP.PCHIP_SLOPES`](#pchip_slopes) | Makes slopes that never let the curve overshoot your data. |
| [`INTERP.AKIMA_SLOPES`](#akima_slopes) | Makes slopes that follow local changes of the data and are not pulled by a far point. |
| [`INTERP.MAKIMA_SLOPES`](#makima_slopes) | Makes slopes like Akima, with less overshoot on flat parts. |
| [`INTERP.LINEAR_VALUES_SORTED`](#linear_values_sorted) | Gives you the values of a `Linear` curve at many points that are already in order. |
| [`INTERP.CUBIC_VALUES_SORTED`](#cubic_values_sorted) | Gives you the values of a `PiecewiseCubic` curve at many points that are already in order. |
| [`INTERP.BILINEAR`](#bilinear) | Tells you the height of a surface at one point when you know the heights on a grid. |
| [`INTERP.BICUBIC_SLOPES`](#bicubic_slopes) | Makes the slopes that `bicubic` needs. |
| [`INTERP.BICUBIC`](#bicubic) | Tells you the height of a smooth surface at one point when you know the heights on a grid. |

Not in this language: Linear::new, Linear::value, Linear::derivative, PiecewiseCubic::new, PiecewiseCubic::value, PiecewiseCubic::derivative, PiecewiseCubic::second_derivative

The Office add-in has no `Linear` or `PiecewiseCubic` object. Each formula builds the curve again. For a smooth curve, make the slopes with a slope function and give them to `INTERP.CUBIC_EVAL`.


<a id="check_grid"></a>

### CHECK_GRID

- **In plain words:** Tells you if a list of knots is good to use. Use it when the list comes from a file or a user.

- **Call:** `=INTERP.CHECK_GRID(name, x, min_points)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `name` | text in quotes | none | The name that an error shows. | Any text. |
| `x` | range of cells | any unit (call it U) | The knots to check. | Any numbers. |
| `min_points` | one cell (whole number) | none | The least number of knots that you accept. | 0 to 16777216. |

- **Result:** `TRUE` (1) when the grid is good.
- **Errors:** 
  - `#NUM!` (`too_few_points`, status 1): The grid has too few knots. Give at least 2 knots (3 for a periodic spline).
  - `#NUM!` (`not_increasing`, status 2): The knots do not increase. Sort the knots and remove repeated knots.
  - `#NUM!` (`not_finite`, status 3): A number is NaN or infinite. Remove or replace that number.
- **Example:** type the formula in a cell. The result is shown in the cell and in the cells that it fills.

<!-- example -->
```text
=INTERP.CHECK_GRID("x",{0,1,2,4},2)
```

```text
TRUE
```

<!-- example -->
```text
=INTERP.CHECK_GRID("x",{0,2,1,4},2)
```

```text
#NUM!: x: not_increasing (status 2): x
```

- **Method:** It counts the knots, then looks at each knot once.

<a id="check_values"></a>

### CHECK_VALUES

- **In plain words:** Tells you if a list of values is good to use with a list of knots. Use it before you give the values to a function.

- **Call:** `=INTERP.CHECK_VALUES(name, v, len)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `name` | text in quotes | none | The name that an error shows. | Any text. |
| `v` | range of cells | any unit (call it V) | The values to check. | Any order. |
| `len` | one cell (whole number) | none | The length that `v` must have. | 0 to 16777216. |

- **Result:** `TRUE` (1) when the values are good.
- **Errors:** 
  - `#NUM!` (`length_mismatch`, status 4): Two lists have different lengths. Give lists with the same length.
  - `#NUM!` (`not_finite`, status 3): A number is NaN or infinite. Remove or replace that number.
- **Example:** type the formula in a cell. The result is shown in the cell and in the cells that it fills.

<!-- example -->
```text
=INTERP.CHECK_VALUES("y",{0,2,1,5},4)
```

```text
TRUE
```

<!-- example -->
```text
=INTERP.CHECK_VALUES("y",{0,2,1,5},3)
```

```text
#NUM!: y: length_mismatch (status 4): y
```

- **Method:** It compares the length, then looks at each value once.

<a id="find_interval"></a>

### FIND_INTERVAL

- **In plain words:** Tells you which piece of the knot list holds your point. Use it when you write your own code to pick a piece.

- **Call:** `=INTERP.FIND_INTERVAL(x, t)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | range of cells | any unit (call it U) | The places where you know the value. | At least 2, all finite, strictly increasing. |
| `t` | one cell (number) | any unit (call it U) | Where to calculate. | Any number. A point outside the knots gives an end piece. |

- **Result:** The number of the piece, counted from 0. In MATLAB it has the shape of `t`.
- **Errors:** none. The function does not check its grid: use `INTERP.CHECK_GRID` first.
- **Example:** type the formula in a cell. The result is shown in the cell and in the cells that it fills.

<!-- example -->
```text
=INTERP.FIND_INTERVAL({0,1,2,4},3)
```

```text
2.00000000000
```

- **Method:** It does a binary search (it halves the search range again and again).

<a id="linear_eval"></a>

### LINEAR_EVAL

- **In plain words:** Gives you the value and the steepness of the line at one point, in one call.

- **Call:** `=INTERP.LINEAR_EVAL(x, y, t, extrapolate=0)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | range of cells | any unit (call it U) | The places where you know the value. | At least 2, all finite, strictly increasing. |
| `y` | range of cells | any unit (call it V) | One value for each knot. | All finite. Same length as `x`. |
| `t` | one cell (number) | any unit (call it U) | Where to calculate. | Finite. Inside the knots when `extrapolate` is 0. |
| `extrapolate` | one cell (number), optional | none | 0: a point outside the knots is an error. 1: continue the end piece. | Only 0 or 1. Optional in MATLAB and in the Office add-in; the default is 0. |

- **Result:** One row: `[value, slope]`.
- **Errors:** 
  - `#NUM!` (`outside_grid`, status 7): A point is outside the knots and `extrapolate` is 0. Use a point inside the knots, or set `extrapolate` to 1.
  - `#NUM!` (`too_few_points`, status 1): The grid has too few knots. Give at least 2 knots (3 for a periodic spline).
  - `#NUM!` (`not_increasing`, status 2): The knots do not increase. Sort the knots and remove repeated knots.
  - `#NUM!` (`not_finite`, status 3): A number is NaN or infinite. Remove or replace that number.
  - `#NUM!` (`length_mismatch`, status 4): Two lists have different lengths. Give lists with the same length.
  - `#VALUE!` (`bad_call`, status 100): `extrapolate` or `end` is not an allowed number. Use one of the numbers in the Inputs table.
- **Example:** type the formula in a cell. The result is shown in the cell and in the cells that it fills.

<!-- example -->
```text
=INTERP.LINEAR_EVAL({0,1,2,4},{0,2,1,5},3)
```

```text
3.00000000000, 2.00000000000
```

- **Method:** It finds the piece, then uses the line of that piece.

<a id="linear_integral"></a>

### LINEAR_INTEGRAL

- **In plain words:** Tells you the area under the line between two points. Use it for a total, such as the distance when you know the speed.

- **Call:** `=INTERP.LINEAR_INTEGRAL(x, y, a, b, extrapolate=0)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | range of cells | any unit (call it U) | The places where you know the value. | At least 2, all finite, strictly increasing. |
| `y` | range of cells | any unit (call it V) | One value for each knot. | All finite. Same length as `x`. |
| `a` | one cell (number) | any unit (call it U) | Start of the range. | Finite. Inside the knots when `extrapolate` is 0. |
| `b` | one cell (number) | any unit (call it U) | End of the range. It may be smaller than `a`. | Finite. Inside the knots when `extrapolate` is 0. |
| `extrapolate` | one cell (number), optional | none | 0: a point outside the knots is an error. 1: continue the end piece. | Only 0 or 1. Optional in MATLAB and in the Office add-in; the default is 0. |

- **Result:** The integral (unit V times U).
- **Errors:** 
  - `#NUM!` (`outside_grid`, status 7): A point is outside the knots and `extrapolate` is 0. Use a point inside the knots, or set `extrapolate` to 1.
  - `#NUM!` (`too_few_points`, status 1): The grid has too few knots. Give at least 2 knots (3 for a periodic spline).
  - `#NUM!` (`not_increasing`, status 2): The knots do not increase. Sort the knots and remove repeated knots.
  - `#NUM!` (`not_finite`, status 3): A number is NaN or infinite. Remove or replace that number.
  - `#NUM!` (`length_mismatch`, status 4): Two lists have different lengths. Give lists with the same length.
  - `#VALUE!` (`bad_call`, status 100): `extrapolate` or `end` is not an allowed number. Use one of the numbers in the Inputs table.
- **Example:** type the formula in a cell. The result is shown in the cell and in the cells that it fills.

<!-- example -->
```text
=INTERP.LINEAR_INTEGRAL({0,1,2,4},{0,2,1,5},0,4)
```

```text
8.50000000000
```

- **Method:** It adds the exact area of each piece (a trapezoid) between the two points.

<a id="cubic_eval"></a>

### PiecewiseCubic::eval

Excel name: `INTERP.CUBIC_EVAL`

- **In plain words:** Gives you the value, the slope and the bend of the curve at one point, in one call.

- **Call:** `=INTERP.CUBIC_EVAL(x, y, d, t, extrapolate=0)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | range of cells | any unit (call it U) | The places where you know the value. | At least 2, all finite, strictly increasing. |
| `y` | range of cells | any unit (call it V) | One value for each knot. | All finite. Same length as `x`. |
| `d` | range of cells | V per U | The slope at each knot. Use a slope function to make it. | All finite. Same length as `x`. |
| `t` | one cell (number) | any unit (call it U) | Where to calculate. | Finite. Inside the knots when `extrapolate` is 0. |
| `extrapolate` | one cell (number), optional | none | 0: a point outside the knots is an error. 1: continue the end piece. | Only 0 or 1. Optional in MATLAB and in the Office add-in; the default is 0. |

- **Result:** One row: `[value, slope, second derivative]`.
- **Errors:** 
  - `#NUM!` (`outside_grid`, status 7): A point is outside the knots and `extrapolate` is 0. Use a point inside the knots, or set `extrapolate` to 1.
  - `#NUM!` (`too_few_points`, status 1): The grid has too few knots. Give at least 2 knots (3 for a periodic spline).
  - `#NUM!` (`not_increasing`, status 2): The knots do not increase. Sort the knots and remove repeated knots.
  - `#NUM!` (`not_finite`, status 3): A number is NaN or infinite. Remove or replace that number.
  - `#NUM!` (`length_mismatch`, status 4): Two lists have different lengths. Give lists with the same length.
  - `#VALUE!` (`bad_call`, status 100): `extrapolate` or `end` is not an allowed number. Use one of the numbers in the Inputs table.
- **Example:** type the formula in a cell. The result is shown in the cell and in the cells that it fills.

<!-- example -->
```text
=INTERP.CUBIC_EVAL({0,1,2,4},{0,2,1,5},INTERP.CUBIC_SPLINE_SLOPES({0,1,2,4},{0,2,1,5},0,0,0),3)
```

```text
0.750000000000, 1.37500000000, 4.50000000000
```

- **Method:** It finds the piece and evaluates its cubic and the derivatives of the cubic.

<a id="cubic_integral"></a>

### PiecewiseCubic::integral

Excel name: `INTERP.CUBIC_INTEGRAL`

- **In plain words:** Tells you the area under the curve between two points.

- **Call:** `=INTERP.CUBIC_INTEGRAL(x, y, d, a, b, extrapolate=0)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | range of cells | any unit (call it U) | The places where you know the value. | At least 2, all finite, strictly increasing. |
| `y` | range of cells | any unit (call it V) | One value for each knot. | All finite. Same length as `x`. |
| `d` | range of cells | V per U | The slope at each knot. Use a slope function to make it. | All finite. Same length as `x`. |
| `a` | one cell (number) | any unit (call it U) | Start of the range. | Finite. Inside the knots when `extrapolate` is 0. |
| `b` | one cell (number) | any unit (call it U) | End of the range. It may be smaller than `a`. | Finite. Inside the knots when `extrapolate` is 0. |
| `extrapolate` | one cell (number), optional | none | 0: a point outside the knots is an error. 1: continue the end piece. | Only 0 or 1. Optional in MATLAB and in the Office add-in; the default is 0. |

- **Result:** The integral (unit V times U).
- **Errors:** 
  - `#NUM!` (`outside_grid`, status 7): A point is outside the knots and `extrapolate` is 0. Use a point inside the knots, or set `extrapolate` to 1.
  - `#NUM!` (`too_few_points`, status 1): The grid has too few knots. Give at least 2 knots (3 for a periodic spline).
  - `#NUM!` (`not_increasing`, status 2): The knots do not increase. Sort the knots and remove repeated knots.
  - `#NUM!` (`not_finite`, status 3): A number is NaN or infinite. Remove or replace that number.
  - `#NUM!` (`length_mismatch`, status 4): Two lists have different lengths. Give lists with the same length.
  - `#VALUE!` (`bad_call`, status 100): `extrapolate` or `end` is not an allowed number. Use one of the numbers in the Inputs table.
- **Example:** type the formula in a cell. The result is shown in the cell and in the cells that it fills.

<!-- example -->
```text
=INTERP.CUBIC_INTEGRAL({0,1,2,4},{0,2,1,5},INTERP.CUBIC_SPLINE_SLOPES({0,1,2,4},{0,2,1,5},0,0,0),0,4)
```

```text
6.00000000000
```

- **Method:** It adds the exact integral of the cubic of each piece between the two points.

<a id="cubic_spline_slopes"></a>

### CUBIC_SPLINE_SLOPES

- **In plain words:** Makes the slopes of the smoothest curve through your points (a cubic spline: the curve bends without a jump in its slope or its bend). Use it for smooth data without noise.

- **Call:** `=INTERP.CUBIC_SPLINE_SLOPES(x, y, end=0, left=0, right=0)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | range of cells | any unit (call it U) | The places where you know the value. | At least 2, all finite, strictly increasing. |
| `y` | range of cells | any unit (call it V) | One value for each knot. | All finite. Same length as `x`. |
| `end` | one cell (number), optional (default 0) | none | How the curve ends: 0 not-a-knot, 1 natural, 2 clamped (`left` and `right` are slopes), 3 second derivatives given. | 0, 1, 2 or 3. |
| `left` | one cell (number), optional (default 0) | V per U (kind 2) or V per U squared (kind 3) | Value at the left end. | Finite. Use 0 when kind is 0 or 1. |
| `right` | one cell (number), optional (default 0) | same as `left` | Value at the right end. | Finite. Use 0 when kind is 0 or 1. |

- **Result:** One slope for each knot (unit V per U), as a column in MATLAB and in a column of cells in Excel.
- **Errors:** 
  - `#NUM!` (`too_few_points`, status 1): The grid has too few knots. Give at least 2 knots (3 for a periodic spline).
  - `#NUM!` (`not_increasing`, status 2): The knots do not increase. Sort the knots and remove repeated knots.
  - `#NUM!` (`not_finite`, status 3): A number is NaN or infinite. Remove or replace that number.
  - `#NUM!` (`length_mismatch`, status 4): Two lists have different lengths. Give lists with the same length.
  - `#NUM!` (`invalid_input`, status 6): An input has a bad value (for example a bad selector number). Use a value that the Inputs table allows.
  - `#NUM!` (`out_of_range`, status 8): A result is too large for the number type. Use smaller values or double precision.
  - `#VALUE!` (`bad_call`, status 100): `extrapolate` or `end` is not an allowed number. Use one of the numbers in the Inputs table.
- **Example:** type the formula in a cell. The result is shown in the cell and in the cells that it fills.

<!-- example -->
```text
=INTERP.CUBIC_SPLINE_SLOPES({0,1,2,4},{0,2,1,5},0,0,0)
```

```text
4.75000000000; -0.125000000000; -1.25000000000; 7.75000000000
```

- **Method:** It solves a tridiagonal system of equations for the slopes (the Thomas method).

<a id="periodic_spline_slopes"></a>

### PERIODIC_SPLINE_SLOPES

- **In plain words:** Makes the slopes for data that repeat, such as the hour of the day or an angle. The curve joins smoothly where the data wrap around.

- **Call:** `=INTERP.PERIODIC_SPLINE_SLOPES(x, y)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | range of cells | any unit (call it U) | The places where you know the value. | At least 3, finite, strictly increasing. |
| `y` | range of cells | any unit (call it V) | One value for each knot. | Finite. The first and the last value must be equal. |

- **Result:** One slope for each knot (unit V per U), as a column.
- **Errors:** 
  - `#NUM!` (`too_few_points`, status 1): The grid has too few knots. Give at least 2 knots (3 for a periodic spline).
  - `#NUM!` (`not_increasing`, status 2): The knots do not increase. Sort the knots and remove repeated knots.
  - `#NUM!` (`not_finite`, status 3): A number is NaN or infinite. Remove or replace that number.
  - `#NUM!` (`length_mismatch`, status 4): Two lists have different lengths. Give lists with the same length.
  - `#NUM!` (`invalid_input`, status 6): An input has a bad value (for example a bad selector number). Use a value that the Inputs table allows.
- **Example:** type the formula in a cell. The result is shown in the cell and in the cells that it fills.

<!-- example -->
```text
=INTERP.PERIODIC_SPLINE_SLOPES({0,1,2,3},{0,1,0,0})
```

```text
1.00000000000; 2.77555756156e-17; -1.00000000000; 1.00000000000
```

- **Method:** It solves a cyclic tridiagonal system of equations for the slopes.

<a id="pchip_slopes"></a>

### PCHIP_SLOPES

- **In plain words:** Makes slopes that never let the curve overshoot your data. Use it when the data only go up or only go down, such as a running total.

- **Call:** `=INTERP.PCHIP_SLOPES(x, y)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | range of cells | any unit (call it U) | The places where you know the value. | At least 2, all finite, strictly increasing. |
| `y` | range of cells | any unit (call it V) | One value for each knot. | All finite. Same length as `x`. |

- **Result:** One slope for each knot (unit V per U), as a column.
- **Errors:** 
  - `#NUM!` (`too_few_points`, status 1): The grid has too few knots. Give at least 2 knots (3 for a periodic spline).
  - `#NUM!` (`not_increasing`, status 2): The knots do not increase. Sort the knots and remove repeated knots.
  - `#NUM!` (`not_finite`, status 3): A number is NaN or infinite. Remove or replace that number.
  - `#NUM!` (`length_mismatch`, status 4): Two lists have different lengths. Give lists with the same length.
- **Example:** type the formula in a cell. The result is shown in the cell and in the cells that it fills.

<!-- example -->
```text
=INTERP.PCHIP_SLOPES({0,1,2,4},{0,2,1,5})
```

```text
3.50000000000; 0.00000000000; 0.00000000000; 4.00000000000
```

- **Method:** It uses a weighted mean of the neighbour secants (the lines between points), and it sets a slope to 0 where the data change direction.

<a id="akima_slopes"></a>

### AKIMA_SLOPES

- **In plain words:** Makes slopes that follow local changes of the data and are not pulled by a far point. Use it for data with a bump.

- **Call:** `=INTERP.AKIMA_SLOPES(x, y)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | range of cells | any unit (call it U) | The places where you know the value. | At least 2, all finite, strictly increasing. |
| `y` | range of cells | any unit (call it V) | One value for each knot. | All finite. Same length as `x`. |

- **Result:** One slope for each knot (unit V per U), as a column.
- **Errors:** 
  - `#NUM!` (`too_few_points`, status 1): The grid has too few knots. Give at least 2 knots (3 for a periodic spline).
  - `#NUM!` (`not_increasing`, status 2): The knots do not increase. Sort the knots and remove repeated knots.
  - `#NUM!` (`not_finite`, status 3): A number is NaN or infinite. Remove or replace that number.
  - `#NUM!` (`length_mismatch`, status 4): Two lists have different lengths. Give lists with the same length.
- **Example:** type the formula in a cell. The result is shown in the cell and in the cells that it fills.

<!-- example -->
```text
=INTERP.AKIMA_SLOPES({0,1,2,4},{0,2,1,5})
```

```text
3.50000000000; 0.500000000000; 0.500000000000; 3.50000000000
```

- **Method:** It uses the Akima (1970) weighted mean of the nearby secants.

<a id="makima_slopes"></a>

### MAKIMA_SLOPES

- **In plain words:** Makes slopes like Akima, with less overshoot on flat parts. Use it for data with flat parts and bumps.

- **Call:** `=INTERP.MAKIMA_SLOPES(x, y)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | range of cells | any unit (call it U) | The places where you know the value. | At least 2, all finite, strictly increasing. |
| `y` | range of cells | any unit (call it V) | One value for each knot. | All finite. Same length as `x`. |

- **Result:** One slope for each knot (unit V per U), as a column.
- **Errors:** 
  - `#NUM!` (`too_few_points`, status 1): The grid has too few knots. Give at least 2 knots (3 for a periodic spline).
  - `#NUM!` (`not_increasing`, status 2): The knots do not increase. Sort the knots and remove repeated knots.
  - `#NUM!` (`not_finite`, status 3): A number is NaN or infinite. Remove or replace that number.
  - `#NUM!` (`length_mismatch`, status 4): Two lists have different lengths. Give lists with the same length.
- **Example:** type the formula in a cell. The result is shown in the cell and in the cells that it fills.

<!-- example -->
```text
=INTERP.MAKIMA_SLOPES({0,1,2,4},{0,2,1,5})
```

```text
2.80769230769; 0.0500000000000; 0.0500000000000; 2.80769230769
```

- **Method:** It uses the modified Akima weights.

<a id="linear_values_sorted"></a>

### LINEAR_VALUES_SORTED

- **In plain words:** Gives you the values of a `Linear` curve at many points that are already in order.

- **Call:** `=INTERP.LINEAR_VALUES_SORTED(x, y, t, extrapolate=0)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | range of cells | any unit (call it U) | The places where you know the value. | At least 2, all finite, strictly increasing. |
| `y` | range of cells | any unit (call it V) | One value for each knot. | All finite. Same length as `x`. |
| `t` | range of cells, in order | any unit (call it U) | Where to calculate. | Finite, in order from small to large (repeats are allowed). Inside the knots when `extrapolate` is 0. |
| `extrapolate` | one cell (number), optional | none | 0: a point outside the knots is an error. 1: continue the end piece. | Only 0 or 1. Optional in MATLAB and in the Office add-in; the default is 0. |

- **Result:** One value for each point (unit V), as a column.
- **Errors:** 
  - `#NUM!` (`outside_grid`, status 7): A point is outside the knots and `extrapolate` is 0. Use a point inside the knots, or set `extrapolate` to 1.
  - `#NUM!` (`invalid_input`, status 6): An input has a bad value (for example a bad selector number). Use a value that the Inputs table allows.
  - `#NUM!` (`too_few_points`, status 1): The grid has too few knots. Give at least 2 knots (3 for a periodic spline).
  - `#NUM!` (`not_increasing`, status 2): The knots do not increase. Sort the knots and remove repeated knots.
  - `#NUM!` (`not_finite`, status 3): A number is NaN or infinite. Remove or replace that number.
  - `#NUM!` (`length_mismatch`, status 4): Two lists have different lengths. Give lists with the same length.
  - `#VALUE!` (`bad_call`, status 100): `extrapolate` or `end` is not an allowed number. Use one of the numbers in the Inputs table.
- **Example:** type the formula in a cell. The result is shown in the cell and in the cells that it fills.

<!-- example -->
```text
=INTERP.LINEAR_VALUES_SORTED({0,1,2,4},{0,2,1,5},{1,3,4})
```

```text
2.00000000000; 3.00000000000; 5.00000000000
```

- **Method:** It walks forward along the knots once, so it needs time in proportion to the knots plus the points.

<a id="cubic_values_sorted"></a>

### CUBIC_VALUES_SORTED

- **In plain words:** Gives you the values of a `PiecewiseCubic` curve at many points that are already in order.

- **Call:** `=INTERP.CUBIC_VALUES_SORTED(x, y, d, t, extrapolate=0)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | range of cells | any unit (call it U) | The places where you know the value. | At least 2, all finite, strictly increasing. |
| `y` | range of cells | any unit (call it V) | One value for each knot. | All finite. Same length as `x`. |
| `d` | range of cells | V per U | The slope at each knot. Use a slope function to make it. | All finite. Same length as `x`. |
| `t` | range of cells, in order | any unit (call it U) | Where to calculate. | Finite, in order from small to large (repeats are allowed). Inside the knots when `extrapolate` is 0. |
| `extrapolate` | one cell (number), optional | none | 0: a point outside the knots is an error. 1: continue the end piece. | Only 0 or 1. Optional in MATLAB and in the Office add-in; the default is 0. |

- **Result:** One value for each point (unit V), as a column.
- **Errors:** 
  - `#NUM!` (`outside_grid`, status 7): A point is outside the knots and `extrapolate` is 0. Use a point inside the knots, or set `extrapolate` to 1.
  - `#NUM!` (`invalid_input`, status 6): An input has a bad value (for example a bad selector number). Use a value that the Inputs table allows.
  - `#NUM!` (`too_few_points`, status 1): The grid has too few knots. Give at least 2 knots (3 for a periodic spline).
  - `#NUM!` (`not_increasing`, status 2): The knots do not increase. Sort the knots and remove repeated knots.
  - `#NUM!` (`not_finite`, status 3): A number is NaN or infinite. Remove or replace that number.
  - `#NUM!` (`length_mismatch`, status 4): Two lists have different lengths. Give lists with the same length.
  - `#VALUE!` (`bad_call`, status 100): `extrapolate` or `end` is not an allowed number. Use one of the numbers in the Inputs table.
- **Example:** type the formula in a cell. The result is shown in the cell and in the cells that it fills.

<!-- example -->
```text
=INTERP.CUBIC_VALUES_SORTED({0,1,2,4},{0,2,1,5},INTERP.CUBIC_SPLINE_SLOPES({0,1,2,4},{0,2,1,5},0,0,0),{1,3,4})
```

```text
2.00000000000; 0.750000000000; 5.00000000000
```

- **Method:** It walks forward along the knots once, so it needs time in proportion to the knots plus the points.

<a id="bilinear"></a>

### BILINEAR

- **In plain words:** Tells you the height of a surface at one point when you know the heights on a grid. It is simple and fast, and the surface has creases.

- **Call:** `=INTERP.BILINEAR(x, y, z, p, extrapolate=0)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | range of cells | any unit (X) | Grid lines along the first direction. | At least 2, finite, strictly increasing. |
| `y` | range of cells | any unit (Y) | Grid lines along the second direction. | At least 2, finite, strictly increasing. |
| `z` | range, `nx` rows by `ny` columns | any unit (Z) | `z(i,j)` is the value at `(x(i), y(j))`. | All finite. |
| `p` | range of 2 cells | X and Y | Where to calculate. | Two finite numbers. Inside both axes when `extrapolate` is 0. |
| `extrapolate` | one cell (number), optional | none | 0: a point outside the knots is an error. 1: continue the end piece. | Only 0 or 1. Optional in MATLAB and in the Office add-in; the default is 0. |

- **Result:** One row: `[value, dz/dx, dz/dy]`.
- **Errors:** 
  - `#NUM!` (`outside_grid`, status 7): A point is outside the knots and `extrapolate` is 0. Use a point inside the knots, or set `extrapolate` to 1.
  - `#NUM!` (`too_few_points`, status 1): The grid has too few knots. Give at least 2 knots (3 for a periodic spline).
  - `#NUM!` (`not_increasing`, status 2): The knots do not increase. Sort the knots and remove repeated knots.
  - `#NUM!` (`not_finite`, status 3): A number is NaN or infinite. Remove or replace that number.
  - `#NUM!` (`length_mismatch`, status 4): Two lists have different lengths. Give lists with the same length.
  - `#VALUE!` (`bad_call`, status 100): `extrapolate` or `end` is not an allowed number. Use one of the numbers in the Inputs table.
- **Example:** type the formula in a cell. The result is shown in the cell and in the cells that it fills.

<!-- example -->
```text
=INTERP.BILINEAR({0,2},{0,3},{0,9;-2,7},{0.5,1.5})
```

```text
4.00000000000, -1.00000000000, 3.00000000000
```

- **Method:** It does linear interpolation in one direction, then in the other.

<a id="bicubic_slopes"></a>

### BICUBIC_SLOPES

- **In plain words:** Makes the slopes that `bicubic` needs. Call it once for each grid.

- **Call:** `=INTERP.BICUBIC_SLOPES(x, y, z)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | range of cells | any unit (X) | Grid lines along the first direction. | At least 2, finite, strictly increasing. |
| `y` | range of cells | any unit (Y) | Grid lines along the second direction. | At least 2, finite, strictly increasing. |
| `z` | range, `nx` rows by `ny` columns | any unit (Z) | `z(i,j)` is the value at `(x(i), y(j))`. | All finite. |

- **Result:** A column of `3*nx*ny` numbers: all `zx` (Z per X), then all `zy` (Z per Y), then all `zxy` (Z per X and Y). Pass it unchanged to `bicubic`.
- **Errors:** 
  - `#NUM!` (`too_few_points`, status 1): The grid has too few knots. Give at least 2 knots (3 for a periodic spline).
  - `#NUM!` (`not_increasing`, status 2): The knots do not increase. Sort the knots and remove repeated knots.
  - `#NUM!` (`not_finite`, status 3): A number is NaN or infinite. Remove or replace that number.
  - `#NUM!` (`length_mismatch`, status 4): Two lists have different lengths. Give lists with the same length.
- **Example:** type the formula in a cell. The result is shown in the cell and in the cells that it fills.

<!-- example -->
```text
=INTERP.BICUBIC_SLOPES({0,1,2},{0,1,2},{0,1,4;1,2,5;4,5,8})
```

```text
0.00000000000; 0.00000000000; 0.00000000000; 2.00000000000; 2.00000000000; 2.00000000000; 4.00000000000; 4.00000000000; 4.00000000000; 0.00000000000; 2.00000000000; 4.00000000000; 0.00000000000; 2.00000000000; 4.00000000000; 0.00000000000; 2.00000000000; 4.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000
```

- **Method:** It fits a not-a-knot cubic spline along each row and each column.

<a id="bicubic"></a>

### BICUBIC

- **In plain words:** Tells you the height of a smooth surface at one point when you know the heights on a grid. Use it when a surface with creases is not good enough.

- **Call:** `=INTERP.BICUBIC(x, y, z, slopes, p, extrapolate=0)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | range of cells | any unit (X) | Grid lines along the first direction. | At least 2, finite, strictly increasing. |
| `y` | range of cells | any unit (Y) | Grid lines along the second direction. | At least 2, finite, strictly increasing. |
| `z` | range, `nx` rows by `ny` columns | any unit (Z) | `z(i,j)` is the value at `(x(i), y(j))`. | All finite. |
| `slopes` | range of cells, as returned by `BICUBIC_SLOPES` | Z/X, Z/Y, Z/(X*Y) | The output of `bicubic_slopes` for the same grid. | `3*nx*ny` finite numbers. |
| `p` | range of 2 cells | X and Y | Where to calculate. | Two finite numbers. Inside both axes when `extrapolate` is 0. |
| `extrapolate` | one cell (number), optional | none | 0: a point outside the knots is an error. 1: continue the end piece. | Only 0 or 1. Optional in MATLAB and in the Office add-in; the default is 0. |

- **Result:** One row: `[value, dz/dx, dz/dy]`.
- **Errors:** 
  - `#NUM!` (`outside_grid`, status 7): A point is outside the knots and `extrapolate` is 0. Use a point inside the knots, or set `extrapolate` to 1.
  - `#NUM!` (`too_few_points`, status 1): The grid has too few knots. Give at least 2 knots (3 for a periodic spline).
  - `#NUM!` (`not_increasing`, status 2): The knots do not increase. Sort the knots and remove repeated knots.
  - `#NUM!` (`not_finite`, status 3): A number is NaN or infinite. Remove or replace that number.
  - `#NUM!` (`length_mismatch`, status 4): Two lists have different lengths. Give lists with the same length.
  - `#VALUE!` (`bad_call`, status 100): `extrapolate` or `end` is not an allowed number. Use one of the numbers in the Inputs table.
- **Example:** type the formula in a cell. The result is shown in the cell and in the cells that it fills.

<!-- example -->
```text
=INTERP.BICUBIC({0,1,2},{0,1,2},{0,1,4;1,2,5;4,5,8},INTERP.BICUBIC_SLOPES({0,1,2},{0,1,2},{0,1,4;1,2,5;4,5,8}),{0.5,1.5})
```

```text
2.50000000000, 1.00000000000, 3.00000000000
```

- **Method:** It evaluates a cubic patch (a small surface piece) built from the values and the slopes at the four corners of the cell.


## Errors

A formula that fails shows a worksheet error in the cell:

| Cell error | Cause |
|---|---|
| `#NUM!` | The input is bad: too few knots, knots that do not increase, a number that is not finite, lists of different lengths, a point outside the knots with `extrapolate` 0, or a result that is too large (core statuses 1 to 8). |
| `#VALUE!` | A selector number is not allowed (`bad_call`, status 100), for example `extrapolate` 2. |

Hover over the cell to read the message: `<input>: <status name> (status <number>)`. Each function section lists its causes. The message that Excel passes to `CustomFunctions.Error` is:
`<input>: <wrapper message>`. The wrapper message starts with the status name and
number, followed by any input name and reason. Input may be empty; `CHECK_GRID`
and `CHECK_VALUES` preserve the caller's `name`. The adapter supports `#N/A`, but
no current status maps to it. Other exceptions pass through; a wasm panic traps.

## Number types

The Office add-in uses double precision only (the 64-bit floating-point number of Excel). It has no single-precision form. The library assigns no physical units and does no unit conversion: `U` and `V` stand for the unit of the coordinates and of the values; `X`, `Y` and `Z` stand for the units of a surface. Counts, indices and selector numbers have no unit.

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

Use `=INTERP.<NAME>(...)`. Ranges flatten row by row. Slopes and batch results fill a column; evaluation results fill a row. Leave the cells below or to the right empty, or Excel shows `#SPILL!`. At an interior knot, the piece on its right gives the cubic second derivative. Counts, products and lists are limited to 16777216 values.

## Accuracy

The tests compared each result of the library with an answer that was worked out in a separate way (exact fractions, and a second calculation with 60 digits). The [validation report](https://github.com/ricemath/ricemath-interp/blob/main/docs/validation-report.json) lists 5872 checked rows for the double type (`f64`) and the single type (`f32`). For each row the test divides the error by the error that is allowed for that row. A value of 1 or less passes. The largest value was 0.1254 for double and 0.1215 for single, so every row passed with a wide margin. This add-in returns the same numbers as the Rust library for the same inputs; the tests replay the checked rows through the add-in code.

## Release notes

- **Unreleased:** this page now documents every function with its formula, inputs, result, errors and a checked example.
- **0.1.1 (2026-12-08):** the library is a fix release of 0.1.0; the functions are the same.
- **0.1.0:** first release of the library. The Excel add-ins are only in this repository, in no registry or store: build them from a checkout.

The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-interp/blob/main/CHANGELOG.md).

## Help

Report a fault or ask a question on the [issues page](https://github.com/ricemath/ricemath-interp/issues).

## Technical notes

### How it works

The manifest declares `INTERP` and the shared runtime page `excel/src/functions.html`.
The page loads Office.js and compiled `register.js`. After `Office.onReady`, it
fetches `ricemath_interp_wasm.wasm`, calls `load` and `setEngine`, installs the
Office error adapter and associates every metadata id with its function.
`excel/generated/functions.json` comes from JSDoc declarations and return types
in `excel/src/functions.ts`; regenerate with `node excel/tools/addin.mjs functions-json`
and verify with `--check`. Do not edit it by hand. Worksheet functions flatten
ranges and call `engine().f64` in `wasm/js/interp.js`. Rust `wasm/` dispatches to
the core and returns numbers through WebAssembly memory, using one shared instance.

### Argument table with the Rust names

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

### Lint and tests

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

`docs.test.ts` checks example output, source, metadata ids and altered-line
messages. Each documentation test runs in less than one minute.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-interp/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-interp/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
