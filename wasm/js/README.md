# @ricemath/interp, for JavaScript and TypeScript

**Languages:** [Rust](https://github.com/ricemath/ricemath-interp/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-interp/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-interp/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-interp/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-interp/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-interp/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-interp/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-interp/blob/main/docs/pages/under-construction.md#java) | [Ada (under construction)](https://github.com/ricemath/ricemath-interp/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-interp/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-interp/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-interp/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-interp/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-interp/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-interp/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-interp/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-interp/blob/main/docs/pages/under-construction.md#vb)

Sometimes you know a value at only a few places. For example, you measure the temperature at 8:00, 12:00 and 16:00. You want to know the temperature at 10:30. This library works out that missing value. This is called interpolation. It also tells you how fast the value changes, and the total amount that builds up over a range. Engineers, scientists and programmers use it for sensor data, tables and curves. Example: you have the speed of a car at every 10 seconds. You ask the library for the speed at 25 seconds, and for the distance that the car drove in the first minute. The library checks your numbers and gives you an error, not a wrong answer, when they are bad.

In this package the library runs as a WebAssembly module (a small program that Node and browsers run). It works with `f64` and `f32` numbers. The TypeScript types are in the package.

## Install

```sh
npm install @ricemath/interp
```

- Version on npm: 0.1.1 (released 2026-12-10).
- Node 22 or later, or a browser that runs WebAssembly. The package has no dependencies.
- The package is an ES module only. Import it like this:

```js
import { load } from "@ricemath/interp";
```

## Quick start

Run this in Node. It saves as `example.mjs`.

```js
import { load } from "@ricemath/interp";

// With no argument, load() reads the .wasm file packaged with this module.
const m = await load();
const x = [0, 1, 2, 4];
const y = [1, 3, 2, 5];
const p = m.f64.linearEval(x, y, 3);
console.log(p.value, p.d1); // 3.5 1.5
console.log(m.f64.linearIntegral(x, y, 0, 4)); // 11.5
```

In a browser, `load()` fetches `ricemath_interp_wasm.wasm` from the folder of `interp.js`. A bundler can move the file. Then give the bytes or a compiled `WebAssembly.Module` to `load()`. With a source, `load()` does no fetch and no file access.

```js
import { load } from "@ricemath/interp";

const bytes = await (await fetch("/assets/ricemath_interp_wasm.wasm")).arrayBuffer();
const m = await load(bytes);
```

An error program. The call asks for a point outside the knots. It prints the error name, the error code and the status number:

```js
import { load } from "@ricemath/interp";

const m = await load();
try {
  m.f64.linearEval([0, 1, 2, 4], [1, 3, 2, 5], 9);
} catch (e) {
  console.log(e.name, e.code, e.status);
}
```

```text
InterpError outside_grid 7
```

## Functions

`load()` returns an object with `version`, `exports`, `functionNames`, `f64` and `f32`. `f64` and `f32` have the same functions. Array arguments are number arrays or numeric typed arrays. A function also exists as `m.f32.<name>`: it rounds each argument to single precision (f32) and gives f32 values. `call` calls a module function by its name in the module (for example `m.f64.call("find_interval", [3, 0, 1, 2, 4])`).

Every example below runs after these lines:

<!-- example prelude -->
```js
import { load } from "@ricemath/interp";

const m = await load();
const x = [0, 1, 2, 4];
const y = [1, 3, 2, 5];
```

| Function | Use |
|---|---|
| [`checkGrid`](#checkgrid) | Check a list of knots. |
| [`checkValues`](#checkvalues) | Check a list of values. |
| [`findInterval`](#findinterval) | Find the piece that holds a point. |
| [`linearEval`](#lineareval) | Straight-line value and slope. |
| [`linearIntegral`](#linearintegral) | Straight-line area. |
| [`cubicEval`](#cubiceval) | Cubic value, slope and bend from given slopes. |
| [`cubicIntegral`](#cubicintegral) | Cubic area. |
| [`cubicSplineSlopes`](#cubicsplineslopes) | Slopes of a cubic spline. |
| [`periodicSplineSlopes`](#periodicsplineslopes) | Slopes of a repeating spline. |
| [`pchipSlopes`](#pchipslopes) | Slopes that never overshoot. |
| [`akimaSlopes`](#akimaslopes) | Akima slopes. |
| [`makimaSlopes`](#makimaslopes) | Modified Akima slopes. |
| [`linearValuesSorted`](#linearvaluessorted) | Straight-line values at many sorted points. |
| [`cubicValuesSorted`](#cubicvaluessorted) | Cubic values at many sorted points. |
| [`bilinear`](#bilinear) | Surface value on a grid, with creases. |
| [`bicubicSlopes`](#bicubicslopes) | Slopes that `bicubic` needs. |
| [`bicubic`](#bicubic) | Smooth surface value on a grid. |

Not in this language: Linear::new, Linear::value, Linear::derivative, PiecewiseCubic::new, PiecewiseCubic::eval, PiecewiseCubic::integral, PiecewiseCubic::value, PiecewiseCubic::derivative, PiecewiseCubic::second_derivative

### `checkGrid`

- **In plain words:** Tells you if a list of knots is good to use. Use it when the list comes from a file or a user.

- **Call:** `m.f64.checkGrid(x, minPoints)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `number[]` or typed array | any unit | the knots to check | none |
| `minPoints` | `number` | count | the least number of knots that you accept | whole number from 0 to 16777216 |

- **Result:** `undefined`. The function returns when the knots are good. On `m.f32` the same function rounds each argument to single precision (f32) and gives f32 values.
- **Errors:** `InterpError`, thrown when:
  - `too_few_points`: there are fewer knots than the function needs. Correct it: give more knots.
  - `not_increasing`: a knot is not larger than the knot before it. Correct it: sort the knots and remove repeated knots.
  - `not_finite`: a number is NaN or infinite. Correct it: replace it with a finite number.

- **Example:**

```js
console.log(m.f64.checkGrid(x, 2));
```

```text
undefined
```

- **Method:** It counts the knots, then looks at each knot once.

### `checkValues`

- **In plain words:** Tells you if a list of values is good to use with a list of knots. Use it before you give the values to a function.

- **Call:** `m.f64.checkValues(v)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `v` | `number[]` or typed array | any unit | the values to check | none |

- **Result:** `undefined`. The function returns when the values are good. On `m.f32` the same function rounds each argument to single precision (f32) and gives f32 values.
- **Errors:** `InterpError`, thrown when:
  - `length_mismatch`: an array has the wrong length. Correct it: give arrays with the lengths of the Inputs table.
  - `not_finite`: a number is NaN or infinite. Correct it: replace it with a finite number.

- **Example:**

```js
console.log(m.f64.checkValues(y));
```

```text
undefined
```

- **Method:** It compares the length, then looks at each value once.

### `findInterval`

- **In plain words:** Tells you which piece of the knot list holds your point. Use it when you write your own code to pick a piece.

- **Call:** `m.f64.findInterval(x, t)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `number[]` or typed array | any unit | the knots | at least 2, increasing |
| `t` | `number` | unit of `x` | the point | a number |

- **Result:** `number`: the number of the piece, counted from 0. A point left of the first knot gives 0. A point at or right of the last knot gives the last piece. On `m.f32` the same function rounds each argument to single precision (f32) and gives f32 values.
- **Errors:** `InterpError`, thrown when:
  - `too_few_points`: there are fewer knots than the function needs. Correct it: give more knots.
  - `not_increasing`: a knot is not larger than the knot before it. Correct it: sort the knots and remove repeated knots.
  - `not_finite`: a number is NaN or infinite. Correct it: replace it with a finite number.

- **Example:**

```js
console.log(m.f64.findInterval(x, 3));
```

```text
2
```

- **Method:** It does a binary search (it halves the search range again and again).

### `linearEval`

- **In plain words:** Gives you the value and the steepness of the line at one point, in one call.

- **Call:** `m.f64.linearEval(x, y, t, extrapolate)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `number[]` or typed array | any unit | the knots | at least 2, finite, increasing |
| `y` | `number[]` or typed array | any unit | the values, one for each knot | same length as `x`, finite |
| `t` | `number` | unit of `x` | the point | finite |
| `extrapolate` | `"error"` or `"endPiece"` | - | what to do for a point outside the knots (default `"error"`) | none |

- **Result:** Object `{ value, d1 }`: the value (unit of `y`) and the first derivative (unit of `y` per unit of `x`). On `m.f32` the same function rounds each argument to single precision (f32) and gives f32 values.
- **Errors:** `InterpError`, thrown when:
  - `too_few_points`: there are fewer knots than the function needs. Correct it: give more knots.
  - `not_increasing`: a knot is not larger than the knot before it. Correct it: sort the knots and remove repeated knots.
  - `not_finite`: a number is NaN or infinite. Correct it: replace it with a finite number.
  - `length_mismatch`: an array has the wrong length. Correct it: give arrays with the lengths of the Inputs table.
  - `outside_grid`: the point is outside the knots and the rule is `error`. Correct it: move the point inside the knots, or use `endPiece`.
  - `out_of_range`: the result is too large for the number type. Correct it: scale the data.
  - `bad_call`: a rule or end kind is not one of the listed words. Correct it: use one of the listed words.

- **Example:**

```js
console.log(m.f64.linearEval(x, y, 3));
```

```text
{ value: 3.5, d1: 1.5 }
```

- **Method:** It finds the piece, then uses the line of that piece.

### `linearIntegral`

- **In plain words:** Tells you the area under the line between two points. Use it for a total, such as the distance when you know the speed.

- **Call:** `m.f64.linearIntegral(x, y, a, b, extrapolate)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `number[]` or typed array | any unit | the knots | at least 2, finite, increasing |
| `y` | `number[]` or typed array | any unit | the values, one for each knot | same length as `x`, finite |
| `a` | `number` | unit of `x` | the start point | finite |
| `b` | `number` | unit of `x` | the end point | finite; may be smaller than `a` (the sign changes) |
| `extrapolate` | `"error"` or `"endPiece"` | - | what to do for a point outside the knots (default `"error"`) | none |

- **Result:** `number`: the area under the line from `a` to `b` (unit of `y` times unit of `x`). On `m.f32` the same function rounds each argument to single precision (f32) and gives f32 values.
- **Errors:** `InterpError`, thrown when:
  - `too_few_points`: there are fewer knots than the function needs. Correct it: give more knots.
  - `not_increasing`: a knot is not larger than the knot before it. Correct it: sort the knots and remove repeated knots.
  - `not_finite`: a number is NaN or infinite. Correct it: replace it with a finite number.
  - `length_mismatch`: an array has the wrong length. Correct it: give arrays with the lengths of the Inputs table.
  - `outside_grid`: the point is outside the knots and the rule is `error`. Correct it: move the point inside the knots, or use `endPiece`.
  - `out_of_range`: the result is too large for the number type. Correct it: scale the data.
  - `bad_call`: a rule or end kind is not one of the listed words. Correct it: use one of the listed words.

- **Example:**

```js
console.log(m.f64.linearIntegral(x, y, 0, 4));
```

```text
11.5
```

- **Method:** It adds the exact area of each piece (a trapezoid) between the two points.

### `cubicEval`

- **In plain words:** Gives you the value, the slope and the bend of the curve at one point, in one call.

- **Call:** `m.f64.cubicEval(x, y, d, t, extrapolate)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `number[]` or typed array | any unit | the knots | at least 2, finite, increasing |
| `y` | `number[]` or typed array | any unit | the values, one for each knot | same length as `x`, finite |
| `d` | `number[]` or typed array | unit of `y` per unit of `x` | the slope at each knot | same length as `x`, finite; make it with a slopes function |
| `t` | `number` | unit of `x` | the point | finite |
| `extrapolate` | `"error"` or `"endPiece"` | - | what to do for a point outside the knots (default `"error"`) | none |

- **Result:** Object `{ value, d1, d2 }`: the value, the first derivative and the second derivative. On `m.f32` the same function rounds each argument to single precision (f32) and gives f32 values.
- **Errors:** `InterpError`, thrown when:
  - `too_few_points`: there are fewer knots than the function needs. Correct it: give more knots.
  - `not_increasing`: a knot is not larger than the knot before it. Correct it: sort the knots and remove repeated knots.
  - `not_finite`: a number is NaN or infinite. Correct it: replace it with a finite number.
  - `length_mismatch`: an array has the wrong length. Correct it: give arrays with the lengths of the Inputs table.
  - `outside_grid`: the point is outside the knots and the rule is `error`. Correct it: move the point inside the knots, or use `endPiece`.
  - `out_of_range`: the result is too large for the number type. Correct it: scale the data.
  - `bad_call`: a rule or end kind is not one of the listed words. Correct it: use one of the listed words.

- **Example:**

```js
const d = m.f64.pchipSlopes(x, y);
console.log(m.f64.cubicEval(x, y, d, 3));
```

```text
{
  value: 2.7083333333333335,
  d1: 1.4583333333333335,
  d2: 1.5833333333333333
}
```

- **Method:** It finds the piece and evaluates its cubic and the derivatives of the cubic.

### `cubicIntegral`

- **In plain words:** Tells you the area under the curve between two points.

- **Call:** `m.f64.cubicIntegral(x, y, d, a, b, extrapolate)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `number[]` or typed array | any unit | the knots | at least 2, finite, increasing |
| `y` | `number[]` or typed array | any unit | the values, one for each knot | same length as `x`, finite |
| `d` | `number[]` or typed array | unit of `y` per unit of `x` | the slope at each knot | same length as `x`, finite; make it with a slopes function |
| `a` | `number` | unit of `x` | the start point | finite |
| `b` | `number` | unit of `x` | the end point | finite; may be smaller than `a` |
| `extrapolate` | `"error"` or `"endPiece"` | - | what to do for a point outside the knots (default `"error"`) | none |

- **Result:** `number`: the area under the curve from `a` to `b` (unit of `y` times unit of `x`). On `m.f32` the same function rounds each argument to single precision (f32) and gives f32 values.
- **Errors:** `InterpError`, thrown when:
  - `too_few_points`: there are fewer knots than the function needs. Correct it: give more knots.
  - `not_increasing`: a knot is not larger than the knot before it. Correct it: sort the knots and remove repeated knots.
  - `not_finite`: a number is NaN or infinite. Correct it: replace it with a finite number.
  - `length_mismatch`: an array has the wrong length. Correct it: give arrays with the lengths of the Inputs table.
  - `outside_grid`: the point is outside the knots and the rule is `error`. Correct it: move the point inside the knots, or use `endPiece`.
  - `out_of_range`: the result is too large for the number type. Correct it: scale the data.
  - `bad_call`: a rule or end kind is not one of the listed words. Correct it: use one of the listed words.

- **Example:**

```js
const d = m.f64.pchipSlopes(x, y);
console.log(m.f64.cubicIntegral(x, y, d, 0, 4));
```

```text
10.73611111111111
```

- **Method:** It adds the exact integral of the cubic of each piece between the two points.

### `cubicSplineSlopes`

- **In plain words:** Makes the slopes of the smoothest curve through your points (a cubic spline: the curve bends without a jump in its slope or its bend). Use it for smooth data without noise.

- **Call:** `m.f64.cubicSplineSlopes(x, y, end)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `number[]` or typed array | any unit | the knots | at least 2, finite, increasing |
| `y` | `number[]` or typed array | any unit | the known values, one for each knot | same length as `x`, finite |
| `end` | `"notAKnot"`, `"natural"`, `{ kind: "clamped", left, right }` or `{ kind: "secondDerivative", left, right }` | slope or second derivative at the ends | how the curve ends (default `"notAKnot"`) | `left` and `right` finite |

- **Result:** `Float64Array`: the slopes, one for each knot (unit of `y` per unit of `x`). On `m.f32` the same function rounds each argument to single precision (f32) and gives f32 values.
- **Errors:** `InterpError`, thrown when:
  - `too_few_points`: there are fewer knots than the function needs. Correct it: give more knots.
  - `not_increasing`: a knot is not larger than the knot before it. Correct it: sort the knots and remove repeated knots.
  - `not_finite`: a number is NaN or infinite. Correct it: replace it with a finite number.
  - `length_mismatch`: an array has the wrong length. Correct it: give arrays with the lengths of the Inputs table.
  - `out_of_range`: the result is too large for the number type. Correct it: scale the data.
  - `bad_call`: a rule or end kind is not one of the listed words. Correct it: use one of the listed words.

- **Example:**

```js
console.log(Array.from(m.f64.cubicSplineSlopes(x, y)));
```

```text
[
  4.666666666666666,
  -0.08333333333333304,
  -1.333333333333334,
  6.666666666666669
]
```

- **Method:** It solves a tridiagonal system of equations for the slopes (the Thomas method).

### `periodicSplineSlopes`

- **In plain words:** Makes the slopes for data that repeat, such as the hour of the day or an angle. The curve joins smoothly where the data wrap around.

- **Call:** `m.f64.periodicSplineSlopes(x, y)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `number[]` or typed array | any unit | the knots | at least 3, finite, increasing; the period is the last knot minus the first |
| `y` | `number[]` or typed array | any unit | the known values, one for each knot | same length as `x`, finite; the first and the last value must be equal |

- **Result:** `Float64Array`: the slopes, one for each knot (unit of `y` per unit of `x`). On `m.f32` the same function rounds each argument to single precision (f32) and gives f32 values.
- **Errors:** `InterpError`, thrown when:
  - `too_few_points`: there are fewer knots than the function needs. Correct it: give more knots.
  - `not_increasing`: a knot is not larger than the knot before it. Correct it: sort the knots and remove repeated knots.
  - `not_finite`: a number is NaN or infinite. Correct it: replace it with a finite number.
  - `length_mismatch`: an array has the wrong length. Correct it: give arrays with the lengths of the Inputs table.
  - `out_of_range`: the result is too large for the number type. Correct it: scale the data.
  - `bad_call`: a rule or end kind is not one of the listed words. Correct it: use one of the listed words.
  - `invalid_input`: an argument breaks a rule that no other code names. Correct it: read `reason`, then change the argument.

- **Example:**

```js
const yp = [1, 3, 2, 1];
console.log(Array.from(m.f64.periodicSplineSlopes(x, yp)));
```

```text
[ 1.7999999999999998, 0.75, -1.7999999999999998, 1.7999999999999998 ]
```

- **Method:** It solves a cyclic tridiagonal system of equations for the slopes.

### `pchipSlopes`

- **In plain words:** Makes slopes that never let the curve overshoot your data. Use it when the data only go up or only go down, such as a running total.

- **Call:** `m.f64.pchipSlopes(x, y)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `number[]` or typed array | any unit | the knots | at least 2, finite, increasing |
| `y` | `number[]` or typed array | any unit | the known values, one for each knot | same length as `x`, finite |

- **Result:** `Float64Array`: the slopes, one for each knot (unit of `y` per unit of `x`). On `m.f32` the same function rounds each argument to single precision (f32) and gives f32 values.
- **Errors:** `InterpError`, thrown when:
  - `too_few_points`: there are fewer knots than the function needs. Correct it: give more knots.
  - `not_increasing`: a knot is not larger than the knot before it. Correct it: sort the knots and remove repeated knots.
  - `not_finite`: a number is NaN or infinite. Correct it: replace it with a finite number.
  - `length_mismatch`: an array has the wrong length. Correct it: give arrays with the lengths of the Inputs table.
  - `out_of_range`: the result is too large for the number type. Correct it: scale the data.

- **Example:**

```js
console.log(Array.from(m.f64.pchipSlopes(x, y)));
```

```text
[ 3.5, 0, 0, 3.1666666666666665 ]
```

- **Method:** It uses a weighted mean of the neighbour secants (the lines between points), and it sets a slope to 0 where the data change direction.

### `akimaSlopes`

- **In plain words:** Makes slopes that follow local changes of the data and are not pulled by a far point. Use it for data with a bump.

- **Call:** `m.f64.akimaSlopes(x, y)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `number[]` or typed array | any unit | the knots | at least 2, finite, increasing |
| `y` | `number[]` or typed array | any unit | the known values, one for each knot | same length as `x`, finite |

- **Result:** `Float64Array`: the slopes, one for each knot (unit of `y` per unit of `x`). On `m.f32` the same function rounds each argument to single precision (f32) and gives f32 values.
- **Errors:** `InterpError`, thrown when:
  - `too_few_points`: there are fewer knots than the function needs. Correct it: give more knots.
  - `not_increasing`: a knot is not larger than the knot before it. Correct it: sort the knots and remove repeated knots.
  - `not_finite`: a number is NaN or infinite. Correct it: replace it with a finite number.
  - `length_mismatch`: an array has the wrong length. Correct it: give arrays with the lengths of the Inputs table.
  - `out_of_range`: the result is too large for the number type. Correct it: scale the data.

- **Example:**

```js
console.log(Array.from(m.f64.akimaSlopes(x, y)));
```

```text
[ 3.5, 0.36363636363636376, 0.36363636363636354, 2.75 ]
```

- **Method:** It uses the Akima (1970) weighted mean of the nearby secants.

### `makimaSlopes`

- **In plain words:** Makes slopes like Akima, with less overshoot on flat parts. Use it for data with flat parts and bumps.

- **Call:** `m.f64.makimaSlopes(x, y)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `number[]` or typed array | any unit | the knots | at least 2, finite, increasing |
| `y` | `number[]` or typed array | any unit | the known values, one for each knot | same length as `x`, finite |

- **Result:** `Float64Array`: the slopes, one for each knot (unit of `y` per unit of `x`). On `m.f32` the same function rounds each argument to single precision (f32) and gives f32 values.
- **Errors:** `InterpError`, thrown when:
  - `too_few_points`: there are fewer knots than the function needs. Correct it: give more knots.
  - `not_increasing`: a knot is not larger than the knot before it. Correct it: sort the knots and remove repeated knots.
  - `not_finite`: a number is NaN or infinite. Correct it: replace it with a finite number.
  - `length_mismatch`: an array has the wrong length. Correct it: give arrays with the lengths of the Inputs table.
  - `out_of_range`: the result is too large for the number type. Correct it: scale the data.

- **Example:**

```js
console.log(Array.from(m.f64.makimaSlopes(x, y)));
```

```text
[ 2.807692307692308, -0.10810810810810834, 0, 2.1547619047619047 ]
```

- **Method:** It uses the modified Akima weights.

### `linearValuesSorted`

- **In plain words:** Gives you the values of a `Linear` curve at many points that are already in order.

- **Call:** `m.f64.linearValuesSorted(x, y, t, extrapolate)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `number[]` or typed array | any unit | the knots | at least 2, finite, increasing |
| `y` | `number[]` or typed array | any unit | the values, one for each knot | same length as `x`, finite |
| `t` | `number[]` or typed array | unit of `x` | the points | finite, in order from small to large |
| `extrapolate` | `"error"` or `"endPiece"` | - | what to do for a point outside the knots (default `"error"`) | none |

- **Result:** `Float64Array`: one value for each point of `t` (unit of `y`). On `m.f32` the same function rounds each argument to single precision (f32) and gives f32 values.
- **Errors:** `InterpError`, thrown when:
  - `too_few_points`: there are fewer knots than the function needs. Correct it: give more knots.
  - `not_increasing`: a knot is not larger than the knot before it. Correct it: sort the knots and remove repeated knots.
  - `not_finite`: a number is NaN or infinite. Correct it: replace it with a finite number.
  - `length_mismatch`: an array has the wrong length. Correct it: give arrays with the lengths of the Inputs table.
  - `outside_grid`: the point is outside the knots and the rule is `error`. Correct it: move the point inside the knots, or use `endPiece`.
  - `out_of_range`: the result is too large for the number type. Correct it: scale the data.
  - `bad_call`: a rule or end kind is not one of the listed words. Correct it: use one of the listed words.
  - `invalid_input`: an argument breaks a rule that no other code names. Correct it: read `reason`, then change the argument.

- **Example:**

```js
console.log(Array.from(m.f64.linearValuesSorted(x, y, [0.5, 1.5, 3])));
```

```text
[ 2, 2.5, 3.5 ]
```

- **Method:** It walks forward along the knots once, so it needs time in proportion to the knots plus the points.

### `cubicValuesSorted`

- **In plain words:** Gives you the values of a `PiecewiseCubic` curve at many points that are already in order.

- **Call:** `m.f64.cubicValuesSorted(x, y, d, t, extrapolate)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `number[]` or typed array | any unit | the knots | at least 2, finite, increasing |
| `y` | `number[]` or typed array | any unit | the values, one for each knot | same length as `x`, finite |
| `d` | `number[]` or typed array | unit of `y` per unit of `x` | the slope at each knot | same length as `x`, finite; make it with a slopes function |
| `t` | `number[]` or typed array | unit of `x` | the points | finite, in order from small to large |
| `extrapolate` | `"error"` or `"endPiece"` | - | what to do for a point outside the knots (default `"error"`) | none |

- **Result:** `Float64Array`: one value for each point of `t` (unit of `y`). On `m.f32` the same function rounds each argument to single precision (f32) and gives f32 values.
- **Errors:** `InterpError`, thrown when:
  - `too_few_points`: there are fewer knots than the function needs. Correct it: give more knots.
  - `not_increasing`: a knot is not larger than the knot before it. Correct it: sort the knots and remove repeated knots.
  - `not_finite`: a number is NaN or infinite. Correct it: replace it with a finite number.
  - `length_mismatch`: an array has the wrong length. Correct it: give arrays with the lengths of the Inputs table.
  - `outside_grid`: the point is outside the knots and the rule is `error`. Correct it: move the point inside the knots, or use `endPiece`.
  - `out_of_range`: the result is too large for the number type. Correct it: scale the data.
  - `bad_call`: a rule or end kind is not one of the listed words. Correct it: use one of the listed words.
  - `invalid_input`: an argument breaks a rule that no other code names. Correct it: read `reason`, then change the argument.

- **Example:**

```js
const d = m.f64.pchipSlopes(x, y);
console.log(Array.from(m.f64.cubicValuesSorted(x, y, d, [0.5, 1.5, 3])));
```

```text
[ 2.4375, 2.5, 2.7083333333333335 ]
```

- **Method:** It walks forward along the knots once, so it needs time in proportion to the knots plus the points.

### `bilinear`

- **In plain words:** Tells you the height of a surface at one point when you know the heights on a grid. It is simple and fast, and the surface has creases.

- **Call:** `m.f64.bilinear(x, y, z, px, py, extrapolate)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `number[]` or typed array | any unit | the knots in the first direction | at least 2, finite, increasing |
| `y` | `number[]` or typed array | any unit | the knots in the second direction | at least 2, finite, increasing |
| `z` | `number[]` or typed array | any unit | the values, row by row: `z[i * y.length + j]` is the value at `(x[i], y[j])` | `x.length * y.length` numbers, finite |
| `px` | `number` | unit of `x` | the point, first direction | finite |
| `py` | `number` | unit of `y` | the point, second direction | finite |
| `extrapolate` | `"error"` or `"endPiece"` | - | what to do for a point outside the knots (default `"error"`) | none |

- **Result:** Object `{ value, dx, dy }`: the value, the slope in the `x` direction and the slope in the `y` direction. On `m.f32` the same function rounds each argument to single precision (f32) and gives f32 values.
- **Errors:** `InterpError`, thrown when:
  - `too_few_points`: there are fewer knots than the function needs. Correct it: give more knots.
  - `not_increasing`: a knot is not larger than the knot before it. Correct it: sort the knots and remove repeated knots.
  - `not_finite`: a number is NaN or infinite. Correct it: replace it with a finite number.
  - `length_mismatch`: an array has the wrong length. Correct it: give arrays with the lengths of the Inputs table.
  - `outside_grid`: the point is outside the knots and the rule is `error`. Correct it: move the point inside the knots, or use `endPiece`.
  - `out_of_range`: the result is too large for the number type. Correct it: scale the data.
  - `bad_call`: a rule or end kind is not one of the listed words. Correct it: use one of the listed words.

- **Example:**

```js
console.log(m.f64.bilinear([0, 1], [0, 2], [2, 8, 1, 7], 0.5, 1));
```

```text
{ value: 4.5, dx: -1, dy: 3 }
```

- **Method:** It does linear interpolation in one direction, then in the other.

### `bicubicSlopes`

- **In plain words:** Makes the slopes that `bicubic` needs. Call it once for each grid.

- **Call:** `m.f64.bicubicSlopes(x, y, z)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `number[]` or typed array | any unit | the knots in the first direction | at least 2, finite, increasing |
| `y` | `number[]` or typed array | any unit | the knots in the second direction | at least 2, finite, increasing |
| `z` | `number[]` or typed array | any unit | the values, row by row: `z[i * y.length + j]` is the value at `(x[i], y[j])` | `x.length * y.length` numbers, finite |

- **Result:** `Float64Array` with `3 * x.length * y.length` numbers: first the slope in `x`, then in `y`, then the cross slope. Give it to `bicubic`. On `m.f32` the same function rounds each argument to single precision (f32) and gives f32 values.
- **Errors:** `InterpError`, thrown when:
  - `too_few_points`: there are fewer knots than the function needs. Correct it: give more knots.
  - `not_increasing`: a knot is not larger than the knot before it. Correct it: sort the knots and remove repeated knots.
  - `not_finite`: a number is NaN or infinite. Correct it: replace it with a finite number.
  - `length_mismatch`: an array has the wrong length. Correct it: give arrays with the lengths of the Inputs table.
  - `out_of_range`: the result is too large for the number type. Correct it: scale the data.
  - `bad_call`: a rule or end kind is not one of the listed words. Correct it: use one of the listed words.

- **Example:**

```js
console.log(Array.from(m.f64.bicubicSlopes([0, 1], [0, 2], [2, 8, 1, 7])));
```

```text
[
  -1, -1, -1, -1, 3,
   3,  3,  3,  0, 0,
   0,  0
]
```

- **Method:** It fits a not-a-knot cubic spline along each row and each column.

### `bicubic`

- **In plain words:** Tells you the height of a smooth surface at one point when you know the heights on a grid. Use it when a surface with creases is not good enough.

- **Call:** `m.f64.bicubic(x, y, z, slopes, px, py, extrapolate)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `number[]` or typed array | any unit | the knots in the first direction | at least 2, finite, increasing |
| `y` | `number[]` or typed array | any unit | the knots in the second direction | at least 2, finite, increasing |
| `z` | `number[]` or typed array | any unit | the values, row by row: `z[i * y.length + j]` is the value at `(x[i], y[j])` | `x.length * y.length` numbers, finite |
| `slopes` | `number[]` or typed array | - | the numbers from `bicubicSlopes` for the same grid | `3 * x.length * y.length` numbers, finite |
| `px` | `number` | unit of `x` | the point, first direction | finite |
| `py` | `number` | unit of `y` | the point, second direction | finite |
| `extrapolate` | `"error"` or `"endPiece"` | - | what to do for a point outside the knots (default `"error"`) | none |

- **Result:** Object `{ value, dx, dy }`: the value, the slope in the `x` direction and the slope in the `y` direction. On `m.f32` the same function rounds each argument to single precision (f32) and gives f32 values.
- **Errors:** `InterpError`, thrown when:
  - `too_few_points`: there are fewer knots than the function needs. Correct it: give more knots.
  - `not_increasing`: a knot is not larger than the knot before it. Correct it: sort the knots and remove repeated knots.
  - `not_finite`: a number is NaN or infinite. Correct it: replace it with a finite number.
  - `length_mismatch`: an array has the wrong length. Correct it: give arrays with the lengths of the Inputs table.
  - `outside_grid`: the point is outside the knots and the rule is `error`. Correct it: move the point inside the knots, or use `endPiece`.
  - `out_of_range`: the result is too large for the number type. Correct it: scale the data.
  - `bad_call`: a rule or end kind is not one of the listed words. Correct it: use one of the listed words.

- **Example:**

```js
const g = [[0, 1], [0, 2], [2, 8, 1, 7]];
const s = m.f64.bicubicSlopes(...g);
console.log(m.f64.bicubic(...g, s, 0.5, 1));
```

```text
{ value: 4.5, dx: -1, dy: 3 }
```

- **Method:** It evaluates a cubic patch (a small surface piece) built from the values and the slopes at the four corners of the cell.

## Errors

Each module failure throws `InterpError` (a subclass of `Error`). Its fields:

- `name`: always `"InterpError"`.
- `status`: the number of the code.
- `code`: the name of the code.
- `input`: the name of the argument that failed (empty when no argument applies).
- `reason`: a short text, set for `invalid_input`.
- `expected`, `found`: counts, for example the needed and the given number of knots.
- `index`: the place of the first bad element in an array.

The `STATUS` export holds the numeric codes.

| Status | Code | Meaning |
|---|---|---|
| 0 | `ok` | No error. |
| 1 | `too_few_points` | Too few knots. |
| 2 | `not_increasing` | The knots do not increase. |
| 3 | `not_finite` | A number is NaN or infinite. |
| 4 | `length_mismatch` | An array has the wrong length. |
| 5 | `buffer_too_short` | A work buffer is too short. The JavaScript wrapper sizes its buffers, so you do not see it. |
| 6 | `invalid_input` | An argument breaks a rule. Read `reason`. |
| 7 | `outside_grid` | The point is outside the knots and the rule is `"error"`. |
| 8 | `out_of_range` | The result is too large for the number type. |
| 9 | `null_pointer` | A pointer is null. The wrapper does not give this. |
| 10 | `panic` | The module caught a panic. |
| 11 | `unknown_error` | Another error of the library. |
| 100 | `bad_call` | An unknown function name, outside rule or end kind. |

A Rust panic in the module that is not caught is a `WebAssembly.RuntimeError` (a trap).

## Number types

- All arguments and results are JavaScript numbers. Array results are `Float64Array` copies.
- `m.f64` uses double precision (about 16 digits). Use it unless your data are `f32`.
- `m.f32` rounds each argument to single precision (about 7 digits) and gives f32 values.
- A count must be a whole number from 0 to 16777216.
- One module instance is for one thread.

The TypeScript types: `Interp`, `Functions`, `InterpError`, `STATUS`, `Extrapolate` (`"error" | "endPiece" | 0 | 1`), `End`, `CurvePoint` and `GridPoint`.

## Accuracy

The module gives the same bits as the Rust crate on every platform, because all math that is not exact in IEEE 754 goes through `libm`. A test replays the test data of the crate through the module and compares every bit. The Rust crate was compared with exact arithmetic. The largest error was 0.1254 (`f64`) and 0.1215 (`f32`) of the error that the tests allow. A value of 1 or less passes.

## Release notes

- **Unreleased:** a plain-language page for each function (this page and the Rust page).
- **JavaScript 0.1.1 (2026-12-10):** the package `@ricemath/interp` is on npm. It wraps a WebAssembly build of the library. Results have the same bits as the native Rust build.

The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-interp/blob/main/CHANGELOG.md).

## Help

Ask a question or report a fault on [the issues page](https://github.com/ricemath/ricemath-interp/issues).

## Technical notes

- The wrapper computes nothing. Every number comes from the packaged `.wasm` file.
- The module has an empty import object. With a source, `load()` does no fetch and no file access.
- The gate builds the module, checks the types, replays the test data under Node and runs the examples of this page.
- More detail: [the WebAssembly document](https://github.com/ricemath/ricemath-interp/blob/main/docs/wasm.md).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-interp/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-interp/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
