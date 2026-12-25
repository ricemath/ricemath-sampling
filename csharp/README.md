# ricemath-sampling for C# and .NET

**Languages:** [Rust](https://github.com/ricemath/ricemath-sampling/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-sampling/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-sampling/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-sampling/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-sampling/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-sampling/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-sampling/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-sampling/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-sampling/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-sampling/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-sampling/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-sampling/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-sampling/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-sampling/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-sampling/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-sampling/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-sampling/blob/main/docs/pages/under-construction.md#vb) | [COBOL](https://github.com/ricemath/ricemath-sampling/blob/main/cobol/README.md)

This library makes random numbers for you. A computer cannot roll a die, so it needs a method to make numbers that look random. Many jobs need random numbers in a special pattern, for example the waiting time for a bus or the height of a random person. This library gives you each of those patterns.

This page is for people who write C#, F# or Visual Basic. You need no knowledge of Rust or C. The assembly is `RiceMath.Sampling` for `net10.0`. It has no other dependency. It calls the C library `ricemath_sampling_capi`.

## Install

When the package is on NuGet, this command installs it:

```sh
dotnet add package RiceMath.Sampling
```

The package is not on NuGet yet. Until then, build it from the source in a copy of this repository:

1. Build the C library: `cargo build --release -p ricemath-sampling-capi`. The library is in `target/release/`.
2. Build the project file: `dotnet build csharp/src/RiceMath.Sampling.csproj`.
3. In your project, run `dotnet add reference <path of the copy>/csharp/src/RiceMath.Sampling.csproj`.
4. Set the environment variable `RICEMATH_SAMPLING_LIB` to the C library file, for example `export RICEMATH_SAMPLING_LIB=<path of the copy>/target/release/libricemath_sampling_capi.so`.

The package has the C library inside it. You install no other file. It has these platforms:

| Platform | Folder in the package |
| --- | --- |
| Linux, x64 | `runtimes/linux-x64/native/` |
| Linux, arm64 | `runtimes/linux-arm64/native/` |
| macOS, x64 | `runtimes/osx-x64/native/` |
| macOS, arm64 | `runtimes/osx-arm64/native/` |
| Windows, x64 | `runtimes/win-x64/native/` |

Windows on arm64 (`win-arm64`) is not in the package, because the release workflows do not build the C library for it. On that platform, build the C library yourself and set `RICEMATH_SAMPLING_LIB`.

The package looks for the file of the C library (`libricemath_sampling_capi.so` on Linux, `libricemath_sampling_capi.dylib` on macOS, `ricemath_sampling_capi.dll` on Windows) in this order:

1. The file that the environment variable `RICEMATH_SAMPLING_LIB` names, for example `export RICEMATH_SAMPLING_LIB=/opt/lib/libricemath_sampling_capi.so`.
2. The library of the package, in `runtimes/<os>-<arch>/native/` next to your program.
3. The system library search.

When no step works, the error message names the variable `RICEMATH_SAMPLING_LIB` and the file name that it expects.

## Quick start

The library has no random generator of its own. You give it a random source: a function that returns 64 random bits. In C# it is a `NextU64` delegate with no arguments that returns a `ulong`. The example below uses a small generator. A method of the library can call your source many times. In real work, use a generator of good quality.

This program gets a bell-curve number, rolls a die and shows one error:

```csharp
using System;
using System.Globalization;
using RiceMath.Sampling;

// A small random source (SplitMix64), seeded with 42.
ulong state = 42;
ulong Next()
{
    state += 0x9e3779b97f4a7c15UL;
    ulong z = state;
    z = (z ^ (z >> 30)) * 0xbf58476d1ce4e5b9UL;
    z = (z ^ (z >> 27)) * 0x94d049bb133111ebUL;
    return z ^ (z >> 31);
}

double x = Sampling.Normal(10.0, 2.0, Next);
Console.WriteLine("Normal: " + x.ToString("F6", CultureInfo.InvariantCulture));
Console.WriteLine("Die: " + (Sampling.UniformBelow(6, Next) + 1));

try
{
    Sampling.Exponential(-1.0, Next);
}
catch (SamplingException e)
{
    Console.WriteLine($"Error: {e.Kind} in {e.Field}: {e.Reason}");
}
```

Output:

```text
Normal: 12.068091
Die: 1
Error: InvalidInput in rate: must be finite and positive
```

The same call in F#:

```fsharp
open System
open RiceMath.Sampling

let rng = Random(42)

let nextWord () : uint64 =
    let b = Array.zeroCreate<byte> 8
    rng.NextBytes b
    BitConverter.ToUInt64(b, 0)

let x = Sampling.Normal(10.0, 2.0, NextU64(nextWord))
printfn "Normal: %f" x
```

The same call in Visual Basic:

```vb
Imports System

Module Example
    Private ReadOnly Rng As New Random(42)

    Private Function NextWord() As ULong
        Dim b(7) As Byte
        Rng.NextBytes(b)
        Return BitConverter.ToUInt64(b, 0)
    End Function

    Sub Main()
        Dim x As Double = RiceMath.Sampling.Sampling.Normal(10.0, 2.0, AddressOf NextWord)
        Console.WriteLine("Normal: " & x.ToString("F6", Globalization.CultureInfo.InvariantCulture))
    End Sub
End Module
```

## Errors

A method that gets input that it cannot use throws `SamplingException`. The program does not stop: you can catch the exception and go on. Read it with these properties:

- `Kind` gives the error kind (the enum `ErrorKind`): `InvalidInput`, `NoValue`, `NoConvergence`, `NullPointer`, `Panic` or `UnknownError`.
- `Field` gives the name of the argument at fault, for example `rate`. `ArgumentIndex` gives its place (from 0), or null.
- `Reason` gives the reason in plain words.
- `Expected`, `Found`, `Index`, `ExpectedValue` and `FoundValue` give the numbers of the detail, for example the length that was expected and the length that was found. Each is null when the library gave none.

The library never gives you a status code as a number. The error example is the last part of the program above: `Sampling.Exponential(-1.0, Next)` throws an exception of kind `InvalidInput` with the field `rate`.

If your random source throws an exception, the library stops the call, drops its result and throws your exception again in your code. The exception does not cross the C call.

## Number types

A method with `double` arguments gives a `double`. The method with `float` arguments is the f32 form and gives a `float`. A literal such as `1.0` is a `double`; write `1.0f` for the `float` form. A method with no `float` argument has an `F32` name for the f32 form, for example `StandardNormalF32`. A slice is a `Span<T>` (output) or a `ReadOnlySpan<T>` (input). Pass an array or a part of an array. A method that gives a C struct returns a `readonly record struct`. A yes or no result is a `bool`.

Each call uses its own memory and frees it before it returns. Methods are safe to call from many threads when each thread uses its own random source.

## Functions

## Random numbers and shuffling

### UniformOpen

**In plain words:** Gives you one random number between 0 and 1, never 0 and never 1. Use it when you need a plain random fraction.

**Inputs:**

- `bits` (64 random bits, any value): the random bits to turn into a number.

**Result:** A number strictly between 0 and 1.

**It fails when:** It never fails.

**Method:** Turns the bits into a fraction with exact spacing.

**In C#:**

```csharp
static double UniformOpen(ulong bits);
static float UniformOpenF32(ulong bits);
```

All methods are static members of `RiceMath.Sampling.Sampling`. The `float` form is the f32 form.

### UniformFine

**In plain words:** Gives you one random number between 0 and 1, with fine detail near 0. Use it when very small values must also occur.

**Inputs:**

- `rng` (random source): gives 64 random bits each time you ask. You choose it. The library does not check its quality.

**Result:** A number above 0 and below 1. Very small values occur with the right chance.

**It fails when:** It never fails.

**Method:** Draws bits again to add detail, so tiny values keep their true chance.

**In C#:**

```csharp
static double UniformFine(NextU64 source);
static float UniformFineF32(NextU64 source);
```

All methods are static members of `RiceMath.Sampling.Sampling`. The `float` form is the f32 form.

### UniformBelow

**In plain words:** Gives you a random whole number from 0 up to, but not including, n. Use it to roll a die or to pick a random position in a list.

**Inputs:**

- `n` (a count, whole number): how many values to pick from. Allowed: 1 or more.
- `rng` (random source): gives 64 random bits each time you ask. You choose it. The library does not check its quality.

**Result:** A whole number from 0 to n minus 1. Each value has the same chance.

**It fails when:** `n` is 0. It also fails if the random source keeps giving bad bits (a source that repeats one value).

**Method:** Throws away bits that would favour some values, so the result has no bias.

**In C#:**

```csharp
static ulong UniformBelow(ulong n, NextU64 source);
```

All methods are static members of `RiceMath.Sampling.Sampling`. The `float` form is the f32 form.

### Shuffle

**In plain words:** Puts the items of a list in a random order. Use it to deal cards or to mix test data.

**Inputs:**

- `items` (a list that you own): the list to mix. Any length that fits in a 64-bit count.
- `rng` (random source): gives 64 random bits each time you ask. You choose it. The library does not check its quality.

**Result:** Nothing. The list is changed in place. Each order has the same chance.

**It fails when:** The list length does not fit in a 64-bit count, or the random source is bad.

**Method:** Fisher and Yates method: go through the list and swap each item with a random earlier place.

## Waiting times, lifetimes and heavy tails

**In C#:**

```csharp
static void ShuffleU64(Span<ulong> items, NextU64 source);
```

All methods are static members of `RiceMath.Sampling.Sampling`. The `float` form is the f32 form.

### Exponential

**In plain words:** Gives you a random waiting time between events that arrive at a steady average rate. Use it for the time until the next phone call or the next failure.

**Inputs:**

- `rate` (events per unit of time): how often events come. Allowed: finite and above 0.
- `rng` (random source): gives 64 random bits each time you ask. You choose it. The library does not check its quality.

**Result:** A time above 0. Its average is 1 divided by the rate.

**It fails when:** An input is outside its range, or the result is too large for the number type, or the random source is bad.

**Method:** Turns a uniform number into a time with the inverse of the cumulative chance.

**In C#:**

```csharp
static double Exponential(double rate, NextU64 source);
static float Exponential(float rate, NextU64 source);
```

All methods are static members of `RiceMath.Sampling.Sampling`. The `float` form is the f32 form.

### Weibull

**In plain words:** Gives you a random lifetime of a part that wears out or fails early. Use it to model how long a machine part lasts.

**Inputs:**

- `shape` (no unit): below 1 means early failures, above 1 means wear out. Allowed: finite and above 0.
- `scale` (same unit as the result): a typical lifetime. Allowed: finite and above 0.
- `rng` (random source): gives 64 random bits each time you ask. You choose it. The library does not check its quality.

**Result:** A lifetime above 0.

**It fails when:** An input is outside its range, or the result is too large for the number type, or the random source is bad.

**Method:** Turns a uniform number into a lifetime with the inverse of the cumulative chance.

**In C#:**

```csharp
static double Weibull(double shape, double scale, NextU64 source);
static float Weibull(float shape, float scale, NextU64 source);
```

All methods are static members of `RiceMath.Sampling.Sampling`. The `float` form is the f32 form.

### Gumbel

**In plain words:** Gives you a random value for the largest of many things, such as the highest flood in a year. Use it to model extremes.

**Inputs:**

- `location` (any unit): the most likely value. Allowed: any finite number.
- `scale` (same unit): the spread. Allowed: finite and above 0.
- `rng` (random source): gives 64 random bits each time you ask. You choose it. The library does not check its quality.

**Result:** Any finite number.

**It fails when:** An input is outside its range, or the result is too large for the number type, or the random source is bad.

**Method:** Turns a uniform number into a value with the inverse of the cumulative chance.

**In C#:**

```csharp
static double Gumbel(double location, double scale, NextU64 source);
static float Gumbel(float location, float scale, NextU64 source);
```

All methods are static members of `RiceMath.Sampling.Sampling`. The `float` form is the f32 form.

### Logistic

**In plain words:** Gives you a random value with a bell shape that has longer tails than the normal bell. Use it for noise with some far values.

**Inputs:**

- `location` (any unit): the centre. Allowed: any finite number.
- `scale` (same unit): the spread. Allowed: finite and above 0.
- `rng` (random source): gives 64 random bits each time you ask. You choose it. The library does not check its quality.

**Result:** Any finite number.

**It fails when:** An input is outside its range, or the result is too large for the number type, or the random source is bad.

**Method:** Turns a uniform number into a value with the inverse of the cumulative chance.

**In C#:**

```csharp
static double Logistic(double location, double scale, NextU64 source);
static float Logistic(float location, float scale, NextU64 source);
```

All methods are static members of `RiceMath.Sampling.Sampling`. The `float` form is the f32 form.

### Cauchy

**In plain words:** Gives you random values that are often near the centre but sometimes very far from it. Use it to test code against wild outliers.

**Inputs:**

- `location` (any unit): the centre. Allowed: any finite number.
- `scale` (same unit): the spread. Allowed: finite and above 0.
- `rng` (random source): gives 64 random bits each time you ask. You choose it. The library does not check its quality.

**Result:** Any finite number. The average of many results does not settle.

**It fails when:** An input is outside its range, or the result is too large for the number type, or the random source is bad.

**Method:** Turns a uniform number into a value with the inverse of the cumulative chance.

**In C#:**

```csharp
static double Cauchy(double location, double scale, NextU64 source);
static float Cauchy(float location, float scale, NextU64 source);
```

All methods are static members of `RiceMath.Sampling.Sampling`. The `float` form is the f32 form.

### Pareto

**In plain words:** Gives you a random size where small sizes are common and huge sizes are rare. Use it for income, city size or file size.

**Inputs:**

- `shape` (no unit): a higher value makes huge sizes rarer. Allowed: finite and above 0.
- `scale` (same unit as the result): the smallest possible size. Allowed: finite and above 0.
- `rng` (random source): gives 64 random bits each time you ask. You choose it. The library does not check its quality.

**Result:** A number at or above the scale.

**It fails when:** An input is outside its range, or the result is too large for the number type, or the random source is bad.

**Method:** Turns a uniform number into a size with the inverse of the cumulative chance.

## Normal (bell curve) numbers

**In C#:**

```csharp
static double Pareto(double shape, double scale, NextU64 source);
static float Pareto(float shape, float scale, NextU64 source);
```

All methods are static members of `RiceMath.Sampling.Sampling`. The `float` form is the f32 form.

### StandardNormal

**In plain words:** Gives you a random number from the bell curve with centre 0 and spread 1. Use it as noise or as a building block.

**Inputs:**

- `rng` (random source): gives 64 random bits each time you ask. You choose it. The library does not check its quality.

**Result:** A finite number. Most results are between -3 and 3.

**It fails when:** The random source is bad.

**Method:** Ziggurat method: cut the bell into 256 layers and pick a layer. A short exact step handles the far tail.

**In C#:**

```csharp
static double StandardNormal(NextU64 source);
static float StandardNormalF32(NextU64 source);
```

All methods are static members of `RiceMath.Sampling.Sampling`. The `float` form is the f32 form.

### Normal

**In plain words:** Gives you a random number from a bell curve with the centre and spread that you choose. Use it for heights, measurement errors or noise.

**Inputs:**

- `mean` (any unit): the centre. Allowed: any finite number.
- `standard_deviation` (same unit): the spread. Allowed: finite and 0 or more.
- `rng` (random source): gives 64 random bits each time you ask. You choose it. The library does not check its quality.

**Result:** A finite number.

**It fails when:** An input is outside its range, the result is too large, or the random source is bad.

**Method:** Draws a standard normal number, then multiplies by the spread and adds the centre.

**In C#:**

```csharp
static double Normal(double mean, double standardDeviation, NextU64 source);
static float Normal(float mean, float standardDeviation, NextU64 source);
```

All methods are static members of `RiceMath.Sampling.Sampling`. The `float` form is the f32 form.

### NormalTail

**In plain words:** Gives you a random number from the bell curve that is known to be above a limit. Use it to study rare, large values.

**Inputs:**

- `a` (same unit as the result, in standard deviations): the limit. Allowed: finite, from 0 to 2^32.

**Result:** A number at or above `a`.

**It fails when:** `a` is not finite, is below 0 or is above 2^32. Or the random source is bad.

**Method:** Rejection method: draw candidates from a simple shape and keep one with the right chance.

## Gamma family

**In C#:**

```csharp
static double NormalTail(double a, NextU64 source);
static float NormalTail(float a, NextU64 source);
```

All methods are static members of `RiceMath.Sampling.Sampling`. The `float` form is the f32 form.

### Gamma

**In plain words:** Gives you a random waiting time until several events have happened. Use it for the total time of a few steps.

**Inputs:**

- `shape` (no unit): how many events, can be a fraction. Allowed: finite and above 0.
- `scale` (unit of the result): the time for one event. Allowed: finite and above 0.
- `rng` (random source): gives 64 random bits each time you ask. You choose it. The library does not check its quality.

**Result:** A number above 0.

**It fails when:** An input is outside its range, the result is too large for the number type, or the random source is bad.

**Method:** Marsaglia and Tsang style rejection from a normal number and a uniform number.

**In C#:**

```csharp
static double Gamma(double shape, double scale, NextU64 source);
static float Gamma(float shape, float scale, NextU64 source);
```

All methods are static members of `RiceMath.Sampling.Sampling`. The `float` form is the f32 form.

### Beta

**In plain words:** Gives you a random fraction between 0 and 1. Use it to model a unknown rate, such as a click rate, with a prior belief.

**Inputs:**

- `a` (no unit): the first shape. Allowed: finite and above 0.
- `b` (no unit): the second shape. Allowed: finite and above 0.
- `rng` (random source): gives 64 random bits each time you ask. You choose it. The library does not check its quality.

**Result:** A number from 0 to 1.

**It fails when:** An input is outside its range, the result is too large for the number type, or the random source is bad.

**Method:** Draws two gamma numbers and divides the first by their sum.

**In C#:**

```csharp
static double Beta(double a, double b, NextU64 source);
static float Beta(float a, float b, NextU64 source);
```

All methods are static members of `RiceMath.Sampling.Sampling`. The `float` form is the f32 form.

### ChiSquared

**In plain words:** Gives you a random number that behaves like a sum of squared bell-curve numbers. Use it to test how large a spread is.

**Inputs:**

- `degrees_of_freedom` (a count, may be a fraction): how many squares. Allowed: finite and above 0.
- `rng` (random source): gives 64 random bits each time you ask. You choose it. The library does not check its quality.

**Result:** A number above 0.

**It fails when:** An input is outside its range, the result is too large for the number type, or the random source is bad.

**Method:** Draws a gamma number and doubles it.

**In C#:**

```csharp
static double ChiSquared(double degreesOfFreedom, NextU64 source);
static float ChiSquared(float degreesOfFreedom, NextU64 source);
```

All methods are static members of `RiceMath.Sampling.Sampling`. The `float` form is the f32 form.

### StudentT

**In plain words:** Gives you a random number from the t shape, a bell curve with heavy tails. Use it for small samples or for noise with outliers.

**Inputs:**

- `degrees_of_freedom` (a count, may be a fraction): a low value gives heavier tails. Allowed: finite and above 0.
- `rng` (random source): gives 64 random bits each time you ask. You choose it. The library does not check its quality.

**Result:** A finite number.

**It fails when:** An input is outside its range, the result is too large for the number type, or the random source is bad.

**Method:** Divides a normal number by the square root of a scaled chi-squared number.

## Yes or no trials and counts

**In C#:**

```csharp
static double StudentT(double degreesOfFreedom, NextU64 source);
static float StudentT(float degreesOfFreedom, NextU64 source);
```

All methods are static members of `RiceMath.Sampling.Sampling`. The `float` form is the f32 form.

### Bernoulli

**In plain words:** Gives you true or false, where true has the chance that you set. Use it for a coin flip or for a yes or no event.

**Inputs:**

- `p` (chance, no unit): the chance of true. Allowed: finite, from 0 to 1.
- `rng` (random source): gives 64 random bits each time you ask. You choose it. The library does not check its quality.

**Result:** true or false.

**It fails when:** `p` is not finite or is outside 0 to 1.

**Method:** Compares random bits with the exact binary value of `p`.

**In C#:**

```csharp
static bool Bernoulli(double p, NextU64 source);
static bool Bernoulli(float p, NextU64 source);
```

All methods are static members of `RiceMath.Sampling.Sampling`. The `float` form is the f32 form.

### BernoulliRatio

**In plain words:** Gives you true or false, where the chance is a fraction of two whole numbers. Use it when the chance is exact, such as 3 in 7.

**Inputs:**

- `numerator` (whole number): the top of the fraction. Allowed: 0 up to the denominator.
- `denominator` (whole number): the bottom. Allowed: 1 or more.
- `rng` (random source): gives 64 random bits each time you ask. You choose it. The library does not check its quality.

**Result:** true or false. The chance of true is exactly numerator divided by denominator.

**It fails when:** The denominator is 0, or the numerator is above the denominator.

**Method:** Picks a whole number below the denominator and tests if it is below the numerator.

**In C#:**

```csharp
static bool BernoulliRatio(ulong numerator, ulong denominator, NextU64 source);
```

All methods are static members of `RiceMath.Sampling.Sampling`. The `float` form is the f32 form.

### Geometric

**In plain words:** Gives you the number of failures before the first success. Use it to count how many tries you need.

**Inputs:**

- `p` (chance, no unit): the chance of success in one try. Allowed: finite, above 0, up to 1.
- `rng` (random source): gives 64 random bits each time you ask. You choose it. The library does not check its quality.

**Result:** A whole number, 0 or more.

**It fails when:** `p` is not finite, is 0 or is above 1. Or the random source is bad.

**Method:** Turns a uniform number into a count with the inverse of the cumulative chance.

## Weighted choice, subsets and streams

**In C#:**

```csharp
static ulong Geometric(double p, NextU64 source);
static ulong Geometric(float p, NextU64 source);
```

All methods are static members of `RiceMath.Sampling.Sampling`. The `float` form is the f32 form.

### AliasBuild

**In plain words:** Prepares a table so that you can pick items with unequal chances very fast. Use it once, then pick many times.

**Inputs:**

- `weights` (whole numbers, no unit): the weight of each item. Allowed: not empty, fewer than 2^32 items, sum from 1 to below 2^64.
- `threshold`, `alias`, `work` (lists that you own): space for the table. Each must have one place for each weight.

**Result:** The sum of the weights. The table is in `threshold` and `alias`.

**It fails when:** The weights are empty, too many, or have a sum of 0 or too large. Or a list has the wrong length.

**Method:** Walker and Vose alias method with whole numbers, so there is no rounding.

**In C#:**

```csharp
static ulong AliasBuild(ReadOnlySpan<ulong> weights, Span<ulong> threshold, Span<uint> alias, Span<uint> work);
```

All methods are static members of `RiceMath.Sampling.Sampling`. The `float` form is the f32 form.

### AliasSample

**In plain words:** Picks one item from a prepared table. An item with a higher weight comes more often. Use it for a loaded die or a lottery.

**Inputs:**

- `threshold` and `alias` (the table from `alias_build`): not empty, same length.
- `total` (whole number): the sum from `alias_build`. Allowed: 1 or more.
- `rng` (random source): gives 64 random bits each time you ask. You choose it. The library does not check its quality.

**Result:** The number of the chosen item, from 0.

**It fails when:** The table is empty, the lists differ in length, `total` is 0, or the table has a bad index. Or the random source is bad.

**Method:** Picks a random table place, then keeps it or takes its alias, with exact whole-number tests.

**In C#:**

```csharp
static ulong AliasSample(ReadOnlySpan<ulong> threshold, ReadOnlySpan<uint> alias, ulong total, NextU64 source);
```

All methods are static members of `RiceMath.Sampling.Sampling`. The `float` form is the f32 form.

### ChooseSorted

**In plain words:** Picks k different numbers from 0 up to n minus 1, in increasing order. Use it to choose a random sample without repeats.

**Inputs:**

- `n` (a count): the size of the population. Allowed: at least the length of `out`.
- `out` (a list that you own): its length is k, the count to pick.
- `rng` (random source): gives 64 random bits each time you ask. You choose it. The library does not check its quality.

**Result:** The list `out` holds k different numbers in increasing order.

**It fails when:** The length of `out` is above `n`, or the random source is bad.

**Method:** Floyd method: it gives each group of k the same chance.

**In C#:**

```csharp
static void ChooseSorted(ulong n, Span<ulong> result, NextU64 source);
```

All methods are static members of `RiceMath.Sampling.Sampling`. The `float` form is the f32 form.

### ReservoirOffer

**In plain words:** Keeps a fair random sample of a stream when you do not know how long the stream is. Call it once for each item.

**Inputs:**

- `items` (a list that you own): the sample. Allowed: not empty.
- `seen` (a count): how many items you offered before. Start at 0. Allowed: below the largest 64-bit number.
- `item` (a whole number): the new item.
- `rng` (random source): gives 64 random bits each time you ask. You choose it. The library does not check its quality.

**Result:** Nothing. `items` and `seen` change in place.

**It fails when:** `items` is empty, or `seen` is at the largest 64-bit number. Or the random source is bad.

**Method:** Algorithm R: fill the places first, then replace a random place with a falling chance.

**In C#:**

```csharp
static void ReservoirOffer(Span<ulong> items, ref ulong seen, ulong item, NextU64 source);
```

All methods are static members of `RiceMath.Sampling.Sampling`. The `float` form is the f32 form.

### WeightedReservoirOffer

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

**In C#:**

```csharp
static void WeightedReservoirOffer(Span<ulong> items, Span<double> keys, ref nuint len, ulong item, double weight, NextU64 source);
static void WeightedReservoirOffer(Span<ulong> items, Span<float> keys, ref nuint len, ulong item, float weight, NextU64 source);
```

All methods are static members of `RiceMath.Sampling.Sampling`. The `float` form is the f32 form.

### Stratified

**In plain words:** Splits the range 0 to 1 into equal parts and puts one random point in each part. Use it to cover a range evenly.

**Inputs:**

- `out` (a list that you own): its length is the number of parts. Allowed: from 1 to below 2^32.
- `rng` (random source): gives 64 random bits each time you ask. You choose it. The library does not check its quality.

**Result:** The list `out` holds one point in each part, in order: part 0 first.

**It fails when:** The length of `out` is 0 or 2^32 or more.

**Method:** Draws one random point in each part: point i is (i + U) / n for a random fraction U.

**In C#:**

```csharp
static void Stratified(Span<double> result, NextU64 source);
static void Stratified(Span<float> result, NextU64 source);
```

All methods are static members of `RiceMath.Sampling.Sampling`. The `float` form is the f32 form.

### LatinHypercube

**In plain words:** Makes random points in several dimensions so that each dimension is covered evenly. Use it to plan computer experiments.

**Inputs:**

- `n` (a count): the number of points. Allowed: from 1 to below 2^32.
- `out` (a list that you own): the points. Its length is a multiple of `n`, at least `n`.
- `perm` (a list that you own): work space with `n` places.
- `rng` (random source): gives 64 random bits each time you ask. You choose it. The library does not check its quality.

**Result:** The list `out` holds the points. Each dimension has one point in each of `n` equal parts.

**It fails when:** `n` is outside its range, `out` has the wrong length, or `perm` is not of length `n`.

**Method:** Mixes the order of the parts in each dimension and draws a random point inside each part.

**In C#:**

```csharp
static void LatinHypercube(ulong n, Span<double> result, Span<uint> perm, NextU64 source);
static void LatinHypercube(ulong n, Span<float> result, Span<uint> perm, NextU64 source);
```

All methods are static members of `RiceMath.Sampling.Sampling`. The `float` form is the f32 form.


## More functions

These functions are in the C# package and in the C library. They have no page in the other languages yet.

### AliasBuildFloat

**In plain words:** Builds an alias table from `double` or `float` weights in one call. It returns the total of the scaled weights.

**In C#:**

```csharp
static ulong AliasBuildFloat(ReadOnlySpan<double> weights, Span<ulong> scaled, Span<ulong> threshold, Span<uint> alias, Span<uint> work);
static ulong AliasBuildFloat(ReadOnlySpan<float> weights, Span<ulong> scaled, Span<ulong> threshold, Span<uint> alias, Span<uint> work);
```

All methods are static members of `RiceMath.Sampling.Sampling`. The `float` form is the f32 form.

### AliasWeightsFromFloat

**In plain words:** Turns weights of type `double` or `float` into whole-number weights in `scaled`, for the alias table. It returns the number of weights that were rounded to 0.

**In C#:**

```csharp
static uint AliasWeightsFromFloat(ReadOnlySpan<double> weights, Span<ulong> scaled);
static uint AliasWeightsFromFloat(ReadOnlySpan<float> weights, Span<ulong> scaled);
```

All methods are static members of `RiceMath.Sampling.Sampling`. The `float` form is the f32 form.

### Binomial

**In plain words:** Gives a whole number: how many of `n` tries succeed when each succeeds with chance `p`.

**In C#:**

```csharp
static ulong Binomial(ulong n, double p, NextU64 source);
static ulong Binomial(ulong n, float p, NextU64 source);
```

All methods are static members of `RiceMath.Sampling.Sampling`. The `float` form is the f32 form.

### CholeskyLower

**In plain words:** Turns a covariance matrix (the spread and the links between values) into its lower triangular factor. You need it for `multivariateNormal`. It fails when the matrix is not positive definite.

**In C#:**

```csharp
static void CholeskyLower(ReadOnlySpan<double> covariance, ulong n, Span<double> lower);
static void CholeskyLower(ReadOnlySpan<float> covariance, ulong n, Span<float> lower);
```

All methods are static members of `RiceMath.Sampling.Sampling`. The `float` form is the f32 form.

### Dirichlet

**In plain words:** Fills `out` with positive numbers that add up to 1, drawn with the weights `alpha`. Use it for random shares.

**In C#:**

```csharp
static void Dirichlet(ReadOnlySpan<double> alpha, Span<double> result, NextU64 source);
static void Dirichlet(ReadOnlySpan<float> alpha, Span<float> result, NextU64 source);
```

All methods are static members of `RiceMath.Sampling.Sampling`. The `float` form is the f32 form.

### FisherF

**In plain words:** Gives one number of the F pattern with `d1` and `d2` degrees of freedom.

**In C#:**

```csharp
static double FisherF(double d1, double d2, NextU64 source);
static float FisherF(float d1, float d2, NextU64 source);
```

All methods are static members of `RiceMath.Sampling.Sampling`. The `float` form is the f32 form.

### Hypergeometric

**In plain words:** Gives a whole number: how many successes you get when you draw without return from a population.

**In C#:**

```csharp
static ulong Hypergeometric(ulong population, ulong successes, ulong draws, NextU64 source);
```

All methods are static members of `RiceMath.Sampling.Sampling`. The `float` form is the f32 form.

### JitteredGrid

**In plain words:** Fills `out` with points of a grid with `k` cells on each of `d` sides, one random point in each cell.

**In C#:**

```csharp
static void JitteredGrid(uint k, ulong d, Span<double> result, NextU64 source);
static void JitteredGrid(uint k, ulong d, Span<float> result, NextU64 source);
```

All methods are static members of `RiceMath.Sampling.Sampling`. The `float` form is the f32 form.

### LatinHypercubeCentered

**In plain words:** Like `latinHypercube`, but each point is at the centre of its cell.

**In C#:**

```csharp
static void LatinHypercubeCentered(ulong n, Span<double> result, Span<uint> perm, NextU64 source);
static void LatinHypercubeCentered(ulong n, Span<float> result, Span<uint> perm, NextU64 source);
```

All methods are static members of `RiceMath.Sampling.Sampling`. The `float` form is the f32 form.

### Multinomial

**In plain words:** Splits `n` tries over several outcomes with the chances `weights`. `out` receives the count of each outcome.

**In C#:**

```csharp
static void Multinomial(ulong n, ReadOnlySpan<double> weights, Span<ulong> result, NextU64 source);
static void Multinomial(ulong n, ReadOnlySpan<float> weights, Span<ulong> result, NextU64 source);
```

All methods are static members of `RiceMath.Sampling.Sampling`. The `float` form is the f32 form.

### MultivariateNormal

**In plain words:** Fills `out` with one random point from a bell curve in many dimensions, with the given mean and the lower factor of `choleskyLower`.

**In C#:**

```csharp
static void MultivariateNormal(ReadOnlySpan<double> mean, ReadOnlySpan<double> lower, Span<double> result, NextU64 source);
static void MultivariateNormal(ReadOnlySpan<float> mean, ReadOnlySpan<float> lower, Span<float> result, NextU64 source);
```

All methods are static members of `RiceMath.Sampling.Sampling`. The `float` form is the f32 form.

### NormalBetween

**In plain words:** Gives a bell-curve number with your mean and standard deviation that lies between a lower and an upper limit.

**In C#:**

```csharp
static double NormalBetween(double mean, double stdDev, double lower, double upper, NextU64 source);
static float NormalBetween(float mean, float stdDev, float lower, float upper, NextU64 source);
```

All methods are static members of `RiceMath.Sampling.Sampling`. The `float` form is the f32 form.

### NormalTruncated

**In plain words:** Gives a bell-curve number that lies between a lower and an upper limit (a standard normal cut at both ends).

**In C#:**

```csharp
static double NormalTruncated(double lower, double upper, NextU64 source);
static float NormalTruncated(float lower, float upper, NextU64 source);
```

All methods are static members of `RiceMath.Sampling.Sampling`. The `float` form is the f32 form.

### Poisson

**In plain words:** Gives a whole number: how many events happen in one period when `mean` events are usual.

**In C#:**

```csharp
static ulong Poisson(double mean, NextU64 source);
static ulong Poisson(float mean, NextU64 source);
```

All methods are static members of `RiceMath.Sampling.Sampling`. The `float` form is the f32 form.

### ReservoirSkipNext

**In plain words:** Gives the number of items to skip and the slot to replace, and changes `w`. The array `w` has one element.

**In C#:**

```csharp
static ReservoirSkip ReservoirSkipNext(ulong k, ref double w, NextU64 source);
static ReservoirSkip ReservoirSkipNext(ulong k, ref float w, NextU64 source);
```

All methods are static members of `RiceMath.Sampling.Sampling`. The `float` form is the f32 form.

### ReservoirSkipStart

**In plain words:** Starts the fast stream sampler (Algorithm L) and gives its first state `w`. Keep `w` in a one-element array.

**In C#:**

```csharp
static double ReservoirSkipStart(ulong k, NextU64 source);
static float ReservoirSkipStartF32(ulong k, NextU64 source);
```

All methods are static members of `RiceMath.Sampling.Sampling`. The `float` form is the f32 form.

### UnitBall

**In plain words:** Fills `out` with a random point inside the unit ball. The length of `out` is the number of dimensions.

**In C#:**

```csharp
static void UnitBall(Span<double> result, NextU64 source);
static void UnitBall(Span<float> result, NextU64 source);
```

All methods are static members of `RiceMath.Sampling.Sampling`. The `float` form is the f32 form.

### UnitSphere

**In plain words:** Fills `out` with a random point on the surface of the unit sphere. The length of `out` is the number of dimensions.

**In C#:**

```csharp
static void UnitSphere(Span<double> result, NextU64 source);
static void UnitSphere(Span<float> result, NextU64 source);
```

All methods are static members of `RiceMath.Sampling.Sampling`. The `float` form is the f32 form.

### VonMises

**In plain words:** Gives a random direction on a circle, as an angle in radians in (-pi, pi]. Most angles fall near `location`; a larger `concentration` keeps them closer. `location` is in radians and must be finite. `concentration` has no unit, must be 0 or more, and must be at most 1e15. A bad input throws `SamplingException` with the field name `location` or `concentration`.

**In C#:**

```csharp
static double VonMises(double location, double concentration, NextU64 source);
static float VonMises(float location, float concentration, NextU64 source);
```

All methods are static members of `RiceMath.Sampling.Sampling`. The `float` form is the f32 form. The call is plain: no setup is needed.

Example, with the SplitMix64 source of the quick start (seed 42):

```csharp
double angle = Sampling.VonMises(0.0, 2.0, Next);
Console.WriteLine("VonMises: " + angle.ToString("F6", CultureInfo.InvariantCulture));
```

Output:

```text
VonMises: 0.642441
```

## Functions that C# cannot call this way

- `rm_sampling_error_kind`: C# gives the error kind as the enum `ErrorKind` and never gives a status code as a number.
- `rm_sampling_error_kind_name`: C# gives the error kind with the enum `ErrorKind`; no status code reaches your program.
- `rm_sampling_version`: C# gives the version as the property `Sampling.Version`, not as a method.

The batch functions `uniform_open_batch`, `stratified_batch` and `batch_kernel` are in the Rust library only.

Not in this language: uniform_open_batch, stratified_batch, batch_kernel

## Release notes

Newest first. The [full change list](https://github.com/ricemath/ricemath-sampling/blob/main/CHANGELOG.md) covers all languages.

### C# 0.1.2 (2026-12-23)

- First release of the C# package. Each function of the C library has a C# method, with a `double` form and a `float` form. Errors come as one exception class with the error kind. There are examples for F# and Visual Basic.

## More

The source of this package is at [https://github.com/ricemath/ricemath-sampling/tree/main/csharp](https://github.com/ricemath/ricemath-sampling/tree/main/csharp).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-sampling/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-sampling/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
