import Foundation
import XCTest

final class CoverageTests: XCTestCase {
    /// The names of the C functions in the header, read when the test runs.
    static func headerNames() throws -> [String] {
        let text = try Repo.read("capi/include/ricemath_sampling.h")
        var names: [String] = []
        for raw in text.split(separator: "\n") where !raw.hasPrefix("#") && !raw.hasPrefix("/*") {
            var line = raw
            if line.hasPrefix("RM_SAMPLING_DEPRECATED("), let end = line.range(of: "\") ") {
                line = line[end.upperBound...]
            }
            guard let open = line.firstIndex(of: "("), line.hasSuffix(");") else { continue }
            let head = line[..<open]
            if let name = head.split(whereSeparator: { $0 == " " || $0 == "*" }).last,
               name.hasPrefix("rm_sampling_"), !head.hasPrefix("typedef") {
                if !names.contains(String(name)) {
                    names.append(String(name))
                }
            }
        }
        return names
    }

    static func notInThisPackage() throws -> [String: String] {
        var out: [String: String] = [:]
        for row in try Repo.rows("swift/not-in-this-package.tsv") where row.count >= 2 {
            out["rm_sampling_" + row[0]] = row[1]
        }
        return out
    }

    func testEveryHeaderFunctionHasACallOrAReason() throws {
        let names = try Self.headerNames()
        XCTAssertFalse(names.isEmpty, "no function name was found in the C header")
        let listed = try Self.notInThisPackage()
        let sources = try Repo.root().appendingPathComponent("swift/Sources/RiceMathSampling")
        let files = try FileManager.default.contentsOfDirectory(atPath: sources.path)
            .filter { $0.hasSuffix(".swift") }
        XCTAssertFalse(files.isEmpty, "no Swift source file was found")
        var text = ""
        for file in files {
            text += try Repo.read("swift/Sources/RiceMathSampling/" + file)
        }
        var missing: [String] = []
        for name in names where !text.contains(name + "(") && listed[name] == nil {
            missing.append(name)
        }
        XCTAssertTrue(missing.isEmpty, "no Swift call and no line in not-in-this-package.tsv for: \(missing)")
    }

    func testEachListedFunctionIsInTheHeaderWithAReason() throws {
        let names = Set(try Self.headerNames())
        for (name, reason) in try Self.notInThisPackage() {
            XCTAssertTrue(names.contains(name), "not-in-this-package.tsv names \(name), which is not in the header")
            XCTAssertFalse(reason.isEmpty, "the line of \(name) has no reason")
        }
    }
}
