# @ricemath/interp, for JavaScript and TypeScript

**Languages:** [Rust](https://github.com/ricemath/ricemath-interp/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-interp/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-interp/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-interp/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-interp/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-interp/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-interp/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-interp/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-interp/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-interp/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-interp/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-interp/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-interp/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-interp/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-interp/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-interp/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-interp/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-interp/blob/main/vb/README.md)

Interpolation in JavaScript and TypeScript: find a value between the points that you know, with checked inputs.

Sometimes you know a value at only a few places. For example, you measure the temperature at 8:00, 12:00 and 16:00. You want to know the temperature at 10:30. This library works out that missing value. This is called interpolation. It also tells you how fast the value changes, and the total amount that builds up over a range. Engineers, scientists and programmers use it for sensor data, tables and curves. Example: you have the speed of a car at every 10 seconds. You ask the library for the speed at 25 seconds, and for the distance that the car drove in the first minute. The library checks your numbers and gives you an error, not a wrong answer, when they are bad.

In this package, linear and cubic splines, monotone PCHIP, Akima, makima, and bilinear and bicubic grids give values, derivatives and integrals in double precision (`f64`) and single precision (`f32`). Every number comes from the packaged `.wasm` file (a WebAssembly module). The JavaScript wrapper computes nothing itself. The package has TypeScript types.

Words to know: a **knot** is a place where you know the value. A **grid** is the list of all knots, and it must increase. A **slope** (derivative) is how fast the value changes. An **integral** is the area under the curve. **Extrapolation** is finding a value outside the knots.

## Install

```sh
npm install @ricemath/interp
```

- Use Node 22 or later, or a current browser with WebAssembly. The package works on every platform that runs Node 22 or a browser.
- The package is an ES module only. It has no dependencies.
- Release 0.1.1 is on npm.

Import it:

```js
import { load } from "@ricemath/interp";
```

In a browser, `load()` fetches `ricemath_interp_wasm.wasm` from the folder of `interp.js`.
A bundler can move the file. Then give the bytes or a compiled `WebAssembly.Module` to `load()`.
With a source, `load()` does no fetch and no file access.

```javascript
import { load } from "@ricemath/interp";

const bytes = await (await fetch("/assets/ricemath_interp_wasm.wasm")).arrayBuffer();
const m = await load(bytes);
```

## Quick start

A program that gets a result. With no argument, `load()` reads the `.wasm` file packaged with this module.

```js
import { load } from "@ricemath/interp";

const m = await load();
const x = [0, 1, 2, 4];
const y = [1, 3, 2, 5];
const p = m.f64.linearEval(x, y, 3);
console.log(p.value, p.d1); // 3.5 1.5
console.log(m.f64.linearIntegral(x, y, 0, 4)); // 11.5
```

A program that shows an error. The point 9 is outside the knots, so the call throws `InterpError`.

```js
import { load } from "@ricemath/interp";

const m = await load();
const x = [0, 1, 2, 4];
const y = [1, 3, 2, 5];
try {
  m.f64.linearEval(x, y, 9);
} catch (e) {
  console.log(e.name, e.code, e.status); // InterpError outside_grid 7
}
```

## Functions

`load()` returns an object with `version`, `exports`, `functionNames`, `f64` and `f32`.
Both `f64` and `f32` have the same functions. The `f32` object rounds each argument to single precision and gives single precision values.
Array arguments are number arrays or numeric typed arrays (`ArrayLike<number>`). Array results are `Float64Array` copies.
The `extrapolate` argument is `"error"` (default) or `"endPiece"`. With `"error"`, a point outside the knots throws. With `"endPiece"`, the end piece of the curve continues. Use it with care.
The `end` argument is `"notAKnot"` (default), `"natural"` (no bend at the ends), `{ kind: "clamped", left, right }` (you give the slopes at the ends) or `{ kind: "secondDerivative", left, right }` (you give the bends at the ends).

| Function | Use |
|---|---|
| [`checkGrid`](#checkgrid), [`checkValues`](#checkvalues), [`findInterval`](#findinterval) | Check inputs and find an interval. |
| [`linearEval`](#lineareval), [`linearIntegral`](#linearintegral) | Linear value, first derivative and integral. |
| [`cubicEval`](#cubiceval), [`cubicIntegral`](#cubicintegral) | Cubic Hermite value, derivatives and integral from given slopes. |
| [`cubicSplineSlopes`](#cubicsplineslopes), [`periodicSplineSlopes`](#periodicsplineslopes) | Slopes of a cubic spline. |
| [`pchipSlopes`](#pchipslopes), [`akimaSlopes`](#akimaslopes), [`makimaSlopes`](#makimaslopes) | Slopes of PCHIP, Akima and makima. |
| [`linearValuesSorted`](#linearvaluessorted), [`cubicValuesSorted`](#cubicvaluessorted) | Values at many sorted points. |
| [`bilinear`](#bilinear) | Bilinear value and partial derivatives on a grid. |
| [`bicubicSlopes`](#bicubicslopes), [`bicubic`](#bicubic) | Bicubic slopes and value on a grid. |
| [`linearNd`](#linearnd), [`linearNdGrad`](#linearndgrad), [`nearestNd`](#nearestnd) | Linear value, slopes and nearest value on a grid with 1 to 8 axes. |
| [`linear3`](#linear3), [`tricubicSlopes`](#tricubicslopes), [`tricubic`](#tricubic) | Linear and cubic value and slopes on a grid with 3 axes. |
| [`rbfFit`](#rbffit), [`rbfValue`](#rbfvalue), [`idwValue`](#idwvalue) | Interpolation between scattered points. |
| [`bsplineBasis`](#bsplinebasis), [`bsplineBasisDerivs`](#bsplinebasisderivs), [`bsplineValue`](#bsplinevalue), [`bsplineDerivative`](#bsplinederivative), [`bsplineIntegral`](#bsplineintegral), [`bsplineInsertKnot`](#bsplineinsertknot) | B-spline basis, value, derivative, integral and knot insertion. |
| [`bsplineInterpolateKnots`](#bsplineinterpolateknots), [`bsplineInterpolate`](#bsplineinterpolate), [`bsplineInterpolateEnd`](#bsplineinterpolateend), [`bsplineLeastSquares`](#bsplineleastsquares) | Fit a B-spline of degree 0 to 7 to points. |
| [`smoothingSplineLambda`](#smoothingsplinelambda), [`smoothingSplineSse`](#smoothingsplinesse), [`smoothingSplineGcv`](#smoothingsplinegcv) | Fit a smooth curve to noisy points. |
| [`aaaWorkLen`](#aaaworklen), [`aaaFit`](#aaafit), [`aaaEval`](#aaaeval) | Rational fit by the AAA method. |
| [`floaterHormannWeights`](#floaterhormannweights), [`barycentricRationalEval`](#barycentricrationaleval), [`barycentricRationalDerivative`](#barycentricrationalderivative), [`floaterHormann`](#floaterhormann) | Rational curve with no pole. |
| [`fdWeights`](#fdweights), [`fdWeightsAllOrders`](#fdweightsallorders), [`fdStencilUniform`](#fdstenciluniform), [`derivativeSampled`](#derivativesampled), [`derivativeSampledU`](#derivativesampledu), [`derivativeAt`](#derivativeat), [`derivativeAtU`](#derivativeatu), [`noiseGain`](#noisegain) | Finite-difference weights and derivatives of sampled data. |
| [`influenceWeightsLinear`](#influenceweightslinear), [`influenceWeightsCubic`](#influenceweightscubic), [`linearU`](#linearu), [`linearUCov`](#linearucov), [`linearUXq`](#linearuxq), [`covarianceBetweenLinear`](#covariancebetweenlinear), [`cubicU`](#cubicu), [`cubicUCov`](#cubicucov), [`cubicUXq`](#cubicuxq), [`covarianceBetweenCubic`](#covariancebetweencubic), [`pchipU`](#pchipu), [`pchipUXq`](#pchipuxq), [`akimaU`](#akimau), [`akimaUXq`](#akimauxq) | Values with an uncertainty, covariance and influence weights. |
| [`call`](#call) | Call a module function by its ABI name. |

In JavaScript, `linearEval` and `cubicEval` take the arrays in each call and give the value and the derivatives together. So there is no curve object and no separate value or derivative call.

`cubicEval` and `cubicIntegral` are the JavaScript forms of `PiecewiseCubic::eval` and `PiecewiseCubic::integral`. Their sections give the plain words of those functions.

Not in this language: Linear::new, Linear::value, Linear::derivative, PiecewiseCubic::new, PiecewiseCubic::eval, PiecewiseCubic::integral, PiecewiseCubic::value, PiecewiseCubic::derivative, PiecewiseCubic::second_derivative

The examples in this section share this set-up. The function `show` rounds numbers to 4 decimal places.

```js
import { load } from "@ricemath/interp";

const m = await load();
const x = [0, 1, 2, 4];
const y = [1, 3, 2, 5];
const d = m.f64.cubicSplineSlopes(x, y);
const show = (values) => Array.from(values, (v) => Number(v.toFixed(4)) + 0).join(" ");
```

### `checkGrid`

- **In plain words:** Tells you if a list of knots is good to use. Use it when the list comes from a file or a user.

- **Call:** `m.f64.checkGrid(x, minPoints)`. Returns `undefined`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `ArrayLike<number>` | any | The knots to check. | Finite and increasing. |
| `minPoints` | `number` | count | The least number of knots that you accept. | A whole number. |

- **Result:** Nothing. The call returns when the list is good.
- **Errors:** `too_few_points` (fewer than `minPoints` knots: give more knots), `not_finite` (a knot is `NaN` or infinite: remove it), `not_increasing` (a knot is not larger than the knot before it: sort the knots and remove repeats).
- **Example:**

```js
m.f64.checkGrid(x, 2);
console.log("grid ok"); // grid ok
```

- **Method:** It counts the knots, then looks at each knot once.

### `checkValues`

- **In plain words:** Tells you if a list of values is good to use with a list of knots. Use it before you give the values to a function.

- **Call:** `m.f64.checkValues(v)`. Returns `undefined`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `v` | `ArrayLike<number>` | any | The values to check. | Finite. |

- **Result:** Nothing. The call returns when the list is good.
- **Errors:** `not_finite` (a value is `NaN` or infinite: replace it).
- **Example:**

```js
m.f64.checkValues(y);
console.log("values ok"); // values ok
```

- **Method:** It looks at each value once.

### `findInterval`

- **In plain words:** Tells you which piece of the knot list holds your point. Use it when you write your own code to pick a piece.

- **Call:** `m.f64.findInterval(x, t)`. Returns a `number`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `ArrayLike<number>` | any | The knots. | At least 2, increasing. |
| `t` | `number` | same as `x` | The point. | None. |

- **Result:** `number` (a count): the number of the piece, counted from 0. A point on an inner knot belongs to the piece on its right. A point left of the first knot gives 0. A point at or right of the last knot gives the last piece.
- **Errors:** `too_few_points`, `not_increasing` or `not_finite` when the knots are bad: correct the knots. A point outside the knots never throws. It gives an end piece, so do not use the answer as proof that the point is inside.
- **Example:**

```js
console.log(m.f64.findInterval(x, 3)); // 2
```

- **Method:** It does a binary search (it halves the search range again and again).

### `linearEval`

- **In plain words:** Gives you the value and the steepness of the line at one point, in one call.

- **Call:** `m.f64.linearEval(x, y, t, extrapolate?)`. Returns `{ value, d1 }`. `m.f32.linearEval` takes the same arguments and gives single precision values.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `ArrayLike<number>` | any | The knots. | At least 2, finite, increasing. |
| `y` | `ArrayLike<number>` | any | The known values, one for each knot. | Finite; same length as `x`. |
| `t` | `number` | same as `x` | The point. | Finite. |
| `extrapolate` | `"error"` or `"endPiece"` | none | What to do outside the knots. | Default `"error"`. |

- **Result:** An object. `value` is the value, in the unit of `y`. `d1` is the slope, in the unit of `y` divided by the unit of `x`. At a knot you get the slope of the piece on its right.
- **Errors:** `too_few_points`, `not_increasing`, `not_finite` (correct the knots or values), `length_mismatch` (`y` has a different length from `x`: use equal lengths), `invalid_input` (`t` is not finite: give a number), `outside_grid` (`t` is outside the knots and the rule is `"error"`: give a point inside or use `"endPiece"`), `out_of_range` (the result is too large for the number type).
- **Example:**

```js
const lp = m.f64.linearEval(x, y, 3.3);
console.log(lp.value, lp.d1); // 3.9499999999999997 1.5
console.log(m.f32.linearEval(x, y, 3.3).value); // 3.9499998092651367
```

- **Method:** It finds the piece, then uses the line of that piece.

### `linearIntegral`

- **In plain words:** Tells you the area under the line between two points. Use it for a total, such as the distance when you know the speed.

- **Call:** `m.f64.linearIntegral(x, y, a, b, extrapolate?)`. Returns a `number`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `ArrayLike<number>` | any | The knots. | At least 2, finite, increasing. |
| `y` | `ArrayLike<number>` | any | The known values. | Finite; same length as `x`. |
| `a` | `number` | same as `x` | The start point. | Finite. |
| `b` | `number` | same as `x` | The end point. | Finite. It may be smaller than `a`; then the sign changes. |
| `extrapolate` | `"error"` or `"endPiece"` | none | What to do outside the knots. | Default `"error"`. |

- **Result:** `number`: the area, in the unit of `y` times the unit of `x`.
- **Errors:** The errors of `linearEval`. `invalid_input` means that `a` or `b` is not finite. `outside_grid` means that a point is outside the knots and the rule is `"error"`.
- **Example:**

```js
console.log(m.f64.linearIntegral(x, y, 0, 4)); // 11.5
```

- **Method:** It adds the exact area of each piece (a trapezoid) between the two points.

### `cubicEval`

- **In plain words:** Gives you the value, the slope and the bend of the curve at one point, in one call.

- **Call:** `m.f64.cubicEval(x, y, d, t, extrapolate?)`. Returns `{ value, d1, d2 }`. `m.f32.cubicEval` gives single precision values.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `ArrayLike<number>` | any | The knots. | At least 2, finite, increasing. |
| `y` | `ArrayLike<number>` | any | The known values. | Finite; same length as `x`. |
| `d` | `ArrayLike<number>` | unit of `y` per unit of `x` | The slope at each knot. | Finite; same length as `x`. |
| `t` | `number` | same as `x` | The point. | Finite. |
| `extrapolate` | `"error"` or `"endPiece"` | none | What to do outside the knots. | Default `"error"`. |

- **Result:** An object. `value` is in the unit of `y`. `d1` is the slope. `d2` is the second derivative (how fast the slope changes, the bend), in the unit of `y` divided by the unit of `x` twice.
- **Errors:** The errors of `linearEval`. `length_mismatch` also covers `d`.
- **Example:**

```js
const cp = m.f64.cubicEval(x, y, d, 3);
console.log(show([cp.value, cp.d1, cp.d2])); // 1.5 0.9167 4
```

- **Method:** It finds the piece and evaluates its cubic and the derivatives of the cubic.

### `cubicIntegral`

- **In plain words:** Tells you the area under the curve between two points.

- **Call:** `m.f64.cubicIntegral(x, y, d, a, b, extrapolate?)`. Returns a `number`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `ArrayLike<number>` | any | The knots. | At least 2, finite, increasing. |
| `y` | `ArrayLike<number>` | any | The known values. | Finite; same length as `x`. |
| `d` | `ArrayLike<number>` | unit of `y` per unit of `x` | The slope at each knot. | Finite; same length as `x`. |
| `a` | `number` | same as `x` | The start point. | Finite. |
| `b` | `number` | same as `x` | The end point. | Finite. It may be smaller than `a`; then the sign changes. |
| `extrapolate` | `"error"` or `"endPiece"` | none | What to do outside the knots. | Default `"error"`. |

- **Result:** `number`: the area, in the unit of `y` times the unit of `x`.
- **Errors:** The errors of `linearIntegral`. `length_mismatch` also covers `d`.
- **Example:**

```js
console.log(show([m.f64.cubicIntegral(x, y, d, 0, 4)])); // 9.3333
```

- **Method:** It adds the exact integral of the cubic of each piece between the two points.

### `cubicSplineSlopes`

- **In plain words:** Makes the slopes of the smoothest curve through your points (a cubic spline: the curve bends without a jump in its slope or its bend). Use it for smooth data without noise.

- **Call:** `m.f64.cubicSplineSlopes(x, y, end?)`. Returns a `Float64Array`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `ArrayLike<number>` | any | The knots. | At least 2, finite, increasing. |
| `y` | `ArrayLike<number>` | any | The known values. | Finite; same length as `x`. |
| `end` | `End` | none | How the curve ends. | Default `"notAKnot"`. For `clamped` and `secondDerivative`, `left` and `right` are finite numbers. |

- **Result:** `Float64Array` with one slope for each knot, in the unit of `y` divided by the unit of `x`.
- **Errors:** `too_few_points`, `not_increasing`, `not_finite`, `length_mismatch` (correct the data), `invalid_input` (an end value is not finite), `bad_call` (the `end` kind is unknown: use one of the four kinds), `out_of_range` (a slope is too large for the number type).
- **Example:**

```js
console.log(show(d)); // 4.6667 -0.0833 -1.3333 6.6667
console.log(show(m.f64.cubicSplineSlopes(x, y, "natural"))); // 2.8913 0.2174 -0.7609 2.6304
```

- **Method:** It solves a tridiagonal system of equations for the slopes (the Thomas method).

### `periodicSplineSlopes`

- **In plain words:** Makes the slopes for data that repeat, such as the hour of the day or an angle. The curve joins smoothly where the data wrap around.

- **Call:** `m.f64.periodicSplineSlopes(x, y)`. Returns a `Float64Array`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `ArrayLike<number>` | any | The knots. The period is the last knot minus the first. | At least 3, finite, increasing. |
| `y` | `ArrayLike<number>` | any | The known values. | Same length as `x`. The first and the last value must be equal. |

- **Result:** `Float64Array` with one slope for each knot, in the unit of `y` divided by the unit of `x`.
- **Errors:** `too_few_points` (fewer than 3 knots), `invalid_input` (the first and last value differ: make them equal), plus `not_increasing`, `not_finite`, `length_mismatch` and `out_of_range` as for `cubicSplineSlopes`.
- **Example:**

```js
console.log(show(m.f64.periodicSplineSlopes([0, 1, 2, 3], [1, 3, 2, 1]))); // 1 1 -2 1
```

- **Method:** It solves a cyclic tridiagonal system of equations for the slopes.

### `pchipSlopes`

- **In plain words:** Makes slopes that never let the curve overshoot your data. Use it when the data only go up or only go down, such as a running total.

- **Call:** `m.f64.pchipSlopes(x, y)`. Returns a `Float64Array`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `ArrayLike<number>` | any | The knots. | At least 2, finite, increasing. |
| `y` | `ArrayLike<number>` | any | The known values. | Finite; same length as `x`. |

- **Result:** `Float64Array` with one slope for each knot, in the unit of `y` divided by the unit of `x`.
- **Errors:** `too_few_points`, `not_increasing`, `not_finite`, `length_mismatch` (correct the data), `out_of_range` (a slope is too large for the number type).
- **Example:**

```js
console.log(show(m.f64.pchipSlopes(x, y))); // 3.5 0 0 3.1667
console.log(show(m.f32.pchipSlopes(x, y))); // 3.5 0 0 3.1667
```

- **Method:** It uses a weighted mean of the neighbour secants (the lines between points), and it sets a slope to 0 where the data change direction.

### `akimaSlopes`

- **In plain words:** Makes slopes that follow local changes of the data and are not pulled by a far point. Use it for data with a bump.

- **Call:** `m.f64.akimaSlopes(x, y)`. Returns a `Float64Array`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `ArrayLike<number>` | any | The knots. | At least 2, finite, increasing. |
| `y` | `ArrayLike<number>` | any | The known values. | Finite; same length as `x`. |

- **Result:** `Float64Array` with one slope for each knot, in the unit of `y` divided by the unit of `x`.
- **Errors:** The errors of `pchipSlopes`.
- **Example:**

```js
console.log(show(m.f64.akimaSlopes(x, y))); // 3.5 0.3636 0.3636 2.75
```

- **Method:** It uses the Akima (1970) weighted mean of the nearby secants.

### `makimaSlopes`

- **In plain words:** Makes slopes like Akima, with less overshoot on flat parts. Use it for data with flat parts and bumps.

- **Call:** `m.f64.makimaSlopes(x, y)`. Returns a `Float64Array`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `ArrayLike<number>` | any | The knots. | At least 2, finite, increasing. |
| `y` | `ArrayLike<number>` | any | The known values. | Finite; same length as `x`. |

- **Result:** `Float64Array` with one slope for each knot, in the unit of `y` divided by the unit of `x`.
- **Errors:** The errors of `pchipSlopes`.
- **Example:**

```js
console.log(show(m.f64.makimaSlopes(x, y))); // 2.8077 -0.1081 0 2.1548
```

- **Method:** It uses the modified Akima weights.

### `linearValuesSorted`

- **In plain words:** Gives you the values of a `Linear` curve at many points that are already in order.

- **Call:** `m.f64.linearValuesSorted(x, y, t, extrapolate?)`. Returns a `Float64Array`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `ArrayLike<number>` | any | The knots. | At least 2, finite, increasing. |
| `y` | `ArrayLike<number>` | any | The known values. | Finite; same length as `x`. |
| `t` | `ArrayLike<number>` | same as `x` | The points. | Finite and in order from small to large. |
| `extrapolate` | `"error"` or `"endPiece"` | none | What to do outside the knots. | Default `"error"`. |

- **Result:** `Float64Array` with one value for each point of `t`, in the unit of `y`.
- **Errors:** The errors of `linearEval`. `invalid_input` also means that the points are not in order: sort them. A call that fails gives no values.
- **Example:**

```js
console.log(show(m.f64.linearValuesSorted(x, y, [0.5, 1.5, 3]))); // 2 2.5 3.5
```

- **Method:** It walks forward along the knots once, so it needs time in proportion to the knots plus the points.

### `cubicValuesSorted`

- **In plain words:** Gives you the values of a `PiecewiseCubic` curve at many points that are already in order.

- **Call:** `m.f64.cubicValuesSorted(x, y, d, t, extrapolate?)`. Returns a `Float64Array`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `ArrayLike<number>` | any | The knots. | At least 2, finite, increasing. |
| `y` | `ArrayLike<number>` | any | The known values. | Finite; same length as `x`. |
| `d` | `ArrayLike<number>` | unit of `y` per unit of `x` | The slope at each knot. | Finite; same length as `x`. |
| `t` | `ArrayLike<number>` | same as `x` | The points. | Finite and in order from small to large. |
| `extrapolate` | `"error"` or `"endPiece"` | none | What to do outside the knots. | Default `"error"`. |

- **Result:** `Float64Array` with one value for each point of `t`, in the unit of `y`.
- **Errors:** The errors of `linearValuesSorted`. `length_mismatch` also covers `d`.
- **Example:**

```js
console.log(show(m.f64.cubicValuesSorted(x, y, d, [0.5, 1.5, 3]))); // 2.5938 2.6563 1.5
```

- **Method:** It walks forward along the knots once, so it needs time in proportion to the knots plus the points.

### `bilinear`

- **In plain words:** Tells you the height of a surface at one point when you know the heights on a grid. It is simple and fast, and the surface has creases.

- **Call:** `m.f64.bilinear(x, y, z, px, py, extrapolate?)`. Returns `{ value, dx, dy }`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `ArrayLike<number>` | any | The knots in the first direction. | At least 2, finite, increasing. |
| `y` | `ArrayLike<number>` | any | The knots in the second direction. | At least 2, finite, increasing. |
| `z` | `ArrayLike<number>` | any | The values. `z[i * y.length + j]` is the value at `(x[i], y[j])`. | `x.length * y.length` numbers, all finite. |
| `px` | `number` | same as `x` | The point, first direction. | Finite. |
| `py` | `number` | same as `y` | The point, second direction. | Finite. |
| `extrapolate` | `"error"` or `"endPiece"` | none | What to do outside the knots. | Default `"error"`. |

- **Result:** An object. `value` is in the unit of `z`. `dx` is the slope in the `x` direction. `dy` is the slope in the `y` direction.
- **Errors:** `too_few_points`, `not_increasing`, `not_finite`, `length_mismatch` (correct the grid or `z`), `invalid_input` (a point is not finite), `outside_grid` (the point is outside the grid and the rule is `"error"`), `out_of_range` (the result is too large).
- **Example:**

```js
const g = m.f64.bilinear([0, 1], [0, 2], [2, 8, 1, 7], 0.5, 1);
console.log(show([g.value, g.dx, g.dy])); // 4.5 -1 3
```

- **Method:** It does linear interpolation in one direction, then in the other.

### `bicubicSlopes`

- **In plain words:** Makes the slopes that `bicubic` needs. Call it once for each grid.

- **Call:** `m.f64.bicubicSlopes(x, y, z)`. Returns a `Float64Array`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `ArrayLike<number>` | any | The knots in the first direction. | At least 2, finite, increasing. |
| `y` | `ArrayLike<number>` | any | The knots in the second direction. | At least 2, finite, increasing. |
| `z` | `ArrayLike<number>` | any | The values, row by row. | `x.length * y.length` numbers, all finite. |

- **Result:** `Float64Array` with `3 * x.length * y.length` numbers: first the slope in `x`, then in `y`, then the cross slope. Give it to `bicubic` as it is.
- **Errors:** The errors of `bilinear` for the grid and `z`. `out_of_range` means that a slope is too large for the number type.
- **Example:**

```js
const slopes = m.f64.bicubicSlopes([0, 1], [0, 2], [2, 8, 1, 7]);
console.log(show(slopes)); // -1 -1 -1 -1 3 3 3 3 0 0 0 0
```

- **Method:** It fits a not-a-knot cubic spline along each row and each column.

### `bicubic`

- **In plain words:** Tells you the height of a smooth surface at one point when you know the heights on a grid. Use it when a surface with creases is not good enough.

- **Call:** `m.f64.bicubic(x, y, z, slopes, px, py, extrapolate?)`. Returns `{ value, dx, dy }`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `ArrayLike<number>` | any | The knots in the first direction. | At least 2, finite, increasing. |
| `y` | `ArrayLike<number>` | any | The knots in the second direction. | At least 2, finite, increasing. |
| `z` | `ArrayLike<number>` | any | The values, row by row. | `x.length * y.length` numbers, all finite. |
| `slopes` | `ArrayLike<number>` | per unit | The numbers from `bicubicSlopes` for the same grid. | `3 * x.length * y.length` numbers, finite. |
| `px` | `number` | same as `x` | The point, first direction. | Finite. |
| `py` | `number` | same as `y` | The point, second direction. | Finite. |
| `extrapolate` | `"error"` or `"endPiece"` | none | What to do outside the knots. | Default `"error"`. |

- **Result:** An object. `value` is in the unit of `z`. `dx` is the slope in the `x` direction. `dy` is the slope in the `y` direction.
- **Errors:** The errors of `bilinear`. `length_mismatch` also covers `slopes`.
- **Example:**

```js
const b = m.f64.bicubic([0, 1], [0, 2], [2, 8, 1, 7], slopes, 0.5, 1);
console.log(show([b.value, b.dx, b.dy])); // 4.5 -1 3
```

- **Method:** It evaluates a cubic patch (a small surface piece) built from the values and the slopes at the four corners of the cell.

### `linearNd`

- **In plain words:** Tells you the value of a table with 1 to 8 axes at one point, with straight-line steps.

- **Call:** `m.f64.linearNd(axes, z, p, outside?)`. Returns a `number`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `axes` | `ArrayLike<ArrayLike<number>>` | any | One list of knots for each axis. | 1 to 8 axes, 2 or more finite increasing knots each. |
| `z` | `ArrayLike<number>` | any | The values. The last axis changes fastest. | One number for each grid corner, all finite. |
| `p` | `ArrayLike<number>` | same as the axes | The point, one number for each axis. | Finite. |
| `outside` | `"error"`, `"edge"` or `"extend"` | none | What to do outside the knots: throw, use the edge value, or continue the end cell. | Default `"error"`. |

- **Result:** The value, in the unit of `z`.
- **Errors:** `too_few_points`, `not_increasing`, `not_finite`, `length_mismatch` (correct the axes, `z` or `p`), `invalid_input` (no axes, more than 8 axes, or a point that is not finite), `outside_grid` (the point is outside and the rule is `"error"`), `bad_call` (unknown `outside`).
- **Example:**

```js
const cube = [[0, 1], [0, 1], [0, 1]];
const cubeZ = [0, 3, 2, 5, 1, 4, 3, 6];
console.log(m.f64.linearNd(cube, cubeZ, [0.5, 0.5, 0.5])); // 3
```

- **Method:** It does linear interpolation along one axis at a time.

### `linearNdGrad`

- **In plain words:** The same as `linear_nd`, and it also gives the slope along each axis.

- **Call:** `m.f64.linearNdGrad(axes, z, p, outside?)`. Returns `{ value, grad }`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `axes` | `ArrayLike<ArrayLike<number>>` | any | One list of knots for each axis. | 1 to 8 axes, 2 or more finite increasing knots each. |
| `z` | `ArrayLike<number>` | any | The values. The last axis changes fastest. | One number for each grid corner, all finite. |
| `p` | `ArrayLike<number>` | same as the axes | The point, one number for each axis. | Finite. |
| `outside` | `"error"`, `"edge"` or `"extend"` | none | What to do outside the knots: throw, use the edge value, or continue the end cell. | Default `"error"`. |

- **Result:** An object. `value` is in the unit of `z`. `grad` is a `Float64Array` with one slope for each axis. A point moved to the edge has slope 0 on that axis.
- **Errors:** `too_few_points`, `not_increasing`, `not_finite`, `length_mismatch` (correct the axes, `z` or `p`), `invalid_input` (no axes, more than 8 axes, or a point that is not finite), `outside_grid` (the point is outside and the rule is `"error"`), `bad_call` (unknown `outside`).
- **Example:**

```js
const lg = m.f64.linearNdGrad(cube, cubeZ, [0.5, 0.5, 0.5]);
console.log(show([lg.value, ...lg.grad])); // 3 1 2 3
```

- **Method:** It does the same blend as `linearNd` and keeps the slope of each step.

### `nearestNd`

- **In plain words:** Gives the value of the grid point that is nearest to your point.

- **Call:** `m.f64.nearestNd(axes, z, p, outside?)`. Returns a `number`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `axes` | `ArrayLike<ArrayLike<number>>` | any | One list of knots for each axis. | 1 to 8 axes, 2 or more finite increasing knots each. |
| `z` | `ArrayLike<number>` | any | The values. The last axis changes fastest. | One number for each grid corner, all finite. |
| `p` | `ArrayLike<number>` | same as the axes | The point, one number for each axis. | Finite. |
| `outside` | `"error"`, `"edge"` or `"extend"` | none | What to do outside the knots: throw, use the edge value, or continue the end cell. | Default `"error"`. |

- **Result:** The value of the nearest knot. At a tie, the lower knot is used.
- **Errors:** `too_few_points`, `not_increasing`, `not_finite`, `length_mismatch` (correct the axes, `z` or `p`), `invalid_input` (no axes, more than 8 axes, or a point that is not finite), `outside_grid` (the point is outside and the rule is `"error"`), `bad_call` (unknown `outside`).
- **Example:**

```js
console.log(m.f64.nearestNd(cube, cubeZ, [0.25, 0.75, 0.5])); // 2
```

- **Method:** It picks the nearest knot on each axis and reads that value.

### `linear3`

- **In plain words:** Tells you the value of a 3-D table at one point, with the three slopes.

- **Call:** `m.f64.linear3(x, y, w, z, p, outside?)`. Returns `{ value, dx, dy, dw }`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `ArrayLike<number>` | any | The knots of the first axis. | At least 2, finite, increasing. |
| `y` | `ArrayLike<number>` | any | The knots of the second axis. | At least 2, finite, increasing. |
| `w` | `ArrayLike<number>` | any | The knots of the third axis. | At least 2, finite, increasing. |
| `z` | `ArrayLike<number>` | any | The values. `z[(i * y.length + j) * w.length + k]` is at `(x[i], y[j], w[k])`. | `x.length * y.length * w.length` numbers, all finite. |
| `p` | `ArrayLike<number>` | same as the axes | The point `[x, y, w]`. | 3 finite numbers. |
| `outside` | `"error"`, `"edge"` or `"extend"` | none | What to do outside the knots: throw, use the edge value, or continue the end cell. | Default `"error"`. |

- **Result:** An object. `value` is in the unit of `z`. `dx`, `dy` and `dw` are the slopes along each axis.
- **Errors:** `too_few_points`, `not_increasing`, `not_finite`, `length_mismatch` (correct the axes, `z` or `p`), `invalid_input` (no axes, more than 8 axes, or a point that is not finite), `outside_grid` (the point is outside and the rule is `"error"`), `bad_call` (unknown `outside`).
- **Example:**

```js
const l3 = m.f64.linear3([0, 1], [0, 1], [0, 1], cubeZ, [0.5, 0.5, 0.5]);
console.log(show([l3.value, l3.dx, l3.dy, l3.dw])); // 3 1 2 3
```

- **Method:** It is `linearNdGrad` for exactly 3 axes.

### `tricubicSlopes`

- **In plain words:** Makes the slopes that `tricubic` needs. Call it once for each grid.

- **Call:** `m.f64.tricubicSlopes(x, y, w, z)`. Returns a `Float64Array`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `ArrayLike<number>` | any | The knots of the first axis. | At least 2, finite, increasing. |
| `y` | `ArrayLike<number>` | any | The knots of the second axis. | At least 2, finite, increasing. |
| `w` | `ArrayLike<number>` | any | The knots of the third axis. | At least 2, finite, increasing. |
| `z` | `ArrayLike<number>` | any | The values. `z[(i * y.length + j) * w.length + k]` is at `(x[i], y[j], w[k])`. | `x.length * y.length * w.length` numbers, all finite. |

- **Result:** `Float64Array` with `7 * x.length * y.length * w.length` numbers in 7 blocks: the slopes in `x`, `y`, `xy`, `w`, `xw`, `yw` and `xyw`. Give it to `tricubic` as it is.
- **Errors:** The errors of `linear3` for the axes and `z`. `out_of_range` means that a slope is too large for the number type.
- **Example:**

```js
const tcSlopes = m.f64.tricubicSlopes([0, 1], [0, 1], [0, 1], cubeZ);
console.log(tcSlopes.length); // 56
```

- **Method:** It fits a not-a-knot cubic spline along each axis in turn.

### `tricubic`

- **In plain words:** Tells you the value of a smooth 3-D function at one point, with the three slopes.

- **Call:** `m.f64.tricubic(x, y, w, z, slopes, p, outside?)`. Returns `{ value, dx, dy, dw }`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `ArrayLike<number>` | any | The knots of the first axis. | At least 2, finite, increasing. |
| `y` | `ArrayLike<number>` | any | The knots of the second axis. | At least 2, finite, increasing. |
| `w` | `ArrayLike<number>` | any | The knots of the third axis. | At least 2, finite, increasing. |
| `z` | `ArrayLike<number>` | any | The values. `z[(i * y.length + j) * w.length + k]` is at `(x[i], y[j], w[k])`. | `x.length * y.length * w.length` numbers, all finite. |
| `slopes` | `ArrayLike<number>` | per unit | The numbers from `tricubicSlopes` for the same grid. | `7 * x.length * y.length * w.length` numbers, finite. |
| `p` | `ArrayLike<number>` | same as the axes | The point `[x, y, w]`. | 3 finite numbers. |
| `outside` | `"error"`, `"edge"` or `"extend"` | none | What to do outside the knots: throw, use the edge value, or continue the end cell. | Default `"error"`. |

- **Result:** An object, as for `linear3`.
- **Errors:** The errors of `linear3`. `length_mismatch` also covers `slopes`.
- **Example:**

```js
const tc = m.f64.tricubic([0, 1], [0, 1], [0, 1], cubeZ, tcSlopes, [0.5, 0.5, 0.5]);
console.log(show([tc.value, tc.dx, tc.dy, tc.dw])); // 3 1 2 3
```

- **Method:** It uses cubic Hermite pieces along `x`, then `y`, then `w`.

### `rbfFit`

- **In plain words:** Fits a smooth surface to scattered points and stores its numbers in `coef`.

- **Call:** `m.f64.rbfFit(kernel, dim, pts, y, shape?, smoothing?)`. Returns `{ condition, coef }`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `kernel` | `"thinPlate"`, `"cubic"`, `"gaussian"` or `"multiquadric"` | none | The shape of the influence of one point. | One of the four. |
| `dim` | `number` | none | The number of coordinates of a point. | 1, 2 or 3. |
| `pts` | `ArrayLike<number>` | any | The points, one after the other: `pts[i * dim + k]`. | `n * dim` finite numbers, no two points equal. |
| `y` | `ArrayLike<number>` | any | One value for each point. | Finite. |
| `shape` | `number` | 1 / point unit | The width of the kernel, for `"gaussian"` and `"multiquadric"`. | Above 0. Default 1. |
| `smoothing` | `number` | none | How much to relax the fit. 0 passes through every point. | 0 or more. Default 0. |

- **Result:** An object. `condition` is an estimate of how hard the fit is; a large number means a poor fit. `coef` is a `Float64Array` that you give to `rbfValue`. At most 4096 points.
- **Errors:** `too_few_points`, `not_finite`, `length_mismatch` (correct `pts`, `y` or `p`), `invalid_input` (bad `dim`, `shape`, `smoothing`, `power` or `p`), `unknown_error` (two points are equal, or the fit is too ill-conditioned to trust), `bad_call` (unknown `kernel`).
- **Example:**

```js
const fit = m.f64.rbfFit("cubic", 1, [0, 1, 2], [0, 1, 4], 1, 0);
console.log(show([fit.condition, ...fit.coef])); // 32 0.25 -0.5 0.25 -1.5 2
```

- **Method:** It solves a dense linear system for the weights of the kernel.

### `rbfValue`

- **In plain words:** Tells you the value of a fitted surface at one point.

- **Call:** `m.f64.rbfValue(kernel, dim, pts, coef, p, shape?)`. Returns a `number`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `kernel` | `"thinPlate"`, `"cubic"`, `"gaussian"` or `"multiquadric"` | none | The shape of the influence of one point. | One of the four. |
| `dim` | `number` | none | The number of coordinates of a point. | 1, 2 or 3. |
| `pts` | `ArrayLike<number>` | any | The points, one after the other: `pts[i * dim + k]`. | `n * dim` finite numbers, no two points equal. |
| `coef` | `ArrayLike<number>` | none | The `coef` of `rbfFit` for the same points. | Finite. |
| `p` | `ArrayLike<number>` | same as the points | The point. | `dim` finite numbers. |
| `shape` | `number` | 1 / point unit | The shape given to `rbfFit`. | Default 1. |

- **Result:** The value, in the unit of `y`.
- **Errors:** `too_few_points`, `not_finite`, `length_mismatch` (correct `pts`, `y` or `p`), `invalid_input` (bad `dim`, `shape`, `smoothing`, `power` or `p`), `unknown_error` (two points are equal, or the fit is too ill-conditioned to trust), `bad_call` (unknown `kernel`).
- **Example:**

```js
console.log(show([m.f64.rbfValue("cubic", 1, [0, 1, 2], fit.coef, [1.5])])); // 2.3125
```

- **Method:** It adds the weighted kernel of the distance to each point, plus a small tail.

### `idwValue`

- **In plain words:** Tells you a value between scattered points by averaging them, near points counting more.

- **Call:** `m.f64.idwValue(dim, pts, y, p, power?)`. Returns a `number`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `dim` | `number` | none | The number of coordinates of a point. | 1, 2 or 3. |
| `pts` | `ArrayLike<number>` | any | The points, one after the other: `pts[i * dim + k]`. | `n * dim` finite numbers, no two points equal. |
| `y` | `ArrayLike<number>` | any | One value for each point. | Finite. |
| `p` | `ArrayLike<number>` | same as the points | The point. | `dim` finite numbers. |
| `power` | `number` | none | How fast the weight falls with distance. | A whole number, 1 or more. Default 2. |

- **Result:** The value, in the unit of `y`. At a point of the data, it gives that value.
- **Errors:** `too_few_points`, `not_finite`, `length_mismatch` (correct `pts`, `y` or `p`), `invalid_input` (bad `dim`, `shape`, `smoothing`, `power` or `p`), `unknown_error` (two points are equal, or the fit is too ill-conditioned to trust), `bad_call` (unknown `kernel`).
- **Example:**

```js
console.log(m.f64.idwValue(1, [0, 1], [10, 20], [0.5], 2)); // 15
```

- **Method:** It averages the values with weights of 1 over the distance to the power.

B-splines and smoothing splines (the functions of the Rust modules `bspline` and `smoothing`, except the work-length functions, which JavaScript does not need). These examples share this set-up. Knots `kn` and coefficients `co` give a cubic curve (degree 3) on the interval 0 to 1.

```js
const kn = [0, 0, 0, 0, 1, 1, 1, 1];
const co = [1, 2, 3, 4];
const px = [0, 1, 2, 3, 4];
const py = [0, 1, 4, 9, 16];
const sx = [0, 1, 2, 3, 4, 5];
const sy = [0, 1.2, 1.9, 3.2, 3.9, 5.1];
```

### `bsplineBasis`

- **In plain words:** Gives the `k + 1` basis functions that are not zero at a point.

- **Call:** `m.f64.bsplineBasis(t, k, x)`. Returns `{ span, values }`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t` | `ArrayLike<number>` | any | The knots. | Finite, not decreasing, at least `k + 2`. |
| `k` | `number` | none | The degree. | A whole number from 0 to 7. |
| `x` | `number` | same as `t` | The point. | Finite, inside the knots. |

- **Result:** An object. `span` is the index of the knot interval that holds `x`. `values` has the `k + 1` basis values of that interval.
- **Errors:** `outside_grid` (the point is outside the knots), `invalid_input` (the degree is not 0 to 7, or the point is `NaN`), `length_mismatch` or `too_few_points` (too few knots).
- **Example:**

```js
const basis = m.f64.bsplineBasis(kn, 3, 0.5);
console.log(show([basis.span, ...basis.values])); // 3 0.125 0.375 0.375 0.125
```

- **Method:** It uses the Cox-de Boor recurrence, which builds the values of degree `k` from those of degree `k - 1`.

### `bsplineBasisDerivs`

- **In plain words:** Gives the derivatives of the basis functions that are not zero at a point.

- **Call:** `m.f64.bsplineBasisDerivs(t, k, x, order)`. Returns `{ span, values }`.
- **Inputs:** The inputs of `bsplineBasis`, and:

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `order` | `number` | none | The highest derivative order. | A whole number, 0 to `k`. |

- **Result:** An object. `span` is as for `bsplineBasis`. `values` has `(order + 1) * (k + 1)` numbers: one row of `k + 1` numbers for each derivative order, from 0 up.
- **Errors:** The errors of `bsplineBasis`. `invalid_input` also covers an order above `k`.
- **Example:**

```js
const bd = m.f64.bsplineBasisDerivs(kn, 3, 0.5, 1);
console.log(show([bd.span, ...bd.values])); // 3 0.125 0.375 0.375 0.125 -0.75 -0.75 0.75 0.75
```

- **Method:** It differentiates the recurrence of the basis, so each row costs about as much as the basis itself.

### `bsplineValue`

- **In plain words:** Gives the value of a B-spline curve at a point.

- **Call:** `m.f64.bsplineValue(t, c, k, x)`. Returns a `number`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t` | `ArrayLike<number>` | any | The knots. | Finite, not decreasing. |
| `c` | `ArrayLike<number>` | any | The coefficients. | `t.length - k - 1` numbers, finite. |
| `k` | `number` | none | The degree. | A whole number from 0 to 7. |
| `x` | `number` | same as `t` | The point. | Finite, inside the knots. |

- **Result:** The value, in the unit of `c`.
- **Errors:** `outside_grid` (the point is outside the knots), `invalid_input` (bad degree or `NaN`), `length_mismatch` (wrong number of coefficients).
- **Example:**

```js
console.log(show([m.f64.bsplineValue(kn, co, 3, 0.5)])); // 2.5
```

- **Method:** It finds the knot interval and adds the `k + 1` basis values times their coefficients.

### `bsplineDerivative`

- **In plain words:** Gives the value or a derivative of any order of a B-spline curve, and can go outside the knots.

- **Call:** `m.f64.bsplineDerivative(t, c, k, x, order?, extrapolate?)`. Returns a `number`.
- **Inputs:** The inputs of `bsplineValue`, and:

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `order` | `number` | none | The derivative order. | A whole number, 0 to `k`. Default 1. |
| `extrapolate` | `"error"` or `"endPiece"` | none | What to do outside the knots. | Default `"error"`. |

- **Result:** The derivative, in the unit of `c` per unit of `t`, to the power `order`.
- **Errors:** The errors of `bsplineValue`.
- **Example:**

```js
console.log(show([m.f64.bsplineDerivative(kn, co, 3, 0.5), m.f64.bsplineDerivative(kn, co, 3, 0.5, 2)])); // 3 0
```

- **Method:** It takes differences of the coefficients, which gives a spline of lower degree, then evaluates that spline.

### `bsplineIntegral`

- **In plain words:** Gives the area under a B-spline curve between two points.

- **Call:** `m.f64.bsplineIntegral(t, c, k, a, b)`. Returns a `number`.
- **Inputs:** The inputs `t`, `c` and `k` of `bsplineValue`, and:

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `number` | same as `t` | The lower bound. | Finite, inside the knots. |
| `b` | `number` | same as `t` | The upper bound. | Finite, inside the knots. |

- **Result:** The integral, in the unit of `c` times the unit of `t`. It is negative when `b` is below `a`.
- **Errors:** `outside_grid` (a bound is outside the knots), `invalid_input`, `length_mismatch`.
- **Example:**

```js
console.log(show([m.f64.bsplineIntegral(kn, co, 3, 0, 1)])); // 2.5
```

- **Method:** The integral of each basis function is a sum of basis functions of degree `k + 1`, so it adds those up between the bounds.

### `bsplineInsertKnot`

- **In plain words:** Adds one knot to a curve without changing the curve.

- **Call:** `m.f64.bsplineInsertKnot(t, c, k, x)`. Returns `{ t, c }`.
- **Inputs:** The inputs of `bsplineValue`. `x` is the new knot.
- **Result:** An object. `t` has the knots with `x` added. `c` has the coefficients of the same curve for those knots.
- **Errors:** `outside_grid` (the new knot is outside the knots), `invalid_input`, `length_mismatch`.
- **Example:**

```js
const ins = m.f64.bsplineInsertKnot(kn, co, 3, 0.5);
console.log(show(ins.t)); // 0 0 0 0 0.5 1 1 1 1
console.log(show(ins.c)); // 1 1.5 2.5 3.5 4
```

- **Method:** It blends each affected pair of old coefficients with a weight from the knots (Boehm's rule).

### `bsplineInterpolateKnots`

- **In plain words:** Fits a curve through your points when you choose the knots.

- **Call:** `m.f64.bsplineInterpolateKnots(t, x, y, k)`. Returns a `Float64Array`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t` | `ArrayLike<number>` | any | The knots. | Finite, not decreasing. |
| `x` | `ArrayLike<number>` | same as `t` | The data points. | Increasing; as many as coefficients (`t.length - k - 1`). |
| `y` | `ArrayLike<number>` | any | The data values. | Same count as `x`. |
| `k` | `number` | none | The degree. | A whole number from 0 to 7. |

- **Result:** The coefficients, in the unit of `y`. `t.length - k - 1` numbers.
- **Errors:** `invalid_input` (the knots and points do not fit each other, so the fit is not unique), `not_increasing`, `length_mismatch`, `not_finite`.
- **Example:**

```js
console.log(show(m.f64.bsplineInterpolateKnots([0, 0, 0, 0, 3, 3, 3, 3], [0, 1, 2, 3], [0, 1, 8, 27], 3))); // 0 0 0 27
```

- **Method:** It solves a banded linear system (a system with non-zero numbers only near the diagonal) with row pivoting.

### `bsplineInterpolate`

- **In plain words:** Fits a smooth curve of any degree 0 to 7 through your points and gives the knots and the coefficients of the curve.

- **Call:** `m.f64.bsplineInterpolate(x, y, k)`. Returns `{ t, c }`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `ArrayLike<number>` | any | The data points. | Finite, increasing, at least `k + 1`. |
| `y` | `ArrayLike<number>` | any | The data values. | Same count as `x`. |
| `k` | `number` | none | The degree. | A whole number from 0 to 7. |

- **Result:** An object. `t` has `x.length + k + 1` knots. `c` has `x.length` coefficients. Use them with `bsplineValue`.
- **Errors:** `not_increasing`, `not_finite`, `too_few_points`, `length_mismatch`, `invalid_input` (bad degree).
- **Example:**

```js
const sp = m.f64.bsplineInterpolate(px, py, 3);
console.log(show([sp.t.length, sp.c.length, m.f64.bsplineValue(sp.t, sp.c, 3, 2.5)])); // 9 5 6.25
```

- **Method:** It builds the knots from the data points and solves a banded system. For degree 3 the curve is the same as the cubic spline of `cubicSplineSlopes`.

### `bsplineInterpolateEnd`

- **In plain words:** Like [bspline_interpolate](#bspline_interpolate), with the end rule of your choice: not-a-knot, natural or clamped.

- **Call:** `m.f64.bsplineInterpolateEnd(x, y, k, end?)`. Returns `{ t, c }`.
- **Inputs:** `x`, `y` and `k` as for `bsplineInterpolate`, and:

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `end` | `"notAKnot"`, `"natural"` or `{ kind: "clamped", left, right }` | none | The end rule. | Default `"notAKnot"`. `"natural"` and `"clamped"` need an odd degree. For `"clamped"`, `left` and `right` hold the derivatives of order 1 to `(k - 1) / 2` at the first and last point. |

- **Result:** An object `{ t, c }`. With `"notAKnot"` the sizes are as for `bsplineInterpolate`. With `"natural"` or `"clamped"`, `c` has `x.length + k - 1` numbers and `t` has `x.length + 2 * k` numbers.
- **Errors:** The errors of `bsplineInterpolate`. `invalid_input` also covers an even degree with `"natural"` or `"clamped"`. `bad_call` means that `end` is not one of the three forms.
- **Example:**

```js
const nat = m.f64.bsplineInterpolateEnd(px, py, 3, "natural");
console.log(show([nat.t.length, nat.c.length, m.f64.bsplineValue(nat.t, nat.c, 3, 2.5)])); // 11 7 6.2321
const clamped = m.f64.bsplineInterpolateEnd(px, py, 3, { kind: "clamped", left: [0], right: [8] });
console.log(show([m.f64.bsplineValue(clamped.t, clamped.c, 3, 2.5)])); // 6.25
```

- **Method:** It adds one row to the banded system for each end condition.

### `bsplineLeastSquares`

- **In plain words:** Fits a curve with the knots that you give to many noisy points, with no need to pass through them.

- **Call:** `m.f64.bsplineLeastSquares(t, x, y, k)`. Returns a `Float64Array`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t` | `ArrayLike<number>` | any | The knots. | Finite, not decreasing. |
| `x` | `ArrayLike<number>` | same as `t` | The data points. | Finite, not decreasing, inside the knots, at least one for each coefficient. |
| `y` | `ArrayLike<number>` | any | The data values. | Same count as `x`. |
| `k` | `number` | none | The degree. | A whole number from 0 to 7. |

- **Result:** The coefficients, in the unit of `y`. `t.length - k - 1` numbers.
- **Errors:** `invalid_input` (too few points, or the points leave a part of the knots without data), `not_finite`, `length_mismatch`.
- **Example:**

```js
console.log(show(m.f64.bsplineLeastSquares(kn, [0, 0.25, 0.5, 0.75, 1], [1, 1.75, 2.5, 3.25, 4], 3))); // 1 2 3 4
```

- **Method:** It solves the normal equations (the usual least squares system) as a banded system.

### `smoothingSplineLambda`

- **In plain words:** Fits a smooth curve to noisy points for a smoothing number `lambda` that you give.

- **Call:** `m.f64.smoothingSplineLambda(x, y, lambda, w?)`. Returns `{ fit, slopes, lambda, edf, sse }`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `ArrayLike<number>` | any | The points. | Finite, increasing, at least 3. |
| `y` | `ArrayLike<number>` | any | The noisy values. | Same count as `x`. |
| `lambda` | `number` | none | The smoothing number. | Finite, 0 or more. |
| `w` | `ArrayLike<number>` | none | The weight of each point. | Optional. One number above 0 for each point. |

- **Result:** An object. `fit` has the fitted values at the points and `slopes` the slopes there. The curve between the points is the cubic from `cubicEval` with `x`, `fit` and `slopes`. `lambda` is the number used. `edf` is the effective number of free parameters (between 2 and the number of points). `sse` is the weighted sum of the squared differences between `y` and `fit`.
- **Errors:** `invalid_input` (`lambda` below 0 or `NaN`, or a weight not above 0), `too_few_points`, `not_increasing`, `not_finite`, `length_mismatch`.
- **Example:**

```js
const r1 = m.f64.smoothingSplineLambda(sx, sy, 1);
console.log(show(r1.fit)); // 0.0504 1.0653 2.0522 3.0478 4.0347 5.0496
console.log(show([r1.lambda, r1.edf, r1.sse])); // 1 3.0285 0.0877
```

- **Method:** The best curve is a natural cubic spline. It solves one banded system, in time in proportion to the number of points.

### `smoothingSplineSse`

- **In plain words:** Fits a smooth curve whose squared error from the points is a size that you give.

- **Call:** `m.f64.smoothingSplineSse(x, y, target, w?)`. Returns `{ fit, slopes, lambda, edf, sse }`.
- **Inputs:** `x`, `y` and `w` as for `smoothingSplineLambda`, and:

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `target` | `number` | unit of `y` squared | The sum of squared errors that you want. | Above 0 and below the error of the best straight line. |

- **Result:** As for `smoothingSplineLambda`. `lambda` is the number that was found, and `sse` is `target`.
- **Errors:** The errors of `smoothingSplineLambda`. `invalid_input` also covers a `target` that no curve can reach.
- **Example:**

```js
const r2 = m.f64.smoothingSplineSse(sx, sy, 0.05);
console.log(show(r2.fit)); // 0.0292 1.1093 2.0262 3.0738 3.9907 5.0708
console.log(show([r2.lambda, r2.edf, r2.sse])); // 0.0863 4.4562 0.05
```

- **Method:** It halves the interval of `log(lambda)` 100 times, because the error grows with `lambda`.

### `smoothingSplineGcv`

- **In plain words:** Fits a smooth curve and picks the smoothing number `lambda` for you from the data.

- **Call:** `m.f64.smoothingSplineGcv(x, y, w?)`. Returns `{ fit, slopes, lambda, edf, sse }`.
- **Inputs:** `x`, `y` and `w` as for `smoothingSplineLambda`.
- **Result:** As for `smoothingSplineLambda`. `lambda` is the number that was chosen.
- **Errors:** The errors of `smoothingSplineLambda` (except for `lambda`).
- **Example:**

```js
const gx = [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10];
const gy = [0.3, 1.1, 0.5, -0.2, 1.0, 0.1, -1.2, -0.4, -0.1, -1.3, -0.6];
const r3 = m.f64.smoothingSplineGcv(gx, gy);
console.log(show(r3.fit.slice(0, 3))); // 0.7682 0.6 0.4318
console.log(show([r3.edf])); // 2
```

- **Method:** It scores the smoothing numbers by cross-validation (how well the curve predicts a point that it did not see), scans 2 values per power of 10, then refines the best interval 30 times.

### `call`

- **In plain words:** Runs one function of the module by its ABI name (the name of the module function), such as `linear_eval`. Use it only when no other function fits.
- **Call:** `m.f64.call(name, args, code?)`. Returns a `Float64Array`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `name` | `string` | none | The ABI name. `m.functionNames` lists the names. | One of the 26 names. |
| `args` | `ArrayLike<number>` | by function | The arguments in the order of the ABI. | At most 16777216 numbers. |
| `code` | `number` | none | The outside rule or the end kind, for the functions that read it. | Default 0. |

- **Result:** `Float64Array` with the results of the function.
- **Errors:** `bad_call` (unknown name, bad code or bad count: correct the call), and the errors of the function that you call.
- **Example:**

```js
console.log(show(m.f64.call("linear_eval", [3, 4, 0, 1, 2, 4, 1, 3, 2, 5]))); // 3.5 1.5
```

- **Method:** It copies the arguments into the memory of the module, runs the function and copies the result out.

### `influenceWeightsLinear`

- **In plain words:** Tells you how much each table point counts in a linearly interpolated value.

- **Call:** `m.f64.influenceWeightsLinear(x: ArrayLike<number>, xq: number): Float64Array`

- **Inputs:**

- The arguments are in the call above.

- **Result:** Returns `Float64Array`.

- **Errors:** The call fails, with the error of the Errors section of this page, when the grid is wrong, a slice has the wrong length or is too short, a number is not finite, an uncertainty is negative, or `xq` is outside the grid.

### `influenceWeightsCubic`

- **In plain words:** Tells you how much each table point counts in a cubic spline value.

- **Call:** `m.f64.influenceWeightsCubic(x: ArrayLike<number>, xq: number, end?: End): Float64Array`

- **Inputs:**

- The arguments are in the call above.

- **Result:** Returns `Float64Array`.

- **Errors:** The call fails, with the error of the Errors section of this page, when the grid is wrong, a slice has the wrong length or is too short, a number is not finite, an uncertainty is negative, or `xq` is outside the grid.

### `linearU`

- **In plain words:** Gives the linearly interpolated value and its uncertainty from the uncertainty of each table point.

- **Call:** `m.f64.linearU(x: ArrayLike<number>, y: ArrayLike<number>, u: ArrayLike<number>, xq: number): Uncertain`

- **Inputs:**

- The arguments are in the call above.

- **Result:** Returns `Uncertain`. A pair `(value, u)` in the unit of `y`.

- **Errors:** The call fails, with the error of the Errors section of this page, when the grid is wrong, a slice has the wrong length or is too short, a number is not finite, an uncertainty is negative, or `xq` is outside the grid.

### `linearUCov`

- **In plain words:** The same as `linear_u`, for table points whose errors are correlated.

- **Call:** `m.f64.linearUCov(x: ArrayLike<number>, y: ArrayLike<number>, cov: ArrayLike<number>, xq: number): Uncertain`

- **Inputs:**

- The arguments are in the call above.

- **Result:** Returns `Uncertain`. A pair `(value, u)` in the unit of `y`.

- **Errors:** The call fails, with the error of the Errors section of this page, when the grid is wrong, a slice has the wrong length or is too short, a number is not finite, an uncertainty is negative, or `xq` is outside the grid.

### `linearUXq`

- **In plain words:** The same as `linear_u`, when the query point has an uncertainty too.

- **Call:** `m.f64.linearUXq(x: ArrayLike<number>, y: ArrayLike<number>, u: ArrayLike<number>, xq: number, uXq: number): Uncertain`

- **Inputs:**

- The arguments are in the call above.

- **Result:** Returns `Uncertain`. A pair `(value, u)` in the unit of `y`.

- **Errors:** The call fails, with the error of the Errors section of this page, when the grid is wrong, a slice has the wrong length or is too short, a number is not finite, an uncertainty is negative, or `xq` is outside the grid.

### `covarianceBetweenLinear`

- **In plain words:** Gives the covariance of two linearly interpolated values from one table.

- **Call:** `m.f64.covarianceBetweenLinear(x: ArrayLike<number>, u: ArrayLike<number>, xq1: number, xq2: number): number`

- **Inputs:**

- The arguments are in the call above.

- **Result:** Returns `number`. One number: the covariance (unit of `y` squared).

- **Errors:** The call fails, with the error of the Errors section of this page, when the grid is wrong, a slice has the wrong length or is too short, a number is not finite, an uncertainty is negative, or `xq` is outside the grid.

### `cubicU`

- **In plain words:** Gives the cubic spline value and its uncertainty from the uncertainty of each table point.

- **Call:** `m.f64.cubicU(x: ArrayLike<number>, y: ArrayLike<number>, u: ArrayLike<number>, xq: number, end?: End): Uncertain`

- **Inputs:**

- The arguments are in the call above.

- **Result:** Returns `Uncertain`. A pair `(value, u)` in the unit of `y`.

- **Errors:** The call fails, with the error of the Errors section of this page, when the grid is wrong, a slice has the wrong length or is too short, a number is not finite, an uncertainty is negative, or `xq` is outside the grid.

### `cubicUCov`

- **In plain words:** The same as `cubic_u`, for correlated table points.

- **Call:** `m.f64.cubicUCov(x: ArrayLike<number>, y: ArrayLike<number>, cov: ArrayLike<number>, xq: number, end?: End): Uncertain`

- **Inputs:**

- The arguments are in the call above.

- **Result:** Returns `Uncertain`. A pair `(value, u)` in the unit of `y`.

- **Errors:** The call fails, with the error of the Errors section of this page, when the grid is wrong, a slice has the wrong length or is too short, a number is not finite, an uncertainty is negative, or `xq` is outside the grid.

### `cubicUXq`

- **In plain words:** The same as `cubic_u`, when the query point has an uncertainty too.

- **Call:** `m.f64.cubicUXq(x: ArrayLike<number>, y: ArrayLike<number>, u: ArrayLike<number>, xq: number, uXq: number, end?: End): Uncertain`

- **Inputs:**

- The arguments are in the call above.

- **Result:** Returns `Uncertain`. A pair `(value, u)` in the unit of `y`.

- **Errors:** The call fails, with the error of the Errors section of this page, when the grid is wrong, a slice has the wrong length or is too short, a number is not finite, an uncertainty is negative, or `xq` is outside the grid.

### `covarianceBetweenCubic`

- **In plain words:** Gives the covariance of two cubic spline values from one table.

- **Call:** `m.f64.covarianceBetweenCubic(x: ArrayLike<number>, u: ArrayLike<number>, xq1: number, xq2: number, end?: End): number`

- **Inputs:**

- The arguments are in the call above.

- **Result:** Returns `number`. One number: the covariance (unit of `y` squared).

- **Errors:** The call fails, with the error of the Errors section of this page, when the grid is wrong, a slice has the wrong length or is too short, a number is not finite, an uncertainty is negative, or `xq` is outside the grid.

### `pchipU`

- **In plain words:** Gives the PCHIP value, its uncertainty and a flag that tells when the result is not reliable.

- **Call:** `m.f64.pchipU(x: ArrayLike<number>, y: ArrayLike<number>, u: ArrayLike<number>, xq: number): Uncertain`

- **Inputs:**

- The arguments are in the call above.

- **Result:** Returns `Uncertain`. A triple `(value, u, rule_switch)`.

- **Errors:** The call fails, with the error of the Errors section of this page, when the grid is wrong, a slice has the wrong length or is too short, a number is not finite, an uncertainty is negative, or `xq` is outside the grid.

### `pchipUXq`

- **In plain words:** The same as `pchip_u`, when the query point has an uncertainty too.

- **Call:** `m.f64.pchipUXq(x: ArrayLike<number>, y: ArrayLike<number>, u: ArrayLike<number>, xq: number, uXq: number): Uncertain`

- **Inputs:**

- The arguments are in the call above.

- **Result:** Returns `Uncertain`. A triple `(value, u, rule_switch)`.

- **Errors:** The call fails, with the error of the Errors section of this page, when the grid is wrong, a slice has the wrong length or is too short, a number is not finite, an uncertainty is negative, or `xq` is outside the grid.

### `akimaU`

- **In plain words:** Gives the Akima value, its uncertainty and a flag that tells when the result is not reliable.

- **Call:** `m.f64.akimaU(x: ArrayLike<number>, y: ArrayLike<number>, u: ArrayLike<number>, xq: number): Uncertain`

- **Inputs:**

- The arguments are in the call above.

- **Result:** Returns `Uncertain`. A triple `(value, u, rule_switch)`.

- **Errors:** The call fails, with the error of the Errors section of this page, when the grid is wrong, a slice has the wrong length or is too short, a number is not finite, an uncertainty is negative, or `xq` is outside the grid.

### `akimaUXq`

- **In plain words:** The same as `akima_u`, when the query point has an uncertainty too.

- **Call:** `m.f64.akimaUXq(x: ArrayLike<number>, y: ArrayLike<number>, u: ArrayLike<number>, xq: number, uXq: number): Uncertain`

- **Inputs:**

- The arguments are in the call above.

- **Result:** Returns `Uncertain`. A triple `(value, u, rule_switch)`.

- **Errors:** The call fails, with the error of the Errors section of this page, when the grid is wrong, a slice has the wrong length or is too short, a number is not finite, an uncertainty is negative, or `xq` is outside the grid.

### `aaaWorkLen`

- **In plain words:** Tells you how long the `work` slice must be for the fit.

- **Call:** `m.f64.aaaWorkLen(n: number, maxDegree: number): number`

- **Inputs:**

- `n`: the number of samples.
- `max_degree`: the largest number of support points, 1 to 60.

- **Result:** Returns `number`. A count of numbers. It stops at the largest `usize` for a huge `n`.

- **Errors:** The call fails, with the error of the Errors section of this page, when it never fails.

### `aaaFit`

- **In plain words:** Fits a rational function to your samples and stores its numbers in `out`.

- **Call:** `m.f64.aaaFit(z: ArrayLike<number>, f: ArrayLike<number>, tolerance: number, maxDegree: number): Float64Array`

- **Inputs:**

- `z`: the sample points, all different, at least 2 (same unit as your x values).
- `f`: the values at the points, same length as `z`.
- `tolerance`: 0 or more. The fit stops when the largest error is at or below `tolerance` times the largest `|f|`. Do not go below the noise of the data.
- `max_degree`: 1 to 60. The largest number of support points.
- `out`: the output, at least `3 * max_degree` numbers.

- **Result:** Returns `Float64Array`.

- **Errors:** The call fails, with the error of the Errors section of this page, when `f` has the wrong length, there are fewer than 2 samples, a number is not finite, two sample points are equal, `tolerance` is below 0, `max_degree` is 0 or above 60, `out` or `work` is too short, or a fitted value is not finite.

### `aaaEval`

- **In plain words:** Tells you the value of the fitted rational function at one point.

- **Call:** `m.f64.aaaEval(fit: ArrayLike<number>, x: number): number`

- **Inputs:**

- The arguments are in the call above.

- **Result:** Returns `number`. The value. At a support point it is the stored value.

- **Errors:** The call fails, with the error of the Errors section of this page, when `out` is empty or its length is not a multiple of 3, `x` is not finite, or `x` is at a pole so that the value is not finite.

### `floaterHormannWeights`

- **In plain words:** Computes the weights that make a smooth rational curve pass through your points without any pole on the real line.

- **Call:** `m.f64.floaterHormannWeights(x: ArrayLike<number>, d: number): Float64Array`

- **Inputs:**

- `x`: strictly increasing points (any unit), at least 2.
- `d`: the degree, from 0 to `x.len() - 1`. 3 is a good first choice; a large `d` with equal steps is dangerous.
- `w`: a slice of at least `x.len()` entries, which receives the weights.

- **Result:** Returns `Float64Array`.

- **Errors:** The call fails, with the error of the Errors section of this page, when `x` is not finite or not increasing, `d` is above `x.len() - 1`, or `w` is too short.

### `barycentricRationalEval`

- **In plain words:** Gives the value of the rational interpolant at one point.

- **Call:** `m.f64.barycentricRationalEval(x: ArrayLike<number>, y: ArrayLike<number>, w: ArrayLike<number>, t: number, extrapolate?: Extrapolate): number`

- **Inputs:**

- `x`, `y`: the points and the values (same length).
- `w`: the weights from `floater_hormann_weights`.
- `t`: the point, finite.
- `extrapolate`: `Extrapolate::Error` or `Extrapolate::EndPiece`.

- **Result:** Returns `number`. The value in the unit of `y`. At a point `t = x_k` the result is `y_k` exactly.

- **Errors:** The call fails, with the error of the Errors section of this page, when `x` is not valid, `y` or `w` has the wrong length, `t` is not finite, `t` is outside `[x_0, x_n]` with `Extrapolate::Error` (`OutsideGrid`), or the weights sum to zero at `t`.

### `barycentricRationalDerivative`

- **In plain words:** Gives the slope of the rational interpolant at one point.

- **Call:** `m.f64.barycentricRationalDerivative(x: ArrayLike<number>, y: ArrayLike<number>, w: ArrayLike<number>, t: number, extrapolate?: Extrapolate): number`

- **Inputs:**

- The same arguments as `barycentric_rational_eval`.

- **Result:** Returns `number`. The slope in the unit of `y` divided by the unit of `x`.

- **Errors:** The call fails, with the error of the Errors section of this page, when the same cases as `barycentric_rational_eval`, and when `t` is a knot whose weight is zero (`InvalidInput`).

### `floaterHormann`

- **In plain words:** Gives the value of the rational interpolant at one point, computing the weights for you.

- **Call:** `m.f64.floaterHormann(x: ArrayLike<number>, y: ArrayLike<number>, d: number, t: number, extrapolate?: Extrapolate): number`

- **Inputs:**

- `x`, `y`: the points and the values.
- `d`: the degree, from 0 to `x.len() - 1`; 3 is a good first choice.
- `w`: a work slice of at least `x.len()` entries.
- `t`: the point.
- `extrapolate`: `Extrapolate::Error` or `Extrapolate::EndPiece`.

- **Result:** Returns `number`. The value in the unit of `y`.

- **Errors:** The call fails, with the error of the Errors section of this page, when any of the cases of `floater_hormann_weights` and `barycentric_rational_eval`.

### `fdWeights`

- **In plain words:** Gives the weights that turn values at your points into a slope (or a higher derivative) at a place that you choose.

- **Call:** `m.f64.fdWeights(x0: number, nodes: ArrayLike<number>, order: number): Float64Array`

- **Inputs:**

- `x0`: the place, finite, in the unit of `nodes`.
- `nodes`: 1 to 32 different points, in any order.
- `derivative_order`: 0 for the value, 1 for the slope; the unit is 1 over the unit of `nodes` to the power `derivative_order`.

- **Result:** Returns `Float64Array`.

- **Errors:** The call fails, with the error of the Errors section of this page, when there are no points or more than 32, two points are equal, a value is not finite, `derivative_order` is too large, a slice has the wrong length, or a weight is too large for the number type.

### `fdWeightsAllOrders`

- **In plain words:** Gives the weights for every order from 0 up to the order that you choose, in one table.

- **Call:** `m.f64.fdWeightsAllOrders(x0: number, nodes: ArrayLike<number>, maxOrder: number): Float64Array`

- **Inputs:**

- The arguments are in the call above.

- **Result:** Returns `Float64Array`.

- **Errors:** The call fails, with the error of the Errors section of this page, when the points are wrong as for [fd_weights](#fd_weights), `max_order` is too large, or `out` has the wrong length.

### `fdStencilUniform`

- **In plain words:** Gives the standard weights for equally spaced points, centred, or looking forward or backward.

- **Call:** `m.f64.fdStencilUniform(order: number, accuracy: number, kind?: "central" | "forward" | "backward"): Float64Array`

- **Inputs:**

- The arguments are in the call above.

- **Result:** Returns `Float64Array`.

- **Errors:** The call fails, with the error of the Errors section of this page, when an order is 0, the stencil needs more than 32 points, or `out` is too short.

### `derivativeSampled`

- **In plain words:** Gives the slope of your data at every sample, for example the speed from measured positions.

- **Call:** `m.f64.derivativeSampled(x: ArrayLike<number>, y: ArrayLike<number>, order: number, points: number): Float64Array`

- **Inputs:**

- the unit is the unit of `y` over the unit of `x` to the power `derivative_order`.

- **Result:** Returns `Float64Array`.

- **Errors:** The call fails, with the error of the Errors section of this page, when `x` does not increase, a value is not finite, `points` is more than the number of samples or more than 32, `derivative_order` is not less than `points`, or a slice has the wrong length.

### `derivativeSampledU`

- **In plain words:** Gives the slope at every sample, and how uncertain each slope is.

- **Call:** `m.f64.derivativeSampledU(x: ArrayLike<number>, y: ArrayLike<number>, u: ArrayLike<number>, order: number, points: number): { value: Float64Array; uncertainty: Float64Array }`

- **Inputs:**

- The arguments are in the call above.

- **Result:** Returns `{ value: Float64Array; uncertainty: Float64Array }`.

- **Errors:** The call fails, with the error of the Errors section of this page, when the inputs of [derivative_sampled](#derivative_sampled) are wrong, an uncertainty is negative or not finite, or a slice has the wrong length.

### `derivativeAt`

- **In plain words:** Gives the slope of your data at a place between samples.

- **Call:** `m.f64.derivativeAt(x: ArrayLike<number>, y: ArrayLike<number>, xq: number, order: number, points: number): number`

- **Inputs:**

- `x`, `y`, `derivative_order`, `points`: as for [derivative_sampled](#derivative_sampled).
- `xq`: the place, finite, from the first to the last of `x`.

- **Result:** Returns `number`. The derivative at `xq`.

- **Errors:** The call fails, with the error of the Errors section of this page, when the inputs of [derivative_sampled](#derivative_sampled) are wrong, `xq` is not finite, or `xq` is outside the data.

### `derivativeAtU`

- **In plain words:** Gives the slope at a place between samples, and how uncertain it is.

- **Call:** `m.f64.derivativeAtU(x: ArrayLike<number>, y: ArrayLike<number>, u: ArrayLike<number>, xq: number, order: number, points: number): Uncertain`

- **Inputs:**

- `x`, `y`, `u_y`, `xq`, `derivative_order`, `points`: as for [derivative_at](#derivative_at) and [derivative_sampled_u](#derivative_sampled_u).

- **Result:** Returns `Uncertain`. The derivative and its uncertainty, as a pair.

- **Errors:** The call fails, with the error of the Errors section of this page, when the inputs of [derivative_at](#derivative_at) are wrong, or an uncertainty is negative or not finite.

### `noiseGain`

- **In plain words:** Tells how much random noise in the values grows in the slope.

- **Call:** `m.f64.noiseGain(weights: ArrayLike<number>): number`

- **Inputs:**

- `weights`: any number of weights; an empty list gives 0.

- **Result:** Returns `number`. The factor, in the unit of the weights.

- **Errors:** The call fails, with the error of the Errors section of this page, when it never fails.

Not in this language: `bspline_work_len`, `smoothing_spline_work_len`, `tricubic_slopes_len`, `rbf_tail_len`, `rbf_coef_len`, `rbf_work_len`.

## Errors

Each module failure throws `InterpError`. It has `status`, `code`, `input`, `reason`, `expected`, `found` and `index`.
`status` is the number, `code` is the name, `input` is the name of the argument, `reason` is a short text, `expected` and `found` are counts, and `index` is the position of the first bad element. The `STATUS` export holds the numeric codes.

| Status | Code | Cause |
|---|---|---|
| 0 | `ok` | No error. |
| 1 | `too_few_points` | Too few knots. |
| 2 | `not_increasing` | The knots do not increase. |
| 3 | `not_finite` | A number is `NaN` or infinite. |
| 4 | `length_mismatch` | An array has the wrong length. |
| 5 | `buffer_too_short` | Not given by this package. |
| 6 | `invalid_input` | A point, count or end value is bad, or the points are not in order. |
| 7 | `outside_grid` | A point is outside the knots and the rule is `"error"`. |
| 8 | `out_of_range` | A result is too large for the number type. |
| 9 | `null_pointer` | Not given by this package. |
| 10 | `panic` | Not given by this package: a Rust panic is a `WebAssembly.RuntimeError`. |
| 11 | `unknown_error` | Another error of the core. |
| 100 | `bad_call` | An unknown function name, outside rule or end kind, or a bad count. |

A Rust panic in the module is a `WebAssembly.RuntimeError` (a trap).

## Number types

Plain calls use JavaScript `number` values (double precision, about 16 digits).
The existing `m.f32.name` spelling selects single precision, about 7 digits:
real inputs round as with `Math.fround`, and results are single precision values
widened to JavaScript numbers. Counts and codes stay whole numbers.
Array results are owned `Float64Array` copies. One instance is for one thread.
A count must be a whole number from 0 to 16777216.

Grid checks and interval lookup also have `Ratio` and `I64` endings in `m.f64`.
`Ratio` accepts a `bigint` or `{ num, den }` with bigint parts for each real
input, mixed in the same array. `I64` accepts bigint integers. Every bigint
part must fit a signed 64-bit integer. A zero denominator is an error;
negative denominators work. Ratios round once to double precision. An integral
value that double precision cannot hold exactly is an error, including
`9007199254740993n` (2^53 + 1). These functions return nothing for checks and a
number for an interval index. The list has no exact rational result here.

```js
import { load } from "@ricemath/interp";
const m = await load();
console.log(m.f64.findInterval([0, 1, 2], 0.5)); // 0
console.log(m.f32.findInterval([0, 1, 2], Math.fround(0.5))); // 0
console.log(m.f64.findIntervalRatio([0n, { num: 1n, den: 1n }, 2n], { num: 1n, den: 2n })); // 0
console.log(m.f64.findIntervalI64([0n, 1n, 2n], 1n)); // 1
```

Other ratio and integer forms need array or structure conversions for which
the current C interface has no caller-owned buffer. Such conversions would
need allocation by the library or a new argument. Some Rust functions also
have no plain C or JavaScript binding. The following omissions apply only
where the shared list declares a form; a `-` in that list adds no form.

<!-- number-form omissions -->
Forms omitted (not in the C library): `aaa_eval`, `barycentric_rational_derivative`, `barycentric_rational_eval`, `bspline_derivative`, `bspline_integral`, `bspline_value`, `covariance_between_linear`, `derivative_at`, `idw_value`, `linear3`, `linear_nd`, `linear_u`, `linear_u_cov`, `linear_u_xq`, `nearest_nd`, `noise_gain`, `rbf_value`.
<!-- end number-form omissions -->

## Accuracy

The module gives the same bits as the native Rust build on every platform, because all math that is not exact in IEEE 754 goes through `libm`. The tests replay the reference results for `f64` and `f32` through the module and compare every bit. The largest error against the reference values is in the [validation report](https://github.com/ricemath/ricemath-interp/blob/main/docs/validation-report.json).

## Release notes

Newest first. The [full list](https://github.com/ricemath/ricemath-interp/blob/main/CHANGELOG.md) is in `CHANGELOG.md`.

- Next release: plain-language pages for the library and for every function. New: grids in 3 and more dimensions (`linearNd`, `linearNdGrad`, `nearestNd`, `linear3`, `tricubicSlopes`, `tricubic`) and scattered points (`rbfFit`, `rbfValue`, `idwValue`).
- 0.1.1 (2026-12-10): the package `@ricemath/interp` is on npm. It wraps a WebAssembly build of the library. Results have the same bits as the native Rust build.

## Help

Ask a question or report a fault on the [issues page](https://github.com/ricemath/ricemath-interp/issues).

## Technical notes

The functions, the argument rules and the module ABI are in
[the full document](https://github.com/ricemath/ricemath-interp/blob/main/docs/wasm.md).
The wrapper `interp.js` copies the arguments into the memory of the module, calls an exported function, and reads the result or the error record. The exact-input adapters check integer bounds and round ratios before the call.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-interp/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-interp/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

