import Foundation
import XCTest

/// The SplitMix64 generator that the replay data of this repository uses.
final class SplitMix64 {
    private var state: UInt64

    init(_ seed: UInt64) {
        state = seed
    }

    func next() -> UInt64 {
        state &+= 0x9e37_79b9_7f4a_7c15
        var z = state
        z = (z ^ (z >> 30)) &* 0xbf58_476d_1ce4_e5b9
        z = (z ^ (z >> 27)) &* 0x94d0_49bb_1331_11eb
        return z ^ (z >> 31)
    }
}

enum Repo {
    /// The root of the repository: the first folder above this file with the C header.
    static func root() throws -> URL {
        var dir = URL(fileURLWithPath: #filePath).deletingLastPathComponent()
        for _ in 0..<12 {
            let header = dir.appendingPathComponent("capi/include/ricemath_sampling.h")
            if FileManager.default.fileExists(atPath: header.path) {
                return dir
            }
            dir.deleteLastPathComponent()
        }
        throw TestFailure("the repository root with capi/include/ricemath_sampling.h is not found")
    }

    static func read(_ relative: String) throws -> String {
        let url = try root().appendingPathComponent(relative)
        guard let text = try? String(contentsOf: url, encoding: .utf8) else {
            throw TestFailure("cannot read \(relative)")
        }
        return text
    }

    /// The rows of a table file: tab separated, without comment lines and without the header.
    static func rows(_ relative: String) throws -> [[String]] {
        try read(relative).split(separator: "\n", omittingEmptySubsequences: true).compactMap { line in
            if line.hasPrefix("#") || line.hasPrefix("function\t") {
                return nil
            }
            return line.split(separator: "\t", omittingEmptySubsequences: false).map(String.init)
        }
    }
}

struct TestFailure: Error, CustomStringConvertible {
    let description: String

    init(_ description: String) {
        self.description = description
    }
}

/// The number after the letter of a variant part, for example 7 for `s7`.
func part(_ variant: String, _ letter: Character, _ fallback: UInt64) -> UInt64 {
    for piece in variant.split(separator: "/") where piece.first == letter {
        if let value = UInt64(piece.dropFirst()) {
            return value
        }
    }
    return fallback
}

func number(_ text: String) -> Double {
    switch text {
    case "nan": return .nan
    case "inf": return .infinity
    case "-inf": return -.infinity
    default: return Double(text) ?? .nan
    }
}

func doubles(_ list: String) -> [Double] {
    list == "-" || list.isEmpty ? [] : list.split(separator: ",").map { number(String($0)) }
}

func integers(_ list: String) -> [UInt64] {
    list == "-" || list.isEmpty ? [] : list.split(separator: ",").compactMap { UInt64($0) }
}
