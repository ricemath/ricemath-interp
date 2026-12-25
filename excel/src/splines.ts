import type { BsplineEnd, Extrapolate } from "../../wasm/js/interp.js";
import { InterpError, STATUS } from "../../wasm/js/interp.js";
import { call, engine } from "./engine.ts";

type Range = number[][];
function whole(name: string, value: number, maximum = 16777216): number {
  if (!Number.isInteger(value) || value < 0 || value > maximum) {
    throw new InterpError(STATUS.INVALID_INPUT, "invalid_input", { input: name });
  }
  return value;
}
function column(...parts: ArrayLike<number>[]): Range {
  return parts.flatMap((part): number[][] => Array.from(part, (v): number[] => [v]));
}
function outside(value: number): Extrapolate {
  if (value !== 0 && value !== 1) {
    throw new InterpError(STATUS.BAD_CALL, "bad_call", { input: "extrapolate" });
  }
  return value;
}
function endCondition(end: number, left: Range, right: Range): BsplineEnd {
  if (end === 0) return "notAKnot";
  if (end === 1) return "natural";
  if (end !== 2) throw new InterpError(STATUS.BAD_CALL, "bad_call", { input: "end" });
  return { kind: "clamped", left: left.flat(), right: right.flat() };
}

/** Evaluate the B-spline basis functions that are not zero at a point.
 * @customfunction BSPLINE_BASIS
 * @param t Finite nondecreasing knots in x units, read row by row; at least k+2 of them.
 * @param k Degree, integer from 0 to 7 (dimensionless).
 * @param x Finite point in x units, inside the knot range.
 * @returns One row: the knot interval index (dimensionless), then the k+1 basis values (dimensionless). */
export function bspline_basis(t: Range, k: number, x: number): Range {
  return call(() => {
    const r = engine().f64.bsplineBasis(t.flat(), whole("k", k), x);
    return [[r.span, ...r.values]];
  });
}
/** Evaluate the B-spline basis functions and their derivatives at a point.
 * @customfunction BSPLINE_BASIS_DERIVS
 * @param t Finite nondecreasing knots in x units, read row by row.
 * @param k Degree, integer from 0 to 7 (dimensionless).
 * @param x Finite point in x units, inside the knot range.
 * @param order Highest derivative order, integer from 0 to k (dimensionless).
 * @returns Rows for derivative order 0 to order; each row is the interval index, then k+1 values in 1/x units to the order. */
export function bspline_basis_derivs(t: Range, k: number, x: number, order: number): Range {
  return call(() => {
    const r = engine().f64.bsplineBasisDerivs(t.flat(), whole("k", k), x, whole("order", order));
    const width = k + 1;
    return Array.from({ length: order + 1 }, (_, i): number[] => [
      r.span,
      ...r.values.subarray(i * width, (i + 1) * width),
    ]);
  });
}
/** Evaluate a B-spline from its knots and coefficients.
 * @customfunction BSPLINE_VALUE
 * @param t Finite nondecreasing knots in x units, read row by row.
 * @param c Finite coefficients in y units; the count is the knot count minus k+1.
 * @param k Degree, integer from 0 to 7 (dimensionless).
 * @param x Finite point in x units, inside the knot range.
 * @returns Value in y units. */
export function bspline_value(t: Range, c: Range, k: number, x: number): number {
  return call(() => engine().f64.bsplineValue(t.flat(), c.flat(), whole("k", k), x));
}
/** Evaluate a derivative of a B-spline.
 * @customfunction BSPLINE_DERIVATIVE
 * @param t Finite nondecreasing knots in x units, read row by row.
 * @param c Finite coefficients in y units; the count is the knot count minus k+1.
 * @param k Degree, integer from 0 to 7 (dimensionless).
 * @param x Finite point in x units, inside the knot range for rule 0.
 * @param order Derivative order, integer from 0 to k (dimensionless).
 * @param extrapolate Dimensionless integer: 0 error, 1 endPiece.
 * @returns Derivative in y units per x unit to the order. */
export function bspline_derivative(
  t: Range,
  c: Range,
  k: number,
  x: number,
  order = 1,
  extrapolate = 0,
): number {
  return call(() =>
    engine().f64.bsplineDerivative(
      t.flat(),
      c.flat(),
      whole("k", k),
      x,
      whole("order", order),
      outside(extrapolate),
    ),
  );
}
/** Compute a definite integral of a B-spline.
 * @customfunction BSPLINE_INTEGRAL
 * @param t Finite nondecreasing knots in x units, read row by row.
 * @param c Finite coefficients in y units; the count is the knot count minus k+1.
 * @param k Degree, integer from 0 to 7 (dimensionless).
 * @param a Finite lower bound in x units, inside the knot range.
 * @param b Finite upper bound in x units, inside the knot range.
 * @returns Integral in y*x units. */
export function bspline_integral(t: Range, c: Range, k: number, a: number, b: number): number {
  return call(() => engine().f64.bsplineIntegral(t.flat(), c.flat(), whole("k", k), a, b));
}
/** Insert one knot without changing the curve.
 * @customfunction BSPLINE_INSERT_KNOT
 * @param t Finite nondecreasing knots in x units, read row by row.
 * @param c Finite coefficients in y units; the count is the knot count minus k+1.
 * @param k Degree, integer from 0 to 7 (dimensionless).
 * @param x Finite new knot in x units, inside the knot range.
 * @returns Column: the new knots (one more than before), then the new coefficients (one more than before). */
export function bspline_insert_knot(t: Range, c: Range, k: number, x: number): Range {
  return call(() => {
    const r = engine().f64.bsplineInsertKnot(t.flat(), c.flat(), whole("k", k), x);
    return column(r.t, r.c);
  });
}
/** Find the coefficients of the spline through data, for knots that you give.
 * @customfunction BSPLINE_INTERPOLATE_KNOTS
 * @param t Finite nondecreasing knots in x units, read row by row.
 * @param x Finite increasing data points in x units, one for each coefficient.
 * @param y Finite data values in y units, same count as x.
 * @param k Degree, integer from 0 to 7 (dimensionless).
 * @returns Column of coefficients in y units. */
export function bspline_interpolate_knots(t: Range, x: Range, y: Range, k: number): Range {
  return call(() =>
    column(engine().f64.bsplineInterpolateKnots(t.flat(), x.flat(), y.flat(), whole("k", k))),
  );
}
/** Find knots and coefficients of the not-a-knot spline through data.
 * @customfunction BSPLINE_INTERPOLATE
 * @param x Finite increasing data points in x units, at least k+1 of them.
 * @param y Finite data values in y units, same count as x.
 * @param k Degree, integer from 0 to 7 (dimensionless).
 * @returns Column: the knots (count of x plus k+1), then the coefficients (count of x). */
export function bspline_interpolate(x: Range, y: Range, k: number): Range {
  return call(() => {
    const r = engine().f64.bsplineInterpolate(x.flat(), y.flat(), whole("k", k));
    return column(r.t, r.c);
  });
}
/** Find knots and coefficients of a spline through data, with a choice of end condition.
 * @customfunction BSPLINE_INTERPOLATE_END
 * @param x Finite increasing data points in x units, at least k+1 of them.
 * @param y Finite data values in y units, same count as x.
 * @param k Degree, integer from 0 to 7 (dimensionless); odd for end 1 and 2.
 * @param end Dimensionless integer: 0 not-a-knot, 1 natural, 2 clamped.
 * @param left Derivatives of order 1 to (k-1)/2 at the first point for end 2, in y/x units to the order; unused otherwise.
 * @param right Derivatives of order 1 to (k-1)/2 at the last point for end 2, same units as left; unused otherwise.
 * @returns Column: the knots, then the coefficients; for end 1 and 2 the coefficient count is the count of x plus k-1. */
export function bspline_interpolate_end(
  x: Range,
  y: Range,
  k: number,
  end: number,
  left: Range,
  right: Range,
): Range {
  return call(() => {
    const condition = endCondition(end, left, right);
    const r = engine().f64.bsplineInterpolateEnd(x.flat(), y.flat(), whole("k", k), condition);
    return column(r.t, r.c);
  });
}
/** Fit a B-spline with fixed knots to many points by least squares.
 * @customfunction BSPLINE_LEAST_SQUARES
 * @param t Finite nondecreasing knots in x units, read row by row.
 * @param x Finite data points in x units, at least one for each coefficient.
 * @param y Finite data values in y units, same count as x.
 * @param k Degree, integer from 0 to 7 (dimensionless).
 * @returns Column of coefficients in y units; the count is the knot count minus k+1. */
export function bspline_least_squares(t: Range, x: Range, y: Range, k: number): Range {
  return call(() =>
    column(engine().f64.bsplineLeastSquares(t.flat(), x.flat(), y.flat(), whole("k", k))),
  );
}
function smoothing(fit: {
  fit: Float64Array;
  slopes: Float64Array;
  lambda: number;
  edf: number;
  sse: number;
}): Range {
  return column(fit.fit, fit.slopes, [fit.lambda, fit.edf, fit.sse]);
}
/** Fit a smoothing spline with a smoothing parameter that you give.
 * @customfunction SMOOTHING_SPLINE_LAMBDA
 * @param x Finite increasing points in x units, at least 3.
 * @param y Finite noisy values in y units, same count as x.
 * @param lambda Smoothing parameter, finite and at least 0, in y/x units (0 gives the interpolating spline).
 * @param w Finite weights above 0, same count as x; use 1 for each point for equal weights.
 * @returns Column: n fitted values (y units), n slopes (y/x units), then lambda, the effective degrees of freedom and the sum of squared errors. */
export function smoothing_spline_lambda(x: Range, y: Range, lambda: number, w: Range): Range {
  return call(() =>
    smoothing(engine().f64.smoothingSplineLambda(x.flat(), y.flat(), lambda, w.flat())),
  );
}
/** Fit a smoothing spline that has a sum of squared errors that you give.
 * @customfunction SMOOTHING_SPLINE_SSE
 * @param x Finite increasing points in x units, at least 3.
 * @param y Finite noisy values in y units, same count as x.
 * @param target Finite sum of squared errors in y squared units, above the error of the interpolating spline and below that of the weighted line.
 * @param w Finite weights above 0, same count as x; use 1 for each point for equal weights.
 * @returns Column: n fitted values (y units), n slopes (y/x units), then lambda, the effective degrees of freedom and the sum of squared errors. */
export function smoothing_spline_sse(x: Range, y: Range, target: number, w: Range): Range {
  return call(() =>
    smoothing(engine().f64.smoothingSplineSse(x.flat(), y.flat(), target, w.flat())),
  );
}
/** Fit a smoothing spline and choose the smoothing parameter by cross-validation.
 * @customfunction SMOOTHING_SPLINE_GCV
 * @param x Finite increasing points in x units, at least 3.
 * @param y Finite noisy values in y units, same count as x.
 * @param w Finite weights above 0, same count as x; use 1 for each point for equal weights.
 * @returns Column: n fitted values (y units), n slopes (y/x units), then lambda, the effective degrees of freedom and the sum of squared errors. */
export function smoothing_spline_gcv(x: Range, y: Range, w: Range): Range {
  return call(() => smoothing(engine().f64.smoothingSplineGcv(x.flat(), y.flat(), w.flat())));
}
