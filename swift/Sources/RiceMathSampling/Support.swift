import CRiceMathSampling

/// A source of 64 random bits. The library calls it each time it needs random bits.
///
/// When the source throws an error, the call of the library throws the same error.
public typealias RandomSource = () throws -> UInt64

/// The kind of an error of the library.
public enum ErrorKind: Int32, Sendable {
    case invalidInput = 1
    case noValue = 2
    case noConvergence = 3
    case nullPointer = 4
    case panic = 5
    case unknownError = 6

    /// The name that the C library gives to this kind, for example `invalid_input`.
    public var name: String {
        String(cString: rm_sampling_error_kind_name(rawValue))
    }
}

/// The error that a function of the library throws when it cannot use its input.
public struct SamplingError: Error, Sendable, CustomStringConvertible {
    /// The status code of the C library.
    public let code: Int32
    /// The kind of the error.
    public let kind: ErrorKind
    /// The name of the argument at fault, or an empty text.
    public let field: String
    /// The position of the argument at fault, counted from 0, or nil.
    public let argumentIndex: Int?
    /// The reason in plain words, or an empty text.
    public let reason: String
    /// The number that the library expected, when it gives one.
    public let expected: UInt64?
    /// The number that the library found, when it gives one.
    public let found: UInt64?
    /// The index in the input, when the library gives one.
    public let index: UInt64?
    /// The value that the library expected, when it gives one.
    public let expectedValue: Double?
    /// The value that the library found, when it gives one.
    public let foundValue: Double?

    public var description: String {
        "\(kind.name) in \(field): \(reason)"
    }

    init(code: Int32, detail: rm_sampling_error_detail) {
        self.code = code
        kind = ErrorKind(rawValue: rm_sampling_error_kind(code)) ?? .unknownError
        let position = Int(code) / 256
        argumentIndex = position > 0 ? position - 1 : nil
        var copy = detail
        field = withUnsafePointer(to: &copy.field) {
            $0.withMemoryRebound(to: CChar.self, capacity: 32) { String(cString: $0) }
        }
        reason = withUnsafePointer(to: &copy.reason) {
            $0.withMemoryRebound(to: CChar.self, capacity: 128) { String(cString: $0) }
        }
        expected = detail.set & RM_SAMPLING_DETAIL_EXPECTED != 0 ? detail.expected : nil
        found = detail.set & RM_SAMPLING_DETAIL_FOUND != 0 ? detail.found : nil
        index = detail.set & RM_SAMPLING_DETAIL_INDEX != 0 ? detail.index : nil
        expectedValue = detail.set & RM_SAMPLING_DETAIL_EXPECTED_VALUE != 0
            ? detail.expected_value : nil
        foundValue = detail.set & RM_SAMPLING_DETAIL_FOUND_VALUE != 0 ? detail.found_value : nil
    }
}

/// Holds the random source for the C callback and the first error that the source threw.
final class SourceBox {
    private let next: RandomSource
    var error: Error?

    init(_ next: @escaping RandomSource) {
        self.next = next
    }

    func draw() -> UInt64 {
        do {
            return try next()
        } catch {
            if self.error == nil {
                self.error = error
            }
            return 0
        }
    }
}

private func sourceCallback(_ context: UnsafeMutableRawPointer?) -> UInt64 {
    guard let context else {
        return 0
    }
    return Unmanaged<SourceBox>.fromOpaque(context).takeUnretainedValue().draw()
}

typealias DetailPointer = UnsafeMutablePointer<rm_sampling_error_detail>

/// Runs a call of the C library that needs a random source. Returns the error, or nil.
func run(
    source: RandomSource,
    _ body: (rm_sampling_next_u64, UnsafeMutableRawPointer, DetailPointer) -> Int32
) -> Error? {
    withoutActuallyEscaping(source) { escaping in
        let box = SourceBox(escaping)
        var detail = rm_sampling_error_detail()
        let callback: rm_sampling_next_u64 = sourceCallback
        let code = withExtendedLifetime(box) {
            body(callback, Unmanaged.passUnretained(box).toOpaque(), &detail)
        }
        if let error = box.error {
            return error
        }
        return code == 0 ? nil : SamplingError(code: code, detail: detail)
    }
}

/// Runs a call of the C library that needs no random source. Returns the error, or nil.
func run(_ body: (DetailPointer) -> Int32) -> Error? {
    var detail = rm_sampling_error_detail()
    let code = body(&detail)
    return code == 0 ? nil : SamplingError(code: code, detail: detail)
}

extension Sampling {
    /// The version text of the C library.
    public static func version() -> String {
        String(cString: rm_sampling_version())
    }
}
