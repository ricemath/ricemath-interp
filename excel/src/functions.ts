import type { End, Extrapolate, Kernel, Outside } from "../../wasm/js/interp.js";
import { InterpError, STATUS } from "../../wasm/js/interp.js";
import { call, engine } from "./engine.ts";

function count(name: string, value: number): number {
  if (!Number.isInteger(value) || value < 0 || value > 16777216) {
    throw new InterpError(STATUS.INVALID_INPUT, "invalid_input", { input: name });
  }
  return value;
}

function check(name: string, fn: () => void): boolean {
  try {
    fn();
    return true;
  } catch (error: unknown) {
    if (!(error instanceof InterpError)) throw error;
    throw new InterpError(error.status, error.code, {
      input: name,
      reason: error.reason,
      expected: error.expected,
      found: error.found,
      index: error.index,
    });
  }
}

/**
 * Check finite, strictly increasing knots.
 * @customfunction CHECK_GRID
 * @param name Grid name for errors (text, no unit).
 * @param x Knots in one unit, finite and strictly increasing, read row by row.
 * @param min_points Minimum count (integer, 0 to 16777216; 2 for 1-D, 3 for periodic).
 * @returns TRUE when valid (dimensionless).
 */
export function check_grid(name: string, x: number[][], min_points: number): boolean {
  return call(() => {
    const minimum = count("min_points", min_points);
    return check(name, (): void => {
      engine().f64.checkGrid(x.flat(), minimum);
    });
  });
}

/**
 * Check the exact count and finiteness of values.
 * @customfunction CHECK_VALUES
 * @param name Values name for errors (text, no unit).
 * @param v Values in one unit, finite, read row by row; ordering is unrestricted.
 * @param len Knot count (integer, 0 to 16777216), exactly the number of values.
 * @returns TRUE when valid (dimensionless).
 */
export function check_values(name: string, v: number[][], len: number): boolean {
  return call(() => {
    const expected = count("len", len);
    return check(name, (): void => {
      const values = v.flat();
      if (values.length !== expected) {
        throw new InterpError(STATUS.LENGTH_MISMATCH, "length_mismatch", {
          expected,
          found: values.length,
        });
      }
      engine().f64.checkValues(values);
    });
  });
}

/**
 * Find the zero-based interval, choosing the right piece at interior knots.
 * @customfunction FIND_INTERVAL
 * @param x Finite, strictly increasing knots in one unit, at least two points.
 * @param t Point in the same unit as x; outside points use an end piece, NaN gives zero.
 * @returns Interval index (dimensionless integer).
 */
export function find_interval(x: number[][], t: number): number {
  return call(() => engine().f64.findInterval(x.flat(), t));
}

type Range = number[][];
function rule(value: number, maximum: number): number {
  if (!Number.isInteger(value) || value < 0 || value > maximum) {
    throw new InterpError(STATUS.BAD_CALL, "bad_call", { input: "enum" });
  }
  return value;
}
function outside(value: number): Extrapolate {
  return rule(value, 1) as Extrapolate;
}
function outside3(value: number): Outside {
  return rule(value, 2) as Outside;
}
function kernelCode(value: number): Kernel {
  return rule(value, 3) as Kernel;
}
function axisList(lengths: Range, knots: Range): number[][] {
  const counts = lengths.flat();
  const values = knots.flat();
  let offset = 0;
  const axes: number[][] = [];
  for (const n of counts) {
    if (!Number.isInteger(n) || n < 0 || offset + n > values.length)
      throw new InterpError(STATUS.INVALID_INPUT, "invalid_input", { input: "lengths" });
    axes.push(values.slice(offset, offset + n));
    offset += n;
  }
  if (offset !== values.length)
    throw new InterpError(STATUS.LENGTH_MISMATCH, "length_mismatch", {
      input: "knots",
      expected: offset,
      found: values.length,
    });
  return axes;
}
function point3(p: Range): number[] {
  const values = p.flat();
  if (values.length !== 3)
    throw new InterpError(STATUS.INVALID_INPUT, "invalid_input", { input: "p" });
  return values;
}
function endCondition(end: number, left: number, right: number): End {
  const code = rule(end, 3);
  if (code < 2) return code === 0 ? "notAKnot" : "natural";
  return { kind: code === 2 ? "clamped" : "secondDerivative", left, right };
}
function column(values: Float64Array): Range {
  return Array.from(values, (v): number[] => [v]);
}
function point(p: Range): [number, number] {
  const values = p.flat();
  if (values.length !== 2)
    throw new InterpError(STATUS.INVALID_INPUT, "invalid_input", { input: "p" });
  return values as [number, number];
}
/** Compute Akima slopes.
 * @customfunction AKIMA_SLOPES
 * @param x Finite increasing knots in x units, at least 2, read row by row.
 * @param y Finite values in y units, same count as x.
 * @returns Column of slopes in y units per x unit. */
export function akima_slopes(x: Range, y: Range): Range {
  return call(() => column(engine().f64.akimaSlopes(x.flat(), y.flat())));
}
/** Compute modified Akima slopes.
 * @customfunction MAKIMA_SLOPES
 * @param x Finite increasing knots in x units, at least 2, read row by row.
 * @param y Finite values in y units, same count as x.
 * @returns Column of slopes in y units per x unit. */
export function makima_slopes(x: Range, y: Range): Range {
  return call(() => column(engine().f64.makimaSlopes(x.flat(), y.flat())));
}
/** Compute monotone PCHIP slopes.
 * @customfunction PCHIP_SLOPES
 * @param x Finite increasing knots in x units, at least 2, read row by row.
 * @param y Finite values in y units, same count as x.
 * @returns Column of slopes in y units per x unit. */
export function pchip_slopes(x: Range, y: Range): Range {
  return call(() => column(engine().f64.pchipSlopes(x.flat(), y.flat())));
}
/** Compute periodic C2 spline slopes.
 * @customfunction PERIODIC_SPLINE_SLOPES
 * @param x Finite increasing knots in x units, at least 3, read row by row.
 * @param y Finite values in y units, same count as x; equal endpoints.
 * @returns Column of slopes in y units per x unit. */
export function periodic_spline_slopes(x: Range, y: Range): Range {
  return call(() => column(engine().f64.periodicSplineSlopes(x.flat(), y.flat())));
}
/** Compute C2 spline slopes with selected endpoint conditions.
 * @customfunction CUBIC_SPLINE_SLOPES
 * @param x Finite increasing knots in x units, at least two, read row by row.
 * @param y Finite values in y units, same count as x.
 * @param end Dimensionless integer: 0 not-a-knot, 1 natural, 2 clamped, 3 second derivative.
 * @param left Finite left endpoint derivative, y/x for 2 or y/x squared for 3; otherwise unused.
 * @param right Finite right endpoint derivative, same units as left; otherwise unused.
 * @returns Column of slopes in y units per x unit. */
export function cubic_spline_slopes(x: Range, y: Range, end = 0, left = 0, right = 0): Range {
  return call(() =>
    column(engine().f64.cubicSplineSlopes(x.flat(), y.flat(), endCondition(end, left, right))),
  );
}
/** Compute tensor spline node derivatives.
 * @customfunction BICUBIC_SLOPES
 * @param x Finite increasing x knots in x units, at least two.
 * @param y Finite increasing y knots in y units, at least two.
 * @param z Finite values in z units, nx*ny entries, row order z[i*ny+j].
 * @returns Column: nx*ny zx, then zy, then zxy, in z/x, z/y, z/(x*y) units. */
export function bicubic_slopes(x: Range, y: Range, z: Range): Range {
  return call(() => column(engine().f64.bicubicSlopes(x.flat(), y.flat(), z.flat())));
}
/** Evaluate a bilinear surface and first partial derivatives.
 * @customfunction BILINEAR
 * @param x Finite increasing x knots in x units, at least two.
 * @param y Finite increasing y knots in y units, at least two.
 * @param z Finite values in z units, nx*ny entries, row order z[i*ny+j].
 * @param p Two finite coordinates [x,y] in axis units; inside both axes for rule 0.
 * @param extrapolate Dimensionless integer: 0 error, 1 endPiece.
 * @returns One row [value, dx, dy] in z, z/x, z/y units. */
export function bilinear(x: Range, y: Range, z: Range, p: Range, extrapolate = 0): Range {
  return call(() => {
    const [px, py] = point(p);
    const v = engine().f64.bilinear(x.flat(), y.flat(), z.flat(), px, py, outside(extrapolate));
    return [[v.value, v.dx, v.dy]];
  });
}
/** Evaluate a tensor cubic spline and first partial derivatives.
 * @customfunction BICUBIC
 * @param x Finite increasing x knots in x units, at least two.
 * @param y Finite increasing y knots in y units, at least two.
 * @param z Finite values in z units, nx*ny entries, row order z[i*ny+j].
 * @param slopes Finite 3*nx*ny derivatives: zx, zy, zxy in z/x, z/y, z/(x*y) units.
 * @param p Two finite coordinates [x,y] in axis units; inside both axes for rule 0.
 * @param extrapolate Dimensionless integer: 0 error, 1 endPiece.
 * @returns One row [value, dx, dy] in z, z/x, z/y units. */
export function bicubic(
  x: Range,
  y: Range,
  z: Range,
  slopes: Range,
  p: Range,
  extrapolate = 0,
): Range {
  return call(() => {
    const [px, py] = point(p);
    const rule = outside(extrapolate);
    const v = engine().f64.bicubic(x.flat(), y.flat(), z.flat(), slopes.flat(), px, py, rule);
    return [[v.value, v.dx, v.dy]];
  });
}
/** Evaluate values and derivatives.
 * @customfunction LINEAR_EVAL
 * @param x Finite increasing knots in x units, at least two, read row by row.
 * @param y Finite values in y units, same count as x.
 * @param t Finite point in x units, inside grid for rule 0.
 * @param extrapolate Dimensionless integer: 0 error, 1 endPiece.
 * @returns One row [value, d1] in y, y/x units. */
export function linear_eval(x: Range, y: Range, t: number, extrapolate = 0): Range {
  return call(() => {
    const v = engine().f64.linearEval(x.flat(), y.flat(), t, outside(extrapolate));
    return [[v.value, v.d1]];
  });
}
/** Compute a definite integral.
 * @customfunction LINEAR_INTEGRAL
 * @param x Finite increasing knots in x units, at least two, read row by row.
 * @param y Finite values in y units, same count as x.
 * @param a Finite lower bound in x units, inside grid for rule 0.
 * @param b Finite upper bound in x units, inside grid for rule 0.
 * @param extrapolate Dimensionless integer: 0 error, 1 endPiece.
 * @returns Integral in y*x units. */
export function linear_integral(x: Range, y: Range, a: number, b: number, extrapolate = 0): number {
  return call(() => engine().f64.linearIntegral(x.flat(), y.flat(), a, b, outside(extrapolate)));
}
/** Evaluate values at sorted points.
 * @customfunction LINEAR_VALUES_SORTED
 * @param x Finite increasing knots in x units, at least two, read row by row.
 * @param y Finite values in y units, same count as x.
 * @param t Finite nondecreasing points in x units, inside grid for rule 0.
 * @param extrapolate Dimensionless integer: 0 error, 1 endPiece.
 * @returns Column of values in y units. */
export function linear_values_sorted(x: Range, y: Range, t: Range, extrapolate = 0): Range {
  return call(() =>
    column(engine().f64.linearValuesSorted(x.flat(), y.flat(), t.flat(), outside(extrapolate))),
  );
}
/** Evaluate values and derivatives.
 * @customfunction CUBIC_EVAL
 * @param x Finite increasing knots in x units, at least two, read row by row.
 * @param y Finite values in y units, same count as x.
 * @param d Finite slopes in y/x units, same count as x.
 * @param t Finite point in x units, inside grid for rule 0.
 * @param extrapolate Dimensionless integer: 0 error, 1 endPiece.
 * @returns One row [value, d1, d2] in y, y/x, y/x squared units. */
export function cubic_eval(x: Range, y: Range, d: Range, t: number, extrapolate = 0): Range {
  return call(() => {
    const v = engine().f64.cubicEval(x.flat(), y.flat(), d.flat(), t, outside(extrapolate));
    return [[v.value, v.d1, v.d2]];
  });
}
/** Compute a definite integral.
 * @customfunction CUBIC_INTEGRAL
 * @param x Finite increasing knots in x units, at least two, read row by row.
 * @param y Finite values in y units, same count as x.
 * @param d Finite slopes in y/x units, same count as x.
 * @param a Finite lower bound in x units, inside grid for rule 0.
 * @param b Finite upper bound in x units, inside grid for rule 0.
 * @param extrapolate Dimensionless integer: 0 error, 1 endPiece.
 * @returns Integral in y*x units. */
export function cubic_integral(
  x: Range,
  y: Range,
  d: Range,
  a: number,
  b: number,
  extrapolate = 0,
): number {
  return call(() =>
    engine().f64.cubicIntegral(x.flat(), y.flat(), d.flat(), a, b, outside(extrapolate)),
  );
}
/** Evaluate values at sorted points.
 * @customfunction CUBIC_VALUES_SORTED
 * @param x Finite increasing knots in x units, at least two, read row by row.
 * @param y Finite values in y units, same count as x.
 * @param d Finite slopes in y/x units, same count as x.
 * @param t Finite nondecreasing points in x units, inside grid for rule 0.
 * @param extrapolate Dimensionless integer: 0 error, 1 endPiece.
 * @returns Column of values in y units. */
export function cubic_values_sorted(
  x: Range,
  y: Range,
  d: Range,
  t: Range,
  extrapolate = 0,
): Range {
  return call(() =>
    column(
      engine().f64.cubicValuesSorted(x.flat(), y.flat(), d.flat(), t.flat(), outside(extrapolate)),
    ),
  );
}
/** Evaluate a multilinear function on a grid of 1 to 8 axes.
 * @customfunction LINEAR_ND
 * @param lengths Knot count of each axis (integers, 2 or more), one per axis, 1 to 8 axes.
 * @param knots All axes one after the other: finite increasing knots, each axis in its own unit.
 * @param z Finite values in z units; last axis changes fastest (z[(i*n1+j)*n2+k]).
 * @param p One finite coordinate per axis in axis units; inside every axis for rule 0.
 * @param outside Dimensionless integer: 0 error, 1 edge, 2 extend.
 * @returns Value in z units. */
export function linear_nd(lengths: Range, knots: Range, z: Range, p: Range, outside = 0): number {
  return call(() =>
    engine().f64.linearNd(axisList(lengths, knots), z.flat(), p.flat(), outside3(outside)),
  );
}
/** Evaluate a multilinear function and its partial derivatives.
 * @customfunction LINEAR_ND_GRAD
 * @param lengths Knot count of each axis (integers, 2 or more), one per axis, 1 to 8 axes.
 * @param knots All axes one after the other: finite increasing knots, each axis in its own unit.
 * @param z Finite values in z units; last axis changes fastest.
 * @param p One finite coordinate per axis in axis units; inside every axis for rule 0.
 * @param outside Dimensionless integer: 0 error, 1 edge, 2 extend.
 * @returns One row: value, then one partial derivative per axis, in z and z per axis unit. */
export function linear_nd_grad(
  lengths: Range,
  knots: Range,
  z: Range,
  p: Range,
  outside = 0,
): Range {
  return call(() => {
    const r = engine().f64.linearNdGrad(
      axisList(lengths, knots),
      z.flat(),
      p.flat(),
      outside3(outside),
    );
    return [[r.value, ...r.grad]];
  });
}
/** Give the value of the nearest knot of a grid of 1 to 8 axes.
 * @customfunction NEAREST_ND
 * @param lengths Knot count of each axis (integers, 2 or more), one per axis, 1 to 8 axes.
 * @param knots All axes one after the other: finite increasing knots, each axis in its own unit.
 * @param z Finite values in z units; last axis changes fastest.
 * @param p One finite coordinate per axis in axis units; inside every axis for rule 0.
 * @param outside Dimensionless integer: 0 error, 1 edge, 2 extend.
 * @returns Value in z units. */
export function nearest_nd(lengths: Range, knots: Range, z: Range, p: Range, outside = 0): number {
  return call(() =>
    engine().f64.nearestNd(axisList(lengths, knots), z.flat(), p.flat(), outside3(outside)),
  );
}
/** Evaluate a trilinear function and its partial derivatives.
 * @customfunction LINEAR3
 * @param x Finite increasing x knots in x units, at least two.
 * @param y Finite increasing y knots in y units, at least two.
 * @param w Finite increasing w knots in w units, at least two.
 * @param z Finite values in z units, nx*ny*nw entries, last axis fastest.
 * @param p Three finite coordinates [x,y,w] in axis units; inside all axes for rule 0.
 * @param outside Dimensionless integer: 0 error, 1 edge, 2 extend.
 * @returns One row [value, dx, dy, dw] in z, z/x, z/y, z/w units. */
export function linear3(x: Range, y: Range, w: Range, z: Range, p: Range, outside = 0): Range {
  return call(() => {
    const r = engine().f64.linear3(
      x.flat(),
      y.flat(),
      w.flat(),
      z.flat(),
      point3(p),
      outside3(outside),
    );
    return [[r.value, r.dx, r.dy, r.dw]];
  });
}
/** Compute the slopes that TRICUBIC needs. Call it once for each grid.
 * @customfunction TRICUBIC_SLOPES
 * @param x Finite increasing x knots in x units, at least two.
 * @param y Finite increasing y knots in y units, at least two.
 * @param w Finite increasing w knots in w units, at least two.
 * @param z Finite values in z units, nx*ny*nw entries, last axis fastest.
 * @returns Column of 7*nx*ny*nw slopes in 7 blocks: zx, zy, zxy, zw, zxw, zyw, zxyw. */
export function tricubic_slopes(x: Range, y: Range, w: Range, z: Range): Range {
  return call(() => column(engine().f64.tricubicSlopes(x.flat(), y.flat(), w.flat(), z.flat())));
}
/** Evaluate a tricubic function and its partial derivatives.
 * @customfunction TRICUBIC
 * @param x Finite increasing x knots in x units, at least two.
 * @param y Finite increasing y knots in y units, at least two.
 * @param w Finite increasing w knots in w units, at least two.
 * @param z Finite values in z units, nx*ny*nw entries, last axis fastest.
 * @param slopes Finite 7*nx*ny*nw slopes from TRICUBIC_SLOPES.
 * @param p Three finite coordinates [x,y,w] in axis units; inside all axes for rule 0.
 * @param outside Dimensionless integer: 0 error, 1 edge, 2 extend.
 * @returns One row [value, dx, dy, dw] in z, z/x, z/y, z/w units. */
export function tricubic(
  x: Range,
  y: Range,
  w: Range,
  z: Range,
  slopes: Range,
  p: Range,
  outside = 0,
): Range {
  return call(() => {
    const r = engine().f64.tricubic(
      x.flat(),
      y.flat(),
      w.flat(),
      z.flat(),
      slopes.flat(),
      point3(p),
      outside3(outside),
    );
    return [[r.value, r.dx, r.dy, r.dw]];
  });
}
/** Fit a radial-basis function to scattered points. Call it once for each point set.
 * @customfunction RBF_FIT
 * @param kernel Dimensionless integer: 0 thin-plate, 1 cubic, 2 Gaussian, 3 multiquadric.
 * @param dim Dimensionless integer 1, 2 or 3: the number of coordinates of a point.
 * @param pts Finite points, one point per row (n rows, dim columns), no two equal.
 * @param y Finite values in y units, n entries.
 * @param shape Finite positive shape for kernels 2 and 3, 1 over the point unit (default 1).
 * @param smoothing Finite smoothing, 0 or more (default 0; 0 passes through every point).
 * @returns Column: the condition estimate, then the weights and tail terms for RBF_VALUE. */
export function rbf_fit(
  kernel: number,
  dim: number,
  pts: Range,
  y: Range,
  shape = 1,
  smoothing = 0,
): Range {
  return call(() => {
    const r = engine().f64.rbfFit(
      kernelCode(kernel),
      dim,
      pts.flat(),
      y.flat(),
      shape,
      smoothing,
    );
    return column(Float64Array.from([r.condition, ...r.coef]));
  });
}
/** Evaluate a fitted radial-basis function at one point.
 * @customfunction RBF_VALUE
 * @param kernel Dimensionless integer: 0 thin-plate, 1 cubic, 2 Gaussian, 3 multiquadric.
 * @param dim Dimensionless integer 1, 2 or 3: the number of coordinates of a point.
 * @param pts The points given to RBF_FIT, one per row.
 * @param coef The weights and tail terms of RBF_FIT, without its first entry (the condition).
 * @param p Finite point with dim coordinates, in point units.
 * @param shape The shape given to RBF_FIT (default 1).
 * @returns Value in y units. */
export function rbf_value(
  kernel: number,
  dim: number,
  pts: Range,
  coef: Range,
  p: Range,
  shape = 1,
): number {
  return call(() =>
    engine().f64.rbfValue(kernelCode(kernel), dim, pts.flat(), coef.flat(), p.flat(), shape),
  );
}
/** Estimate a value at one point by inverse-distance weighting.
 * @customfunction IDW_VALUE
 * @param dim Dimensionless integer 1, 2 or 3: the number of coordinates of a point.
 * @param pts Finite points, one point per row (n rows, dim columns).
 * @param y Finite values in y units, n entries.
 * @param p Finite point with dim coordinates, in point units.
 * @param power Positive integer power of the distance (default 2).
 * @returns Value in y units. */
export function idw_value(dim: number, pts: Range, y: Range, p: Range, power = 2): number {
  return call(() => engine().f64.idwValue(dim, pts.flat(), y.flat(), p.flat(), power));
}
