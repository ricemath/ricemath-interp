import RiceMathInterp
import XCTest

final class ErrorTests: XCTestCase {
    let x = [0.0, 1.0, 2.0, 3.0]
    let y = [0.0, 1.0, 4.0, 9.0]

    func expect(_ kind: ErrorKind, _ body: () throws -> Void, file: StaticString = #filePath, line: UInt = #line) {
        do {
            try body()
            XCTFail("no error, wanted \(kind)", file: file, line: line)
        } catch let error as InterpError {
            XCTAssertEqual(error.kind, kind, "\(error)", file: file, line: line)
        } catch {
            XCTFail("other error \(error)", file: file, line: line)
        }
    }

    func testOutsideGrid() throws {
        let d = try pchipSlopes(x: x, y: y)
        expect(.outsideGrid) { _ = try cubicEval(x: x, y: y, d: d, t: 5.0) }
        let e = try cubicEval(x: x, y: y, d: d, extrapolate: .endPiece, t: 4.0)
        XCTAssertTrue(e.value.isFinite)
    }

    func testNotIncreasing() {
        expect(.notIncreasing) { _ = try pchipSlopes(x: [0.0, 2.0, 1.0], y: [0.0, 1.0, 2.0]) }
    }

    func testTooFewPoints() {
        expect(.tooFewPoints) { _ = try pchipSlopes(x: [0.0], y: [0.0]) }
    }

    func testNotFinite() {
        expect(.notFinite) { _ = try pchipSlopes(x: x, y: [0.0, .nan, 1.0, 2.0]) }
    }

    func testLengthMismatchFromTheWrapper() {
        do {
            _ = try pchipSlopes(x: x, y: [0.0, 1.0])
            XCTFail("no error")
        } catch let error as InterpError {
            XCTAssertEqual(error.kind, .lengthMismatch)
            XCTAssertEqual(error.field, "y")
        } catch {
            XCTFail("other error \(error)")
        }
    }

    func testDetailOfAnErrorFromTheLibrary() throws {
        do {
            _ = try pchipSlopes(x: [0.0, 2.0, 1.0], y: [0.0, 1.0, 2.0])
            XCTFail("no error")
        } catch let error as InterpError {
            XCTAssertNotEqual(error.code, 0)
            XCTAssertFalse(error.description.isEmpty)
            XCTAssertNotNil(error.position)
        }
    }

    func testFloatForm() {
        expect(.notIncreasing) { _ = try pchipSlopes(x: [0.0, 2.0, 1.0] as [Float], y: [0.0, 1.0, 2.0] as [Float]) }
    }

    func testEmptyArraysGiveAnErrorAndNoCrash() {
        expect(.tooFewPoints) { _ = try pchipSlopes(x: [Double](), y: [Double]()) }
    }

    func testNamesOfKinds() {
        XCTAssertEqual(errorKindName(code: 2), "not_increasing")
        XCTAssertEqual(statusName(status: 0), "ok")
        XCTAssertFalse(version().isEmpty)
        XCTAssertEqual(errorKind(code: 2 + 256), 2)
    }

    func testHugeOutputRequestIsRefused() {
        expect(.invalidInput) { _ = try bsplineBasis(t: [0.0, 1.0], k: 1 << 40, x: 0.5) }
    }
}
