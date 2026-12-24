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
  bsplineBasis(t: ArrayLike<number>, k: number, x: number): { index: number; values: Float64Array };
  bsplineBasisDerivs(t: ArrayLike<number>, k: number, x: number, order: number): { index: number; values: Float64Array };
  bsplineValue(t: ArrayLike<number>, c: ArrayLike<number>, k: number, x: number): number;
  bsplineDerivative(t: ArrayLike<number>, c: ArrayLike<number>, k: number, x: number, order?: number, extrapolate?: Extrapolate): number;
  bsplineIntegral(t: ArrayLike<number>, c: ArrayLike<number>, k: number, a: number, b: number): number;
  bsplineInsertKnot(t: ArrayLike<number>, c: ArrayLike<number>, k: number, x: number): { t: Float64Array; c: Float64Array };
  bsplineInterpolateKnots(t: ArrayLike<number>, x: ArrayLike<number>, y: ArrayLike<number>, k: number): Float64Array;
  bsplineInterpolate(x: ArrayLike<number>, y: ArrayLike<number>, k: number): { t: Float64Array; c: Float64Array };
  bsplineInterpolateEnd(x: ArrayLike<number>, y: ArrayLike<number>, k: number, end?: "notAKnot" | "natural" | { kind: "clamped"; left: ArrayLike<number>; right: ArrayLike<number> }): { t: Float64Array; c: Float64Array };
  bsplineLeastSquares(t: ArrayLike<number>, x: ArrayLike<number>, y: ArrayLike<number>, k: number): Float64Array;
  smoothingSplineLambda(x: ArrayLike<number>, y: ArrayLike<number>, lambda: number, w?: ArrayLike<number>): SmoothingFit;
  smoothingSplineSse(x: ArrayLike<number>, y: ArrayLike<number>, target: number, w?: ArrayLike<number>): SmoothingFit;
  smoothingSplineGcv(x: ArrayLike<number>, y: ArrayLike<number>, w?: ArrayLike<number>): SmoothingFit;
}
/** Result of a smoothing spline fit. */
export interface SmoothingFit { lambda: number; edf: number; sse: number; fit: Float64Array; slopes: Float64Array }
export interface Interp {
  version: string;
  exports: WebAssembly.Exports;
  functionNames: readonly string[];
  f64: Functions;
  f32: Functions;
}
/**
 * Instantiate with an empty import object. With a source, no fetch or filesystem access. With no argument,
 * read the packaged ricemath_interp_wasm.wasm next to the .js file (node:fs in Node, fetch in a browser).
 */
export declare function load(source?: BufferSource | WebAssembly.Module): Promise<Interp>;
