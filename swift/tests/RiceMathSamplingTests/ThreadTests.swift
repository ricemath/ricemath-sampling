import Foundation
import XCTest
import RiceMathSampling

private func sampleRun(seed: UInt64) throws -> [Double] {
    let g = SplitMix64(seed)
    var out: [Double] = []
    for i in 0..<2000 {
        out.append(i % 2 == 0
            ? try Sampling.gamma(shape: 2.5, scale: 1.0, source: g.next)
            : try Sampling.normal(mean: 0.0, standardDeviation: 1.0, source: g.next))
    }
    return out
}

private final class Results: @unchecked Sendable {
    private let lock = NSLock()
    private var values: [Int: [Double]] = [:]
    private var failures = 0

    func store(_ index: Int, _ value: [Double]?) {
        lock.lock()
        defer { lock.unlock() }
        if let value { values[index] = value } else { failures += 1 }
    }

    func snapshot() -> ([Int: [Double]], Int) {
        lock.lock()
        defer { lock.unlock() }
        return (values, failures)
    }
}

final class ThreadTests: XCTestCase {
    func testFourThreadsGiveTheResultsOfOneThread() throws {
        let single = try (0..<4).map { try sampleRun(seed: UInt64(100 + $0)) }
        let results = Results()
        let group = DispatchGroup()
        for t in 0..<4 {
            group.enter()
            let thread = Thread {
                var last: [Double]?
                for _ in 0..<5 { last = try? sampleRun(seed: UInt64(100 + t)) }
                results.store(t, last)
                group.leave()
            }
            thread.start()
        }
        group.wait()
        let (values, failures) = results.snapshot()
        XCTAssertEqual(failures, 0)
        for t in 0..<4 {
            XCTAssertEqual(values[t], single[t], "thread \(t) differs")
        }
    }
}
