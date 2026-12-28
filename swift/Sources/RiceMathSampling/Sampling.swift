// DO NOT EDIT: made by tools/gen_swift.py from capi/include/ricemath_sampling.h.

import CRiceMathSampling

/// The samplers of the C library. A function that has a `Float` input has a `Float` form
/// with the same name; the other `Float` forms end with `F32`.
public enum Sampling {
    /// Calls `rm_sampling_standard_normal`.
    public static func standardNormal(source: RandomSource) throws -> Double {
        var out: Double = 0
        let failure = run(source: source) { next, context, detail in
            rm_sampling_standard_normal(next, context, &out, detail)
        }
        if let failure { throw failure }
        return out
    }

    /// Calls `rm_sampling_standard_normal_f32`.
    public static func standardNormalF32(source: RandomSource) throws -> Float {
        var out: Float = 0
        let failure = run(source: source) { next, context, detail in
            rm_sampling_standard_normal_f32(next, context, &out, detail)
        }
        if let failure { throw failure }
        return out
    }

    /// Calls `rm_sampling_normal`.
    public static func normal(mean: Double, standardDeviation: Double, source: RandomSource) throws -> Double {
        var out: Double = 0
        let failure = run(source: source) { next, context, detail in
            rm_sampling_normal(mean, standardDeviation, next, context, &out, detail)
        }
        if let failure { throw failure }
        return out
    }

    /// Calls `rm_sampling_normal_f32`.
    public static func normal(mean: Float, standardDeviation: Float, source: RandomSource) throws -> Float {
        var out: Float = 0
        let failure = run(source: source) { next, context, detail in
            rm_sampling_normal_f32(mean, standardDeviation, next, context, &out, detail)
        }
        if let failure { throw failure }
        return out
    }

    /// Calls `rm_sampling_normal_tail`.
    public static func normalTail(a: Double, source: RandomSource) throws -> Double {
        var out: Double = 0
        let failure = run(source: source) { next, context, detail in
            rm_sampling_normal_tail(a, next, context, &out, detail)
        }
        if let failure { throw failure }
        return out
    }

    /// Calls `rm_sampling_normal_tail_f32`.
    public static func normalTail(a: Float, source: RandomSource) throws -> Float {
        var out: Float = 0
        let failure = run(source: source) { next, context, detail in
            rm_sampling_normal_tail_f32(a, next, context, &out, detail)
        }
        if let failure { throw failure }
        return out
    }

    /// Calls `rm_sampling_von_mises`.
    public static func vonMises(location: Double, concentration: Double, source: RandomSource) throws -> Double {
        var out: Double = 0
        let failure = run(source: source) { next, context, detail in
            rm_sampling_von_mises(location, concentration, next, context, &out, detail)
        }
        if let failure { throw failure }
        return out
    }

    /// Calls `rm_sampling_von_mises_f32`.
    public static func vonMises(location: Float, concentration: Float, source: RandomSource) throws -> Float {
        var out: Float = 0
        let failure = run(source: source) { next, context, detail in
            rm_sampling_von_mises_f32(location, concentration, next, context, &out, detail)
        }
        if let failure { throw failure }
        return out
    }

    /// Calls `rm_sampling_exponential`.
    public static func exponential(rate: Double, source: RandomSource) throws -> Double {
        var out: Double = 0
        let failure = run(source: source) { next, context, detail in
            rm_sampling_exponential(rate, next, context, &out, detail)
        }
        if let failure { throw failure }
        return out
    }

    /// Calls `rm_sampling_exponential_f32`.
    public static func exponential(rate: Float, source: RandomSource) throws -> Float {
        var out: Float = 0
        let failure = run(source: source) { next, context, detail in
            rm_sampling_exponential_f32(rate, next, context, &out, detail)
        }
        if let failure { throw failure }
        return out
    }

    /// Calls `rm_sampling_weibull`.
    public static func weibull(shape: Double, scale: Double, source: RandomSource) throws -> Double {
        var out: Double = 0
        let failure = run(source: source) { next, context, detail in
            rm_sampling_weibull(shape, scale, next, context, &out, detail)
        }
        if let failure { throw failure }
        return out
    }

    /// Calls `rm_sampling_weibull_f32`.
    public static func weibull(shape: Float, scale: Float, source: RandomSource) throws -> Float {
        var out: Float = 0
        let failure = run(source: source) { next, context, detail in
            rm_sampling_weibull_f32(shape, scale, next, context, &out, detail)
        }
        if let failure { throw failure }
        return out
    }

    /// Calls `rm_sampling_gumbel`.
    public static func gumbel(location: Double, scale: Double, source: RandomSource) throws -> Double {
        var out: Double = 0
        let failure = run(source: source) { next, context, detail in
            rm_sampling_gumbel(location, scale, next, context, &out, detail)
        }
        if let failure { throw failure }
        return out
    }

    /// Calls `rm_sampling_gumbel_f32`.
    public static func gumbel(location: Float, scale: Float, source: RandomSource) throws -> Float {
        var out: Float = 0
        let failure = run(source: source) { next, context, detail in
            rm_sampling_gumbel_f32(location, scale, next, context, &out, detail)
        }
        if let failure { throw failure }
        return out
    }

    /// Calls `rm_sampling_logistic`.
    public static func logistic(location: Double, scale: Double, source: RandomSource) throws -> Double {
        var out: Double = 0
        let failure = run(source: source) { next, context, detail in
            rm_sampling_logistic(location, scale, next, context, &out, detail)
        }
        if let failure { throw failure }
        return out
    }

    /// Calls `rm_sampling_logistic_f32`.
    public static func logistic(location: Float, scale: Float, source: RandomSource) throws -> Float {
        var out: Float = 0
        let failure = run(source: source) { next, context, detail in
            rm_sampling_logistic_f32(location, scale, next, context, &out, detail)
        }
        if let failure { throw failure }
        return out
    }

    /// Calls `rm_sampling_cauchy`.
    public static func cauchy(location: Double, scale: Double, source: RandomSource) throws -> Double {
        var out: Double = 0
        let failure = run(source: source) { next, context, detail in
            rm_sampling_cauchy(location, scale, next, context, &out, detail)
        }
        if let failure { throw failure }
        return out
    }

    /// Calls `rm_sampling_cauchy_f32`.
    public static func cauchy(location: Float, scale: Float, source: RandomSource) throws -> Float {
        var out: Float = 0
        let failure = run(source: source) { next, context, detail in
            rm_sampling_cauchy_f32(location, scale, next, context, &out, detail)
        }
        if let failure { throw failure }
        return out
    }

    /// Calls `rm_sampling_pareto`.
    public static func pareto(shape: Double, scale: Double, source: RandomSource) throws -> Double {
        var out: Double = 0
        let failure = run(source: source) { next, context, detail in
            rm_sampling_pareto(shape, scale, next, context, &out, detail)
        }
        if let failure { throw failure }
        return out
    }

    /// Calls `rm_sampling_pareto_f32`.
    public static func pareto(shape: Float, scale: Float, source: RandomSource) throws -> Float {
        var out: Float = 0
        let failure = run(source: source) { next, context, detail in
            rm_sampling_pareto_f32(shape, scale, next, context, &out, detail)
        }
        if let failure { throw failure }
        return out
    }

    /// Calls `rm_sampling_gamma`.
    public static func gamma(shape: Double, scale: Double, source: RandomSource) throws -> Double {
        var out: Double = 0
        let failure = run(source: source) { next, context, detail in
            rm_sampling_gamma(shape, scale, next, context, &out, detail)
        }
        if let failure { throw failure }
        return out
    }

    /// Calls `rm_sampling_gamma_f32`.
    public static func gamma(shape: Float, scale: Float, source: RandomSource) throws -> Float {
        var out: Float = 0
        let failure = run(source: source) { next, context, detail in
            rm_sampling_gamma_f32(shape, scale, next, context, &out, detail)
        }
        if let failure { throw failure }
        return out
    }

    /// Calls `rm_sampling_beta`.
    public static func beta(a: Double, b: Double, source: RandomSource) throws -> Double {
        var out: Double = 0
        let failure = run(source: source) { next, context, detail in
            rm_sampling_beta(a, b, next, context, &out, detail)
        }
        if let failure { throw failure }
        return out
    }

    /// Calls `rm_sampling_beta_f32`.
    public static func beta(a: Float, b: Float, source: RandomSource) throws -> Float {
        var out: Float = 0
        let failure = run(source: source) { next, context, detail in
            rm_sampling_beta_f32(a, b, next, context, &out, detail)
        }
        if let failure { throw failure }
        return out
    }

    /// Calls `rm_sampling_chi_squared`.
    public static func chiSquared(degreesOfFreedom: Double, source: RandomSource) throws -> Double {
        var out: Double = 0
        let failure = run(source: source) { next, context, detail in
            rm_sampling_chi_squared(degreesOfFreedom, next, context, &out, detail)
        }
        if let failure { throw failure }
        return out
    }

    /// Calls `rm_sampling_chi_squared_f32`.
    public static func chiSquared(degreesOfFreedom: Float, source: RandomSource) throws -> Float {
        var out: Float = 0
        let failure = run(source: source) { next, context, detail in
            rm_sampling_chi_squared_f32(degreesOfFreedom, next, context, &out, detail)
        }
        if let failure { throw failure }
        return out
    }

    /// Calls `rm_sampling_student_t`.
    public static func studentT(degreesOfFreedom: Double, source: RandomSource) throws -> Double {
        var out: Double = 0
        let failure = run(source: source) { next, context, detail in
            rm_sampling_student_t(degreesOfFreedom, next, context, &out, detail)
        }
        if let failure { throw failure }
        return out
    }

    /// Calls `rm_sampling_student_t_f32`.
    public static func studentT(degreesOfFreedom: Float, source: RandomSource) throws -> Float {
        var out: Float = 0
        let failure = run(source: source) { next, context, detail in
            rm_sampling_student_t_f32(degreesOfFreedom, next, context, &out, detail)
        }
        if let failure { throw failure }
        return out
    }

    /// Calls `rm_sampling_uniform_fine`.
    public static func uniformFine(source: RandomSource) throws -> Double {
        var out: Double = 0
        let failure = run(source: source) { next, context, detail in
            rm_sampling_uniform_fine(next, context, &out, detail)
        }
        if let failure { throw failure }
        return out
    }

    /// Calls `rm_sampling_uniform_fine_f32`.
    public static func uniformFineF32(source: RandomSource) throws -> Float {
        var out: Float = 0
        let failure = run(source: source) { next, context, detail in
            rm_sampling_uniform_fine_f32(next, context, &out, detail)
        }
        if let failure { throw failure }
        return out
    }

    /// Calls `rm_sampling_uniform_open`.
    public static func uniformOpen(bits: UInt64) throws -> Double {
        var out: Double = 0
        let failure = run { detail in
            rm_sampling_uniform_open(bits, &out, detail)
        }
        if let failure { throw failure }
        return out
    }

    /// Calls `rm_sampling_uniform_open_f32`.
    public static func uniformOpenF32(bits: UInt64) throws -> Float {
        var out: Float = 0
        let failure = run { detail in
            rm_sampling_uniform_open_f32(bits, &out, detail)
        }
        if let failure { throw failure }
        return out
    }

    /// Calls `rm_sampling_bernoulli`.
    public static func bernoulli(p: Double, source: RandomSource) throws -> Bool {
        var out: Int32 = 0
        let failure = run(source: source) { next, context, detail in
            rm_sampling_bernoulli(p, next, context, &out, detail)
        }
        if let failure { throw failure }
        return out != 0
    }

    /// Calls `rm_sampling_geometric`.
    public static func geometric(p: Double, source: RandomSource) throws -> UInt64 {
        var out: UInt64 = 0
        let failure = run(source: source) { next, context, detail in
            rm_sampling_geometric(p, next, context, &out, detail)
        }
        if let failure { throw failure }
        return out
    }

    /// Calls `rm_sampling_bernoulli_f32`.
    public static func bernoulli(p: Float, source: RandomSource) throws -> Bool {
        var out: Int32 = 0
        let failure = run(source: source) { next, context, detail in
            rm_sampling_bernoulli_f32(p, next, context, &out, detail)
        }
        if let failure { throw failure }
        return out != 0
    }

    /// Calls `rm_sampling_geometric_f32`.
    public static func geometric(p: Float, source: RandomSource) throws -> UInt64 {
        var out: UInt64 = 0
        let failure = run(source: source) { next, context, detail in
            rm_sampling_geometric_f32(p, next, context, &out, detail)
        }
        if let failure { throw failure }
        return out
    }

    /// Calls `rm_sampling_bernoulli_ratio`.
    public static func bernoulliRatio(numerator: UInt64, denominator: UInt64, source: RandomSource) throws -> Bool {
        var out: Int32 = 0
        let failure = run(source: source) { next, context, detail in
            rm_sampling_bernoulli_ratio(numerator, denominator, next, context, &out, detail)
        }
        if let failure { throw failure }
        return out != 0
    }

    /// Calls `rm_sampling_uniform_below`.
    public static func uniformBelow(n: UInt64, source: RandomSource) throws -> UInt64 {
        var out: UInt64 = 0
        let failure = run(source: source) { next, context, detail in
            rm_sampling_uniform_below(n, next, context, &out, detail)
        }
        if let failure { throw failure }
        return out
    }

    /// Calls `rm_sampling_shuffle_u64`.
    public static func shuffleU64(items: inout [UInt64], source: RandomSource) throws {
        let pItems = UnsafeMutablePointer<UInt64>.allocate(capacity: max(items.count, 1))
        pItems.initialize(from: items, count: items.count)
        defer { pItems.deallocate() }
        let failure = run(source: source) { next, context, detail in
            rm_sampling_shuffle_u64(pItems, items.count, next, context, detail)
        }
        items = Array(UnsafeBufferPointer(start: pItems, count: items.count))
        if let failure { throw failure }
    }

    /// Calls `rm_sampling_choose_sorted`.
    public static func chooseSorted(n: UInt64, out: inout [UInt64], source: RandomSource) throws {
        let pOut = UnsafeMutablePointer<UInt64>.allocate(capacity: max(out.count, 1))
        pOut.initialize(from: out, count: out.count)
        defer { pOut.deallocate() }
        let failure = run(source: source) { next, context, detail in
            rm_sampling_choose_sorted(n, pOut, out.count, next, context, detail)
        }
        out = Array(UnsafeBufferPointer(start: pOut, count: out.count))
        if let failure { throw failure }
    }

    /// Calls `rm_sampling_reservoir_offer`.
    public static func reservoirOffer(items: inout [UInt64], seen: inout UInt64, item: UInt64, source: RandomSource) throws {
        let pItems = UnsafeMutablePointer<UInt64>.allocate(capacity: max(items.count, 1))
        pItems.initialize(from: items, count: items.count)
        defer { pItems.deallocate() }
        let failure = run(source: source) { next, context, detail in
            rm_sampling_reservoir_offer(pItems, items.count, &seen, item, next, context, detail)
        }
        items = Array(UnsafeBufferPointer(start: pItems, count: items.count))
        if let failure { throw failure }
    }

    /// Calls `rm_sampling_weighted_reservoir_offer`.
    public static func weightedReservoirOffer(items: inout [UInt64], keys: inout [Double], len: inout Int, item: UInt64, weight: Double, source: RandomSource) throws {
        let pItems = UnsafeMutablePointer<UInt64>.allocate(capacity: max(items.count, 1))
        pItems.initialize(from: items, count: items.count)
        defer { pItems.deallocate() }
        let pKeys = UnsafeMutablePointer<Double>.allocate(capacity: max(keys.count, 1))
        pKeys.initialize(from: keys, count: keys.count)
        defer { pKeys.deallocate() }
        let failure = run(source: source) { next, context, detail in
            rm_sampling_weighted_reservoir_offer(pItems, items.count, pKeys, keys.count, &len, item, weight, next, context, detail)
        }
        items = Array(UnsafeBufferPointer(start: pItems, count: items.count))
        keys = Array(UnsafeBufferPointer(start: pKeys, count: keys.count))
        if let failure { throw failure }
    }

    /// Calls `rm_sampling_weighted_reservoir_offer_f32`.
    public static func weightedReservoirOffer(items: inout [UInt64], keys: inout [Float], len: inout Int, item: UInt64, weight: Float, source: RandomSource) throws {
        let pItems = UnsafeMutablePointer<UInt64>.allocate(capacity: max(items.count, 1))
        pItems.initialize(from: items, count: items.count)
        defer { pItems.deallocate() }
        let pKeys = UnsafeMutablePointer<Float>.allocate(capacity: max(keys.count, 1))
        pKeys.initialize(from: keys, count: keys.count)
        defer { pKeys.deallocate() }
        let failure = run(source: source) { next, context, detail in
            rm_sampling_weighted_reservoir_offer_f32(pItems, items.count, pKeys, keys.count, &len, item, weight, next, context, detail)
        }
        items = Array(UnsafeBufferPointer(start: pItems, count: items.count))
        keys = Array(UnsafeBufferPointer(start: pKeys, count: keys.count))
        if let failure { throw failure }
    }

    /// Calls `rm_sampling_alias_build`.
    public static func aliasBuild(weights: [UInt64], threshold: inout [UInt64], alias: inout [UInt32], work: inout [UInt32]) throws -> UInt64 {
        let pWeights = UnsafeMutablePointer<UInt64>.allocate(capacity: max(weights.count, 1))
        pWeights.initialize(from: weights, count: weights.count)
        defer { pWeights.deallocate() }
        let pThreshold = UnsafeMutablePointer<UInt64>.allocate(capacity: max(threshold.count, 1))
        pThreshold.initialize(from: threshold, count: threshold.count)
        defer { pThreshold.deallocate() }
        let pAlias = UnsafeMutablePointer<UInt32>.allocate(capacity: max(alias.count, 1))
        pAlias.initialize(from: alias, count: alias.count)
        defer { pAlias.deallocate() }
        let pWork = UnsafeMutablePointer<UInt32>.allocate(capacity: max(work.count, 1))
        pWork.initialize(from: work, count: work.count)
        defer { pWork.deallocate() }
        var out: UInt64 = 0
        let failure = run { detail in
            rm_sampling_alias_build(pWeights, weights.count, pThreshold, threshold.count, pAlias, alias.count, pWork, work.count, &out, detail)
        }
        threshold = Array(UnsafeBufferPointer(start: pThreshold, count: threshold.count))
        alias = Array(UnsafeBufferPointer(start: pAlias, count: alias.count))
        work = Array(UnsafeBufferPointer(start: pWork, count: work.count))
        if let failure { throw failure }
        return out
    }

    /// Calls `rm_sampling_alias_sample`.
    public static func aliasSample(threshold: [UInt64], alias: [UInt32], total: UInt64, source: RandomSource) throws -> Int {
        let pThreshold = UnsafeMutablePointer<UInt64>.allocate(capacity: max(threshold.count, 1))
        pThreshold.initialize(from: threshold, count: threshold.count)
        defer { pThreshold.deallocate() }
        let pAlias = UnsafeMutablePointer<UInt32>.allocate(capacity: max(alias.count, 1))
        pAlias.initialize(from: alias, count: alias.count)
        defer { pAlias.deallocate() }
        var out: Int = 0
        let failure = run(source: source) { next, context, detail in
            rm_sampling_alias_sample(pThreshold, threshold.count, pAlias, alias.count, total, next, context, &out, detail)
        }
        if let failure { throw failure }
        return out
    }

    /// Calls `rm_sampling_stratified`.
    public static func stratified(out: inout [Double], source: RandomSource) throws {
        let pOut = UnsafeMutablePointer<Double>.allocate(capacity: max(out.count, 1))
        pOut.initialize(from: out, count: out.count)
        defer { pOut.deallocate() }
        let failure = run(source: source) { next, context, detail in
            rm_sampling_stratified(pOut, out.count, next, context, detail)
        }
        out = Array(UnsafeBufferPointer(start: pOut, count: out.count))
        if let failure { throw failure }
    }

    /// Calls `rm_sampling_latin_hypercube`.
    public static func latinHypercube(n: Int, out: inout [Double], perm: inout [UInt32], source: RandomSource) throws {
        let pOut = UnsafeMutablePointer<Double>.allocate(capacity: max(out.count, 1))
        pOut.initialize(from: out, count: out.count)
        defer { pOut.deallocate() }
        let pPerm = UnsafeMutablePointer<UInt32>.allocate(capacity: max(perm.count, 1))
        pPerm.initialize(from: perm, count: perm.count)
        defer { pPerm.deallocate() }
        let failure = run(source: source) { next, context, detail in
            rm_sampling_latin_hypercube(n, pOut, out.count, pPerm, perm.count, next, context, detail)
        }
        out = Array(UnsafeBufferPointer(start: pOut, count: out.count))
        perm = Array(UnsafeBufferPointer(start: pPerm, count: perm.count))
        if let failure { throw failure }
    }

    /// Calls `rm_sampling_stratified_f32`.
    public static func stratified(out: inout [Float], source: RandomSource) throws {
        let pOut = UnsafeMutablePointer<Float>.allocate(capacity: max(out.count, 1))
        pOut.initialize(from: out, count: out.count)
        defer { pOut.deallocate() }
        let failure = run(source: source) { next, context, detail in
            rm_sampling_stratified_f32(pOut, out.count, next, context, detail)
        }
        out = Array(UnsafeBufferPointer(start: pOut, count: out.count))
        if let failure { throw failure }
    }

    /// Calls `rm_sampling_latin_hypercube_f32`.
    public static func latinHypercube(n: Int, out: inout [Float], perm: inout [UInt32], source: RandomSource) throws {
        let pOut = UnsafeMutablePointer<Float>.allocate(capacity: max(out.count, 1))
        pOut.initialize(from: out, count: out.count)
        defer { pOut.deallocate() }
        let pPerm = UnsafeMutablePointer<UInt32>.allocate(capacity: max(perm.count, 1))
        pPerm.initialize(from: perm, count: perm.count)
        defer { pPerm.deallocate() }
        let failure = run(source: source) { next, context, detail in
            rm_sampling_latin_hypercube_f32(n, pOut, out.count, pPerm, perm.count, next, context, detail)
        }
        out = Array(UnsafeBufferPointer(start: pOut, count: out.count))
        perm = Array(UnsafeBufferPointer(start: pPerm, count: perm.count))
        if let failure { throw failure }
    }

    /// Calls `rm_sampling_normal_truncated`.
    public static func normalTruncated(lower: Double, upper: Double, source: RandomSource) throws -> Double {
        var out: Double = 0
        let failure = run(source: source) { next, context, detail in
            rm_sampling_normal_truncated(lower, upper, next, context, &out, detail)
        }
        if let failure { throw failure }
        return out
    }

    /// Calls `rm_sampling_normal_truncated_f32`.
    public static func normalTruncated(lower: Float, upper: Float, source: RandomSource) throws -> Float {
        var out: Float = 0
        let failure = run(source: source) { next, context, detail in
            rm_sampling_normal_truncated_f32(lower, upper, next, context, &out, detail)
        }
        if let failure { throw failure }
        return out
    }

    /// Calls `rm_sampling_normal_between`.
    public static func normalBetween(mean: Double, stdDev: Double, lower: Double, upper: Double, source: RandomSource) throws -> Double {
        var out: Double = 0
        let failure = run(source: source) { next, context, detail in
            rm_sampling_normal_between(mean, stdDev, lower, upper, next, context, &out, detail)
        }
        if let failure { throw failure }
        return out
    }

    /// Calls `rm_sampling_normal_between_f32`.
    public static func normalBetween(mean: Float, stdDev: Float, lower: Float, upper: Float, source: RandomSource) throws -> Float {
        var out: Float = 0
        let failure = run(source: source) { next, context, detail in
            rm_sampling_normal_between_f32(mean, stdDev, lower, upper, next, context, &out, detail)
        }
        if let failure { throw failure }
        return out
    }

    /// Calls `rm_sampling_alias_weights_from_float`.
    public static func aliasWeightsFromFloat(weights: [Double], scaled: inout [UInt64]) throws -> UInt32 {
        let pWeights = UnsafeMutablePointer<Double>.allocate(capacity: max(weights.count, 1))
        pWeights.initialize(from: weights, count: weights.count)
        defer { pWeights.deallocate() }
        let pScaled = UnsafeMutablePointer<UInt64>.allocate(capacity: max(scaled.count, 1))
        pScaled.initialize(from: scaled, count: scaled.count)
        defer { pScaled.deallocate() }
        var out: UInt32 = 0
        let failure = run { detail in
            rm_sampling_alias_weights_from_float(pWeights, weights.count, pScaled, scaled.count, &out, detail)
        }
        scaled = Array(UnsafeBufferPointer(start: pScaled, count: scaled.count))
        if let failure { throw failure }
        return out
    }

    /// Calls `rm_sampling_alias_build_float`.
    public static func aliasBuildFloat(weights: [Double], scaled: inout [UInt64], threshold: inout [UInt64], alias: inout [UInt32], work: inout [UInt32]) throws -> UInt64 {
        let pWeights = UnsafeMutablePointer<Double>.allocate(capacity: max(weights.count, 1))
        pWeights.initialize(from: weights, count: weights.count)
        defer { pWeights.deallocate() }
        let pScaled = UnsafeMutablePointer<UInt64>.allocate(capacity: max(scaled.count, 1))
        pScaled.initialize(from: scaled, count: scaled.count)
        defer { pScaled.deallocate() }
        let pThreshold = UnsafeMutablePointer<UInt64>.allocate(capacity: max(threshold.count, 1))
        pThreshold.initialize(from: threshold, count: threshold.count)
        defer { pThreshold.deallocate() }
        let pAlias = UnsafeMutablePointer<UInt32>.allocate(capacity: max(alias.count, 1))
        pAlias.initialize(from: alias, count: alias.count)
        defer { pAlias.deallocate() }
        let pWork = UnsafeMutablePointer<UInt32>.allocate(capacity: max(work.count, 1))
        pWork.initialize(from: work, count: work.count)
        defer { pWork.deallocate() }
        var out: UInt64 = 0
        let failure = run { detail in
            rm_sampling_alias_build_float(pWeights, weights.count, pScaled, scaled.count, pThreshold, threshold.count, pAlias, alias.count, pWork, work.count, &out, detail)
        }
        scaled = Array(UnsafeBufferPointer(start: pScaled, count: scaled.count))
        threshold = Array(UnsafeBufferPointer(start: pThreshold, count: threshold.count))
        alias = Array(UnsafeBufferPointer(start: pAlias, count: alias.count))
        work = Array(UnsafeBufferPointer(start: pWork, count: work.count))
        if let failure { throw failure }
        return out
    }

    /// Calls `rm_sampling_cholesky_lower`.
    public static func choleskyLower(covariance: [Double], n: Int, lower: inout [Double]) throws {
        let pCovariance = UnsafeMutablePointer<Double>.allocate(capacity: max(covariance.count, 1))
        pCovariance.initialize(from: covariance, count: covariance.count)
        defer { pCovariance.deallocate() }
        let pLower = UnsafeMutablePointer<Double>.allocate(capacity: max(lower.count, 1))
        pLower.initialize(from: lower, count: lower.count)
        defer { pLower.deallocate() }
        let failure = run { detail in
            rm_sampling_cholesky_lower(pCovariance, covariance.count, n, pLower, lower.count, detail)
        }
        lower = Array(UnsafeBufferPointer(start: pLower, count: lower.count))
        if let failure { throw failure }
    }

    /// Calls `rm_sampling_multivariate_normal`.
    public static func multivariateNormal(mean: [Double], lower: [Double], out: inout [Double], source: RandomSource) throws {
        let pMean = UnsafeMutablePointer<Double>.allocate(capacity: max(mean.count, 1))
        pMean.initialize(from: mean, count: mean.count)
        defer { pMean.deallocate() }
        let pLower = UnsafeMutablePointer<Double>.allocate(capacity: max(lower.count, 1))
        pLower.initialize(from: lower, count: lower.count)
        defer { pLower.deallocate() }
        let pOut = UnsafeMutablePointer<Double>.allocate(capacity: max(out.count, 1))
        pOut.initialize(from: out, count: out.count)
        defer { pOut.deallocate() }
        let failure = run(source: source) { next, context, detail in
            rm_sampling_multivariate_normal(pMean, mean.count, pLower, lower.count, pOut, out.count, next, context, detail)
        }
        out = Array(UnsafeBufferPointer(start: pOut, count: out.count))
        if let failure { throw failure }
    }

    /// Calls `rm_sampling_unit_sphere`.
    public static func unitSphere(out: inout [Double], source: RandomSource) throws {
        let pOut = UnsafeMutablePointer<Double>.allocate(capacity: max(out.count, 1))
        pOut.initialize(from: out, count: out.count)
        defer { pOut.deallocate() }
        let failure = run(source: source) { next, context, detail in
            rm_sampling_unit_sphere(pOut, out.count, next, context, detail)
        }
        out = Array(UnsafeBufferPointer(start: pOut, count: out.count))
        if let failure { throw failure }
    }

    /// Calls `rm_sampling_unit_ball`.
    public static func unitBall(out: inout [Double], source: RandomSource) throws {
        let pOut = UnsafeMutablePointer<Double>.allocate(capacity: max(out.count, 1))
        pOut.initialize(from: out, count: out.count)
        defer { pOut.deallocate() }
        let failure = run(source: source) { next, context, detail in
            rm_sampling_unit_ball(pOut, out.count, next, context, detail)
        }
        out = Array(UnsafeBufferPointer(start: pOut, count: out.count))
        if let failure { throw failure }
    }

    /// Calls `rm_sampling_alias_weights_from_float_f32`.
    public static func aliasWeightsFromFloat(weights: [Float], scaled: inout [UInt64]) throws -> UInt32 {
        let pWeights = UnsafeMutablePointer<Float>.allocate(capacity: max(weights.count, 1))
        pWeights.initialize(from: weights, count: weights.count)
        defer { pWeights.deallocate() }
        let pScaled = UnsafeMutablePointer<UInt64>.allocate(capacity: max(scaled.count, 1))
        pScaled.initialize(from: scaled, count: scaled.count)
        defer { pScaled.deallocate() }
        var out: UInt32 = 0
        let failure = run { detail in
            rm_sampling_alias_weights_from_float_f32(pWeights, weights.count, pScaled, scaled.count, &out, detail)
        }
        scaled = Array(UnsafeBufferPointer(start: pScaled, count: scaled.count))
        if let failure { throw failure }
        return out
    }

    /// Calls `rm_sampling_alias_build_float_f32`.
    public static func aliasBuildFloat(weights: [Float], scaled: inout [UInt64], threshold: inout [UInt64], alias: inout [UInt32], work: inout [UInt32]) throws -> UInt64 {
        let pWeights = UnsafeMutablePointer<Float>.allocate(capacity: max(weights.count, 1))
        pWeights.initialize(from: weights, count: weights.count)
        defer { pWeights.deallocate() }
        let pScaled = UnsafeMutablePointer<UInt64>.allocate(capacity: max(scaled.count, 1))
        pScaled.initialize(from: scaled, count: scaled.count)
        defer { pScaled.deallocate() }
        let pThreshold = UnsafeMutablePointer<UInt64>.allocate(capacity: max(threshold.count, 1))
        pThreshold.initialize(from: threshold, count: threshold.count)
        defer { pThreshold.deallocate() }
        let pAlias = UnsafeMutablePointer<UInt32>.allocate(capacity: max(alias.count, 1))
        pAlias.initialize(from: alias, count: alias.count)
        defer { pAlias.deallocate() }
        let pWork = UnsafeMutablePointer<UInt32>.allocate(capacity: max(work.count, 1))
        pWork.initialize(from: work, count: work.count)
        defer { pWork.deallocate() }
        var out: UInt64 = 0
        let failure = run { detail in
            rm_sampling_alias_build_float_f32(pWeights, weights.count, pScaled, scaled.count, pThreshold, threshold.count, pAlias, alias.count, pWork, work.count, &out, detail)
        }
        scaled = Array(UnsafeBufferPointer(start: pScaled, count: scaled.count))
        threshold = Array(UnsafeBufferPointer(start: pThreshold, count: threshold.count))
        alias = Array(UnsafeBufferPointer(start: pAlias, count: alias.count))
        work = Array(UnsafeBufferPointer(start: pWork, count: work.count))
        if let failure { throw failure }
        return out
    }

    /// Calls `rm_sampling_cholesky_lower_f32`.
    public static func choleskyLower(covariance: [Float], n: Int, lower: inout [Float]) throws {
        let pCovariance = UnsafeMutablePointer<Float>.allocate(capacity: max(covariance.count, 1))
        pCovariance.initialize(from: covariance, count: covariance.count)
        defer { pCovariance.deallocate() }
        let pLower = UnsafeMutablePointer<Float>.allocate(capacity: max(lower.count, 1))
        pLower.initialize(from: lower, count: lower.count)
        defer { pLower.deallocate() }
        let failure = run { detail in
            rm_sampling_cholesky_lower_f32(pCovariance, covariance.count, n, pLower, lower.count, detail)
        }
        lower = Array(UnsafeBufferPointer(start: pLower, count: lower.count))
        if let failure { throw failure }
    }

    /// Calls `rm_sampling_multivariate_normal_f32`.
    public static func multivariateNormal(mean: [Float], lower: [Float], out: inout [Float], source: RandomSource) throws {
        let pMean = UnsafeMutablePointer<Float>.allocate(capacity: max(mean.count, 1))
        pMean.initialize(from: mean, count: mean.count)
        defer { pMean.deallocate() }
        let pLower = UnsafeMutablePointer<Float>.allocate(capacity: max(lower.count, 1))
        pLower.initialize(from: lower, count: lower.count)
        defer { pLower.deallocate() }
        let pOut = UnsafeMutablePointer<Float>.allocate(capacity: max(out.count, 1))
        pOut.initialize(from: out, count: out.count)
        defer { pOut.deallocate() }
        let failure = run(source: source) { next, context, detail in
            rm_sampling_multivariate_normal_f32(pMean, mean.count, pLower, lower.count, pOut, out.count, next, context, detail)
        }
        out = Array(UnsafeBufferPointer(start: pOut, count: out.count))
        if let failure { throw failure }
    }

    /// Calls `rm_sampling_unit_sphere_f32`.
    public static func unitSphere(out: inout [Float], source: RandomSource) throws {
        let pOut = UnsafeMutablePointer<Float>.allocate(capacity: max(out.count, 1))
        pOut.initialize(from: out, count: out.count)
        defer { pOut.deallocate() }
        let failure = run(source: source) { next, context, detail in
            rm_sampling_unit_sphere_f32(pOut, out.count, next, context, detail)
        }
        out = Array(UnsafeBufferPointer(start: pOut, count: out.count))
        if let failure { throw failure }
    }

    /// Calls `rm_sampling_unit_ball_f32`.
    public static func unitBall(out: inout [Float], source: RandomSource) throws {
        let pOut = UnsafeMutablePointer<Float>.allocate(capacity: max(out.count, 1))
        pOut.initialize(from: out, count: out.count)
        defer { pOut.deallocate() }
        let failure = run(source: source) { next, context, detail in
            rm_sampling_unit_ball_f32(pOut, out.count, next, context, detail)
        }
        out = Array(UnsafeBufferPointer(start: pOut, count: out.count))
        if let failure { throw failure }
    }

    /// Calls `rm_sampling_fisher_f`.
    public static func fisherF(d1: Double, d2: Double, source: RandomSource) throws -> Double {
        var out: Double = 0
        let failure = run(source: source) { next, context, detail in
            rm_sampling_fisher_f(d1, d2, &out, next, context, detail)
        }
        if let failure { throw failure }
        return out
    }

    /// Calls `rm_sampling_dirichlet`.
    public static func dirichlet(alpha: [Double], out: inout [Double], source: RandomSource) throws {
        let pAlpha = UnsafeMutablePointer<Double>.allocate(capacity: max(alpha.count, 1))
        pAlpha.initialize(from: alpha, count: alpha.count)
        defer { pAlpha.deallocate() }
        let pOut = UnsafeMutablePointer<Double>.allocate(capacity: max(out.count, 1))
        pOut.initialize(from: out, count: out.count)
        defer { pOut.deallocate() }
        let failure = run(source: source) { next, context, detail in
            rm_sampling_dirichlet(pAlpha, alpha.count, pOut, out.count, next, context, detail)
        }
        out = Array(UnsafeBufferPointer(start: pOut, count: out.count))
        if let failure { throw failure }
    }

    /// Calls `rm_sampling_poisson`.
    public static func poisson(mean: Double, source: RandomSource) throws -> UInt64 {
        var out: UInt64 = 0
        let failure = run(source: source) { next, context, detail in
            rm_sampling_poisson(mean, &out, next, context, detail)
        }
        if let failure { throw failure }
        return out
    }

    /// Calls `rm_sampling_binomial`.
    public static func binomial(n: UInt64, p: Double, source: RandomSource) throws -> UInt64 {
        var out: UInt64 = 0
        let failure = run(source: source) { next, context, detail in
            rm_sampling_binomial(n, p, &out, next, context, detail)
        }
        if let failure { throw failure }
        return out
    }

    /// Calls `rm_sampling_multinomial`.
    public static func multinomial(n: UInt64, weights: [Double], out: inout [UInt64], source: RandomSource) throws {
        let pWeights = UnsafeMutablePointer<Double>.allocate(capacity: max(weights.count, 1))
        pWeights.initialize(from: weights, count: weights.count)
        defer { pWeights.deallocate() }
        let pOut = UnsafeMutablePointer<UInt64>.allocate(capacity: max(out.count, 1))
        pOut.initialize(from: out, count: out.count)
        defer { pOut.deallocate() }
        let failure = run(source: source) { next, context, detail in
            rm_sampling_multinomial(n, pWeights, weights.count, pOut, out.count, next, context, detail)
        }
        out = Array(UnsafeBufferPointer(start: pOut, count: out.count))
        if let failure { throw failure }
    }

    /// Calls `rm_sampling_latin_hypercube_centered`.
    public static func latinHypercubeCentered(n: Int, out: inout [Double], perm: inout [UInt32], source: RandomSource) throws {
        let pOut = UnsafeMutablePointer<Double>.allocate(capacity: max(out.count, 1))
        pOut.initialize(from: out, count: out.count)
        defer { pOut.deallocate() }
        let pPerm = UnsafeMutablePointer<UInt32>.allocate(capacity: max(perm.count, 1))
        pPerm.initialize(from: perm, count: perm.count)
        defer { pPerm.deallocate() }
        let failure = run(source: source) { next, context, detail in
            rm_sampling_latin_hypercube_centered(n, pOut, out.count, pPerm, perm.count, next, context, detail)
        }
        out = Array(UnsafeBufferPointer(start: pOut, count: out.count))
        perm = Array(UnsafeBufferPointer(start: pPerm, count: perm.count))
        if let failure { throw failure }
    }

    /// Calls `rm_sampling_jittered_grid`.
    public static func jitteredGrid(k: UInt32, d: Int, out: inout [Double], source: RandomSource) throws {
        let pOut = UnsafeMutablePointer<Double>.allocate(capacity: max(out.count, 1))
        pOut.initialize(from: out, count: out.count)
        defer { pOut.deallocate() }
        let failure = run(source: source) { next, context, detail in
            rm_sampling_jittered_grid(k, d, pOut, out.count, next, context, detail)
        }
        out = Array(UnsafeBufferPointer(start: pOut, count: out.count))
        if let failure { throw failure }
    }

    /// Calls `rm_sampling_reservoir_skip_start`.
    public static func reservoirSkipStart(k: UInt64, source: RandomSource) throws -> Double {
        var out: Double = 0
        let failure = run(source: source) { next, context, detail in
            rm_sampling_reservoir_skip_start(k, &out, next, context, detail)
        }
        if let failure { throw failure }
        return out
    }

    /// Calls `rm_sampling_reservoir_skip_next`.
    public static func reservoirSkipNext(k: UInt64, w: inout Double, slot: inout UInt64, source: RandomSource) throws -> UInt64 {
        var out: UInt64 = 0
        let failure = run(source: source) { next, context, detail in
            rm_sampling_reservoir_skip_next(k, &w, &out, &slot, next, context, detail)
        }
        if let failure { throw failure }
        return out
    }

    /// Calls `rm_sampling_fisher_f_f32`.
    public static func fisherF(d1: Float, d2: Float, source: RandomSource) throws -> Float {
        var out: Float = 0
        let failure = run(source: source) { next, context, detail in
            rm_sampling_fisher_f_f32(d1, d2, &out, next, context, detail)
        }
        if let failure { throw failure }
        return out
    }

    /// Calls `rm_sampling_dirichlet_f32`.
    public static func dirichlet(alpha: [Float], out: inout [Float], source: RandomSource) throws {
        let pAlpha = UnsafeMutablePointer<Float>.allocate(capacity: max(alpha.count, 1))
        pAlpha.initialize(from: alpha, count: alpha.count)
        defer { pAlpha.deallocate() }
        let pOut = UnsafeMutablePointer<Float>.allocate(capacity: max(out.count, 1))
        pOut.initialize(from: out, count: out.count)
        defer { pOut.deallocate() }
        let failure = run(source: source) { next, context, detail in
            rm_sampling_dirichlet_f32(pAlpha, alpha.count, pOut, out.count, next, context, detail)
        }
        out = Array(UnsafeBufferPointer(start: pOut, count: out.count))
        if let failure { throw failure }
    }

    /// Calls `rm_sampling_poisson_f32`.
    public static func poisson(mean: Float, source: RandomSource) throws -> UInt64 {
        var out: UInt64 = 0
        let failure = run(source: source) { next, context, detail in
            rm_sampling_poisson_f32(mean, &out, next, context, detail)
        }
        if let failure { throw failure }
        return out
    }

    /// Calls `rm_sampling_binomial_f32`.
    public static func binomial(n: UInt64, p: Float, source: RandomSource) throws -> UInt64 {
        var out: UInt64 = 0
        let failure = run(source: source) { next, context, detail in
            rm_sampling_binomial_f32(n, p, &out, next, context, detail)
        }
        if let failure { throw failure }
        return out
    }

    /// Calls `rm_sampling_multinomial_f32`.
    public static func multinomial(n: UInt64, weights: [Float], out: inout [UInt64], source: RandomSource) throws {
        let pWeights = UnsafeMutablePointer<Float>.allocate(capacity: max(weights.count, 1))
        pWeights.initialize(from: weights, count: weights.count)
        defer { pWeights.deallocate() }
        let pOut = UnsafeMutablePointer<UInt64>.allocate(capacity: max(out.count, 1))
        pOut.initialize(from: out, count: out.count)
        defer { pOut.deallocate() }
        let failure = run(source: source) { next, context, detail in
            rm_sampling_multinomial_f32(n, pWeights, weights.count, pOut, out.count, next, context, detail)
        }
        out = Array(UnsafeBufferPointer(start: pOut, count: out.count))
        if let failure { throw failure }
    }

    /// Calls `rm_sampling_latin_hypercube_centered_f32`.
    public static func latinHypercubeCentered(n: Int, out: inout [Float], perm: inout [UInt32], source: RandomSource) throws {
        let pOut = UnsafeMutablePointer<Float>.allocate(capacity: max(out.count, 1))
        pOut.initialize(from: out, count: out.count)
        defer { pOut.deallocate() }
        let pPerm = UnsafeMutablePointer<UInt32>.allocate(capacity: max(perm.count, 1))
        pPerm.initialize(from: perm, count: perm.count)
        defer { pPerm.deallocate() }
        let failure = run(source: source) { next, context, detail in
            rm_sampling_latin_hypercube_centered_f32(n, pOut, out.count, pPerm, perm.count, next, context, detail)
        }
        out = Array(UnsafeBufferPointer(start: pOut, count: out.count))
        perm = Array(UnsafeBufferPointer(start: pPerm, count: perm.count))
        if let failure { throw failure }
    }

    /// Calls `rm_sampling_jittered_grid_f32`.
    public static func jitteredGrid(k: UInt32, d: Int, out: inout [Float], source: RandomSource) throws {
        let pOut = UnsafeMutablePointer<Float>.allocate(capacity: max(out.count, 1))
        pOut.initialize(from: out, count: out.count)
        defer { pOut.deallocate() }
        let failure = run(source: source) { next, context, detail in
            rm_sampling_jittered_grid_f32(k, d, pOut, out.count, next, context, detail)
        }
        out = Array(UnsafeBufferPointer(start: pOut, count: out.count))
        if let failure { throw failure }
    }

    /// Calls `rm_sampling_reservoir_skip_start_f32`.
    public static func reservoirSkipStartF32(k: UInt64, source: RandomSource) throws -> Float {
        var out: Float = 0
        let failure = run(source: source) { next, context, detail in
            rm_sampling_reservoir_skip_start_f32(k, &out, next, context, detail)
        }
        if let failure { throw failure }
        return out
    }

    /// Calls `rm_sampling_reservoir_skip_next_f32`.
    public static func reservoirSkipNext(k: UInt64, w: inout Float, slot: inout UInt64, source: RandomSource) throws -> UInt64 {
        var out: UInt64 = 0
        let failure = run(source: source) { next, context, detail in
            rm_sampling_reservoir_skip_next_f32(k, &w, &out, &slot, next, context, detail)
        }
        if let failure { throw failure }
        return out
    }

    /// Calls `rm_sampling_hypergeometric`.
    public static func hypergeometric(population: UInt64, successes: UInt64, draws: UInt64, source: RandomSource) throws -> UInt64 {
        var out: UInt64 = 0
        let failure = run(source: source) { next, context, detail in
            rm_sampling_hypergeometric(population, successes, draws, &out, next, context, detail)
        }
        if let failure { throw failure }
        return out
    }
}
