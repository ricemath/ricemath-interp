/** Status codes shared with the WebAssembly module. @type {Readonly<Record<string, number>>} */
export const STATUS = Object.freeze({
  OK: 0, TOO_FEW_POINTS: 1, NOT_INCREASING: 2, NOT_FINITE: 3,
  LENGTH_MISMATCH: 4, BUFFER_TOO_SHORT: 5, INVALID_INPUT: 6,
  OUTSIDE_GRID: 7, OUT_OF_RANGE: 8, NULL_POINTER: 9, PANIC: 10,
  UNKNOWN_ERROR: 11, BAD_CALL: 100,
});

/** An interpolation failure, including the module's error record. */
export class InterpError extends Error {
  /** @override @type {string} */
  name = "InterpError";

  /**
   * @param {number} status Numeric status.
   * @param {string} code Status name returned by the module.
   * @param {{input?: string, reason?: string, expected?: number, found?: number, index?: number}} record Error details.
   */
  constructor(status, code, record = {}) {
    const { input = "", reason = "", expected = 0, found = 0, index = 0 } = record;
    const detail = [input, reason].filter(Boolean).join(" ");
    super(`${code} (status ${status})${detail ? `: ${detail}` : ""}`);
    /** @type {number} */
    this.status = status;
    /** @type {string} */
    this.code = code;
    /** @type {string} */
    this.input = input;
    /** @type {string} */
    this.reason = reason;
    /** @type {number} */
    this.expected = expected;
    /** @type {number} */
    this.found = found;
    /** @type {number} */
    this.index = index;
  }
}

/** @typedef {ArrayLike<number>} Numbers */
/** @typedef {"error" | "endPiece" | 0 | 1} Extrapolate */
/** @typedef {"error" | "edge" | "extend" | 0 | 1 | 2} Outside */
/** @typedef {"thinPlate" | "cubic" | "gaussian" | "multiquadric" | 0 | 1 | 2 | 3} Kernel */
/** @typedef {"notAKnot" | "natural" | {kind: "clamped" | "secondDerivative", left: number, right: number}} End */
/** @typedef {"notAKnot" | "natural" | {kind: "clamped", left: Numbers, right: Numbers}} BsplineEnd */
/** @typedef {{fit: Float64Array, slopes: Float64Array, lambda: number, edf: number, sse: number}} SmoothingFit */
/**
 * Raw exports of the interpolation module's numeric ABI.
 * @typedef {WebAssembly.Exports & {
 *   memory: WebAssembly.Memory,
 *   rm_interp_wasm_function_count: () => number,
 *   rm_interp_wasm_function_name: (index: number) => number,
 *   rm_interp_wasm_version: () => number,
 *   rm_interp_wasm_status_name: (status: number) => number,
 *   rm_interp_wasm_args: (length: number) => number,
 *   rm_interp_wasm_call_f32: (index: number, code: number) => number,
 *   rm_interp_wasm_call: (index: number, code: number) => number,
 *   rm_interp_wasm_error_ptr: () => number,
 *   rm_interp_wasm_result_len: () => number,
 *   rm_interp_wasm_result_ptr: () => number
 * }} InterpExports
 */

/** File name of the module packaged next to this file. */
const PACKAGED_WASM = "ricemath_interp_wasm.wasm";

/**
 * Read the module packaged next to this file: node:fs for a file URL (Node), fetch otherwise (browser).
 * @returns {Promise<BufferSource>} WebAssembly bytes.
 */
async function packagedBytes() {
  const url = new URL(PACKAGED_WASM, import.meta.url);
  if (url.protocol === "file:") {
    // Specifiers in variables keep the type check free of Node type declarations.
    const fsName = "node:fs/promises", urlName = "node:url";
    const fs = /** @type {{readFile: (path: string) => Promise<Uint8Array<ArrayBuffer>>}} */ (await import(fsName));
    const nodeUrl = /** @type {{fileURLToPath: (url: URL) => string}} */ (await import(urlName));
    return fs.readFile(nodeUrl.fileURLToPath(url));
  }
  const response = await fetch(url);
  if (!response.ok) throw new Error(`cannot fetch ${url.href}: status ${response.status}`);
  return response.arrayBuffer();
}

/**
 * Instantiate caller-supplied bytes or a compiled module, with no imports. With no argument, load the
 * module packaged next to this file.
 * @param {BufferSource | WebAssembly.Module} [source] WebAssembly bytes or module.
 * @returns {Promise<{version: string, exports: WebAssembly.Exports, functionNames: readonly string[], f64: ReturnType<typeof functions>, f32: ReturnType<typeof functions>}>} Named calls and raw exports.
 */
export async function load(source) {
  const input = source === undefined ? await packagedBytes() : source;
  const result = /** @type {WebAssembly.Instance | WebAssembly.WebAssemblyInstantiatedSource} */ (
    await WebAssembly.instantiate(input, {})
  );
  const instance = result instanceof WebAssembly.Instance ? result : result.instance;
  const e = /** @type {InterpExports} */ (instance.exports);
  /** @param {number} address @param {number} [limit] @returns {string} */
  const text = (address, limit) => {
    const bytes = new Uint8Array(e.memory.buffer, address, limit);
    const end = bytes.indexOf(0);
    return new TextDecoder().decode(end < 0 ? bytes : bytes.subarray(0, end));
  };
  const functionNames = Object.freeze(Array.from(
    { length: e.rm_interp_wasm_function_count() },
    (_, i) => text(e.rm_interp_wasm_function_name(i)),
  ));
  return {
    version: text(e.rm_interp_wasm_version()), exports: e, functionNames,
    f64: functions(e, functionNames, text, false),
    f32: functions(e, functionNames, text, true),
  };
}

// Concatenate without spreading input elements onto the JavaScript call stack.
/** @param {...Numbers} parts @returns {Float64Array} */
function pack(...parts) {
  const out = new Float64Array(parts.reduce((n, part) => n + part.length, 0));
  let offset = 0;
  for (const part of parts) { out.set(part, offset); offset += part.length; }
  return out;
}

/**
 * @param {InterpExports} e
 * @param {readonly string[]} names
 * @param {(address: number, limit?: number) => string} text
 * @param {boolean} single
 */
function functions(e, names, text, single) {
  /** @param {string} reason @returns {never} */
  const bad = (reason) => {
    throw new InterpError(STATUS.BAD_CALL, text(e.rm_interp_wasm_status_name(STATUS.BAD_CALL)), { reason });
  };
  /** @param {Extrapolate} [value] @returns {number} */
  const outside = (value = "error") => {
    if (value === "error" || value === 0) return 0;
    if (value === "endPiece" || value === 1) return 1;
    return bad("extrapolate must be error, endPiece, 0 or 1");
  };
  /** @param {Outside} [value] @returns {number} */
  const outside3 = (value = "error") => {
    const index = ["error", "edge", "extend"].indexOf(/** @type {string} */ (value));
    if (index >= 0) return index;
    if (value === 0 || value === 1 || value === 2) return value;
    return bad("outside must be error, edge, extend, 0, 1 or 2");
  };
  /** @param {Kernel} value @returns {number} */
  const kernelCode = (value) => {
    const index = ["thinPlate", "cubic", "gaussian", "multiquadric"].indexOf(/** @type {string} */ (value));
    if (index >= 0) return index;
    if (value === 0 || value === 1 || value === 2 || value === 3) return value;
    return bad("kernel must be thinPlate, cubic, gaussian, multiquadric or 0 to 3");
  };
  /** @param {ArrayLike<ArrayLike<number>>} axes @returns {void} */
  const checkAxes = (axes) => {
    if (!axes || typeof axes.length !== "number") bad("axes must be a list of lists");
  };
  /** @param {string} name ABI function name. @param {Numbers} args ABI arguments. @param {number} code Rule code. @returns {Float64Array} Owned results. */
  const call = (name, args, code = 0) => {
    const number = names.indexOf(name);
    if (number < 0) return bad("unknown function name");
    if (!Number.isInteger(args.length) || args.length < 0 || args.length > 16777216) {
      return bad("argument count must be an integer from 0 to 16777216");
    }
    const address = e.rm_interp_wasm_args(args.length);
    new Float64Array(e.memory.buffer, address, args.length).set(args);
    const status = single ? e.rm_interp_wasm_call_f32(number, code) : e.rm_interp_wasm_call(number, code);
    if (status !== STATUS.OK) {
      const ptr = e.rm_interp_wasm_error_ptr();
      const record = new DataView(e.memory.buffer, ptr, 128);
      const details = {
        expected: Number(record.getBigUint64(0, true)), found: Number(record.getBigUint64(8, true)),
        index: Number(record.getBigUint64(16, true)), input: text(ptr + 28, 20), reason: text(ptr + 48, 80),
      };
      const recordedStatus = record.getInt32(24, true);
      throw new InterpError(recordedStatus, text(e.rm_interp_wasm_status_name(recordedStatus)), details);
    }
    const length = e.rm_interp_wasm_result_len();
    const ptr = e.rm_interp_wasm_result_ptr();
    return new Float64Array(new Float64Array(e.memory.buffer, ptr, length));
  };
  return {
    call,
    /** @param {Numbers} x @param {number} minPoints @returns {void} */
    checkGrid(x, minPoints) { call("check_grid", pack([minPoints], x)); },
    /** @param {Numbers} v @returns {void} */
    checkValues(v) { call("check_values", v); },
    /** @param {Numbers} x @param {number} t @returns {number} */
    findInterval(x, t) { return call("find_interval", pack([t], x))[0]; },
    /** @param {Numbers} x @param {Numbers} y @param {number} t @param {Extrapolate} [extrapolate] @returns {{value: number, d1: number}} */
    linearEval(x, y, t, extrapolate) {
      const [value, d1] = call("linear_eval", pack([t, x.length], x, y), outside(extrapolate));
      return { value, d1 };
    },
    /** @param {Numbers} x @param {Numbers} y @param {number} a @param {number} b @param {Extrapolate} [extrapolate] @returns {number} */
    linearIntegral(x, y, a, b, extrapolate) {
      return call("linear_integral", pack([a, b, x.length], x, y), outside(extrapolate))[0];
    },
    /** @param {Numbers} x @param {Numbers} y @param {Numbers} d @param {number} t @param {Extrapolate} [extrapolate] @returns {{value: number, d1: number, d2: number}} */
    cubicEval(x, y, d, t, extrapolate) {
      const [value, d1, d2] = call("cubic_eval", pack([t, x.length], x, y, d), outside(extrapolate));
      return { value, d1, d2 };
    },
    /** @param {Numbers} x @param {Numbers} y @param {Numbers} d @param {number} a @param {number} b @param {Extrapolate} [extrapolate] @returns {number} */
    cubicIntegral(x, y, d, a, b, extrapolate) {
      return call("cubic_integral", pack([a, b, x.length], x, y, d), outside(extrapolate))[0];
    },
    /** @param {Numbers} x @param {Numbers} y @param {End} [end] @returns {Float64Array} */
    cubicSplineSlopes(x, y, end = "notAKnot") {
      let code, left = 0, right = 0;
      if (end === "notAKnot") code = 0;
      else if (end === "natural") code = 1;
      else if (end && (end.kind === "clamped" || end.kind === "secondDerivative") &&
               typeof end.left === "number" && typeof end.right === "number") {
        code = end.kind === "clamped" ? 2 : 3;
        ({ left, right } = end);
      } else return bad("invalid end condition");
      return call("cubic_spline_slopes", pack([left, right, x.length], x, y), code);
    },
    /** @param {Numbers} x @param {Numbers} y @returns {Float64Array} */
    periodicSplineSlopes(x, y) { return call("periodic_spline_slopes", pack([x.length], x, y)); },
    /** @param {Numbers} x @param {Numbers} y @returns {Float64Array} */
    pchipSlopes(x, y) { return call("pchip_slopes", pack([x.length], x, y)); },
    /** @param {Numbers} x @param {Numbers} y @returns {Float64Array} */
    akimaSlopes(x, y) { return call("akima_slopes", pack([x.length], x, y)); },
    /** @param {Numbers} x @param {Numbers} y @returns {Float64Array} */
    makimaSlopes(x, y) { return call("makima_slopes", pack([x.length], x, y)); },
    /** @param {Numbers} x @param {Numbers} y @param {Numbers} t @param {Extrapolate} [extrapolate] @returns {Float64Array} */
    linearValuesSorted(x, y, t, extrapolate) {
      return call("linear_values_sorted", pack([x.length], x, y, t), outside(extrapolate));
    },
    /** @param {Numbers} x @param {Numbers} y @param {Numbers} d @param {Numbers} t @param {Extrapolate} [extrapolate] @returns {Float64Array} */
    cubicValuesSorted(x, y, d, t, extrapolate) {
      return call("cubic_values_sorted", pack([x.length], x, y, d, t), outside(extrapolate));
    },
    /** @param {Numbers} x @param {Numbers} y @param {Numbers} z @param {number} px @param {number} py @param {Extrapolate} [extrapolate] @returns {{value: number, dx: number, dy: number}} */
    bilinear(x, y, z, px, py, extrapolate) {
      const [value, dx, dy] = call("bilinear", pack([px, py, x.length, y.length], x, y, z), outside(extrapolate));
      return { value, dx, dy };
    },
    /** @param {Numbers} x @param {Numbers} y @param {Numbers} z @returns {Float64Array} */
    bicubicSlopes(x, y, z) { return call("bicubic_slopes", pack([x.length, y.length], x, y, z)); },
    /** @param {Numbers} x @param {Numbers} y @param {Numbers} z @param {Numbers} slopes @param {number} px @param {number} py @param {Extrapolate} [extrapolate] @returns {{value: number, dx: number, dy: number}} */
    bicubic(x, y, z, slopes, px, py, extrapolate) {
      const [value, dx, dy] = call("bicubic", pack([px, py, x.length, y.length], x, y, z, slopes), outside(extrapolate));
      return { value, dx, dy };
    },
    /** @param {ArrayLike<Numbers>} axes @param {Numbers} z @param {Numbers} p @param {Outside} [outsideRule] @returns {number} */
    linearNd(axes, z, p, outsideRule) {
      checkAxes(axes);
      return call("linear_nd", pack([axes.length], Array.from(axes, (a) => a.length), p, ...Array.from(axes), z), outside3(outsideRule))[0];
    },
    /** @param {ArrayLike<Numbers>} axes @param {Numbers} z @param {Numbers} p @param {Outside} [outsideRule] @returns {{value: number, grad: Float64Array}} */
    linearNdGrad(axes, z, p, outsideRule) {
      checkAxes(axes);
      const r = call("linear_nd_grad", pack([axes.length], Array.from(axes, (a) => a.length), p, ...Array.from(axes), z), outside3(outsideRule));
      return { value: r[0], grad: r.slice(1) };
    },
    /** @param {ArrayLike<Numbers>} axes @param {Numbers} z @param {Numbers} p @param {Outside} [outsideRule] @returns {number} */
    nearestNd(axes, z, p, outsideRule) {
      checkAxes(axes);
      return call("nearest_nd", pack([axes.length], Array.from(axes, (a) => a.length), p, ...Array.from(axes), z), outside3(outsideRule))[0];
    },
    /** @param {Numbers} x @param {Numbers} y @param {Numbers} w @param {Numbers} z @param {Numbers} p @param {Outside} [outsideRule] @returns {{value: number, dx: number, dy: number, dw: number}} */
    linear3(x, y, w, z, p, outsideRule) {
      const [value, dx, dy, dw] = call("linear3", pack(p, [x.length, y.length, w.length], x, y, w, z), outside3(outsideRule));
      return { value, dx, dy, dw };
    },
    /** @param {Numbers} x @param {Numbers} y @param {Numbers} w @param {Numbers} z @returns {Float64Array} */
    tricubicSlopes(x, y, w, z) { return call("tricubic_slopes", pack([x.length, y.length, w.length], x, y, w, z)); },
    /** @param {Numbers} x @param {Numbers} y @param {Numbers} w @param {Numbers} z @param {Numbers} slopes @param {Numbers} p @param {Outside} [outsideRule] @returns {{value: number, dx: number, dy: number, dw: number}} */
    tricubic(x, y, w, z, slopes, p, outsideRule) {
      const [value, dx, dy, dw] = call("tricubic", pack(p, [x.length, y.length, w.length], x, y, w, z, slopes), outside3(outsideRule));
      return { value, dx, dy, dw };
    },
    /** @param {Kernel} kernel @param {number} dim @param {Numbers} pts @param {Numbers} y @param {number} [shape] @param {number} [smoothing] @returns {{condition: number, coef: Float64Array}} */
    rbfFit(kernel, dim, pts, y, shape = 1, smoothing = 0) {
      const r = call("rbf_fit", pack([dim, y.length, shape, smoothing], pts, y), kernelCode(kernel));
      return { condition: r[0], coef: r.slice(1) };
    },
    /** @param {Kernel} kernel @param {number} dim @param {Numbers} pts @param {Numbers} coef @param {Numbers} p @param {number} [shape] @returns {number} */
    rbfValue(kernel, dim, pts, coef, p, shape = 1) {
      return call("rbf_value", pack([dim, dim > 0 ? Math.floor(pts.length / dim) : 0, shape], p, pts, coef), kernelCode(kernel))[0];
    },
    /** @param {number} dim @param {Numbers} pts @param {Numbers} y @param {Numbers} p @param {number} [power] @returns {number} */
    idwValue(dim, pts, y, p, power = 2) {
      return call("idw_value", pack([dim, y.length, power], p, pts, y))[0];
    },
    /** @param {Numbers} t @param {number} k @param {number} x @returns {{span: number, values: Float64Array}} */
    bsplineBasis(t, k, x) {
      const r = call("bspline_basis", pack([k, x, t.length], t));
      return { span: r[0], values: r.subarray(1) };
    },
    /** @param {Numbers} t @param {number} k @param {number} x @param {number} order @returns {{span: number, values: Float64Array}} */
    bsplineBasisDerivs(t, k, x, order) {
      const r = call("bspline_basis_derivs", pack([k, x, order, t.length], t));
      return { span: r[0], values: r.subarray(1) };
    },
    /** @param {Numbers} t @param {Numbers} c @param {number} k @param {number} x @returns {number} */
    bsplineValue(t, c, k, x) { return call("bspline_value", pack([k, x, t.length], t, c))[0]; },
    /** @param {Numbers} t @param {Numbers} c @param {number} k @param {number} x @param {number} [order] @param {Extrapolate} [extrapolate] @returns {number} */
    bsplineDerivative(t, c, k, x, order = 1, extrapolate) {
      return call("bspline_derivative", pack([k, x, order, t.length], t, c), outside(extrapolate))[0];
    },
    /** @param {Numbers} t @param {Numbers} c @param {number} k @param {number} a @param {number} b @returns {number} */
    bsplineIntegral(t, c, k, a, b) { return call("bspline_integral", pack([k, a, b, t.length], t, c))[0]; },
    /** @param {Numbers} t @param {Numbers} c @param {number} k @param {number} x @returns {{t: Float64Array, c: Float64Array}} */
    bsplineInsertKnot(t, c, k, x) {
      const r = call("bspline_insert_knot", pack([k, x, t.length], t, c));
      return { t: r.slice(0, t.length + 1), c: r.slice(t.length + 1) };
    },
    /** @param {Numbers} t @param {Numbers} x @param {Numbers} y @param {number} k @returns {Float64Array} */
    bsplineInterpolateKnots(t, x, y, k) { return call("bspline_interpolate_knots", pack([k, t.length, x.length], t, x, y)); },
    /** @param {Numbers} x @param {Numbers} y @param {number} k @returns {{t: Float64Array, c: Float64Array}} */
    bsplineInterpolate(x, y, k) {
      const r = call("bspline_interpolate", pack([k, x.length], x, y));
      return { t: r.slice(0, x.length + k + 1), c: r.slice(x.length + k + 1) };
    },
    /** @param {Numbers} x @param {Numbers} y @param {number} k @param {BsplineEnd} [end] @returns {{t: Float64Array, c: Float64Array}} */
    bsplineInterpolateEnd(x, y, k, end = "notAKnot") {
      let code = 0, left = [], right = [];
      if (end === "natural") code = 1;
      else if (typeof end === "object" && end && end.kind === "clamped") ({ left, right } = end), code = 2;
      else if (end !== "notAKnot") return bad("invalid end condition");
      const r = call("bspline_interpolate_end", pack([k, x.length, left.length], x, y, left, right), code);
      const nc = code === 0 ? x.length : x.length + Math.max(k, 1) - 1;
      return { t: r.slice(0, r.length - nc), c: r.slice(r.length - nc) };
    },
    /** @param {Numbers} t @param {Numbers} x @param {Numbers} y @param {number} k @returns {Float64Array} */
    bsplineLeastSquares(t, x, y, k) { return call("bspline_least_squares", pack([k, t.length, x.length], t, x, y)); },
    /** @param {Numbers} x @param {Numbers} y @param {number} lambda @param {Numbers} [w] @returns {SmoothingFit} */
    smoothingSplineLambda(x, y, lambda, w = []) { return smooth(call("smoothing_spline_lambda", pack([lambda, x.length, w.length], x, y, w)), x.length); },
    /** @param {Numbers} x @param {Numbers} y @param {number} target @param {Numbers} [w] @returns {SmoothingFit} */
    smoothingSplineSse(x, y, target, w = []) { return smooth(call("smoothing_spline_sse", pack([target, x.length, w.length], x, y, w)), x.length); },
    /** @param {Numbers} x @param {Numbers} y @param {Numbers} [w] @returns {SmoothingFit} */
    smoothingSplineGcv(x, y, w = []) { return smooth(call("smoothing_spline_gcv", pack([x.length, w.length], x, y, w)), x.length); },
    /** @param {Numbers} x @param {number} d @returns {Float64Array} */
    floaterHormannWeights(x, d) { return call("floater_hormann_weights", pack([d, x.length], x)); },
    /** @param {Numbers} x @param {Numbers} y @param {Numbers} w @param {number} t @param {Extrapolate} [extrapolate] @returns {number} */
    barycentricRationalEval(x, y, w, t, extrapolate) {
      return call("barycentric_rational_eval", pack([t, x.length], x, y, w), outside(extrapolate))[0];
    },
    /** @param {Numbers} x @param {Numbers} y @param {Numbers} w @param {number} t @param {Extrapolate} [extrapolate] @returns {number} */
    barycentricRationalDerivative(x, y, w, t, extrapolate) {
      return call("barycentric_rational_derivative", pack([t, x.length], x, y, w), outside(extrapolate))[0];
    },
    /** @param {Numbers} x @param {Numbers} y @param {number} d @param {number} t @param {Extrapolate} [extrapolate] @returns {number} */
    floaterHormann(x, y, d, t, extrapolate) {
      return call("floater_hormann", pack([t, d, x.length], x, y), outside(extrapolate))[0];
    },
    /** @param {number} n @param {number} maxDegree @returns {number} */
    aaaWorkLen(n, maxDegree) { return call("aaa_work_len", [n, maxDegree])[0]; },
    /** @param {Numbers} z @param {Numbers} f @param {number} tolerance @param {number} maxDegree @returns {Float64Array} */
    aaaFit(z, f, tolerance, maxDegree) { return call("aaa_fit", pack([tolerance, maxDegree, z.length], z, f)); },
    /** @param {Numbers} fit @param {number} x @returns {number} */
    aaaEval(fit, x) { return call("aaa_eval", pack([x], fit))[0]; },
  };
}

/** @param {Float64Array} r @param {number} n @returns {SmoothingFit} */
function smooth(r, n) {
  return { fit: r.slice(0, n), slopes: r.slice(n, 2 * n), lambda: r[2 * n], edf: r[2 * n + 1], sse: r[2 * n + 2] };
}
