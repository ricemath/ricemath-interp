import { InterpError, STATUS } from "../../wasm/js/interp.js";
import { call, engine } from "./engine.ts";

type Range = number[][];
function whole(name: string, value: number): number {
  if (!Number.isInteger(value) || value < 0 || value > 16777216) {
    throw new InterpError(STATUS.INVALID_INPUT, "invalid_input", { input: name });
  }
  return value;
}

/** Fit a rational function to scattered samples with the AAA method.
 * @customfunction AAA_FIT
 * @param z Finite sample points in x units, all different, read row by row; at least 2.
 * @param f Finite sample values in y units; the same count as z.
 * @param tolerance Finite relative tolerance, 0 or more (dimensionless).
 * @param max_degree Integer from 1 to 60: the largest number of support points (dimensionless).
 * @returns Column of 3 m numbers: m support points in x units, their m values in y units, then m weights. */
export function aaa_fit(z: Range, f: Range, tolerance: number, max_degree: number): Range {
  return call(() =>
    Array.from(
      engine().f64.aaaFit(z.flat(), f.flat(), tolerance, whole("max_degree", max_degree)),
      (v): number[] => [v],
    ),
  );
}
/** Evaluate a rational function that AAA_FIT made.
 * @customfunction AAA_EVAL
 * @param fit The column of 3 m numbers that AAA_FIT gave, read row by row.
 * @param x Finite point in x units.
 * @returns Value in y units. */
export function aaa_eval(fit: Range, x: number): number {
  return call(() => engine().f64.aaaEval(fit.flat(), x));
}
