// DO NOT EDIT: written by tools/gen_swift.py from capi/include/ricemath_interp.h.

import CRiceMathInterp

/// The result `AaaFitResult`.
public struct AaaFitResult<Value: Sendable>: Sendable {
    public let values: [Value]
    public let m: Int
}

/// The result `AkimaUResult`.
public struct AkimaUResult<Value: Sendable>: Sendable {
    public let result: UncertainValue<Value>
    public let ruleSwitch: Bool
}

/// The result `AkimaUXqResult`.
public struct AkimaUXqResult<Value: Sendable>: Sendable {
    public let result: UncertainValue<Value>
    public let ruleSwitch: Bool
}

/// The result `BsplineBasisDerivsResult`.
public struct BsplineBasisDerivsResult<Value: Sendable>: Sendable {
    public let values: [Value]
    public let span: Int
}

/// The result `BsplineBasisResult`.
public struct BsplineBasisResult<Value: Sendable>: Sendable {
    public let values: [Value]
    public let span: Int
}

/// The result `BsplineInsertKnotResult`.
public struct BsplineInsertKnotResult<Value: Sendable>: Sendable {
    public let tOut: [Value]
    public let cOut: [Value]
}

/// The result `BsplineInterpolateEndResult`.
public struct BsplineInterpolateEndResult<Value: Sendable>: Sendable {
    public let t: [Value]
    public let coef: [Value]
}

/// The result `BsplineInterpolateResult`.
public struct BsplineInterpolateResult<Value: Sendable>: Sendable {
    public let t: [Value]
    public let coef: [Value]
}

/// The result `DerivativeSampledUResult`.
public struct DerivativeSampledUResult<Value: Sendable>: Sendable {
    public let values: [Value]
    public let uncertainties: [Value]
}

/// The result `Eval2`.
public struct Eval2<Value: Sendable>: Sendable {
    public let value: Value
    public let derivative: Value
}

/// The result `Eval3`.
public struct Eval3<Value: Sendable>: Sendable {
    public let value: Value
    public let derivative: Value
    public let secondDerivative: Value
}

/// The result `FdStencilUniformResult`.
public struct FdStencilUniformResult<Value: Sendable>: Sendable {
    public let values: [Value]
    public let count: Int
}

/// The result `LinearNdGradResult`.
public struct LinearNdGradResult<Value: Sendable>: Sendable {
    public let value: Value
    public let grad: [Value]
}

/// The result `PchipUResult`.
public struct PchipUResult<Value: Sendable>: Sendable {
    public let result: UncertainValue<Value>
    public let ruleSwitch: Bool
}

/// The result `PchipUXqResult`.
public struct PchipUXqResult<Value: Sendable>: Sendable {
    public let result: UncertainValue<Value>
    public let ruleSwitch: Bool
}

/// The result `RbfFitResult`.
public struct RbfFitResult<Value: Sendable>: Sendable {
    public let coef: [Value]
    public let cond: Value
}

/// The result `SmoothingInfo`.
public struct SmoothingInfo<Value: Sendable>: Sendable {
    public let lambda: Value
    public let edf: Value
    public let sse: Value
}

/// The result `SmoothingSplineGcvResult`.
public struct SmoothingSplineGcvResult<Value: Sendable>: Sendable {
    public let fit: [Value]
    public let slopes: [Value]
    public let result: SmoothingInfo<Value>
}

/// The result `SmoothingSplineLambdaResult`.
public struct SmoothingSplineLambdaResult<Value: Sendable>: Sendable {
    public let fit: [Value]
    public let slopes: [Value]
    public let result: SmoothingInfo<Value>
}

/// The result `SmoothingSplineSseResult`.
public struct SmoothingSplineSseResult<Value: Sendable>: Sendable {
    public let fit: [Value]
    public let slopes: [Value]
    public let result: SmoothingInfo<Value>
}

/// The result `Surface`.
public struct Surface<Value: Sendable>: Sendable {
    public let value: Value
    public let dx: Value
    public let dy: Value
}

/// The result `Surface3`.
public struct Surface3<Value: Sendable>: Sendable {
    public let value: Value
    public let dx: Value
    public let dy: Value
    public let dw: Value
}

/// The result `UncertainValue`.
public struct UncertainValue<Value: Sendable>: Sendable {
    public let value: Value
    public let uncertainty: Value
}
