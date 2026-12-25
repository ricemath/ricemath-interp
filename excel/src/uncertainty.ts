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

const ENDS = ["notAKnot", "natural"] as const;
function endOf(end: number): (typeof ENDS)[number] {
  const e = ENDS[whole("end", end)];
  if (e === undefined) throw new InterpError(STATUS.BAD_CALL, "bad_call", { input: "end" });
  return e;
}
const pair = (v: Uncertain): Range => [[v.value, v.uncertainty]];

/** Find the weights of the finite-difference stencils of every order from 0 to a largest order, for the same nodes.
 * @customfunction FD_WEIGHTS_ALL_ORDERS
 * @param x0 Point where the derivatives are wanted, in x units.
 * @param nodes Finite distinct stencil nodes in x units, read row by row; 1 to 32 values, any order.
 * @param max_order Largest derivative order, integer from 0 to the node count minus 1 (dimensionless).
 * @returns A table with one row for each order from 0 to max_order and one column for each node; a weight of order m is in 1/x^m. */
export function fd_weights_all_orders(x0: number, nodes: Range, max_order: number): Range {
  return call(() => {
    const n = nodes.flat().length;
    const flat = Array.from(
      engine().f64.fdWeightsAllOrders(x0, nodes.flat(), whole("max_order", max_order)),
    );
    return Array.from({ length: flat.length / n }, (_, m): number[] =>
      flat.slice(m * n, (m + 1) * n),
    );
  });
}
/** Find the weights of a standard finite-difference stencil for data with spacing 1.
 * @customfunction FD_STENCIL_UNIFORM
 * @param order Derivative order, integer, at least 1 (dimensionless).
 * @param accuracy Accuracy order, integer, at least 1 (dimensionless).
 * @param kind Dimensionless integer: 0 central, 1 forward, 2 backward.
 * @returns One row of weights. Central stencils have nodes -k to k, forward stencils 0 to count-1, backward stencils -(count-1) to 0; divide by h^order for the spacing h. */
export function fd_stencil_uniform(order: number, accuracy: number, kind: number): Range {
  return call(() => {
    const k = (["central", "forward", "backward"] as const)[whole("kind", kind)];
    if (k === undefined) throw new InterpError(STATUS.BAD_CALL, "bad_call", { input: "kind" });
    return [
      Array.from(
        engine().f64.fdStencilUniform(whole("order", order), whole("accuracy", accuracy), k),
      ),
    ];
  });
}
/** Find the derivative of sampled data at every node.
 * @customfunction DERIVATIVE_SAMPLED
 * @param x Finite strictly increasing nodes in x units, read row by row.
 * @param y Sampled values in y units, same count as x.
 * @param order Derivative order, integer at least 1 (dimensionless).
 * @param points Stencil size, integer from order+1 to 32 and not more than the node count (dimensionless).
 * @returns One row with the derivative at each node, in y per x^order. */
export function derivative_sampled(x: Range, y: Range, order: number, points: number): Range {
  return call(() => [
    Array.from(
      engine().f64.derivativeSampled(
        x.flat(),
        y.flat(),
        whole("order", order),
        whole("points", points),
      ),
    ),
  ]);
}
/** Find the derivative of sampled data at every node, with its uncertainty.
 * @customfunction DERIVATIVE_SAMPLED_U
 * @param x Finite strictly increasing nodes in x units, read row by row.
 * @param y Sampled values in y units, same count as x.
 * @param u Standard uncertainty of each y in y units, finite and not negative, same count as x.
 * @param order Derivative order, integer at least 1 (dimensionless).
 * @param points Stencil size, integer from order+1 to 32 and not more than the node count (dimensionless).
 * @returns Two rows: the derivative at each node, then its standard uncertainty, in y per x^order. */
export function derivative_sampled_u(
  x: Range,
  y: Range,
  u: Range,
  order: number,
  points: number,
): Range {
  return call(() => {
    const r = engine().f64.derivativeSampledU(
      x.flat(),
      y.flat(),
      u.flat(),
      whole("order", order),
      whole("points", points),
    );
    return [Array.from(r.value), Array.from(r.uncertainty)];
  });
}
/** Find the noise gain of a list of weights: the square root of the sum of the squares of the weights.
 * @customfunction NOISE_GAIN
 * @param weights Finite weights, read row by row; at least 1 value.
 * @returns The square root of the sum of the squares (the weights unit). With the same uncertainty u for each sample, the uncertainty of the weighted sum is the noise gain times u. */
export function noise_gain(weights: Range): number {
  return call(() => engine().f64.noiseGain(weights.flat()));
}
/** Find the weights with which each table value enters a linear interpolation.
 * @customfunction INFLUENCE_WEIGHTS_LINEAR
 * @param x Finite strictly increasing nodes in x units, read row by row.
 * @param xq Query point in x units, from the first to the last node.
 * @returns One row of weights, one per node (dimensionless). */
export function influence_weights_linear(x: Range, xq: number): Range {
  return call(() => [Array.from(engine().f64.influenceWeightsLinear(x.flat(), xq))]);
}
/** Find the weights with which each table value enters a cubic spline interpolation.
 * @customfunction INFLUENCE_WEIGHTS_CUBIC
 * @param x Finite strictly increasing nodes in x units, read row by row; at least 3.
 * @param xq Query point in x units, from the first to the last node.
 * @param end Dimensionless integer: 0 not-a-knot ends (default), 1 natural ends.
 * @returns One row of weights, one per node (dimensionless). */
export function influence_weights_cubic(x: Range, xq: number, end = 0): Range {
  return call(() => [Array.from(engine().f64.influenceWeightsCubic(x.flat(), xq, endOf(end)))]);
}
/** Interpolate linearly and find the uncertainty of the result from a covariance matrix of the table values.
 * @customfunction LINEAR_U_COV
 * @param x Finite strictly increasing nodes in x units, read row by row.
 * @param y Table values in y units, same count as x.
 * @param cov Covariance matrix of the y values in y units squared; a square range of n by n cells, symmetric, with a diagonal not negative.
 * @param xq Query point in x units, from the first to the last node.
 * @returns One row of two cells: the value in y units, then its standard uncertainty in y units. */
export function linear_u_cov(x: Range, y: Range, cov: Range, xq: number): Range {
  return call(() => pair(engine().f64.linearUCov(x.flat(), y.flat(), cov.flat(), xq)));
}
/** Interpolate linearly and find the uncertainty of the result from the table values and from the query point.
 * @customfunction LINEAR_U_XQ
 * @param x Finite strictly increasing nodes in x units, read row by row.
 * @param y Table values in y units, same count as x.
 * @param u Standard uncertainty of each y in y units, finite and not negative, same count as x.
 * @param xq Query point in x units, from the first to the last node.
 * @param u_xq Standard uncertainty of the query point in x units, finite and not negative.
 * @returns One row of two cells: the value in y units, then its standard uncertainty in y units. */
export function linear_u_xq(x: Range, y: Range, u: Range, xq: number, u_xq: number): Range {
  return call(() => pair(engine().f64.linearUXq(x.flat(), y.flat(), u.flat(), xq, u_xq)));
}
/** Find the covariance of two linear interpolations at two query points, from independent table errors.
 * @customfunction COVARIANCE_BETWEEN_LINEAR
 * @param x Finite strictly increasing nodes in x units, read row by row.
 * @param u Standard uncertainty of each table value in y units, finite and not negative, same count as x.
 * @param xq1 First query point in x units.
 * @param xq2 Second query point in x units.
 * @returns The covariance in y units squared. */
export function covariance_between_linear(x: Range, u: Range, xq1: number, xq2: number): number {
  return call(() => engine().f64.covarianceBetweenLinear(x.flat(), u.flat(), xq1, xq2));
}
/** Interpolate with a cubic spline and find the uncertainty of the result from a covariance matrix of the table values.
 * @customfunction CUBIC_U_COV
 * @param x Finite strictly increasing nodes in x units, read row by row; at least 3.
 * @param y Table values in y units, same count as x.
 * @param cov Covariance matrix of the y values in y units squared; a square range of n by n cells, symmetric, with a diagonal not negative.
 * @param xq Query point in x units, from the first to the last node.
 * @param end Dimensionless integer: 0 not-a-knot ends (default), 1 natural ends.
 * @returns One row of two cells: the value in y units, then its standard uncertainty in y units. */
export function cubic_u_cov(x: Range, y: Range, cov: Range, xq: number, end = 0): Range {
  return call(() => pair(engine().f64.cubicUCov(x.flat(), y.flat(), cov.flat(), xq, endOf(end))));
}
/** Interpolate with a cubic spline and find the uncertainty of the result from the table values and from the query point.
 * @customfunction CUBIC_U_XQ
 * @param x Finite strictly increasing nodes in x units, read row by row; at least 3.
 * @param y Table values in y units, same count as x.
 * @param u Standard uncertainty of each y in y units, finite and not negative, same count as x.
 * @param xq Query point in x units, from the first to the last node.
 * @param u_xq Standard uncertainty of the query point in x units, finite and not negative.
 * @param end Dimensionless integer: 0 not-a-knot ends (default), 1 natural ends.
 * @returns One row of two cells: the value in y units, then its standard uncertainty in y units. */
export function cubic_u_xq(x: Range, y: Range, u: Range, xq: number, u_xq: number, end = 0): Range {
  return call(() =>
    pair(engine().f64.cubicUXq(x.flat(), y.flat(), u.flat(), xq, u_xq, endOf(end))),
  );
}
/** Find the covariance of two cubic spline interpolations at two query points, from independent table errors.
 * @customfunction COVARIANCE_BETWEEN_CUBIC
 * @param x Finite strictly increasing nodes in x units, read row by row; at least 3.
 * @param u Standard uncertainty of each table value in y units, finite and not negative, same count as x.
 * @param xq1 First query point in x units.
 * @param xq2 Second query point in x units.
 * @param end Dimensionless integer: 0 not-a-knot ends (default), 1 natural ends.
 * @returns The covariance in y units squared. */
export function covariance_between_cubic(
  x: Range,
  u: Range,
  xq1: number,
  xq2: number,
  end = 0,
): number {
  return call(() => engine().f64.covarianceBetweenCubic(x.flat(), u.flat(), xq1, xq2, endOf(end)));
}
/** Interpolate with PCHIP and find the uncertainty of the result from the table values and from the query point.
 * @customfunction PCHIP_U_XQ
 * @param x Finite strictly increasing nodes in x units, read row by row.
 * @param y Table values in y units, same count as x.
 * @param u Standard uncertainty of each y in y units, finite and not negative, same count as x.
 * @param xq Query point in x units, from the first to the last node.
 * @param u_xq Standard uncertainty of the query point in x units, finite and not negative.
 * @returns One row of two cells: the value in y units, then its standard uncertainty in y units. */
export function pchip_u_xq(x: Range, y: Range, u: Range, xq: number, u_xq: number): Range {
  return call(() => pair(engine().f64.pchipUXq(x.flat(), y.flat(), u.flat(), xq, u_xq)));
}
/** Interpolate with Akima and find the uncertainty of the result from the table values and from the query point.
 * @customfunction AKIMA_U_XQ
 * @param x Finite strictly increasing nodes in x units, read row by row.
 * @param y Table values in y units, same count as x.
 * @param u Standard uncertainty of each y in y units, finite and not negative, same count as x.
 * @param xq Query point in x units, from the first to the last node.
 * @param u_xq Standard uncertainty of the query point in x units, finite and not negative.
 * @returns One row of two cells: the value in y units, then its standard uncertainty in y units. */
export function akima_u_xq(x: Range, y: Range, u: Range, xq: number, u_xq: number): Range {
  return call(() => pair(engine().f64.akimaUXq(x.flat(), y.flat(), u.flat(), xq, u_xq)));
}
/** Find the derivative of sampled data at one query point.
 * @customfunction DERIVATIVE_AT
 * @param x Finite strictly increasing nodes in x units, read row by row.
 * @param y Sampled values in y units, same count as x.
 * @param xq Query point in x units, from the first to the last node.
 * @param order Derivative order, integer at least 1 (dimensionless).
 * @param points Stencil size, integer from order+1 to 32 and not more than the node count (dimensionless).
 * @returns The derivative at xq, in y per x^order. */
export function derivative_at(
  x: Range,
  y: Range,
  xq: number,
  order: number,
  points: number,
): number {
  return call(() =>
    engine().f64.derivativeAt(
      x.flat(),
      y.flat(),
      xq,
      whole("order", order),
      whole("points", points),
    ),
  );
}
/** Find the derivative of sampled data at one query point, with its uncertainty.
 * @customfunction DERIVATIVE_AT_U
 * @param x Finite strictly increasing nodes in x units, read row by row.
 * @param y Sampled values in y units, same count as x.
 * @param u Standard uncertainty of each y in y units, finite and not negative, same count as x.
 * @param xq Query point in x units, from the first to the last node.
 * @param order Derivative order, integer at least 1 (dimensionless).
 * @param points Stencil size, integer from order+1 to 32 and not more than the node count (dimensionless).
 * @returns One row of two cells: the derivative at xq, then its standard uncertainty, in y per x^order. */
export function derivative_at_u(
  x: Range,
  y: Range,
  u: Range,
  xq: number,
  order: number,
  points: number,
): Range {
  return call(() =>
    pair(
      engine().f64.derivativeAtU(
        x.flat(),
        y.flat(),
        u.flat(),
        xq,
        whole("order", order),
        whole("points", points),
      ),
    ),
  );
}
