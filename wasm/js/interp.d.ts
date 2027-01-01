export type { ExactInput, RatioFunctions } from "./number-forms.js";

/** Numeric status codes shared with the module. */
export declare const STATUS: {
  readonly OK: 0; readonly TOO_FEW_POINTS: 1; readonly NOT_INCREASING: 2;
  readonly NOT_FINITE: 3; readonly LENGTH_MISMATCH: 4; readonly BUFFER_TOO_SHORT: 5;
  readonly INVALID_INPUT: 6; readonly OUTSIDE_GRID: 7; readonly OUT_OF_RANGE: 8;
  readonly NULL_POINTER: 9; readonly PANIC: 10; readonly UNKNOWN_ERROR: 11; readonly BAD_CALL: 100;
};
/** Interpolation failure decoded from the module's error record. */
export declare class InterpError extends Error {
  name: "InterpError";
  status: number;
  code: string;
  input: string;
  reason: string;
  expected: number;
  found: number;
  index: number;
  constructor(status: number, code: string, record?: { input?: string; reason?: string; expected?: number; found?: number; index?: number });
}
export type Extrapolate = "error" | "endPiece" | 0 | 1;
export type End = "notAKnot" | "natural" | { kind: "clamped" | "secondDerivative"; left: number; right: number };
export type Outside = "error" | "edge" | "extend" | 0 | 1 | 2;
export type Kernel = "thinPlate" | "cubic" | "gaussian" | "multiquadric" | 0 | 1 | 2 | 3;
export interface Point3 { value: number; dx: number; dy: number; dw: number; }
export interface CurvePoint { value: number; d1: number; d2: number; }
export interface GridPoint { value: number; dx: number; dy: number; }
/** Inputs accept number arrays and numeric typed arrays; results own their storage. */
export interface Functions {
  call(name: string, args: ArrayLike<number>, code?: number): Float64Array;
  checkGrid(x: ArrayLike<number>, minPoints: number): void;
  checkValues(v: ArrayLike<number>): void;
  findInterval(x: ArrayLike<number>, t: number): number;
  linearEval(x: ArrayLike<number>, y: ArrayLike<number>, t: number, extrapolate?: Extrapolate): Pick<CurvePoint, "value" | "d1">;
  linearIntegral(x: ArrayLike<number>, y: ArrayLike<number>, a: number, b: number, extrapolate?: Extrapolate): number;
  cubicEval(x: ArrayLike<number>, y: ArrayLike<number>, d: ArrayLike<number>, t: number, extrapolate?: Extrapolate): CurvePoint;
  cubicIntegral(x: ArrayLike<number>, y: ArrayLike<number>, d: ArrayLike<number>, a: number, b: number, extrapolate?: Extrapolate): number;
  cubicSplineSlopes(x: ArrayLike<number>, y: ArrayLike<number>, end?: End): Float64Array;
  periodicSplineSlopes(x: ArrayLike<number>, y: ArrayLike<number>): Float64Array;
  pchipSlopes(x: ArrayLike<number>, y: ArrayLike<number>): Float64Array;
  akimaSlopes(x: ArrayLike<number>, y: ArrayLike<number>): Float64Array;
  makimaSlopes(x: ArrayLike<number>, y: ArrayLike<number>): Float64Array;
  linearValuesSorted(x: ArrayLike<number>, y: ArrayLike<number>, t: ArrayLike<number>, extrapolate?: Extrapolate): Float64Array;
  cubicValuesSorted(x: ArrayLike<number>, y: ArrayLike<number>, d: ArrayLike<number>, t: ArrayLike<number>, extrapolate?: Extrapolate): Float64Array;
  bilinear(x: ArrayLike<number>, y: ArrayLike<number>, z: ArrayLike<number>, px: number, py: number, extrapolate?: Extrapolate): GridPoint;
  bicubicSlopes(x: ArrayLike<number>, y: ArrayLike<number>, z: ArrayLike<number>): Float64Array;
  bicubic(x: ArrayLike<number>, y: ArrayLike<number>, z: ArrayLike<number>, slopes: ArrayLike<number>, px: number, py: number, extrapolate?: Extrapolate): GridPoint;
  linearNd(axes: ArrayLike<ArrayLike<number>>, z: ArrayLike<number>, p: ArrayLike<number>, outside?: Outside): number;
  linearNdGrad(axes: ArrayLike<ArrayLike<number>>, z: ArrayLike<number>, p: ArrayLike<number>, outside?: Outside): { value: number; grad: Float64Array };
  nearestNd(axes: ArrayLike<ArrayLike<number>>, z: ArrayLike<number>, p: ArrayLike<number>, outside?: Outside): number;
  linear3(x: ArrayLike<number>, y: ArrayLike<number>, w: ArrayLike<number>, z: ArrayLike<number>, p: ArrayLike<number>, outside?: Outside): Point3;
  tricubicSlopes(x: ArrayLike<number>, y: ArrayLike<number>, w: ArrayLike<number>, z: ArrayLike<number>): Float64Array;
  tricubic(x: ArrayLike<number>, y: ArrayLike<number>, w: ArrayLike<number>, z: ArrayLike<number>, slopes: ArrayLike<number>, p: ArrayLike<number>, outside?: Outside): Point3;
  rbfFit(kernel: Kernel, dim: number, pts: ArrayLike<number>, y: ArrayLike<number>, shape?: number, smoothing?: number): { condition: number; coef: Float64Array };
  rbfValue(kernel: Kernel, dim: number, pts: ArrayLike<number>, coef: ArrayLike<number>, p: ArrayLike<number>, shape?: number): number;
  idwValue(dim: number, pts: ArrayLike<number>, y: ArrayLike<number>, p: ArrayLike<number>, power?: number): number;
  bsplineBasis(t: ArrayLike<number>, k: number, x: number): BsplineBasis;
  bsplineBasisDerivs(t: ArrayLike<number>, k: number, x: number, order: number): BsplineBasis;
  bsplineValue(t: ArrayLike<number>, c: ArrayLike<number>, k: number, x: number): number;
  bsplineDerivative(t: ArrayLike<number>, c: ArrayLike<number>, k: number, x: number, order?: number, extrapolate?: Extrapolate): number;
  bsplineIntegral(t: ArrayLike<number>, c: ArrayLike<number>, k: number, a: number, b: number): number;
  bsplineInsertKnot(t: ArrayLike<number>, c: ArrayLike<number>, k: number, x: number): BsplineCurve;
  bsplineInterpolateKnots(t: ArrayLike<number>, x: ArrayLike<number>, y: ArrayLike<number>, k: number): Float64Array;
  bsplineInterpolate(x: ArrayLike<number>, y: ArrayLike<number>, k: number): BsplineCurve;
  bsplineInterpolateEnd(x: ArrayLike<number>, y: ArrayLike<number>, k: number, end?: BsplineEnd): BsplineCurve;
  bsplineLeastSquares(t: ArrayLike<number>, x: ArrayLike<number>, y: ArrayLike<number>, k: number): Float64Array;
  smoothingSplineLambda(x: ArrayLike<number>, y: ArrayLike<number>, lambda: number, w?: ArrayLike<number>): SmoothingFit;
  smoothingSplineSse(x: ArrayLike<number>, y: ArrayLike<number>, target: number, w?: ArrayLike<number>): SmoothingFit;
  smoothingSplineGcv(x: ArrayLike<number>, y: ArrayLike<number>, w?: ArrayLike<number>): SmoothingFit;
  floaterHormannWeights(x: ArrayLike<number>, d: number): Float64Array;
  barycentricRationalEval(x: ArrayLike<number>, y: ArrayLike<number>, w: ArrayLike<number>, t: number, extrapolate?: Extrapolate): number;
  barycentricRationalDerivative(x: ArrayLike<number>, y: ArrayLike<number>, w: ArrayLike<number>, t: number, extrapolate?: Extrapolate): number;
  floaterHormann(x: ArrayLike<number>, y: ArrayLike<number>, d: number, t: number, extrapolate?: Extrapolate): number;
  aaaWorkLen(n: number, maxDegree: number): number;
  /** The support points, their values and the weights, 3 m numbers in this order. */
  aaaFit(z: ArrayLike<number>, f: ArrayLike<number>, tolerance: number, maxDegree: number): Float64Array;
  aaaEval(fit: ArrayLike<number>, x: number): number;
  fdWeights(x0: number, nodes: ArrayLike<number>, order: number): Float64Array;
  fdWeightsAllOrders(x0: number, nodes: ArrayLike<number>, maxOrder: number): Float64Array;
  fdStencilUniform(order: number, accuracy: number, kind?: "central" | "forward" | "backward"): Float64Array;
  derivativeSampled(x: ArrayLike<number>, y: ArrayLike<number>, order: number, points: number): Float64Array;
  derivativeAt(x: ArrayLike<number>, y: ArrayLike<number>, xq: number, order: number, points: number): number;
  derivativeSampledU(x: ArrayLike<number>, y: ArrayLike<number>, u: ArrayLike<number>, order: number, points: number): { value: Float64Array; uncertainty: Float64Array };
  derivativeAtU(x: ArrayLike<number>, y: ArrayLike<number>, u: ArrayLike<number>, xq: number, order: number, points: number): Uncertain;
  noiseGain(weights: ArrayLike<number>): number;
  influenceWeightsLinear(x: ArrayLike<number>, xq: number): Float64Array;
  influenceWeightsCubic(x: ArrayLike<number>, xq: number, end?: End): Float64Array;
  linearU(x: ArrayLike<number>, y: ArrayLike<number>, u: ArrayLike<number>, xq: number): Uncertain;
  linearUCov(x: ArrayLike<number>, y: ArrayLike<number>, cov: ArrayLike<number>, xq: number): Uncertain;
  linearUXq(x: ArrayLike<number>, y: ArrayLike<number>, u: ArrayLike<number>, xq: number, uXq: number): Uncertain;
  covarianceBetweenLinear(x: ArrayLike<number>, u: ArrayLike<number>, xq1: number, xq2: number): number;
  cubicU(x: ArrayLike<number>, y: ArrayLike<number>, u: ArrayLike<number>, xq: number, end?: End): Uncertain;
  cubicUCov(x: ArrayLike<number>, y: ArrayLike<number>, cov: ArrayLike<number>, xq: number, end?: End): Uncertain;
  cubicUXq(x: ArrayLike<number>, y: ArrayLike<number>, u: ArrayLike<number>, xq: number, uXq: number, end?: End): Uncertain;
  covarianceBetweenCubic(x: ArrayLike<number>, u: ArrayLike<number>, xq1: number, xq2: number, end?: End): number;
  pchipU(x: ArrayLike<number>, y: ArrayLike<number>, u: ArrayLike<number>, xq: number): Uncertain;
  pchipUXq(x: ArrayLike<number>, y: ArrayLike<number>, u: ArrayLike<number>, xq: number, uXq: number): Uncertain;
  akimaU(x: ArrayLike<number>, y: ArrayLike<number>, u: ArrayLike<number>, xq: number): Uncertain;
  akimaUXq(x: ArrayLike<number>, y: ArrayLike<number>, u: ArrayLike<number>, xq: number, uXq: number): Uncertain;
}
/** Knot interval index and the basis values (one row per derivative order for the derivatives). */
export interface BsplineBasis { span: number; values: Float64Array; }
/** Knots and coefficients of a spline. */
export interface BsplineCurve { t: Float64Array; c: Float64Array; }
export type BsplineEnd = "notAKnot" | "natural" | { kind: "clamped"; left: ArrayLike<number>; right: ArrayLike<number> };
/** Fitted values and slopes at the nodes, and the smoothing parameter, effective degrees of freedom and squared error. */
export interface Uncertain { value: number; uncertainty: number; ruleSwitch?: boolean; }
export interface SmoothingFit { fit: Float64Array; slopes: Float64Array; lambda: number; edf: number; sse: number; }
export interface Interp {
  version: string;
  exports: WebAssembly.Exports;
  functionNames: readonly string[];
  f64: Functions & import("./number-forms.js").RatioFunctions;
  f32: Functions;
}
/**
 * Instantiate with an empty import object. With a source, no fetch or filesystem access. With no argument,
 * read the packaged ricemath_interp_wasm.wasm next to the .js file (node:fs in Node, fetch in a browser).
 */
export declare function load(source?: BufferSource | WebAssembly.Module): Promise<Interp>;
