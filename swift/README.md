# ricemath-sampling for Swift

**Languages:** [Rust](https://github.com/ricemath/ricemath-sampling/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-sampling/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-sampling/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-sampling/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-sampling/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-sampling/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-sampling/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-sampling/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-sampling/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-sampling/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-sampling/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-sampling/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-sampling/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-sampling/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-sampling/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-sampling/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-sampling/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-sampling/blob/main/cobol/README.md)

This library makes random numbers for you. A computer cannot roll a die, so it needs a method to make numbers that look random. Many jobs need random numbers in a special pattern, for example the waiting time for a bus or the height of a random person. This library gives you each of those patterns.

This page is for people who write Swift. You need no knowledge of Rust or C. The package is `RiceMathSampling`. It is for Swift 6 on Linux and it has no other dependency. The parts for iPhone and Mac are not in this release.

## Install

The package is not on a package index. Use it from a copy of this repository:

1. Build the C library: `cargo build --release -p ricemath-sampling-capi`. This makes `target/release/libricemath_sampling_capi.so`.
2. Add a path dependency on the `swift/` folder in your `Package.swift`:

```swift
// swift-tools-version: 6.0
import PackageDescription

let package = Package(
    name: "MyProgram",
    dependencies: [
        .package(path: "<path of the copy>/swift"),
    ],
    targets: [
        .executableTarget(
            name: "MyProgram",
            dependencies: [.product(name: "RiceMathSampling", package: "swift")]
        ),
    ]
)
```

3. Build and run with the folder of the C library on the command line:

```sh
swift build -Xlinker -L -Xlinker <path of the copy>/target/release -Xlinker -rpath -Xlinker <path of the copy>/target/release
```

The package has the library `RiceMathSampling`, the program `RiceMathSamplingExample` and the tests `RiceMathSamplingTests`. To run the tests, use `bash swift/gate.sh` in the copy.

## Quick start

The library has no random generator of its own. You give it a random source: a function that returns 64 random bits. In Swift it is a `RandomSource`, that is a closure `() throws -> UInt64`. The example below uses a small generator. A function of the library can call your source many times. When your source throws an error, the function stops and throws the same error.

This program gets three results and one error:

```swift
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
```

It prints:

```text
normal: 12.068091189062454
exponential: 0.3679029837906132
shuffled: [1, 3, 2, 5, 4, 0]
error: invalid_input in rate: must be finite and positive
```

## Errors

A function that gets input that it cannot use throws a `SamplingError`. The program does not stop: you can catch the error and go on. Read it with these properties:

- `kind` gives the error kind, an `ErrorKind`: `invalidInput`, `noValue`, `noConvergence`, `nullPointer`, `panic` or `unknownError`. `kind.name` gives its name, for example `invalid_input`.
- `field` gives the name of the argument at fault, for example `rate`. `argumentIndex` gives its place (from 0), or `nil`.
- `reason` gives the reason in plain words.
- `expected`, `found`, `index`, `expectedValue` and `foundValue` give the numbers of the detail, or `nil` when the library gives none. For example, they give the length that was expected and the length that was found.
- `code` gives the status code of the C library.

`SamplingError` and `ErrorKind` are `Sendable`. The error example is the last part of the program above: `Sampling.exponential(rate: -1.0, source: source)` throws an error of kind `invalidInput` with the field `rate`. The library has no call that gives a result with a standard deviation and a note, so this page has no such result to read.

## Number types

A function with `Double` arguments gives a `Double`. The function with `Float` arguments has the same name and gives a `Float`. A whole-number literal such as `1` has the type `Double` when both forms exist: write `Float(1)` when you want the `Float` form. A function with no `Float` argument has an `F32` name for the `Float` form, for example `standardNormalF32`. A list is an `[Double]`, an `[Float]`, an `[UInt64]` or an `[UInt32]`. A list that the function fills is an `inout` argument: write `&list`. A function that answers yes or no gives a `Bool`.

Each call uses its own memory and frees it before it returns. Functions are safe to call from many threads when each thread uses its own random source.

## Functions

Every function is a static function of `Sampling`. Each one throws a `SamplingError`: write `try`. The table has one line for each function. The `Float` form shares the line of its `Double` form.

<!-- swift-functions:begin -->

| Swift function (the `Float` form shares the line) | Inputs, with units | Result |
| --- | --- | --- |
| `Sampling.standardNormal`, `Sampling.standardNormalF32` | `out` (no unit) | A finite number. Most results are between -3 and 3. |
| `Sampling.normal` | `mean` (any unit), `standardDeviation` (same unit) | A finite number. |
| `Sampling.normalTail` | `a` (same unit as the result, in standard deviations) | A number at or above `a`. |
| `Sampling.vonMises` | `location` (no unit), `concentration` (no unit), `out` (no unit) | An angle in radians, in `(-pi, pi]`. For a large concentration `k` the variance of the angle is about `1/k`. |
| `Sampling.exponential` | `rate` (events per unit of time) | A time above 0. Its average is 1 divided by the rate. |
| `Sampling.weibull` | `shape` (no unit), `scale` (same unit as the result) | A lifetime above 0. |
| `Sampling.gumbel` | `location` (any unit), `scale` (same unit) | Any finite number. |
| `Sampling.logistic` | `location` (any unit), `scale` (same unit) | Any finite number. |
| `Sampling.cauchy` | `location` (any unit), `scale` (same unit) | Any finite number. The average of many results does not settle. |
| `Sampling.pareto` | `shape` (no unit), `scale` (same unit as the result) | A number at or above the scale. |
| `Sampling.gamma` | `shape` (no unit), `scale` (unit of the result) | A number above 0. |
| `Sampling.beta` | `a` (no unit), `b` (no unit) | A number from 0 to 1. |
| `Sampling.chiSquared` | `degreesOfFreedom` (a count, may be a fraction) | A number above 0. |
| `Sampling.studentT` | `degreesOfFreedom` (a count, may be a fraction) | A finite number. |
| `Sampling.uniformFine`, `Sampling.uniformFineF32` | `out` (no unit) | A number above 0 and below 1. Very small values occur with the right chance. |
| `Sampling.uniformOpen`, `Sampling.uniformOpenF32` | `bits` (64 random bits, any value) | A number strictly between 0 and 1. |
| `Sampling.bernoulli` | `p` (chance, no unit) | true or false. |
| `Sampling.geometric` | `p` (chance, no unit) | A whole number, 0 or more. |
| `Sampling.bernoulliRatio` | `numerator` (whole number), `denominator` (whole number) | true or false. The chance of true is exactly numerator divided by denominator. |
| `Sampling.uniformBelow` | `n` (a count, whole number) | A whole number from 0 to n minus 1. Each value has the same chance. |
| `Sampling.shuffleU64` | `items` (a list that you own) | Nothing. The list is changed in place. Each order has the same chance. |
| `Sampling.chooseSorted` | `n` (a count), `out` (a list that you own) | The list `out` holds k different numbers in increasing order. |
| `Sampling.reservoirOffer` | `items` (a list that you own), `seen` (a count), `item` (a whole number) | Nothing. `items` and `seen` change in place. |
| `Sampling.weightedReservoirOffer` | `items` (a list that you own), `keys` (a list that you own), `len` (a count), `item` (a whole number), `weight` (no unit) | Nothing. The lists and `len` change in place. |
| `Sampling.aliasBuild` | `weights` (whole numbers, no unit) | The sum of the weights. The table is in `threshold` and `alias`. |
| `Sampling.aliasSample` | `total` (whole number) | The number of the chosen item, from 0. |
| `Sampling.stratified` | `out` (a list that you own) | The list `out` holds one point in each part, in order: part 0 first. |
| `Sampling.latinHypercube` | `n` (a count), `out` (a list that you own), `perm` (a list that you own) | The list `out` holds the points. Each dimension has one point in each of `n` equal parts. |
| `Sampling.normalTruncated` | `lower` (no unit), `upper` (no unit), `out` (no unit) | a number, or a list that you give and the call fills (no unit) |
| `Sampling.normalBetween` | `mean` (no unit), `stdDev` (no unit), `lower` (no unit), `upper` (no unit), `out` (no unit) | a number, or a list that you give and the call fills (no unit) |
| `Sampling.aliasWeightsFromFloat` | `weights` (no unit), `scaled` (no unit), `out` (no unit) | a number, or a list that you give and the call fills (no unit) |
| `Sampling.aliasBuildFloat` | `weights` (no unit), `scaled` (no unit), `threshold` (no unit), `alias` (no unit), `work` (no unit), `out` (no unit) | a number, or a list that you give and the call fills (no unit) |
| `Sampling.choleskyLower` | `covariance` (unit squared), `n` (no unit) | The factor `L` with `L L^T = covariance`, in the unit of the deviation. The part above the diagonal is 0. |
| `Sampling.multivariateNormal` | `mean` (any unit), `lower` (unit of the deviation) | `mean + L z`, in the unit of `mean`. |
| `Sampling.unitSphere` | `out` (no unit) | Numbers without a unit; their squares add up to 1. |
| `Sampling.unitBall` | `out` (no unit) | Numbers without a unit; their squares add up to 1 or less. |
| `Sampling.fisherF` | `d1` (no unit), `d2` (no unit), `out` (no unit) | a number, or a list that you give and the call fills (no unit) |
| `Sampling.dirichlet` | `alpha` (no unit), `out` (no unit) | a number, or a list that you give and the call fills (no unit) |
| `Sampling.poisson` | `mean` (no unit), `out` (no unit) | a number, or a list that you give and the call fills (no unit) |
| `Sampling.binomial` | `n` (no unit), `p` (no unit), `out` (no unit) | a number, or a list that you give and the call fills (no unit) |
| `Sampling.multinomial` | `n` (no unit), `weights` (no unit), `out` (no unit) | a number, or a list that you give and the call fills (no unit) |
| `Sampling.latinHypercubeCentered` | `n` (no unit), `out` (no unit), `perm` (no unit) | a number, or a list that you give and the call fills (no unit) |
| `Sampling.jitteredGrid` | `k` (no unit), `d` (no unit), `out` (no unit) | a number, or a list that you give and the call fills (no unit) |
| `Sampling.reservoirSkipStart`, `Sampling.reservoirSkipStartF32` | `k` (no unit), `out` (no unit) | a number, or a list that you give and the call fills (no unit) |
| `Sampling.reservoirSkipNext` | `k` (no unit), `w` (no unit), `out` (no unit), `slot` (no unit) | a number, or a list that you give and the call fills (no unit) |
| `Sampling.hypergeometric` | `population` (no unit), `successes` (no unit), `draws` (no unit), `out` (no unit) | a number, or a list that you give and the call fills (no unit) |

### standardNormal

**In plain words:** Gives you a random number from the bell curve with centre 0 and spread 1. Use it as noise or as a building block.

**Inputs:**

- `rng` (random source): gives 64 random bits each time you ask. You choose it. The library does not check its quality.

### normal

**In plain words:** Gives you a random number from a bell curve with the centre and spread that you choose. Use it for heights, measurement errors or noise.

**Inputs:**

- `mean` (any unit): the centre. Allowed: any finite number.
- `standard_deviation` (same unit): the spread. Allowed: finite and 0 or more.
- `rng` (random source): gives 64 random bits each time you ask. You choose it. The library does not check its quality.

### normalTail

**In plain words:** Gives you a random number from the bell curve that is known to be above a limit. Use it to study rare, large values.

**Inputs:**

- `a` (same unit as the result, in standard deviations): the limit. Allowed: finite, from 0 to 2^32.

### vonMises

**In plain words:** Gives you a random direction on a circle, as an angle in radians. Most directions fall near a location you choose; a concentration sets how close.

**Inputs:**

- `location`: the most likely angle, in radians. Allowed: any finite number (the result is brought back into `(-pi, pi]`).
- `concentration`: how strongly the directions cluster around the location. Allowed: from 0 to `1e15`. 0 gives a direction with no preferred side.
- `rng` (random source): gives 64 random bits each time you ask. You choose it. The library does not check its quality.

### exponential

**In plain words:** Gives you a random waiting time between events that arrive at a steady average rate. Use it for the time until the next phone call or the next failure.

**Inputs:**

- `rate` (events per unit of time): how often events come. Allowed: finite and above 0.
- `rng` (random source): gives 64 random bits each time you ask. You choose it. The library does not check its quality.

### weibull

**In plain words:** Gives you a random lifetime of a part that wears out or fails early. Use it to model how long a machine part lasts.

**Inputs:**

- `shape` (no unit): below 1 means early failures, above 1 means wear out. Allowed: finite and above 0.
- `scale` (same unit as the result): a typical lifetime. Allowed: finite and above 0.
- `rng` (random source): gives 64 random bits each time you ask. You choose it. The library does not check its quality.

### gumbel

**In plain words:** Gives you a random value for the largest of many things, such as the highest flood in a year. Use it to model extremes.

**Inputs:**

- `location` (any unit): the most likely value. Allowed: any finite number.
- `scale` (same unit): the spread. Allowed: finite and above 0.
- `rng` (random source): gives 64 random bits each time you ask. You choose it. The library does not check its quality.

### logistic

**In plain words:** Gives you a random value with a bell shape that has longer tails than the normal bell. Use it for noise with some far values.

**Inputs:**

- `location` (any unit): the centre. Allowed: any finite number.
- `scale` (same unit): the spread. Allowed: finite and above 0.
- `rng` (random source): gives 64 random bits each time you ask. You choose it. The library does not check its quality.

### cauchy

**In plain words:** Gives you random values that are often near the centre but sometimes very far from it. Use it to test code against wild outliers.

**Inputs:**

- `location` (any unit): the centre. Allowed: any finite number.
- `scale` (same unit): the spread. Allowed: finite and above 0.
- `rng` (random source): gives 64 random bits each time you ask. You choose it. The library does not check its quality.

### pareto

**In plain words:** Gives you a random size where small sizes are common and huge sizes are rare. Use it for income, city size or file size.

**Inputs:**

- `shape` (no unit): a higher value makes huge sizes rarer. Allowed: finite and above 0.
- `scale` (same unit as the result): the smallest possible size. Allowed: finite and above 0.
- `rng` (random source): gives 64 random bits each time you ask. You choose it. The library does not check its quality.

### gamma

**In plain words:** Gives you a random waiting time until several events have happened. Use it for the total time of a few steps.

**Inputs:**

- `shape` (no unit): how many events, can be a fraction. Allowed: finite and above 0.
- `scale` (unit of the result): the time for one event. Allowed: finite and above 0.
- `rng` (random source): gives 64 random bits each time you ask. You choose it. The library does not check its quality.

### beta

**In plain words:** Gives you a random fraction between 0 and 1. Use it to model a unknown rate, such as a click rate, with a prior belief.

**Inputs:**

- `a` (no unit): the first shape. Allowed: finite and above 0.
- `b` (no unit): the second shape. Allowed: finite and above 0.
- `rng` (random source): gives 64 random bits each time you ask. You choose it. The library does not check its quality.

### chiSquared

**In plain words:** Gives you a random number that behaves like a sum of squared bell-curve numbers. Use it to test how large a spread is.

**Inputs:**

- `degrees_of_freedom` (a count, may be a fraction): how many squares. Allowed: finite and above 0.
- `rng` (random source): gives 64 random bits each time you ask. You choose it. The library does not check its quality.

### studentT

**In plain words:** Gives you a random number from the t shape, a bell curve with heavy tails. Use it for small samples or for noise with outliers.

**Inputs:**

- `degrees_of_freedom` (a count, may be a fraction): a low value gives heavier tails. Allowed: finite and above 0.
- `rng` (random source): gives 64 random bits each time you ask. You choose it. The library does not check its quality.

### uniformFine

**In plain words:** Gives you one random number between 0 and 1, with fine detail near 0. Use it when very small values must also occur.

**Inputs:**

- `rng` (random source): gives 64 random bits each time you ask. You choose it. The library does not check its quality.

### uniformOpen

**In plain words:** Gives you one random number between 0 and 1, never 0 and never 1. Use it when you need a plain random fraction.

**Inputs:**

- `bits` (64 random bits, any value): the random bits to turn into a number.

### bernoulli

**In plain words:** Gives you true or false, where true has the chance that you set. Use it for a coin flip or for a yes or no event.

**Inputs:**

- `p` (chance, no unit): the chance of true. Allowed: finite, from 0 to 1.
- `rng` (random source): gives 64 random bits each time you ask. You choose it. The library does not check its quality.

### geometric

**In plain words:** Gives you the number of failures before the first success. Use it to count how many tries you need.

**Inputs:**

- `p` (chance, no unit): the chance of success in one try. Allowed: finite, above 0, up to 1.
- `rng` (random source): gives 64 random bits each time you ask. You choose it. The library does not check its quality.

### bernoulliRatio

**In plain words:** Gives you true or false, where the chance is a fraction of two whole numbers. Use it when the chance is exact, such as 3 in 7.

**Inputs:**

- `numerator` (whole number): the top of the fraction. Allowed: 0 up to the denominator.
- `denominator` (whole number): the bottom. Allowed: 1 or more.
- `rng` (random source): gives 64 random bits each time you ask. You choose it. The library does not check its quality.

### uniformBelow

**In plain words:** Gives you a random whole number from 0 up to, but not including, n. Use it to roll a die or to pick a random position in a list.

**Inputs:**

- `n` (a count, whole number): how many values to pick from. Allowed: 1 or more.
- `rng` (random source): gives 64 random bits each time you ask. You choose it. The library does not check its quality.

### shuffle

**In plain words:** Puts the items of a list in a random order. Use it to deal cards or to mix test data.

**Inputs:**

- `items` (a list that you own): the list to mix. Any length that fits in a 64-bit count.
- `rng` (random source): gives 64 random bits each time you ask. You choose it. The library does not check its quality.

### chooseSorted

**In plain words:** Picks k different numbers from 0 up to n minus 1, in increasing order. Use it to choose a random sample without repeats.

**Inputs:**

- `n` (a count): the size of the population. Allowed: at least the length of `out`.
- `out` (a list that you own): its length is k, the count to pick.
- `rng` (random source): gives 64 random bits each time you ask. You choose it. The library does not check its quality.

### reservoirOffer

**In plain words:** Keeps a fair random sample of a stream when you do not know how long the stream is. Call it once for each item.

**Inputs:**

- `items` (a list that you own): the sample. Allowed: not empty.
- `seen` (a count): how many items you offered before. Start at 0. Allowed: below the largest 64-bit number.
- `item` (a whole number): the new item.
- `rng` (random source): gives 64 random bits each time you ask. You choose it. The library does not check its quality.

### weightedReservoirOffer

**In plain words:** Keeps a random sample of a stream where some items count more than others. Call it once for each item with its weight.

**Inputs:**

- `items` (a list that you own): the sample. Allowed: not empty.
- `keys` (a list that you own): same length as `items`.
- `len` (a count): how many places are in use. Start at 0. Allowed: not above the length of `items`.
- `item` (a whole number): the new item.
- `weight` (no unit): how much the item counts. Allowed: finite and 0 or more.
- `rng` (random source): gives 64 random bits each time you ask. You choose it. The library does not check its quality.

### aliasBuild

**In plain words:** Prepares a table so that you can pick items with unequal chances very fast. Use it once, then pick many times.

**Inputs:**

- `weights` (whole numbers, no unit): the weight of each item. Allowed: not empty, fewer than 2^32 items, sum from 1 to below 2^64.
- `threshold`, `alias`, `work` (lists that you own): space for the table. Each must have one place for each weight.

### aliasSample

**In plain words:** Picks one item from a prepared table. An item with a higher weight comes more often. Use it for a loaded die or a lottery.

**Inputs:**

- `threshold` and `alias` (the table from `alias_build`): not empty, same length.
- `total` (whole number): the sum from `alias_build`. Allowed: 1 or more.
- `rng` (random source): gives 64 random bits each time you ask. You choose it. The library does not check its quality.

### stratified

**In plain words:** Splits the range 0 to 1 into equal parts and puts one random point in each part. Use it to cover a range evenly.

**Inputs:**

- `out` (a list that you own): its length is the number of parts. Allowed: from 1 to below 2^32.
- `rng` (random source): gives 64 random bits each time you ask. You choose it. The library does not check its quality.

### latinHypercube

**In plain words:** Makes random points in several dimensions so that each dimension is covered evenly. Use it to plan computer experiments.

**Inputs:**

- `n` (a count): the number of points. Allowed: from 1 to below 2^32.
- `out` (a list that you own): the points. Its length is a multiple of `n`, at least `n`.
- `perm` (a list that you own): work space with `n` places.
- `rng` (random source): gives 64 random bits each time you ask. You choose it. The library does not check its quality.

### choleskyLower

**In plain words:** Takes a covariance matrix (how several numbers vary and move together) and gives you its lower-triangle factor. You pass the factor to [multivariate_normal](#multivariate_normal). It draws no random number.

**Inputs:**

- `covariance` (unit squared): an `n` by `n` matrix, row by row. Allowed: finite, exactly symmetric, positive definite.
- `n` (no unit): the number of rows. Allowed: 1 or more.
- `lower`: your space for the result, with `n * n` entries.

### multivariateNormal

**In plain words:** Gives you one random point of several numbers that vary together, with the means and the spread that you choose. Use it for linked measurements.

**Inputs:**

- `mean` (any unit): the centres. Allowed: not empty, finite.
- `lower` (unit of the deviation): the factor from [cholesky_lower](#cholesky_lower). Allowed: `n * n` finite entries, diagonal above 0.
- `out`: your space for the result, with the length of `mean`.
- `rng` (random source): gives 64 random bits each time you ask. You choose it. The library does not check its quality.

### unitSphere

**In plain words:** Gives you a random direction: a point on the surface of a sphere with radius 1, in as many dimensions as the length of your list.

**Inputs:**

- `out`: your space for the result. Its length is the number of dimensions. Allowed: 1 or more.
- `rng` (random source): gives 64 random bits each time you ask. You choose it. The library does not check its quality.

### unitBall

**In plain words:** Gives you a random point inside a ball with radius 1, in as many dimensions as the length of your list, spread evenly through the volume.

**Inputs:**

- `out`: your space for the result. Its length is the number of dimensions. Allowed: 1 or more.
- `rng` (random source): gives 64 random bits each time you ask. You choose it. The library does not check its quality.

<!-- swift-functions:end -->

## Functions that Swift cannot call this way

- `rm_sampling_error_kind` and `rm_sampling_error_kind_name`: Swift gives the error kind as the enum `ErrorKind` and its `name`, so no status code is needed to find the kind.
- `rm_sampling_latin_hypercube_centred` and `rm_sampling_latin_hypercube_centred_f32`: these are deprecated spellings of `latinHypercubeCentered`; use that function.

The batch functions `uniform_open_batch`, `stratified_batch` and `batch_kernel` are in the Rust library only.

## Release notes

Newest first. The [full change list](https://github.com/ricemath/ricemath-sampling/blob/main/CHANGELOG.md) covers all languages.

### Swift 0.1.2

- First release of the Swift package, for Swift 6 on Linux. Each function of the C library has a Swift function, with a `Double` form and a `Float` form. Errors come as one error type with the error kind. The parts for iPhone and Mac are not in this release.

## More

The source of this package is at [https://github.com/ricemath/ricemath-sampling/tree/main/swift](https://github.com/ricemath/ricemath-sampling/tree/main/swift).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-sampling/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-sampling/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
