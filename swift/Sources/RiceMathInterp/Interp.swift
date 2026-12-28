// DO NOT EDIT: written by tools/gen_swift.py from capi/include/ricemath_interp.h.

import CRiceMathInterp

/// ricemath-interp C99 API. Status: 0 ok, 1 too_few_points, 2 not_increasing, 3 not_finite, 4 length_mismatch, 5 buffer_too_short, 6 invalid_input, 7 outside_grid, 8 out_of_range, 9 null_pointer, 10 panic, 11 unknown_error. Outside codes: 0 error, 1 evaluate the end piece. End codes: 0 not-a-knot, 1 natural, 2 clamped, 3 second derivative. End left/right are used only for codes 2 (slopes) and 3 (second derivatives). Status 0 writes out. Other statuses leave scalar and point outputs unwritten (two values for linear_eval; three for cubic_eval, bilinear and bicubic). Slopes and work arrays are unspecified after an error. A batch writes values before the bad point; later outputs are unwritten. Required null pointers return kind 9, even for zero counts. Linear calls ignore d, which may be null. Counts n, m, nx, ny determine every array length below; callers supply live, aligned storage of those lengths. Writable arrays must overlap no other array. Excessive counts or byte-length overflow return kind 6. A failure code is kind + 256 * (position + 1), where position is the zero-based C argument position, including output pointers; without an argument it is kind. Decode kind with rm_interp_error_kind(code), position with (code >> 8) - 1 (-1 means absent), and name with rm_interp_error_kind_name(code). Names x/y/d/n/extrapolate alias curve in curve calls; x/y/z/nx/ny alias grid in grid calls. In check_values, y aliases v. The core name p aliases px when px is nonfinite, otherwise py. Unmatched names have no position. out_of_range always has no position, as do outside_grid, panic and unknown_error. detail may be NULL. Otherwise it is aligned, writable, and overlaps no other argument (not checked). Each call writes the whole struct once, never reading it: all zero on success, error details on failure. Numeric fields are zero unless their RM_INTERP_DETAIL_* bit is set. field preserves the core field name before argument aliasing; field/reason are NUL-terminated UTF-8, zero-filled after text. Each thread or task uses its own struct for each call in progress. There is no stored error or mutable library state: decode a code on any thread. Callers must synchronize any arrays they share. Returned strings are static and must not be freed. Slope routines (f64): x/y/d length n; work lengths stated per call. x/y/d/work: n each.
public func cubicSplineSlopes(x: [Double], y: [Double], end: End = .notAKnot) throws -> [Double] {
    let arena = Arena()
    defer { arena.release() }
    let n = y.count
    guard x.count == n else { throw InterpError(kind: .lengthMismatch, field: "x") }
    guard y.count == n else { throw InterpError(kind: .lengthMismatch, field: "y") }
    let ptr_x = try arena.input(x)
    let ptr_y = try arena.input(y)
    let ptr_work: UnsafeMutablePointer<Double> = try arena.output(n)
    let ptr_d: UnsafeMutablePointer<Double> = try arena.output(n)
    var detail = rm_interp_error_detail()
    let code = rm_interp_cubic_spline_slopes(ptr_x, ptr_y, n, rm_interp_end(kind: end.kind.rawValue, left: (end.left), right: (end.right)), ptr_work, ptr_d, &detail)
    guard code == 0 else { throw InterpError(code: code, detail: detail) }
    return readArray(ptr_d, n)
}

/// x/y/d: n each; work: 2*n.
public func periodicSplineSlopes(x: [Double], y: [Double]) throws -> [Double] {
    let arena = Arena()
    defer { arena.release() }
    let n = y.count
    guard x.count == n else { throw InterpError(kind: .lengthMismatch, field: "x") }
    guard y.count == n else { throw InterpError(kind: .lengthMismatch, field: "y") }
    let ptr_x = try arena.input(x)
    let ptr_y = try arena.input(y)
    let ptr_work: UnsafeMutablePointer<Double> = try arena.output(2 &* n)
    let ptr_d: UnsafeMutablePointer<Double> = try arena.output(n)
    var detail = rm_interp_error_detail()
    let code = rm_interp_periodic_spline_slopes(ptr_x, ptr_y, n, ptr_work, ptr_d, &detail)
    guard code == 0 else { throw InterpError(code: code, detail: detail) }
    return readArray(ptr_d, n)
}

/// x/y/d: n each.
public func pchipSlopes(x: [Double], y: [Double]) throws -> [Double] {
    let arena = Arena()
    defer { arena.release() }
    let n = y.count
    guard x.count == n else { throw InterpError(kind: .lengthMismatch, field: "x") }
    guard y.count == n else { throw InterpError(kind: .lengthMismatch, field: "y") }
    let ptr_x = try arena.input(x)
    let ptr_y = try arena.input(y)
    let ptr_d: UnsafeMutablePointer<Double> = try arena.output(n)
    var detail = rm_interp_error_detail()
    let code = rm_interp_pchip_slopes(ptr_x, ptr_y, n, ptr_d, &detail)
    guard code == 0 else { throw InterpError(code: code, detail: detail) }
    return readArray(ptr_d, n)
}

/// x/y/d: n each.
public func akimaSlopes(x: [Double], y: [Double]) throws -> [Double] {
    let arena = Arena()
    defer { arena.release() }
    let n = y.count
    guard x.count == n else { throw InterpError(kind: .lengthMismatch, field: "x") }
    guard y.count == n else { throw InterpError(kind: .lengthMismatch, field: "y") }
    let ptr_x = try arena.input(x)
    let ptr_y = try arena.input(y)
    let ptr_d: UnsafeMutablePointer<Double> = try arena.output(n)
    var detail = rm_interp_error_detail()
    let code = rm_interp_akima_slopes(ptr_x, ptr_y, n, ptr_d, &detail)
    guard code == 0 else { throw InterpError(code: code, detail: detail) }
    return readArray(ptr_d, n)
}

/// x/y/d: n each.
public func makimaSlopes(x: [Double], y: [Double]) throws -> [Double] {
    let arena = Arena()
    defer { arena.release() }
    let n = y.count
    guard x.count == n else { throw InterpError(kind: .lengthMismatch, field: "x") }
    guard y.count == n else { throw InterpError(kind: .lengthMismatch, field: "y") }
    let ptr_x = try arena.input(x)
    let ptr_y = try arena.input(y)
    let ptr_d: UnsafeMutablePointer<Double> = try arena.output(n)
    var detail = rm_interp_error_detail()
    let code = rm_interp_makima_slopes(ptr_x, ptr_y, n, ptr_d, &detail)
    guard code == 0 else { throw InterpError(code: code, detail: detail) }
    return readArray(ptr_d, n)
}

/// Slope routines (f32). x/y/d/work: n each.
public func cubicSplineSlopes(x: [Float], y: [Float], end: End = .notAKnot) throws -> [Float] {
    let arena = Arena()
    defer { arena.release() }
    let n = y.count
    guard x.count == n else { throw InterpError(kind: .lengthMismatch, field: "x") }
    guard y.count == n else { throw InterpError(kind: .lengthMismatch, field: "y") }
    let ptr_x = try arena.input(x)
    let ptr_y = try arena.input(y)
    let ptr_work: UnsafeMutablePointer<Float> = try arena.output(n)
    let ptr_d: UnsafeMutablePointer<Float> = try arena.output(n)
    var detail = rm_interp_error_detail()
    let code = rm_interp_cubic_spline_slopes_f32(ptr_x, ptr_y, n, rm_interp_end_f32(kind: end.kind.rawValue, left: Float(end.left), right: Float(end.right)), ptr_work, ptr_d, &detail)
    guard code == 0 else { throw InterpError(code: code, detail: detail) }
    return readArray(ptr_d, n)
}

/// x/y/d: n each; work: 2*n.
public func periodicSplineSlopes(x: [Float], y: [Float]) throws -> [Float] {
    let arena = Arena()
    defer { arena.release() }
    let n = y.count
    guard x.count == n else { throw InterpError(kind: .lengthMismatch, field: "x") }
    guard y.count == n else { throw InterpError(kind: .lengthMismatch, field: "y") }
    let ptr_x = try arena.input(x)
    let ptr_y = try arena.input(y)
    let ptr_work: UnsafeMutablePointer<Float> = try arena.output(2 &* n)
    let ptr_d: UnsafeMutablePointer<Float> = try arena.output(n)
    var detail = rm_interp_error_detail()
    let code = rm_interp_periodic_spline_slopes_f32(ptr_x, ptr_y, n, ptr_work, ptr_d, &detail)
    guard code == 0 else { throw InterpError(code: code, detail: detail) }
    return readArray(ptr_d, n)
}

/// x/y/d: n each.
public func pchipSlopes(x: [Float], y: [Float]) throws -> [Float] {
    let arena = Arena()
    defer { arena.release() }
    let n = y.count
    guard x.count == n else { throw InterpError(kind: .lengthMismatch, field: "x") }
    guard y.count == n else { throw InterpError(kind: .lengthMismatch, field: "y") }
    let ptr_x = try arena.input(x)
    let ptr_y = try arena.input(y)
    let ptr_d: UnsafeMutablePointer<Float> = try arena.output(n)
    var detail = rm_interp_error_detail()
    let code = rm_interp_pchip_slopes_f32(ptr_x, ptr_y, n, ptr_d, &detail)
    guard code == 0 else { throw InterpError(code: code, detail: detail) }
    return readArray(ptr_d, n)
}

/// x/y/d: n each.
public func akimaSlopes(x: [Float], y: [Float]) throws -> [Float] {
    let arena = Arena()
    defer { arena.release() }
    let n = y.count
    guard x.count == n else { throw InterpError(kind: .lengthMismatch, field: "x") }
    guard y.count == n else { throw InterpError(kind: .lengthMismatch, field: "y") }
    let ptr_x = try arena.input(x)
    let ptr_y = try arena.input(y)
    let ptr_d: UnsafeMutablePointer<Float> = try arena.output(n)
    var detail = rm_interp_error_detail()
    let code = rm_interp_akima_slopes_f32(ptr_x, ptr_y, n, ptr_d, &detail)
    guard code == 0 else { throw InterpError(code: code, detail: detail) }
    return readArray(ptr_d, n)
}

/// x/y/d: n each.
public func makimaSlopes(x: [Float], y: [Float]) throws -> [Float] {
    let arena = Arena()
    defer { arena.release() }
    let n = y.count
    guard x.count == n else { throw InterpError(kind: .lengthMismatch, field: "x") }
    guard y.count == n else { throw InterpError(kind: .lengthMismatch, field: "y") }
    let ptr_x = try arena.input(x)
    let ptr_y = try arena.input(y)
    let ptr_d: UnsafeMutablePointer<Float> = try arena.output(n)
    var detail = rm_interp_error_detail()
    let code = rm_interp_makima_slopes_f32(ptr_x, ptr_y, n, ptr_d, &detail)
    guard code == 0 else { throw InterpError(code: code, detail: detail) }
    return readArray(ptr_d, n)
}

/// Grid checks (f64). x: n.
public func checkGrid(x: [Double], minPoints: Int) throws {
    let arena = Arena()
    defer { arena.release() }
    let n = x.count
    guard x.count == n else { throw InterpError(kind: .lengthMismatch, field: "x") }
    let ptr_x = try arena.input(x)
    var detail = rm_interp_error_detail()
    let code = rm_interp_check_grid(ptr_x, n, minPoints, &detail)
    guard code == 0 else { throw InterpError(code: code, detail: detail) }
}

/// v: n.
public func checkValues(v: [Double]) throws {
    let arena = Arena()
    defer { arena.release() }
    let n = v.count
    guard v.count == n else { throw InterpError(kind: .lengthMismatch, field: "v") }
    let ptr_v = try arena.input(v)
    var detail = rm_interp_error_detail()
    let code = rm_interp_check_values(ptr_v, n, &detail)
    guard code == 0 else { throw InterpError(code: code, detail: detail) }
}

/// x: n; out: one interval index.
public func findInterval(x: [Double], t: Double) throws -> Int {
    let arena = Arena()
    defer { arena.release() }
    let n = x.count
    guard x.count == n else { throw InterpError(kind: .lengthMismatch, field: "x") }
    let ptr_x = try arena.input(x)
    let ptr_out: UnsafeMutablePointer<Int> = try arena.output(1)
    var detail = rm_interp_error_detail()
    let code = rm_interp_find_interval(ptr_x, n, t, ptr_out, &detail)
    guard code == 0 else { throw InterpError(code: code, detail: detail) }
    return ptr_out.pointee
}

/// Curves (f64). curve.x/y: n each; d ignored; out: 2 (value, derivative).
public func linearEval(x: [Double], y: [Double], extrapolate: Extrapolate = .error, t: Double) throws -> Eval2<Double> {
    let arena = Arena()
    defer { arena.release() }
    let n = x.count
    guard y.count == n else { throw InterpError(kind: .lengthMismatch, field: "y") }
    let ptr_x = try arena.input(x)
    let ptr_y = try arena.input(y)
    var curve = rm_interp_curve(x: ptr_x, y: ptr_y, d: nil, n: n, extrapolate: extrapolate.rawValue)
    let ptr_out: UnsafeMutablePointer<Double> = try arena.output(2)
    var detail = rm_interp_error_detail()
    let code = rm_interp_linear_eval(&curve, t, ptr_out, &detail)
    guard code == 0 else { throw InterpError(code: code, detail: detail) }
    let v_out = readArray(ptr_out, 2)
    return Eval2(value: v_out[0], derivative: v_out[1])
}

/// curve.x/y: n each; d ignored; out: 1.
public func linearIntegral(x: [Double], y: [Double], extrapolate: Extrapolate = .error, a: Double, b: Double) throws -> Double {
    let arena = Arena()
    defer { arena.release() }
    let n = x.count
    guard y.count == n else { throw InterpError(kind: .lengthMismatch, field: "y") }
    let ptr_x = try arena.input(x)
    let ptr_y = try arena.input(y)
    var curve = rm_interp_curve(x: ptr_x, y: ptr_y, d: nil, n: n, extrapolate: extrapolate.rawValue)
    let ptr_out: UnsafeMutablePointer<Double> = try arena.output(1)
    var detail = rm_interp_error_detail()
    let code = rm_interp_linear_integral(&curve, a, b, ptr_out, &detail)
    guard code == 0 else { throw InterpError(code: code, detail: detail) }
    return ptr_out.pointee
}

/// curve.x/y/d: n each; out: 3 (value, first and second derivatives).
public func cubicEval(x: [Double], y: [Double], d: [Double], extrapolate: Extrapolate = .error, t: Double) throws -> Eval3<Double> {
    let arena = Arena()
    defer { arena.release() }
    let n = x.count
    guard y.count == n else { throw InterpError(kind: .lengthMismatch, field: "y") }
    guard d.count == n else { throw InterpError(kind: .lengthMismatch, field: "d") }
    let ptr_x = try arena.input(x)
    let ptr_y = try arena.input(y)
    let ptr_d = try arena.input(d)
    var curve = rm_interp_curve(x: ptr_x, y: ptr_y, d: ptr_d, n: n, extrapolate: extrapolate.rawValue)
    let ptr_out: UnsafeMutablePointer<Double> = try arena.output(3)
    var detail = rm_interp_error_detail()
    let code = rm_interp_cubic_eval(&curve, t, ptr_out, &detail)
    guard code == 0 else { throw InterpError(code: code, detail: detail) }
    let v_out = readArray(ptr_out, 3)
    return Eval3(value: v_out[0], derivative: v_out[1], secondDerivative: v_out[2])
}

/// curve.x/y/d: n each; out: 1.
public func cubicIntegral(x: [Double], y: [Double], d: [Double], extrapolate: Extrapolate = .error, a: Double, b: Double) throws -> Double {
    let arena = Arena()
    defer { arena.release() }
    let n = x.count
    guard y.count == n else { throw InterpError(kind: .lengthMismatch, field: "y") }
    guard d.count == n else { throw InterpError(kind: .lengthMismatch, field: "d") }
    let ptr_x = try arena.input(x)
    let ptr_y = try arena.input(y)
    let ptr_d = try arena.input(d)
    var curve = rm_interp_curve(x: ptr_x, y: ptr_y, d: ptr_d, n: n, extrapolate: extrapolate.rawValue)
    let ptr_out: UnsafeMutablePointer<Double> = try arena.output(1)
    var detail = rm_interp_error_detail()
    let code = rm_interp_cubic_integral(&curve, a, b, ptr_out, &detail)
    guard code == 0 else { throw InterpError(code: code, detail: detail) }
    return ptr_out.pointee
}

/// Grid checks (f32). x: n.
public func checkGrid(x: [Float], minPoints: Int) throws {
    let arena = Arena()
    defer { arena.release() }
    let n = x.count
    guard x.count == n else { throw InterpError(kind: .lengthMismatch, field: "x") }
    let ptr_x = try arena.input(x)
    var detail = rm_interp_error_detail()
    let code = rm_interp_check_grid_f32(ptr_x, n, minPoints, &detail)
    guard code == 0 else { throw InterpError(code: code, detail: detail) }
}

/// v: n.
public func checkValues(v: [Float]) throws {
    let arena = Arena()
    defer { arena.release() }
    let n = v.count
    guard v.count == n else { throw InterpError(kind: .lengthMismatch, field: "v") }
    let ptr_v = try arena.input(v)
    var detail = rm_interp_error_detail()
    let code = rm_interp_check_values_f32(ptr_v, n, &detail)
    guard code == 0 else { throw InterpError(code: code, detail: detail) }
}

/// x: n; out: one interval index.
public func findInterval(x: [Float], t: Float) throws -> Int {
    let arena = Arena()
    defer { arena.release() }
    let n = x.count
    guard x.count == n else { throw InterpError(kind: .lengthMismatch, field: "x") }
    let ptr_x = try arena.input(x)
    let ptr_out: UnsafeMutablePointer<Int> = try arena.output(1)
    var detail = rm_interp_error_detail()
    let code = rm_interp_find_interval_f32(ptr_x, n, t, ptr_out, &detail)
    guard code == 0 else { throw InterpError(code: code, detail: detail) }
    return ptr_out.pointee
}

/// Curves (f32). curve.x/y: n each; d ignored; out: 2 (value, derivative).
public func linearEval(x: [Float], y: [Float], extrapolate: Extrapolate = .error, t: Float) throws -> Eval2<Float> {
    let arena = Arena()
    defer { arena.release() }
    let n = x.count
    guard y.count == n else { throw InterpError(kind: .lengthMismatch, field: "y") }
    let ptr_x = try arena.input(x)
    let ptr_y = try arena.input(y)
    var curve = rm_interp_curve_f32(x: ptr_x, y: ptr_y, d: nil, n: n, extrapolate: extrapolate.rawValue)
    let ptr_out: UnsafeMutablePointer<Float> = try arena.output(2)
    var detail = rm_interp_error_detail()
    let code = rm_interp_linear_eval_f32(&curve, t, ptr_out, &detail)
    guard code == 0 else { throw InterpError(code: code, detail: detail) }
    let v_out = readArray(ptr_out, 2)
    return Eval2(value: v_out[0], derivative: v_out[1])
}

/// curve.x/y: n each; d ignored; out: 1.
public func linearIntegral(x: [Float], y: [Float], extrapolate: Extrapolate = .error, a: Float, b: Float) throws -> Float {
    let arena = Arena()
    defer { arena.release() }
    let n = x.count
    guard y.count == n else { throw InterpError(kind: .lengthMismatch, field: "y") }
    let ptr_x = try arena.input(x)
    let ptr_y = try arena.input(y)
    var curve = rm_interp_curve_f32(x: ptr_x, y: ptr_y, d: nil, n: n, extrapolate: extrapolate.rawValue)
    let ptr_out: UnsafeMutablePointer<Float> = try arena.output(1)
    var detail = rm_interp_error_detail()
    let code = rm_interp_linear_integral_f32(&curve, a, b, ptr_out, &detail)
    guard code == 0 else { throw InterpError(code: code, detail: detail) }
    return ptr_out.pointee
}

/// curve.x/y/d: n each; out: 3 (value, first and second derivatives).
public func cubicEval(x: [Float], y: [Float], d: [Float], extrapolate: Extrapolate = .error, t: Float) throws -> Eval3<Float> {
    let arena = Arena()
    defer { arena.release() }
    let n = x.count
    guard y.count == n else { throw InterpError(kind: .lengthMismatch, field: "y") }
    guard d.count == n else { throw InterpError(kind: .lengthMismatch, field: "d") }
    let ptr_x = try arena.input(x)
    let ptr_y = try arena.input(y)
    let ptr_d = try arena.input(d)
    var curve = rm_interp_curve_f32(x: ptr_x, y: ptr_y, d: ptr_d, n: n, extrapolate: extrapolate.rawValue)
    let ptr_out: UnsafeMutablePointer<Float> = try arena.output(3)
    var detail = rm_interp_error_detail()
    let code = rm_interp_cubic_eval_f32(&curve, t, ptr_out, &detail)
    guard code == 0 else { throw InterpError(code: code, detail: detail) }
    let v_out = readArray(ptr_out, 3)
    return Eval3(value: v_out[0], derivative: v_out[1], secondDerivative: v_out[2])
}

/// curve.x/y/d: n each; out: 1.
public func cubicIntegral(x: [Float], y: [Float], d: [Float], extrapolate: Extrapolate = .error, a: Float, b: Float) throws -> Float {
    let arena = Arena()
    defer { arena.release() }
    let n = x.count
    guard y.count == n else { throw InterpError(kind: .lengthMismatch, field: "y") }
    guard d.count == n else { throw InterpError(kind: .lengthMismatch, field: "d") }
    let ptr_x = try arena.input(x)
    let ptr_y = try arena.input(y)
    let ptr_d = try arena.input(d)
    var curve = rm_interp_curve_f32(x: ptr_x, y: ptr_y, d: ptr_d, n: n, extrapolate: extrapolate.rawValue)
    let ptr_out: UnsafeMutablePointer<Float> = try arena.output(1)
    var detail = rm_interp_error_detail()
    let code = rm_interp_cubic_integral_f32(&curve, a, b, ptr_out, &detail)
    guard code == 0 else { throw InterpError(code: code, detail: detail) }
    return ptr_out.pointee
}

/// Error decoding and names; strings are static.
public func errorKind(code: Int32) -> Int32 {
    rm_interp_error_kind(code)
}

/// 
public func errorKindName(code: Int32) -> String {
    String(cString: rm_interp_error_kind_name(code))
}

/// 
public func statusName(status: Int32) -> String {
    String(cString: rm_interp_status_name(status))
}

/// 
public func version() -> String {
    String(cString: rm_interp_version())
}

/// Batch (f64). curve.x/y: n each; d ignored; t/out: m each; t must be sorted.
public func linearValuesSorted(x: [Double], y: [Double], extrapolate: Extrapolate = .error, t: [Double]) throws -> [Double] {
    let arena = Arena()
    defer { arena.release() }
    let n = x.count
    let m = t.count
    guard y.count == n else { throw InterpError(kind: .lengthMismatch, field: "y") }
    guard t.count == m else { throw InterpError(kind: .lengthMismatch, field: "t") }
    let ptr_x = try arena.input(x)
    let ptr_y = try arena.input(y)
    var curve = rm_interp_curve(x: ptr_x, y: ptr_y, d: nil, n: n, extrapolate: extrapolate.rawValue)
    let ptr_t = try arena.input(t)
    let ptr_out: UnsafeMutablePointer<Double> = try arena.output(m)
    var detail = rm_interp_error_detail()
    let code = rm_interp_linear_values_sorted(&curve, ptr_t, m, ptr_out, &detail)
    guard code == 0 else { throw InterpError(code: code, detail: detail) }
    return readArray(ptr_out, m)
}

/// curve.x/y/d: n each; t/out: m each; t must be sorted.
public func cubicValuesSorted(x: [Double], y: [Double], d: [Double], extrapolate: Extrapolate = .error, t: [Double]) throws -> [Double] {
    let arena = Arena()
    defer { arena.release() }
    let n = x.count
    let m = t.count
    guard y.count == n else { throw InterpError(kind: .lengthMismatch, field: "y") }
    guard d.count == n else { throw InterpError(kind: .lengthMismatch, field: "d") }
    guard t.count == m else { throw InterpError(kind: .lengthMismatch, field: "t") }
    let ptr_x = try arena.input(x)
    let ptr_y = try arena.input(y)
    let ptr_d = try arena.input(d)
    var curve = rm_interp_curve(x: ptr_x, y: ptr_y, d: ptr_d, n: n, extrapolate: extrapolate.rawValue)
    let ptr_t = try arena.input(t)
    let ptr_out: UnsafeMutablePointer<Double> = try arena.output(m)
    var detail = rm_interp_error_detail()
    let code = rm_interp_cubic_values_sorted(&curve, ptr_t, m, ptr_out, &detail)
    guard code == 0 else { throw InterpError(code: code, detail: detail) }
    return readArray(ptr_out, m)
}

/// 2-D grids (f64): z[i*ny+j] corresponds to (x[i], y[j]). grid.x: nx; grid.y: ny; grid.z: nx*ny; out: 3 (value, dz/dx, dz/dy).
public func bilinear(x: [Double], y: [Double], z: [Double], px: Double, py: Double, extrapolate: Extrapolate = .error) throws -> Surface<Double> {
    let arena = Arena()
    defer { arena.release() }
    let nx = x.count
    let ny = y.count
    guard z.count == nx &* ny else { throw InterpError(kind: .lengthMismatch, field: "z") }
    let ptr_x = try arena.input(x)
    let ptr_y = try arena.input(y)
    let ptr_z = try arena.input(z)
    var grid = rm_interp_grid2(x: ptr_x, nx: nx, y: ptr_y, ny: ny, z: ptr_z)
    let ptr_out: UnsafeMutablePointer<Double> = try arena.output(3)
    var detail = rm_interp_error_detail()
    let code = rm_interp_bilinear(&grid, px, py, extrapolate.rawValue, ptr_out, &detail)
    guard code == 0 else { throw InterpError(code: code, detail: detail) }
    let v_out = readArray(ptr_out, 3)
    return Surface(value: v_out[0], dx: v_out[1], dy: v_out[2])
}

/// grid.x: nx; grid.y: ny; grid.z: nx*ny; work: 3*max(nx,ny); slopes: 3*nx*ny (zx,zy,zxy blocks).
public func bicubicSlopes(x: [Double], y: [Double], z: [Double]) throws -> [Double] {
    let arena = Arena()
    defer { arena.release() }
    let nx = x.count
    let ny = y.count
    guard z.count == nx &* ny else { throw InterpError(kind: .lengthMismatch, field: "z") }
    let ptr_x = try arena.input(x)
    let ptr_y = try arena.input(y)
    let ptr_z = try arena.input(z)
    var grid = rm_interp_grid2(x: ptr_x, nx: nx, y: ptr_y, ny: ny, z: ptr_z)
    let ptr_work: UnsafeMutablePointer<Double> = try arena.output(3 &* max(nx, ny))
    let ptr_slopes: UnsafeMutablePointer<Double> = try arena.output(3 &* nx &* ny)
    var detail = rm_interp_error_detail()
    let code = rm_interp_bicubic_slopes(&grid, ptr_work, ptr_slopes, &detail)
    guard code == 0 else { throw InterpError(code: code, detail: detail) }
    return readArray(ptr_slopes, 3 &* nx &* ny)
}

/// grid.x: nx; grid.y: ny; grid.z: nx*ny; slopes: 3*nx*ny (zx,zy,zxy blocks); out: 3 (value, dz/dx, dz/dy).
public func bicubic(x: [Double], y: [Double], z: [Double], slopes: [Double], px: Double, py: Double, extrapolate: Extrapolate = .error) throws -> Surface<Double> {
    let arena = Arena()
    defer { arena.release() }
    let nx = x.count
    let ny = y.count
    guard z.count == nx &* ny else { throw InterpError(kind: .lengthMismatch, field: "z") }
    guard slopes.count == 3 &* nx &* ny else { throw InterpError(kind: .lengthMismatch, field: "slopes") }
    let ptr_x = try arena.input(x)
    let ptr_y = try arena.input(y)
    let ptr_z = try arena.input(z)
    var grid = rm_interp_grid2(x: ptr_x, nx: nx, y: ptr_y, ny: ny, z: ptr_z)
    let ptr_slopes = try arena.input(slopes)
    let ptr_out: UnsafeMutablePointer<Double> = try arena.output(3)
    var detail = rm_interp_error_detail()
    let code = rm_interp_bicubic(&grid, ptr_slopes, px, py, extrapolate.rawValue, ptr_out, &detail)
    guard code == 0 else { throw InterpError(code: code, detail: detail) }
    let v_out = readArray(ptr_out, 3)
    return Surface(value: v_out[0], dx: v_out[1], dy: v_out[2])
}

/// Batch (f32). curve.x/y: n each; d ignored; t/out: m each; t must be sorted.
public func linearValuesSorted(x: [Float], y: [Float], extrapolate: Extrapolate = .error, t: [Float]) throws -> [Float] {
    let arena = Arena()
    defer { arena.release() }
    let n = x.count
    let m = t.count
    guard y.count == n else { throw InterpError(kind: .lengthMismatch, field: "y") }
    guard t.count == m else { throw InterpError(kind: .lengthMismatch, field: "t") }
    let ptr_x = try arena.input(x)
    let ptr_y = try arena.input(y)
    var curve = rm_interp_curve_f32(x: ptr_x, y: ptr_y, d: nil, n: n, extrapolate: extrapolate.rawValue)
    let ptr_t = try arena.input(t)
    let ptr_out: UnsafeMutablePointer<Float> = try arena.output(m)
    var detail = rm_interp_error_detail()
    let code = rm_interp_linear_values_sorted_f32(&curve, ptr_t, m, ptr_out, &detail)
    guard code == 0 else { throw InterpError(code: code, detail: detail) }
    return readArray(ptr_out, m)
}

/// curve.x/y/d: n each; t/out: m each; t must be sorted.
public func cubicValuesSorted(x: [Float], y: [Float], d: [Float], extrapolate: Extrapolate = .error, t: [Float]) throws -> [Float] {
    let arena = Arena()
    defer { arena.release() }
    let n = x.count
    let m = t.count
    guard y.count == n else { throw InterpError(kind: .lengthMismatch, field: "y") }
    guard d.count == n else { throw InterpError(kind: .lengthMismatch, field: "d") }
    guard t.count == m else { throw InterpError(kind: .lengthMismatch, field: "t") }
    let ptr_x = try arena.input(x)
    let ptr_y = try arena.input(y)
    let ptr_d = try arena.input(d)
    var curve = rm_interp_curve_f32(x: ptr_x, y: ptr_y, d: ptr_d, n: n, extrapolate: extrapolate.rawValue)
    let ptr_t = try arena.input(t)
    let ptr_out: UnsafeMutablePointer<Float> = try arena.output(m)
    var detail = rm_interp_error_detail()
    let code = rm_interp_cubic_values_sorted_f32(&curve, ptr_t, m, ptr_out, &detail)
    guard code == 0 else { throw InterpError(code: code, detail: detail) }
    return readArray(ptr_out, m)
}

/// 2-D grids (f32): z[i*ny+j] corresponds to (x[i], y[j]). grid.x: nx; grid.y: ny; grid.z: nx*ny; out: 3 (value, dz/dx, dz/dy).
public func bilinear(x: [Float], y: [Float], z: [Float], px: Float, py: Float, extrapolate: Extrapolate = .error) throws -> Surface<Float> {
    let arena = Arena()
    defer { arena.release() }
    let nx = x.count
    let ny = y.count
    guard z.count == nx &* ny else { throw InterpError(kind: .lengthMismatch, field: "z") }
    let ptr_x = try arena.input(x)
    let ptr_y = try arena.input(y)
    let ptr_z = try arena.input(z)
    var grid = rm_interp_grid2_f32(x: ptr_x, nx: nx, y: ptr_y, ny: ny, z: ptr_z)
    let ptr_out: UnsafeMutablePointer<Float> = try arena.output(3)
    var detail = rm_interp_error_detail()
    let code = rm_interp_bilinear_f32(&grid, px, py, extrapolate.rawValue, ptr_out, &detail)
    guard code == 0 else { throw InterpError(code: code, detail: detail) }
    let v_out = readArray(ptr_out, 3)
    return Surface(value: v_out[0], dx: v_out[1], dy: v_out[2])
}

/// grid.x: nx; grid.y: ny; grid.z: nx*ny; work: 3*max(nx,ny); slopes: 3*nx*ny (zx,zy,zxy blocks).
public func bicubicSlopes(x: [Float], y: [Float], z: [Float]) throws -> [Float] {
    let arena = Arena()
    defer { arena.release() }
    let nx = x.count
    let ny = y.count
    guard z.count == nx &* ny else { throw InterpError(kind: .lengthMismatch, field: "z") }
    let ptr_x = try arena.input(x)
    let ptr_y = try arena.input(y)
    let ptr_z = try arena.input(z)
    var grid = rm_interp_grid2_f32(x: ptr_x, nx: nx, y: ptr_y, ny: ny, z: ptr_z)
    let ptr_work: UnsafeMutablePointer<Float> = try arena.output(3 &* max(nx, ny))
    let ptr_slopes: UnsafeMutablePointer<Float> = try arena.output(3 &* nx &* ny)
    var detail = rm_interp_error_detail()
    let code = rm_interp_bicubic_slopes_f32(&grid, ptr_work, ptr_slopes, &detail)
    guard code == 0 else { throw InterpError(code: code, detail: detail) }
    return readArray(ptr_slopes, 3 &* nx &* ny)
}

/// grid.x: nx; grid.y: ny; grid.z: nx*ny; slopes: 3*nx*ny (zx,zy,zxy blocks); out: 3 (value, dz/dx, dz/dy).
public func bicubic(x: [Float], y: [Float], z: [Float], slopes: [Float], px: Float, py: Float, extrapolate: Extrapolate = .error) throws -> Surface<Float> {
    let arena = Arena()
    defer { arena.release() }
    let nx = x.count
    let ny = y.count
    guard z.count == nx &* ny else { throw InterpError(kind: .lengthMismatch, field: "z") }
    guard slopes.count == 3 &* nx &* ny else { throw InterpError(kind: .lengthMismatch, field: "slopes") }
    let ptr_x = try arena.input(x)
    let ptr_y = try arena.input(y)
    let ptr_z = try arena.input(z)
    var grid = rm_interp_grid2_f32(x: ptr_x, nx: nx, y: ptr_y, ny: ny, z: ptr_z)
    let ptr_slopes = try arena.input(slopes)
    let ptr_out: UnsafeMutablePointer<Float> = try arena.output(3)
    var detail = rm_interp_error_detail()
    let code = rm_interp_bicubic_f32(&grid, ptr_slopes, px, py, extrapolate.rawValue, ptr_out, &detail)
    guard code == 0 else { throw InterpError(code: code, detail: detail) }
    let v_out = readArray(ptr_out, 3)
    return Surface(value: v_out[0], dx: v_out[1], dy: v_out[2])
}

/// Work lengths (no status).
public func bsplineWorkLen(nCoef: Int, k: Int) -> Int? {
    let v = rm_interp_bspline_work_len(nCoef, k)
    return v < 0 ? nil : v
}

/// 
public func smoothingSplineWorkLen(n: Int) -> Int? {
    let v = rm_interp_smoothing_spline_work_len(n)
    return v < 0 ? nil : v
}

/// B-splines (double): every array has its own length. Status 0 writes the outputs. out: nout >= k+1; *span gets the span index.
public func bsplineBasis(t: [Double], k: Int, x: Double) throws -> BsplineBasisResult<Double> {
    let arena = Arena()
    defer { arena.release() }
    let nt = t.count
    let nout = k &+ 1
    guard t.count == nt else { throw InterpError(kind: .lengthMismatch, field: "t") }
    let ptr_t = try arena.input(t)
    let ptr_out: UnsafeMutablePointer<Double> = try arena.output(nout)
    let ptr_span: UnsafeMutablePointer<Int> = try arena.output(1)
    var detail = rm_interp_error_detail()
    let code = rm_interp_bspline_basis(ptr_t, nt, k, x, ptr_out, nout, ptr_span, &detail)
    guard code == 0 else { throw InterpError(code: code, detail: detail) }
    return BsplineBasisResult(values: readArray(ptr_out, nout), span: ptr_span.pointee)
}

/// out: nout >= (order+1)*(k+1), rows by derivative order.
public func bsplineBasisDerivs(t: [Double], k: Int, x: Double, order: Int) throws -> BsplineBasisDerivsResult<Double> {
    let arena = Arena()
    defer { arena.release() }
    let nt = t.count
    let nout = (order &+ 1) &* (k &+ 1)
    guard t.count == nt else { throw InterpError(kind: .lengthMismatch, field: "t") }
    let ptr_t = try arena.input(t)
    let ptr_out: UnsafeMutablePointer<Double> = try arena.output(nout)
    let ptr_span: UnsafeMutablePointer<Int> = try arena.output(1)
    var detail = rm_interp_error_detail()
    let code = rm_interp_bspline_basis_derivs(ptr_t, nt, k, x, order, ptr_out, nout, ptr_span, &detail)
    guard code == 0 else { throw InterpError(code: code, detail: detail) }
    return BsplineBasisDerivsResult(values: readArray(ptr_out, nout), span: ptr_span.pointee)
}

/// t: nt knots; c: nc = nt-k-1 coefficients; out: 1.
public func bsplineValue(t: [Double], c: [Double], k: Int, x: Double) throws -> Double {
    let arena = Arena()
    defer { arena.release() }
    let nt = t.count
    let nc = c.count
    guard t.count == nt else { throw InterpError(kind: .lengthMismatch, field: "t") }
    guard c.count == nc else { throw InterpError(kind: .lengthMismatch, field: "c") }
    let ptr_t = try arena.input(t)
    let ptr_c = try arena.input(c)
    let ptr_out: UnsafeMutablePointer<Double> = try arena.output(1)
    var detail = rm_interp_error_detail()
    let code = rm_interp_bspline_value(ptr_t, nt, ptr_c, nc, k, x, ptr_out, &detail)
    guard code == 0 else { throw InterpError(code: code, detail: detail) }
    return ptr_out.pointee
}

/// extrapolate: 0 error, 1 end piece; out: 1.
public func bsplineDerivative(t: [Double], c: [Double], k: Int, x: Double, order: Int, extrapolate: Extrapolate = .error) throws -> Double {
    let arena = Arena()
    defer { arena.release() }
    let nt = t.count
    let nc = c.count
    guard t.count == nt else { throw InterpError(kind: .lengthMismatch, field: "t") }
    guard c.count == nc else { throw InterpError(kind: .lengthMismatch, field: "c") }
    let ptr_t = try arena.input(t)
    let ptr_c = try arena.input(c)
    let ptr_out: UnsafeMutablePointer<Double> = try arena.output(1)
    var detail = rm_interp_error_detail()
    let code = rm_interp_bspline_derivative(ptr_t, nt, ptr_c, nc, k, x, order, extrapolate.rawValue, ptr_out, &detail)
    guard code == 0 else { throw InterpError(code: code, detail: detail) }
    return ptr_out.pointee
}

/// out: 1.
public func bsplineIntegral(t: [Double], c: [Double], k: Int, a: Double, b: Double) throws -> Double {
    let arena = Arena()
    defer { arena.release() }
    let nt = t.count
    let nc = c.count
    guard t.count == nt else { throw InterpError(kind: .lengthMismatch, field: "t") }
    guard c.count == nc else { throw InterpError(kind: .lengthMismatch, field: "c") }
    let ptr_t = try arena.input(t)
    let ptr_c = try arena.input(c)
    let ptr_out: UnsafeMutablePointer<Double> = try arena.output(1)
    var detail = rm_interp_error_detail()
    let code = rm_interp_bspline_integral(ptr_t, nt, ptr_c, nc, k, a, b, ptr_out, &detail)
    guard code == 0 else { throw InterpError(code: code, detail: detail) }
    return ptr_out.pointee
}

/// t_out: nt+1; c_out: nc+1.
public func bsplineInsertKnot(t: [Double], c: [Double], k: Int, x: Double) throws -> BsplineInsertKnotResult<Double> {
    let arena = Arena()
    defer { arena.release() }
    let nt = t.count
    let nc = c.count
    let ntOut = nt &+ 1
    let ncOut = nc &+ 1
    guard t.count == nt else { throw InterpError(kind: .lengthMismatch, field: "t") }
    guard c.count == nc else { throw InterpError(kind: .lengthMismatch, field: "c") }
    let ptr_t = try arena.input(t)
    let ptr_c = try arena.input(c)
    let ptr_tOut: UnsafeMutablePointer<Double> = try arena.output(ntOut)
    let ptr_cOut: UnsafeMutablePointer<Double> = try arena.output(ncOut)
    var detail = rm_interp_error_detail()
    let code = rm_interp_bspline_insert_knot(ptr_t, nt, ptr_c, nc, k, x, ptr_tOut, ntOut, ptr_cOut, ncOut, &detail)
    guard code == 0 else { throw InterpError(code: code, detail: detail) }
    return BsplineInsertKnotResult(tOut: readArray(ptr_tOut, ntOut), cOut: readArray(ptr_cOut, ncOut))
}

/// x/y: n; c: nc = nt-k-1; work: nwork >= rm_interp_bspline_work_len(nc, k).
public func bsplineInterpolateKnots(t: [Double], x: [Double], y: [Double], k: Int) throws -> [Double] {
    let arena = Arena()
    defer { arena.release() }
    let nt = t.count
    let n = y.count
    let nc = max(nt &- k &- 1, 0)
    let nwork = Int(rm_interp_bspline_work_len(nc, k))
    guard t.count == nt else { throw InterpError(kind: .lengthMismatch, field: "t") }
    guard x.count == n else { throw InterpError(kind: .lengthMismatch, field: "x") }
    guard y.count == n else { throw InterpError(kind: .lengthMismatch, field: "y") }
    let ptr_t = try arena.input(t)
    let ptr_x = try arena.input(x)
    let ptr_y = try arena.input(y)
    let ptr_c: UnsafeMutablePointer<Double> = try arena.output(nc)
    let ptr_work: UnsafeMutablePointer<Double> = try arena.output(nwork)
    var detail = rm_interp_error_detail()
    let code = rm_interp_bspline_interpolate_knots(ptr_t, nt, ptr_x, ptr_y, n, k, ptr_c, nc, ptr_work, nwork, &detail)
    guard code == 0 else { throw InterpError(code: code, detail: detail) }
    return readArray(ptr_c, nc)
}

/// x/y: n; t: n+k+1; c: n; work: nwork >= rm_interp_bspline_work_len(n, k).
public func bsplineInterpolate(x: [Double], y: [Double], k: Int) throws -> BsplineInterpolateResult<Double> {
    let arena = Arena()
    defer { arena.release() }
    let n = y.count
    let nt = n &+ k &+ 1
    let nc = n
    let nwork = Int(rm_interp_bspline_work_len(n, k))
    guard x.count == n else { throw InterpError(kind: .lengthMismatch, field: "x") }
    guard y.count == n else { throw InterpError(kind: .lengthMismatch, field: "y") }
    let ptr_x = try arena.input(x)
    let ptr_y = try arena.input(y)
    let ptr_t: UnsafeMutablePointer<Double> = try arena.output(nt)
    let ptr_c: UnsafeMutablePointer<Double> = try arena.output(nc)
    let ptr_work: UnsafeMutablePointer<Double> = try arena.output(nwork)
    var detail = rm_interp_error_detail()
    let code = rm_interp_bspline_interpolate(ptr_x, ptr_y, n, k, ptr_t, nt, ptr_c, nc, ptr_work, nwork, &detail)
    guard code == 0 else { throw InterpError(code: code, detail: detail) }
    return BsplineInterpolateResult(t: readArray(ptr_t, nt), coef: readArray(ptr_c, nc))
}

/// end: 0 not-a-knot, 1 natural, 2 clamped (odd k). left/right: nend = (k-1)/2 values for end 2, else may be NULL with nend 0. End 0: nt = n+k+1, nc = n. Ends 1 and 2: nt = n+2k, nc = n+k-1. work: >= rm_interp_bspline_work_len(nc, k).
public func bsplineInterpolateEnd(x: [Double], y: [Double], k: Int, end: BsplineEnd = .notAKnot, left: [Double] = [], right: [Double] = []) throws -> BsplineInterpolateEndResult<Double> {
    let arena = Arena()
    defer { arena.release() }
    let n = y.count
    let nend = right.count
    let nt = end == .notAKnot ? n &+ k &+ 1 : n &+ 2 &* k
    let nc = end == .notAKnot ? n : n &+ k &- 1
    let nwork = Int(rm_interp_bspline_work_len(nc, k))
    guard x.count == n else { throw InterpError(kind: .lengthMismatch, field: "x") }
    guard y.count == n else { throw InterpError(kind: .lengthMismatch, field: "y") }
    guard left.isEmpty || left.count == nend else { throw InterpError(kind: .lengthMismatch, field: "left") }
    guard right.isEmpty || right.count == nend else { throw InterpError(kind: .lengthMismatch, field: "right") }
    let ptr_x = try arena.input(x)
    let ptr_y = try arena.input(y)
    let ptr_left = arena.optionalInput(left)
    let ptr_right = arena.optionalInput(right)
    let ptr_t: UnsafeMutablePointer<Double> = try arena.output(nt)
    let ptr_c: UnsafeMutablePointer<Double> = try arena.output(nc)
    let ptr_work: UnsafeMutablePointer<Double> = try arena.output(nwork)
    var detail = rm_interp_error_detail()
    let code = rm_interp_bspline_interpolate_end(ptr_x, ptr_y, n, k, end.rawValue, ptr_left, ptr_right, nend, ptr_t, nt, ptr_c, nc, ptr_work, nwork, &detail)
    guard code == 0 else { throw InterpError(code: code, detail: detail) }
    return BsplineInterpolateEndResult(t: readArray(ptr_t, nt), coef: readArray(ptr_c, nc))
}

/// x/y: n; c: nc = nt-k-1; work: nwork >= rm_interp_bspline_work_len(nc, k).
public func bsplineLeastSquares(t: [Double], x: [Double], y: [Double], k: Int) throws -> [Double] {
    let arena = Arena()
    defer { arena.release() }
    let nt = t.count
    let n = y.count
    let nc = max(nt &- k &- 1, 0)
    let nwork = Int(rm_interp_bspline_work_len(nc, k))
    guard t.count == nt else { throw InterpError(kind: .lengthMismatch, field: "t") }
    guard x.count == n else { throw InterpError(kind: .lengthMismatch, field: "x") }
    guard y.count == n else { throw InterpError(kind: .lengthMismatch, field: "y") }
    let ptr_t = try arena.input(t)
    let ptr_x = try arena.input(x)
    let ptr_y = try arena.input(y)
    let ptr_c: UnsafeMutablePointer<Double> = try arena.output(nc)
    let ptr_work: UnsafeMutablePointer<Double> = try arena.output(nwork)
    var detail = rm_interp_error_detail()
    let code = rm_interp_bspline_least_squares(ptr_t, nt, ptr_x, ptr_y, n, k, ptr_c, nc, ptr_work, nwork, &detail)
    guard code == 0 else { throw InterpError(code: code, detail: detail) }
    return readArray(ptr_c, nc)
}

/// Smoothing splines (double): x/y/fit/slopes: n; w: n or NULL (unit weights); work: nwork >= rm_interp_smoothing_spline_work_len(n); info: 3 (lambda, edf, sse).
public func smoothingSplineLambda(x: [Double], y: [Double], w: [Double] = [], lambda: Double) throws -> SmoothingSplineLambdaResult<Double> {
    let arena = Arena()
    defer { arena.release() }
    let n = y.count
    let nwork = Int(rm_interp_smoothing_spline_work_len(n))
    guard x.count == n else { throw InterpError(kind: .lengthMismatch, field: "x") }
    guard y.count == n else { throw InterpError(kind: .lengthMismatch, field: "y") }
    guard w.isEmpty || w.count == n else { throw InterpError(kind: .lengthMismatch, field: "w") }
    let ptr_x = try arena.input(x)
    let ptr_y = try arena.input(y)
    let ptr_w = arena.optionalInput(w)
    let ptr_fit: UnsafeMutablePointer<Double> = try arena.output(n)
    let ptr_slopes: UnsafeMutablePointer<Double> = try arena.output(n)
    let ptr_work: UnsafeMutablePointer<Double> = try arena.output(nwork)
    let ptr_info: UnsafeMutablePointer<Double> = try arena.output(3)
    var detail = rm_interp_error_detail()
    let code = rm_interp_smoothing_spline_lambda(ptr_x, ptr_y, ptr_w, n, lambda, ptr_fit, ptr_slopes, ptr_work, nwork, ptr_info, &detail)
    guard code == 0 else { throw InterpError(code: code, detail: detail) }
    let v_info = readArray(ptr_info, 3)
    return SmoothingSplineLambdaResult(fit: readArray(ptr_fit, n), slopes: readArray(ptr_slopes, n), info: SmoothingInfo(lambda: v_info[0], edf: v_info[1], sse: v_info[2]))
}

/// target: the weighted squared error to reach.
public func smoothingSplineSse(x: [Double], y: [Double], w: [Double] = [], target: Double) throws -> SmoothingSplineSseResult<Double> {
    let arena = Arena()
    defer { arena.release() }
    let n = y.count
    let nwork = Int(rm_interp_smoothing_spline_work_len(n))
    guard x.count == n else { throw InterpError(kind: .lengthMismatch, field: "x") }
    guard y.count == n else { throw InterpError(kind: .lengthMismatch, field: "y") }
    guard w.isEmpty || w.count == n else { throw InterpError(kind: .lengthMismatch, field: "w") }
    let ptr_x = try arena.input(x)
    let ptr_y = try arena.input(y)
    let ptr_w = arena.optionalInput(w)
    let ptr_fit: UnsafeMutablePointer<Double> = try arena.output(n)
    let ptr_slopes: UnsafeMutablePointer<Double> = try arena.output(n)
    let ptr_work: UnsafeMutablePointer<Double> = try arena.output(nwork)
    let ptr_info: UnsafeMutablePointer<Double> = try arena.output(3)
    var detail = rm_interp_error_detail()
    let code = rm_interp_smoothing_spline_sse(ptr_x, ptr_y, ptr_w, n, target, ptr_fit, ptr_slopes, ptr_work, nwork, ptr_info, &detail)
    guard code == 0 else { throw InterpError(code: code, detail: detail) }
    let v_info = readArray(ptr_info, 3)
    return SmoothingSplineSseResult(fit: readArray(ptr_fit, n), slopes: readArray(ptr_slopes, n), info: SmoothingInfo(lambda: v_info[0], edf: v_info[1], sse: v_info[2]))
}

/// The argument ignored is unused: lambda is chosen by generalized cross-validation.
public func smoothingSplineGcv(x: [Double], y: [Double], w: [Double] = [], ignored: Double) throws -> SmoothingSplineGcvResult<Double> {
    let arena = Arena()
    defer { arena.release() }
    let n = y.count
    let nwork = Int(rm_interp_smoothing_spline_work_len(n))
    guard x.count == n else { throw InterpError(kind: .lengthMismatch, field: "x") }
    guard y.count == n else { throw InterpError(kind: .lengthMismatch, field: "y") }
    guard w.isEmpty || w.count == n else { throw InterpError(kind: .lengthMismatch, field: "w") }
    let ptr_x = try arena.input(x)
    let ptr_y = try arena.input(y)
    let ptr_w = arena.optionalInput(w)
    let ptr_fit: UnsafeMutablePointer<Double> = try arena.output(n)
    let ptr_slopes: UnsafeMutablePointer<Double> = try arena.output(n)
    let ptr_work: UnsafeMutablePointer<Double> = try arena.output(nwork)
    let ptr_info: UnsafeMutablePointer<Double> = try arena.output(3)
    var detail = rm_interp_error_detail()
    let code = rm_interp_smoothing_spline_gcv(ptr_x, ptr_y, ptr_w, n, ignored, ptr_fit, ptr_slopes, ptr_work, nwork, ptr_info, &detail)
    guard code == 0 else { throw InterpError(code: code, detail: detail) }
    let v_info = readArray(ptr_info, 3)
    return SmoothingSplineGcvResult(fit: readArray(ptr_fit, n), slopes: readArray(ptr_slopes, n), info: SmoothingInfo(lambda: v_info[0], edf: v_info[1], sse: v_info[2]))
}

/// B-splines (float): every array has its own length. Status 0 writes the outputs. out: nout >= k+1; *span gets the span index.
public func bsplineBasis(t: [Float], k: Int, x: Float) throws -> BsplineBasisResult<Float> {
    let arena = Arena()
    defer { arena.release() }
    let nt = t.count
    let nout = k &+ 1
    guard t.count == nt else { throw InterpError(kind: .lengthMismatch, field: "t") }
    let ptr_t = try arena.input(t)
    let ptr_out: UnsafeMutablePointer<Float> = try arena.output(nout)
    let ptr_span: UnsafeMutablePointer<Int> = try arena.output(1)
    var detail = rm_interp_error_detail()
    let code = rm_interp_bspline_basis_f32(ptr_t, nt, k, x, ptr_out, nout, ptr_span, &detail)
    guard code == 0 else { throw InterpError(code: code, detail: detail) }
    return BsplineBasisResult(values: readArray(ptr_out, nout), span: ptr_span.pointee)
}

/// out: nout >= (order+1)*(k+1), rows by derivative order.
public func bsplineBasisDerivs(t: [Float], k: Int, x: Float, order: Int) throws -> BsplineBasisDerivsResult<Float> {
    let arena = Arena()
    defer { arena.release() }
    let nt = t.count
    let nout = (order &+ 1) &* (k &+ 1)
    guard t.count == nt else { throw InterpError(kind: .lengthMismatch, field: "t") }
    let ptr_t = try arena.input(t)
    let ptr_out: UnsafeMutablePointer<Float> = try arena.output(nout)
    let ptr_span: UnsafeMutablePointer<Int> = try arena.output(1)
    var detail = rm_interp_error_detail()
    let code = rm_interp_bspline_basis_derivs_f32(ptr_t, nt, k, x, order, ptr_out, nout, ptr_span, &detail)
    guard code == 0 else { throw InterpError(code: code, detail: detail) }
    return BsplineBasisDerivsResult(values: readArray(ptr_out, nout), span: ptr_span.pointee)
}

/// t: nt knots; c: nc = nt-k-1 coefficients; out: 1.
public func bsplineValue(t: [Float], c: [Float], k: Int, x: Float) throws -> Float {
    let arena = Arena()
    defer { arena.release() }
    let nt = t.count
    let nc = c.count
    guard t.count == nt else { throw InterpError(kind: .lengthMismatch, field: "t") }
    guard c.count == nc else { throw InterpError(kind: .lengthMismatch, field: "c") }
    let ptr_t = try arena.input(t)
    let ptr_c = try arena.input(c)
    let ptr_out: UnsafeMutablePointer<Float> = try arena.output(1)
    var detail = rm_interp_error_detail()
    let code = rm_interp_bspline_value_f32(ptr_t, nt, ptr_c, nc, k, x, ptr_out, &detail)
    guard code == 0 else { throw InterpError(code: code, detail: detail) }
    return ptr_out.pointee
}

/// extrapolate: 0 error, 1 end piece; out: 1.
public func bsplineDerivative(t: [Float], c: [Float], k: Int, x: Float, order: Int, extrapolate: Extrapolate = .error) throws -> Float {
    let arena = Arena()
    defer { arena.release() }
    let nt = t.count
    let nc = c.count
    guard t.count == nt else { throw InterpError(kind: .lengthMismatch, field: "t") }
    guard c.count == nc else { throw InterpError(kind: .lengthMismatch, field: "c") }
    let ptr_t = try arena.input(t)
    let ptr_c = try arena.input(c)
    let ptr_out: UnsafeMutablePointer<Float> = try arena.output(1)
    var detail = rm_interp_error_detail()
    let code = rm_interp_bspline_derivative_f32(ptr_t, nt, ptr_c, nc, k, x, order, extrapolate.rawValue, ptr_out, &detail)
    guard code == 0 else { throw InterpError(code: code, detail: detail) }
    return ptr_out.pointee
}

/// out: 1.
public func bsplineIntegral(t: [Float], c: [Float], k: Int, a: Float, b: Float) throws -> Float {
    let arena = Arena()
    defer { arena.release() }
    let nt = t.count
    let nc = c.count
    guard t.count == nt else { throw InterpError(kind: .lengthMismatch, field: "t") }
    guard c.count == nc else { throw InterpError(kind: .lengthMismatch, field: "c") }
    let ptr_t = try arena.input(t)
    let ptr_c = try arena.input(c)
    let ptr_out: UnsafeMutablePointer<Float> = try arena.output(1)
    var detail = rm_interp_error_detail()
    let code = rm_interp_bspline_integral_f32(ptr_t, nt, ptr_c, nc, k, a, b, ptr_out, &detail)
    guard code == 0 else { throw InterpError(code: code, detail: detail) }
    return ptr_out.pointee
}

/// t_out: nt+1; c_out: nc+1.
public func bsplineInsertKnot(t: [Float], c: [Float], k: Int, x: Float) throws -> BsplineInsertKnotResult<Float> {
    let arena = Arena()
    defer { arena.release() }
    let nt = t.count
    let nc = c.count
    let ntOut = nt &+ 1
    let ncOut = nc &+ 1
    guard t.count == nt else { throw InterpError(kind: .lengthMismatch, field: "t") }
    guard c.count == nc else { throw InterpError(kind: .lengthMismatch, field: "c") }
    let ptr_t = try arena.input(t)
    let ptr_c = try arena.input(c)
    let ptr_tOut: UnsafeMutablePointer<Float> = try arena.output(ntOut)
    let ptr_cOut: UnsafeMutablePointer<Float> = try arena.output(ncOut)
    var detail = rm_interp_error_detail()
    let code = rm_interp_bspline_insert_knot_f32(ptr_t, nt, ptr_c, nc, k, x, ptr_tOut, ntOut, ptr_cOut, ncOut, &detail)
    guard code == 0 else { throw InterpError(code: code, detail: detail) }
    return BsplineInsertKnotResult(tOut: readArray(ptr_tOut, ntOut), cOut: readArray(ptr_cOut, ncOut))
}

/// x/y: n; c: nc = nt-k-1; work: nwork >= rm_interp_bspline_work_len(nc, k).
public func bsplineInterpolateKnots(t: [Float], x: [Float], y: [Float], k: Int) throws -> [Float] {
    let arena = Arena()
    defer { arena.release() }
    let nt = t.count
    let n = y.count
    let nc = max(nt &- k &- 1, 0)
    let nwork = Int(rm_interp_bspline_work_len(nc, k))
    guard t.count == nt else { throw InterpError(kind: .lengthMismatch, field: "t") }
    guard x.count == n else { throw InterpError(kind: .lengthMismatch, field: "x") }
    guard y.count == n else { throw InterpError(kind: .lengthMismatch, field: "y") }
    let ptr_t = try arena.input(t)
    let ptr_x = try arena.input(x)
    let ptr_y = try arena.input(y)
    let ptr_c: UnsafeMutablePointer<Float> = try arena.output(nc)
    let ptr_work: UnsafeMutablePointer<Float> = try arena.output(nwork)
    var detail = rm_interp_error_detail()
    let code = rm_interp_bspline_interpolate_knots_f32(ptr_t, nt, ptr_x, ptr_y, n, k, ptr_c, nc, ptr_work, nwork, &detail)
    guard code == 0 else { throw InterpError(code: code, detail: detail) }
    return readArray(ptr_c, nc)
}

/// x/y: n; t: n+k+1; c: n; work: nwork >= rm_interp_bspline_work_len(n, k).
public func bsplineInterpolate(x: [Float], y: [Float], k: Int) throws -> BsplineInterpolateResult<Float> {
    let arena = Arena()
    defer { arena.release() }
    let n = y.count
    let nt = n &+ k &+ 1
    let nc = n
    let nwork = Int(rm_interp_bspline_work_len(n, k))
    guard x.count == n else { throw InterpError(kind: .lengthMismatch, field: "x") }
    guard y.count == n else { throw InterpError(kind: .lengthMismatch, field: "y") }
    let ptr_x = try arena.input(x)
    let ptr_y = try arena.input(y)
    let ptr_t: UnsafeMutablePointer<Float> = try arena.output(nt)
    let ptr_c: UnsafeMutablePointer<Float> = try arena.output(nc)
    let ptr_work: UnsafeMutablePointer<Float> = try arena.output(nwork)
    var detail = rm_interp_error_detail()
    let code = rm_interp_bspline_interpolate_f32(ptr_x, ptr_y, n, k, ptr_t, nt, ptr_c, nc, ptr_work, nwork, &detail)
    guard code == 0 else { throw InterpError(code: code, detail: detail) }
    return BsplineInterpolateResult(t: readArray(ptr_t, nt), coef: readArray(ptr_c, nc))
}

/// end: 0 not-a-knot, 1 natural, 2 clamped (odd k). left/right: nend = (k-1)/2 values for end 2, else may be NULL with nend 0. End 0: nt = n+k+1, nc = n. Ends 1 and 2: nt = n+2k, nc = n+k-1. work: >= rm_interp_bspline_work_len(nc, k).
public func bsplineInterpolateEnd(x: [Float], y: [Float], k: Int, end: BsplineEnd = .notAKnot, left: [Float] = [], right: [Float] = []) throws -> BsplineInterpolateEndResult<Float> {
    let arena = Arena()
    defer { arena.release() }
    let n = y.count
    let nend = right.count
    let nt = end == .notAKnot ? n &+ k &+ 1 : n &+ 2 &* k
    let nc = end == .notAKnot ? n : n &+ k &- 1
    let nwork = Int(rm_interp_bspline_work_len(nc, k))
    guard x.count == n else { throw InterpError(kind: .lengthMismatch, field: "x") }
    guard y.count == n else { throw InterpError(kind: .lengthMismatch, field: "y") }
    guard left.isEmpty || left.count == nend else { throw InterpError(kind: .lengthMismatch, field: "left") }
    guard right.isEmpty || right.count == nend else { throw InterpError(kind: .lengthMismatch, field: "right") }
    let ptr_x = try arena.input(x)
    let ptr_y = try arena.input(y)
    let ptr_left = arena.optionalInput(left)
    let ptr_right = arena.optionalInput(right)
    let ptr_t: UnsafeMutablePointer<Float> = try arena.output(nt)
    let ptr_c: UnsafeMutablePointer<Float> = try arena.output(nc)
    let ptr_work: UnsafeMutablePointer<Float> = try arena.output(nwork)
    var detail = rm_interp_error_detail()
    let code = rm_interp_bspline_interpolate_end_f32(ptr_x, ptr_y, n, k, end.rawValue, ptr_left, ptr_right, nend, ptr_t, nt, ptr_c, nc, ptr_work, nwork, &detail)
    guard code == 0 else { throw InterpError(code: code, detail: detail) }
    return BsplineInterpolateEndResult(t: readArray(ptr_t, nt), coef: readArray(ptr_c, nc))
}

/// x/y: n; c: nc = nt-k-1; work: nwork >= rm_interp_bspline_work_len(nc, k).
public func bsplineLeastSquares(t: [Float], x: [Float], y: [Float], k: Int) throws -> [Float] {
    let arena = Arena()
    defer { arena.release() }
    let nt = t.count
    let n = y.count
    let nc = max(nt &- k &- 1, 0)
    let nwork = Int(rm_interp_bspline_work_len(nc, k))
    guard t.count == nt else { throw InterpError(kind: .lengthMismatch, field: "t") }
    guard x.count == n else { throw InterpError(kind: .lengthMismatch, field: "x") }
    guard y.count == n else { throw InterpError(kind: .lengthMismatch, field: "y") }
    let ptr_t = try arena.input(t)
    let ptr_x = try arena.input(x)
    let ptr_y = try arena.input(y)
    let ptr_c: UnsafeMutablePointer<Float> = try arena.output(nc)
    let ptr_work: UnsafeMutablePointer<Float> = try arena.output(nwork)
    var detail = rm_interp_error_detail()
    let code = rm_interp_bspline_least_squares_f32(ptr_t, nt, ptr_x, ptr_y, n, k, ptr_c, nc, ptr_work, nwork, &detail)
    guard code == 0 else { throw InterpError(code: code, detail: detail) }
    return readArray(ptr_c, nc)
}

/// Smoothing splines (float): x/y/fit/slopes: n; w: n or NULL (unit weights); work: nwork >= rm_interp_smoothing_spline_work_len(n); info: 3 (lambda, edf, sse).
public func smoothingSplineLambda(x: [Float], y: [Float], w: [Float] = [], lambda: Float) throws -> SmoothingSplineLambdaResult<Float> {
    let arena = Arena()
    defer { arena.release() }
    let n = y.count
    let nwork = Int(rm_interp_smoothing_spline_work_len(n))
    guard x.count == n else { throw InterpError(kind: .lengthMismatch, field: "x") }
    guard y.count == n else { throw InterpError(kind: .lengthMismatch, field: "y") }
    guard w.isEmpty || w.count == n else { throw InterpError(kind: .lengthMismatch, field: "w") }
    let ptr_x = try arena.input(x)
    let ptr_y = try arena.input(y)
    let ptr_w = arena.optionalInput(w)
    let ptr_fit: UnsafeMutablePointer<Float> = try arena.output(n)
    let ptr_slopes: UnsafeMutablePointer<Float> = try arena.output(n)
    let ptr_work: UnsafeMutablePointer<Float> = try arena.output(nwork)
    let ptr_info: UnsafeMutablePointer<Float> = try arena.output(3)
    var detail = rm_interp_error_detail()
    let code = rm_interp_smoothing_spline_lambda_f32(ptr_x, ptr_y, ptr_w, n, lambda, ptr_fit, ptr_slopes, ptr_work, nwork, ptr_info, &detail)
    guard code == 0 else { throw InterpError(code: code, detail: detail) }
    let v_info = readArray(ptr_info, 3)
    return SmoothingSplineLambdaResult(fit: readArray(ptr_fit, n), slopes: readArray(ptr_slopes, n), info: SmoothingInfo(lambda: v_info[0], edf: v_info[1], sse: v_info[2]))
}

/// target: the weighted squared error to reach.
public func smoothingSplineSse(x: [Float], y: [Float], w: [Float] = [], target: Float) throws -> SmoothingSplineSseResult<Float> {
    let arena = Arena()
    defer { arena.release() }
    let n = y.count
    let nwork = Int(rm_interp_smoothing_spline_work_len(n))
    guard x.count == n else { throw InterpError(kind: .lengthMismatch, field: "x") }
    guard y.count == n else { throw InterpError(kind: .lengthMismatch, field: "y") }
    guard w.isEmpty || w.count == n else { throw InterpError(kind: .lengthMismatch, field: "w") }
    let ptr_x = try arena.input(x)
    let ptr_y = try arena.input(y)
    let ptr_w = arena.optionalInput(w)
    let ptr_fit: UnsafeMutablePointer<Float> = try arena.output(n)
    let ptr_slopes: UnsafeMutablePointer<Float> = try arena.output(n)
    let ptr_work: UnsafeMutablePointer<Float> = try arena.output(nwork)
    let ptr_info: UnsafeMutablePointer<Float> = try arena.output(3)
    var detail = rm_interp_error_detail()
    let code = rm_interp_smoothing_spline_sse_f32(ptr_x, ptr_y, ptr_w, n, target, ptr_fit, ptr_slopes, ptr_work, nwork, ptr_info, &detail)
    guard code == 0 else { throw InterpError(code: code, detail: detail) }
    let v_info = readArray(ptr_info, 3)
    return SmoothingSplineSseResult(fit: readArray(ptr_fit, n), slopes: readArray(ptr_slopes, n), info: SmoothingInfo(lambda: v_info[0], edf: v_info[1], sse: v_info[2]))
}

/// The argument ignored is unused: lambda is chosen by generalized cross-validation.
public func smoothingSplineGcv(x: [Float], y: [Float], w: [Float] = [], ignored: Float) throws -> SmoothingSplineGcvResult<Float> {
    let arena = Arena()
    defer { arena.release() }
    let n = y.count
    let nwork = Int(rm_interp_smoothing_spline_work_len(n))
    guard x.count == n else { throw InterpError(kind: .lengthMismatch, field: "x") }
    guard y.count == n else { throw InterpError(kind: .lengthMismatch, field: "y") }
    guard w.isEmpty || w.count == n else { throw InterpError(kind: .lengthMismatch, field: "w") }
    let ptr_x = try arena.input(x)
    let ptr_y = try arena.input(y)
    let ptr_w = arena.optionalInput(w)
    let ptr_fit: UnsafeMutablePointer<Float> = try arena.output(n)
    let ptr_slopes: UnsafeMutablePointer<Float> = try arena.output(n)
    let ptr_work: UnsafeMutablePointer<Float> = try arena.output(nwork)
    let ptr_info: UnsafeMutablePointer<Float> = try arena.output(3)
    var detail = rm_interp_error_detail()
    let code = rm_interp_smoothing_spline_gcv_f32(ptr_x, ptr_y, ptr_w, n, ignored, ptr_fit, ptr_slopes, ptr_work, nwork, ptr_info, &detail)
    guard code == 0 else { throw InterpError(code: code, detail: detail) }
    let v_info = readArray(ptr_info, 3)
    return SmoothingSplineGcvResult(fit: readArray(ptr_fit, n), slopes: readArray(ptr_slopes, n), info: SmoothingInfo(lambda: v_info[0], edf: v_info[1], sse: v_info[2]))
}

/// AAA rational approximation. z/f: n real samples (z all different); out: nout >= 3*max_degree (1 to 60); work: nwork >= rm_interp_aaa_work_len(n, max_degree); *m gets the support point count. out[0..3m] holds the support points, their values and the weights; pass it with nfit = 3*m to the eval function.
public func aaaWorkLen(n: Int, maxDegree: Int) -> Int? {
    let v = rm_interp_aaa_work_len(n, maxDegree)
    return v < 0 ? nil : v
}

///
public func aaaFit(z: [Double], f: [Double], tolerance: Double, maxDegree: Int) throws -> AaaFitResult<Double> {
    let arena = Arena()
    defer { arena.release() }
    let n = f.count
    let nout = 3 &* maxDegree
    let nwork = Int(rm_interp_aaa_work_len(n, maxDegree))
    guard z.count == n else { throw InterpError(kind: .lengthMismatch, field: "z") }
    guard f.count == n else { throw InterpError(kind: .lengthMismatch, field: "f") }
    let ptr_z = try arena.input(z)
    let ptr_f = try arena.input(f)
    let ptr_out: UnsafeMutablePointer<Double> = try arena.output(nout)
    let ptr_work: UnsafeMutablePointer<Double> = try arena.output(nwork)
    let ptr_m: UnsafeMutablePointer<Int> = try arena.output(1)
    var detail = rm_interp_error_detail()
    let code = rm_interp_aaa_fit(ptr_z, ptr_f, n, tolerance, maxDegree, ptr_out, nout, ptr_work, nwork, ptr_m, &detail)
    guard code == 0 else { throw InterpError(code: code, detail: detail) }
    return AaaFitResult(values: readArray(ptr_out, nout), m: ptr_m.pointee)
}

///
public func aaaEval(fit: [Double], x: Double) throws -> Double {
    let arena = Arena()
    defer { arena.release() }
    let nfit = fit.count
    guard fit.count == nfit else { throw InterpError(kind: .lengthMismatch, field: "fit") }
    let ptr_fit = try arena.input(fit)
    let ptr_out: UnsafeMutablePointer<Double> = try arena.output(1)
    var detail = rm_interp_error_detail()
    let code = rm_interp_aaa_eval(ptr_fit, nfit, x, ptr_out, &detail)
    guard code == 0 else { throw InterpError(code: code, detail: detail) }
    return ptr_out.pointee
}

///
public func aaaFit(z: [Float], f: [Float], tolerance: Float, maxDegree: Int) throws -> AaaFitResult<Float> {
    let arena = Arena()
    defer { arena.release() }
    let n = f.count
    let nout = 3 &* maxDegree
    let nwork = Int(rm_interp_aaa_work_len(n, maxDegree))
    guard z.count == n else { throw InterpError(kind: .lengthMismatch, field: "z") }
    guard f.count == n else { throw InterpError(kind: .lengthMismatch, field: "f") }
    let ptr_z = try arena.input(z)
    let ptr_f = try arena.input(f)
    let ptr_out: UnsafeMutablePointer<Float> = try arena.output(nout)
    let ptr_work: UnsafeMutablePointer<Float> = try arena.output(nwork)
    let ptr_m: UnsafeMutablePointer<Int> = try arena.output(1)
    var detail = rm_interp_error_detail()
    let code = rm_interp_aaa_fit_f32(ptr_z, ptr_f, n, tolerance, maxDegree, ptr_out, nout, ptr_work, nwork, ptr_m, &detail)
    guard code == 0 else { throw InterpError(code: code, detail: detail) }
    return AaaFitResult(values: readArray(ptr_out, nout), m: ptr_m.pointee)
}

///
public func aaaEval(fit: [Float], x: Float) throws -> Float {
    let arena = Arena()
    defer { arena.release() }
    let nfit = fit.count
    guard fit.count == nfit else { throw InterpError(kind: .lengthMismatch, field: "fit") }
    let ptr_fit = try arena.input(fit)
    let ptr_out: UnsafeMutablePointer<Float> = try arena.output(1)
    var detail = rm_interp_error_detail()
    let code = rm_interp_aaa_eval_f32(ptr_fit, nfit, x, ptr_out, &detail)
    guard code == 0 else { throw InterpError(code: code, detail: detail) }
    return ptr_out.pointee
}

/// Derivatives and values with uncertainty (double). Every array has its own length n_<name>; the core checks the length rules. Status 0 writes the outputs. Weights of the derivative of order derivative_order at x0 for the nodes: out has n_nodes values.
public func fdWeights(x0: Double, nodes: [Double], derivativeOrder: Int) throws -> [Double] {
    let arena = Arena()
    defer { arena.release() }
    let nNodes = nodes.count
    let nOut = nNodes
    let nWork = nNodes
    guard nodes.count == nNodes else { throw InterpError(kind: .lengthMismatch, field: "nodes") }
    let ptr_nodes = try arena.input(nodes)
    let ptr_out: UnsafeMutablePointer<Double> = try arena.output(nOut)
    let ptr_work: UnsafeMutablePointer<Double> = try arena.output(nWork)
    var detail = rm_interp_error_detail()
    let code = rm_interp_fd_weights(x0, ptr_nodes, nNodes, derivativeOrder, ptr_out, nOut, ptr_work, nWork, &detail)
    guard code == 0 else { throw InterpError(code: code, detail: detail) }
    return readArray(ptr_out, nOut)
}

/// Weights of all orders 0..=max_order: out has (max_order+1)*n_nodes values, row m for order m.
public func fdWeightsAllOrders(x0: Double, nodes: [Double], maxOrder: Int) throws -> [Double] {
    let arena = Arena()
    defer { arena.release() }
    let nNodes = nodes.count
    let nOut = (maxOrder &+ 1) &* nNodes
    guard nodes.count == nNodes else { throw InterpError(kind: .lengthMismatch, field: "nodes") }
    let ptr_nodes = try arena.input(nodes)
    let ptr_out: UnsafeMutablePointer<Double> = try arena.output(nOut)
    var detail = rm_interp_error_detail()
    let code = rm_interp_fd_weights_all_orders(x0, ptr_nodes, nNodes, maxOrder, ptr_out, nOut, &detail)
    guard code == 0 else { throw InterpError(code: code, detail: detail) }
    return readArray(ptr_out, nOut)
}

/// Weights of a standard stencil on spacing 1 (kind 0 central, 1 forward, 2 backward); *count gets the number of points.
public func fdStencilUniform(derivativeOrder: Int, accuracyOrder: Int, kind: StencilKind) throws -> FdStencilUniformResult<Double> {
    let arena = Arena()
    defer { arena.release() }
    let nOut = derivativeOrder &+ accuracyOrder &+ 2
    let ptr_out: UnsafeMutablePointer<Double> = try arena.output(nOut)
    let ptr_count: UnsafeMutablePointer<Int> = try arena.output(1)
    var detail = rm_interp_error_detail()
    let code = rm_interp_fd_stencil_uniform(derivativeOrder, accuracyOrder, kind.rawValue, ptr_out, nOut, ptr_count, &detail)
    guard code == 0 else { throw InterpError(code: code, detail: detail) }
    return FdStencilUniformResult(values: readArray(ptr_out, nOut), count: ptr_count.pointee)
}

/// Derivative of sampled data at every sample: out has n_x values.
public func derivativeSampled(x: [Double], y: [Double], derivativeOrder: Int, points: Int) throws -> [Double] {
    let arena = Arena()
    defer { arena.release() }
    let nX = x.count
    let nY = y.count
    let nOut = nX
    guard x.count == nX else { throw InterpError(kind: .lengthMismatch, field: "x") }
    guard y.count == nY else { throw InterpError(kind: .lengthMismatch, field: "y") }
    let ptr_x = try arena.input(x)
    let ptr_y = try arena.input(y)
    let ptr_out: UnsafeMutablePointer<Double> = try arena.output(nOut)
    var detail = rm_interp_error_detail()
    let code = rm_interp_derivative_sampled(ptr_x, nX, ptr_y, nY, derivativeOrder, points, ptr_out, nOut, &detail)
    guard code == 0 else { throw InterpError(code: code, detail: detail) }
    return readArray(ptr_out, nOut)
}

/// Derivative of sampled data at xq (inside the data); out: 1 value.
public func derivativeAt(x: [Double], y: [Double], xq: Double, derivativeOrder: Int, points: Int) throws -> Double {
    let arena = Arena()
    defer { arena.release() }
    let nX = x.count
    let nY = y.count
    guard x.count == nX else { throw InterpError(kind: .lengthMismatch, field: "x") }
    guard y.count == nY else { throw InterpError(kind: .lengthMismatch, field: "y") }
    let ptr_x = try arena.input(x)
    let ptr_y = try arena.input(y)
    let ptr_out: UnsafeMutablePointer<Double> = try arena.output(1)
    var detail = rm_interp_error_detail()
    let code = rm_interp_derivative_at(ptr_x, nX, ptr_y, nY, xq, derivativeOrder, points, ptr_out, &detail)
    guard code == 0 else { throw InterpError(code: code, detail: detail) }
    return ptr_out.pointee
}

/// Derivative and its uncertainty at every sample: out and out_u have n_x values.
public func derivativeSampledU(x: [Double], y: [Double], uY: [Double], derivativeOrder: Int, points: Int) throws -> DerivativeSampledUResult<Double> {
    let arena = Arena()
    defer { arena.release() }
    let nX = x.count
    let nY = y.count
    let nUY = uY.count
    let nOut = nX
    let nOutU = nX
    guard x.count == nX else { throw InterpError(kind: .lengthMismatch, field: "x") }
    guard y.count == nY else { throw InterpError(kind: .lengthMismatch, field: "y") }
    guard uY.count == nUY else { throw InterpError(kind: .lengthMismatch, field: "uY") }
    let ptr_x = try arena.input(x)
    let ptr_y = try arena.input(y)
    let ptr_uY = try arena.input(uY)
    let ptr_out: UnsafeMutablePointer<Double> = try arena.output(nOut)
    let ptr_outU: UnsafeMutablePointer<Double> = try arena.output(nOutU)
    var detail = rm_interp_error_detail()
    let code = rm_interp_derivative_sampled_u(ptr_x, nX, ptr_y, nY, ptr_uY, nUY, derivativeOrder, points, ptr_out, nOut, ptr_outU, nOutU, &detail)
    guard code == 0 else { throw InterpError(code: code, detail: detail) }
    return DerivativeSampledUResult(values: readArray(ptr_out, nOut), uncertainties: readArray(ptr_outU, nOutU))
}

/// Derivative and its uncertainty at xq; out: 2 values (value, uncertainty).
public func derivativeAtU(x: [Double], y: [Double], uY: [Double], xq: Double, derivativeOrder: Int, points: Int) throws -> UncertainValue<Double> {
    let arena = Arena()
    defer { arena.release() }
    let nX = x.count
    let nY = y.count
    let nUY = uY.count
    guard x.count == nX else { throw InterpError(kind: .lengthMismatch, field: "x") }
    guard y.count == nY else { throw InterpError(kind: .lengthMismatch, field: "y") }
    guard uY.count == nUY else { throw InterpError(kind: .lengthMismatch, field: "uY") }
    let ptr_x = try arena.input(x)
    let ptr_y = try arena.input(y)
    let ptr_uY = try arena.input(uY)
    let ptr_out: UnsafeMutablePointer<Double> = try arena.output(2)
    var detail = rm_interp_error_detail()
    let code = rm_interp_derivative_at_u(ptr_x, nX, ptr_y, nY, ptr_uY, nUY, xq, derivativeOrder, points, ptr_out, &detail)
    guard code == 0 else { throw InterpError(code: code, detail: detail) }
    let v_out = readArray(ptr_out, 2)
    return UncertainValue(value: v_out[0], uncertainty: v_out[1])
}

/// Noise gain sqrt(sum w^2) of a weight table; out: 1 value.
public func noiseGain(weights: [Double]) throws -> Double {
    let arena = Arena()
    defer { arena.release() }
    let nWeights = weights.count
    guard weights.count == nWeights else { throw InterpError(kind: .lengthMismatch, field: "weights") }
    let ptr_weights = try arena.input(weights)
    let ptr_out: UnsafeMutablePointer<Double> = try arena.output(1)
    var detail = rm_interp_error_detail()
    let code = rm_interp_noise_gain(ptr_weights, nWeights, ptr_out, &detail)
    guard code == 0 else { throw InterpError(code: code, detail: detail) }
    return ptr_out.pointee
}

/// Weights of the table values for linear interpolation at xq: out has n_x values.
public func influenceWeightsLinear(x: [Double], xq: Double) throws -> [Double] {
    let arena = Arena()
    defer { arena.release() }
    let nX = x.count
    let nOut = nX
    guard x.count == nX else { throw InterpError(kind: .lengthMismatch, field: "x") }
    let ptr_x = try arena.input(x)
    let ptr_out: UnsafeMutablePointer<Double> = try arena.output(nOut)
    var detail = rm_interp_error_detail()
    let code = rm_interp_influence_weights_linear(ptr_x, nX, xq, ptr_out, nOut, &detail)
    guard code == 0 else { throw InterpError(code: code, detail: detail) }
    return readArray(ptr_out, nOut)
}

/// Weights of the table values for the cubic spline at xq: out has n_x values; work needs 3*n_x.
public func influenceWeightsCubic(x: [Double], end: End = .notAKnot, xq: Double) throws -> [Double] {
    let arena = Arena()
    defer { arena.release() }
    let nX = x.count
    let nOut = nX
    let nWork = 3 &* nX
    guard x.count == nX else { throw InterpError(kind: .lengthMismatch, field: "x") }
    let ptr_x = try arena.input(x)
    let ptr_out: UnsafeMutablePointer<Double> = try arena.output(nOut)
    let ptr_work: UnsafeMutablePointer<Double> = try arena.output(nWork)
    var detail = rm_interp_error_detail()
    let code = rm_interp_influence_weights_cubic(ptr_x, nX, rm_interp_end(kind: end.kind.rawValue, left: (end.left), right: (end.right)), xq, ptr_out, nOut, ptr_work, nWork, &detail)
    guard code == 0 else { throw InterpError(code: code, detail: detail) }
    return readArray(ptr_out, nOut)
}

/// Linear interpolation with uncertainty from independent u_y; out: 2 values (value, uncertainty).
public func linearU(x: [Double], y: [Double], uY: [Double], xq: Double) throws -> UncertainValue<Double> {
    let arena = Arena()
    defer { arena.release() }
    let nX = x.count
    let nY = y.count
    let nUY = uY.count
    guard x.count == nX else { throw InterpError(kind: .lengthMismatch, field: "x") }
    guard y.count == nY else { throw InterpError(kind: .lengthMismatch, field: "y") }
    guard uY.count == nUY else { throw InterpError(kind: .lengthMismatch, field: "uY") }
    let ptr_x = try arena.input(x)
    let ptr_y = try arena.input(y)
    let ptr_uY = try arena.input(uY)
    let ptr_out: UnsafeMutablePointer<Double> = try arena.output(2)
    var detail = rm_interp_error_detail()
    let code = rm_interp_linear_u(ptr_x, nX, ptr_y, nY, ptr_uY, nUY, xq, ptr_out, &detail)
    guard code == 0 else { throw InterpError(code: code, detail: detail) }
    let v_out = readArray(ptr_out, 2)
    return UncertainValue(value: v_out[0], uncertainty: v_out[1])
}

/// Linear interpolation with uncertainty from a covariance matrix (n_x*n_x, row-major); out: 2 values.
public func linearUCov(x: [Double], y: [Double], cov: [Double], xq: Double) throws -> UncertainValue<Double> {
    let arena = Arena()
    defer { arena.release() }
    let nX = x.count
    let nY = y.count
    let nCov = cov.count
    guard x.count == nX else { throw InterpError(kind: .lengthMismatch, field: "x") }
    guard y.count == nY else { throw InterpError(kind: .lengthMismatch, field: "y") }
    guard cov.count == nCov else { throw InterpError(kind: .lengthMismatch, field: "cov") }
    let ptr_x = try arena.input(x)
    let ptr_y = try arena.input(y)
    let ptr_cov = try arena.input(cov)
    let ptr_out: UnsafeMutablePointer<Double> = try arena.output(2)
    var detail = rm_interp_error_detail()
    let code = rm_interp_linear_u_cov(ptr_x, nX, ptr_y, nY, ptr_cov, nCov, xq, ptr_out, &detail)
    guard code == 0 else { throw InterpError(code: code, detail: detail) }
    let v_out = readArray(ptr_out, 2)
    return UncertainValue(value: v_out[0], uncertainty: v_out[1])
}

/// Linear interpolation with uncertainty of the table and of xq; out: 2 values.
public func linearUXq(x: [Double], y: [Double], uY: [Double], xq: Double, uXq: Double) throws -> UncertainValue<Double> {
    let arena = Arena()
    defer { arena.release() }
    let nX = x.count
    let nY = y.count
    let nUY = uY.count
    guard x.count == nX else { throw InterpError(kind: .lengthMismatch, field: "x") }
    guard y.count == nY else { throw InterpError(kind: .lengthMismatch, field: "y") }
    guard uY.count == nUY else { throw InterpError(kind: .lengthMismatch, field: "uY") }
    let ptr_x = try arena.input(x)
    let ptr_y = try arena.input(y)
    let ptr_uY = try arena.input(uY)
    let ptr_out: UnsafeMutablePointer<Double> = try arena.output(2)
    var detail = rm_interp_error_detail()
    let code = rm_interp_linear_u_xq(ptr_x, nX, ptr_y, nY, ptr_uY, nUY, xq, uXq, ptr_out, &detail)
    guard code == 0 else { throw InterpError(code: code, detail: detail) }
    let v_out = readArray(ptr_out, 2)
    return UncertainValue(value: v_out[0], uncertainty: v_out[1])
}

/// Covariance of the linear values at xq1 and xq2; out: 1 value.
public func covarianceBetweenLinear(x: [Double], uY: [Double], xq1: Double, xq2: Double) throws -> Double {
    let arena = Arena()
    defer { arena.release() }
    let nX = x.count
    let nUY = uY.count
    guard x.count == nX else { throw InterpError(kind: .lengthMismatch, field: "x") }
    guard uY.count == nUY else { throw InterpError(kind: .lengthMismatch, field: "uY") }
    let ptr_x = try arena.input(x)
    let ptr_uY = try arena.input(uY)
    let ptr_out: UnsafeMutablePointer<Double> = try arena.output(1)
    var detail = rm_interp_error_detail()
    let code = rm_interp_covariance_between_linear(ptr_x, nX, ptr_uY, nUY, xq1, xq2, ptr_out, &detail)
    guard code == 0 else { throw InterpError(code: code, detail: detail) }
    return ptr_out.pointee
}

/// Cubic spline value with uncertainty; work needs 4*n_x; out: 2 values.
public func cubicU(x: [Double], y: [Double], uY: [Double], end: End = .notAKnot, xq: Double) throws -> UncertainValue<Double> {
    let arena = Arena()
    defer { arena.release() }
    let nX = x.count
    let nY = y.count
    let nUY = uY.count
    let nWork = 4 &* nX
    guard x.count == nX else { throw InterpError(kind: .lengthMismatch, field: "x") }
    guard y.count == nY else { throw InterpError(kind: .lengthMismatch, field: "y") }
    guard uY.count == nUY else { throw InterpError(kind: .lengthMismatch, field: "uY") }
    let ptr_x = try arena.input(x)
    let ptr_y = try arena.input(y)
    let ptr_uY = try arena.input(uY)
    let ptr_work: UnsafeMutablePointer<Double> = try arena.output(nWork)
    let ptr_out: UnsafeMutablePointer<Double> = try arena.output(2)
    var detail = rm_interp_error_detail()
    let code = rm_interp_cubic_u(ptr_x, nX, ptr_y, nY, ptr_uY, nUY, rm_interp_end(kind: end.kind.rawValue, left: (end.left), right: (end.right)), xq, ptr_work, nWork, ptr_out, &detail)
    guard code == 0 else { throw InterpError(code: code, detail: detail) }
    let v_out = readArray(ptr_out, 2)
    return UncertainValue(value: v_out[0], uncertainty: v_out[1])
}

/// Cubic spline value with uncertainty from a covariance matrix (n_x*n_x); work needs 4*n_x; out: 2 values.
public func cubicUCov(x: [Double], y: [Double], cov: [Double], end: End = .notAKnot, xq: Double) throws -> UncertainValue<Double> {
    let arena = Arena()
    defer { arena.release() }
    let nX = x.count
    let nY = y.count
    let nCov = cov.count
    let nWork = 4 &* nX
    guard x.count == nX else { throw InterpError(kind: .lengthMismatch, field: "x") }
    guard y.count == nY else { throw InterpError(kind: .lengthMismatch, field: "y") }
    guard cov.count == nCov else { throw InterpError(kind: .lengthMismatch, field: "cov") }
    let ptr_x = try arena.input(x)
    let ptr_y = try arena.input(y)
    let ptr_cov = try arena.input(cov)
    let ptr_work: UnsafeMutablePointer<Double> = try arena.output(nWork)
    let ptr_out: UnsafeMutablePointer<Double> = try arena.output(2)
    var detail = rm_interp_error_detail()
    let code = rm_interp_cubic_u_cov(ptr_x, nX, ptr_y, nY, ptr_cov, nCov, rm_interp_end(kind: end.kind.rawValue, left: (end.left), right: (end.right)), xq, ptr_work, nWork, ptr_out, &detail)
    guard code == 0 else { throw InterpError(code: code, detail: detail) }
    let v_out = readArray(ptr_out, 2)
    return UncertainValue(value: v_out[0], uncertainty: v_out[1])
}

/// Cubic spline value with uncertainty of the table and of xq; work needs 4*n_x; out: 2 values.
public func cubicUXq(x: [Double], y: [Double], uY: [Double], end: End = .notAKnot, xq: Double, uXq: Double) throws -> UncertainValue<Double> {
    let arena = Arena()
    defer { arena.release() }
    let nX = x.count
    let nY = y.count
    let nUY = uY.count
    let nWork = 4 &* nX
    guard x.count == nX else { throw InterpError(kind: .lengthMismatch, field: "x") }
    guard y.count == nY else { throw InterpError(kind: .lengthMismatch, field: "y") }
    guard uY.count == nUY else { throw InterpError(kind: .lengthMismatch, field: "uY") }
    let ptr_x = try arena.input(x)
    let ptr_y = try arena.input(y)
    let ptr_uY = try arena.input(uY)
    let ptr_work: UnsafeMutablePointer<Double> = try arena.output(nWork)
    let ptr_out: UnsafeMutablePointer<Double> = try arena.output(2)
    var detail = rm_interp_error_detail()
    let code = rm_interp_cubic_u_xq(ptr_x, nX, ptr_y, nY, ptr_uY, nUY, rm_interp_end(kind: end.kind.rawValue, left: (end.left), right: (end.right)), xq, uXq, ptr_work, nWork, ptr_out, &detail)
    guard code == 0 else { throw InterpError(code: code, detail: detail) }
    let v_out = readArray(ptr_out, 2)
    return UncertainValue(value: v_out[0], uncertainty: v_out[1])
}

/// Covariance of the cubic spline values at xq1 and xq2; work needs 5*n_x; out: 1 value.
public func covarianceBetweenCubic(x: [Double], uY: [Double], end: End = .notAKnot, xq1: Double, xq2: Double) throws -> Double {
    let arena = Arena()
    defer { arena.release() }
    let nX = x.count
    let nUY = uY.count
    let nWork = 5 &* nX
    guard x.count == nX else { throw InterpError(kind: .lengthMismatch, field: "x") }
    guard uY.count == nUY else { throw InterpError(kind: .lengthMismatch, field: "uY") }
    let ptr_x = try arena.input(x)
    let ptr_uY = try arena.input(uY)
    let ptr_work: UnsafeMutablePointer<Double> = try arena.output(nWork)
    let ptr_out: UnsafeMutablePointer<Double> = try arena.output(1)
    var detail = rm_interp_error_detail()
    let code = rm_interp_covariance_between_cubic(ptr_x, nX, ptr_uY, nUY, rm_interp_end(kind: end.kind.rawValue, left: (end.left), right: (end.right)), xq1, xq2, ptr_work, nWork, ptr_out, &detail)
    guard code == 0 else { throw InterpError(code: code, detail: detail) }
    return ptr_out.pointee
}

/// PCHIP value with uncertainty; work needs 3*n_x; out: 2 values; *rule_switch is 1 when the slope rule switches.
public func pchipU(x: [Double], y: [Double], uY: [Double], xq: Double) throws -> PchipUResult<Double> {
    let arena = Arena()
    defer { arena.release() }
    let nX = x.count
    let nY = y.count
    let nUY = uY.count
    let nWork = 3 &* nX
    guard x.count == nX else { throw InterpError(kind: .lengthMismatch, field: "x") }
    guard y.count == nY else { throw InterpError(kind: .lengthMismatch, field: "y") }
    guard uY.count == nUY else { throw InterpError(kind: .lengthMismatch, field: "uY") }
    let ptr_x = try arena.input(x)
    let ptr_y = try arena.input(y)
    let ptr_uY = try arena.input(uY)
    let ptr_work: UnsafeMutablePointer<Double> = try arena.output(nWork)
    let ptr_out: UnsafeMutablePointer<Double> = try arena.output(2)
    let ptr_ruleSwitch: UnsafeMutablePointer<Int32> = try arena.output(1)
    var detail = rm_interp_error_detail()
    let code = rm_interp_pchip_u(ptr_x, nX, ptr_y, nY, ptr_uY, nUY, xq, ptr_work, nWork, ptr_out, ptr_ruleSwitch, &detail)
    guard code == 0 else { throw InterpError(code: code, detail: detail) }
    let v_out = readArray(ptr_out, 2)
    return PchipUResult(result: UncertainValue(value: v_out[0], uncertainty: v_out[1]), ruleSwitch: ptr_ruleSwitch.pointee != 0)
}

/// PCHIP value with uncertainty of the table and of xq; out: 2 values; *rule_switch as for pchip_u.
public func pchipUXq(x: [Double], y: [Double], uY: [Double], xq: Double, uXq: Double) throws -> PchipUXqResult<Double> {
    let arena = Arena()
    defer { arena.release() }
    let nX = x.count
    let nY = y.count
    let nUY = uY.count
    let nWork = 3 &* nX
    guard x.count == nX else { throw InterpError(kind: .lengthMismatch, field: "x") }
    guard y.count == nY else { throw InterpError(kind: .lengthMismatch, field: "y") }
    guard uY.count == nUY else { throw InterpError(kind: .lengthMismatch, field: "uY") }
    let ptr_x = try arena.input(x)
    let ptr_y = try arena.input(y)
    let ptr_uY = try arena.input(uY)
    let ptr_work: UnsafeMutablePointer<Double> = try arena.output(nWork)
    let ptr_out: UnsafeMutablePointer<Double> = try arena.output(2)
    let ptr_ruleSwitch: UnsafeMutablePointer<Int32> = try arena.output(1)
    var detail = rm_interp_error_detail()
    let code = rm_interp_pchip_u_xq(ptr_x, nX, ptr_y, nY, ptr_uY, nUY, xq, uXq, ptr_work, nWork, ptr_out, ptr_ruleSwitch, &detail)
    guard code == 0 else { throw InterpError(code: code, detail: detail) }
    let v_out = readArray(ptr_out, 2)
    return PchipUXqResult(result: UncertainValue(value: v_out[0], uncertainty: v_out[1]), ruleSwitch: ptr_ruleSwitch.pointee != 0)
}

/// Akima value with uncertainty; work needs 3*n_x; out: 2 values; *rule_switch is 1 when the slope rule switches.
public func akimaU(x: [Double], y: [Double], uY: [Double], xq: Double) throws -> AkimaUResult<Double> {
    let arena = Arena()
    defer { arena.release() }
    let nX = x.count
    let nY = y.count
    let nUY = uY.count
    let nWork = 3 &* nX
    guard x.count == nX else { throw InterpError(kind: .lengthMismatch, field: "x") }
    guard y.count == nY else { throw InterpError(kind: .lengthMismatch, field: "y") }
    guard uY.count == nUY else { throw InterpError(kind: .lengthMismatch, field: "uY") }
    let ptr_x = try arena.input(x)
    let ptr_y = try arena.input(y)
    let ptr_uY = try arena.input(uY)
    let ptr_work: UnsafeMutablePointer<Double> = try arena.output(nWork)
    let ptr_out: UnsafeMutablePointer<Double> = try arena.output(2)
    let ptr_ruleSwitch: UnsafeMutablePointer<Int32> = try arena.output(1)
    var detail = rm_interp_error_detail()
    let code = rm_interp_akima_u(ptr_x, nX, ptr_y, nY, ptr_uY, nUY, xq, ptr_work, nWork, ptr_out, ptr_ruleSwitch, &detail)
    guard code == 0 else { throw InterpError(code: code, detail: detail) }
    let v_out = readArray(ptr_out, 2)
    return AkimaUResult(result: UncertainValue(value: v_out[0], uncertainty: v_out[1]), ruleSwitch: ptr_ruleSwitch.pointee != 0)
}

/// Akima value with uncertainty of the table and of xq; out: 2 values; *rule_switch as for akima_u.
public func akimaUXq(x: [Double], y: [Double], uY: [Double], xq: Double, uXq: Double) throws -> AkimaUXqResult<Double> {
    let arena = Arena()
    defer { arena.release() }
    let nX = x.count
    let nY = y.count
    let nUY = uY.count
    let nWork = 3 &* nX
    guard x.count == nX else { throw InterpError(kind: .lengthMismatch, field: "x") }
    guard y.count == nY else { throw InterpError(kind: .lengthMismatch, field: "y") }
    guard uY.count == nUY else { throw InterpError(kind: .lengthMismatch, field: "uY") }
    let ptr_x = try arena.input(x)
    let ptr_y = try arena.input(y)
    let ptr_uY = try arena.input(uY)
    let ptr_work: UnsafeMutablePointer<Double> = try arena.output(nWork)
    let ptr_out: UnsafeMutablePointer<Double> = try arena.output(2)
    let ptr_ruleSwitch: UnsafeMutablePointer<Int32> = try arena.output(1)
    var detail = rm_interp_error_detail()
    let code = rm_interp_akima_u_xq(ptr_x, nX, ptr_y, nY, ptr_uY, nUY, xq, uXq, ptr_work, nWork, ptr_out, ptr_ruleSwitch, &detail)
    guard code == 0 else { throw InterpError(code: code, detail: detail) }
    let v_out = readArray(ptr_out, 2)
    return AkimaUXqResult(result: UncertainValue(value: v_out[0], uncertainty: v_out[1]), ruleSwitch: ptr_ruleSwitch.pointee != 0)
}

/// Derivatives and values with uncertainty (float). Every array has its own length n_<name>; the core checks the length rules. Status 0 writes the outputs. Weights of the derivative of order derivative_order at x0 for the nodes: out has n_nodes values.
public func fdWeights(x0: Float, nodes: [Float], derivativeOrder: Int) throws -> [Float] {
    let arena = Arena()
    defer { arena.release() }
    let nNodes = nodes.count
    let nOut = nNodes
    let nWork = nNodes
    guard nodes.count == nNodes else { throw InterpError(kind: .lengthMismatch, field: "nodes") }
    let ptr_nodes = try arena.input(nodes)
    let ptr_out: UnsafeMutablePointer<Float> = try arena.output(nOut)
    let ptr_work: UnsafeMutablePointer<Float> = try arena.output(nWork)
    var detail = rm_interp_error_detail()
    let code = rm_interp_fd_weights_f32(x0, ptr_nodes, nNodes, derivativeOrder, ptr_out, nOut, ptr_work, nWork, &detail)
    guard code == 0 else { throw InterpError(code: code, detail: detail) }
    return readArray(ptr_out, nOut)
}

/// Weights of all orders 0..=max_order: out has (max_order+1)*n_nodes values, row m for order m.
public func fdWeightsAllOrders(x0: Float, nodes: [Float], maxOrder: Int) throws -> [Float] {
    let arena = Arena()
    defer { arena.release() }
    let nNodes = nodes.count
    let nOut = (maxOrder &+ 1) &* nNodes
    guard nodes.count == nNodes else { throw InterpError(kind: .lengthMismatch, field: "nodes") }
    let ptr_nodes = try arena.input(nodes)
    let ptr_out: UnsafeMutablePointer<Float> = try arena.output(nOut)
    var detail = rm_interp_error_detail()
    let code = rm_interp_fd_weights_all_orders_f32(x0, ptr_nodes, nNodes, maxOrder, ptr_out, nOut, &detail)
    guard code == 0 else { throw InterpError(code: code, detail: detail) }
    return readArray(ptr_out, nOut)
}

/// Weights of a standard stencil on spacing 1 (kind 0 central, 1 forward, 2 backward); *count gets the number of points.
public func fdStencilUniform(derivativeOrder: Int, accuracyOrder: Int, kind: StencilKind) throws -> FdStencilUniformResult<Float> {
    let arena = Arena()
    defer { arena.release() }
    let nOut = derivativeOrder &+ accuracyOrder &+ 2
    let ptr_out: UnsafeMutablePointer<Float> = try arena.output(nOut)
    let ptr_count: UnsafeMutablePointer<Int> = try arena.output(1)
    var detail = rm_interp_error_detail()
    let code = rm_interp_fd_stencil_uniform_f32(derivativeOrder, accuracyOrder, kind.rawValue, ptr_out, nOut, ptr_count, &detail)
    guard code == 0 else { throw InterpError(code: code, detail: detail) }
    return FdStencilUniformResult(values: readArray(ptr_out, nOut), count: ptr_count.pointee)
}

/// Derivative of sampled data at every sample: out has n_x values.
public func derivativeSampled(x: [Float], y: [Float], derivativeOrder: Int, points: Int) throws -> [Float] {
    let arena = Arena()
    defer { arena.release() }
    let nX = x.count
    let nY = y.count
    let nOut = nX
    guard x.count == nX else { throw InterpError(kind: .lengthMismatch, field: "x") }
    guard y.count == nY else { throw InterpError(kind: .lengthMismatch, field: "y") }
    let ptr_x = try arena.input(x)
    let ptr_y = try arena.input(y)
    let ptr_out: UnsafeMutablePointer<Float> = try arena.output(nOut)
    var detail = rm_interp_error_detail()
    let code = rm_interp_derivative_sampled_f32(ptr_x, nX, ptr_y, nY, derivativeOrder, points, ptr_out, nOut, &detail)
    guard code == 0 else { throw InterpError(code: code, detail: detail) }
    return readArray(ptr_out, nOut)
}

/// Derivative of sampled data at xq (inside the data); out: 1 value.
public func derivativeAt(x: [Float], y: [Float], xq: Float, derivativeOrder: Int, points: Int) throws -> Float {
    let arena = Arena()
    defer { arena.release() }
    let nX = x.count
    let nY = y.count
    guard x.count == nX else { throw InterpError(kind: .lengthMismatch, field: "x") }
    guard y.count == nY else { throw InterpError(kind: .lengthMismatch, field: "y") }
    let ptr_x = try arena.input(x)
    let ptr_y = try arena.input(y)
    let ptr_out: UnsafeMutablePointer<Float> = try arena.output(1)
    var detail = rm_interp_error_detail()
    let code = rm_interp_derivative_at_f32(ptr_x, nX, ptr_y, nY, xq, derivativeOrder, points, ptr_out, &detail)
    guard code == 0 else { throw InterpError(code: code, detail: detail) }
    return ptr_out.pointee
}

/// Derivative and its uncertainty at every sample: out and out_u have n_x values.
public func derivativeSampledU(x: [Float], y: [Float], uY: [Float], derivativeOrder: Int, points: Int) throws -> DerivativeSampledUResult<Float> {
    let arena = Arena()
    defer { arena.release() }
    let nX = x.count
    let nY = y.count
    let nUY = uY.count
    let nOut = nX
    let nOutU = nX
    guard x.count == nX else { throw InterpError(kind: .lengthMismatch, field: "x") }
    guard y.count == nY else { throw InterpError(kind: .lengthMismatch, field: "y") }
    guard uY.count == nUY else { throw InterpError(kind: .lengthMismatch, field: "uY") }
    let ptr_x = try arena.input(x)
    let ptr_y = try arena.input(y)
    let ptr_uY = try arena.input(uY)
    let ptr_out: UnsafeMutablePointer<Float> = try arena.output(nOut)
    let ptr_outU: UnsafeMutablePointer<Float> = try arena.output(nOutU)
    var detail = rm_interp_error_detail()
    let code = rm_interp_derivative_sampled_u_f32(ptr_x, nX, ptr_y, nY, ptr_uY, nUY, derivativeOrder, points, ptr_out, nOut, ptr_outU, nOutU, &detail)
    guard code == 0 else { throw InterpError(code: code, detail: detail) }
    return DerivativeSampledUResult(values: readArray(ptr_out, nOut), uncertainties: readArray(ptr_outU, nOutU))
}

/// Derivative and its uncertainty at xq; out: 2 values (value, uncertainty).
public func derivativeAtU(x: [Float], y: [Float], uY: [Float], xq: Float, derivativeOrder: Int, points: Int) throws -> UncertainValue<Float> {
    let arena = Arena()
    defer { arena.release() }
    let nX = x.count
    let nY = y.count
    let nUY = uY.count
    guard x.count == nX else { throw InterpError(kind: .lengthMismatch, field: "x") }
    guard y.count == nY else { throw InterpError(kind: .lengthMismatch, field: "y") }
    guard uY.count == nUY else { throw InterpError(kind: .lengthMismatch, field: "uY") }
    let ptr_x = try arena.input(x)
    let ptr_y = try arena.input(y)
    let ptr_uY = try arena.input(uY)
    let ptr_out: UnsafeMutablePointer<Float> = try arena.output(2)
    var detail = rm_interp_error_detail()
    let code = rm_interp_derivative_at_u_f32(ptr_x, nX, ptr_y, nY, ptr_uY, nUY, xq, derivativeOrder, points, ptr_out, &detail)
    guard code == 0 else { throw InterpError(code: code, detail: detail) }
    let v_out = readArray(ptr_out, 2)
    return UncertainValue(value: v_out[0], uncertainty: v_out[1])
}

/// Noise gain sqrt(sum w^2) of a weight table; out: 1 value.
public func noiseGain(weights: [Float]) throws -> Float {
    let arena = Arena()
    defer { arena.release() }
    let nWeights = weights.count
    guard weights.count == nWeights else { throw InterpError(kind: .lengthMismatch, field: "weights") }
    let ptr_weights = try arena.input(weights)
    let ptr_out: UnsafeMutablePointer<Float> = try arena.output(1)
    var detail = rm_interp_error_detail()
    let code = rm_interp_noise_gain_f32(ptr_weights, nWeights, ptr_out, &detail)
    guard code == 0 else { throw InterpError(code: code, detail: detail) }
    return ptr_out.pointee
}

/// Weights of the table values for linear interpolation at xq: out has n_x values.
public func influenceWeightsLinear(x: [Float], xq: Float) throws -> [Float] {
    let arena = Arena()
    defer { arena.release() }
    let nX = x.count
    let nOut = nX
    guard x.count == nX else { throw InterpError(kind: .lengthMismatch, field: "x") }
    let ptr_x = try arena.input(x)
    let ptr_out: UnsafeMutablePointer<Float> = try arena.output(nOut)
    var detail = rm_interp_error_detail()
    let code = rm_interp_influence_weights_linear_f32(ptr_x, nX, xq, ptr_out, nOut, &detail)
    guard code == 0 else { throw InterpError(code: code, detail: detail) }
    return readArray(ptr_out, nOut)
}

/// Weights of the table values for the cubic spline at xq: out has n_x values; work needs 3*n_x.
public func influenceWeightsCubic(x: [Float], end: End = .notAKnot, xq: Float) throws -> [Float] {
    let arena = Arena()
    defer { arena.release() }
    let nX = x.count
    let nOut = nX
    let nWork = 3 &* nX
    guard x.count == nX else { throw InterpError(kind: .lengthMismatch, field: "x") }
    let ptr_x = try arena.input(x)
    let ptr_out: UnsafeMutablePointer<Float> = try arena.output(nOut)
    let ptr_work: UnsafeMutablePointer<Float> = try arena.output(nWork)
    var detail = rm_interp_error_detail()
    let code = rm_interp_influence_weights_cubic_f32(ptr_x, nX, rm_interp_end_f32(kind: end.kind.rawValue, left: Float(end.left), right: Float(end.right)), xq, ptr_out, nOut, ptr_work, nWork, &detail)
    guard code == 0 else { throw InterpError(code: code, detail: detail) }
    return readArray(ptr_out, nOut)
}

/// Linear interpolation with uncertainty from independent u_y; out: 2 values (value, uncertainty).
public func linearU(x: [Float], y: [Float], uY: [Float], xq: Float) throws -> UncertainValue<Float> {
    let arena = Arena()
    defer { arena.release() }
    let nX = x.count
    let nY = y.count
    let nUY = uY.count
    guard x.count == nX else { throw InterpError(kind: .lengthMismatch, field: "x") }
    guard y.count == nY else { throw InterpError(kind: .lengthMismatch, field: "y") }
    guard uY.count == nUY else { throw InterpError(kind: .lengthMismatch, field: "uY") }
    let ptr_x = try arena.input(x)
    let ptr_y = try arena.input(y)
    let ptr_uY = try arena.input(uY)
    let ptr_out: UnsafeMutablePointer<Float> = try arena.output(2)
    var detail = rm_interp_error_detail()
    let code = rm_interp_linear_u_f32(ptr_x, nX, ptr_y, nY, ptr_uY, nUY, xq, ptr_out, &detail)
    guard code == 0 else { throw InterpError(code: code, detail: detail) }
    let v_out = readArray(ptr_out, 2)
    return UncertainValue(value: v_out[0], uncertainty: v_out[1])
}

/// Linear interpolation with uncertainty from a covariance matrix (n_x*n_x, row-major); out: 2 values.
public func linearUCov(x: [Float], y: [Float], cov: [Float], xq: Float) throws -> UncertainValue<Float> {
    let arena = Arena()
    defer { arena.release() }
    let nX = x.count
    let nY = y.count
    let nCov = cov.count
    guard x.count == nX else { throw InterpError(kind: .lengthMismatch, field: "x") }
    guard y.count == nY else { throw InterpError(kind: .lengthMismatch, field: "y") }
    guard cov.count == nCov else { throw InterpError(kind: .lengthMismatch, field: "cov") }
    let ptr_x = try arena.input(x)
    let ptr_y = try arena.input(y)
    let ptr_cov = try arena.input(cov)
    let ptr_out: UnsafeMutablePointer<Float> = try arena.output(2)
    var detail = rm_interp_error_detail()
    let code = rm_interp_linear_u_cov_f32(ptr_x, nX, ptr_y, nY, ptr_cov, nCov, xq, ptr_out, &detail)
    guard code == 0 else { throw InterpError(code: code, detail: detail) }
    let v_out = readArray(ptr_out, 2)
    return UncertainValue(value: v_out[0], uncertainty: v_out[1])
}

/// Linear interpolation with uncertainty of the table and of xq; out: 2 values.
public func linearUXq(x: [Float], y: [Float], uY: [Float], xq: Float, uXq: Float) throws -> UncertainValue<Float> {
    let arena = Arena()
    defer { arena.release() }
    let nX = x.count
    let nY = y.count
    let nUY = uY.count
    guard x.count == nX else { throw InterpError(kind: .lengthMismatch, field: "x") }
    guard y.count == nY else { throw InterpError(kind: .lengthMismatch, field: "y") }
    guard uY.count == nUY else { throw InterpError(kind: .lengthMismatch, field: "uY") }
    let ptr_x = try arena.input(x)
    let ptr_y = try arena.input(y)
    let ptr_uY = try arena.input(uY)
    let ptr_out: UnsafeMutablePointer<Float> = try arena.output(2)
    var detail = rm_interp_error_detail()
    let code = rm_interp_linear_u_xq_f32(ptr_x, nX, ptr_y, nY, ptr_uY, nUY, xq, uXq, ptr_out, &detail)
    guard code == 0 else { throw InterpError(code: code, detail: detail) }
    let v_out = readArray(ptr_out, 2)
    return UncertainValue(value: v_out[0], uncertainty: v_out[1])
}

/// Covariance of the linear values at xq1 and xq2; out: 1 value.
public func covarianceBetweenLinear(x: [Float], uY: [Float], xq1: Float, xq2: Float) throws -> Float {
    let arena = Arena()
    defer { arena.release() }
    let nX = x.count
    let nUY = uY.count
    guard x.count == nX else { throw InterpError(kind: .lengthMismatch, field: "x") }
    guard uY.count == nUY else { throw InterpError(kind: .lengthMismatch, field: "uY") }
    let ptr_x = try arena.input(x)
    let ptr_uY = try arena.input(uY)
    let ptr_out: UnsafeMutablePointer<Float> = try arena.output(1)
    var detail = rm_interp_error_detail()
    let code = rm_interp_covariance_between_linear_f32(ptr_x, nX, ptr_uY, nUY, xq1, xq2, ptr_out, &detail)
    guard code == 0 else { throw InterpError(code: code, detail: detail) }
    return ptr_out.pointee
}

/// Cubic spline value with uncertainty; work needs 4*n_x; out: 2 values.
public func cubicU(x: [Float], y: [Float], uY: [Float], end: End = .notAKnot, xq: Float) throws -> UncertainValue<Float> {
    let arena = Arena()
    defer { arena.release() }
    let nX = x.count
    let nY = y.count
    let nUY = uY.count
    let nWork = 4 &* nX
    guard x.count == nX else { throw InterpError(kind: .lengthMismatch, field: "x") }
    guard y.count == nY else { throw InterpError(kind: .lengthMismatch, field: "y") }
    guard uY.count == nUY else { throw InterpError(kind: .lengthMismatch, field: "uY") }
    let ptr_x = try arena.input(x)
    let ptr_y = try arena.input(y)
    let ptr_uY = try arena.input(uY)
    let ptr_work: UnsafeMutablePointer<Float> = try arena.output(nWork)
    let ptr_out: UnsafeMutablePointer<Float> = try arena.output(2)
    var detail = rm_interp_error_detail()
    let code = rm_interp_cubic_u_f32(ptr_x, nX, ptr_y, nY, ptr_uY, nUY, rm_interp_end_f32(kind: end.kind.rawValue, left: Float(end.left), right: Float(end.right)), xq, ptr_work, nWork, ptr_out, &detail)
    guard code == 0 else { throw InterpError(code: code, detail: detail) }
    let v_out = readArray(ptr_out, 2)
    return UncertainValue(value: v_out[0], uncertainty: v_out[1])
}

/// Cubic spline value with uncertainty from a covariance matrix (n_x*n_x); work needs 4*n_x; out: 2 values.
public func cubicUCov(x: [Float], y: [Float], cov: [Float], end: End = .notAKnot, xq: Float) throws -> UncertainValue<Float> {
    let arena = Arena()
    defer { arena.release() }
    let nX = x.count
    let nY = y.count
    let nCov = cov.count
    let nWork = 4 &* nX
    guard x.count == nX else { throw InterpError(kind: .lengthMismatch, field: "x") }
    guard y.count == nY else { throw InterpError(kind: .lengthMismatch, field: "y") }
    guard cov.count == nCov else { throw InterpError(kind: .lengthMismatch, field: "cov") }
    let ptr_x = try arena.input(x)
    let ptr_y = try arena.input(y)
    let ptr_cov = try arena.input(cov)
    let ptr_work: UnsafeMutablePointer<Float> = try arena.output(nWork)
    let ptr_out: UnsafeMutablePointer<Float> = try arena.output(2)
    var detail = rm_interp_error_detail()
    let code = rm_interp_cubic_u_cov_f32(ptr_x, nX, ptr_y, nY, ptr_cov, nCov, rm_interp_end_f32(kind: end.kind.rawValue, left: Float(end.left), right: Float(end.right)), xq, ptr_work, nWork, ptr_out, &detail)
    guard code == 0 else { throw InterpError(code: code, detail: detail) }
    let v_out = readArray(ptr_out, 2)
    return UncertainValue(value: v_out[0], uncertainty: v_out[1])
}

/// Cubic spline value with uncertainty of the table and of xq; work needs 4*n_x; out: 2 values.
public func cubicUXq(x: [Float], y: [Float], uY: [Float], end: End = .notAKnot, xq: Float, uXq: Float) throws -> UncertainValue<Float> {
    let arena = Arena()
    defer { arena.release() }
    let nX = x.count
    let nY = y.count
    let nUY = uY.count
    let nWork = 4 &* nX
    guard x.count == nX else { throw InterpError(kind: .lengthMismatch, field: "x") }
    guard y.count == nY else { throw InterpError(kind: .lengthMismatch, field: "y") }
    guard uY.count == nUY else { throw InterpError(kind: .lengthMismatch, field: "uY") }
    let ptr_x = try arena.input(x)
    let ptr_y = try arena.input(y)
    let ptr_uY = try arena.input(uY)
    let ptr_work: UnsafeMutablePointer<Float> = try arena.output(nWork)
    let ptr_out: UnsafeMutablePointer<Float> = try arena.output(2)
    var detail = rm_interp_error_detail()
    let code = rm_interp_cubic_u_xq_f32(ptr_x, nX, ptr_y, nY, ptr_uY, nUY, rm_interp_end_f32(kind: end.kind.rawValue, left: Float(end.left), right: Float(end.right)), xq, uXq, ptr_work, nWork, ptr_out, &detail)
    guard code == 0 else { throw InterpError(code: code, detail: detail) }
    let v_out = readArray(ptr_out, 2)
    return UncertainValue(value: v_out[0], uncertainty: v_out[1])
}

/// Covariance of the cubic spline values at xq1 and xq2; work needs 5*n_x; out: 1 value.
public func covarianceBetweenCubic(x: [Float], uY: [Float], end: End = .notAKnot, xq1: Float, xq2: Float) throws -> Float {
    let arena = Arena()
    defer { arena.release() }
    let nX = x.count
    let nUY = uY.count
    let nWork = 5 &* nX
    guard x.count == nX else { throw InterpError(kind: .lengthMismatch, field: "x") }
    guard uY.count == nUY else { throw InterpError(kind: .lengthMismatch, field: "uY") }
    let ptr_x = try arena.input(x)
    let ptr_uY = try arena.input(uY)
    let ptr_work: UnsafeMutablePointer<Float> = try arena.output(nWork)
    let ptr_out: UnsafeMutablePointer<Float> = try arena.output(1)
    var detail = rm_interp_error_detail()
    let code = rm_interp_covariance_between_cubic_f32(ptr_x, nX, ptr_uY, nUY, rm_interp_end_f32(kind: end.kind.rawValue, left: Float(end.left), right: Float(end.right)), xq1, xq2, ptr_work, nWork, ptr_out, &detail)
    guard code == 0 else { throw InterpError(code: code, detail: detail) }
    return ptr_out.pointee
}

/// PCHIP value with uncertainty; work needs 3*n_x; out: 2 values; *rule_switch is 1 when the slope rule switches.
public func pchipU(x: [Float], y: [Float], uY: [Float], xq: Float) throws -> PchipUResult<Float> {
    let arena = Arena()
    defer { arena.release() }
    let nX = x.count
    let nY = y.count
    let nUY = uY.count
    let nWork = 3 &* nX
    guard x.count == nX else { throw InterpError(kind: .lengthMismatch, field: "x") }
    guard y.count == nY else { throw InterpError(kind: .lengthMismatch, field: "y") }
    guard uY.count == nUY else { throw InterpError(kind: .lengthMismatch, field: "uY") }
    let ptr_x = try arena.input(x)
    let ptr_y = try arena.input(y)
    let ptr_uY = try arena.input(uY)
    let ptr_work: UnsafeMutablePointer<Float> = try arena.output(nWork)
    let ptr_out: UnsafeMutablePointer<Float> = try arena.output(2)
    let ptr_ruleSwitch: UnsafeMutablePointer<Int32> = try arena.output(1)
    var detail = rm_interp_error_detail()
    let code = rm_interp_pchip_u_f32(ptr_x, nX, ptr_y, nY, ptr_uY, nUY, xq, ptr_work, nWork, ptr_out, ptr_ruleSwitch, &detail)
    guard code == 0 else { throw InterpError(code: code, detail: detail) }
    let v_out = readArray(ptr_out, 2)
    return PchipUResult(result: UncertainValue(value: v_out[0], uncertainty: v_out[1]), ruleSwitch: ptr_ruleSwitch.pointee != 0)
}

/// PCHIP value with uncertainty of the table and of xq; out: 2 values; *rule_switch as for pchip_u.
public func pchipUXq(x: [Float], y: [Float], uY: [Float], xq: Float, uXq: Float) throws -> PchipUXqResult<Float> {
    let arena = Arena()
    defer { arena.release() }
    let nX = x.count
    let nY = y.count
    let nUY = uY.count
    let nWork = 3 &* nX
    guard x.count == nX else { throw InterpError(kind: .lengthMismatch, field: "x") }
    guard y.count == nY else { throw InterpError(kind: .lengthMismatch, field: "y") }
    guard uY.count == nUY else { throw InterpError(kind: .lengthMismatch, field: "uY") }
    let ptr_x = try arena.input(x)
    let ptr_y = try arena.input(y)
    let ptr_uY = try arena.input(uY)
    let ptr_work: UnsafeMutablePointer<Float> = try arena.output(nWork)
    let ptr_out: UnsafeMutablePointer<Float> = try arena.output(2)
    let ptr_ruleSwitch: UnsafeMutablePointer<Int32> = try arena.output(1)
    var detail = rm_interp_error_detail()
    let code = rm_interp_pchip_u_xq_f32(ptr_x, nX, ptr_y, nY, ptr_uY, nUY, xq, uXq, ptr_work, nWork, ptr_out, ptr_ruleSwitch, &detail)
    guard code == 0 else { throw InterpError(code: code, detail: detail) }
    let v_out = readArray(ptr_out, 2)
    return PchipUXqResult(result: UncertainValue(value: v_out[0], uncertainty: v_out[1]), ruleSwitch: ptr_ruleSwitch.pointee != 0)
}

/// Akima value with uncertainty; work needs 3*n_x; out: 2 values; *rule_switch is 1 when the slope rule switches.
public func akimaU(x: [Float], y: [Float], uY: [Float], xq: Float) throws -> AkimaUResult<Float> {
    let arena = Arena()
    defer { arena.release() }
    let nX = x.count
    let nY = y.count
    let nUY = uY.count
    let nWork = 3 &* nX
    guard x.count == nX else { throw InterpError(kind: .lengthMismatch, field: "x") }
    guard y.count == nY else { throw InterpError(kind: .lengthMismatch, field: "y") }
    guard uY.count == nUY else { throw InterpError(kind: .lengthMismatch, field: "uY") }
    let ptr_x = try arena.input(x)
    let ptr_y = try arena.input(y)
    let ptr_uY = try arena.input(uY)
    let ptr_work: UnsafeMutablePointer<Float> = try arena.output(nWork)
    let ptr_out: UnsafeMutablePointer<Float> = try arena.output(2)
    let ptr_ruleSwitch: UnsafeMutablePointer<Int32> = try arena.output(1)
    var detail = rm_interp_error_detail()
    let code = rm_interp_akima_u_f32(ptr_x, nX, ptr_y, nY, ptr_uY, nUY, xq, ptr_work, nWork, ptr_out, ptr_ruleSwitch, &detail)
    guard code == 0 else { throw InterpError(code: code, detail: detail) }
    let v_out = readArray(ptr_out, 2)
    return AkimaUResult(result: UncertainValue(value: v_out[0], uncertainty: v_out[1]), ruleSwitch: ptr_ruleSwitch.pointee != 0)
}

/// Akima value with uncertainty of the table and of xq; out: 2 values; *rule_switch as for akima_u.
public func akimaUXq(x: [Float], y: [Float], uY: [Float], xq: Float, uXq: Float) throws -> AkimaUXqResult<Float> {
    let arena = Arena()
    defer { arena.release() }
    let nX = x.count
    let nY = y.count
    let nUY = uY.count
    let nWork = 3 &* nX
    guard x.count == nX else { throw InterpError(kind: .lengthMismatch, field: "x") }
    guard y.count == nY else { throw InterpError(kind: .lengthMismatch, field: "y") }
    guard uY.count == nUY else { throw InterpError(kind: .lengthMismatch, field: "uY") }
    let ptr_x = try arena.input(x)
    let ptr_y = try arena.input(y)
    let ptr_uY = try arena.input(uY)
    let ptr_work: UnsafeMutablePointer<Float> = try arena.output(nWork)
    let ptr_out: UnsafeMutablePointer<Float> = try arena.output(2)
    let ptr_ruleSwitch: UnsafeMutablePointer<Int32> = try arena.output(1)
    var detail = rm_interp_error_detail()
    let code = rm_interp_akima_u_xq_f32(ptr_x, nX, ptr_y, nY, ptr_uY, nUY, xq, uXq, ptr_work, nWork, ptr_out, ptr_ruleSwitch, &detail)
    guard code == 0 else { throw InterpError(code: code, detail: detail) }
    let v_out = readArray(ptr_out, 2)
    return AkimaUXqResult(result: UncertainValue(value: v_out[0], uncertainty: v_out[1]), ruleSwitch: ptr_ruleSwitch.pointee != 0)
}

/// Floater-Hormann rational interpolation (double): x/y/w: n each; no poles for any real t. extrapolate: 0 error, 1 formula past the ends. x: n; w: n (output); d: blending degree, d <= n-1.
public func floaterHormannWeights(x: [Double], d: Int) throws -> [Double] {
    let arena = Arena()
    defer { arena.release() }
    let n = x.count
    guard x.count == n else { throw InterpError(kind: .lengthMismatch, field: "x") }
    let ptr_x = try arena.input(x)
    let ptr_w: UnsafeMutablePointer<Double> = try arena.output(n)
    var detail = rm_interp_error_detail()
    let code = rm_interp_floater_hormann_weights(ptr_x, n, d, ptr_w, &detail)
    guard code == 0 else { throw InterpError(code: code, detail: detail) }
    return readArray(ptr_w, n)
}

/// x/y/w: n each; out: 1.
public func barycentricRationalEval(x: [Double], y: [Double], w: [Double], t: Double, extrapolate: Extrapolate = .error) throws -> Double {
    let arena = Arena()
    defer { arena.release() }
    let n = w.count
    guard x.count == n else { throw InterpError(kind: .lengthMismatch, field: "x") }
    guard y.count == n else { throw InterpError(kind: .lengthMismatch, field: "y") }
    guard w.count == n else { throw InterpError(kind: .lengthMismatch, field: "w") }
    let ptr_x = try arena.input(x)
    let ptr_y = try arena.input(y)
    let ptr_w = try arena.input(w)
    let ptr_out: UnsafeMutablePointer<Double> = try arena.output(1)
    var detail = rm_interp_error_detail()
    let code = rm_interp_barycentric_rational_eval(ptr_x, ptr_y, ptr_w, n, t, extrapolate.rawValue, ptr_out, &detail)
    guard code == 0 else { throw InterpError(code: code, detail: detail) }
    return ptr_out.pointee
}

/// x/y/w: n each; out: 1 (first derivative).
public func barycentricRationalDerivative(x: [Double], y: [Double], w: [Double], t: Double, extrapolate: Extrapolate = .error) throws -> Double {
    let arena = Arena()
    defer { arena.release() }
    let n = w.count
    guard x.count == n else { throw InterpError(kind: .lengthMismatch, field: "x") }
    guard y.count == n else { throw InterpError(kind: .lengthMismatch, field: "y") }
    guard w.count == n else { throw InterpError(kind: .lengthMismatch, field: "w") }
    let ptr_x = try arena.input(x)
    let ptr_y = try arena.input(y)
    let ptr_w = try arena.input(w)
    let ptr_out: UnsafeMutablePointer<Double> = try arena.output(1)
    var detail = rm_interp_error_detail()
    let code = rm_interp_barycentric_rational_derivative(ptr_x, ptr_y, ptr_w, n, t, extrapolate.rawValue, ptr_out, &detail)
    guard code == 0 else { throw InterpError(code: code, detail: detail) }
    return ptr_out.pointee
}

/// x/y: n each; w: n (work, receives the weights); out: 1.
public func floaterHormann(x: [Double], y: [Double], d: Int, t: Double, extrapolate: Extrapolate = .error) throws -> Double {
    let arena = Arena()
    defer { arena.release() }
    let n = y.count
    guard x.count == n else { throw InterpError(kind: .lengthMismatch, field: "x") }
    guard y.count == n else { throw InterpError(kind: .lengthMismatch, field: "y") }
    let ptr_x = try arena.input(x)
    let ptr_y = try arena.input(y)
    let ptr_w: UnsafeMutablePointer<Double> = try arena.output(n)
    let ptr_out: UnsafeMutablePointer<Double> = try arena.output(1)
    var detail = rm_interp_error_detail()
    let code = rm_interp_floater_hormann(ptr_x, ptr_y, n, d, ptr_w, t, extrapolate.rawValue, ptr_out, &detail)
    guard code == 0 else { throw InterpError(code: code, detail: detail) }
    return ptr_out.pointee
}

/// Floater-Hormann rational interpolation (float): x/y/w: n each; no poles for any real t. extrapolate: 0 error, 1 formula past the ends. x: n; w: n (output); d: blending degree, d <= n-1.
public func floaterHormannWeights(x: [Float], d: Int) throws -> [Float] {
    let arena = Arena()
    defer { arena.release() }
    let n = x.count
    guard x.count == n else { throw InterpError(kind: .lengthMismatch, field: "x") }
    let ptr_x = try arena.input(x)
    let ptr_w: UnsafeMutablePointer<Float> = try arena.output(n)
    var detail = rm_interp_error_detail()
    let code = rm_interp_floater_hormann_weights_f32(ptr_x, n, d, ptr_w, &detail)
    guard code == 0 else { throw InterpError(code: code, detail: detail) }
    return readArray(ptr_w, n)
}

/// x/y/w: n each; out: 1.
public func barycentricRationalEval(x: [Float], y: [Float], w: [Float], t: Float, extrapolate: Extrapolate = .error) throws -> Float {
    let arena = Arena()
    defer { arena.release() }
    let n = w.count
    guard x.count == n else { throw InterpError(kind: .lengthMismatch, field: "x") }
    guard y.count == n else { throw InterpError(kind: .lengthMismatch, field: "y") }
    guard w.count == n else { throw InterpError(kind: .lengthMismatch, field: "w") }
    let ptr_x = try arena.input(x)
    let ptr_y = try arena.input(y)
    let ptr_w = try arena.input(w)
    let ptr_out: UnsafeMutablePointer<Float> = try arena.output(1)
    var detail = rm_interp_error_detail()
    let code = rm_interp_barycentric_rational_eval_f32(ptr_x, ptr_y, ptr_w, n, t, extrapolate.rawValue, ptr_out, &detail)
    guard code == 0 else { throw InterpError(code: code, detail: detail) }
    return ptr_out.pointee
}

/// x/y/w: n each; out: 1 (first derivative).
public func barycentricRationalDerivative(x: [Float], y: [Float], w: [Float], t: Float, extrapolate: Extrapolate = .error) throws -> Float {
    let arena = Arena()
    defer { arena.release() }
    let n = w.count
    guard x.count == n else { throw InterpError(kind: .lengthMismatch, field: "x") }
    guard y.count == n else { throw InterpError(kind: .lengthMismatch, field: "y") }
    guard w.count == n else { throw InterpError(kind: .lengthMismatch, field: "w") }
    let ptr_x = try arena.input(x)
    let ptr_y = try arena.input(y)
    let ptr_w = try arena.input(w)
    let ptr_out: UnsafeMutablePointer<Float> = try arena.output(1)
    var detail = rm_interp_error_detail()
    let code = rm_interp_barycentric_rational_derivative_f32(ptr_x, ptr_y, ptr_w, n, t, extrapolate.rawValue, ptr_out, &detail)
    guard code == 0 else { throw InterpError(code: code, detail: detail) }
    return ptr_out.pointee
}

/// x/y: n each; w: n (work, receives the weights); out: 1.
public func floaterHormann(x: [Float], y: [Float], d: Int, t: Float, extrapolate: Extrapolate = .error) throws -> Float {
    let arena = Arena()
    defer { arena.release() }
    let n = y.count
    guard x.count == n else { throw InterpError(kind: .lengthMismatch, field: "x") }
    guard y.count == n else { throw InterpError(kind: .lengthMismatch, field: "y") }
    let ptr_x = try arena.input(x)
    let ptr_y = try arena.input(y)
    let ptr_w: UnsafeMutablePointer<Float> = try arena.output(n)
    let ptr_out: UnsafeMutablePointer<Float> = try arena.output(1)
    var detail = rm_interp_error_detail()
    let code = rm_interp_floater_hormann_f32(ptr_x, ptr_y, n, d, ptr_w, t, extrapolate.rawValue, ptr_out, &detail)
    guard code == 0 else { throw InterpError(code: code, detail: detail) }
    return ptr_out.pointee
}

/// Lengths for the grid and scattered functions (no status; SIZE_MAX on overflow or a bad kernel code).
public func tricubicSlopesLen(nx: Int, ny: Int, nw: Int) -> Int? {
    let v = rm_interp_tricubic_slopes_len(nx, ny, nw)
    return v < 0 ? nil : v
}

/// 
public func rbfTailLen(kernel: RbfKernel, dim: Int) -> Int? {
    let v = rm_interp_rbf_tail_len(kernel.rawValue, dim)
    return v < 0 ? nil : v
}

/// 
public func rbfCoefLen(kernel: RbfKernel, dim: Int, n: Int) -> Int? {
    let v = rm_interp_rbf_coef_len(kernel.rawValue, dim, n)
    return v < 0 ? nil : v
}

/// 
public func rbfWorkLen(kernel: RbfKernel, dim: Int, n: Int) -> Int? {
    let v = rm_interp_rbf_work_len(kernel.rawValue, dim, n)
    return v < 0 ? nil : v
}

/// Grids in 3 and more dimensions (T): axes holds every axis one after the other; axis_len has ndim lengths (1 to 8 axes). z: row-major, last axis fastest. outside: 0 error, 1 edge, 2 extend. p: ndim values.
public func linearNd(axes: [Double], axisLen: [Int], z: [Double], p: [Double], outside: Outside = .error) throws -> Double {
    let arena = Arena()
    defer { arena.release() }
    let ndim = axisLen.count
    let nz = z.count
    let np = p.count
    guard axes.count == axisLen.reduce(0, &+) else { throw InterpError(kind: .lengthMismatch, field: "axes") }
    guard axisLen.count == ndim else { throw InterpError(kind: .lengthMismatch, field: "axisLen") }
    guard z.count == nz else { throw InterpError(kind: .lengthMismatch, field: "z") }
    guard p.count == np else { throw InterpError(kind: .lengthMismatch, field: "p") }
    let ptr_axes = try arena.input(axes)
    let ptr_axisLen = try arena.input(axisLen)
    let ptr_z = try arena.input(z)
    let ptr_p = try arena.input(p)
    let ptr_out: UnsafeMutablePointer<Double> = try arena.output(1)
    var detail = rm_interp_error_detail()
    let code = rm_interp_linear_nd(ptr_axes, ptr_axisLen, ndim, ptr_z, nz, ptr_p, np, outside.rawValue, ptr_out, &detail)
    guard code == 0 else { throw InterpError(code: code, detail: detail) }
    return ptr_out.pointee
}

/// As rm_interp_linear_nd; grad: ngrad = ndim partial derivatives.
public func linearNdGrad(axes: [Double], axisLen: [Int], z: [Double], p: [Double], outside: Outside = .error) throws -> LinearNdGradResult<Double> {
    let arena = Arena()
    defer { arena.release() }
    let ndim = axisLen.count
    let nz = z.count
    let np = p.count
    let ngrad = ndim
    guard axes.count == axisLen.reduce(0, &+) else { throw InterpError(kind: .lengthMismatch, field: "axes") }
    guard axisLen.count == ndim else { throw InterpError(kind: .lengthMismatch, field: "axisLen") }
    guard z.count == nz else { throw InterpError(kind: .lengthMismatch, field: "z") }
    guard p.count == np else { throw InterpError(kind: .lengthMismatch, field: "p") }
    let ptr_axes = try arena.input(axes)
    let ptr_axisLen = try arena.input(axisLen)
    let ptr_z = try arena.input(z)
    let ptr_p = try arena.input(p)
    let ptr_out: UnsafeMutablePointer<Double> = try arena.output(1)
    let ptr_grad: UnsafeMutablePointer<Double> = try arena.output(ngrad)
    var detail = rm_interp_error_detail()
    let code = rm_interp_linear_nd_grad(ptr_axes, ptr_axisLen, ndim, ptr_z, nz, ptr_p, np, outside.rawValue, ptr_out, ptr_grad, ngrad, &detail)
    guard code == 0 else { throw InterpError(code: code, detail: detail) }
    return LinearNdGradResult(value: ptr_out.pointee, grad: readArray(ptr_grad, ngrad))
}

/// p: 3 values; out: 4 values (value, d/dx, d/dy, d/dw). z[(i*ny + j)*nw + k].
public func linear3(x: [Double], y: [Double], w: [Double], z: [Double], p: [Double], outside: Outside = .error) throws -> Surface3<Double> {
    let arena = Arena()
    defer { arena.release() }
    let nx = x.count
    let ny = y.count
    let nw = w.count
    let nz = z.count
    guard x.count == nx else { throw InterpError(kind: .lengthMismatch, field: "x") }
    guard y.count == ny else { throw InterpError(kind: .lengthMismatch, field: "y") }
    guard w.count == nw else { throw InterpError(kind: .lengthMismatch, field: "w") }
    guard z.count == nz else { throw InterpError(kind: .lengthMismatch, field: "z") }
    guard p.count == 3 else { throw InterpError(kind: .lengthMismatch, field: "p") }
    let ptr_x = try arena.input(x)
    let ptr_y = try arena.input(y)
    let ptr_w = try arena.input(w)
    let ptr_z = try arena.input(z)
    let ptr_p = try arena.input(p)
    let ptr_out: UnsafeMutablePointer<Double> = try arena.output(4)
    var detail = rm_interp_error_detail()
    let code = rm_interp_linear3(ptr_x, nx, ptr_y, ny, ptr_w, nw, ptr_z, nz, ptr_p, outside.rawValue, ptr_out, &detail)
    guard code == 0 else { throw InterpError(code: code, detail: detail) }
    let v_out = readArray(ptr_out, 4)
    return Surface3(value: v_out[0], dx: v_out[1], dy: v_out[2], dw: v_out[3])
}

/// Value of the nearest knot; out: 1.
public func nearestNd(axes: [Double], axisLen: [Int], z: [Double], p: [Double], outside: Outside = .error) throws -> Double {
    let arena = Arena()
    defer { arena.release() }
    let ndim = axisLen.count
    let nz = z.count
    let np = p.count
    guard axes.count == axisLen.reduce(0, &+) else { throw InterpError(kind: .lengthMismatch, field: "axes") }
    guard axisLen.count == ndim else { throw InterpError(kind: .lengthMismatch, field: "axisLen") }
    guard z.count == nz else { throw InterpError(kind: .lengthMismatch, field: "z") }
    guard p.count == np else { throw InterpError(kind: .lengthMismatch, field: "p") }
    let ptr_axes = try arena.input(axes)
    let ptr_axisLen = try arena.input(axisLen)
    let ptr_z = try arena.input(z)
    let ptr_p = try arena.input(p)
    let ptr_out: UnsafeMutablePointer<Double> = try arena.output(1)
    var detail = rm_interp_error_detail()
    let code = rm_interp_nearest_nd(ptr_axes, ptr_axisLen, ndim, ptr_z, nz, ptr_p, np, outside.rawValue, ptr_out, &detail)
    guard code == 0 else { throw InterpError(code: code, detail: detail) }
    return ptr_out.pointee
}

/// slopes: nslopes >= rm_interp_tricubic_slopes_len(nx, ny, nw); work: nwork >= 3 * longest axis.
public func tricubicSlopes(x: [Double], y: [Double], w: [Double], z: [Double]) throws -> [Double] {
    let arena = Arena()
    defer { arena.release() }
    let nx = x.count
    let ny = y.count
    let nw = w.count
    let nz = z.count
    let nwork = 3 &* max(nx, ny, nw)
    let nslopes = Int(rm_interp_tricubic_slopes_len(nx, ny, nw))
    guard x.count == nx else { throw InterpError(kind: .lengthMismatch, field: "x") }
    guard y.count == ny else { throw InterpError(kind: .lengthMismatch, field: "y") }
    guard w.count == nw else { throw InterpError(kind: .lengthMismatch, field: "w") }
    guard z.count == nz else { throw InterpError(kind: .lengthMismatch, field: "z") }
    let ptr_x = try arena.input(x)
    let ptr_y = try arena.input(y)
    let ptr_w = try arena.input(w)
    let ptr_z = try arena.input(z)
    let ptr_work: UnsafeMutablePointer<Double> = try arena.output(nwork)
    let ptr_slopes: UnsafeMutablePointer<Double> = try arena.output(nslopes)
    var detail = rm_interp_error_detail()
    let code = rm_interp_tricubic_slopes(ptr_x, nx, ptr_y, ny, ptr_w, nw, ptr_z, nz, ptr_work, nwork, ptr_slopes, nslopes, &detail)
    guard code == 0 else { throw InterpError(code: code, detail: detail) }
    return readArray(ptr_slopes, nslopes)
}

/// p: 3 values; out: 4 values (value, d/dx, d/dy, d/dw).
public func tricubic(x: [Double], y: [Double], w: [Double], z: [Double], slopes: [Double], p: [Double], outside: Outside = .error) throws -> Surface3<Double> {
    let arena = Arena()
    defer { arena.release() }
    let nx = x.count
    let ny = y.count
    let nw = w.count
    let nz = z.count
    let nslopes = slopes.count
    guard x.count == nx else { throw InterpError(kind: .lengthMismatch, field: "x") }
    guard y.count == ny else { throw InterpError(kind: .lengthMismatch, field: "y") }
    guard w.count == nw else { throw InterpError(kind: .lengthMismatch, field: "w") }
    guard z.count == nz else { throw InterpError(kind: .lengthMismatch, field: "z") }
    guard slopes.count == nslopes else { throw InterpError(kind: .lengthMismatch, field: "slopes") }
    guard p.count == 3 else { throw InterpError(kind: .lengthMismatch, field: "p") }
    let ptr_x = try arena.input(x)
    let ptr_y = try arena.input(y)
    let ptr_w = try arena.input(w)
    let ptr_z = try arena.input(z)
    let ptr_slopes = try arena.input(slopes)
    let ptr_p = try arena.input(p)
    let ptr_out: UnsafeMutablePointer<Double> = try arena.output(4)
    var detail = rm_interp_error_detail()
    let code = rm_interp_tricubic(ptr_x, nx, ptr_y, ny, ptr_w, nw, ptr_z, nz, ptr_slopes, nslopes, ptr_p, outside.rawValue, ptr_out, &detail)
    guard code == 0 else { throw InterpError(code: code, detail: detail) }
    let v_out = readArray(ptr_out, 4)
    return Surface3(value: v_out[0], dx: v_out[1], dy: v_out[2], dw: v_out[3])
}

/// Scattered points (T): kernel 0 thin-plate, 1 cubic, 2 Gaussian, 3 multiquadric; dim 1 to 3; pts: n*dim, point by point. work: nwork >= rm_interp_rbf_work_len; coef: ncoef >= rm_interp_rbf_coef_len; cond: 1 (condition estimate).
public func rbfFit(kernel: RbfKernel, dim: Int, pts: [Double], y: [Double], shape: Double, smoothing: Double) throws -> RbfFitResult<Double> {
    let arena = Arena()
    defer { arena.release() }
    let n = y.count
    let nwork = Int(rm_interp_rbf_work_len(kernel.rawValue, dim, n))
    let ncoef = Int(rm_interp_rbf_coef_len(kernel.rawValue, dim, n))
    guard pts.count == n &* dim else { throw InterpError(kind: .lengthMismatch, field: "pts") }
    guard y.count == n else { throw InterpError(kind: .lengthMismatch, field: "y") }
    let ptr_pts = try arena.input(pts)
    let ptr_y = try arena.input(y)
    let ptr_work: UnsafeMutablePointer<Double> = try arena.output(nwork)
    let ptr_coef: UnsafeMutablePointer<Double> = try arena.output(ncoef)
    let ptr_cond: UnsafeMutablePointer<Double> = try arena.output(1)
    var detail = rm_interp_error_detail()
    let code = rm_interp_rbf_fit(kernel.rawValue, dim, ptr_pts, ptr_y, n, shape, smoothing, ptr_work, nwork, ptr_coef, ncoef, ptr_cond, &detail)
    guard code == 0 else { throw InterpError(code: code, detail: detail) }
    return RbfFitResult(coef: readArray(ptr_coef, ncoef), cond: ptr_cond.pointee)
}

/// coef from rm_interp_rbf_fit; p: dim values; out: 1.
public func rbfValue(kernel: RbfKernel, dim: Int, pts: [Double], coef: [Double], shape: Double, p: [Double]) throws -> Double {
    let arena = Arena()
    defer { arena.release() }
    let n = dim > 0 ? pts.count / dim : 0
    let ncoef = coef.count
    guard pts.count == n &* dim else { throw InterpError(kind: .lengthMismatch, field: "pts") }
    guard coef.count == ncoef else { throw InterpError(kind: .lengthMismatch, field: "coef") }
    guard p.count == dim else { throw InterpError(kind: .lengthMismatch, field: "p") }
    let ptr_pts = try arena.input(pts)
    let ptr_coef = try arena.input(coef)
    let ptr_p = try arena.input(p)
    let ptr_out: UnsafeMutablePointer<Double> = try arena.output(1)
    var detail = rm_interp_error_detail()
    let code = rm_interp_rbf_value(kernel.rawValue, dim, ptr_pts, n, ptr_coef, ncoef, shape, ptr_p, ptr_out, &detail)
    guard code == 0 else { throw InterpError(code: code, detail: detail) }
    return ptr_out.pointee
}

/// Inverse-distance weighting; power: 1 or more; out: 1.
public func idwValue(dim: Int, pts: [Double], y: [Double], power: UInt32, p: [Double]) throws -> Double {
    let arena = Arena()
    defer { arena.release() }
    let n = y.count
    guard pts.count == n &* dim else { throw InterpError(kind: .lengthMismatch, field: "pts") }
    guard y.count == n else { throw InterpError(kind: .lengthMismatch, field: "y") }
    guard p.count == dim else { throw InterpError(kind: .lengthMismatch, field: "p") }
    let ptr_pts = try arena.input(pts)
    let ptr_y = try arena.input(y)
    let ptr_p = try arena.input(p)
    let ptr_out: UnsafeMutablePointer<Double> = try arena.output(1)
    var detail = rm_interp_error_detail()
    let code = rm_interp_idw_value(dim, ptr_pts, ptr_y, n, power, ptr_p, ptr_out, &detail)
    guard code == 0 else { throw InterpError(code: code, detail: detail) }
    return ptr_out.pointee
}

/// Grids in 3 and more dimensions (float): axes holds every axis one after the other; axis_len has ndim lengths (1 to 8 axes). z: row-major, last axis fastest. outside: 0 error, 1 edge, 2 extend. p: ndim values.
public func linearNd(axes: [Float], axisLen: [Int], z: [Float], p: [Float], outside: Outside = .error) throws -> Float {
    let arena = Arena()
    defer { arena.release() }
    let ndim = axisLen.count
    let nz = z.count
    let np = p.count
    guard axes.count == axisLen.reduce(0, &+) else { throw InterpError(kind: .lengthMismatch, field: "axes") }
    guard axisLen.count == ndim else { throw InterpError(kind: .lengthMismatch, field: "axisLen") }
    guard z.count == nz else { throw InterpError(kind: .lengthMismatch, field: "z") }
    guard p.count == np else { throw InterpError(kind: .lengthMismatch, field: "p") }
    let ptr_axes = try arena.input(axes)
    let ptr_axisLen = try arena.input(axisLen)
    let ptr_z = try arena.input(z)
    let ptr_p = try arena.input(p)
    let ptr_out: UnsafeMutablePointer<Float> = try arena.output(1)
    var detail = rm_interp_error_detail()
    let code = rm_interp_linear_nd_f32(ptr_axes, ptr_axisLen, ndim, ptr_z, nz, ptr_p, np, outside.rawValue, ptr_out, &detail)
    guard code == 0 else { throw InterpError(code: code, detail: detail) }
    return ptr_out.pointee
}

/// As rm_interp_linear_nd; grad: ngrad = ndim partial derivatives.
public func linearNdGrad(axes: [Float], axisLen: [Int], z: [Float], p: [Float], outside: Outside = .error) throws -> LinearNdGradResult<Float> {
    let arena = Arena()
    defer { arena.release() }
    let ndim = axisLen.count
    let nz = z.count
    let np = p.count
    let ngrad = ndim
    guard axes.count == axisLen.reduce(0, &+) else { throw InterpError(kind: .lengthMismatch, field: "axes") }
    guard axisLen.count == ndim else { throw InterpError(kind: .lengthMismatch, field: "axisLen") }
    guard z.count == nz else { throw InterpError(kind: .lengthMismatch, field: "z") }
    guard p.count == np else { throw InterpError(kind: .lengthMismatch, field: "p") }
    let ptr_axes = try arena.input(axes)
    let ptr_axisLen = try arena.input(axisLen)
    let ptr_z = try arena.input(z)
    let ptr_p = try arena.input(p)
    let ptr_out: UnsafeMutablePointer<Float> = try arena.output(1)
    let ptr_grad: UnsafeMutablePointer<Float> = try arena.output(ngrad)
    var detail = rm_interp_error_detail()
    let code = rm_interp_linear_nd_grad_f32(ptr_axes, ptr_axisLen, ndim, ptr_z, nz, ptr_p, np, outside.rawValue, ptr_out, ptr_grad, ngrad, &detail)
    guard code == 0 else { throw InterpError(code: code, detail: detail) }
    return LinearNdGradResult(value: ptr_out.pointee, grad: readArray(ptr_grad, ngrad))
}

/// p: 3 values; out: 4 values (value, d/dx, d/dy, d/dw). z[(i*ny + j)*nw + k].
public func linear3(x: [Float], y: [Float], w: [Float], z: [Float], p: [Float], outside: Outside = .error) throws -> Surface3<Float> {
    let arena = Arena()
    defer { arena.release() }
    let nx = x.count
    let ny = y.count
    let nw = w.count
    let nz = z.count
    guard x.count == nx else { throw InterpError(kind: .lengthMismatch, field: "x") }
    guard y.count == ny else { throw InterpError(kind: .lengthMismatch, field: "y") }
    guard w.count == nw else { throw InterpError(kind: .lengthMismatch, field: "w") }
    guard z.count == nz else { throw InterpError(kind: .lengthMismatch, field: "z") }
    guard p.count == 3 else { throw InterpError(kind: .lengthMismatch, field: "p") }
    let ptr_x = try arena.input(x)
    let ptr_y = try arena.input(y)
    let ptr_w = try arena.input(w)
    let ptr_z = try arena.input(z)
    let ptr_p = try arena.input(p)
    let ptr_out: UnsafeMutablePointer<Float> = try arena.output(4)
    var detail = rm_interp_error_detail()
    let code = rm_interp_linear3_f32(ptr_x, nx, ptr_y, ny, ptr_w, nw, ptr_z, nz, ptr_p, outside.rawValue, ptr_out, &detail)
    guard code == 0 else { throw InterpError(code: code, detail: detail) }
    let v_out = readArray(ptr_out, 4)
    return Surface3(value: v_out[0], dx: v_out[1], dy: v_out[2], dw: v_out[3])
}

/// Value of the nearest knot; out: 1.
public func nearestNd(axes: [Float], axisLen: [Int], z: [Float], p: [Float], outside: Outside = .error) throws -> Float {
    let arena = Arena()
    defer { arena.release() }
    let ndim = axisLen.count
    let nz = z.count
    let np = p.count
    guard axes.count == axisLen.reduce(0, &+) else { throw InterpError(kind: .lengthMismatch, field: "axes") }
    guard axisLen.count == ndim else { throw InterpError(kind: .lengthMismatch, field: "axisLen") }
    guard z.count == nz else { throw InterpError(kind: .lengthMismatch, field: "z") }
    guard p.count == np else { throw InterpError(kind: .lengthMismatch, field: "p") }
    let ptr_axes = try arena.input(axes)
    let ptr_axisLen = try arena.input(axisLen)
    let ptr_z = try arena.input(z)
    let ptr_p = try arena.input(p)
    let ptr_out: UnsafeMutablePointer<Float> = try arena.output(1)
    var detail = rm_interp_error_detail()
    let code = rm_interp_nearest_nd_f32(ptr_axes, ptr_axisLen, ndim, ptr_z, nz, ptr_p, np, outside.rawValue, ptr_out, &detail)
    guard code == 0 else { throw InterpError(code: code, detail: detail) }
    return ptr_out.pointee
}

/// slopes: nslopes >= rm_interp_tricubic_slopes_len(nx, ny, nw); work: nwork >= 3 * longest axis.
public func tricubicSlopes(x: [Float], y: [Float], w: [Float], z: [Float]) throws -> [Float] {
    let arena = Arena()
    defer { arena.release() }
    let nx = x.count
    let ny = y.count
    let nw = w.count
    let nz = z.count
    let nwork = 3 &* max(nx, ny, nw)
    let nslopes = Int(rm_interp_tricubic_slopes_len(nx, ny, nw))
    guard x.count == nx else { throw InterpError(kind: .lengthMismatch, field: "x") }
    guard y.count == ny else { throw InterpError(kind: .lengthMismatch, field: "y") }
    guard w.count == nw else { throw InterpError(kind: .lengthMismatch, field: "w") }
    guard z.count == nz else { throw InterpError(kind: .lengthMismatch, field: "z") }
    let ptr_x = try arena.input(x)
    let ptr_y = try arena.input(y)
    let ptr_w = try arena.input(w)
    let ptr_z = try arena.input(z)
    let ptr_work: UnsafeMutablePointer<Float> = try arena.output(nwork)
    let ptr_slopes: UnsafeMutablePointer<Float> = try arena.output(nslopes)
    var detail = rm_interp_error_detail()
    let code = rm_interp_tricubic_slopes_f32(ptr_x, nx, ptr_y, ny, ptr_w, nw, ptr_z, nz, ptr_work, nwork, ptr_slopes, nslopes, &detail)
    guard code == 0 else { throw InterpError(code: code, detail: detail) }
    return readArray(ptr_slopes, nslopes)
}

/// p: 3 values; out: 4 values (value, d/dx, d/dy, d/dw).
public func tricubic(x: [Float], y: [Float], w: [Float], z: [Float], slopes: [Float], p: [Float], outside: Outside = .error) throws -> Surface3<Float> {
    let arena = Arena()
    defer { arena.release() }
    let nx = x.count
    let ny = y.count
    let nw = w.count
    let nz = z.count
    let nslopes = slopes.count
    guard x.count == nx else { throw InterpError(kind: .lengthMismatch, field: "x") }
    guard y.count == ny else { throw InterpError(kind: .lengthMismatch, field: "y") }
    guard w.count == nw else { throw InterpError(kind: .lengthMismatch, field: "w") }
    guard z.count == nz else { throw InterpError(kind: .lengthMismatch, field: "z") }
    guard slopes.count == nslopes else { throw InterpError(kind: .lengthMismatch, field: "slopes") }
    guard p.count == 3 else { throw InterpError(kind: .lengthMismatch, field: "p") }
    let ptr_x = try arena.input(x)
    let ptr_y = try arena.input(y)
    let ptr_w = try arena.input(w)
    let ptr_z = try arena.input(z)
    let ptr_slopes = try arena.input(slopes)
    let ptr_p = try arena.input(p)
    let ptr_out: UnsafeMutablePointer<Float> = try arena.output(4)
    var detail = rm_interp_error_detail()
    let code = rm_interp_tricubic_f32(ptr_x, nx, ptr_y, ny, ptr_w, nw, ptr_z, nz, ptr_slopes, nslopes, ptr_p, outside.rawValue, ptr_out, &detail)
    guard code == 0 else { throw InterpError(code: code, detail: detail) }
    let v_out = readArray(ptr_out, 4)
    return Surface3(value: v_out[0], dx: v_out[1], dy: v_out[2], dw: v_out[3])
}

/// Scattered points (float): kernel 0 thin-plate, 1 cubic, 2 Gaussian, 3 multiquadric; dim 1 to 3; pts: n*dim, point by point. work: nwork >= rm_interp_rbf_work_len; coef: ncoef >= rm_interp_rbf_coef_len; cond: 1 (condition estimate).
public func rbfFit(kernel: RbfKernel, dim: Int, pts: [Float], y: [Float], shape: Float, smoothing: Float) throws -> RbfFitResult<Float> {
    let arena = Arena()
    defer { arena.release() }
    let n = y.count
    let nwork = Int(rm_interp_rbf_work_len(kernel.rawValue, dim, n))
    let ncoef = Int(rm_interp_rbf_coef_len(kernel.rawValue, dim, n))
    guard pts.count == n &* dim else { throw InterpError(kind: .lengthMismatch, field: "pts") }
    guard y.count == n else { throw InterpError(kind: .lengthMismatch, field: "y") }
    let ptr_pts = try arena.input(pts)
    let ptr_y = try arena.input(y)
    let ptr_work: UnsafeMutablePointer<Float> = try arena.output(nwork)
    let ptr_coef: UnsafeMutablePointer<Float> = try arena.output(ncoef)
    let ptr_cond: UnsafeMutablePointer<Float> = try arena.output(1)
    var detail = rm_interp_error_detail()
    let code = rm_interp_rbf_fit_f32(kernel.rawValue, dim, ptr_pts, ptr_y, n, shape, smoothing, ptr_work, nwork, ptr_coef, ncoef, ptr_cond, &detail)
    guard code == 0 else { throw InterpError(code: code, detail: detail) }
    return RbfFitResult(coef: readArray(ptr_coef, ncoef), cond: ptr_cond.pointee)
}

/// coef from rm_interp_rbf_fit; p: dim values; out: 1.
public func rbfValue(kernel: RbfKernel, dim: Int, pts: [Float], coef: [Float], shape: Float, p: [Float]) throws -> Float {
    let arena = Arena()
    defer { arena.release() }
    let n = dim > 0 ? pts.count / dim : 0
    let ncoef = coef.count
    guard pts.count == n &* dim else { throw InterpError(kind: .lengthMismatch, field: "pts") }
    guard coef.count == ncoef else { throw InterpError(kind: .lengthMismatch, field: "coef") }
    guard p.count == dim else { throw InterpError(kind: .lengthMismatch, field: "p") }
    let ptr_pts = try arena.input(pts)
    let ptr_coef = try arena.input(coef)
    let ptr_p = try arena.input(p)
    let ptr_out: UnsafeMutablePointer<Float> = try arena.output(1)
    var detail = rm_interp_error_detail()
    let code = rm_interp_rbf_value_f32(kernel.rawValue, dim, ptr_pts, n, ptr_coef, ncoef, shape, ptr_p, ptr_out, &detail)
    guard code == 0 else { throw InterpError(code: code, detail: detail) }
    return ptr_out.pointee
}

/// Inverse-distance weighting; power: 1 or more; out: 1.
public func idwValue(dim: Int, pts: [Float], y: [Float], power: UInt32, p: [Float]) throws -> Float {
    let arena = Arena()
    defer { arena.release() }
    let n = y.count
    guard pts.count == n &* dim else { throw InterpError(kind: .lengthMismatch, field: "pts") }
    guard y.count == n else { throw InterpError(kind: .lengthMismatch, field: "y") }
    guard p.count == dim else { throw InterpError(kind: .lengthMismatch, field: "p") }
    let ptr_pts = try arena.input(pts)
    let ptr_y = try arena.input(y)
    let ptr_p = try arena.input(p)
    let ptr_out: UnsafeMutablePointer<Float> = try arena.output(1)
    var detail = rm_interp_error_detail()
    let code = rm_interp_idw_value_f32(dim, ptr_pts, ptr_y, n, power, ptr_p, ptr_out, &detail)
    guard code == 0 else { throw InterpError(code: code, detail: detail) }
    return ptr_out.pointee
}
