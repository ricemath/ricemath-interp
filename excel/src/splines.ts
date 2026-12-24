import type { Extrapolate } from "../../wasm/js/interp.js";
import { InterpError, STATUS } from "../../wasm/js/interp.js";
import { call, engine } from "./engine.ts";

type Range = number[][];
function column(values: ArrayLike<number>): Range {
  return Array.from(values, (v): number[] => [v]);
}
function both(a: ArrayLike<number>, b: ArrayLike<number>): Range {
  return column([...Array.from(a), ...Array.from(b)]);
}
function rule(value: number): Extrapolate {
  if (value !== 0 && value !== 1) {
    throw new InterpError(STATUS.BAD_CALL, "bad_call", { input: "enum" });
  }
  return value;
}
/** Give the B-spline basis values at a point.
 * @customfunction BSPLINE_BASIS
 * @param t Finite knots in x units, rising, read row by row; n+k+1 of them.
 * @param k Dimensionless integer degree, 0 to 7.
 * @param x Point in x units, inside the knots.
 * @returns Column: the number of the first knot interval, then k+1 basis values (dimensionless). */
export function bspline_basis(t: Range, k: number, x: number): Range {
  return call(() => {
    const r = engine().f64.bsplineBasis(t.flat(), k, x);
    return column([r.index, ...Array.from(r.values)]);
  });
}
/** Give the B-spline basis values and their derivatives at a point.
 * @customfunction BSPLINE_BASIS_DERIVS
 * @param t Finite knots in x units, rising, read row by row; n+k+1 of them.
 * @param k Dimensionless integer degree, 0 to 7.
 * @param x Point in x units, inside the knots.
 * @param order Dimensionless integer, 0 to k: the highest derivative.
 * @returns Column: the interval number, then (order+1)*(k+1) values, the values of each order in turn. */
export function bspline_basis_derivs(t: Range, k: number, x: number, order: number): Range {
  return call(() => {
    const r = engine().f64.bsplineBasisDerivs(t.flat(), k, x, order);
    return column([r.index, ...Array.from(r.values)]);
  });
}
/** Evaluate a B-spline.
 * @customfunction BSPLINE_VALUE
 * @param t Finite knots in x units, rising, read row by row; n+k+1 of them.
 * @param c Finite coefficients in y units, n of them.
 * @param k Dimensionless integer degree, 0 to 7.
 * @param x Point in x units, inside the knots.
 * @returns Value in y units. */
export function bspline_value(t: Range, c: Range, k: number, x: number): number {
  return call(() => engine().f64.bsplineValue(t.flat(), c.flat(), k, x));
}
/** Evaluate a derivative of a B-spline.
 * @customfunction BSPLINE_DERIVATIVE
 * @param t Finite knots in x units, rising, read row by row; n+k+1 of them.
 * @param c Finite coefficients in y units, n of them.
 * @param k Dimensionless integer degree, 0 to 7.
 * @param x Point in x units.
 * @param order Dimensionless integer, 0 to k.
 * @param extrapolate Dimensionless integer: 0 error, 1 endPiece.
 * @returns Derivative in y units per x unit to the power order. */
export function bspline_derivative(
  t: Range,
  c: Range,
  k: number,
  x: number,
  order = 1,
  extrapolate = 0,
): number {
  return call(() =>
    engine().f64.bsplineDerivative(t.flat(), c.flat(), k, x, order, rule(extrapolate)),
  );
}
/** Integrate a B-spline.
 * @customfunction BSPLINE_INTEGRAL
 * @param t Finite knots in x units, rising, read row by row; n+k+1 of them.
 * @param c Finite coefficients in y units, n of them.
 * @param k Dimensionless integer degree, 0 to 7.
 * @param a Start in x units, inside the knots.
 * @param b End in x units, inside the knots.
 * @returns Integral in y times x units. */
export function bspline_integral(t: Range, c: Range, k: number, a: number, b: number): number {
  return call(() => engine().f64.bsplineIntegral(t.flat(), c.flat(), k, a, b));
}
/** Add a knot to a B-spline without a change of the curve.
 * @customfunction BSPLINE_INSERT_KNOT
 * @param t Finite knots in x units, rising, read row by row; n+k+1 of them.
 * @param c Finite coefficients in y units, n of them.
 * @param k Dimensionless integer degree, 0 to 7.
 * @param x New knot in x units, inside the knots.
 * @returns Column: n+k+2 knots (x units), then n+1 coefficients (y units). */
export function bspline_insert_knot(t: Range, c: Range, k: number, x: number): Range {
  return call(() => {
    const r = engine().f64.bsplineInsertKnot(t.flat(), c.flat(), k, x);
    return both(r.t, r.c);
  });
}
/** Find the coefficients of the B-spline through data for knots that you give.
 * @customfunction BSPLINE_INTERPOLATE_KNOTS
 * @param t Finite knots in x units, rising, read row by row.
 * @param x Finite increasing data points in x units, n of them.
 * @param y Finite data values in y units, same count as x.
 * @param k Dimensionless integer degree, 0 to 7.
 * @returns Column of n coefficients in y units. */
export function bspline_interpolate_knots(t: Range, x: Range, y: Range, k: number): Range {
  return call(() => column(engine().f64.bsplineInterpolateKnots(t.flat(), x.flat(), y.flat(), k)));
}
/** Find the B-spline through data, with not-a-knot knots.
 * @customfunction BSPLINE_INTERPOLATE
 * @param x Finite increasing data points in x units, at least k+1.
 * @param y Finite data values in y units, same count as x.
 * @param k Dimensionless integer degree, 0 to 7.
 * @returns Column: n+k+1 knots (x units), then n coefficients (y units), n the count of x. */
export function bspline_interpolate(x: Range, y: Range, k: number): Range {
  return call(() => {
    const r = engine().f64.bsplineInterpolate(x.flat(), y.flat(), k);
    return both(r.t, r.c);
  });
}
/** Find the B-spline through data with a chosen end condition.
 * @customfunction BSPLINE_INTERPOLATE_END
 * @param x Finite increasing data points in x units.
 * @param y Finite data values in y units, same count as x.
 * @param k Dimensionless integer degree, 0 to 7; odd for end 1 and 2.
 * @param end Dimensionless integer: 0 not-a-knot, 1 natural, 2 clamped.
 * @param left Derivatives of order 1 up to (k-1)/2 at the first point, for end 2; ignored for the other ends.
 * @param right Derivatives of order 1 up to (k-1)/2 at the last point, for end 2; ignored for the other ends.
 * @returns Column: the knots (x units), then the coefficients (y units); for end 0 n+k+1 and n, else n+2k and n+k-1. */
export function bspline_interpolate_end(
  x: Range,
  y: Range,
  k: number,
  end: number,
  left: Range,
  right: Range,
): Range {
  return call(() => {
    if (end !== 0 && end !== 1 && end !== 2) {
      throw new InterpError(STATUS.BAD_CALL, "bad_call", { input: "enum" });
    }
    const spec =
      end === 0
        ? "notAKnot"
        : end === 1
          ? "natural"
          : { kind: "clamped" as const, left: left.flat(), right: right.flat() };
    const r = engine().f64.bsplineInterpolateEnd(x.flat(), y.flat(), k, spec);
    return both(r.t, r.c);
  });
}
/** Fit a B-spline with given knots to noisy data by least squares.
 * @customfunction BSPLINE_LEAST_SQUARES
 * @param t Finite knots in x units, rising, read row by row.
 * @param x Finite data points in x units.
 * @param y Finite data values in y units, same count as x.
 * @param k Dimensionless integer degree, 0 to 7.
 * @returns Column of n coefficients in y units. */
export function bspline_least_squares(t: Range, x: Range, y: Range, k: number): Range {
  return call(() => column(engine().f64.bsplineLeastSquares(t.flat(), x.flat(), y.flat(), k)));
}
function smooth(r: {
  lambda: number;
  edf: number;
  sse: number;
  fit: Float64Array;
  slopes: Float64Array;
}): Range {
  return column([r.lambda, r.edf, r.sse, ...Array.from(r.fit), ...Array.from(r.slopes)]);
}
/** Fit a smoothing spline for a smoothing parameter that you give.
 * @customfunction SMOOTHING_SPLINE_LAMBDA
 * @param x Finite increasing data points in x units, at least 3.
 * @param y Finite data values in y units, same count as x.
 * @param lambda Finite smoothing parameter, not negative, in x cubed per weight.
 * @param w Weights above 0, same count as x (use 1 for equal weights).
 * @returns Column: lambda, effective degrees of freedom, squared error (y squared), n fitted values (y units), n slopes (y per x). */
export function smoothing_spline_lambda(x: Range, y: Range, lambda: number, w: Range): Range {
  return call(() =>
    smooth(engine().f64.smoothingSplineLambda(x.flat(), y.flat(), lambda, w.flat())),
  );
}
/** Fit a smoothing spline with a squared error that you give.
 * @customfunction SMOOTHING_SPLINE_SSE
 * @param x Finite increasing data points in x units, at least 3.
 * @param y Finite data values in y units, same count as x.
 * @param target Finite squared error above 0, in y squared.
 * @param w Weights above 0, same count as x (use 1 for equal weights).
 * @returns Column: lambda, effective degrees of freedom, squared error (y squared), n fitted values (y units), n slopes (y per x). */
export function smoothing_spline_sse(x: Range, y: Range, target: number, w: Range): Range {
  return call(() => smooth(engine().f64.smoothingSplineSse(x.flat(), y.flat(), target, w.flat())));
}
/** Fit a smoothing spline; cross-validation chooses the smoothing parameter.
 * @customfunction SMOOTHING_SPLINE_GCV
 * @param x Finite increasing data points in x units, at least 3.
 * @param y Finite data values in y units, same count as x.
 * @param w Weights above 0, same count as x (use 1 for equal weights).
 * @returns Column: lambda, effective degrees of freedom, squared error (y squared), n fitted values (y units), n slopes (y per x). */
export function smoothing_spline_gcv(x: Range, y: Range, w: Range): Range {
  return call(() => smooth(engine().f64.smoothingSplineGcv(x.flat(), y.flat(), w.flat())));
}
