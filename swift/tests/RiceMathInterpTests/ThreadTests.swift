import Dispatch
import Foundation
import RiceMathInterp
import XCTest

final class Collector: @unchecked Sendable {
    private let lock = NSLock()
    private var failures: [String] = []
    func add(_ text: String) { lock.lock(); failures.append(text); lock.unlock() }
    var all: [String] { lock.lock(); defer { lock.unlock() }; return failures }
}

final class ThreadTests: XCTestCase {
    func testFourThreadsGiveTheResultsOfOneThread() {
        let x = (0..<50).map { Double($0) }
        let y = x.map { sin($0 / 7) }
        let collector = Collector()
        DispatchQueue.concurrentPerform(iterations: 4) { worker in
            for round in 0..<300 {
                let t = Double((round * 7 + worker * 3) % 480) / 10 + 0.05
                do {
                    let d = try pchipSlopes(x: x, y: y)
                    let a = try cubicEval(x: x, y: y, d: d, t: t)
                    let b = try cubicEval(x: x, y: y, d: d, t: t)
                    if a.value != b.value { collector.add("worker \(worker): two results differ at \(t)") }
                    if abs(a.value - sin(t / 7)) > 1e-3 { collector.add("worker \(worker): bad value at \(t)") }
                    _ = try cubicEval(x: x, y: y, d: d, t: 100)
                    collector.add("worker \(worker): no error outside")
                } catch let error as InterpError {
                    if error.kind != .outsideGrid { collector.add("worker \(worker): wrong kind \(error)") }
                } catch {
                    collector.add("worker \(worker): \(error)")
                }
            }
        }
        XCTAssertEqual(collector.all, [])
    }
}
