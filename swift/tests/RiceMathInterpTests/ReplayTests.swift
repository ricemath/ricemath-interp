import Foundation
import RiceMathInterp
import XCTest

/// The element types of the replay: `Double` and `Float` with the calls of the package.
protocol Real: BinaryFloatingPoint, Sendable {
    static func slopes(_ item: String, _ x: [Self], _ y: [Self], _ end: End) throws -> [Self]
    static func linear(_ x: [Self], _ y: [Self], _ ext: Extrapolate, _ t: Self) throws -> Eval2<Self>
    static func cubic(_ x: [Self], _ y: [Self], _ d: [Self], _ ext: Extrapolate, _ t: Self) throws -> Eval3<Self>
    static func linearIntegral(_ x: [Self], _ y: [Self], _ ext: Extrapolate, _ a: Self, _ b: Self) throws -> Self
    static func cubicIntegral(_ x: [Self], _ y: [Self], _ d: [Self], _ ext: Extrapolate, _ a: Self, _ b: Self) throws -> Self
    static func bilinearAt(_ x: [Self], _ y: [Self], _ z: [Self], _ px: Self, _ py: Self, _ ext: Extrapolate) throws -> Surface<Self>
    static func bicubicAt(_ x: [Self], _ y: [Self], _ z: [Self], _ px: Self, _ py: Self, _ ext: Extrapolate) throws -> Surface<Self>
}

extension Double: Real {
    static func slopes(_ item: String, _ x: [Double], _ y: [Double], _ end: End) throws -> [Double] {
        switch item {
        case "spline_periodic": return try periodicSplineSlopes(x: x, y: y)
        case "pchip": return try pchipSlopes(x: x, y: y)
        case "akima": return try akimaSlopes(x: x, y: y)
        case "makima": return try makimaSlopes(x: x, y: y)
        default: return try cubicSplineSlopes(x: x, y: y, end: end)
        }
    }
    static func linear(_ x: [Double], _ y: [Double], _ ext: Extrapolate, _ t: Double) throws -> Eval2<Double> {
        try linearEval(x: x, y: y, extrapolate: ext, t: t)
    }
    static func cubic(_ x: [Double], _ y: [Double], _ d: [Double], _ ext: Extrapolate, _ t: Double) throws -> Eval3<Double> {
        try cubicEval(x: x, y: y, d: d, extrapolate: ext, t: t)
    }
    static func linearIntegral(_ x: [Double], _ y: [Double], _ ext: Extrapolate, _ a: Double, _ b: Double) throws -> Double {
        try RiceMathInterp.linearIntegral(x: x, y: y, extrapolate: ext, a: a, b: b)
    }
    static func cubicIntegral(_ x: [Double], _ y: [Double], _ d: [Double], _ ext: Extrapolate, _ a: Double, _ b: Double) throws -> Double {
        try RiceMathInterp.cubicIntegral(x: x, y: y, d: d, extrapolate: ext, a: a, b: b)
    }
    static func bilinearAt(_ x: [Double], _ y: [Double], _ z: [Double], _ px: Double, _ py: Double, _ ext: Extrapolate) throws -> Surface<Double> {
        try bilinear(x: x, y: y, z: z, px: px, py: py, extrapolate: ext)
    }
    static func bicubicAt(_ x: [Double], _ y: [Double], _ z: [Double], _ px: Double, _ py: Double, _ ext: Extrapolate) throws -> Surface<Double> {
        let s = try bicubicSlopes(x: x, y: y, z: z)
        return try bicubic(x: x, y: y, z: z, slopes: s, px: px, py: py, extrapolate: ext)
    }
}

extension Float: Real {
    static func slopes(_ item: String, _ x: [Float], _ y: [Float], _ end: End) throws -> [Float] {
        switch item {
        case "spline_periodic": return try periodicSplineSlopes(x: x, y: y)
        case "pchip": return try pchipSlopes(x: x, y: y)
        case "akima": return try akimaSlopes(x: x, y: y)
        case "makima": return try makimaSlopes(x: x, y: y)
        default: return try cubicSplineSlopes(x: x, y: y, end: end)
        }
    }
    static func linear(_ x: [Float], _ y: [Float], _ ext: Extrapolate, _ t: Float) throws -> Eval2<Float> {
        try linearEval(x: x, y: y, extrapolate: ext, t: t)
    }
    static func cubic(_ x: [Float], _ y: [Float], _ d: [Float], _ ext: Extrapolate, _ t: Float) throws -> Eval3<Float> {
        try cubicEval(x: x, y: y, d: d, extrapolate: ext, t: t)
    }
    static func linearIntegral(_ x: [Float], _ y: [Float], _ ext: Extrapolate, _ a: Float, _ b: Float) throws -> Float {
        try RiceMathInterp.linearIntegral(x: x, y: y, extrapolate: ext, a: a, b: b)
    }
    static func cubicIntegral(_ x: [Float], _ y: [Float], _ d: [Float], _ ext: Extrapolate, _ a: Float, _ b: Float) throws -> Float {
        try RiceMathInterp.cubicIntegral(x: x, y: y, d: d, extrapolate: ext, a: a, b: b)
    }
    static func bilinearAt(_ x: [Float], _ y: [Float], _ z: [Float], _ px: Float, _ py: Float, _ ext: Extrapolate) throws -> Surface<Float> {
        try bilinear(x: x, y: y, z: z, px: px, py: py, extrapolate: ext)
    }
    static func bicubicAt(_ x: [Float], _ y: [Float], _ z: [Float], _ px: Float, _ py: Float, _ ext: Extrapolate) throws -> Surface<Float> {
        let s = try bicubicSlopes(x: x, y: y, z: z)
        return try bicubic(x: x, y: y, z: z, slopes: s, px: px, py: py, extrapolate: ext)
    }
}

struct Row {
    let cells: [String: String]

    func get(_ name: String) -> String { cells[name] ?? "-" }
    func has(_ name: String) -> Bool { get(name) != "-" }
    func num(_ name: String) -> Double { Row.parse(get(name)) }
    func list(_ name: String) -> [Double]? {
        has(name) ? get(name).split(separator: ",").map { Row.parse(String($0)) } : nil
    }

    static func parse(_ text: String) -> Double {
        switch text.lowercased() {
        case "nan": return .nan
        case "inf", "+inf": return .infinity
        case "-inf": return -.infinity
        default: return Double(text) ?? .nan
        }
    }

    static func read(_ name: String) throws -> [Row] {
        var header: [String] = []
        var rows: [Row] = []
        for line in try Repo.text("tests/fixtures/\(name)").split(separator: "\n", omittingEmptySubsequences: false) {
            if line.hasPrefix("#") || line.allSatisfy({ $0 == " " }) { continue }
            let cells = line.split(separator: "\t", omittingEmptySubsequences: false).map(String.init)
            if header.isEmpty {
                header = cells
                continue
            }
            var map: [String: String] = [:]
            for (i, name) in header.enumerated() where i < cells.count { map[name] = cells[i] }
            rows.append(Row(cells: map))
        }
        return rows
    }
}

final class ReplayTests: XCTestCase {
    static func norm(_ text: String) -> String { text.replacingOccurrences(of: "_", with: "").lowercased() }

    static func end(_ item: String, _ extra: [Double]?) -> End {
        switch item {
        case "spline_natural": return .natural
        case "spline_clamped": return .clamped(left: extra?[0] ?? 0, right: extra?[1] ?? 0)
        case "spline_second": return .secondDerivative(left: extra?[0] ?? 0, right: extra?[1] ?? 0)
        default: return .notAKnot
        }
    }

    static func ext(_ row: Row) -> Extrapolate { row.get("ext") == "end" ? .endPiece : .error }

    /// Slopes of one item; the item hermite gives its own slopes.
    static func slopes<T: Real>(_ type: T.Type, _ row: Row) throws -> [T] {
        let item = row.get("item")
        let x = row.list("x")!.map { T($0) }
        let y = row.list("y")!.map { T($0) }
        let extra = row.list("extra")
        if item == "hermite" {
            guard let extra, extra.count == x.count else {
                throw InterpError(kind: .lengthMismatch, field: "extra")
            }
            return extra.map { T($0) }
        }
        return try T.slopes(item, x, y, end(item, extra))
    }

    /// Run one row. Return true when it gave values to compare. An error must be the expected one.
    func run(_ what: String, _ row: Row, _ body: () throws -> Void) -> Bool {
        let want = row.get("error")
        do {
            try body()
        } catch let error as InterpError {
            if want == "-" {
                XCTFail("\(what): unexpected error \(error)")
                return false
            }
            let parts = want.split(separator: ":").map(String.init)
            XCTAssertEqual(Self.norm(parts[0]), Self.norm("\(error.kind)"), "\(what): expected \(want), got \(error)")
            if parts.count > 1, !error.field.isEmpty {
                XCTAssertEqual(parts[1], error.field, "\(what): field")
            }
            return false
        } catch {
            XCTFail("\(what): other error \(error)")
            return false
        }
        if want != "-" {
            XCTFail("\(what): expected error \(want), got a value")
            return false
        }
        return true
    }

    func near<T: Real>(_ type: T.Type, _ got: T, _ row: Row, _ want: String, _ scale: String, _ what: String) {
        let tol = row.num("k") * Double(T.ulpOfOne) * row.num(scale)
        assertNear(Double(got), row.num(want), tol, what)
    }

    func replay<T: Real>(_ type: T.Type) throws -> Int {
        let tag = T.self == Double.self ? "" : "_f32"
        var count = 0
        for row in try Row.read("slopes\(tag).tsv") {
            count += 1
            let what = "slopes \(tag) \(row.get("item")) \(row.get("case"))"
            _ = run(what, row) {
                let got = try Self.slopes(T.self, row)
                let want = row.list("slopes")!
                XCTAssertEqual(got.count, want.count, what)
                for i in 0..<min(got.count, want.count) {
                    let tol = row.num("k") * Double(T.ulpOfOne) * row.num("scale")
                    assertNear(Double(got[i]), want[i], tol, "\(what)[\(i)]")
                }
            }
        }
        for row in try Row.read("points\(tag).tsv") {
            count += 1
            let item = row.get("item")
            let what = "points \(tag) \(item) \(row.get("case")) t=\(row.get("t"))"
            _ = run(what, row) {
                let x = row.list("x")!.map { T($0) }
                let y = row.list("y")!.map { T($0) }
                let t = T(row.num("t"))
                var value: T
                var d1: T
                var d2: T = 0
                if item == "linear" {
                    let e = try T.linear(x, y, Self.ext(row), t)
                    (value, d1) = (e.value, e.derivative)
                } else {
                    let d = try Self.slopes(T.self, row)
                    let e = try T.cubic(x, y, d, Self.ext(row), t)
                    (value, d1, d2) = (e.value, e.derivative, e.secondDerivative)
                }
                near(T.self, value, row, "value", "s0", "\(what) value")
                near(T.self, d1, row, "d1", "s1", "\(what) d1")
                if row.has("d2") { near(T.self, d2, row, "d2", "s2", "\(what) d2") }
            }
        }
        for row in try Row.read("integrals\(tag).tsv") {
            count += 1
            let item = row.get("item")
            let what = "integrals \(tag) \(item) \(row.get("case")) \(row.get("a"))..\(row.get("b"))"
            _ = run(what, row) {
                let x = row.list("x")!.map { T($0) }
                let y = row.list("y")!.map { T($0) }
                let a = T(row.num("a")), b = T(row.num("b"))
                let got: T
                if item == "linear" {
                    got = try T.linearIntegral(x, y, Self.ext(row), a, b)
                } else {
                    let d = try Self.slopes(T.self, row)
                    got = try T.cubicIntegral(x, y, d, Self.ext(row), a, b)
                }
                near(T.self, got, row, "integral", "scale", what)
            }
        }
        for row in try Row.read("grid2d\(tag).tsv") {
            count += 1
            let what = "grid2d \(tag) \(row.get("item")) \(row.get("case")) \(row.get("px")),\(row.get("py"))"
            _ = run(what, row) {
                let x = row.list("x")!.map { T($0) }
                let y = row.list("y")!.map { T($0) }
                let z = row.list("z")!.map { T($0) }
                let px = T(row.num("px")), py = T(row.num("py"))
                let s = row.get("item") == "bilinear"
                    ? try T.bilinearAt(x, y, z, px, py, Self.ext(row))
                    : try T.bicubicAt(x, y, z, px, py, Self.ext(row))
                near(T.self, s.value, row, "value", "s0", "\(what) value")
                near(T.self, s.dx, row, "dx", "sx", "\(what) dx")
                near(T.self, s.dy, row, "dy", "sy", "\(what) dy")
            }
        }
        return count
    }

    func testReplayDouble() throws {
        let count = try replay(Double.self)
        XCTAssertGreaterThan(count, 2000, "rows replayed in double")
        print("replayed \(count) rows in double")
    }

    func testReplayFloat() throws {
        let count = try replay(Float.self)
        XCTAssertGreaterThan(count, 2000, "rows replayed in float")
        print("replayed \(count) rows in float")
    }

    /// A function with no replay data is named here with the reason. It is not a failure.
    func testNamesTheFunctionsWithoutReplayData() throws {
        let replayed: Set<String> = [
            "cubic_spline_slopes", "periodic_spline_slopes", "pchip_slopes", "akima_slopes",
            "makima_slopes", "linear_eval", "cubic_eval", "linear_integral", "cubic_integral",
            "bilinear", "bicubic", "bicubic_slopes",
        ]
        let names = try Repo.headerNames().filter { !$0.hasSuffix("_f32") && !replayed.contains($0) }
        XCTAssertFalse(names.isEmpty)
        print("no replay data (the files of tests/fixtures hold curves and 2D grids only; CallTests checks these): "
            + names.joined(separator: ", "))
    }
}
