# INTERP, for Excel

**Languages:** [Rust](https://github.com/ricemath/ricemath-interp/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-interp/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-interp/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-interp/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-interp/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-interp/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-interp/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-interp/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-interp/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-interp/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-interp/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-interp/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-interp/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-interp/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-interp/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-interp/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-interp/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-interp/blob/main/docs/pages/under-construction.md#vb)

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

Use numeric cells or rectangular ranges. Ranges are read row by row.
Leave spill cells empty. Slopes and batches spill down a column in Office; XLL slopes spill across a row.
Evaluation results spill across a row. Integral results occupy one cell.
An nx-by-ny height range stores the value at x row i and y column j.
Office counts, products and argument, result and work lists are limited to 16777216 numbers.
XLL counts are in 0..16777216; results contain 1..16384 numbers and work storage at most 50331648 numbers.
The XLL rejects text, blank and Boolean cells as numeric input.
An interior knot uses the piece on its right for the second derivative.

The class methods PiecewiseCubic::eval and PiecewiseCubic::integral are exposed as cubic_eval and cubic_integral.

Not in this language: PiecewiseCubic::eval, PiecewiseCubic::integral, Linear::new, Linear::value, Linear::derivative, PiecewiseCubic::new, PiecewiseCubic::value, PiecewiseCubic::derivative, PiecewiseCubic::second_derivative

[check_grid](#check_grid) | [check_values](#check_values) | [find_interval](#find_interval) | [cubic_spline_slopes](#cubic_spline_slopes) | [periodic_spline_slopes](#periodic_spline_slopes) | [pchip_slopes](#pchip_slopes) | [akima_slopes](#akima_slopes) | [makima_slopes](#makima_slopes) | [linear_eval](#linear_eval) | [cubic_eval](#cubic_eval) | [linear_integral](#linear_integral) | [cubic_integral](#cubic_integral) | [linear_values_sorted](#linear_values_sorted) | [cubic_values_sorted](#cubic_values_sorted) | [bilinear](#bilinear) | [bicubic_slopes](#bicubic_slopes) | [bicubic](#bicubic) | [bspline_basis](#bspline_basis) | [bspline_basis_derivs](#bspline_basis_derivs) | [bspline_value](#bspline_value) | [bspline_derivative](#bspline_derivative) | [bspline_integral](#bspline_integral) | [bspline_insert_knot](#bspline_insert_knot) | [bspline_interpolate_knots](#bspline_interpolate_knots) | [bspline_interpolate](#bspline_interpolate) | [bspline_interpolate_end](#bspline_interpolate_end) | [bspline_least_squares](#bspline_least_squares) | [smoothing_spline_lambda](#smoothing_spline_lambda) | [smoothing_spline_sse](#smoothing_spline_sse) | [smoothing_spline_gcv](#smoothing_spline_gcv)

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

Office add-in only.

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

Office add-in only.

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

### BSPLINE_BASIS

**In plain words:** Gives the values of the B-spline basis functions that are not zero at one point.

**Call:** `=INTERP.BSPLINE_BASIS(t, k, x)`

Office only. There is no XLL form.

**Inputs:**

| Name | Type and size | Unit | Meaning and limits |
|---|---|---|---|
| `t` | numeric range | see the text | Finite knots in x units, rising, read row by row; n+k+1 of them. |
| `k` | numeric cell | see the text | Dimensionless integer degree, 0 to 7. |
| `x` | numeric cell | see the text | Point in x units, inside the knots. |

**Result:** Column: the number of the first knot interval, then k+1 basis values (dimensionless).

**Errors:**

`#NUM!`: A knot or data value is NaN or infinite, knots do not rise, there are too few points, a count or number is outside its limit, or a point is outside the knots. Correct the input named in the message. `#VALUE!`: a code is not one of the listed codes. See [Errors](#errors) for host failures.

**Example:**

<!-- replay-example -->
```excel
=INTERP.BSPLINE_BASIS({0,0,1,1},1,0.25)
```

```text
1.00000000000; 0.750000000000; 0.250000000000
```

**Method:** It uses the Cox-de Boor recurrence and a banded solver.

### BSPLINE_BASIS_DERIVS

**In plain words:** Gives the basis functions and their derivatives at one point.

**Call:** `=INTERP.BSPLINE_BASIS_DERIVS(t, k, x, order)`

Office only. There is no XLL form.

**Inputs:**

| Name | Type and size | Unit | Meaning and limits |
|---|---|---|---|
| `t` | numeric range | see the text | Finite knots in x units, rising, read row by row; n+k+1 of them. |
| `k` | numeric cell | see the text | Dimensionless integer degree, 0 to 7. |
| `x` | numeric cell | see the text | Point in x units, inside the knots. |
| `order` | numeric cell | see the text | Dimensionless integer, 0 to k: the highest derivative. |

**Result:** Column: the interval number, then (order+1)*(k+1) values, the values of each order in turn.

**Errors:**

`#NUM!`: A knot or data value is NaN or infinite, knots do not rise, there are too few points, a count or number is outside its limit, or a point is outside the knots. Correct the input named in the message. `#VALUE!`: a code is not one of the listed codes. See [Errors](#errors) for host failures.

**Example:**

<!-- replay-example -->
```excel
=INTERP.BSPLINE_BASIS_DERIVS({0,0,1,1},1,0.25,1)
```

```text
1.00000000000; 0.750000000000; 0.250000000000; -1.00000000000; 1.00000000000
```

**Method:** It uses the Cox-de Boor recurrence and a banded solver.

### BSPLINE_VALUE

**In plain words:** Gives the value of a B-spline at one point.

**Call:** `=INTERP.BSPLINE_VALUE(t, c, k, x)`

Office only. There is no XLL form.

**Inputs:**

| Name | Type and size | Unit | Meaning and limits |
|---|---|---|---|
| `t` | numeric range | see the text | Finite knots in x units, rising, read row by row; n+k+1 of them. |
| `c` | numeric range | see the text | Finite coefficients in y units, n of them. |
| `k` | numeric cell | see the text | Dimensionless integer degree, 0 to 7. |
| `x` | numeric cell | see the text | Point in x units, inside the knots. |

**Result:** Value in y units.

**Errors:**

`#NUM!`: A knot or data value is NaN or infinite, knots do not rise, there are too few points, a count or number is outside its limit, or a point is outside the knots. Correct the input named in the message. `#VALUE!`: a code is not one of the listed codes. See [Errors](#errors) for host failures.

**Example:**

<!-- replay-example -->
```excel
=INTERP.BSPLINE_VALUE({0,0,1,1},{1,3},1,0.25)
```

```text
1.50000000000
```

**Method:** It uses the Cox-de Boor recurrence and a banded solver.

### BSPLINE_DERIVATIVE

**In plain words:** Gives a derivative of a B-spline at one point.

**Call:** `=INTERP.BSPLINE_DERIVATIVE(t, c, k, x, order, extrapolate)`

Office only. There is no XLL form.

**Inputs:**

| Name | Type and size | Unit | Meaning and limits |
|---|---|---|---|
| `t` | numeric range | see the text | Finite knots in x units, rising, read row by row; n+k+1 of them. |
| `c` | numeric range | see the text | Finite coefficients in y units, n of them. |
| `k` | numeric cell | see the text | Dimensionless integer degree, 0 to 7. |
| `x` | numeric cell | see the text | Point in x units. |
| `order` | numeric cell | see the text | Dimensionless integer, 0 to k. Optional; default 1. |
| `extrapolate` | numeric cell | see the text | Dimensionless integer: 0 error, 1 endPiece. Optional; default 0. |

**Result:** Derivative in y units per x unit to the power order.

**Errors:**

`#NUM!`: A knot or data value is NaN or infinite, knots do not rise, there are too few points, a count or number is outside its limit, or a point is outside the knots. Correct the input named in the message. `#VALUE!`: a code is not one of the listed codes. See [Errors](#errors) for host failures.

**Example:**

<!-- replay-example -->
```excel
=INTERP.BSPLINE_DERIVATIVE({0,0,1,1},{1,3},1,0.25,1,0)
```

```text
2.00000000000
```

**Method:** It uses the Cox-de Boor recurrence and a banded solver.

### BSPLINE_INTEGRAL

**In plain words:** Gives the integral of a B-spline between two points.

**Call:** `=INTERP.BSPLINE_INTEGRAL(t, c, k, a, b)`

Office only. There is no XLL form.

**Inputs:**

| Name | Type and size | Unit | Meaning and limits |
|---|---|---|---|
| `t` | numeric range | see the text | Finite knots in x units, rising, read row by row; n+k+1 of them. |
| `c` | numeric range | see the text | Finite coefficients in y units, n of them. |
| `k` | numeric cell | see the text | Dimensionless integer degree, 0 to 7. |
| `a` | numeric cell | see the text | Start in x units, inside the knots. |
| `b` | numeric cell | see the text | End in x units, inside the knots. |

**Result:** Integral in y times x units.

**Errors:**

`#NUM!`: A knot or data value is NaN or infinite, knots do not rise, there are too few points, a count or number is outside its limit, or a point is outside the knots. Correct the input named in the message. `#VALUE!`: a code is not one of the listed codes. See [Errors](#errors) for host failures.

**Example:**

<!-- replay-example -->
```excel
=INTERP.BSPLINE_INTEGRAL({0,0,1,1},{1,3},1,0,1)
```

```text
2.00000000000
```

**Method:** It uses the Cox-de Boor recurrence and a banded solver.

### BSPLINE_INSERT_KNOT

**In plain words:** Adds one knot to a B-spline. The curve does not change.

**Call:** `=INTERP.BSPLINE_INSERT_KNOT(t, c, k, x)`

Office only. There is no XLL form.

**Inputs:**

| Name | Type and size | Unit | Meaning and limits |
|---|---|---|---|
| `t` | numeric range | see the text | Finite knots in x units, rising, read row by row; n+k+1 of them. |
| `c` | numeric range | see the text | Finite coefficients in y units, n of them. |
| `k` | numeric cell | see the text | Dimensionless integer degree, 0 to 7. |
| `x` | numeric cell | see the text | New knot in x units, inside the knots. |

**Result:** Column: n+k+2 knots (x units), then n+1 coefficients (y units).

**Errors:**

`#NUM!`: A knot or data value is NaN or infinite, knots do not rise, there are too few points, a count or number is outside its limit, or a point is outside the knots. Correct the input named in the message. `#VALUE!`: a code is not one of the listed codes. See [Errors](#errors) for host failures.

**Example:**

<!-- replay-example -->
```excel
=INTERP.BSPLINE_INSERT_KNOT({0,0,1,1},{1,3},1,0.5)
```

```text
0.00000000000; 0.00000000000; 0.500000000000; 1.00000000000; 1.00000000000; 1.00000000000; 2.00000000000; 3.00000000000
```

**Method:** It uses the Cox-de Boor recurrence and a banded solver.

### BSPLINE_INTERPOLATE_KNOTS

**In plain words:** Finds the coefficients of the B-spline that passes through your data, for knots that you give.

**Call:** `=INTERP.BSPLINE_INTERPOLATE_KNOTS(t, x, y, k)`

Office only. There is no XLL form.

**Inputs:**

| Name | Type and size | Unit | Meaning and limits |
|---|---|---|---|
| `t` | numeric range | see the text | Finite knots in x units, rising, read row by row. |
| `x` | numeric range | see the text | Finite increasing data points in x units, n of them. |
| `y` | numeric range | see the text | Finite data values in y units, same count as x. |
| `k` | numeric cell | see the text | Dimensionless integer degree, 0 to 7. |

**Result:** Column of n coefficients in y units.

**Errors:**

`#NUM!`: A knot or data value is NaN or infinite, knots do not rise, there are too few points, a count or number is outside its limit, or a point is outside the knots. Correct the input named in the message. `#VALUE!`: a code is not one of the listed codes. See [Errors](#errors) for host failures.

**Example:**

<!-- replay-example -->
```excel
=INTERP.BSPLINE_INTERPOLATE_KNOTS({0,0,1,1},{0,1},{1,3},1)
```

```text
1.00000000000; 3.00000000000
```

**Method:** It uses the Cox-de Boor recurrence and a banded solver.

### BSPLINE_INTERPOLATE

**In plain words:** Finds the B-spline of the degree that you give that passes through your data. It chooses the knots.

**Call:** `=INTERP.BSPLINE_INTERPOLATE(x, y, k)`

Office only. There is no XLL form.

**Inputs:**

| Name | Type and size | Unit | Meaning and limits |
|---|---|---|---|
| `x` | numeric range | see the text | Finite increasing data points in x units, at least k+1. |
| `y` | numeric range | see the text | Finite data values in y units, same count as x. |
| `k` | numeric cell | see the text | Dimensionless integer degree, 0 to 7. |

**Result:** Column: n+k+1 knots (x units), then n coefficients (y units), n the count of x.

**Errors:**

`#NUM!`: A knot or data value is NaN or infinite, knots do not rise, there are too few points, a count or number is outside its limit, or a point is outside the knots. Correct the input named in the message. `#VALUE!`: a code is not one of the listed codes. See [Errors](#errors) for host failures.

**Example:**

<!-- replay-example -->
```excel
=INTERP.BSPLINE_INTERPOLATE({0,1,2,3},{0,1,0,1},3)
```

```text
0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 3.00000000000; 3.00000000000; 3.00000000000; 3.00000000000; 0.00000000000; 3.33333333333; -2.33333333333; 1.00000000000
```

**Method:** It uses the Cox-de Boor recurrence and a banded solver.

### BSPLINE_INTERPOLATE_END

**In plain words:** Finds the B-spline through your data with the end condition that you choose: not-a-knot, natural or clamped.

**Call:** `=INTERP.BSPLINE_INTERPOLATE_END(x, y, k, end, left, right)`

Office only. There is no XLL form.

**Inputs:**

| Name | Type and size | Unit | Meaning and limits |
|---|---|---|---|
| `x` | numeric range | see the text | Finite increasing data points in x units. |
| `y` | numeric range | see the text | Finite data values in y units, same count as x. |
| `k` | numeric cell | see the text | Dimensionless integer degree, 0 to 7; odd for end 1 and 2. |
| `end` | numeric cell | see the text | Dimensionless integer: 0 not-a-knot, 1 natural, 2 clamped. |
| `left` | numeric range | see the text | Derivatives of order 1 up to (k-1)/2 at the first point, for end 2; ignored for the other ends. |
| `right` | numeric range | see the text | Derivatives of order 1 up to (k-1)/2 at the last point, for end 2; ignored for the other ends. |

**Result:** Column: the knots (x units), then the coefficients (y units); for end 0 n+k+1 and n, else n+2k and n+k-1.

**Errors:**

`#NUM!`: A knot or data value is NaN or infinite, knots do not rise, there are too few points, a count or number is outside its limit, or a point is outside the knots. Correct the input named in the message. `#VALUE!`: a code is not one of the listed codes. See [Errors](#errors) for host failures.

**Example:**

<!-- replay-example -->
```excel
=INTERP.BSPLINE_INTERPOLATE_END({0,1,2,3},{0,1,0,1},3,1,{0},{0})
```

```text
0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 1.00000000000; 2.00000000000; 3.00000000000; 3.00000000000; 3.00000000000; 3.00000000000; 0.00000000000; 0.555555555556; 1.66666666667; -0.666666666667; 0.444444444444; 1.00000000000
```

**Method:** It uses the Cox-de Boor recurrence and a banded solver.

### BSPLINE_LEAST_SQUARES

**In plain words:** Finds the B-spline, with knots that you give, that is closest to noisy data.

**Call:** `=INTERP.BSPLINE_LEAST_SQUARES(t, x, y, k)`

Office only. There is no XLL form.

**Inputs:**

| Name | Type and size | Unit | Meaning and limits |
|---|---|---|---|
| `t` | numeric range | see the text | Finite knots in x units, rising, read row by row. |
| `x` | numeric range | see the text | Finite data points in x units. |
| `y` | numeric range | see the text | Finite data values in y units, same count as x. |
| `k` | numeric cell | see the text | Dimensionless integer degree, 0 to 7. |

**Result:** Column of n coefficients in y units.

**Errors:**

`#NUM!`: A knot or data value is NaN or infinite, knots do not rise, there are too few points, a count or number is outside its limit, or a point is outside the knots. Correct the input named in the message. `#VALUE!`: a code is not one of the listed codes. See [Errors](#errors) for host failures.

**Example:**

<!-- replay-example -->
```excel
=INTERP.BSPLINE_LEAST_SQUARES({0,0,1,1},{0,0.5,1},{1,2,3},1)
```

```text
1.00000000000; 3.00000000000
```

**Method:** It uses the Cox-de Boor recurrence and a banded solver.

### SMOOTHING_SPLINE_LAMBDA

**In plain words:** Fits a smooth curve to noisy data for a smoothing parameter that you give.

**Call:** `=INTERP.SMOOTHING_SPLINE_LAMBDA(x, y, lambda, w)`

Office only. There is no XLL form.

**Inputs:**

| Name | Type and size | Unit | Meaning and limits |
|---|---|---|---|
| `x` | numeric range | see the text | Finite increasing data points in x units, at least 3. |
| `y` | numeric range | see the text | Finite data values in y units, same count as x. |
| `lambda` | numeric cell | see the text | Finite smoothing parameter, not negative, in x cubed per weight. |
| `w` | numeric range | see the text | Weights above 0, same count as x (use 1 for equal weights). |

**Result:** Column: lambda, effective degrees of freedom, squared error (y squared), n fitted values (y units), n slopes (y per x).

**Errors:**

`#NUM!`: A knot or data value is NaN or infinite, knots do not rise, there are too few points, a count or number is outside its limit, or a point is outside the knots. Correct the input named in the message. `#VALUE!`: a code is not one of the listed codes. See [Errors](#errors) for host failures.

**Example:**

<!-- replay-example -->
```excel
=INTERP.SMOOTHING_SPLINE_LAMBDA({0,1,2,3,4},{0,1,0,1,0},0.5,{1,1,1,1,1})
```

```text
0.500000000000; 2.96377306904; 0.863720694890; 0.214285714286; 0.512987012987; 0.545454545455; 0.512987012987; 0.214285714286; 0.370129870130; 0.155844155844; -1.73472347598e-16; -0.155844155844; -0.370129870130
```

**Method:** It solves a banded system for the natural cubic spline, and tries values of the smoothing parameter where needed.

### SMOOTHING_SPLINE_SSE

**In plain words:** Fits a smooth curve whose squared error is a target that you give.

**Call:** `=INTERP.SMOOTHING_SPLINE_SSE(x, y, target, w)`

Office only. There is no XLL form.

**Inputs:**

| Name | Type and size | Unit | Meaning and limits |
|---|---|---|---|
| `x` | numeric range | see the text | Finite increasing data points in x units, at least 3. |
| `y` | numeric range | see the text | Finite data values in y units, same count as x. |
| `target` | numeric cell | see the text | Finite squared error above 0, in y squared. |
| `w` | numeric range | see the text | Weights above 0, same count as x (use 1 for equal weights). |

**Result:** Column: lambda, effective degrees of freedom, squared error (y squared), n fitted values (y units), n slopes (y per x).

**Errors:**

`#NUM!`: A knot or data value is NaN or infinite, knots do not rise, there are too few points, a count or number is outside its limit, or a point is outside the knots. Correct the input named in the message. `#VALUE!`: a code is not one of the listed codes. See [Errors](#errors) for host failures.

**Example:**

<!-- replay-example -->
```excel
=INTERP.SMOOTHING_SPLINE_SSE({0,1,2,3,4},{0,1,0,1,0},0.2,{1,1,1,1,1})
```

```text
0.0296096307171; 4.33670148820; 0.200000000000; 0.0720867406512; 0.777453233705; 0.300920051288; 0.777453233705; 0.0720867406512; 1.11112828353; -0.106157087905; -1.66533453694e-16; 0.106157087905; -1.11112828353
```

**Method:** It solves a banded system for the natural cubic spline, and tries values of the smoothing parameter where needed.

### SMOOTHING_SPLINE_GCV

**In plain words:** Fits a smooth curve to noisy data. Cross-validation chooses the smoothing parameter.

**Call:** `=INTERP.SMOOTHING_SPLINE_GCV(x, y, w)`

Office only. There is no XLL form.

**Inputs:**

| Name | Type and size | Unit | Meaning and limits |
|---|---|---|---|
| `x` | numeric range | see the text | Finite increasing data points in x units, at least 3. |
| `y` | numeric range | see the text | Finite data values in y units, same count as x. |
| `w` | numeric range | see the text | Weights above 0, same count as x (use 1 for equal weights). |

**Result:** Column: lambda, effective degrees of freedom, squared error (y squared), n fitted values (y units), n slopes (y per x).

**Errors:**

`#NUM!`: A knot or data value is NaN or infinite, knots do not rise, there are too few points, a count or number is outside its limit, or a point is outside the knots. Correct the input named in the message. `#VALUE!`: a code is not one of the listed codes. See [Errors](#errors) for host failures.

**Example:**

<!-- replay-example -->
```excel
=INTERP.SMOOTHING_SPLINE_GCV({0,1,2,3,4},{0,1,0.2,1.1,0.1},{1,1,1,1,1})
```

```text
1.11103303802e+12; 2.00000000000; 1.09900000000; 0.420000000000; 0.450000000000; 0.480000000000; 0.510000000000; 0.540000000000; 0.0300000000005; 0.0300000000003; 0.0300000000000; 0.0299999999997; 0.0299999999995
```

**Method:** It solves a banded system for the natural cubic spline, and tries values of the smoothing parameter where needed.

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
