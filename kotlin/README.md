# ricemath-sampling for Kotlin

**Languages:** [Rust](https://github.com/ricemath/ricemath-sampling/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-sampling/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-sampling/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-sampling/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-sampling/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-sampling/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-sampling/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-sampling/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-sampling/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-sampling/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-sampling/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-sampling/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-sampling/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-sampling/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-sampling/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-sampling/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-sampling/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-sampling/blob/main/cobol/README.md)

This library makes random numbers for you. A computer cannot roll a die, so it needs a method to make numbers that look random. Many jobs need random numbers in a special pattern, for example the waiting time for a bus or the height of a random person. This library gives you each of those patterns.

This page is for people who write Kotlin. You need no knowledge of Rust or C. The package is `com.ricemath.sampling.kotlin`. It is a thin layer over the Java package `com.ricemath.sampling`. It does no calculation: each function calls the Java class, and the Java class calls the C library. Functions have named arguments, default values where a default is plain (for example a mean of 0 and a spread of 1), and results with field names.

The package runs on the desktop and server JVM, Java 22 or later. It does not run on Android.

## Install

The package is not on a package index. Build it from the source folder of this repository. You need Java 22 or later, `kotlinc` and `cargo`.

1. Build the C library: `cargo build --release -p ricemath-sampling-capi`.
2. Compile the Java classes: `javac --release 22 -d classes java/src/main/java/com/ricemath/sampling/*.java`.
3. Compile the Kotlin files: `kotlinc -jvm-target 22 -cp classes -d classes kotlin/src/main/kotlin/com/ricemath/sampling/kotlin/*.kt`.
4. Put the `classes` folder and `kotlin-stdlib.jar` on your class path. Set the system property `ricemath.sampling.lib` to the C library file, for example `-Dricemath.sampling.lib=<path of the copy>/target/release/libricemath_sampling_capi.so`.

Run your program with native access allowed:

```sh
java --enable-native-access=ALL-UNNAMED -Dricemath.sampling.lib=target/release/libricemath_sampling_capi.so -cp classes:kotlin-stdlib.jar ExampleKt
```

## Quick start

The library has no random generator of its own. You give it a random source: a function that returns 64 random bits. In Kotlin it is `RandomSource { ... }`, with one method, `nextU64()`. The example below uses a small generator. A function of the library can call your source many times. When your source throws an exception, the function stops using it and throws the same exception again in your program.

This program gets three results and one error:

```kotlin
import com.ricemath.sampling.kotlin.RandomSource
import com.ricemath.sampling.kotlin.Sampling
import com.ricemath.sampling.kotlin.SamplingException

fun main() {
    // A small random source (SplitMix64). In real work, use a generator of good quality.
    var state = 42L
    val source = RandomSource {
        state += -0x61c8864680b583ebL
        var z = state
        z = (z xor (z ushr 30)) * -0x40a7b892e31b1a47L
        z = (z xor (z ushr 27)) * -0x6b2fb644ecceee15L
        z xor (z ushr 31)
    }

    println("normal: " + Sampling.normal(mean = 10.0, standardDeviation = 2.0, source = source))
    println("exponential: " + Sampling.exponential(rate = 0.5, source = source))
    val items = longArrayOf(0, 1, 2, 3, 4, 5)
    Sampling.shuffleU64(items, source)
    println("shuffled: " + items.contentToString())
    try {
        Sampling.exponential(rate = -1.0, source = source)
    } catch (e: SamplingException) {
        println("error: " + e.kind() + " in " + e.field() + ": " + e.reason())
    }
}
```

It prints:

```text
normal: 12.068091189062454
exponential: 0.3679029837906132
shuffled: [1, 3, 2, 5, 4, 0]
error: INVALID_INPUT in rate: must be finite and positive
```

## Errors

A function that gets input that it cannot use throws `SamplingException`. This is an unchecked exception. The program does not stop: you can catch the exception and go on. Read it with these functions:

- `kind()` gives the error kind: `INVALID_INPUT`, `NO_VALUE`, `NO_CONVERGENCE`, `NULL_POINTER`, `PANIC` or `UNKNOWN_ERROR`.
- `field()` gives the name of the argument at fault, for example `rate`. `argumentIndex()` gives its place (from 0), or -1.
- `reason()` gives the reason in plain words.
- `hasExpected()`, `expected()`, `hasFound()`, `found()`, `hasIndex()`, `index()`, `hasExpectedValue()`, `expectedValue()`, `hasFoundValue()` and `foundValue()` give the numbers of the detail, for example the length that was expected and the length that was found. Read a whole number as unsigned.

The library never gives you a status code as a number. In the example, `Sampling.exponential(rate = -1.0, source = source)` throws an exception of kind `INVALID_INPUT` with the field `rate`.

## Results with a standard deviation

This library has no call that gives a result together with a standard deviation and a note. Each function gives a plain value, or an array that you give it. The function `reservoirSkipNext` gives a `ReservoirSkip` with two fields: `out` (the number of items to skip) and `slot` (the slot that the next kept item replaces).

## Number types

A function with `Double` arguments gives a `Double`. The function with `Float` arguments is the f32 form and gives a `Float`. A function with no `Float` argument has an `F32` name for the f32 form, for example `standardNormalF32`. A slice is a `DoubleArray`, a `FloatArray`, a `LongArray` or an `IntArray`. The library reads `Long` and `Int` as unsigned numbers where the C library does. A value that the library keeps between calls (`seen`, `len`, `w`) is an array that you own.

Each call uses its own memory and frees it before it returns. Functions are safe to call from many threads when each thread uses its own random source.

<!-- functions:begin -->
## Functions

All functions are in `com.ricemath.sampling.kotlin.Sampling`. The `Float` form and the `Double` form of a function share a line. Each function also takes the random source `source`, the last argument, and throws `SamplingException` when the library rejects the input.

| Function | Inputs, with units | Result, with unit |
|---|---|---|
| `version` | none | See the KDoc of the function. |
| `standardNormal`, `standardNormalF32` | none | A finite number. |
| `normal` | `mean` (any unit); `standardDeviation` (same unit) | A finite number. |
| `vonMises` | `location`; `concentration` | An angle in radians, in (-pi, pi]. |
| `normalTail` | `a` (same unit as the result, in standard deviations) | A number at or above a. |
| `exponential` | `rate` (events per unit of time) | A time above 0. |
| `weibull` | `shape` (no unit); `scale` (same unit as the result) | A lifetime above 0. |
| `gumbel` | `location` (any unit); `scale` (same unit) | Any finite number. |
| `logistic` | `location` (any unit); `scale` (same unit) | Any finite number. |
| `cauchy` | `location` (any unit); `scale` (same unit) | Any finite number. |
| `pareto` | `shape` (no unit); `scale` (same unit as the result) | A number at or above the scale. |
| `gamma` | `shape` (no unit); `scale` (unit of the result) | A number above 0. |
| `beta` | `a` (no unit); `b` (no unit) | A number from 0 to 1. |
| `chiSquared` | `degreesOfFreedom` (a count, may be a fraction) | A number above 0. |
| `studentT` | `degreesOfFreedom` (a count, may be a fraction) | A finite number. |
| `uniformFine`, `uniformFineF32` | none | A number above 0 and below 1. |
| `uniformOpen`, `uniformOpenF32` | `bits` (64 random bits, any value) | A number strictly between 0 and 1. |
| `bernoulli` | `p` (chance, no unit) | true or false. |
| `geometric` | `p` (chance, no unit) | A whole number, 0 or more. |
| `bernoulliRatio` | `numerator` (whole number); `denominator` (whole number) | true or false. |
| `uniformBelow` | `n` (a count, whole number) | A whole number from 0 to n minus 1. |
| `shuffleU64` | `items` (a list that you own) | Nothing. |
| `chooseSorted` | `n` (a count); `out` (a list that you own) | The list out holds k different numbers in increasing order. |
| `reservoirOffer` | `items` (a list that you own); `seen` (a count); `item` (a whole number) | Nothing. |
| `weightedReservoirOffer` | `items` (a list that you own); `keys` (a list that you own); `len` (a count); `item` (a whole number); `weight` (no unit) | Nothing. |
| `aliasBuild` | `weights` (whole numbers, no unit); `threshold` | The sum of the weights. |
| `aliasSample` | `threshold`; `total` (whole number) | The number of the chosen item, from 0. |
| `stratified` | `out` (a list that you own) | The list out holds one point in each part, in order: part 0 first. |
| `latinHypercube` | `n` (a count); `out` (a list that you own); `perm` (a list that you own) | The list out holds the points. |
| `normalTruncated` | `lower`; `upper` | See the KDoc of the function. |
| `normalBetween` | `mean`; `stdDev`; `lower`; `upper` | See the KDoc of the function. |
| `aliasWeightsFromFloat` | `weights`; `scaled` | See the KDoc of the function. |
| `aliasBuildFloat` | `weights`; `scaled`; `threshold`; `alias`; `work` | See the KDoc of the function. |
| `choleskyLower` | `covariance` (unit squared); `n` (no unit); `lower` | The factor L with L L^T = covariance, in the unit of the deviation. |
| `multivariateNormal` | `mean` (any unit); `lower` (unit of the deviation); `out` | mean + L z, in the unit of mean. |
| `unitSphere` | `out` | Numbers without a unit; their squares add up to 1. |
| `unitBall` | `out` | Numbers without a unit; their squares add up to 1 or less. |
| `fisherF` | `d1`; `d2` | See the KDoc of the function. |
| `dirichlet` | `alpha`; `out` | See the KDoc of the function. |
| `poisson` | `mean` | See the KDoc of the function. |
| `binomial` | `n`; `p` | See the KDoc of the function. |
| `multinomial` | `n`; `weights`; `out` | See the KDoc of the function. |
| `latinHypercubeCentered` | `n`; `out`; `perm` | See the KDoc of the function. |
| `jitteredGrid` | `k`; `d`; `out` | See the KDoc of the function. |
| `reservoirSkipStart`, `reservoirSkipStartF32` | `k` | See the KDoc of the function. |
| `reservoirSkipNext` | `k`; `w` | See the KDoc of the function. |
| `hypergeometric` | `population`; `successes`; `draws` | See the KDoc of the function. |

### standardNormal

**In plain words:** Gives you a random number from the bell curve with centre 0 and spread 1. Use it as noise or as a building block.

**In Kotlin:**

```kotlin
fun standardNormal(source: RandomSource): Double
fun standardNormalF32(source: RandomSource): Float
```

### normal

**In plain words:** Gives you a random number from a bell curve with the centre and spread that you choose. Use it for heights, measurement errors or noise.

**In Kotlin:**

```kotlin
fun normal(mean: Double = 0.0, standardDeviation: Double = 1.0, source: RandomSource): Double
fun normal(mean: Float, standardDeviation: Float, source: RandomSource): Float
```

### vonMises

**In plain words:** Gives you a random direction on a circle, as an angle in radians. Most directions fall near a location you choose; a concentration sets how close.

**In Kotlin:**

```kotlin
fun vonMises(location: Double = 0.0, concentration: Double, source: RandomSource): Double
fun vonMises(location: Float, concentration: Float, source: RandomSource): Float
```

### normalTail

**In plain words:** Gives you a random number from the bell curve that is known to be above a limit. Use it to study rare, large values.

**In Kotlin:**

```kotlin
fun normalTail(a: Double, source: RandomSource): Double
fun normalTail(a: Float, source: RandomSource): Float
```

### exponential

**In plain words:** Gives you a random waiting time between events that arrive at a steady average rate. Use it for the time until the next phone call or the next failure.

**In Kotlin:**

```kotlin
fun exponential(rate: Double, source: RandomSource): Double
fun exponential(rate: Float, source: RandomSource): Float
```

### weibull

**In plain words:** Gives you a random lifetime of a part that wears out or fails early. Use it to model how long a machine part lasts.

**In Kotlin:**

```kotlin
fun weibull(shape: Double, scale: Double = 1.0, source: RandomSource): Double
fun weibull(shape: Float, scale: Float, source: RandomSource): Float
```

### gumbel

**In plain words:** Gives you a random value for the largest of many things, such as the highest flood in a year. Use it to model extremes.

**In Kotlin:**

```kotlin
fun gumbel(location: Double = 0.0, scale: Double = 1.0, source: RandomSource): Double
fun gumbel(location: Float, scale: Float, source: RandomSource): Float
```

### logistic

**In plain words:** Gives you a random value with a bell shape that has longer tails than the normal bell. Use it for noise with some far values.

**In Kotlin:**

```kotlin
fun logistic(location: Double = 0.0, scale: Double = 1.0, source: RandomSource): Double
fun logistic(location: Float, scale: Float, source: RandomSource): Float
```

### cauchy

**In plain words:** Gives you random values that are often near the centre but sometimes very far from it. Use it to test code against wild outliers.

**In Kotlin:**

```kotlin
fun cauchy(location: Double = 0.0, scale: Double = 1.0, source: RandomSource): Double
fun cauchy(location: Float, scale: Float, source: RandomSource): Float
```

### pareto

**In plain words:** Gives you a random size where small sizes are common and huge sizes are rare. Use it for income, city size or file size.

**In Kotlin:**

```kotlin
fun pareto(shape: Double, scale: Double = 1.0, source: RandomSource): Double
fun pareto(shape: Float, scale: Float, source: RandomSource): Float
```

### gamma

**In plain words:** Gives you a random waiting time until several events have happened. Use it for the total time of a few steps.

**In Kotlin:**

```kotlin
fun gamma(shape: Double, scale: Double = 1.0, source: RandomSource): Double
fun gamma(shape: Float, scale: Float, source: RandomSource): Float
```

### beta

**In plain words:** Gives you a random fraction between 0 and 1. Use it to model a unknown rate, such as a click rate, with a prior belief.

**In Kotlin:**

```kotlin
fun beta(a: Double, b: Double, source: RandomSource): Double
fun beta(a: Float, b: Float, source: RandomSource): Float
```

### chiSquared

**In plain words:** Gives you a random number that behaves like a sum of squared bell-curve numbers. Use it to test how large a spread is.

**In Kotlin:**

```kotlin
fun chiSquared(degreesOfFreedom: Double, source: RandomSource): Double
fun chiSquared(degreesOfFreedom: Float, source: RandomSource): Float
```

### studentT

**In plain words:** Gives you a random number from the t shape, a bell curve with heavy tails. Use it for small samples or for noise with outliers.

**In Kotlin:**

```kotlin
fun studentT(degreesOfFreedom: Double, source: RandomSource): Double
fun studentT(degreesOfFreedom: Float, source: RandomSource): Float
```

### uniformFine

**In plain words:** Gives you one random number between 0 and 1, with fine detail near 0. Use it when very small values must also occur.

**In Kotlin:**

```kotlin
fun uniformFine(source: RandomSource): Double
fun uniformFineF32(source: RandomSource): Float
```

### uniformOpen

**In plain words:** Gives you one random number between 0 and 1, never 0 and never 1. Use it when you need a plain random fraction.

**In Kotlin:**

```kotlin
fun uniformOpen(bits: Long): Double
fun uniformOpenF32(bits: Long): Float
```

### bernoulli

**In plain words:** Gives you true or false, where true has the chance that you set. Use it for a coin flip or for a yes or no event.

**In Kotlin:**

```kotlin
fun bernoulli(p: Double, source: RandomSource): Boolean
fun bernoulli(p: Float, source: RandomSource): Boolean
```

### geometric

**In plain words:** Gives you the number of failures before the first success. Use it to count how many tries you need.

**In Kotlin:**

```kotlin
fun geometric(p: Double, source: RandomSource): Long
fun geometric(p: Float, source: RandomSource): Long
```

### bernoulliRatio

**In plain words:** Gives you true or false, where the chance is a fraction of two whole numbers. Use it when the chance is exact, such as 3 in 7.

**In Kotlin:**

```kotlin
fun bernoulliRatio(numerator: Long, denominator: Long, source: RandomSource): Boolean
```

### uniformBelow

**In plain words:** Gives you a random whole number from 0 up to, but not including, n. Use it to roll a die or to pick a random position in a list.

**In Kotlin:**

```kotlin
fun uniformBelow(n: Long, source: RandomSource): Long
```

### shuffle

**In plain words:** Puts the items of a list in a random order. Use it to deal cards or to mix test data.

**In Kotlin:**

```kotlin
fun shuffleU64(items: LongArray, source: RandomSource)
```

### chooseSorted

**In plain words:** Picks k different numbers from 0 up to n minus 1, in increasing order. Use it to choose a random sample without repeats.

**In Kotlin:**

```kotlin
fun chooseSorted(n: Long, out: LongArray, source: RandomSource)
```

### reservoirOffer

**In plain words:** Keeps a fair random sample of a stream when you do not know how long the stream is. Call it once for each item.

**In Kotlin:**

```kotlin
fun reservoirOffer(items: LongArray, seen: LongArray, item: Long, source: RandomSource)
```

### weightedReservoirOffer

**In plain words:** Keeps a random sample of a stream where some items count more than others. Call it once for each item with its weight.

**In Kotlin:**

```kotlin
fun weightedReservoirOffer(items: LongArray, keys: DoubleArray, len: LongArray, item: Long, weight: Double, source: RandomSource)
fun weightedReservoirOffer(items: LongArray, keys: FloatArray, len: LongArray, item: Long, weight: Float, source: RandomSource)
```

### aliasBuild

**In plain words:** Prepares a table so that you can pick items with unequal chances very fast. Use it once, then pick many times.

**In Kotlin:**

```kotlin
fun aliasBuild(weights: LongArray, threshold: LongArray, alias: IntArray, work: IntArray): Long
```

### aliasSample

**In plain words:** Picks one item from a prepared table. An item with a higher weight comes more often. Use it for a loaded die or a lottery.

**In Kotlin:**

```kotlin
fun aliasSample(threshold: LongArray, alias: IntArray, total: Long, source: RandomSource): Long
```

### stratified

**In plain words:** Splits the range 0 to 1 into equal parts and puts one random point in each part. Use it to cover a range evenly.

**In Kotlin:**

```kotlin
fun stratified(out: DoubleArray, source: RandomSource)
fun stratified(out: FloatArray, source: RandomSource)
```

### latinHypercube

**In plain words:** Makes random points in several dimensions so that each dimension is covered evenly. Use it to plan computer experiments.

**In Kotlin:**

```kotlin
fun latinHypercube(n: Long, out: DoubleArray, perm: IntArray, source: RandomSource)
fun latinHypercube(n: Long, out: FloatArray, perm: IntArray, source: RandomSource)
```

### choleskyLower

**In plain words:** Takes a covariance matrix (how several numbers vary and move together) and gives you its lower-triangle factor. You pass the factor to [multivariate_normal](#multivariate_normal). It draws no random number.

**In Kotlin:**

```kotlin
fun choleskyLower(covariance: DoubleArray, n: Long, lower: DoubleArray)
fun choleskyLower(covariance: FloatArray, n: Long, lower: FloatArray)
```

### multivariateNormal

**In plain words:** Gives you one random point of several numbers that vary together, with the means and the spread that you choose. Use it for linked measurements.

**In Kotlin:**

```kotlin
fun multivariateNormal(mean: DoubleArray, lower: DoubleArray, out: DoubleArray, source: RandomSource)
fun multivariateNormal(mean: FloatArray, lower: FloatArray, out: FloatArray, source: RandomSource)
```

### unitSphere

**In plain words:** Gives you a random direction: a point on the surface of a sphere with radius 1, in as many dimensions as the length of your list.

**In Kotlin:**

```kotlin
fun unitSphere(out: DoubleArray, source: RandomSource)
fun unitSphere(out: FloatArray, source: RandomSource)
```

### unitBall

**In plain words:** Gives you a random point inside a ball with radius 1, in as many dimensions as the length of your list, spread evenly through the volume.

**In Kotlin:**

```kotlin
fun unitBall(out: DoubleArray, source: RandomSource)
fun unitBall(out: FloatArray, source: RandomSource)
```

<!-- functions:end -->

## Release notes

No release yet.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-sampling/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-sampling/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
