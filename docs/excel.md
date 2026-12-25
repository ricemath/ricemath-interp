# INTERP, for Excel

**Languages:** [Rust](https://github.com/ricemath/ricemath-interp/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-interp/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-interp/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-interp/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-interp/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-interp/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-interp/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-interp/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-interp/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-interp/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-interp/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-interp/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-interp/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-interp/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-interp/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-interp/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-interp/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-interp/blob/main/docs/pages/under-construction.md#vb)

Sometimes you know a value at only a few places. For example, you measure the temperature at 8:00, 12:00 and 16:00. You want to know the temperature at 10:30. This library works out that missing value. This is called interpolation. It also tells you how fast the value changes, and the total amount that builds up over a range. Engineers, scientists and programmers use it for sensor data, tables and curves. Example: you have the speed of a car at every 10 seconds. You ask the library for the speed at 25 seconds, and for the distance that the car drove in the first minute. The library checks your numbers and gives you an error, not a wrong answer, when they are bad.

## Install

Choose one add-in. Both use the name INTERP; load only one at a time.

- **Office add-in:** functions run in a web runtime. Use it on Excel web, Mac or Windows with CustomFunctionsRuntime and SharedRuntime support. The manifest requires CustomFunctionsRuntime 1.1 and SharedRuntime 1.1. It needs an HTTPS server.
- **XLL:** a native library loaded into 64-bit Excel for Windows. It needs no web server. It has eleven functions; the Office add-in also has curve evaluation, integrals and sorted batches. Use Excel with dynamic arrays for spilled results (one formula fills adjacent cells). No minimum Excel build is certified here.

Neither add-in has a package registry release. Build from this checkout.
There is no import statement: enable the add-in, then type =INTERP.NAME(...) in a cell.

### Office add-in

Install the tools, serve the files over HTTPS, then upload the manifest into Excel.
A manifest is the file that tells Excel where to load the add-in.
HTTPS is an encrypted web connection. Use a certificate that your computer trusts.

1. Install Rust with its wasm32-unknown-unknown target, Node 22 or later and TypeScript. From the checkout root, build the module:

   ```sh
   nice -n 10 cargo build --offline --locked -j 2 --release --target wasm32-unknown-unknown -p ricemath-interp-wasm
   mkdir -p target/wasm
   cp target/wasm32-unknown-unknown/release/ricemath_interp_wasm.wasm target/wasm/ricemath_interp_wasm.wasm
   ```

   The offline build needs the locked dependencies in the Cargo cache.
2. Put the host tools below on PATH, then build:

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

### XLL

Build from the checkout with the Rust x86_64-pc-windows-gnu target and mingw-w64 compiler installed.
The full gate also needs Wine and the repository lint tools:

```sh
nice -n 10 tools/gate.sh
```

Check that the XLL build ran; a SKIPPED message does not produce an add-in.
The output is target/xll/ricemath_interp.xll.
On Windows, copy it to a trusted folder. In file Properties, select Unblock if shown.
In Excel, open File > Options > Add-ins. Select Excel Add-ins > Go > Browse.
Select the XLL and enable it. Load only one INTERP add-in.

See the [XLL instructions](https://github.com/ricemath/ricemath-interp/blob/main/docs/excel-xll.md#build).
They cover the Windows compiler, trusted folder, Unblock option and Excel Add-ins dialog.
The XLL is unsigned. Local policy can prevent loading it.

## Quick start

Type each formula in an empty cell. The first returns a value and its slope.
The second asks for a point outside the grid and shows an error.
These formulas use US separators. Adapt separators for your Excel locale.

<!-- replay-example -->
```excel
=INTERP.LINEAR_EVAL({0,1,2},{12,14,18},0.5,0)
```

```text
13.0000000000, 2.00000000000
```

<!-- replay-example -->
```excel
=INTERP.LINEAR_EVAL({0,1,2},{12,14,18},3,0)
```

```text
#NUM!
```

## Functions

The library does not convert units. In one dimension, `U` is the knot unit and `V` is the value unit.
For example, use hours for `U` and degrees Celsius for `V`.
In two dimensions, `X` and `Y` are axis units and `Z` is the height unit.
A knot is a place where you know a value. A slope is the change in value per unit distance.
A second derivative is the change in slope per unit distance.
An integral is the area under a curve. A cubic uses the third power of distance.
A spline joins cubic pieces smoothly. A secant is the straight line between two points.

The add-in has the functions for derivatives and uncertainty of the library. A table result fills the cells next to the formula (a spill). `INTERPOLATE_U` covers `linear_u`, `cubic_u`, `pchip_u` and `akima_u` (method 0 to 3); the rule-switch flag of PCHIP and Akima is not returned. The cubic functions have an `end` option: 0 for not-a-knot ends, 1 for natural ends.

Use numeric cells or rectangular ranges. Ranges are read row by row.
Leave spill cells empty. Slopes and batches spill down a column in Office; XLL slopes spill across a row.
Evaluation results spill across a row. Integral results occupy one cell.
An nx-by-ny height range stores the value at x row i and y column j.
Office counts, products and argument, result and work lists are limited to 16777216 numbers.
XLL counts are in 0..16777216; results contain 1..16384 numbers and work storage at most 50331648 numbers.
The XLL rejects text, blank and Boolean cells as numeric input.
An interior knot uses the piece on its right for the second derivative.

The functions for grids in 3 and more dimensions and for scattered points (LINEAR_ND to IDW_VALUE) are in the Office add-in; the XLL does not have them yet. In the Office add-in, give the axes of LINEAR_ND, LINEAR_ND_GRAD and NEAREST_ND as one range of knots and one range of axis lengths. Give scattered points one point per row.

The class methods PiecewiseCubic::eval and PiecewiseCubic::integral are exposed as cubic_eval and cubic_integral.

Not in this language: PiecewiseCubic::eval, PiecewiseCubic::integral, Linear::new, Linear::value, Linear::derivative, PiecewiseCubic::new, PiecewiseCubic::value, PiecewiseCubic::derivative, PiecewiseCubic::second_derivative

[check_grid](#check_grid) | [check_values](#check_values) | [find_interval](#find_interval) | [cubic_spline_slopes](#cubic_spline_slopes) | [periodic_spline_slopes](#periodic_spline_slopes) | [pchip_slopes](#pchip_slopes) | [akima_slopes](#akima_slopes) | [makima_slopes](#makima_slopes) | [linear_eval](#linear_eval) | [cubic_eval](#cubic_eval) | [linear_integral](#linear_integral) | [cubic_integral](#cubic_integral) | [linear_values_sorted](#linear_values_sorted) | [cubic_values_sorted](#cubic_values_sorted) | [bilinear](#bilinear) | [bicubic_slopes](#bicubic_slopes) | [bicubic](#bicubic) | [linear_nd](#linear_nd) | [linear_nd_grad](#linear_nd_grad) | [nearest_nd](#nearest_nd) | [linear3](#linear3) | [tricubic_slopes](#tricubic_slopes) | [tricubic](#tricubic) | [rbf_fit](#rbf_fit) | [rbf_value](#rbf_value) | [idw_value](#idw_value)

### CHECK_GRID

**In plain words:** Tells you if a list of knots is good to use. Use it when the list comes from a file or a user.

**Call:** `=INTERP.CHECK_GRID(name, x, min_points)`

Office and XLL. 

**Inputs:**

| Name | Type and size | Unit | Meaning and limits |
|---|---|---|---|
| `name` | text cell | none | Label for errors; ignored by XLL. |
| `x` | numeric range; vector, n entries | U | Knots; finite, strictly increasing; n >= min_points. |
| `min_points` | numeric cell | none | Minimum count; integer 0..16777216; normally 2, or 3 for periodic data. |

**Result:** TRUE on success in Office; numeric 1 in the XLL. No unit.

**Errors:**

`#NUM!`: Too few knots; supply the minimum count. Knots repeat or decrease; put them in strictly increasing order. A grid, value or slope is NaN or infinite; supply finite data. See [Errors](#errors) for host failures and XLL differences.

**Example:**

<!-- replay-example -->
```excel
=INTERP.CHECK_GRID("hours",{0,1,2},2)
```

```text
TRUE
```

**Method:** It counts the knots, then looks at each knot once.

### CHECK_VALUES

**In plain words:** Tells you if a list of values is good to use with a list of knots. Use it before you give the values to a function.

**Call:** `=INTERP.CHECK_VALUES(name, v, len)`

Office and XLL. 

**Inputs:**

| Name | Type and size | Unit | Meaning and limits |
|---|---|---|---|
| `name` | text cell | none | Label for errors; ignored by XLL. |
| `v` | numeric range; vector, any length | any | Values; every entry must be finite. |
| `len` | numeric cell | none | Exact range count; integer 0..16777216. |

**Result:** TRUE on success in Office; numeric 1 in the XLL. No unit.

**Errors:**

`#NUM!`: A value is NaN or infinite; supply finite values. A wrong len also gives #NUM!; match the range count. See [Errors](#errors) for host failures and XLL differences.

**Example:**

<!-- replay-example -->
```excel
=INTERP.CHECK_VALUES("temperature",{12,14,18},3)
```

```text
TRUE
```

**Method:** It compares the length, then looks at each value once.

### FIND_INTERVAL

**In plain words:** Tells you which piece of the knot list holds your point. Use it when you write your own code to pick a piece.

**Call:** `=INTERP.FIND_INTERVAL(x, t)`

Office and XLL. 

**Inputs:**

| Name | Type and size | Unit | Meaning and limits |
|---|---|---|---|
| `x` | numeric range; vector, n entries | U | Knots; finite, strictly increasing; n >= 2. |
| `t` | numeric cell | U | Query; outside points select an end piece. XLL requires a finite number. |

**Result:** One numeric cell: zero-based piece index; no unit.

**Errors:**

`#NUM!`: Too few knots; supply the minimum count. Knots repeat or decrease; put them in strictly increasing order. A grid, value or slope is NaN or infinite; supply finite data. See [Errors](#errors) for host failures and XLL differences.

**Example:**

<!-- replay-example -->
```excel
=INTERP.FIND_INTERVAL({0,1,2},1)
```

```text
1.00000000000
```

**Method:** It does a binary search (it halves the search range again and again).

### CUBIC_SPLINE_SLOPES

**In plain words:** Makes the slopes of the smoothest curve through your points (a cubic spline: the curve bends without a jump in its slope or its bend). Use it for smooth data without noise.

**Call:** `=INTERP.CUBIC_SPLINE_SLOPES(x, y, end, left, right)`

Office and XLL. XLL uses `=INTERP.CUBIC_SPLINE_SLOPES(x,y,{kind,left,right})`; all three end entries are required.

**Inputs:**

| Name | Type and size | Unit | Meaning and limits |
|---|---|---|---|
| `x` | numeric range; vector, n entries | U | Knots; finite, strictly increasing; n >= 2. |
| `y` | numeric range; vector, n entries | V | Known values; finite; exactly one per knot. |
| `end` | numeric cell | none | 0 not-a-knot; 1 natural (zero end bend); 2 clamped (given end slopes); 3 given end bends. |
| `left, right` | numeric range; two scalars | V/U for kind 2; V/U² for kind 3 | Finite end derivatives; supply 0,0 for unused values of kinds 0 and 1. |

**Result:** Column, double-precision cells. n knot slopes, in V/U. The XLL returns one row instead.

**Errors:**

`#NUM!`: Too few knots; supply the minimum count. Knots repeat or decrease; put them in strictly increasing order. A grid, value or slope is NaN or infinite; supply finite data. Array lengths differ; use the sizes in the input table. A result is not finite; rescale the coordinates or values. An end condition is invalid; use the listed kind and finite end values. `#VALUE!` in Office for a bad selector; use the listed integer codes. See [Errors](#errors) for host failures and XLL differences.

**Example:**

<!-- replay-example -->
```excel
=INTERP.CUBIC_SPLINE_SLOPES({0,1,2},{12,14,18},0,0,0)
```

```text
1.00000000000; 3.00000000000; 5.00000000000
```

**Method:** It solves a tridiagonal system of equations for the slopes (the Thomas method).

### PERIODIC_SPLINE_SLOPES

**In plain words:** Makes the slopes for data that repeat, such as the hour of the day or an angle. The curve joins smoothly where the data wrap around.

**Call:** `=INTERP.PERIODIC_SPLINE_SLOPES(x, y)`

Office and XLL. 

**Inputs:**

| Name | Type and size | Unit | Meaning and limits |
|---|---|---|---|
| `x` | numeric range; vector, n entries | U | Finite increasing knots; n >= 3; period = x(end)-x(1). |
| `y` | numeric range; vector, n entries | V | Finite values; y(1) must equal y(end) exactly. Queries do not wrap. |

**Result:** Column, double-precision cells. n knot slopes, in V/U. The XLL returns one row instead.

**Errors:**

`#NUM!`: Too few knots; supply the minimum count. Knots repeat or decrease; put them in strictly increasing order. A grid, value or slope is NaN or infinite; supply finite data. Array lengths differ; use the sizes in the input table. A result is not finite; rescale the coordinates or values. End values differ; make them exactly equal. See [Errors](#errors) for host failures and XLL differences.

**Example:**

<!-- replay-example -->
```excel
=INTERP.PERIODIC_SPLINE_SLOPES({0,1,2},{12,14,12})
```

```text
0.00000000000; 0.00000000000; 0.00000000000
```

**Method:** It solves a cyclic tridiagonal system of equations for the slopes.

### PCHIP_SLOPES

**In plain words:** Makes slopes that never let the curve overshoot your data. Use it when the data only go up or only go down, such as a running total.

**Call:** `=INTERP.PCHIP_SLOPES(x, y)`

Office and XLL. 

**Inputs:**

| Name | Type and size | Unit | Meaning and limits |
|---|---|---|---|
| `x` | numeric range; vector, n entries | U | Knots; finite, strictly increasing; n >= 2. |
| `y` | numeric range; vector, n entries | V | Known values; finite; exactly one per knot. |

**Result:** Column, double-precision cells. n knot slopes, in V/U. The XLL returns one row instead.

**Errors:**

`#NUM!`: Too few knots; supply the minimum count. Knots repeat or decrease; put them in strictly increasing order. A grid, value or slope is NaN or infinite; supply finite data. Array lengths differ; use the sizes in the input table. A result is not finite; rescale the coordinates or values. See [Errors](#errors) for host failures and XLL differences.

**Example:**

<!-- replay-example -->
```excel
=INTERP.PCHIP_SLOPES({0,1,2},{12,14,18})
```

```text
1.00000000000; 2.66666666667; 5.00000000000
```

**Method:** It uses a weighted mean of the neighbour secants (the lines between points), and it sets a slope to 0 where the data change direction.

### AKIMA_SLOPES

**In plain words:** Makes slopes that follow local changes of the data and are not pulled by a far point. Use it for data with a bump.

**Call:** `=INTERP.AKIMA_SLOPES(x, y)`

Office and XLL. 

**Inputs:**

| Name | Type and size | Unit | Meaning and limits |
|---|---|---|---|
| `x` | numeric range; vector, n entries | U | Knots; finite, strictly increasing; n >= 2. |
| `y` | numeric range; vector, n entries | V | Known values; finite; exactly one per knot. |

**Result:** Column, double-precision cells. n knot slopes, in V/U. The XLL returns one row instead.

**Errors:**

`#NUM!`: Too few knots; supply the minimum count. Knots repeat or decrease; put them in strictly increasing order. A grid, value or slope is NaN or infinite; supply finite data. Array lengths differ; use the sizes in the input table. A result is not finite; rescale the coordinates or values. See [Errors](#errors) for host failures and XLL differences.

**Example:**

<!-- replay-example -->
```excel
=INTERP.AKIMA_SLOPES({0,1,2},{12,14,18})
```

```text
1.00000000000; 3.00000000000; 5.00000000000
```

**Method:** It uses the Akima (1970) weighted mean of the nearby secants.

### MAKIMA_SLOPES

**In plain words:** Makes slopes like Akima, with less overshoot on flat parts. Use it for data with flat parts and bumps.

**Call:** `=INTERP.MAKIMA_SLOPES(x, y)`

Office and XLL. 

**Inputs:**

| Name | Type and size | Unit | Meaning and limits |
|---|---|---|---|
| `x` | numeric range; vector, n entries | U | Knots; finite, strictly increasing; n >= 2. |
| `y` | numeric range; vector, n entries | V | Known values; finite; exactly one per knot. |

**Result:** Column, double-precision cells. n knot slopes, in V/U. The XLL returns one row instead.

**Errors:**

`#NUM!`: Too few knots; supply the minimum count. Knots repeat or decrease; put them in strictly increasing order. A grid, value or slope is NaN or infinite; supply finite data. Array lengths differ; use the sizes in the input table. A result is not finite; rescale the coordinates or values. See [Errors](#errors) for host failures and XLL differences.

**Example:**

<!-- replay-example -->
```excel
=INTERP.MAKIMA_SLOPES({0,1,2},{12,14,18})
```

```text
0.750000000000; 2.60000000000; 4.71428571429
```

**Method:** It uses the modified Akima weights.

### LINEAR_EVAL

**In plain words:** Gives you the value and the steepness of the line at one point, in one call.

**Call:** `=INTERP.LINEAR_EVAL(x, y, t, extrapolate)`

Office add-in only.

**Inputs:**

| Name | Type and size | Unit | Meaning and limits |
|---|---|---|---|
| `x` | numeric range; vector, n entries | U | Knots; finite, strictly increasing; n >= 2. |
| `y` | numeric range; vector, n entries | V | Known values; finite; exactly one per knot. |
| `t` | numeric cell | U | Finite query points; inside grid for rule 0. |
| `extrapolate` | numeric cell | none | Optional: 0 rejects points outside the grid (default); 1 continues the end piece. No other code. |

**Result:** One row, in this order: value (V), d1 (V/U).

**Errors:**

`#NUM!`: Too few knots; supply the minimum count. Knots repeat or decrease; put them in strictly increasing order. A grid, value or slope is NaN or infinite; supply finite data. Array lengths differ; use the sizes in the input table. A result is not finite; rescale the coordinates or values. A query or limit is not finite; supply finite coordinates. A query or limit is outside; correct it or use extrapolate=1. `#VALUE!` in Office for a bad selector; use the listed integer codes. See [Errors](#errors) for host failures and XLL differences.

**Example:**

<!-- replay-example -->
```excel
=INTERP.LINEAR_EVAL({0,1,2},{12,14,18},0.5,0)
```

```text
13.0000000000, 2.00000000000
```

**Method:** It finds the piece, then uses the line of that piece.

### CUBIC_EVAL

**In plain words:** Gives you the value, the slope and the bend of the curve at one point, in one call.

**Call:** `=INTERP.CUBIC_EVAL(x, y, d, t, extrapolate)`

Office add-in only.

**Inputs:**

| Name | Type and size | Unit | Meaning and limits |
|---|---|---|---|
| `x` | numeric range; vector, n entries | U | Knots; finite, strictly increasing; n >= 2. |
| `y` | numeric range; vector, n entries | V | Known values; finite; exactly one per knot. |
| `d` | numeric range; vector, n entries | V/U | Given knot slopes; finite; same count as x. |
| `t` | numeric cell | U | Finite query points; inside grid for rule 0. |
| `extrapolate` | numeric cell | none | Optional: 0 rejects points outside the grid (default); 1 continues the end piece. No other code. |

**Result:** One row, in this order: value (V), d1 (V/U), d2 (V/U²).

**Errors:**

`#NUM!`: Too few knots; supply the minimum count. Knots repeat or decrease; put them in strictly increasing order. A grid, value or slope is NaN or infinite; supply finite data. Array lengths differ; use the sizes in the input table. A result is not finite; rescale the coordinates or values. A query or limit is not finite; supply finite coordinates. A query or limit is outside; correct it or use extrapolate=1. `#VALUE!` in Office for a bad selector; use the listed integer codes. See [Errors](#errors) for host failures and XLL differences.

**Example:**

<!-- replay-example -->
```excel
=INTERP.CUBIC_EVAL({0,1,2},{12,14,18},{1,3,5},0.5,0)
```

```text
12.7500000000, 2.00000000000, 2.00000000000
```

**Method:** It finds the piece and evaluates its cubic and the derivatives of the cubic.

### LINEAR_INTEGRAL

**In plain words:** Tells you the area under the line between two points. Use it for a total, such as the distance when you know the speed.

**Call:** `=INTERP.LINEAR_INTEGRAL(x, y, a, b, extrapolate)`

Office add-in only.

**Inputs:**

| Name | Type and size | Unit | Meaning and limits |
|---|---|---|---|
| `x` | numeric range; vector, n entries | U | Knots; finite, strictly increasing; n >= 2. |
| `y` | numeric range; vector, n entries | V | Known values; finite; exactly one per knot. |
| `a, b` | numeric range; two scalars | U | Finite limits; inside grid for rule 0; reversed limits change the sign. |
| `extrapolate` | numeric cell | none | Optional: 0 rejects points outside the grid (default); 1 continues the end piece. No other code. |

**Result:** Integral, in V*U; double-precision cells. One cell.

**Errors:**

`#NUM!`: Too few knots; supply the minimum count. Knots repeat or decrease; put them in strictly increasing order. A grid, value or slope is NaN or infinite; supply finite data. Array lengths differ; use the sizes in the input table. A result is not finite; rescale the coordinates or values. A query or limit is not finite; supply finite coordinates. A query or limit is outside; correct it or use extrapolate=1. `#VALUE!` in Office for a bad selector; use the listed integer codes. See [Errors](#errors) for host failures and XLL differences.

**Example:**

<!-- replay-example -->
```excel
=INTERP.LINEAR_INTEGRAL({0,1,2},{12,14,18},0,2,0)
```

```text
29.0000000000
```

**Method:** It adds the exact area of each piece (a trapezoid) between the two points.

### CUBIC_INTEGRAL

**In plain words:** Tells you the area under the curve between two points.

**Call:** `=INTERP.CUBIC_INTEGRAL(x, y, d, a, b, extrapolate)`

Office add-in only.

**Inputs:**

| Name | Type and size | Unit | Meaning and limits |
|---|---|---|---|
| `x` | numeric range; vector, n entries | U | Knots; finite, strictly increasing; n >= 2. |
| `y` | numeric range; vector, n entries | V | Known values; finite; exactly one per knot. |
| `d` | numeric range; vector, n entries | V/U | Given knot slopes; finite; same count as x. |
| `a, b` | numeric range; two scalars | U | Finite limits; inside grid for rule 0; reversed limits change the sign. |
| `extrapolate` | numeric cell | none | Optional: 0 rejects points outside the grid (default); 1 continues the end piece. No other code. |

**Result:** Integral, in V*U; double-precision cells. One cell.

**Errors:**

`#NUM!`: Too few knots; supply the minimum count. Knots repeat or decrease; put them in strictly increasing order. A grid, value or slope is NaN or infinite; supply finite data. Array lengths differ; use the sizes in the input table. A result is not finite; rescale the coordinates or values. A query or limit is not finite; supply finite coordinates. A query or limit is outside; correct it or use extrapolate=1. `#VALUE!` in Office for a bad selector; use the listed integer codes. See [Errors](#errors) for host failures and XLL differences.

**Example:**

<!-- replay-example -->
```excel
=INTERP.CUBIC_INTEGRAL({0,1,2},{12,14,18},{1,3,5},0,2,0)
```

```text
28.6666666667
```

**Method:** It adds the exact integral of the cubic of each piece between the two points.

### LINEAR_VALUES_SORTED

**In plain words:** Gives you the values of a `Linear` curve at many points that are already in order.

**Call:** `=INTERP.LINEAR_VALUES_SORTED(x, y, t, extrapolate)`

Office add-in and XLL. The XLL gives the values as one row.

**Inputs:**

| Name | Type and size | Unit | Meaning and limits |
|---|---|---|---|
| `x` | numeric range; vector, n entries | U | Knots; finite, strictly increasing; n >= 2. |
| `y` | numeric range; vector, n entries | V | Known values; finite; exactly one per knot. |
| `t` | numeric range; vector, m entries | U | Finite, nondecreasing queries; repeats and empty vectors accepted; inside grid for rule 0. |
| `extrapolate` | numeric cell | none | Optional: 0 rejects points outside the grid (default); 1 continues the end piece. No other code. |

**Result:** Column of m values, in V; double-precision cells.

**Errors:**

`#NUM!`: Too few knots; supply the minimum count. Knots repeat or decrease; put them in strictly increasing order. A grid, value or slope is NaN or infinite; supply finite data. Array lengths differ; use the sizes in the input table. A result is not finite; rescale the coordinates or values. A query or limit is not finite; supply finite coordinates. A query or limit is outside; correct it or use extrapolate=1. Queries decrease; sort them in nondecreasing order. `#VALUE!` in Office for a bad selector; use the listed integer codes. See [Errors](#errors) for host failures and XLL differences.

**Example:**

<!-- replay-example -->
```excel
=INTERP.LINEAR_VALUES_SORTED({0,1,2},{12,14,18},{0.5,1.5},0)
```

```text
13.0000000000; 16.0000000000
```

**Method:** It walks forward along the knots once, so it needs time in proportion to the knots plus the points.

### CUBIC_VALUES_SORTED

**In plain words:** Gives you the values of a `PiecewiseCubic` curve at many points that are already in order.

**Call:** `=INTERP.CUBIC_VALUES_SORTED(x, y, d, t, extrapolate)`

Office add-in and XLL. The XLL gives the values as one row.

**Inputs:**

| Name | Type and size | Unit | Meaning and limits |
|---|---|---|---|
| `x` | numeric range; vector, n entries | U | Knots; finite, strictly increasing; n >= 2. |
| `y` | numeric range; vector, n entries | V | Known values; finite; exactly one per knot. |
| `d` | numeric range; vector, n entries | V/U | Given knot slopes; finite; same count as x. |
| `t` | numeric range; vector, m entries | U | Finite, nondecreasing queries; repeats and empty vectors accepted; inside grid for rule 0. |
| `extrapolate` | numeric cell | none | Optional: 0 rejects points outside the grid (default); 1 continues the end piece. No other code. |

**Result:** Column of m values, in V; double-precision cells.

**Errors:**

`#NUM!`: Too few knots; supply the minimum count. Knots repeat or decrease; put them in strictly increasing order. A grid, value or slope is NaN or infinite; supply finite data. Array lengths differ; use the sizes in the input table. A result is not finite; rescale the coordinates or values. A query or limit is not finite; supply finite coordinates. A query or limit is outside; correct it or use extrapolate=1. Queries decrease; sort them in nondecreasing order. `#VALUE!` in Office for a bad selector; use the listed integer codes. See [Errors](#errors) for host failures and XLL differences.

**Example:**

<!-- replay-example -->
```excel
=INTERP.CUBIC_VALUES_SORTED({0,1,2},{12,14,18},{1,3,5},{0.5,1.5},0)
```

```text
12.7500000000; 15.7500000000
```

**Method:** It walks forward along the knots once, so it needs time in proportion to the knots plus the points.

### BILINEAR

**In plain words:** Tells you the height of a surface at one point when you know the heights on a grid. It is simple and fast, and the surface has creases.

**Call:** `=INTERP.BILINEAR(x, y, z, p, extrapolate)`

Office and XLL. XLL requires every argument, including extrapolate.

**Inputs:**

| Name | Type and size | Unit | Meaning and limits |
|---|---|---|---|
| `x` | numeric range; vector, nx entries | X | Finite, increasing knots; nx >= 2. |
| `y` | numeric range; vector, ny entries | Y | Finite, increasing knots; ny >= 2. |
| `z` | numeric range; nx-by-ny matrix | Z | Finite heights; z(i,j) is at (x(i),y(j)). |
| `p` | numeric range; range, 2 entries | X, Y | Finite coordinates [px,py]; inside both axes for rule 0. |
| `extrapolate` | numeric cell | none | Optional: 0 rejects points outside the grid (default); 1 continues the end piece. No other code. |

**Result:** One row, in this order: value (Z), dx (Z/X), dy (Z/Y).

**Errors:**

`#NUM!`: Too few knots; supply the minimum count. Knots repeat or decrease; put them in strictly increasing order. A grid, value or slope is NaN or infinite; supply finite data. Array lengths differ; use the sizes in the input table. A result is not finite; rescale the coordinates or values. A query or limit is not finite; supply finite coordinates. A query or limit is outside; correct it or use extrapolate=1. `#VALUE!` in Office for a bad selector; use the listed integer codes. See [Errors](#errors) for host failures and XLL differences.

**Example:**

<!-- replay-example -->
```excel
=INTERP.BILINEAR({0,2},{0,3},{0,9;-2,7},{0.5,1.5},0)
```

```text
4.00000000000, -1.00000000000, 3.00000000000
```

**Method:** It does linear interpolation in one direction, then in the other.

### BICUBIC_SLOPES

**In plain words:** Makes the slopes that `bicubic` needs. Call it once for each grid.

**Call:** `=INTERP.BICUBIC_SLOPES(x, y, z)`

Office and XLL. 

**Inputs:**

| Name | Type and size | Unit | Meaning and limits |
|---|---|---|---|
| `x` | numeric range; vector, nx entries | X | Finite, increasing knots; nx >= 2. |
| `y` | numeric range; vector, ny entries | Y | Finite, increasing knots; ny >= 2. |
| `z` | numeric range; nx-by-ny matrix | Z | Finite heights; z(i,j) is at (x(i),y(j)). |

**Result:** Column, double-precision cells. 3*nx*ny entries: zx (Z/X), zy (Z/Y), zxy (Z/(X*Y)), each in row order. The XLL returns one row instead.

**Errors:**

`#NUM!`: Too few knots; supply the minimum count. Knots repeat or decrease; put them in strictly increasing order. A grid, value or slope is NaN or infinite; supply finite data. Array lengths differ; use the sizes in the input table. A result is not finite; rescale the coordinates or values. See [Errors](#errors) for host failures and XLL differences.

**Example:**

<!-- replay-example -->
```excel
=INTERP.BICUBIC_SLOPES({0,2},{0,3},{0,9;-2,7})
```

```text
-1.00000000000; -1.00000000000; -1.00000000000; -1.00000000000; 3.00000000000; 3.00000000000; 3.00000000000; 3.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000
```

**Method:** It fits a not-a-knot cubic spline along each row and each column.

### BICUBIC

**In plain words:** Tells you the height of a smooth surface at one point when you know the heights on a grid. Use it when a surface with creases is not good enough.

**Call:** `=INTERP.BICUBIC(x, y, z, slopes, p, extrapolate)`

Office and XLL. XLL requires every argument, including extrapolate.

**Inputs:**

| Name | Type and size | Unit | Meaning and limits |
|---|---|---|---|
| `x` | numeric range; vector, nx entries | X | Finite, increasing knots; nx >= 2. |
| `y` | numeric range; vector, ny entries | Y | Finite, increasing knots; ny >= 2. |
| `z` | numeric range; nx-by-ny matrix | Z | Finite heights; z(i,j) is at (x(i),y(j)). |
| `slopes` | numeric range; vector, 3*nx*ny entries | Z/X, Z/Y, Z/(X*Y) | Finite blocks zx, zy, zxy from bicubic_slopes; pass unchanged. |
| `p` | numeric range; range, 2 entries | X, Y | Finite coordinates [px,py]; inside both axes for rule 0. |
| `extrapolate` | numeric cell | none | Optional: 0 rejects points outside the grid (default); 1 continues the end piece. No other code. |

**Result:** One row, in this order: value (Z), dx (Z/X), dy (Z/Y).

**Errors:**

`#NUM!`: Too few knots; supply the minimum count. Knots repeat or decrease; put them in strictly increasing order. A grid, value or slope is NaN or infinite; supply finite data. Array lengths differ; use the sizes in the input table. A result is not finite; rescale the coordinates or values. A query or limit is not finite; supply finite coordinates. A query or limit is outside; correct it or use extrapolate=1. `#VALUE!` in Office for a bad selector; use the listed integer codes. See [Errors](#errors) for host failures and XLL differences.

**Example:**

<!-- replay-example -->
```excel
=INTERP.BICUBIC({0,2},{0,3},{0,9;-2,7},INTERP.BICUBIC_SLOPES({0,2},{0,3},{0,9;-2,7}),{0.5,1.5},0)
```

```text
4.00000000000, -1.00000000000, 3.00000000000
```

**Method:** It evaluates a cubic patch (a small surface piece) built from the values and the slopes at the four corners of the cell.

### LINEAR_ND

**In plain words:** Tells you the value of a function at one point when you know the values on a grid with 1 to 8 axes. It is a straight-line blend between the grid corners.

**Call:** `=INTERP.LINEAR_ND(lengths, knots, z, p, outside)`

Office add-in only. The XLL does not have this function yet.

**Inputs:**

| Name | Type and size | Unit | Meaning and limits |
|---|---|---|---|
| `lengths` | numeric range; vector, one entry per axis | none | Whole numbers, 2 or more each; 1 to 8 axes. |
| `knots` | numeric range; vector, sum of lengths entries | axis units | Finite, increasing knots of axis 1, then axis 2, and so on. |
| `z` | numeric range; vector, product of lengths entries | Z | Finite values. The last axis changes fastest. |
| `p` | numeric range; vector, one entry per axis | axis units | Finite coordinates; inside every axis for rule 0. |
| `outside` | numeric cell | none | Optional: 0 rejects points outside the grid (default); 1 moves the point to the edge; 2 continues the end cell. No other code. |

**Result:** One number in Z.

**Errors:**

`#NUM!`: An axis has too few knots, or knots repeat or decrease. A value or point is NaN or infinite. `z` has the wrong count. The point is outside the grid for rule 0. `#VALUE!`: The outside code is not 0, 1 or 2.

**Example:**

<!-- replay-example -->
```excel
=INTERP.LINEAR_ND({2,2,2},{0,1,0,1,0,1},{0,3,2,5,1,4,3,6},{0.5,0.5,0.5},0)
```

```text
3.00000000000
```

**Method:** It does linear interpolation along one axis at a time, from the last axis to the first.

### LINEAR_ND_GRAD

**In plain words:** Tells you the value at one point and how fast it changes along each axis, on a grid with 1 to 8 axes.

**Call:** `=INTERP.LINEAR_ND_GRAD(lengths, knots, z, p, outside)`

Office add-in only. The XLL does not have this function yet.

**Inputs:**

| Name | Type and size | Unit | Meaning and limits |
|---|---|---|---|
| `lengths` | numeric range; vector, one entry per axis | none | Whole numbers, 2 or more each; 1 to 8 axes. |
| `knots` | numeric range; vector, sum of lengths entries | axis units | Finite, increasing knots of axis 1, then axis 2, and so on. |
| `z` | numeric range; vector, product of lengths entries | Z | Finite values. The last axis changes fastest. |
| `p` | numeric range; vector, one entry per axis | axis units | Finite coordinates; inside every axis for rule 0. |
| `outside` | numeric cell | none | Optional: 0 rejects points outside the grid (default); 1 moves the point to the edge; 2 continues the end cell. No other code. |

**Result:** One row: the value (Z), then one slope per axis (Z per axis unit). A point moved to the edge has slope 0 on that axis.

**Errors:**

`#NUM!`: An axis has too few knots, or knots repeat or decrease. A value or point is NaN or infinite. `z` has the wrong count. The point is outside the grid for rule 0. `#VALUE!`: The outside code is not 0, 1 or 2.

**Example:**

<!-- replay-example -->
```excel
=INTERP.LINEAR_ND_GRAD({2,2,2},{0,1,0,1,0,1},{0,3,2,5,1,4,3,6},{0.5,0.5,0.5},0)
```

```text
3.00000000000, 1.00000000000, 2.00000000000, 3.00000000000
```

**Method:** It does the same blend as LINEAR_ND and keeps the slope of each step.

### NEAREST_ND

**In plain words:** Gives the value of the grid knot that is nearest to a point. Use it for values that must not be blended, such as codes.

**Call:** `=INTERP.NEAREST_ND(lengths, knots, z, p, outside)`

Office add-in only. The XLL does not have this function yet.

**Inputs:**

| Name | Type and size | Unit | Meaning and limits |
|---|---|---|---|
| `lengths` | numeric range; vector, one entry per axis | none | Whole numbers, 2 or more each; 1 to 8 axes. |
| `knots` | numeric range; vector, sum of lengths entries | axis units | Finite, increasing knots of axis 1, then axis 2, and so on. |
| `z` | numeric range; vector, product of lengths entries | Z | Finite values. The last axis changes fastest. |
| `p` | numeric range; vector, one entry per axis | axis units | Finite coordinates; inside every axis for rule 0. |
| `outside` | numeric cell | none | Optional: 0 rejects points outside the grid (default); 1 moves the point to the edge; 2 continues the end cell. No other code. |

**Result:** One number in Z. At a tie the lower knot is used.

**Errors:**

`#NUM!`: An axis has too few knots, or knots repeat or decrease. A value or point is NaN or infinite. `z` has the wrong count. The point is outside the grid for rule 0. `#VALUE!`: The outside code is not 0, 1 or 2.

**Example:**

<!-- replay-example -->
```excel
=INTERP.NEAREST_ND({2,2,2},{0,1,0,1,0,1},{0,3,2,5,1,4,3,6},{0.25,0.75,0.5},0)
```

```text
2.00000000000
```

**Method:** It picks the nearest knot on each axis and reads that value.

### LINEAR3

**In plain words:** Tells you the value and the slopes of a function at one point when you know the values on a 3-axis grid.

**Call:** `=INTERP.LINEAR3(x, y, w, z, p, outside)`

Office add-in only. The XLL does not have this function yet.

**Inputs:**

| Name | Type and size | Unit | Meaning and limits |
|---|---|---|---|
| `x` | numeric range; vector, nx entries | X | Finite, increasing knots; nx >= 2. |
| `y` | numeric range; vector, ny entries | Y | Finite, increasing knots; ny >= 2. |
| `w` | numeric range; vector, nw entries | W | Finite, increasing knots; nw >= 2. |
| `z` | numeric range; vector, nx*ny*nw entries | Z | Finite values; z(i,j,k) is at index (i*ny+j)*nw+k. |
| `p` | numeric range; vector, 3 entries | X, Y, W | Finite coordinates; inside all axes for rule 0. |
| `outside` | numeric cell | none | Optional: 0 rejects points outside the grid (default); 1 moves the point to the edge; 2 continues the end cell. No other code. |

**Result:** One row: value (Z), dx (Z/X), dy (Z/Y), dw (Z/W).

**Errors:**

`#NUM!`: An axis has too few knots, or knots repeat or decrease. A value or point is NaN or infinite. `z` has the wrong count. The point is outside the grid for rule 0. `#VALUE!`: The outside code is not 0, 1 or 2.

**Example:**

<!-- replay-example -->
```excel
=INTERP.LINEAR3({0,1},{0,1},{0,1},{0,3,2,5,1,4,3,6},{0.5,0.5,0.5},0)
```

```text
3.00000000000, 1.00000000000, 2.00000000000, 3.00000000000
```

**Method:** It is LINEAR_ND_GRAD for exactly 3 axes.

### TRICUBIC_SLOPES

**In plain words:** Makes the slopes that `TRICUBIC` needs. Call it once for each 3-axis grid.

**Call:** `=INTERP.TRICUBIC_SLOPES(x, y, w, z)`

Office add-in only. The XLL does not have this function yet.

**Inputs:**

| Name | Type and size | Unit | Meaning and limits |
|---|---|---|---|
| `x` | numeric range; vector, nx entries | X | Finite, increasing knots; nx >= 2. |
| `y` | numeric range; vector, ny entries | Y | Finite, increasing knots; ny >= 2. |
| `w` | numeric range; vector, nw entries | W | Finite, increasing knots; nw >= 2. |
| `z` | numeric range; vector, nx*ny*nw entries | Z | Finite values; z(i,j,k) is at index (i*ny+j)*nw+k. |

**Result:** One column of 7*nx*ny*nw numbers in 7 blocks: zx, zy, zxy, zw, zxw, zyw, zxyw.

**Errors:**

`#NUM!`: An axis has too few knots, or knots repeat or decrease. A value or point is NaN or infinite. `z` has the wrong count.`

**Example:**

<!-- replay-example -->
```excel
=INTERP.TRICUBIC_SLOPES({0,1},{0,1},{0,1},{0,3,2,5,1,4,3,6})
```

```text
1.00000000000; 1.00000000000; 1.00000000000; 1.00000000000; 1.00000000000; 1.00000000000; 1.00000000000; 1.00000000000; 2.00000000000; 2.00000000000; 2.00000000000; 2.00000000000; 2.00000000000; 2.00000000000; 2.00000000000; 2.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 3.00000000000; 3.00000000000; 3.00000000000; 3.00000000000; 3.00000000000; 3.00000000000; 3.00000000000; 3.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000
```

**Method:** It fits a spline along each axis in turn and stores the slopes of every step.

### TRICUBIC

**In plain words:** Tells you the value and the slopes of a smooth function at one point when you know the values on a 3-axis grid. Use it when LINEAR3 is not smooth enough.

**Call:** `=INTERP.TRICUBIC(x, y, w, z, slopes, p, outside)`

Office add-in only. The XLL does not have this function yet.

**Inputs:**

| Name | Type and size | Unit | Meaning and limits |
|---|---|---|---|
| `x` | numeric range; vector, nx entries | X | Finite, increasing knots; nx >= 2. |
| `y` | numeric range; vector, ny entries | Y | Finite, increasing knots; ny >= 2. |
| `w` | numeric range; vector, nw entries | W | Finite, increasing knots; nw >= 2. |
| `z` | numeric range; vector, nx*ny*nw entries | Z | Finite values; z(i,j,k) is at index (i*ny+j)*nw+k. |
| `slopes` | numeric range; vector, 7*nx*ny*nw entries | mixed | The result of TRICUBIC_SLOPES for the same grid. |
| `p` | numeric range; vector, 3 entries | X, Y, W | Finite coordinates; inside all axes for rule 0. |
| `outside` | numeric cell | none | Optional: 0 rejects points outside the grid (default); 1 moves the point to the edge; 2 continues the end cell. No other code. |

**Result:** One row: value (Z), dx (Z/X), dy (Z/Y), dw (Z/W).

**Errors:**

`#NUM!`: An axis has too few knots, or knots repeat or decrease. A value or point is NaN or infinite. `z` has the wrong count. The point is outside the grid for rule 0. `#VALUE!`: The outside code is not 0, 1 or 2.

**Example:**

<!-- replay-example -->
```excel
=INTERP.TRICUBIC({0,1},{0,1},{0,1},{0,3,2,5,1,4,3,6},INTERP.TRICUBIC_SLOPES({0,1},{0,1},{0,1},{0,3,2,5,1,4,3,6}),{0.5,0.5,0.5},0)
```

```text
3.00000000000, 1.00000000000, 2.00000000000, 3.00000000000
```

**Method:** It uses cubic pieces along x, then y, then w.

### RBF_FIT

**In plain words:** Fits a smooth surface through scattered points. Call it once for each set of points, then use `RBF_VALUE`.

**Call:** `=INTERP.RBF_FIT(kernel, dim, pts, y, shape, smoothing)`

Office add-in only. The XLL does not have this function yet.

**Inputs:**

| Name | Type and size | Unit | Meaning and limits |
|---|---|---|---|
| `kernel` | numeric cell | none | 0 thin-plate, 1 cubic, 2 Gaussian, 3 multiquadric. |
| `dim` | numeric cell | none | 1, 2 or 3: the number of coordinates of a point. |
| `pts` | numeric range; n rows, dim columns | point units | Finite points, one per row; no two equal. |
| `y` | numeric range; vector, n entries | Y | Finite values, one per point. |
| `shape` | numeric cell | 1 / point unit | Optional, for kernels 2 and 3: finite and above 0 (default 1). |
| `smoothing` | numeric cell | none | Optional: 0 or more (default 0; 0 passes through every point). |

**Result:** One column: the condition estimate, then the weights and tail terms. At most 4096 points.

**Errors:**

`#NUM!`: Too few points, a value is NaN or infinite, or the lengths do not match. `#VALUE!`: The kernel code is not 0 to 3, two points are equal, or the fit is too ill-conditioned to trust.

**Example:**

<!-- replay-example -->
```excel
=INTERP.RBF_FIT(1,1,{0;1;2},{0;1;4},1,0)
```

```text
32.0000000000; 0.250000000000; -0.500000000000; 0.250000000000; -1.50000000000; 2.00000000000
```

**Method:** It solves a dense linear system for the weights. A large condition estimate means a poor fit.

### RBF_VALUE

**In plain words:** Gives the value of a fitted surface at one point.

**Call:** `=INTERP.RBF_VALUE(kernel, dim, pts, coef, p, shape)`

Office add-in only. The XLL does not have this function yet.

**Inputs:**

| Name | Type and size | Unit | Meaning and limits |
|---|---|---|---|
| `kernel` | numeric cell | none | 0 thin-plate, 1 cubic, 2 Gaussian, 3 multiquadric. |
| `dim` | numeric cell | none | 1, 2 or 3: the number of coordinates of a point. |
| `pts` | numeric range; n rows, dim columns | point units | Finite points, one per row; no two equal. |
| `coef` | numeric range; vector | none | The result of RBF_FIT without its first entry (the condition estimate). |
| `p` | numeric range; vector, dim entries | point units | Finite point. |
| `shape` | numeric cell | 1 / point unit | The shape used in RBF_FIT (default 1). |

**Result:** One number in Y.

**Errors:**

`#NUM!`: Too few points, a value is NaN or infinite, or the lengths do not match. `#VALUE!`: The kernel code is not 0 to 3, two points are equal, or the fit is too ill-conditioned to trust.

**Example:**

<!-- replay-example -->
```excel
=INTERP.RBF_VALUE(1,1,{0;1;2},{0.25;-0.5;0.25;-1.5;2},{1.5},1)
```

```text
2.31250000000
```

**Method:** It adds the weighted kernel of the distance to each point, plus the tail terms.

### IDW_VALUE

**In plain words:** Estimates the value at one point from scattered points. Nearer points count more. It needs no fit and never gives a value outside the range of the data.

**Call:** `=INTERP.IDW_VALUE(dim, pts, y, p, power)`

Office add-in only. The XLL does not have this function yet.

**Inputs:**

| Name | Type and size | Unit | Meaning and limits |
|---|---|---|---|
| `dim` | numeric cell | none | 1, 2 or 3: the number of coordinates of a point. |
| `pts` | numeric range; n rows, dim columns | point units | Finite points, one per row. |
| `y` | numeric range; vector, n entries | Y | Finite values, one per point. |
| `p` | numeric range; vector, dim entries | point units | Finite point. |
| `power` | numeric cell | none | Optional: whole number, 1 or more (default 2). A higher power follows the nearest point more. |

**Result:** One number in Y.

**Errors:**

`#NUM!`: Too few points, a value is NaN or infinite, or the lengths do not match. `#VALUE!`: The power is 0.

**Example:**

<!-- replay-example -->
```excel
=INTERP.IDW_VALUE(1,{0;1},{10;20},{0.5},2)
```

```text
15.0000000000
```

**Method:** It averages the values with weights 1 / distance to the power.

### BSPLINE_BASIS

**In plain words:** Gives the B-spline basis functions that are not zero at a point. They are the weights of the coefficients, and they add up to 1.

**Call:** `=INTERP.BSPLINE_BASIS(t, k, x)`

Office only. The XLL file does not have this function.

**Inputs:**

| Name | Type and size | Unit | Meaning and limits |
|---|---|---|---|
| `t` | numeric range; vector | U | Finite, not decreasing knots; at least k+2. |
| `k` | numeric cell | none | The degree: a whole number from 0 to 7. |
| `x` | numeric cell | U | Finite point inside the knots. |

**Result:** One row: the knot interval index (none), then the k+1 basis values (none).

**Errors:**

`#NUM!`: The point is outside the knots; give a point inside. The degree is not a whole number from 0 to 7. A knot or the point is NaN or infinite. There are too few knots.

**Example:**

<!-- replay-example -->
```excel
=INTERP.BSPLINE_BASIS({0,0,0,0,1,1,1,1},3,0.5)
```

```text
3.00000000000, 0.125000000000, 0.375000000000, 0.375000000000, 0.125000000000
```

**Method:** It uses the Cox-de Boor recurrence, which builds the values of degree k from those of degree k-1.

### BSPLINE_BASIS_DERIVS

**In plain words:** Gives the basis functions and their derivatives at a point. Use it to build your own fits.

**Call:** `=INTERP.BSPLINE_BASIS_DERIVS(t, k, x, order)`

Office only. The XLL file does not have this function.

**Inputs:**

| Name | Type and size | Unit | Meaning and limits |
|---|---|---|---|
| `t` | numeric range; vector | U | Finite, not decreasing knots. |
| `k` | numeric cell | none | The degree: a whole number from 0 to 7. |
| `x` | numeric cell | U | Finite point inside the knots. |
| `order` | numeric cell | none | Highest derivative order: a whole number from 0 to k. |

**Result:** One row for each derivative order from 0 to `order`. Each row is the knot interval index, then k+1 values in 1/U to the power of the order.

**Errors:**

`#NUM!`: The point is outside the knots. The degree or order is not allowed (order above k). A number is NaN or infinite.

**Example:**

<!-- replay-example -->
```excel
=INTERP.BSPLINE_BASIS_DERIVS({0,0,0,0,1,1,1,1},3,0.5,1)
```

```text
3.00000000000, 0.125000000000, 0.375000000000, 0.375000000000, 0.125000000000; 3.00000000000, -0.750000000000, -0.750000000000, 0.750000000000, 0.750000000000
```

**Method:** It differentiates the recurrence of the basis, so each row costs about as much as the basis itself.

### BSPLINE_VALUE

**In plain words:** Gives the height of a B-spline curve at a point, from its knots and coefficients.

**Call:** `=INTERP.BSPLINE_VALUE(t, c, k, x)`

Office only. The XLL file does not have this function.

**Inputs:**

| Name | Type and size | Unit | Meaning and limits |
|---|---|---|---|
| `t` | numeric range; vector | U | Finite, not decreasing knots. |
| `c` | numeric range; vector | V | Finite coefficients; as many as knots minus k+1. |
| `k` | numeric cell | none | The degree: a whole number from 0 to 7. |
| `x` | numeric cell | U | Finite point inside the knots. |

**Result:** One cell: the value (V).

**Errors:**

`#NUM!`: The point is outside the knots. The degree is not allowed. The count of coefficients is wrong; use knots minus k+1. A number is NaN or infinite.

**Example:**

<!-- replay-example -->
```excel
=INTERP.BSPLINE_VALUE({0,0,0,0,1,1,1,1},{1,2,3,4},3,0.5)
```

```text
2.50000000000
```

**Method:** It finds the knot interval and adds the k+1 basis values times their coefficients.

### BSPLINE_DERIVATIVE

**In plain words:** Gives the slope (or a higher derivative) of a B-spline curve at a point.

**Call:** `=INTERP.BSPLINE_DERIVATIVE(t, c, k, x, order, extrapolate)`

Office only. The XLL file does not have this function.

**Inputs:**

| Name | Type and size | Unit | Meaning and limits |
|---|---|---|---|
| `t` | numeric range; vector | U | Finite, not decreasing knots. |
| `c` | numeric range; vector | V | Finite coefficients; as many as knots minus k+1. |
| `k` | numeric cell | none | The degree: a whole number from 0 to 7. |
| `x` | numeric cell | U | Finite point; inside the knots for rule 0. |
| `order` | numeric cell | none | Optional: derivative order from 0 to k; default 1. |
| `extrapolate` | numeric cell | none | Optional: 0 rejects points outside the knots (default); 1 continues the end piece. |

**Result:** One cell: the derivative (V per U to the power of the order).

**Errors:**

`#NUM!`: As for BSPLINE_VALUE. `#VALUE!`: `extrapolate` is not 0 or 1.

**Example:**

<!-- replay-example -->
```excel
=INTERP.BSPLINE_DERIVATIVE({0,0,0,0,1,1,1,1},{1,2,3,4},3,0.5,1,0)
```

```text
3.00000000000
```

**Method:** It takes differences of the coefficients, which gives a spline of lower degree, then evaluates that spline.

### BSPLINE_INTEGRAL

**In plain words:** Gives the area under a B-spline curve between two points.

**Call:** `=INTERP.BSPLINE_INTEGRAL(t, c, k, a, b)`

Office only. The XLL file does not have this function.

**Inputs:**

| Name | Type and size | Unit | Meaning and limits |
|---|---|---|---|
| `t` | numeric range; vector | U | Finite, not decreasing knots. |
| `c` | numeric range; vector | V | Finite coefficients; as many as knots minus k+1. |
| `k` | numeric cell | none | The degree: a whole number from 0 to 7. |
| `a` | numeric cell | U | Finite lower bound inside the knots. |
| `b` | numeric cell | U | Finite upper bound inside the knots. |

**Result:** One cell: the integral (V*U). It is negative when b is below a.

**Errors:**

`#NUM!`: A bound is outside the knots. The degree is not allowed. The count of coefficients is wrong. A number is NaN or infinite.

**Example:**

<!-- replay-example -->
```excel
=INTERP.BSPLINE_INTEGRAL({0,0,0,0,1,1,1,1},{1,2,3,4},3,0,1)
```

```text
2.50000000000
```

**Method:** The integral of each basis function is a sum of basis functions of degree k+1, so it adds those up between the bounds.

### BSPLINE_INSERT_KNOT

**In plain words:** Adds one knot to a B-spline. The curve does not change. Use it to give a curve more freedom, or to split it.

**Call:** `=INTERP.BSPLINE_INSERT_KNOT(t, c, k, x)`

Office only. The XLL file does not have this function.

**Inputs:**

| Name | Type and size | Unit | Meaning and limits |
|---|---|---|---|
| `t` | numeric range; vector | U | Finite, not decreasing knots. |
| `c` | numeric range; vector | V | Finite coefficients; as many as knots minus k+1. |
| `k` | numeric cell | none | The degree: a whole number from 0 to 7. |
| `x` | numeric cell | U | The new knot, inside the knots. |

**Result:** Column: the new knots (one more than before), then the new coefficients (one more than before). The count of knots is the count of coefficients plus k+1.

**Errors:**

`#NUM!`: The new knot is outside the knots. The degree is not allowed. The count of coefficients is wrong. A number is NaN or infinite.

**Example:**

<!-- replay-example -->
```excel
=INTERP.BSPLINE_INSERT_KNOT({0,0,0,0,1,1,1,1},{1,2,3,4},3,0.5)
```

```text
0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.500000000000; 1.00000000000; 1.00000000000; 1.00000000000; 1.00000000000; 1.00000000000; 1.50000000000; 2.50000000000; 3.50000000000; 4.00000000000
```

**Method:** It blends each affected pair of old coefficients with a weight from the knots (Boehm's rule).

### BSPLINE_INTERPOLATE_KNOTS

**In plain words:** Finds the coefficients of a B-spline that passes through your points, for knots that you choose.

**Call:** `=INTERP.BSPLINE_INTERPOLATE_KNOTS(t, x, y, k)`

Office only. The XLL file does not have this function.

**Inputs:**

| Name | Type and size | Unit | Meaning and limits |
|---|---|---|---|
| `t` | numeric range; vector | U | Finite, not decreasing knots. |
| `x` | numeric range; vector | U | Finite, increasing data points; as many as knots minus k+1. |
| `y` | numeric range; vector | V | Finite data values; same count as x. |
| `k` | numeric cell | none | The degree: a whole number from 0 to 7. |

**Result:** Column of coefficients (V); knots minus k+1 of them.

**Errors:**

`#NUM!`: The knots and points do not fit each other, so the fit is not unique; move the knots. The points are not increasing. The counts differ. A number is NaN or infinite.

**Example:**

<!-- replay-example -->
```excel
=INTERP.BSPLINE_INTERPOLATE_KNOTS({0,0,0,0,3,3,3,3},{0,1,2,3},{0,1,8,27},3)
```

```text
0.00000000000; 0.00000000000; 0.00000000000; 27.0000000000
```

**Method:** It solves a banded linear system (non-zero numbers only near the diagonal) with row pivoting.

### BSPLINE_INTERPOLATE

**In plain words:** Fits a smooth curve of degree 0 to 7 through your points. It picks the knots for you (not-a-knot ends).

**Call:** `=INTERP.BSPLINE_INTERPOLATE(x, y, k)`

Office only. The XLL file does not have this function.

**Inputs:**

| Name | Type and size | Unit | Meaning and limits |
|---|---|---|---|
| `x` | numeric range; vector | U | Finite, increasing data points; at least k+1. |
| `y` | numeric range; vector | V | Finite data values; same count as x. |
| `k` | numeric cell | none | The degree: a whole number from 0 to 7. |

**Result:** Column: the knots (count of x plus k+1), then the coefficients (count of x). Use them with BSPLINE_VALUE.

**Errors:**

`#NUM!`: The points are not increasing. There are too few points. The counts differ. The degree is not allowed. A number is NaN or infinite.

**Example:**

<!-- replay-example -->
```excel
=INTERP.BSPLINE_INTERPOLATE({0,1,2,3},{0,1,8,27},3)
```

```text
0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 3.00000000000; 3.00000000000; 3.00000000000; 3.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 27.0000000000
```

**Method:** It builds the knots from the data points and solves a banded system. For degree 3 the curve is the same as the cubic spline of CUBIC_SPLINE_SLOPES.

### BSPLINE_INTERPOLATE_END

**In plain words:** Like BSPLINE_INTERPOLATE, with the end rule of your choice: not-a-knot, natural or clamped.

**Call:** `=INTERP.BSPLINE_INTERPOLATE_END(x, y, k, end, left, right)`

Office only. The XLL file does not have this function.

**Inputs:**

| Name | Type and size | Unit | Meaning and limits |
|---|---|---|---|
| `x` | numeric range; vector | U | Finite, increasing data points; at least k+1. |
| `y` | numeric range; vector | V | Finite data values; same count as x. |
| `k` | numeric cell | none | The degree: a whole number from 0 to 7; odd for end 1 and 2. |
| `end` | numeric cell | none | 0 not-a-knot, 1 natural, 2 clamped. |
| `left` | numeric range; vector | V per U to the order | Used for end 2 only: derivatives of order 1 to (k-1)/2 at the first point. Give any cell otherwise. |
| `right` | numeric range; vector | V per U to the order | Used for end 2 only: the same at the last point. Give any cell otherwise. |

**Result:** Column: the knots, then the coefficients. For end 0 the sizes are as for BSPLINE_INTERPOLATE. For end 1 and 2 there are count of x plus k-1 coefficients and count of x plus 2k knots.

**Errors:**

`#NUM!`: As for BSPLINE_INTERPOLATE. The degree is even for end 1 or 2. `left` or `right` has the wrong count. `#VALUE!`: `end` is not 0, 1 or 2.

**Example:**

<!-- replay-example -->
```excel
=INTERP.BSPLINE_INTERPOLATE_END({0,1,2,3},{0,1,0,1},3,1,{0},{0})
```

```text
0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 1.00000000000; 2.00000000000; 3.00000000000; 3.00000000000; 3.00000000000; 3.00000000000; 0.00000000000; 0.555555555556; 1.66666666667; -0.666666666667; 0.444444444444; 1.00000000000
```

**Method:** It adds one row to the banded system for each end condition.

### BSPLINE_LEAST_SQUARES

**In plain words:** Fits a B-spline with knots that you choose to many noisy points. The curve does not pass through the points. It is the closest one in the least squares sense.

**Call:** `=INTERP.BSPLINE_LEAST_SQUARES(t, x, y, k)`

Office only. The XLL file does not have this function.

**Inputs:**

| Name | Type and size | Unit | Meaning and limits |
|---|---|---|---|
| `t` | numeric range; vector | U | Finite, not decreasing knots. |
| `x` | numeric range; vector | U | Finite, not decreasing data points inside the knots; at least one for each coefficient. |
| `y` | numeric range; vector | V | Finite data values; same count as x. |
| `k` | numeric cell | none | The degree: a whole number from 0 to 7. |

**Result:** Column of coefficients (V); knots minus k+1 of them.

**Errors:**

`#NUM!`: There are too few points, or the points leave a part of the knots without data; add points or remove knots. The counts differ. A number is NaN or infinite.

**Example:**

<!-- replay-example -->
```excel
=INTERP.BSPLINE_LEAST_SQUARES({0,0,0,0,1,1,1,1},{0,0.25,0.5,0.75,1},{1,1.75,2.5,3.25,4},3)
```

```text
1.00000000000; 2.00000000000; 3.00000000000; 4.00000000000
```

**Method:** It solves the normal equations (the usual least squares system) as a banded system.

### SMOOTHING_SPLINE_LAMBDA

**In plain words:** Fits a smooth curve to noisy points. You give the smoothing number lambda: 0 gives a curve through every point, a very large number gives a straight line.

**Call:** `=INTERP.SMOOTHING_SPLINE_LAMBDA(x, y, lambda, w)`

Office only. The XLL file does not have this function.

**Inputs:**

| Name | Type and size | Unit | Meaning and limits |
|---|---|---|---|
| `x` | numeric range; vector | U | Finite, increasing points; at least 3. |
| `y` | numeric range; vector | V | Finite noisy values; same count as x. |
| `lambda` | numeric cell | none | The smoothing number; finite, 0 or more. |
| `w` | numeric range; vector | none | Weights above 0, one for each point. Use 1 for each point for equal weights. |

**Result:** Column of 2n+3 numbers (n is the count of x): the n fitted values (V), the n slopes (V per U), then lambda, the effective number of free parameters (between 2 and n), and the weighted sum of squared errors (V squared).

**Errors:**

`#NUM!`: lambda is below 0 or NaN. A weight is not above 0. There are fewer than 3 points. The points are not increasing. The counts differ. A number is NaN or infinite.

**Example:**

<!-- replay-example -->
```excel
=INTERP.SMOOTHING_SPLINE_LAMBDA({0,1,2,3,4,5},{0,1.2,1.9,3.2,3.9,5.1},1,{1,1,1,1,1,1})
```

```text
0.0503871351995; 1.06527695057; 2.05223347230; 3.04776652770; 4.03472304943; 5.04961286480; 1.02328767123; 0.998094103633; 0.989874925551; 0.989874925551; 0.998094103633; 1.02328767123; 1.00000000000; 3.02848334092; 0.0877283870650
```

**Method:** The best curve is a natural cubic spline. It solves one banded system, in time in proportion to the number of points.

### SMOOTHING_SPLINE_SSE

**In plain words:** Fits a smooth curve to noisy points so that the squared error is the value that you give. Use it when you know how large the noise is.

**Call:** `=INTERP.SMOOTHING_SPLINE_SSE(x, y, target, w)`

Office only. The XLL file does not have this function.

**Inputs:**

| Name | Type and size | Unit | Meaning and limits |
|---|---|---|---|
| `x` | numeric range; vector | U | Finite, increasing points; at least 3. |
| `y` | numeric range; vector | V | Finite noisy values; same count as x. |
| `target` | numeric cell | V squared | The sum of squared errors that you want; above 0 and below the error of the best straight line. |
| `w` | numeric range; vector | none | Weights above 0, one for each point. Use 1 for each point for equal weights. |

**Result:** As for SMOOTHING_SPLINE_LAMBDA. The lambda value is the number that was found, and the last value is `target`.

**Errors:**

`#NUM!`: As for SMOOTHING_SPLINE_LAMBDA. The target cannot be reached by any curve.

**Example:**

<!-- replay-example -->
```excel
=INTERP.SMOOTHING_SPLINE_SSE({0,1,2,3,4,5},{0,1.2,1.9,3.2,3.9,5.1},0.05,{1,1,1,1,1,1})
```

```text
0.0292064387051; 1.10927078975; 2.02615543724; 3.07384456276; 3.99072921025; 5.07079356129; 1.13645922274; 0.967274607645; 0.985289342281; 0.985289342281; 0.967274607645; 1.13645922274; 0.0863152914024; 4.45620394354; 0.0500000000000
```

**Method:** It halves the interval of log(lambda) 100 times, because the error grows with lambda.

### SMOOTHING_SPLINE_GCV

**In plain words:** Fits a smooth curve to noisy points and chooses the smoothing number for you. Use it when you do not know how large the noise is.

**Call:** `=INTERP.SMOOTHING_SPLINE_GCV(x, y, w)`

Office only. The XLL file does not have this function.

**Inputs:**

| Name | Type and size | Unit | Meaning and limits |
|---|---|---|---|
| `x` | numeric range; vector | U | Finite, increasing points; at least 3. |
| `y` | numeric range; vector | V | Finite noisy values; same count as x. |
| `w` | numeric range; vector | none | Weights above 0, one for each point. Use 1 for each point for equal weights. |

**Result:** As for SMOOTHING_SPLINE_LAMBDA. The lambda value is the number that was chosen. When the data are close to a straight line, lambda is very large and the curve is that line.

**Errors:**

`#NUM!`: As for SMOOTHING_SPLINE_LAMBDA, except for lambda.

**Example:**

<!-- replay-example -->
```excel
=INTERP.SMOOTHING_SPLINE_GCV({0,1,2,3},{0,1,0,1},{1,1,1,1})
```

```text
0.200000000000; 0.400000000000; 0.600000000000; 0.800000000000; 0.200000000000; 0.200000000000; 0.200000000000; 0.200000000000; 1.11110135153e+12; 2.00000000000; 0.800000000000
```

**Method:** It scores the smoothing numbers by cross-validation (how well the curve predicts a point that it did not see), scans 2 values per power of 10, then refines the best interval 30 times.

### FLOATER_HORMANN_WEIGHTS

**In plain words:** Finds the weights of a rational curve that passes through your points and has no poles. Use the weights with BARYCENTRIC_RATIONAL_EVAL.

**Call:** `=INTERP.FLOATER_HORMANN_WEIGHTS(x, d)`

**Inputs:**

| Name | Type and size | Unit | Meaning and limits |
|---|---|---|---|
| `x` | numeric range; vector | U | Finite, strictly increasing nodes; at least 2. |
| `d` | integer | none | Blending degree from 0 to the node count minus 1. A value of 3 is a good start. |

**Result:** A column of one weight for each node.

**Errors:**

`#NUM!`: Fewer than 2 nodes, nodes not increasing, a value that is not finite, or `d` above the node count minus 1.

**Example:**

<!-- replay-example -->
```excel
=INTERP.FLOATER_HORMANN_WEIGHTS({0,1,2,3,4},4)
```

```text
0.0416666666667; -0.166666666667; 0.250000000000; -0.166666666667; 0.0416666666667
```

**Method:** Floater and Hormann (2007): the weights are sums of products of 1/(x_k - x_j).

### BARYCENTRIC_RATIONAL_EVAL

**In plain words:** Gives the value of the rational curve at a point, for weights that you give.

**Call:** `=INTERP.BARYCENTRIC_RATIONAL_EVAL(x, y, w, t, extrapolate)`

**Inputs:**

| Name | Type and size | Unit | Meaning and limits |
|---|---|---|---|
| `x` | numeric range; vector | U | Finite, strictly increasing nodes; at least 2. |
| `y` | numeric range; vector | V | Finite values; same count as x. |
| `w` | numeric range; vector | none | Finite weights, one for each node, from FLOATER_HORMANN_WEIGHTS. |
| `t` | number | U | Finite point to evaluate. |
| `extrapolate` | integer | none | 0 gives an error outside the nodes. 1 uses the rational function there. Default 0. |

**Result:** The value, in the unit of y.

**Errors:**

`#NUM!`: Fewer than 2 nodes, nodes not increasing, a value that is not finite, a length mismatch, or `t` outside the nodes with extrapolate 0. `#VALUE!`: extrapolate is not 0 or 1.

**Example:**

<!-- replay-example -->
```excel
=INTERP.BARYCENTRIC_RATIONAL_EVAL({0,1,2,3,4},{0,1,4,9,16},{0.0416666666666667,-0.166666666666667,0.25,-0.166666666666667,0.0416666666666667},2.5,0)
```

```text
6.25000000000
```

**Method:** Barycentric form of the second kind. At a node the result is the value at that node.

### BARYCENTRIC_RATIONAL_DERIVATIVE

**In plain words:** Gives the slope of the rational curve at a point, for weights that you give.

**Call:** `=INTERP.BARYCENTRIC_RATIONAL_DERIVATIVE(x, y, w, t, extrapolate)`

**Inputs:**

| Name | Type and size | Unit | Meaning and limits |
|---|---|---|---|
| `x` | numeric range; vector | U | Finite, strictly increasing nodes; at least 2. |
| `y` | numeric range; vector | V | Finite values; same count as x. |
| `w` | numeric range; vector | none | Finite weights, one for each node, from FLOATER_HORMANN_WEIGHTS. |
| `t` | number | U | Finite point to evaluate. |
| `extrapolate` | integer | none | 0 gives an error outside the nodes. 1 uses the rational function there. Default 0. |

**Result:** The slope, in the unit of y per unit of x.

**Errors:**

`#NUM!`: Fewer than 2 nodes, nodes not increasing, a value that is not finite, a length mismatch, or `t` outside the nodes with extrapolate 0. `#VALUE!`: extrapolate is not 0 or 1.

**Example:**

<!-- replay-example -->
```excel
=INTERP.BARYCENTRIC_RATIONAL_DERIVATIVE({0,1,2,3,4},{0,1,4,9,16},{0.0416666666666667,-0.166666666666667,0.25,-0.166666666666667,0.0416666666666667},2.5,0)
```

```text
5.00000000000
```

**Method:** Exact derivative of the barycentric form.

### FLOATER_HORMANN

**In plain words:** Gives the value of a rational curve through your points at one point. The curve has no poles. This does the weights and the value in one call.

**Call:** `=INTERP.FLOATER_HORMANN(x, y, d, t, extrapolate)`

**Inputs:**

| Name | Type and size | Unit | Meaning and limits |
|---|---|---|---|
| `x` | numeric range; vector | U | Finite, strictly increasing nodes; at least 2. |
| `y` | numeric range; vector | V | Finite values; same count as x. |
| `d` | integer | none | Blending degree from 0 to the node count minus 1. A value of 3 is a good start. |
| `t` | number | U | Finite point to evaluate. |
| `extrapolate` | integer | none | 0 gives an error outside the nodes. 1 uses the rational function there. Default 0. |

**Result:** The value, in the unit of y.

**Errors:**

`#NUM!`: Fewer than 2 nodes, nodes not increasing, a value that is not finite, a length mismatch, or `t` outside the nodes with extrapolate 0. `#VALUE!`: extrapolate is not 0 or 1. `#NUM!` also when d is above the node count minus 1.

**Example:**

<!-- replay-example -->
```excel
=INTERP.FLOATER_HORMANN({0,1,2,3,4},{0,1,4,9,16},4,2.5,0)
```

```text
6.25000000000
```

**Method:** FLOATER_HORMANN_WEIGHTS followed by BARYCENTRIC_RATIONAL_EVAL.

### AAA_FIT

**In plain words:** Fits a rational curve to your samples with the AAA method. The curve has the form of a ratio of two sums. Give the result to AAA_EVAL to get values. The work length of the Rust function (`aaa_work_len`) is not a worksheet function: the add-in makes the work space itself.

**Call:** `=INTERP.AAA_FIT(z, f, tolerance, max_degree)`

**Inputs:**

| Name | Type and size | Unit | Meaning and limits |
|---|---|---|---|
| `z` | numeric range; vector | U | Finite sample points, all different; at least 2. |
| `f` | numeric range; vector | V | Finite values; same count as z. |
| `tolerance` | number | none | Finite, 0 or more. The fit stops when the largest error is at or below tolerance times the largest absolute value of f. |
| `max_degree` | integer | none | From 1 to 60: the largest number of support points. |

**Result:** A column of 3 m numbers: m support points (unit of z), their m values (unit of f), then m weights.

**Errors:**

`#NUM!`: Fewer than 2 samples, a value that is not finite, a length mismatch, equal sample points, a tolerance that is negative, max_degree outside 1 to 60, or a pole at a sample. `#VALUE!`: max_degree is not an integer.

**Example:**

<!-- replay-example -->
```excel
=INTERP.AAA_FIT({0;1;2;3;4;5},{1;0.5;0.333333333333333;0.25;0.2;0.166666666666667},0.000000000001,5)
```

```text
0.00000000000; 5.00000000000; 1.00000000000; 0.166666666667; -0.164398987305; 0.986393923832
```

**Method:** AAA method of Nakatsukasa, Sete and Trefethen (Section 3), with a singular vector from Householder and Jacobi steps.

### AAA_EVAL

**In plain words:** Gives the value at one point of the rational curve that AAA_FIT made.

**Call:** `=INTERP.AAA_EVAL(fit, x)`

**Inputs:**

| Name | Type and size | Unit | Meaning and limits |
|---|---|---|---|
| `fit` | numeric range; vector | mixed | The 3 m numbers that AAA_FIT gave. |
| `x` | number | U | Finite point to evaluate. |

**Result:** The value, in the unit of f.

**Errors:**

`#NUM!`: The length of fit is not a multiple of 3, x is not finite, or x is at a pole.

**Example:**

<!-- replay-example -->
```excel
=INTERP.AAA_EVAL(INTERP.AAA_FIT({0;1;2;3;4;5},{1;0.5;0.333333333333333;0.25;0.2;0.166666666666667},0.000000000001,5),2.5)
```

```text
0.285714285714
```

**Method:** Barycentric form: the sum of w f / (x - z) divided by the sum of w / (x - z).

### FD_WEIGHTS

**In plain words:** Finds the weights of a finite-difference stencil. Multiply the weights by the function values at the nodes and add them: the sum is the derivative at the point `x0`.

**Call:** `=INTERP.FD_WEIGHTS(x0, nodes, order)`

**Inputs:**

| Name | Type and size | Unit | Meaning and limits |
|---|---|---|---|
| `x0` | number | U | The point where you want the derivative. |
| `nodes` | numeric range; vector | U | Finite, different nodes in any order; 1 to 32 values. |
| `order` | integer | none | Derivative order, from 0 to the node count minus 1. A weight of order m is in 1/U^m. |

**Result:** A row of one weight for each node, in the order of the nodes.

**Errors:**

`#NUM!`: No nodes, more than 32 nodes, two equal nodes, a value that is not finite, or `order` not below the node count.

**Example:**

<!-- replay-example -->
```excel
=INTERP.FD_WEIGHTS(0,{-1,0,1},1)
```

```text
-0.500000000000, 0.00000000000, 0.500000000000
```

**Method:** The weights are the derivatives at `x0` of the Lagrange polynomials of the nodes. The derivative of data on a grid is `DERIVATIVE_SAMPLED`.

### INTERPOLATE_U

**In plain words:** Interpolates a table and gives the uncertainty of the result from the uncertainty of each table value. The errors of the table values must be independent.

**Call:** `=INTERP.INTERPOLATE_U(x, y, u, xq, method)`

**Inputs:**

| Name | Type and size | Unit | Meaning and limits |
|---|---|---|---|
| `x` | numeric range; vector | U | Finite, strictly increasing nodes. |
| `y` | numeric range; vector | V | One table value for each node. |
| `u` | numeric range; vector | V | Standard uncertainty of each `y`; finite and not negative. |
| `xq` | number | U | Query point, from the first node to the last node. |
| `method` | integer | none | 0 linear, 1 cubic spline (not-a-knot ends), 2 PCHIP, 3 Akima. |

**Result:** A row of two cells: the interpolated value, then its standard uncertainty, both in V.

**Errors:**

`#NUM!`: Fewer than 2 nodes, nodes not increasing, a value that is not finite, a negative uncertainty, `xq` outside the nodes, or lists of different length.

`#VALUE!`: `method` is not 0, 1, 2 or 3.

**Example:**

<!-- replay-example -->
```excel
=INTERP.INTERPOLATE_U({0,1,2,3},{1,3,5,7},{0.1,0.1,0.1,0.1},1.5,0)
```

```text
4.00000000000, 0.0707106781187
```

**Method:** The result is a sum of the table values times influence weights, so its uncertainty is the square root of the sum of weight squared times uncertainty squared.

### FD_WEIGHTS_ALL_ORDERS

**In plain words:** Gives the weights for every order from 0 up to the order that you choose, in one table.

**Call:** `=INTERP.FD_WEIGHTS_ALL_ORDERS(x0, nodes, max_order)`

**Inputs:**

| Name | Type and size | Unit | Meaning and limits |
|---|---|---|---|
| `x0` | number | U | The point where you want the derivatives. |
| `nodes` | numeric range; vector | U | Finite, different nodes in any order; 1 to 32 values. |
| `max_order` | integer | none | Largest derivative order, from 0 to the node count minus 1. |

**Result:** A table with one row for each order from 0 to `max_order` and one column for each node, in the order of the nodes. A weight of order m is in 1/U^m. The table spills into the cells below and to the right.

**Errors:**

`#NUM!`: No nodes, more than 32 nodes, two equal nodes, a value that is not finite, or `max_order` not below the node count.

**Example:**

```excel
=INTERP.FD_WEIGHTS_ALL_ORDERS(0,{-1,0,1},2)
```

```text
Row 1: 0, 1, 0. Row 2: -0.5, 0, 0.5. Row 3: 1, -2, 1.
```

**Method:** It is `FD_WEIGHTS` for each order from 0 to `max_order`.

### FD_STENCIL_UNIFORM

**In plain words:** Gives the standard weights for equally spaced points, centred, or looking forward or backward.

**Call:** `=INTERP.FD_STENCIL_UNIFORM(order, accuracy, kind)`

**Inputs:**

| Name | Type and size | Unit | Meaning and limits |
|---|---|---|---|
| `order` | integer | none | Derivative order, at least 1. |
| `accuracy` | integer | none | Accuracy order, at least 1. |
| `kind` | integer | none | 0 central, 1 forward, 2 backward. |

**Result:** A row of weights for spacing 1. Central nodes are -k to k, forward nodes are 0 to count-1, backward nodes are -(count-1) to 0. For spacing h, divide the weights by h^order.

**Errors:**

`#NUM!`: `order` or `accuracy` is 0, or the stencil has more than 32 points.

`#VALUE!`: `kind` is not 0, 1 or 2.

**Example:**

```excel
=INTERP.FD_STENCIL_UNIFORM(2,2,0)
```

```text
1, -2, 1
```

**Method:** The weights are those of `FD_WEIGHTS` at the stencil nodes.

### DERIVATIVE_SAMPLED

**In plain words:** Gives the slope of your data at every sample, for example the speed from measured positions.

**Call:** `=INTERP.DERIVATIVE_SAMPLED(x, y, order, points)`

**Inputs:**

| Name | Type and size | Unit | Meaning and limits |
|---|---|---|---|
| `x` | numeric range; vector | U | Finite, strictly increasing nodes. |
| `y` | numeric range; vector | V | One sampled value for each node. |
| `order` | integer | none | Derivative order, at least 1. |
| `points` | integer | none | Stencil size, from order+1 to 32 and not more than the node count. |

**Result:** A row with the derivative at each node, in V per U^order.

**Errors:**

`#NUM!`: Fewer than 2 nodes, nodes not increasing, a value that is not finite, lists of different length, `points` above the node count or above 32, or `order` not below `points`.

**Example:**

```excel
=INTERP.DERIVATIVE_SAMPLED({0,1,2,3,4},{0,1,4,9,16},1,3)
```

```text
0, 2, 4, 6, 8
```

**Method:** At each node it takes the `points` nearest nodes and multiplies the weights of `FD_WEIGHTS` by their values.

### DERIVATIVE_SAMPLED_U

**In plain words:** Gives the slope at every sample, and how uncertain each slope is.

**Call:** `=INTERP.DERIVATIVE_SAMPLED_U(x, y, u, order, points)`

**Inputs:**

| Name | Type and size | Unit | Meaning and limits |
|---|---|---|---|
| `x` | numeric range; vector | U | Finite, strictly increasing nodes. |
| `y` | numeric range; vector | V | One sampled value for each node. |
| `u` | numeric range; vector | V | Standard uncertainty of each `y`; finite and not negative. |
| `order` | integer | none | Derivative order, at least 1. |
| `points` | integer | none | Stencil size, from order+1 to 32 and not more than the node count. |

**Result:** Two rows: the derivative at each node, then its standard uncertainty, in V per U^order. The errors of the values must be independent.

**Errors:**

`#NUM!`: As `DERIVATIVE_SAMPLED`, or a negative uncertainty.

**Example:**

```excel
=INTERP.DERIVATIVE_SAMPLED_U({0,1,2,3,4},{0,1,4,9,16},{0.1,0.1,0.1,0.1,0.1},1,3)
```

```text
Two rows of five cells; the first row is 0, 2, 4, 6, 8.
```

**Method:** The uncertainty is the square root of the sum of weight squared times uncertainty squared.

### DERIVATIVE_AT

**In plain words:** Gives the slope of your data at a place between samples.

**Call:** `=INTERP.DERIVATIVE_AT(x, y, xq, order, points)`

**Inputs:**

| Name | Type and size | Unit | Meaning and limits |
|---|---|---|---|
| `x` | numeric range; vector | U | Finite, strictly increasing nodes. |
| `y` | numeric range; vector | V | One sampled value for each node. |
| `xq` | number | U | Query point, from the first node to the last node. |
| `order` | integer | none | Derivative order, at least 1. |
| `points` | integer | none | Stencil size, from order+1 to 32 and not more than the node count. |

**Result:** One number: the derivative at `xq`, in V per U^order.

**Errors:**

`#NUM!`: As `DERIVATIVE_SAMPLED`, or `xq` outside the nodes.

**Example:**

```excel
=INTERP.DERIVATIVE_AT({0,1,2,3,4},{0,1,4,9,16},2.5,1,3)
```

```text
5
```

**Method:** It takes the `points` nodes nearest to `xq` and multiplies the weights of `FD_WEIGHTS` by their values.

### DERIVATIVE_AT_U

**In plain words:** Gives the slope at a place between samples, and how uncertain it is.

**Call:** `=INTERP.DERIVATIVE_AT_U(x, y, u, xq, order, points)`

**Inputs:**

| Name | Type and size | Unit | Meaning and limits |
|---|---|---|---|
| `x` | numeric range; vector | U | Finite, strictly increasing nodes. |
| `y` | numeric range; vector | V | One sampled value for each node. |
| `u` | numeric range; vector | V | Standard uncertainty of each `y`; finite and not negative. |
| `xq` | number | U | Query point, from the first node to the last node. |
| `order` | integer | none | Derivative order, at least 1. |
| `points` | integer | none | Stencil size, from order+1 to 32 and not more than the node count. |

**Result:** A row of two cells: the derivative at `xq`, then its standard uncertainty, both in V per U^order.

**Errors:**

`#NUM!`: As `DERIVATIVE_AT`, or a negative uncertainty.

**Example:**

```excel
=INTERP.DERIVATIVE_AT_U({0,1,2,3,4},{0,1,4,9,16},{0.1,0.1,0.1,0.1,0.1},2.5,1,3)
```

```text
5, then a positive uncertainty.
```

**Method:** The uncertainty is the square root of the sum of weight squared times uncertainty squared.

### NOISE_GAIN

**In plain words:** Tells how much random noise in the values grows in the slope.

**Call:** `=INTERP.NOISE_GAIN(weights)`

**Inputs:**

| Name | Type and size | Unit | Meaning and limits |
|---|---|---|---|
| `weights` | numeric range; vector | none | Finite weights, for example from `FD_WEIGHTS`. |

**Result:** One number: the square root of the sum of the squares of the weights. For samples with the same uncertainty u, the uncertainty of the weighted sum is this number times u.

**Errors:**

`#NUM!`: A weight is not finite, or the range is empty.

**Example:**

```excel
=INTERP.NOISE_GAIN({3,4})
```

```text
5
```

**Method:** The square root of the sum of the squared weights.

### INFLUENCE_WEIGHTS_LINEAR

**In plain words:** Tells you how much each table point counts in a linearly interpolated value.

**Call:** `=INTERP.INFLUENCE_WEIGHTS_LINEAR(x, xq)`

**Inputs:**

| Name | Type and size | Unit | Meaning and limits |
|---|---|---|---|
| `x` | numeric range; vector | U | Finite, strictly increasing nodes. |
| `xq` | number | U | Query point, from the first node to the last node. |

**Result:** A row with one weight for each node. The weights sum to 1.

**Errors:**

`#NUM!`: Fewer than 2 nodes, nodes not increasing, a value that is not finite, or `xq` outside the nodes.

**Example:**

```excel
=INTERP.INFLUENCE_WEIGHTS_LINEAR({0,1},0.25)
```

```text
0.75, 0.25
```

**Method:** Only the two nodes of the piece of `xq` have a weight.

### INFLUENCE_WEIGHTS_CUBIC

**In plain words:** Tells you how much each table point counts in a cubic spline value.

**Call:** `=INTERP.INFLUENCE_WEIGHTS_CUBIC(x, xq, end)`

**Inputs:**

| Name | Type and size | Unit | Meaning and limits |
|---|---|---|---|
| `x` | numeric range; vector | U | Finite, strictly increasing nodes; at least 3. |
| `xq` | number | U | Query point, from the first node to the last node. |
| `end` | integer, optional | none | 0 not-a-knot ends (the default), 1 natural ends. |

**Result:** A row with one weight for each node. The weights sum to 1.

**Errors:**

`#NUM!`: Fewer than 3 nodes, nodes not increasing, a value that is not finite, or `xq` outside the nodes.

`#VALUE!`: `end` is not 0 or 1.

**Example:**

```excel
=INTERP.INFLUENCE_WEIGHTS_CUBIC({0,1,2},1)
```

```text
0, 1, 0
```

**Method:** The spline value is a sum of weights times table values; the weights are the spline value for unit table values.

### LINEAR_U_COV

**In plain words:** Interpolates linearly and gives the uncertainty of the result when the errors of the table values are linked (a covariance matrix).

**Call:** `=INTERP.LINEAR_U_COV(x, y, cov, xq)`

**Inputs:**

| Name | Type and size | Unit | Meaning and limits |
|---|---|---|---|
| `x` | numeric range; vector | U | Finite, strictly increasing nodes. |
| `y` | numeric range; vector | V | One table value for each node. |
| `cov` | numeric range; square matrix | V squared | Covariance matrix of the `y` values, n by n for n nodes, symmetric, with a diagonal that is not negative. |
| `xq` | number | U | Query point, from the first node to the last node. |

**Result:** A row of two cells: the value, then its standard uncertainty, both in V.

**Errors:**

`#NUM!`: Fewer than 2 nodes, nodes not increasing, a value that is not finite, `cov` not n by n, a negative variance on its diagonal, or `xq` outside the nodes.

**Example:**

```excel
=INTERP.LINEAR_U_COV({0,1},{10,20},{0.04,0;0,0.04},0.5)
```

```text
15, 0.141421356237
```

**Method:** The variance is the weight vector times the matrix times the weight vector.

### LINEAR_U_XQ

**In plain words:** Interpolates linearly and gives the uncertainty of the result when the query point is also uncertain.

**Call:** `=INTERP.LINEAR_U_XQ(x, y, u, xq, u_xq)`

**Inputs:**

| Name | Type and size | Unit | Meaning and limits |
|---|---|---|---|
| `x` | numeric range; vector | U | Finite, strictly increasing nodes. |
| `y` | numeric range; vector | V | One table value for each node. |
| `u` | numeric range; vector | V | Standard uncertainty of each `y`; finite and not negative. |
| `xq` | number | U | Query point, from the first node to the last node. |
| `u_xq` | number | U | Standard uncertainty of the query point; finite and not negative. |

**Result:** A row of two cells: the value, then its standard uncertainty, both in V.

**Errors:**

`#NUM!`: Fewer than 2 nodes, nodes not increasing, a value that is not finite, a negative uncertainty, `xq` outside the nodes, lists of different length, or a `u_xq` that is negative or not finite.

**Example:**

```excel
=INTERP.LINEAR_U_XQ({0,1},{10,20},{0.2,0.2},0.5,0)
```

```text
15, 0.141421356237
```

**Method:** The variance of the table values and the variance from the slope times `u_xq` add.

### COVARIANCE_BETWEEN_LINEAR

**In plain words:** Tells you how two linearly interpolated values at two query points vary together.

**Call:** `=INTERP.COVARIANCE_BETWEEN_LINEAR(x, u, xq1, xq2)`

**Inputs:**

| Name | Type and size | Unit | Meaning and limits |
|---|---|---|---|
| `x` | numeric range; vector | U | Finite, strictly increasing nodes. |
| `u` | numeric range; vector | V | Standard uncertainty of each table value; finite and not negative. |
| `xq1` | number | U | First query point, from the first node to the last node. |
| `xq2` | number | U | Second query point, from the first node to the last node. |

**Result:** One number: the covariance, in V squared. The errors of the table values must be independent.

**Errors:**

`#NUM!`: Fewer than 2 nodes, nodes not increasing, a value that is not finite, a negative uncertainty, or a query point outside the nodes.

**Example:**

```excel
=INTERP.COVARIANCE_BETWEEN_LINEAR({0,1,2},{0.1,0.1,0.1},0.5,0.5)
```

```text
0.005
```

**Method:** It is the sum over the nodes of weight 1 times weight 2 times uncertainty squared.

### CUBIC_U_COV

**In plain words:** Interpolates with a cubic spline and gives the uncertainty of the result when the errors of the table values are linked (a covariance matrix).

**Call:** `=INTERP.CUBIC_U_COV(x, y, cov, xq, end)`

**Inputs:**

| Name | Type and size | Unit | Meaning and limits |
|---|---|---|---|
| `x` | numeric range; vector | U | Finite, strictly increasing nodes; at least 3. |
| `y` | numeric range; vector | V | One table value for each node. |
| `cov` | numeric range; square matrix | V squared | Covariance matrix of the `y` values, n by n for n nodes, symmetric, with a diagonal that is not negative. |
| `xq` | number | U | Query point, from the first node to the last node. |
| `end` | integer, optional | none | 0 not-a-knot ends (the default), 1 natural ends. |

**Result:** A row of two cells: the value, then its standard uncertainty, both in V.

**Errors:**

`#NUM!`: Fewer than 3 nodes, nodes not increasing, a value that is not finite, `cov` not n by n, a negative variance on its diagonal, or `xq` outside the nodes.

`#VALUE!`: `end` is not 0 or 1.

**Example:**

```excel
=INTERP.CUBIC_U_COV({0,1,2,3},{0,1,8,27},{0.01,0,0,0;0,0.01,0,0;0,0,0.01,0;0,0,0,0.01},1.5)
```

```text
A value, then a positive uncertainty.
```

**Method:** The variance is the influence weight vector times the matrix times the weight vector.

### CUBIC_U_XQ

**In plain words:** Interpolates with a cubic spline and gives the uncertainty of the result when the query point is also uncertain.

**Call:** `=INTERP.CUBIC_U_XQ(x, y, u, xq, u_xq, end)`

**Inputs:**

| Name | Type and size | Unit | Meaning and limits |
|---|---|---|---|
| `x` | numeric range; vector | U | Finite, strictly increasing nodes; at least 3. |
| `y` | numeric range; vector | V | One table value for each node. |
| `u` | numeric range; vector | V | Standard uncertainty of each `y`; finite and not negative. |
| `xq` | number | U | Query point, from the first node to the last node. |
| `u_xq` | number | U | Standard uncertainty of the query point; finite and not negative. |
| `end` | integer, optional | none | 0 not-a-knot ends (the default), 1 natural ends. |

**Result:** A row of two cells: the value, then its standard uncertainty, both in V.

**Errors:**

`#NUM!`: Fewer than 3 nodes, nodes not increasing, a value that is not finite, a negative uncertainty, `xq` outside the nodes, lists of different length, or a `u_xq` that is negative or not finite.

`#VALUE!`: `end` is not 0 or 1.

**Example:**

```excel
=INTERP.CUBIC_U_XQ({0,1,2,3},{0,1,8,27},{0.1,0.1,0.1,0.1},1.5,0.05)
```

```text
A value, then a positive uncertainty.
```

**Method:** The variance of the table values and the variance from the slope times `u_xq` add.

### COVARIANCE_BETWEEN_CUBIC

**In plain words:** Tells you how two cubic spline values at two query points vary together.

**Call:** `=INTERP.COVARIANCE_BETWEEN_CUBIC(x, u, xq1, xq2, end)`

**Inputs:**

| Name | Type and size | Unit | Meaning and limits |
|---|---|---|---|
| `x` | numeric range; vector | U | Finite, strictly increasing nodes; at least 3. |
| `u` | numeric range; vector | V | Standard uncertainty of each table value; finite and not negative. |
| `xq1` | number | U | First query point, from the first node to the last node. |
| `xq2` | number | U | Second query point, from the first node to the last node. |
| `end` | integer, optional | none | 0 not-a-knot ends (the default), 1 natural ends. |

**Result:** One number: the covariance, in V squared. The errors of the table values must be independent.

**Errors:**

`#NUM!`: Fewer than 3 nodes, nodes not increasing, a value that is not finite, a negative uncertainty, or a query point outside the nodes.

`#VALUE!`: `end` is not 0 or 1.

**Example:**

```excel
=INTERP.COVARIANCE_BETWEEN_CUBIC({0,1,2,3},{0.1,0.1,0.1,0.1},1.5,1.5)
```

```text
A positive number.
```

**Method:** It is the sum over the nodes of influence weight 1 times influence weight 2 times uncertainty squared.

### PCHIP_U_XQ

**In plain words:** Interpolates with PCHIP and gives the uncertainty of the result when the query point is also uncertain.

**Call:** `=INTERP.PCHIP_U_XQ(x, y, u, xq, u_xq)`

**Inputs:**

| Name | Type and size | Unit | Meaning and limits |
|---|---|---|---|
| `x` | numeric range; vector | U | Finite, strictly increasing nodes. |
| `y` | numeric range; vector | V | One table value for each node. |
| `u` | numeric range; vector | V | Standard uncertainty of each `y`; finite and not negative. |
| `xq` | number | U | Query point, from the first node to the last node. |
| `u_xq` | number | U | Standard uncertainty of the query point; finite and not negative. |

**Result:** A row of two cells: the value, then its standard uncertainty, both in V.

**Errors:**

`#NUM!`: Fewer than 2 nodes, nodes not increasing, a value that is not finite, a negative uncertainty, `xq` outside the nodes, lists of different length, or a `u_xq` that is negative or not finite.

**Example:**

```excel
=INTERP.PCHIP_U_XQ({0,1,2,3},{1,3,5,7},{0.1,0.1,0.1,0.1},1.5,0.05)
```

```text
A value, then a positive uncertainty.
```

**Method:** The variance of the table values and the variance from the slope times `u_xq` add. The rule-switch flag is not returned.

### AKIMA_U_XQ

**In plain words:** Interpolates with the Akima method and gives the uncertainty of the result when the query point is also uncertain.

**Call:** `=INTERP.AKIMA_U_XQ(x, y, u, xq, u_xq)`

**Inputs:**

| Name | Type and size | Unit | Meaning and limits |
|---|---|---|---|
| `x` | numeric range; vector | U | Finite, strictly increasing nodes. |
| `y` | numeric range; vector | V | One table value for each node. |
| `u` | numeric range; vector | V | Standard uncertainty of each `y`; finite and not negative. |
| `xq` | number | U | Query point, from the first node to the last node. |
| `u_xq` | number | U | Standard uncertainty of the query point; finite and not negative. |

**Result:** A row of two cells: the value, then its standard uncertainty, both in V.

**Errors:**

`#NUM!`: Fewer than 2 nodes, nodes not increasing, a value that is not finite, a negative uncertainty, `xq` outside the nodes, lists of different length, or a `u_xq` that is negative or not finite.

**Example:**

```excel
=INTERP.AKIMA_U_XQ({0,1,2,3,4},{1,3,5,7,9},{0.1,0.1,0.1,0.1,0.1},1.5,0.05)
```

```text
A value, then a positive uncertainty.
```

**Method:** The variance of the table values and the variance from the slope times `u_xq` add. The rule-switch flag is not returned.

## Errors

| Failure | Worksheet error |
|---|---|
| Core statuses 1..8: too few points, nonincreasing knots, nonfinite values, length mismatch, short work buffer, invalid input, outside grid, result out of range | `#NUM!` |
| Other `InterpError` statuses, including two equal points or an ill-conditioned fit in `RBF_FIT` (status 11) and bad selector codes (`bad_call`, status 100) | `#VALUE!` |

Hover over an error cell to inspect the message passed to `CustomFunctions.Error`:
`<input>: <wrapper message>`. The wrapper message starts with the status name and
number, followed by any input name and reason. Input may be empty; `CHECK_GRID`
and `CHECK_VALUES` preserve the caller's `name`. The adapter supports `#N/A`, but
no current status maps to it. Other exceptions pass through; a wasm panic traps.


The XLL maps invalid selectors and malformed numeric inputs to #NUM!.
It exposes only the cell error, with no detailed error struct.
Correct bad lengths, grid order or selectors as listed in each function section.
For a result out of range, rescale your data. For a host failure with valid data, report a bug.
A blocked spill area gives Excel's #SPILL! error; clear the destination cells.

## Number types

Both add-ins use double precision, about 16 significant digits. There is no single-precision formula.
Units are not stored in cells by this library. Keep each input in the same units.
The examples print at most 12 significant digits. Semicolons separate output rows; commas separate columns.

## Accuracy

The core was compared with exact rational calculations and independent high-precision calculations.
The largest measured error divided by its allowed error was 0.1254 for double and 0.1215 for single.
A ratio below 1 passes. These are scaled errors, not percentages of the result.
The allowed error depends on the size of the local calculation and the number type.
Office and XLL replay also compare double result bits with the native core.
These comparisons do not bound errors in your measurements or all possible inputs.
See the [measured report](https://github.com/ricemath/ricemath-interp/blob/main/docs/validation-report.json).

## Release notes

- **Repository version 0.1.2 (2026-12-14):** Plain-language descriptions for the library and every function.
- **Repository version 0.1.1:** Build Excel from this checkout; no package registry release.

See the [full release notes](https://github.com/ricemath/ricemath-interp/blob/main/CHANGELOG.md).

## Help

Report a problem on the [issues page](https://github.com/ricemath/ricemath-interp/issues).
Include your application version, input data and error message.

## Technical notes

Sideloading and online validation are owner steps.
The gate checks the local build and manifest; it launches no Excel or server.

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

### Checked Node example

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

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-interp/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-interp/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
