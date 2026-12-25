import { InterpError, STATUS, type Uncertain } from "../../wasm/js/interp.js";
import { call, engine } from "./engine.ts";

type Range = number[][];
function whole(name: string, value: number): number {
  if (!Number.isInteger(value) || value < 0 || value > 16777216) {
    throw new InterpError(STATUS.INVALID_INPUT, "invalid_input", { input: name });
  }
  return value;
}

/** Find the finite-difference weights of a stencil: the weights c with sum c*f(node) = derivative of f at x0.
 * @customfunction FD_WEIGHTS
 * @param x0 Point where the derivative is wanted, in x units.
 * @param nodes Finite distinct stencil nodes in x units, read row by row; 1 to 32 values, any order.
 * @param order Derivative order, integer from 0 to the node count minus 1 (dimensionless); a weight of order m is in 1/x^m.
 * @returns One row of weights, one per node, in the order of the nodes. */
export function fd_weights(x0: number, nodes: Range, order: number): Range {
  return call(() => [Array.from(engine().f64.fdWeights(x0, nodes.flat(), whole("order", order)))]);
}
/** Interpolate a table and find the uncertainty of the result from the uncertainty of the table values.
 * @customfunction INTERPOLATE_U
 * @param x Finite strictly increasing nodes in x units, read row by row.
 * @param y Table values in y units, same count as x.
 * @param u Standard uncertainty of each y in y units, finite and not negative, same count as x.
 * @param xq Query point in x units, from the first to the last node.
 * @param method Dimensionless integer: 0 linear, 1 cubic spline (not-a-knot ends), 2 PCHIP, 3 Akima.
 * @returns One row of two cells: the interpolated value in y units, then its standard uncertainty in y units. */
export function interpolate_u(x: Range, y: Range, u: Range, xq: number, method: number): Range {
  return call(() => {
    const [xs, ys, us] = [x.flat(), y.flat(), u.flat()];
    const f = engine().f64;
    const rules = [
      (a: number[], b: number[], c: number[], q: number): Uncertain => f.linearU(a, b, c, q),
      (a: number[], b: number[], c: number[], q: number): Uncertain => f.cubicU(a, b, c, q),
      (a: number[], b: number[], c: number[], q: number): Uncertain => f.pchipU(a, b, c, q),
      (a: number[], b: number[], c: number[], q: number): Uncertain => f.akimaU(a, b, c, q),
    ];
    const r = rules[whole("method", method)];
    if (r === undefined) throw new InterpError(STATUS.BAD_CALL, "bad_call", { input: "method" });
    const v = r(xs, ys, us, xq);
    return [[v.value, v.uncertainty]];
  });
}
