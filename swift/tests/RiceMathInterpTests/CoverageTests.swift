import XCTest

final class CoverageTests: XCTestCase {
    func testEveryHeaderFunctionHasACallOrAReason() throws {
        let names = try Repo.headerNames()
        XCTAssertFalse(names.isEmpty, "no function name found in the C header")
        let sources = try Repo.swiftSources()
        let reasons = try Self.reasons()
        var missing: [String] = []
        for name in names {
            if sources.contains("rm_interp_\(name)(") { continue }
            if reasons[name] != nil { continue }
            missing.append(name)
        }
        XCTAssertTrue(missing.isEmpty, "functions with no Swift call and no line in swift/not-in-this-package.tsv: \(missing)")
    }

    func testEachReasonLineNamesAFunctionThatHasNoCall() throws {
        let names = Set(try Repo.headerNames())
        let sources = try Repo.swiftSources()
        for (name, reason) in try Self.reasons() {
            XCTAssertTrue(names.contains(name), "not-in-this-package.tsv names \(name), which is not in the header")
            XCTAssertFalse(sources.contains("rm_interp_\(name)("), "\(name) has a call and a reason line")
            XCTAssertFalse(reason.isEmpty, "\(name) has no reason")
        }
    }

    static func reasons() throws -> [String: String] {
        var out: [String: String] = [:]
        for line in try Repo.text("swift/not-in-this-package.tsv").split(separator: "\n") {
            if line.hasPrefix("#") || line.allSatisfy({ $0 == " " }) { continue }
            let cells = line.split(separator: "\t", maxSplits: 1, omittingEmptySubsequences: false)
            XCTAssertEqual(cells.count, 2, "line without a tab: \(line)")
            if cells.count == 2 { out[String(cells[0])] = String(cells[1]) }
        }
        return out
    }
}
