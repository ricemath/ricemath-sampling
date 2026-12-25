# ricemath-sampling for Java

**Languages:** [Rust](https://github.com/ricemath/ricemath-sampling/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-sampling/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-sampling/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-sampling/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-sampling/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-sampling/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-sampling/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-sampling/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-sampling/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-sampling/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-sampling/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-sampling/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-sampling/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-sampling/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-sampling/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-sampling/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-sampling/blob/main/docs/pages/under-construction.md#vb) | [COBOL](https://github.com/ricemath/ricemath-sampling/blob/main/cobol/README.md)

This library makes random numbers for you. A computer cannot roll a die, so it needs a method to make numbers that look random. Many jobs need random numbers in a special pattern, for example the waiting time for a bus or the height of a random person. This library gives you each of those patterns.

This page is for people who write Java. You need no knowledge of Rust or C. The package is `com.ricemath.sampling`. It needs Java 22 or later and it has no other dependency.

## Install

Until then, build it from the source (Java 22 or later). The package is not on Maven Central yet. In a copy of this repository:

1. Build the C library: `cargo build --release -p ricemath-sampling-capi`.
2. Compile the classes: `javac --release 22 -d classes java/src/main/java/com/ricemath/sampling/*.java`.
3. Make the jar: `jar --create --file ricemath-sampling.jar -C classes .`.
4. Put the jar on your class path, and set the system property `ricemath.sampling.lib` to the C library file, for example `-Dricemath.sampling.lib=<path of the copy>/target/release/libricemath_sampling_capi.so`.

When the package is on Maven Central, this command installs it:

```xml
<dependency>
  <groupId>com.ricemath</groupId>
  <artifactId>ricemath-sampling</artifactId>
  <version>0.1.2</version>
</dependency>
```

For Gradle:

```groovy
implementation 'com.ricemath:ricemath-sampling:0.1.2'
```

The jar includes the C library for Linux x86_64 and aarch64 (glibc), macOS x86_64
and aarch64, and Windows x86_64. No separate C library installation is needed on
these platforms. Windows aarch64 is not bundled. The loader recognizes `amd64`
and `arm64` as aliases for `x86_64` and `aarch64`.

It extracts the library from `native/<os>-<arch>/<file>` into a private temporary
folder, loads it, and closes and removes it at JVM shutdown. The operating system
may retain temporary files after a forced process termination. If extraction is
blocked, set `ricemath.sampling.lib` to an installed library file.

The Java package calls the C library `ricemath_sampling_capi` with the Foreign Function and Memory API of Java. It uses no JNI. Build the package with Java 22 or later:

```sh
javac --release 22 -d classes java/src/main/java/com/ricemath/sampling/*.java
```

Run your program with native access allowed:

```sh
java --enable-native-access=ALL-UNNAMED -cp classes:. Example
```

The package looks for the file of the C library (`libricemath_sampling_capi.so` on Linux, `libricemath_sampling_capi.dylib` on macOS, `ricemath_sampling_capi.dll` on Windows) in this order:

1. The file that the system property `ricemath.sampling.lib` names, for example `-Dricemath.sampling.lib=/opt/lib/libricemath_sampling_capi.so`.
2. The file that the environment variable `RICEMATH_SAMPLING_LIB` names.
3. A library packed in the jar.
4. The system library path.

When no step works, the error message names the platform, the property and the file name that it expects.

## Quick start

The library has no random generator of its own. You give it a random source: a function that returns 64 random bits. In Java it is a `RandomSource`, a functional interface with one method, `long nextU64()`. The example below uses a small generator. A method of the library can call your source many times. When your source throws an exception, the method stops using it and throws the same exception again in your program.

This program gets three results and one error:

```java
import com.ricemath.sampling.RandomSource;
import com.ricemath.sampling.Sampling;
import com.ricemath.sampling.SamplingException;
import java.util.Arrays;

public final class Example {
    private Example() {
    }

    public static void main(String[] args) {
        // A small random source (SplitMix64). In real work, use a generator of good quality.
        long[] state = {42L};
        RandomSource source = () -> {
            state[0] += 0x9e3779b97f4a7c15L;
            long z = state[0];
            z = (z ^ (z >>> 30)) * 0xbf58476d1ce4e5b9L;
            z = (z ^ (z >>> 27)) * 0x94d049bb133111ebL;
            return z ^ (z >>> 31);
        };

        System.out.println("normal: " + Sampling.normal(10.0, 2.0, source));
        System.out.println("exponential: " + Sampling.exponential(0.5, source));
        long[] items = {0, 1, 2, 3, 4, 5};
        Sampling.shuffleU64(items, source);
        System.out.println("shuffled: " + Arrays.toString(items));
        try {
            Sampling.exponential(-1.0, source);
        } catch (SamplingException e) {
            System.out.println("error: " + e.kind() + " in " + e.field() + ": " + e.reason());
        }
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

A method that gets input that it cannot use throws `SamplingException`. This is an unchecked exception. The program does not stop: you can catch the exception and go on. Read it with these methods:

- `kind()` gives the error kind: `INVALID_INPUT`, `NO_VALUE`, `NO_CONVERGENCE`, `NULL_POINTER`, `PANIC` or `UNKNOWN_ERROR`.
- `field()` gives the name of the argument at fault, for example `rate`. `argumentIndex()` gives its place (from 0), or -1.
- `reason()` gives the reason in plain words.
- `hasExpected()`, `expected()`, `hasFound()`, `found()`, `hasIndex()`, `index()`, `hasExpectedValue()`, `expectedValue()`, `hasFoundValue()` and `foundValue()` give the numbers of the detail, for example the length that was expected and the length that was found. Read a whole number as unsigned.

The library never gives you a status code as a number. The error example is the last part of the program above: `Sampling.exponential(-1.0, source)` throws an exception of kind `INVALID_INPUT` with the field `rate`.

## Number types

A method with `double` arguments gives a `double`. The method with `float` arguments is the f32 form and gives a `float`. A whole-number literal such as `1` is a `float` in Java overload rules: write `1.0` when you want the `double` form. A method with no `float` argument has an `F32` name for the f32 form, for example `standardNormalF32`. A slice is a `double[]`, a `float[]`, a `long[]` or an `int[]`. The library reads `long` and `int` as unsigned numbers where the C library does. A value that the library keeps between calls (`seen`, `len`, `w`) is a one-element array that you own.

Each call uses its own memory and frees it before it returns. Methods are safe to call from many threads when each thread uses its own random source.

## Functions

## Random numbers and shuffling

### uniformOpen

**In plain words:** Gives you one random number between 0 and 1, never 0 and never 1. Use it when you need a plain random fraction.

**Inputs:**

- `bits` (64 random bits, any value): the random bits to turn into a number.

**Result:** A number strictly between 0 and 1.

**It fails when:** It never fails.

**Method:** Turns the bits into a fraction with exact spacing.

**In Java:**

```java
static double uniformOpen(long bits);
static float uniformOpenF32(long bits);
```

All methods are in `com.ricemath.sampling.Sampling`. The `float` form is the f32 form.

### uniformFine

**In plain words:** Gives you one random number between 0 and 1, with fine detail near 0. Use it when very small values must also occur.

**Inputs:**

- `rng` (random source): gives 64 random bits each time you ask. You choose it. The library does not check its quality.

**Result:** A number above 0 and below 1. Very small values occur with the right chance.

**It fails when:** It never fails.

**Method:** Draws bits again to add detail, so tiny values keep their true chance.

**In Java:**

```java
static double uniformFine(RandomSource source);
static float uniformFineF32(RandomSource source);
```

All methods are in `com.ricemath.sampling.Sampling`. The `float` form is the f32 form.

### uniformBelow

**In plain words:** Gives you a random whole number from 0 up to, but not including, n. Use it to roll a die or to pick a random position in a list.

**Inputs:**

- `n` (a count, whole number): how many values to pick from. Allowed: 1 or more.
- `rng` (random source): gives 64 random bits each time you ask. You choose it. The library does not check its quality.

**Result:** A whole number from 0 to n minus 1. Each value has the same chance.

**It fails when:** `n` is 0. It also fails if the random source keeps giving bad bits (a source that repeats one value).

**Method:** Throws away bits that would favour some values, so the result has no bias.

**In Java:**

```java
static long uniformBelow(long n, RandomSource source);
```

All methods are in `com.ricemath.sampling.Sampling`. The `float` form is the f32 form.

### shuffle

**In plain words:** Puts the items of a list in a random order. Use it to deal cards or to mix test data.

**Inputs:**

- `items` (a list that you own): the list to mix. Any length that fits in a 64-bit count.
- `rng` (random source): gives 64 random bits each time you ask. You choose it. The library does not check its quality.

**Result:** Nothing. The list is changed in place. Each order has the same chance.

**It fails when:** The list length does not fit in a 64-bit count, or the random source is bad.

**Method:** Fisher and Yates method: go through the list and swap each item with a random earlier place.

## Waiting times, lifetimes and heavy tails

**In Java:**

```java
static void shuffleU64(long[] items, RandomSource source);
```

All methods are in `com.ricemath.sampling.Sampling`. The `float` form is the f32 form.

### exponential

**In plain words:** Gives you a random waiting time between events that arrive at a steady average rate. Use it for the time until the next phone call or the next failure.

**Inputs:**

- `rate` (events per unit of time): how often events come. Allowed: finite and above 0.
- `rng` (random source): gives 64 random bits each time you ask. You choose it. The library does not check its quality.

**Result:** A time above 0. Its average is 1 divided by the rate.

**It fails when:** An input is outside its range, or the result is too large for the number type, or the random source is bad.

**Method:** Turns a uniform number into a time with the inverse of the cumulative chance.

**In Java:**

```java
static double exponential(double rate, RandomSource source);
static float exponential(float rate, RandomSource source);
```

All methods are in `com.ricemath.sampling.Sampling`. The `float` form is the f32 form.

### weibull

**In plain words:** Gives you a random lifetime of a part that wears out or fails early. Use it to model how long a machine part lasts.

**Inputs:**

- `shape` (no unit): below 1 means early failures, above 1 means wear out. Allowed: finite and above 0.
- `scale` (same unit as the result): a typical lifetime. Allowed: finite and above 0.
- `rng` (random source): gives 64 random bits each time you ask. You choose it. The library does not check its quality.

**Result:** A lifetime above 0.

**It fails when:** An input is outside its range, or the result is too large for the number type, or the random source is bad.

**Method:** Turns a uniform number into a lifetime with the inverse of the cumulative chance.

**In Java:**

```java
static double weibull(double shape, double scale, RandomSource source);
static float weibull(float shape, float scale, RandomSource source);
```

All methods are in `com.ricemath.sampling.Sampling`. The `float` form is the f32 form.

### gumbel

**In plain words:** Gives you a random value for the largest of many things, such as the highest flood in a year. Use it to model extremes.

**Inputs:**

- `location` (any unit): the most likely value. Allowed: any finite number.
- `scale` (same unit): the spread. Allowed: finite and above 0.
- `rng` (random source): gives 64 random bits each time you ask. You choose it. The library does not check its quality.

**Result:** Any finite number.

**It fails when:** An input is outside its range, or the result is too large for the number type, or the random source is bad.

**Method:** Turns a uniform number into a value with the inverse of the cumulative chance.

**In Java:**

```java
static double gumbel(double location, double scale, RandomSource source);
static float gumbel(float location, float scale, RandomSource source);
```

All methods are in `com.ricemath.sampling.Sampling`. The `float` form is the f32 form.

### logistic

**In plain words:** Gives you a random value with a bell shape that has longer tails than the normal bell. Use it for noise with some far values.

**Inputs:**

- `location` (any unit): the centre. Allowed: any finite number.
- `scale` (same unit): the spread. Allowed: finite and above 0.
- `rng` (random source): gives 64 random bits each time you ask. You choose it. The library does not check its quality.

**Result:** Any finite number.

**It fails when:** An input is outside its range, or the result is too large for the number type, or the random source is bad.

**Method:** Turns a uniform number into a value with the inverse of the cumulative chance.

**In Java:**

```java
static double logistic(double location, double scale, RandomSource source);
static float logistic(float location, float scale, RandomSource source);
```

All methods are in `com.ricemath.sampling.Sampling`. The `float` form is the f32 form.

### cauchy

**In plain words:** Gives you random values that are often near the centre but sometimes very far from it. Use it to test code against wild outliers.

**Inputs:**

- `location` (any unit): the centre. Allowed: any finite number.
- `scale` (same unit): the spread. Allowed: finite and above 0.
- `rng` (random source): gives 64 random bits each time you ask. You choose it. The library does not check its quality.

**Result:** Any finite number. The average of many results does not settle.

**It fails when:** An input is outside its range, or the result is too large for the number type, or the random source is bad.

**Method:** Turns a uniform number into a value with the inverse of the cumulative chance.

**In Java:**

```java
static double cauchy(double location, double scale, RandomSource source);
static float cauchy(float location, float scale, RandomSource source);
```

All methods are in `com.ricemath.sampling.Sampling`. The `float` form is the f32 form.

### pareto

**In plain words:** Gives you a random size where small sizes are common and huge sizes are rare. Use it for income, city size or file size.

**Inputs:**

- `shape` (no unit): a higher value makes huge sizes rarer. Allowed: finite and above 0.
- `scale` (same unit as the result): the smallest possible size. Allowed: finite and above 0.
- `rng` (random source): gives 64 random bits each time you ask. You choose it. The library does not check its quality.

**Result:** A number at or above the scale.

**It fails when:** An input is outside its range, or the result is too large for the number type, or the random source is bad.

**Method:** Turns a uniform number into a size with the inverse of the cumulative chance.

## Normal (bell curve) numbers

**In Java:**

```java
static double pareto(double shape, double scale, RandomSource source);
static float pareto(float shape, float scale, RandomSource source);
```

All methods are in `com.ricemath.sampling.Sampling`. The `float` form is the f32 form.

### standardNormal

**In plain words:** Gives you a random number from the bell curve with centre 0 and spread 1. Use it as noise or as a building block.

**Inputs:**

- `rng` (random source): gives 64 random bits each time you ask. You choose it. The library does not check its quality.

**Result:** A finite number. Most results are between -3 and 3.

**It fails when:** The random source is bad.

**Method:** Ziggurat method: cut the bell into 256 layers and pick a layer. A short exact step handles the far tail.

**In Java:**

```java
static double standardNormal(RandomSource source);
static float standardNormalF32(RandomSource source);
```

All methods are in `com.ricemath.sampling.Sampling`. The `float` form is the f32 form.

### normal

**In plain words:** Gives you a random number from a bell curve with the centre and spread that you choose. Use it for heights, measurement errors or noise.

**Inputs:**

- `mean` (any unit): the centre. Allowed: any finite number.
- `standard_deviation` (same unit): the spread. Allowed: finite and 0 or more.
- `rng` (random source): gives 64 random bits each time you ask. You choose it. The library does not check its quality.

**Result:** A finite number.

**It fails when:** An input is outside its range, the result is too large, or the random source is bad.

**Method:** Draws a standard normal number, then multiplies by the spread and adds the centre.

**In Java:**

```java
static double normal(double mean, double standardDeviation, RandomSource source);
static float normal(float mean, float standardDeviation, RandomSource source);
```

All methods are in `com.ricemath.sampling.Sampling`. The `float` form is the f32 form.

### normalTail

**In plain words:** Gives you a random number from the bell curve that is known to be above a limit. Use it to study rare, large values.

**Inputs:**

- `a` (same unit as the result, in standard deviations): the limit. Allowed: finite, from 0 to 2^32.

**Result:** A number at or above `a`.

**It fails when:** `a` is not finite, is below 0 or is above 2^32. Or the random source is bad.

**Method:** Rejection method: draw candidates from a simple shape and keep one with the right chance.

## Gamma family

**In Java:**

```java
static double normalTail(double a, RandomSource source);
static float normalTail(float a, RandomSource source);
```

All methods are in `com.ricemath.sampling.Sampling`. The `float` form is the f32 form.

### gamma

**In plain words:** Gives you a random waiting time until several events have happened. Use it for the total time of a few steps.

**Inputs:**

- `shape` (no unit): how many events, can be a fraction. Allowed: finite and above 0.
- `scale` (unit of the result): the time for one event. Allowed: finite and above 0.
- `rng` (random source): gives 64 random bits each time you ask. You choose it. The library does not check its quality.

**Result:** A number above 0.

**It fails when:** An input is outside its range, the result is too large for the number type, or the random source is bad.

**Method:** Marsaglia and Tsang style rejection from a normal number and a uniform number.

**In Java:**

```java
static double gamma(double shape, double scale, RandomSource source);
static float gamma(float shape, float scale, RandomSource source);
```

All methods are in `com.ricemath.sampling.Sampling`. The `float` form is the f32 form.

### beta

**In plain words:** Gives you a random fraction between 0 and 1. Use it to model a unknown rate, such as a click rate, with a prior belief.

**Inputs:**

- `a` (no unit): the first shape. Allowed: finite and above 0.
- `b` (no unit): the second shape. Allowed: finite and above 0.
- `rng` (random source): gives 64 random bits each time you ask. You choose it. The library does not check its quality.

**Result:** A number from 0 to 1.

**It fails when:** An input is outside its range, the result is too large for the number type, or the random source is bad.

**Method:** Draws two gamma numbers and divides the first by their sum.

**In Java:**

```java
static double beta(double a, double b, RandomSource source);
static float beta(float a, float b, RandomSource source);
```

All methods are in `com.ricemath.sampling.Sampling`. The `float` form is the f32 form.

### chiSquared

**In plain words:** Gives you a random number that behaves like a sum of squared bell-curve numbers. Use it to test how large a spread is.

**Inputs:**

- `degrees_of_freedom` (a count, may be a fraction): how many squares. Allowed: finite and above 0.
- `rng` (random source): gives 64 random bits each time you ask. You choose it. The library does not check its quality.

**Result:** A number above 0.

**It fails when:** An input is outside its range, the result is too large for the number type, or the random source is bad.

**Method:** Draws a gamma number and doubles it.

**In Java:**

```java
static double chiSquared(double degreesOfFreedom, RandomSource source);
static float chiSquared(float degreesOfFreedom, RandomSource source);
```

All methods are in `com.ricemath.sampling.Sampling`. The `float` form is the f32 form.

### studentT

**In plain words:** Gives you a random number from the t shape, a bell curve with heavy tails. Use it for small samples or for noise with outliers.

**Inputs:**

- `degrees_of_freedom` (a count, may be a fraction): a low value gives heavier tails. Allowed: finite and above 0.
- `rng` (random source): gives 64 random bits each time you ask. You choose it. The library does not check its quality.

**Result:** A finite number.

**It fails when:** An input is outside its range, the result is too large for the number type, or the random source is bad.

**Method:** Divides a normal number by the square root of a scaled chi-squared number.

## Yes or no trials and counts

**In Java:**

```java
static double studentT(double degreesOfFreedom, RandomSource source);
static float studentT(float degreesOfFreedom, RandomSource source);
```

All methods are in `com.ricemath.sampling.Sampling`. The `float` form is the f32 form.

### bernoulli

**In plain words:** Gives you true or false, where true has the chance that you set. Use it for a coin flip or for a yes or no event.

**Inputs:**

- `p` (chance, no unit): the chance of true. Allowed: finite, from 0 to 1.
- `rng` (random source): gives 64 random bits each time you ask. You choose it. The library does not check its quality.

**Result:** true or false.

**It fails when:** `p` is not finite or is outside 0 to 1.

**Method:** Compares random bits with the exact binary value of `p`.

**In Java:**

```java
static boolean bernoulli(double p, RandomSource source);
static boolean bernoulli(float p, RandomSource source);
```

All methods are in `com.ricemath.sampling.Sampling`. The `float` form is the f32 form.

### bernoulliRatio

**In plain words:** Gives you true or false, where the chance is a fraction of two whole numbers. Use it when the chance is exact, such as 3 in 7.

**Inputs:**

- `numerator` (whole number): the top of the fraction. Allowed: 0 up to the denominator.
- `denominator` (whole number): the bottom. Allowed: 1 or more.
- `rng` (random source): gives 64 random bits each time you ask. You choose it. The library does not check its quality.

**Result:** true or false. The chance of true is exactly numerator divided by denominator.

**It fails when:** The denominator is 0, or the numerator is above the denominator.

**Method:** Picks a whole number below the denominator and tests if it is below the numerator.

**In Java:**

```java
static boolean bernoulliRatio(long numerator, long denominator, RandomSource source);
```

All methods are in `com.ricemath.sampling.Sampling`. The `float` form is the f32 form.

### geometric

**In plain words:** Gives you the number of failures before the first success. Use it to count how many tries you need.

**Inputs:**

- `p` (chance, no unit): the chance of success in one try. Allowed: finite, above 0, up to 1.
- `rng` (random source): gives 64 random bits each time you ask. You choose it. The library does not check its quality.

**Result:** A whole number, 0 or more.

**It fails when:** `p` is not finite, is 0 or is above 1. Or the random source is bad.

**Method:** Turns a uniform number into a count with the inverse of the cumulative chance.

## Weighted choice, subsets and streams

**In Java:**

```java
static long geometric(double p, RandomSource source);
static long geometric(float p, RandomSource source);
```

All methods are in `com.ricemath.sampling.Sampling`. The `float` form is the f32 form.

### aliasBuild

**In plain words:** Prepares a table so that you can pick items with unequal chances very fast. Use it once, then pick many times.

**Inputs:**

- `weights` (whole numbers, no unit): the weight of each item. Allowed: not empty, fewer than 2^32 items, sum from 1 to below 2^64.
- `threshold`, `alias`, `work` (lists that you own): space for the table. Each must have one place for each weight.

**Result:** The sum of the weights. The table is in `threshold` and `alias`.

**It fails when:** The weights are empty, too many, or have a sum of 0 or too large. Or a list has the wrong length.

**Method:** Walker and Vose alias method with whole numbers, so there is no rounding.

**In Java:**

```java
static long aliasBuild(long[] weights, long[] threshold, int[] alias, int[] work);
```

All methods are in `com.ricemath.sampling.Sampling`. The `float` form is the f32 form.

### aliasSample

**In plain words:** Picks one item from a prepared table. An item with a higher weight comes more often. Use it for a loaded die or a lottery.

**Inputs:**

- `threshold` and `alias` (the table from `alias_build`): not empty, same length.
- `total` (whole number): the sum from `alias_build`. Allowed: 1 or more.
- `rng` (random source): gives 64 random bits each time you ask. You choose it. The library does not check its quality.

**Result:** The number of the chosen item, from 0.

**It fails when:** The table is empty, the lists differ in length, `total` is 0, or the table has a bad index. Or the random source is bad.

**Method:** Picks a random table place, then keeps it or takes its alias, with exact whole-number tests.

**In Java:**

```java
static long aliasSample(long[] threshold, int[] alias, long total, RandomSource source);
```

All methods are in `com.ricemath.sampling.Sampling`. The `float` form is the f32 form.

### chooseSorted

**In plain words:** Picks k different numbers from 0 up to n minus 1, in increasing order. Use it to choose a random sample without repeats.

**Inputs:**

- `n` (a count): the size of the population. Allowed: at least the length of `out`.
- `out` (a list that you own): its length is k, the count to pick.
- `rng` (random source): gives 64 random bits each time you ask. You choose it. The library does not check its quality.

**Result:** The list `out` holds k different numbers in increasing order.

**It fails when:** The length of `out` is above `n`, or the random source is bad.

**Method:** Floyd method: it gives each group of k the same chance.

**In Java:**

```java
static void chooseSorted(long n, long[] out, RandomSource source);
```

All methods are in `com.ricemath.sampling.Sampling`. The `float` form is the f32 form.

### reservoirOffer

**In plain words:** Keeps a fair random sample of a stream when you do not know how long the stream is. Call it once for each item.

**Inputs:**

- `items` (a list that you own): the sample. Allowed: not empty.
- `seen` (a count): how many items you offered before. Start at 0. Allowed: below the largest 64-bit number.
- `item` (a whole number): the new item.
- `rng` (random source): gives 64 random bits each time you ask. You choose it. The library does not check its quality.

**Result:** Nothing. `items` and `seen` change in place.

**It fails when:** `items` is empty, or `seen` is at the largest 64-bit number. Or the random source is bad.

**Method:** Algorithm R: fill the places first, then replace a random place with a falling chance.

**In Java:**

```java
static void reservoirOffer(long[] items, long[] seen, long item, RandomSource source);
```

All methods are in `com.ricemath.sampling.Sampling`. The `float` form is the f32 form.

### weightedReservoirOffer

**In plain words:** Keeps a random sample of a stream where some items count more than others. Call it once for each item with its weight.

**Inputs:**

- `items` (a list that you own): the sample. Allowed: not empty.
- `keys` (a list that you own): same length as `items`.
- `len` (a count): how many places are in use. Start at 0. Allowed: not above the length of `items`.
- `item` (a whole number): the new item.
- `weight` (no unit): how much the item counts. Allowed: finite and 0 or more.
- `rng` (random source): gives 64 random bits each time you ask. You choose it. The library does not check its quality.

**Result:** Nothing. The lists and `len` change in place.

**It fails when:** `items` is empty, `keys` has a different length, `len` is too large, or `weight` is not finite or is below 0.

**Method:** Gives each item a random key from its weight and keeps the items with the best keys.

## Space-filling sample points

**In Java:**

```java
static void weightedReservoirOffer(long[] items, double[] keys, long[] len, long item, double weight, RandomSource source);
static void weightedReservoirOffer(long[] items, float[] keys, long[] len, long item, float weight, RandomSource source);
```

All methods are in `com.ricemath.sampling.Sampling`. The `float` form is the f32 form.

### stratified

**In plain words:** Splits the range 0 to 1 into equal parts and puts one random point in each part. Use it to cover a range evenly.

**Inputs:**

- `out` (a list that you own): its length is the number of parts. Allowed: from 1 to below 2^32.
- `rng` (random source): gives 64 random bits each time you ask. You choose it. The library does not check its quality.

**Result:** The list `out` holds one point in each part, in order: part 0 first.

**It fails when:** The length of `out` is 0 or 2^32 or more.

**Method:** Draws one random point in each part: point i is (i + U) / n for a random fraction U.

**In Java:**

```java
static void stratified(double[] out, RandomSource source);
static void stratified(float[] out, RandomSource source);
```

All methods are in `com.ricemath.sampling.Sampling`. The `float` form is the f32 form.

### latinHypercube

**In plain words:** Makes random points in several dimensions so that each dimension is covered evenly. Use it to plan computer experiments.

**Inputs:**

- `n` (a count): the number of points. Allowed: from 1 to below 2^32.
- `out` (a list that you own): the points. Its length is a multiple of `n`, at least `n`.
- `perm` (a list that you own): work space with `n` places.
- `rng` (random source): gives 64 random bits each time you ask. You choose it. The library does not check its quality.

**Result:** The list `out` holds the points. Each dimension has one point in each of `n` equal parts.

**It fails when:** `n` is outside its range, `out` has the wrong length, or `perm` is not of length `n`.

**Method:** Mixes the order of the parts in each dimension and draws a random point inside each part.

**In Java:**

```java
static void latinHypercube(long n, double[] out, int[] perm, RandomSource source);
static void latinHypercube(long n, float[] out, int[] perm, RandomSource source);
```

All methods are in `com.ricemath.sampling.Sampling`. The `float` form is the f32 form.


## More functions

These functions are in the Java package and in the C library. They have no page in the other languages yet.

### aliasBuildFloat

**In plain words:** Builds an alias table from `double` or `float` weights in one call. It returns the total of the scaled weights.

**In Java:**

```java
static long aliasBuildFloat(double[] weights, long[] scaled, long[] threshold, int[] alias, int[] work);
static long aliasBuildFloat(float[] weights, long[] scaled, long[] threshold, int[] alias, int[] work);
```

### aliasWeightsFromFloat

**In plain words:** Turns weights of type `double` or `float` into whole-number weights in `scaled`, for the alias table. It returns the number of weights that were rounded to 0.

**In Java:**

```java
static long aliasWeightsFromFloat(double[] weights, long[] scaled);
static long aliasWeightsFromFloat(float[] weights, long[] scaled);
```

### binomial

**In plain words:** Gives a whole number: how many of `n` tries succeed when each succeeds with chance `p`.

**In Java:**

```java
static long binomial(long n, double p, RandomSource source);
static long binomial(long n, float p, RandomSource source);
```

### choleskyLower

**In plain words:** Turns a covariance matrix (the spread and the links between values) into its lower triangular factor. You need it for `multivariateNormal`. It fails when the matrix is not positive definite.

**In Java:**

```java
static void choleskyLower(double[] covariance, long n, double[] lower);
static void choleskyLower(float[] covariance, long n, float[] lower);
```

### dirichlet

**In plain words:** Fills `out` with positive numbers that add up to 1, drawn with the weights `alpha`. Use it for random shares.

**In Java:**

```java
static void dirichlet(double[] alpha, double[] out, RandomSource source);
static void dirichlet(float[] alpha, float[] out, RandomSource source);
```

### fisherF

**In plain words:** Gives one number of the F pattern with `d1` and `d2` degrees of freedom.

**In Java:**

```java
static double fisherF(double d1, double d2, RandomSource source);
static float fisherF(float d1, float d2, RandomSource source);
```

### hypergeometric

**In plain words:** Gives a whole number: how many successes you get when you draw without return from a population.

**In Java:**

```java
static long hypergeometric(long population, long successes, long draws, RandomSource source);
```

### jitteredGrid

**In plain words:** Fills `out` with points of a grid with `k` cells on each of `d` sides, one random point in each cell.

**In Java:**

```java
static void jitteredGrid(int k, long d, double[] out, RandomSource source);
static void jitteredGrid(int k, long d, float[] out, RandomSource source);
```

### latinHypercubeCentered

**In plain words:** Like `latinHypercube`, but each point is at the centre of its cell.

**In Java:**

```java
static void latinHypercubeCentered(long n, double[] out, int[] perm, RandomSource source);
static void latinHypercubeCentered(long n, float[] out, int[] perm, RandomSource source);
```

### multinomial

**In plain words:** Splits `n` tries over several outcomes with the chances `weights`. `out` receives the count of each outcome.

**In Java:**

```java
static void multinomial(long n, double[] weights, long[] out, RandomSource source);
static void multinomial(long n, float[] weights, long[] out, RandomSource source);
```

### multivariateNormal

**In plain words:** Fills `out` with one random point from a bell curve in many dimensions, with the given mean and the lower factor of `choleskyLower`.

**In Java:**

```java
static void multivariateNormal(double[] mean, double[] lower, double[] out, RandomSource source);
static void multivariateNormal(float[] mean, float[] lower, float[] out, RandomSource source);
```

### normalBetween

**In plain words:** Gives a bell-curve number with your mean and standard deviation that lies between a lower and an upper limit.

**In Java:**

```java
static double normalBetween(double mean, double stdDev, double lower, double upper, RandomSource source);
static float normalBetween(float mean, float stdDev, float lower, float upper, RandomSource source);
```

### normalTruncated

**In plain words:** Gives a bell-curve number that lies between a lower and an upper limit (a standard normal cut at both ends).

**In Java:**

```java
static double normalTruncated(double lower, double upper, RandomSource source);
static float normalTruncated(float lower, float upper, RandomSource source);
```

### poisson

**In plain words:** Gives a whole number: how many events happen in one period when `mean` events are usual.

**In Java:**

```java
static long poisson(double mean, RandomSource source);
static long poisson(float mean, RandomSource source);
```

### reservoirSkipNext

**In plain words:** Gives the number of items to skip and the slot to replace, and changes `w`. The array `w` has one element.

**In Java:**

```java
static ReservoirSkip reservoirSkipNext(long k, double[] w, RandomSource source);
static ReservoirSkip reservoirSkipNext(long k, float[] w, RandomSource source);
```

### reservoirSkipStart

**In plain words:** Starts the fast stream sampler (Algorithm L) and gives its first state `w`. Keep `w` in a one-element array.

**In Java:**

```java
static double reservoirSkipStart(long k, RandomSource source);
static float reservoirSkipStartF32(long k, RandomSource source);
```

### unitBall

**In plain words:** Fills `out` with a random point inside the unit ball. The length of `out` is the number of dimensions.

**In Java:**

```java
static void unitBall(double[] out, RandomSource source);
static void unitBall(float[] out, RandomSource source);
```

### unitSphere

**In plain words:** Fills `out` with a random point on the surface of the unit sphere. The length of `out` is the number of dimensions.

**In Java:**

```java
static void unitSphere(double[] out, RandomSource source);
static void unitSphere(float[] out, RandomSource source);
```

### vonMises

**In plain words:** Gives a random direction on a circle, as an angle in radians in (-pi, pi]. Most angles fall near `location`; a larger `concentration` keeps them closer.

**Inputs:**

- `location` (radians): the mean direction. Allowed: finite.
- `concentration` (no unit): how tight the angles are. Allowed: 0 to 1e15.

**Result:** An angle in radians in (-pi, pi].

**It fails when:** `location` is not finite, or `concentration` is below 0, not finite or above 1e15. `SamplingException` names the field `location` or `concentration`.

**In Java:**

```java
static double vonMises(double location, double concentration, RandomSource source);
static float vonMises(float location, float concentration, RandomSource source);
```

Example, with the SplitMix64 source of the quick start (seed 42):

```java
double angle = Sampling.vonMises(0.0, 2.0, source);
System.out.println("VonMises: " + String.format(java.util.Locale.ROOT, "%.6f", angle));
```

Output:

```text
VonMises: 0.642441
```

## Functions that Java cannot call this way

- `rm_sampling_error_kind`: Java gives the error kind as the enum `ErrorKind` and never gives a status code as a number.
- `rm_sampling_error_kind_name`: Java gives the name of the error kind with `ErrorKind.name()`; no status code reaches your program.
- `rm_sampling_latin_hypercube_centred`: this is a deprecated spelling of `latinHypercubeCentered`; use that method.
- `rm_sampling_latin_hypercube_centred_f32`: this is a deprecated spelling of `latinHypercubeCentered`; use that method with `float` arguments.

The batch functions `uniform_open_batch`, `stratified_batch` and `batch_kernel` are in the Rust library only.

Not in this language: uniform_open_batch, stratified_batch, batch_kernel

## Release notes

Newest first. The [full change list](https://github.com/ricemath/ricemath-sampling/blob/main/CHANGELOG.md) covers all languages.

### Java 0.1.2 (2026-12-22)

- First release of the Java package. Each function of the C library has a Java method, with a `double` form and a `float` form. Errors come as one exception class with the error kind.

## More

The source of this package is at [https://github.com/ricemath/ricemath-sampling/tree/main/java](https://github.com/ricemath/ricemath-sampling/tree/main/java).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-sampling/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-sampling/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
