import Foundation
import XCTest

/// Where the files of the repository are. The folder is found from the path of this file.
enum Repo {
    static let root: URL = URL(fileURLWithPath: #filePath)
        .deletingLastPathComponent().deletingLastPathComponent()
        .deletingLastPathComponent().deletingLastPathComponent()

    static func text(_ path: String) throws -> String {
        try String(contentsOf: root.appendingPathComponent(path), encoding: .utf8)
    }

    static func swiftSources() throws -> String {
        let dir = root.appendingPathComponent("swift/Sources/RiceMathInterp")
        let files = try FileManager.default.contentsOfDirectory(atPath: dir.path)
            .filter { $0.hasSuffix(".swift") }.sorted()
        XCTAssertFalse(files.isEmpty, "no Swift wrapper file")
        return try files.map { try String(contentsOf: dir.appendingPathComponent($0), encoding: .utf8) }
            .joined(separator: "\n")
    }

    /// The function names of the C header, without the prefix `rm_interp_`.
    static func headerNames() throws -> [String] {
        let header = try text("capi/include/ricemath_interp.h")
        var names: [String] = []
        for line in header.split(separator: "\n") {
            guard line.hasPrefix("int32_t ") || line.hasPrefix("size_t ") || line.hasPrefix("const char *") else {
                continue
            }
            guard let start = line.range(of: "rm_interp_"), let paren = line.firstIndex(of: "(") else { continue }
            names.append(String(line[start.upperBound..<paren]))
        }
        return names
    }
}

func assertNear(_ got: Double, _ want: Double, _ tolerance: Double, _ what: String) {
    XCTAssertTrue(abs(got - want) <= tolerance, "\(what): got \(got), want \(want), tolerance \(tolerance)")
}
