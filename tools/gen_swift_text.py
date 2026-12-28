"""Fixed Swift text that tools/gen_swift.py writes as Types.swift."""

TYPES_SWIFT = r'''// DO NOT EDIT: written by tools/gen_swift.py from capi/include/ricemath_interp.h.
import CRiceMathInterp

/// The kind of an error. The values are the status codes of the C library.
public enum ErrorKind: Int32, Sendable, CaseIterable {
    case tooFewPoints = 1
    case notIncreasing = 2
    case notFinite = 3
    case lengthMismatch = 4
    case bufferTooShort = 5
    case invalidInput = 6
    case outsideGrid = 7
    case outOfRange = 8
    case nullPointer = 9
    case panic = 10
    case unknownError = 11
}

/// What a call does for a point outside the knots.
public enum Extrapolate: Int32, Sendable {
    /// Throw an error.
    case error = 0
    /// Use the end piece.
    case endPiece = 1
}

/// What a call does for a point outside the axes of a grid in 3 or more dimensions.
public enum Outside: Int32, Sendable {
    /// Throw an error.
    case error = 0
    /// Use the nearest edge.
    case edge = 1
    /// Extend the end pieces.
    case extend = 2
}

/// The end rule of a B-spline.
public enum BsplineEnd: Int32, Sendable {
    case notAKnot = 0
    case natural = 1
    case clamped = 2
}

/// The kind of a scattered-data basis function.
public enum RbfKernel: Int32, Sendable {
    case thinPlate = 0
    case cubic = 1
    case gaussian = 2
    case multiquadric = 3
}

/// The shape of a finite-difference stencil.
public enum StencilKind: Int32, Sendable {
    case central = 0
    case forward = 1
    case backward = 2
}

/// The kind of an end rule of a cubic spline.
public enum EndKind: Int32, Sendable {
    case notAKnot = 0
    case natural = 1
    case clamped = 2
    case secondDerivative = 3
}

/// The end rule of a cubic spline. `left` and `right` are used for two kinds only.
public struct End: Sendable, Equatable {
    public let kind: EndKind
    public let left: Double
    public let right: Double

    public init(kind: EndKind, left: Double = 0, right: Double = 0) {
        self.kind = kind
        self.left = left
        self.right = right
    }

    public static let notAKnot = End(kind: .notAKnot)
    public static let natural = End(kind: .natural)

    /// Slopes `left` and `right` at the two ends.
    public static func clamped(left: Double, right: Double) -> End {
        End(kind: .clamped, left: left, right: right)
    }

    /// Second derivatives `left` and `right` at the two ends.
    public static func secondDerivative(left: Double, right: Double) -> End {
        End(kind: .secondDerivative, left: left, right: right)
    }
}

/// An error of the library.
public struct InterpError: Error, Sendable, CustomStringConvertible {
    /// The kind of the error.
    public let kind: ErrorKind
    /// The status code of the C library, or 0 when the Swift layer found the error.
    public let code: Int32
    /// The zero-based position of the argument of the C call, or nil.
    public let position: Int?
    /// The name of the argument, or an empty text.
    public let field: String
    /// The reason, or an empty text.
    public let reason: String
    /// The expected length, when the library gives it.
    public let expected: UInt64?
    /// The length that was found, when the library gives it.
    public let found: UInt64?
    /// The index of the first bad value, when the library gives it.
    public let index: UInt64?

    init(code: Int32, detail: rm_interp_error_detail) {
        self.kind = ErrorKind(rawValue: rm_interp_error_kind(code)) ?? .unknownError
        self.code = code
        let pos = Int(code >> 8) - 1
        self.position = pos >= 0 ? pos : nil
        self.field = textOf(detail.field)
        self.reason = textOf(detail.reason)
        self.expected = detail.set & 1 != 0 ? detail.expected : nil
        self.found = detail.set & 2 != 0 ? detail.found : nil
        self.index = detail.set & 4 != 0 ? detail.index : nil
    }

    public init(kind: ErrorKind, field: String) {
        self.kind = kind
        self.code = 0
        self.position = nil
        self.field = field
        self.reason = "the length of \(field) is not the length that the call needs"
        self.expected = nil
        self.found = nil
        self.index = nil
    }

    public var description: String {
        var text = "\(kind)"
        if !field.isEmpty { text += " in \(field)" }
        if !reason.isEmpty { text += ": \(reason)" }
        return text
    }
}

func textOf<Tuple>(_ tuple: Tuple) -> String {
    withUnsafeBytes(of: tuple) { raw in
        String(decoding: raw.prefix { $0 != 0 }, as: UTF8.self)
    }
}

func readArray<Element>(_ pointer: UnsafeMutablePointer<Element>, _ count: Int) -> [Element] {
    Array(UnsafeBufferPointer(start: pointer, count: count))
}

/// Memory for one call. `release` frees it.
final class Arena {
    private var blocks: [UnsafeMutableRawPointer] = []

    func input<Element>(_ array: [Element]) throws -> UnsafePointer<Element> {
        let pointer: UnsafeMutablePointer<Element> = try allocate(array.count)
        pointer.initialize(from: array, count: array.count)
        return UnsafePointer(pointer)
    }

    func optionalInput<Element>(_ array: [Element]) -> UnsafePointer<Element>? {
        guard !array.isEmpty, let pointer = try? input(array) else { return nil }
        return pointer
    }

    func output<Element: Numeric>(_ count: Int) throws -> UnsafeMutablePointer<Element> {
        let pointer: UnsafeMutablePointer<Element> = try allocate(count)
        pointer.initialize(repeating: .zero, count: max(count, 1))
        return pointer
    }

    private func allocate<Element>(_ count: Int) throws -> UnsafeMutablePointer<Element> {
        guard count >= 0, count <= 1 << 27 else {
            throw InterpError(kind: .invalidInput, field: "length")
        }
        let raw = UnsafeMutableRawPointer.allocate(
            byteCount: max(count, 1) * MemoryLayout<Element>.stride,
            alignment: MemoryLayout<Element>.alignment
        )
        blocks.append(raw)
        return raw.bindMemory(to: Element.self, capacity: max(count, 1))
    }

    func release() {
        for block in blocks { block.deallocate() }
        blocks = []
    }
}
'''
