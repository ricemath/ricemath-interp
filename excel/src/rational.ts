import type { Extrapolate } from "../../wasm/js/interp.js";
import { InterpError, STATUS } from "../../wasm/js/interp.js";
import { call, engine } from "./engine.ts";

type Range = number[][];
function whole(name: string, value: number): number {
  if (!Number.isInteger(value) || value < 0 || value > 16777216) {
    throw new InterpError(STATUS.INVALID_INPUT, "invalid_input", { input: name });
  }
  return value;
}
function outside(value: number): Extrapolate {
  if (value !== 0 && value !== 1) {
    throw new InterpError(STATUS.BAD_CALL, "bad_call", { input: "extrapolate" });
  }
  return value;
}

/** Find the weights of the Floater-Hormann rational interpolant, which has no poles.
 * @customfunction FLOATER_HORMANN_WEIGHTS
 * @param x Finite strictly increasing nodes in x units, read row by row; at least 2.
 * @param d Blending degree, integer from 0 to the node count minus 1 (dimensionless).
 * @returns Column of weights, one per node (dimensionless). */
export function floater_hormann_weights(x: Range, d: number): Range {
  return call(() =>
    Array.from(engine().f64.floaterHormannWeights(x.flat(), whole("d", d)), (v): number[] => [v]),
  );
}
/** Evaluate a barycentric rational interpolant with weights that you give.
 * @customfunction BARYCENTRIC_RATIONAL_EVAL
 * @param x Finite strictly increasing nodes in x units, read row by row.
 * @param y Finite values at the nodes in y units; the same count as x.
 * @param w Finite weights, one per node (dimensionless).
 * @param t Finite point in x units.
 * @param extrapolate Dimensionless integer: 0 error outside the nodes, 1 evaluate the rational function there.
 * @returns Value in y units. */
export function barycentric_rational_eval(
  x: Range,
  y: Range,
  w: Range,
  t: number,
  extrapolate = 0,
): number {
  return call(() =>
    engine().f64.barycentricRationalEval(x.flat(), y.flat(), w.flat(), t, outside(extrapolate)),
  );
}
/** Evaluate the slope of a barycentric rational interpolant with weights that you give.
 * @customfunction BARYCENTRIC_RATIONAL_DERIVATIVE
 * @param x Finite strictly increasing nodes in x units, read row by row.
 * @param y Finite values at the nodes in y units; the same count as x.
 * @param w Finite weights, one per node (dimensionless).
 * @param t Finite point in x units.
 * @param extrapolate Dimensionless integer: 0 error outside the nodes, 1 evaluate the rational function there.
 * @returns Slope in y units per x unit. */
export function barycentric_rational_derivative(
  x: Range,
  y: Range,
  w: Range,
  t: number,
  extrapolate = 0,
): number {
  return call(() =>
    engine().f64.barycentricRationalDerivative(
      x.flat(),
      y.flat(),
      w.flat(),
      t,
      outside(extrapolate),
    ),
  );
}
/** Interpolate with the Floater-Hormann rational function, which has no poles.
 * @customfunction FLOATER_HORMANN
 * @param x Finite strictly increasing nodes in x units, read row by row.
 * @param y Finite values at the nodes in y units; the same count as x.
 * @param d Blending degree, integer from 0 to the node count minus 1 (dimensionless).
 * @param t Finite point in x units.
 * @param extrapolate Dimensionless integer: 0 error outside the nodes, 1 evaluate the rational function there.
 * @returns Value in y units. */
export function floater_hormann(
  x: Range,
  y: Range,
  d: number,
  t: number,
  extrapolate = 0,
): number {
  return call(() =>
    engine().f64.floaterHormann(x.flat(), y.flat(), whole("d", d), t, outside(extrapolate)),
  );
}
