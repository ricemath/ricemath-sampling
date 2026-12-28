import XCTest
import RiceMathSampling

final class ErrorTests: XCTestCase {
    func testInvalidInputNamesTheArgument() {
        let g = SplitMix64(1)
        XCTAssertThrowsError(try Sampling.exponential(rate: -1.0, source: g.next)) { error in
            guard let e = error as? SamplingError else { return XCTFail("not a SamplingError: \(error)") }
            XCTAssertEqual(e.kind, .invalidInput)
            XCTAssertEqual(e.kind.name, "invalid_input")
            XCTAssertEqual(e.field, "rate")
            XCTAssertEqual(e.argumentIndex, 0)
            XCTAssertEqual(e.reason, "must be finite and positive")
        }
    }

    func testFloatFormThrowsToo() {
        let g = SplitMix64(1)
        XCTAssertThrowsError(try Sampling.exponential(rate: Float(-1), source: g.next)) { error in
            XCTAssertEqual((error as? SamplingError)?.kind, .invalidInput)
        }
    }

    func testErrorOfASlice() {
        let g = SplitMix64(1)
        var out = [UInt64](repeating: 0, count: 5)
        XCTAssertThrowsError(try Sampling.chooseSorted(n: 2, out: &out, source: g.next)) { error in
            XCTAssertEqual((error as? SamplingError)?.kind, .invalidInput)
        }
    }

    func testErrorOfTheRandomSourceReachesTheCaller() {
        struct Broken: Error {}
        XCTAssertThrowsError(try Sampling.normal(mean: 0.0, standardDeviation: 1.0, source: { throw Broken() })) { error in
            XCTAssertTrue(error is Broken, "got \(error)")
        }
    }

    func testVersionIsNotEmpty() {
        XCTAssertFalse(Sampling.version().isEmpty)
    }
}
