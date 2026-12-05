import type { End, Extrapolate } from "../../wasm/js/interp.js";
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

function rule(value: number, maximum: number): number {
  if (!Number.isInteger(value) || value < 0 || value > maximum) {
    throw new InterpError(STATUS.BAD_CALL, "bad_call", { input: "enum" });
  }
  return value;
}
function outside(value: number): Extrapolate {
  return rule(value, 1) as Extrapolate;
}
function endCondition(end: number, left: number, right: number): End {
  switch (rule(end, 3)) {
    case 0:
      return "notAKnot";
    case 1:
      return "natural";
    case 2:
      return { kind: "clamped", left, right };
    default:
      return { kind: "secondDerivative", left, right };
  }
}
function column(values: Float64Array): number[][] {
  return Array.from(values, (v): number[] => [v]);
}
function point(p: number[][]): number[] {
  const values = p.flat();
  if (values.length !== 2)
    throw new InterpError(STATUS.INVALID_INPUT, "invalid_input", { input: "p" });
  return values;
}

/**
 * Compute Akima slopes.
 * @customfunction AKIMA_SLOPES
 * @param x Finite increasing knots in x units, at least 2, read row by row.
 * @param y Finite values in y units, same count as x.
 * @returns Column of slopes in y units per x unit.
 */
export function akima_slopes(x: number[][], y: number[][]): number[][] {
  return call(() => column(engine().f64.akimaSlopes(x.flat(), y.flat())));
}

/**
 * Compute modified Akima slopes.
 * @customfunction MAKIMA_SLOPES
 * @param x Finite increasing knots in x units, at least 2, read row by row.
 * @param y Finite values in y units, same count as x.
 * @returns Column of slopes in y units per x unit.
 */
export function makima_slopes(x: number[][], y: number[][]): number[][] {
  return call(() => column(engine().f64.makimaSlopes(x.flat(), y.flat())));
}

/**
 * Compute monotone PCHIP slopes.
 * @customfunction PCHIP_SLOPES
 * @param x Finite increasing knots in x units, at least 2, read row by row.
 * @param y Finite values in y units, same count as x.
 * @returns Column of slopes in y units per x unit.
 */
export function pchip_slopes(x: number[][], y: number[][]): number[][] {
  return call(() => column(engine().f64.pchipSlopes(x.flat(), y.flat())));
}

/**
 * Compute periodic C2 spline slopes.
 * @customfunction PERIODIC_SPLINE_SLOPES
 * @param x Finite increasing knots in x units, at least 3, read row by row.
 * @param y Finite values in y units, same count as x; equal endpoints.
 * @returns Column of slopes in y units per x unit.
 */
export function periodic_spline_slopes(x: number[][], y: number[][]): number[][] {
  return call(() => column(engine().f64.periodicSplineSlopes(x.flat(), y.flat())));
}

/**
 * Compute C2 spline slopes with selected endpoint conditions.
 * @customfunction CUBIC_SPLINE_SLOPES
 * @param x Finite increasing knots in x units, at least two, read row by row.
 * @param y Finite values in y units, same count as x.
 * @param end Dimensionless integer: 0 not-a-knot, 1 natural, 2 clamped, 3 second derivative.
 * @param left Finite left endpoint derivative, y/x for 2 or y/x squared for 3; otherwise unused.
 * @param right Finite right endpoint derivative, same units as left; otherwise unused.
 * @returns Column of slopes in y units per x unit.
 */
export function cubic_spline_slopes(
  x: number[][],
  y: number[][],
  end: number = 0,
  left: number = 0,
  right: number = 0,
): number[][] {
  return call(() =>
    column(engine().f64.cubicSplineSlopes(x.flat(), y.flat(), endCondition(end, left, right))),
  );
}
/**
 * Compute tensor spline node derivatives.
 * @customfunction BICUBIC_SLOPES
 * @param x Finite increasing x knots in x units, at least two.
 * @param y Finite increasing y knots in y units, at least two.
 * @param z Finite values in z units, nx*ny entries, row order z[i*ny+j].
 * @returns Column: nx*ny zx, then zy, then zxy, in z/x, z/y, z/(x*y) units.
 */
export function bicubic_slopes(x: number[][], y: number[][], z: number[][]): number[][] {
  return call(() => column(engine().f64.bicubicSlopes(x.flat(), y.flat(), z.flat())));
}

/**
 * Evaluate a bilinear surface and first partial derivatives.
 * @customfunction BILINEAR
 * @param x Finite increasing x knots in x units, at least two.
 * @param y Finite increasing y knots in y units, at least two.
 * @param z Finite values in z units, nx*ny entries, row order z[i*ny+j].
 * @param p Two finite coordinates [x,y] in axis units; inside both axes for rule 0.
 * @param extrapolate Dimensionless integer: 0 error, 1 endPiece.
 * @returns One row [value, dx, dy] in z, z/x, z/y units.
 */
export function bilinear(
  x: number[][],
  y: number[][],
  z: number[][],
  p: number[][],
  extrapolate: number = 0,
): number[][] {
  return call(() => {
    const [px, py] = point(p) as [number, number];
    const v = engine().f64.bilinear(x.flat(), y.flat(), z.flat(), px, py, outside(extrapolate));
    return [[v.value, v.dx, v.dy]];
  });
}

/**
 * Evaluate a tensor cubic spline and first partial derivatives.
 * @customfunction BICUBIC
 * @param x Finite increasing x knots in x units, at least two.
 * @param y Finite increasing y knots in y units, at least two.
 * @param z Finite values in z units, nx*ny entries, row order z[i*ny+j].
 * @param slopes Finite 3*nx*ny derivatives: zx, zy, zxy in z/x, z/y, z/(x*y) units.
 * @param p Two finite coordinates [x,y] in axis units; inside both axes for rule 0.
 * @param extrapolate Dimensionless integer: 0 error, 1 endPiece.
 * @returns One row [value, dx, dy] in z, z/x, z/y units.
 */
export function bicubic(
  x: number[][],
  y: number[][],
  z: number[][],
  slopes: number[][],
  p: number[][],
  extrapolate: number = 0,
): number[][] {
  return call(() => {
    const [px, py] = point(p) as [number, number];
    const v = engine().f64.bicubic(
      x.flat(),
      y.flat(),
      z.flat(),
      slopes.flat(),
      px,
      py,
      outside(extrapolate),
    );
    return [[v.value, v.dx, v.dy]];
  });
}

/**
 * Evaluate values and derivatives.
 * @customfunction LINEAR_EVAL
 * @param x Finite increasing knots in x units, at least two, read row by row.
 * @param y Finite values in y units, same count as x.
 * @param t Finite point in x units, inside grid for rule 0.
 * @param extrapolate Dimensionless integer: 0 error, 1 endPiece.
 * @returns One row [value, d1] in y, y/x units.
 */
export function linear_eval(
  x: number[][],
  y: number[][],
  t: number,
  extrapolate: number = 0,
): number[][] {
  return call(() => {
    const v = engine().f64.linearEval(x.flat(), y.flat(), t, outside(extrapolate));
    return [[v.value, v.d1]];
  });
}

/**
 * Compute a definite integral.
 * @customfunction LINEAR_INTEGRAL
 * @param x Finite increasing knots in x units, at least two, read row by row.
 * @param y Finite values in y units, same count as x.
 * @param a Finite lower bound in x units, inside grid for rule 0.
 * @param b Finite upper bound in x units, inside grid for rule 0.
 * @param extrapolate Dimensionless integer: 0 error, 1 endPiece.
 * @returns Integral in y*x units.
 */
export function linear_integral(
  x: number[][],
  y: number[][],
  a: number,
  b: number,
  extrapolate: number = 0,
): number {
  return call(() => engine().f64.linearIntegral(x.flat(), y.flat(), a, b, outside(extrapolate)));
}

/**
 * Evaluate values at sorted points.
 * @customfunction LINEAR_VALUES_SORTED
 * @param x Finite increasing knots in x units, at least two, read row by row.
 * @param y Finite values in y units, same count as x.
 * @param t Finite nondecreasing points in x units, inside grid for rule 0.
 * @param extrapolate Dimensionless integer: 0 error, 1 endPiece.
 * @returns Column of values in y units.
 */
export function linear_values_sorted(
  x: number[][],
  y: number[][],
  t: number[][],
  extrapolate: number = 0,
): number[][] {
  return call(() =>
    column(engine().f64.linearValuesSorted(x.flat(), y.flat(), t.flat(), outside(extrapolate))),
  );
}

/**
 * Evaluate values and derivatives.
 * @customfunction CUBIC_EVAL
 * @param x Finite increasing knots in x units, at least two, read row by row.
 * @param y Finite values in y units, same count as x.
 * @param d Finite slopes in y/x units, same count as x.
 * @param t Finite point in x units, inside grid for rule 0.
 * @param extrapolate Dimensionless integer: 0 error, 1 endPiece.
 * @returns One row [value, d1, d2] in y, y/x, y/x squared units.
 */
export function cubic_eval(
  x: number[][],
  y: number[][],
  d: number[][],
  t: number,
  extrapolate: number = 0,
): number[][] {
  return call(() => {
    const v = engine().f64.cubicEval(x.flat(), y.flat(), d.flat(), t, outside(extrapolate));
    return [[v.value, v.d1, v.d2]];
  });
}

/**
 * Compute a definite integral.
 * @customfunction CUBIC_INTEGRAL
 * @param x Finite increasing knots in x units, at least two, read row by row.
 * @param y Finite values in y units, same count as x.
 * @param d Finite slopes in y/x units, same count as x.
 * @param a Finite lower bound in x units, inside grid for rule 0.
 * @param b Finite upper bound in x units, inside grid for rule 0.
 * @param extrapolate Dimensionless integer: 0 error, 1 endPiece.
 * @returns Integral in y*x units.
 */
export function cubic_integral(
  x: number[][],
  y: number[][],
  d: number[][],
  a: number,
  b: number,
  extrapolate: number = 0,
): number {
  return call(() =>
    engine().f64.cubicIntegral(x.flat(), y.flat(), d.flat(), a, b, outside(extrapolate)),
  );
}

/**
 * Evaluate values at sorted points.
 * @customfunction CUBIC_VALUES_SORTED
 * @param x Finite increasing knots in x units, at least two, read row by row.
 * @param y Finite values in y units, same count as x.
 * @param d Finite slopes in y/x units, same count as x.
 * @param t Finite nondecreasing points in x units, inside grid for rule 0.
 * @param extrapolate Dimensionless integer: 0 error, 1 endPiece.
 * @returns Column of values in y units.
 */
export function cubic_values_sorted(
  x: number[][],
  y: number[][],
  d: number[][],
  t: number[][],
  extrapolate: number = 0,
): number[][] {
  return call(() =>
    column(
      engine().f64.cubicValuesSorted(x.flat(), y.flat(), d.flat(), t.flat(), outside(extrapolate)),
    ),
  );
}
