import Foundation
import XCTest
import RiceMathSampling

/// Replays the data of tests/fixtures/ with the tolerances of the Java replay test.
final class ReplayTests: XCTestCase {
    private func draw64(_ fn: String, _ a: [Double], _ g: SplitMix64) throws -> Double {
        let s = g.next
        switch fn {
        case "standard_normal": return try Sampling.standardNormal(source: s)
        case "normal": return try Sampling.normal(mean: a[0], standardDeviation: a[1], source: s)
        case "normal_tail": return try Sampling.normalTail(a: a[0], source: s)
        case "exponential": return try Sampling.exponential(rate: a[0], source: s)
        case "weibull": return try Sampling.weibull(shape: a[0], scale: a[1], source: s)
        case "gumbel": return try Sampling.gumbel(location: a[0], scale: a[1], source: s)
        case "logistic": return try Sampling.logistic(location: a[0], scale: a[1], source: s)
        case "cauchy": return try Sampling.cauchy(location: a[0], scale: a[1], source: s)
        case "pareto": return try Sampling.pareto(shape: a[0], scale: a[1], source: s)
        case "gamma": return try Sampling.gamma(shape: a[0], scale: a[1], source: s)
        case "beta": return try Sampling.beta(a: a[0], b: a[1], source: s)
        case "chi_squared": return try Sampling.chiSquared(degreesOfFreedom: a[0], source: s)
        case "student_t": return try Sampling.studentT(degreesOfFreedom: a[0], source: s)
        case "uniform_fine": return try Sampling.uniformFine(source: s)
        default: throw TestFailure("unknown function \(fn)")
        }
    }

    private func draw32(_ fn: String, _ d: [Double], _ g: SplitMix64) throws -> Double {
        let a = d.map { Float($0) }
        let s = g.next
        switch fn {
        case "standard_normal": return Double(try Sampling.standardNormalF32(source: s))
        case "normal": return Double(try Sampling.normal(mean: a[0], standardDeviation: a[1], source: s))
        case "normal_tail": return Double(try Sampling.normalTail(a: a[0], source: s))
        case "exponential": return Double(try Sampling.exponential(rate: a[0], source: s))
        case "weibull": return Double(try Sampling.weibull(shape: a[0], scale: a[1], source: s))
        case "gumbel": return Double(try Sampling.gumbel(location: a[0], scale: a[1], source: s))
        case "logistic": return Double(try Sampling.logistic(location: a[0], scale: a[1], source: s))
        case "cauchy": return Double(try Sampling.cauchy(location: a[0], scale: a[1], source: s))
        case "pareto": return Double(try Sampling.pareto(shape: a[0], scale: a[1], source: s))
        case "gamma": return Double(try Sampling.gamma(shape: a[0], scale: a[1], source: s))
        case "beta": return Double(try Sampling.beta(a: a[0], b: a[1], source: s))
        case "chi_squared": return Double(try Sampling.chiSquared(degreesOfFreedom: a[0], source: s))
        case "student_t": return Double(try Sampling.studentT(degreesOfFreedom: a[0], source: s))
        case "uniform_fine": return Double(try Sampling.uniformFineF32(source: s))
        default: throw TestFailure("unknown function \(fn)")
        }
    }

    private func spaceFilling(_ fn: String, _ a: [Double], _ row: [String], _ f32: Bool) throws -> Double {
        let n = Int(a[0])
        let d = a.count > 1 ? Int(a[1]) : 1
        let index = Int(part(row[1], "i", 0))
        let g = SplitMix64(part(row[1], "s", 0))
        var perm = [UInt32](repeating: 0, count: n)
        if f32 {
            var out = [Float](repeating: 0, count: n * d)
            if fn == "stratified" {
                try Sampling.stratified(out: &out, source: g.next)
            } else {
                try Sampling.latinHypercube(n: n, out: &out, perm: &perm, source: g.next)
            }
            return Double(out[index])
        }
        var out = [Double](repeating: 0, count: n * d)
        if fn == "stratified" {
            try Sampling.stratified(out: &out, source: g.next)
        } else {
            try Sampling.latinHypercube(n: n, out: &out, perm: &perm, source: g.next)
        }
        return out[index]
    }

    private func errorMatches(_ want: String, _ e: SamplingError) -> Bool {
        if want.hasPrefix("InvalidInput:") {
            return e.kind == .invalidInput && e.field == String(want.dropFirst(13))
        }
        return (want == "NoValue" && e.kind == .noValue) || (want == "NoConvergence" && e.kind == .noConvergence)
    }

    private func lastOf<T>(_ variant: String, _ draw: () throws -> T) rethrows -> T {
        var last = try draw()
        for _ in 0..<part(variant, "i", 0) {
            last = try draw()
        }
        return last
    }

    /// Replays one table of f64 or f32 values and returns the failures and the function names.
    private func floatFile(_ file: String, f32: Bool) throws -> (failures: [String], names: Set<String>) {
        let eps = f32 ? 0x1p-23 : 0x1p-52
        var failures: [String] = []
        var names: Set<String> = []
        var count = 0
        for r in try Repo.rows("tests/fixtures/" + file) {
            let fn = r[0]
            names.insert(fn)
            let tag = "\(file) \(fn) \(r[1]) \(r[2])"
            let a = doubles(r[2])
            let seed = part(r[1], "s", 0)
            count += 1
            do {
                let y: Double
                if fn == "uniform_open" {
                    let bits = UInt64(r[1].dropFirst()) ?? 0
                    y = f32 ? Double(try Sampling.uniformOpenF32(bits: bits)) : try Sampling.uniformOpen(bits: bits)
                } else if fn == "stratified" || fn == "latin_hypercube" {
                    y = try spaceFilling(fn, a, r, f32)
                } else {
                    let g = SplitMix64(seed)
                    y = try lastOf(r[1]) { f32 ? try draw32(fn, a, g) : try draw64(fn, a, g) }
                }
                if r[3] != "-" {
                    failures.append("\(tag): no error, wanted \(r[3])")
                    continue
                }
                let o = number(r[4])
                let bound = number(r[7]) * eps * number(r[6])
                var ok = bound <= 0 ? y.bitPattern == o.bitPattern : abs(y - o) <= bound
                if ok && r[8] != "-" {
                    let x = number(r[8])
                    ok = abs(y - x) <= bound + abs(x - o)
                }
                if !ok {
                    failures.append("\(tag): got \(y), expected \(o)")
                }
            } catch let e as SamplingError {
                if r[3] == "-" || !errorMatches(r[3], e) {
                    failures.append("\(tag): \(e) wanted \(r[3])")
                }
            }
        }
        if count <= 1000 {
            failures.append("\(file): only \(count) rows")
        }
        return (failures, names)
    }

    func testValuesInDouble() throws {
        let (failures, _) = try floatFile("values.tsv", f32: false)
        XCTAssertTrue(failures.isEmpty, "\(failures.count) failures: \(failures.prefix(20))")
    }

    func testValuesInFloat() throws {
        let (failures, _) = try floatFile("values_f32.tsv", f32: true)
        XCTAssertTrue(failures.isEmpty, "\(failures.count) failures: \(failures.prefix(20))")
    }

    private func integerRow(_ r: [String]) throws -> [UInt64] {
        let fn = r[0]
        let g = SplitMix64(part(r[1], "s", 0))
        let s = g.next
        let f32 = r[1].hasPrefix("f32/")
        switch fn {
        case "splitmix64": return [g.next(), g.next(), g.next(), g.next()]
        case "uniform_below":
            let n = UInt64(r[2]) ?? 0
            return [try lastOf(r[1]) { try Sampling.uniformBelow(n: n, source: s) }]
        case "shuffle":
            var items = (0..<UInt64(r[2])!).map { $0 }
            try Sampling.shuffleU64(items: &items, source: s)
            return items
        case "bernoulli":
            let p = number(r[2])
            let v = try lastOf(r[1]) {
                f32 ? try Sampling.bernoulli(p: Float(p), source: s) : try Sampling.bernoulli(p: p, source: s)
            }
            return [v ? 1 : 0]
        case "geometric":
            let p = number(r[2])
            return [try lastOf(r[1]) {
                f32 ? try Sampling.geometric(p: Float(p), source: s) : try Sampling.geometric(p: p, source: s)
            }]
        case "bernoulli_ratio":
            let nd = integers(r[2])
            let v = try lastOf(r[1]) { try Sampling.bernoulliRatio(numerator: nd[0], denominator: nd[1], source: s) }
            return [v ? 1 : 0]
        default: return try integerRowLists(r, g)
        }
    }

    private func integerRowLists(_ r: [String], _ g: SplitMix64) throws -> [UInt64] {
        let s = g.next
        switch r[0] {
        case "choose_sorted":
            let nk = integers(r[2])
            var out = [UInt64](repeating: 0, count: Int(nk[1]))
            try Sampling.chooseSorted(n: nk[0], out: &out, source: s)
            return out
        case "reservoir_offer":
            let nk = integers(r[2])
            var out = [UInt64](repeating: 0, count: Int(nk[1]))
            var seen: UInt64 = 0
            for item in 0..<nk[0] {
                try Sampling.reservoirOffer(items: &out, seen: &seen, item: item, source: s)
            }
            return Array(out.prefix(Int(min(nk[0], nk[1]))))
        case "weighted_reservoir_offer": return try weighted(r, s)
        case "alias_build", "alias_sample": return try alias(r, s)
        default: throw TestFailure("unknown function \(r[0])")
        }
    }

    private func weighted(_ r: [String], _ s: @escaping RandomSource) throws -> [UInt64] {
        let k = Int(part(r[1], "k", 0))
        let w = doubles(r[2])
        var items = [UInt64](repeating: 0, count: k)
        var len = 0
        if r[1].hasPrefix("f32/") {
            var keys = [Float](repeating: 0, count: k)
            for (i, x) in w.enumerated() {
                try Sampling.weightedReservoirOffer(items: &items, keys: &keys, len: &len, item: UInt64(i), weight: Float(x), source: s)
            }
        } else {
            var keys = [Double](repeating: 0, count: k)
            for (i, x) in w.enumerated() {
                try Sampling.weightedReservoirOffer(items: &items, keys: &keys, len: &len, item: UInt64(i), weight: x, source: s)
            }
        }
        return Array(items.prefix(len))
    }

    private func alias(_ r: [String], _ s: @escaping RandomSource) throws -> [UInt64] {
        let weights = integers(r[2])
        var threshold = [UInt64](repeating: 0, count: weights.count)
        var alias = [UInt32](repeating: 0, count: weights.count)
        var work = [UInt32](repeating: 0, count: weights.count)
        let total = try Sampling.aliasBuild(weights: weights, threshold: &threshold, alias: &alias, work: &work)
        if r[0] == "alias_build" {
            return [total] + threshold + alias.map { UInt64($0) }
        }
        return [UInt64(try lastOf(r[1]) { try Sampling.aliasSample(threshold: threshold, alias: alias, total: total, source: s) })]
    }

    func testIntegers() throws {
        var failures: [String] = []
        var count = 0
        for r in try Repo.rows("tests/fixtures/integers.tsv") {
            let tag = "integers \(r[0]) \(r[1]) \(r[2])"
            let wantError = r[3] != "-"
            do {
                let got = try integerRow(r)
                if wantError {
                    failures.append("\(tag): no error, wanted \(r[3])")
                } else if got != integers(r[4]) {
                    failures.append("\(tag): got \(got) expected \(r[4])")
                }
            } catch let e as SamplingError {
                if !wantError || !errorMatches(r[3], e) {
                    failures.append("\(tag): \(e)")
                }
            }
            count += 1
        }
        if count <= 450 {
            failures.append("integers: only \(count) rows")
        }
        XCTAssertTrue(failures.isEmpty, "\(failures.count) failures: \(failures.prefix(20))")
    }

    /// A function with no replay data is named here with the reason; it is not a failure.
    func testNamesFunctionsWithoutReplayData() throws {
        var replayed: Set<String> = []
        for file in ["values.tsv", "values_f32.tsv", "integers.tsv"] {
            for r in try Repo.rows("tests/fixtures/" + file) {
                replayed.insert(r[0])
            }
        }
        XCTAssertFalse(replayed.isEmpty, "the replay data has no rows")
        let listed = try CoverageTests.notInThisPackage()
        var named: Set<String> = []
        let metadata: Set<String> = ["error_kind", "error_kind_name", "version"]
        for name in try CoverageTests.headerNames() where listed[name] == nil {
            var base = String(name.dropFirst("rm_sampling_".count))
            if base.hasSuffix("_f32") { base = String(base.dropLast(4)) }
            if !metadata.contains(base) && named.insert(base).inserted && !replayed.contains(base) && !replayed.contains(base.replacingOccurrences(of: "_u64", with: "")) {
                print("no replay data: \(base): the replay tables of tests/fixtures/ have no rows for this function")
            }
        }
    }
}
