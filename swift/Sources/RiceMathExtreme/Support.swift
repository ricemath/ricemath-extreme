import CRiceMathExtreme

/// The kind of a library error.
public enum ErrorKind: Int32, Sendable {
    case invalidInput = 1
    case noValue = 2
    case noConvergence = 3
    case nullPointer = 4
    case panic = 5
    case unknownError = 6
    case invalidStdDev = 7
}

/// An error that the C library reports.
public struct ExtremeError: Error, Sendable, CustomStringConvertible {
    /// The raw status code: kind + 256 * (position + 1).
    public let code: Int32
    /// The kind of the error.
    public let kind: ErrorKind
    /// The zero-based C argument position, or nil when no argument applies.
    public let position: Int?
    /// The name of the input that caused the error, or an empty string.
    public let field: String
    /// The reason from the C library.
    public let reason: String
    /// The expected count, when the library gives it.
    public let expected: UInt64?
    /// The found count, when the library gives it.
    public let found: UInt64?
    /// The index of a bad sample element, when the library gives it.
    public let index: UInt64?
    /// The expected value, when the library gives it.
    public let expectedValue: Double?
    /// The found value, when the library gives it.
    public let foundValue: Double?

    init(code: Int32, detail: rm_extreme_error_detail) {
        self.code = code
        self.kind = ErrorKind(rawValue: code & 255) ?? .unknownError
        self.position = code >> 8 > 0 ? Int(code >> 8) - 1 : nil
        var copy = detail
        self.field = withUnsafePointer(to: &copy.field) {
            $0.withMemoryRebound(to: CChar.self, capacity: 32) { String(cString: $0) }
        }
        self.reason = withUnsafePointer(to: &copy.reason) {
            $0.withMemoryRebound(to: CChar.self, capacity: 128) { String(cString: $0) }
        }
        self.expected = detail.set & 1 != 0 ? detail.expected : nil
        self.found = detail.set & 2 != 0 ? detail.found : nil
        self.index = detail.set & 4 != 0 ? detail.index : nil
        self.expectedValue = detail.set & 8 != 0 ? detail.expected_value : nil
        self.foundValue = detail.set & 16 != 0 ? detail.found_value : nil
    }

    public var description: String {
        "\(kind) at \(position.map(String.init) ?? "none"), field \(field): \(reason)"
    }
}

/// An argument that the package rejects before the C call.
public enum ArgumentError: Error, Sendable, Equatable {
    case covarianceLength(Int)
    case negativeCount(String)
    case inputLength(expected: Int, found: Int)
}

/// A value with a standard deviation.
public struct Measured<T: Sendable>: Sendable {
    public var value: T
    public var stdDev: T
    public init(_ value: T, stdDev: T) {
        self.value = value
        self.stdDev = stdDev
    }
}

/// The note of a measured result.
public struct Note: Sendable, Equatable {
    public enum Kind: Int32, Sendable { case nearLimit = 1, unavailable = 2, other = 0 }
    public let kind: Kind
    /// The zero-based position of the input, or nil.
    public let position: Int?
    public let text: String
}

/// A result with a standard deviation and a note.
public struct MeasuredResult<T: Sendable>: Sendable {
    public let value: T
    public let stdDev: T
    /// Nil when there is nothing to report. Read this before you use the value.
    public let note: Note?

    init(_ value: T, _ stdDev: T, _ note: Int32) {
        self.value = value
        self.stdDev = stdDev
        if note == 0 {
            self.note = nil
        } else {
            let text = rm_extreme_note_text(note).map { String(cString: $0) } ?? ""
            self.note = Note(
                kind: Note.Kind(rawValue: note & 255) ?? .other,
                position: note >> 8 > 0 ? Int(note >> 8) - 1 : nil,
                text: text)
        }
    }
}

/// The results and the gradient of a propagation call.
public struct Propagation<T: Sendable>: Sendable {
    public let results: [MeasuredResult<T>]
    /// One row for each result, one column for each input, row by row.
    public let gradient: [T]
}

/// The location, scale and shape of a fit.
public struct Params<T: Sendable>: Sendable {
    public let loc: T
    public let scale: T
    public let shape: T
}

/// The L-moments of a sample or of a distribution.
public struct LMoments<T: Sendable>: Sendable {
    public let l1: T
    public let l2: T
    public let l3: T
    public let t3: T
}

extension Measured where T == Double {
    var c: rm_measured { rm_measured(value: value, std_dev: stdDev) }
}

extension Measured where T == Float {
    var c: rm_measured_f32 { rm_measured_f32(value: value, std_dev: stdDev) }
}

/// The version of the C library.
public func version() -> String { String(cString: rm_extreme_version()) }

func check(_ code: Int32, _ detail: rm_extreme_error_detail) throws {
    if code != 0 { throw ExtremeError(code: code, detail: detail) }
}

func count(_ value: Int, _ name: String) throws -> Int {
    if value < 0 { throw ArgumentError.negativeCount(name) }
    return value
}

func withData<T, R>(_ data: [T], _ body: (UnsafePointer<T>, Int) -> R) -> R {
    if data.isEmpty {
        let spare = UnsafeMutablePointer<T>.allocate(capacity: 1)
        defer { spare.deallocate() }
        return body(UnsafePointer(spare), 0)
    }
    return data.withUnsafeBufferPointer { body($0.baseAddress!, data.count) }
}

func withCov<T, R>(_ cov: [T], _ body: (UnsafePointer<T>) -> R) throws -> R {
    if cov.count != 9 { throw ArgumentError.covarianceLength(cov.count) }
    return cov.withUnsafeBufferPointer { body($0.baseAddress!) }
}

func checkPropagation(_ values: Int, _ devs: Int, _ correlation: [Double]?, _ inputs: Int) throws {
    if values != inputs { throw ArgumentError.inputLength(expected: inputs, found: values) }
    if devs != inputs { throw ArgumentError.inputLength(expected: inputs, found: devs) }
    if let c = correlation, c.count != inputs * inputs {
        throw ArgumentError.inputLength(expected: inputs * inputs, found: c.count)
    }
}

func withPropagation<T>(
    _ values: [T], _ devs: [T], _ correlation: [Double]?,
    _ body: (UnsafePointer<T>, UnsafePointer<T>, UnsafePointer<Double>?) -> Int32
) -> Int32 {
    values.withUnsafeBufferPointer { v in
        devs.withUnsafeBufferPointer { s in
            if let c = correlation {
                return c.withUnsafeBufferPointer { body(v.baseAddress!, s.baseAddress!, $0.baseAddress!) }
            }
            return body(v.baseAddress!, s.baseAddress!, nil)
        }
    }
}
