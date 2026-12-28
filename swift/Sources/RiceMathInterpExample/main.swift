import Foundation
import RiceMathInterp

let x = [0.0, 1.0, 2.0, 3.0]
let y = [0.0, 1.0, 4.0, 9.0]
let uY = [0.1, 0.1, 0.1, 0.1]
do {
    let d = try pchipSlopes(x: x, y: y)
    let e = try cubicEval(x: x, y: y, d: d, t: 1.5)
    print("value at 1.5: \(String(format: "%.4f", e.value))")
    let area = try cubicIntegral(x: x, y: y, d: d, a: 0.0, b: 3.0)
    print("area from 0 to 3: \(String(format: "%.4f", area))")
    let u = try pchipU(x: x, y: y, uY: uY, xq: 1.5)
    print("pchip at 1.5: \(String(format: "%.4f", u.result.value))")
    print("standard deviation: \(String(format: "%.4f", u.result.uncertainty))")
    print("slope rule switched: \(u.ruleSwitch)")
    _ = try cubicEval(x: x, y: y, d: d, t: 5.0)
} catch let error as InterpError {
    print("kind: \(error.kind)")
    print("is outside grid: \(error.kind == .outsideGrid)")
}
