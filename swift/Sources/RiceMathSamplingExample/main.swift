import RiceMathSampling

// A small random source (SplitMix64). In real work, use a generator of good quality.
var state: UInt64 = 42
let source: RandomSource = {
    state &+= 0x9e37_79b9_7f4a_7c15
    var z = state
    z = (z ^ (z >> 30)) &* 0xbf58_476d_1ce4_e5b9
    z = (z ^ (z >> 27)) &* 0x94d0_49bb_1331_11eb
    return z ^ (z >> 31)
}

do {
    print("normal: \(try Sampling.normal(mean: 10.0, standardDeviation: 2.0, source: source))")
    print("exponential: \(try Sampling.exponential(rate: 0.5, source: source))")
    var items: [UInt64] = [0, 1, 2, 3, 4, 5]
    try Sampling.shuffleU64(items: &items, source: source)
    print("shuffled: \(items)")
    _ = try Sampling.exponential(rate: -1.0, source: source)
} catch let error as SamplingError {
    print("error: \(error.kind.name) in \(error.field): \(error.reason)")
}
