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
 * @param x Checked increasing knots in one unit; fewer than two knots give zero.
 * @param t Point in the same unit as x; outside points use an end piece, NaN gives zero.
 * @returns Interval index (dimensionless integer).
 */
export function find_interval(x: number[][], t: number): number {
  return call(() => engine().f64.findInterval(x.flat(), t));
}
