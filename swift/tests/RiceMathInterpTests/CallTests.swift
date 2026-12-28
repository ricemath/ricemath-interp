import RiceMathInterp
import XCTest

/// One call or more of each family of functions, with a result that is known without the library.
final class CallTests: XCTestCase {
    let x = [0.0, 1.0, 2.0, 3.0, 4.0]
    var square: [Double] { x.map { $0 * $0 } }
    let uY = [0.1, 0.1, 0.1, 0.1, 0.1]

    func testCurves() throws {
        let e = try linearEval(x: x, y: square, t: 1.5)
        assertNear(e.value, 2.5, 1e-12, "linear value")
        assertNear(e.derivative, 3, 1e-12, "linear slope")
        assertNear(try linearIntegral(x: x, y: x, a: 0, b: 4), 8, 1e-12, "linear integral")
        XCTAssertEqual(try findInterval(x: x, t: 2.5), 2)
        try checkGrid(x: x, minPoints: 2)
        try checkValues(v: x)
        let s = try cubicSplineSlopes(x: x, y: x, end: .natural)
        for v in s { assertNear(v, 1, 1e-12, "natural slope of a line") }
        let values = try linearValuesSorted(x: x, y: x, t: [0.5, 1.5, 3.5])
        XCTAssertEqual(values, [0.5, 1.5, 3.5])
        let c = try cubicValuesSorted(x: x, y: x, d: s, t: [0.5, 1.5])
        assertNear(c[1], 1.5, 1e-12, "cubic values")
        XCTAssertEqual(try cubicSplineSlopes(x: [0, 1, 2] as [Float], y: [0, 1, 2] as [Float], end: .clamped(left: 1, right: 1)).count, 3)
    }

    func testGrids() throws {
        let gx = [0.0, 1.0, 2.0], gy = [0.0, 1.0, 2.0, 3.0]
        var z: [Double] = []
        for px in gx { for py in gy { z.append(px + 2 * py) } }
        let s = try bilinear(x: gx, y: gy, z: z, px: 0.5, py: 1.5)
        assertNear(s.value, 3.5, 1e-12, "bilinear value")
        assertNear(s.dx, 1, 1e-12, "dx")
        assertNear(s.dy, 2, 1e-12, "dy")
        let sl = try bicubicSlopes(x: gx, y: gy, z: z)
        XCTAssertEqual(sl.count, 3 * z.count)
        let b = try bicubic(x: gx, y: gy, z: z, slopes: sl, px: 0.5, py: 1.5)
        assertNear(b.value, 3.5, 1e-9, "bicubic value")
    }

    func testBsplines() throws {
        let fit = try bsplineInterpolate(x: x, y: x, k: 3)
        assertNear(try bsplineValue(t: fit.t, c: fit.coef, k: 3, x: 1.5), 1.5, 1e-9, "bspline value")
        assertNear(try bsplineDerivative(t: fit.t, c: fit.coef, k: 3, x: 1.5, order: 1), 1, 1e-9, "bspline slope")
        assertNear(try bsplineIntegral(t: fit.t, c: fit.coef, k: 3, a: 0, b: 4), 8, 1e-9, "bspline integral")
        let basis = try bsplineBasis(t: fit.t, k: 3, x: 1.5)
        assertNear(basis.values.reduce(0, +), 1, 1e-12, "partition of one")
        XCTAssertEqual(try bsplineBasisDerivs(t: fit.t, k: 3, x: 1.5, order: 1).values.count, 8)
        let more = try bsplineInsertKnot(t: fit.t, c: fit.coef, k: 3, x: 1.5)
        XCTAssertEqual(more.tOut.count, fit.t.count + 1)
        XCTAssertEqual(more.cOut.count, fit.coef.count + 1)
        let c2 = try bsplineInterpolateKnots(t: fit.t, x: x, y: x, k: 3)
        XCTAssertEqual(c2.count, fit.coef.count)
        let c3 = try bsplineLeastSquares(t: fit.t, x: x, y: x, k: 3)
        XCTAssertEqual(c3.count, fit.coef.count)
        let nat = try bsplineInterpolateEnd(x: x, y: x, k: 3, end: .natural)
        XCTAssertEqual(nat.coef.count, x.count + 3 - 1)
        XCTAssertNotNil(bsplineWorkLen(nCoef: 5, k: 3))
        let f = try bsplineInterpolate(x: [0, 1, 2, 3] as [Float], y: [0, 1, 2, 3] as [Float], k: 3)
        XCTAssertEqual(f.coef.count, 4)
    }

    func testSmoothingAndRational() throws {
        let r = try smoothingSplineLambda(x: x, y: x, lambda: 1e-6)
        for (a, b) in zip(r.fit, x) { assertNear(a, b, 1e-4, "smoothing fit") }
        XCTAssertEqual(r.info.lambda, 1e-6)
        _ = try smoothingSplineSse(x: x, y: square, w: [1, 1, 1, 1, 1], target: 0.5)
        _ = try smoothingSplineGcv(x: x, y: square, ignored: 0)
        XCTAssertNotNil(smoothingSplineWorkLen(n: 5))
        let z = (0..<12).map { Double($0) / 11.0 }
        let f = z.map { ($0 + 2) / ($0 + 3) }
        let a = try aaaFit(z: z, f: f, tolerance: 1e-12, maxDegree: 8)
        XCTAssertGreaterThan(a.m, 0)
        assertNear(try aaaEval(fit: Array(a.values.prefix(3 * a.m)), x: 0.37), (0.37 + 2) / (0.37 + 3), 1e-8, "aaa")
        XCTAssertNotNil(aaaWorkLen(n: 12, maxDegree: 8))
        let w = try floaterHormannWeights(x: x, d: 2)
        assertNear(try barycentricRationalEval(x: x, y: x, w: w, t: 1.5), 1.5, 1e-9, "barycentric")
        assertNear(try barycentricRationalDerivative(x: x, y: x, w: w, t: 1.5), 1, 1e-9, "barycentric slope")
        assertNear(try floaterHormann(x: x, y: x, d: 2, t: 1.5), 1.5, 1e-9, "floater hormann")
    }

    func testDerivatives() throws {
        assertNear(try fdWeights(x0: 0, nodes: [-1, 0, 1], derivativeOrder: 1)[2], 0.5, 1e-12, "weights")
        XCTAssertEqual(try fdWeightsAllOrders(x0: 0.0, nodes: [-1.0, 0.0, 1.0], maxOrder: 2).count, 9)
        let st = try fdStencilUniform(derivativeOrder: 1, accuracyOrder: 2, kind: .central) as FdStencilUniformResult<Double>
        XCTAssertEqual(st.count, 3)
        assertNear(try derivativeAt(x: x, y: square, xq: 1.5, derivativeOrder: 1, points: 3), 3, 1e-9, "derivative")
        let all = try derivativeSampled(x: x, y: square, derivativeOrder: 1, points: 3)
        XCTAssertEqual(all.count, x.count)
        let u = try derivativeSampledU(x: x, y: square, uY: uY, derivativeOrder: 1, points: 3)
        XCTAssertEqual(u.uncertainties.count, x.count)
        let at = try derivativeAtU(x: x, y: square, uY: uY, xq: 1.5, derivativeOrder: 1, points: 3)
        XCTAssertGreaterThan(at.uncertainty, 0)
        assertNear(try noiseGain(weights: [3, 4]), 5, 1e-12, "noise gain")
        assertNear(try influenceWeightsLinear(x: x, xq: 1.5).reduce(0, +), 1, 1e-12, "weights sum")
        assertNear(try influenceWeightsCubic(x: x, xq: 1.5).reduce(0, +), 1, 1e-9, "cubic weights sum")
    }

    func testUncertainty() throws {
        let node = try linearU(x: x, y: square, uY: uY, xq: 2)
        assertNear(node.uncertainty, 0.1, 1e-12, "uncertainty at a knot")
        var cov = [Double](repeating: 0, count: 25)
        for i in 0..<5 { cov[i * 5 + i] = 0.01 }
        assertNear(try linearUCov(x: x, y: square, cov: cov, xq: 2).uncertainty, 0.1, 1e-12, "cov form")
        XCTAssertGreaterThan(try linearUXq(x: x, y: square, uY: uY, xq: 1.5, uXq: 0.1).uncertainty, 0.1)
        assertNear(try covarianceBetweenLinear(x: x, uY: uY, xq1: 2, xq2: 2), 0.01, 1e-12, "covariance")
        XCTAssertGreaterThan(try cubicU(x: x, y: square, uY: uY, xq: 1.5).uncertainty, 0)
        XCTAssertGreaterThan(try cubicUCov(x: x, y: square, cov: cov, xq: 1.5).uncertainty, 0)
        XCTAssertGreaterThan(try cubicUXq(x: x, y: square, uY: uY, xq: 1.5, uXq: 0.1).uncertainty, 0)
        XCTAssertGreaterThan(try covarianceBetweenCubic(x: x, uY: uY, xq1: 1.5, xq2: 1.5), 0)
        let p = try pchipU(x: x, y: square, uY: uY, xq: 1.5)
        XCTAssertGreaterThan(p.result.uncertainty, 0)
        XCTAssertGreaterThan(try pchipUXq(x: x, y: square, uY: uY, xq: 1.5, uXq: 0.1).result.uncertainty, 0)
        XCTAssertGreaterThan(try akimaU(x: x, y: square, uY: uY, xq: 1.5).result.uncertainty, 0)
        XCTAssertGreaterThan(try akimaUXq(x: x, y: square, uY: uY, xq: 1.5, uXq: 0.1).result.uncertainty, 0)
        let f = try linearU(x: [0, 1, 2] as [Float], y: [0, 1, 4] as [Float], uY: [0.1, 0.1, 0.1] as [Float], xq: 1)
        XCTAssertEqual(f.uncertainty, 0.1, accuracy: 1e-6)
    }

    func testGridsInManyDimensions() throws {
        let axes = [0.0, 1.0, 0.0, 1.0]
        let z = [0.0, 1.0, 2.0, 3.0]
        assertNear(try linearNd(axes: axes, axisLen: [2, 2], z: z, p: [0.5, 0.5]), 1.5, 1e-12, "linear nd")
        let g = try linearNdGrad(axes: axes, axisLen: [2, 2], z: z, p: [0.5, 0.5])
        assertNear(g.grad[0], 2, 1e-12, "gradient 0")
        assertNear(g.grad[1], 1, 1e-12, "gradient 1")
        assertNear(try nearestNd(axes: axes, axisLen: [2, 2], z: z, p: [0.9, 0.1]), 2, 1e-12, "nearest")
        let a = [0.0, 1.0, 2.0]
        var cube: [Double] = []
        for i in 0..<3 { for j in 0..<3 { for k in 0..<3 { cube.append(Double(i + j + k)) } } }
        assertNear(try linear3(x: a, y: a, w: a, z: cube, p: [0.5, 0.5, 0.5]).value, 1.5, 1e-12, "linear3")
        let sl = try tricubicSlopes(x: a, y: a, w: a, z: cube)
        XCTAssertEqual(Optional(sl.count), tricubicSlopesLen(nx: 3, ny: 3, nw: 3))
        let t = try tricubic(x: a, y: a, w: a, z: cube, slopes: sl, p: [0.5, 0.5, 0.5])
        assertNear(t.value, 1.5, 1e-9, "tricubic")
        XCTAssertThrowsError(try linearNd(axes: axes, axisLen: [2, 2], z: z, p: [5, 5]))
        XCTAssertNoThrow(try linearNd(axes: axes, axisLen: [2, 2], z: z, p: [5, 5], outside: .edge))
    }

    func testScattered() throws {
        let pts = [0.0, 1.0, 2.0, 3.0]
        let ys = [0.0, 1.0, 4.0, 9.0]
        for kernel in [RbfKernel.thinPlate, .cubic, .multiquadric] {
            let fit = try rbfFit(kernel: kernel, dim: 1, pts: pts, y: ys, shape: 1, smoothing: 0)
            let v = try rbfValue(kernel: kernel, dim: 1, pts: pts, coef: fit.coef, shape: 1, p: [1])
            assertNear(v, 1, 1e-6, "rbf at a point \(kernel)")
        }
        XCTAssertNotNil(rbfTailLen(kernel: .cubic, dim: 1))
        XCTAssertNotNil(rbfCoefLen(kernel: .cubic, dim: 1, n: 4))
        XCTAssertNotNil(rbfWorkLen(kernel: .cubic, dim: 1, n: 4))
        assertNear(try idwValue(dim: 1, pts: [0, 1], y: [0, 1], power: 2, p: [0.5]), 0.5, 1e-12, "idw")
    }

    func testWrongLengthsAreErrorsAndNeverCrash() {
        XCTAssertThrowsError(try cubicEval(x: x, y: x, d: [1.0], t: 1))
        XCTAssertThrowsError(try bilinear(x: [0.0, 1.0], y: [0.0, 1.0], z: [1.0, 2.0, 3.0], px: 0.0, py: 0.0))
        XCTAssertThrowsError(try linearNd(axes: [0.0, 1.0], axisLen: [2, 2], z: [0.0, 1.0], p: [0.0, 0.0]))
        XCTAssertThrowsError(try rbfValue(kernel: .cubic, dim: 1, pts: [0.0, 1.0], coef: [1.0], shape: 1.0, p: []))
        XCTAssertThrowsError(try rbfValue(kernel: .cubic, dim: 0, pts: [0.0, 1.0], coef: [1.0], shape: 1.0, p: [0.0]))
        XCTAssertThrowsError(try linear3(x: [0.0, 1.0], y: [0.0, 1.0], w: [0.0, 1.0], z: [Double](repeating: 0, count: 8), p: [0.0]))
    }
}
