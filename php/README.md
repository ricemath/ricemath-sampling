# ricemath-sampling for PHP

**Languages:** [Rust](https://github.com/ricemath/ricemath-sampling/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-sampling/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-sampling/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-sampling/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-sampling/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-sampling/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-sampling/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-sampling/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-sampling/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-sampling/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-sampling/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-sampling/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-sampling/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-sampling/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-sampling/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-sampling/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-sampling/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-sampling/blob/main/cobol/README.md)

This library makes random numbers for you. A computer cannot roll a die, so it needs a method to make numbers that look random. Many jobs need random numbers in a special pattern, for example the waiting time for a bus or the height of a random person. This library gives you each of those patterns.

This page is for people who write PHP. You need no knowledge of Rust or C. The package is `ricemath/sampling`, in the namespace `RiceMath\Sampling`. It needs PHP 8.2 or later with the `ffi` extension, and it has no other package. It calls the C library of this project.

## Install

1. Copy the folder `php/` of this project to your own project, for example to `libs/ricemath-sampling/`.
2. Build the C library with cargo: `cargo build --release -p ricemath-sampling-capi`. This makes `target/release/libricemath_sampling_capi.so` (`.dylib` on macOS, `ricemath_sampling_capi.dll` on Windows).
3. Put the library file in the folder `php/lib/` of the copy, or set the variable `RICEMATH_SAMPLING_LIB` to the full path of the file. The package looks in this order: the variable `RICEMATH_SAMPLING_LIB`, the folder `php/lib/`, then the search of your system. When it finds nothing, it throws an exception that names each place that it tried.
4. Tell Composer about the folder with a path repository in the `composer.json` of your project, then ask for the package:

```json
{
    "repositories": [
        { "type": "path", "url": "libs/ricemath-sampling" }
    ],
    "require": {
        "ricemath/sampling": "*"
    }
}
```

Then run `composer update`. Without Composer, use `require 'libs/ricemath-sampling/src/autoload.php';`.

### The setting `ffi.enable`

PHP lets a program load a C library only when the setting `ffi.enable` allows it. The default is `preload`: FFI works in the command line, but a web server (PHP-FPM or Apache) may use FFI only from a preloaded file. You have two choices:

- Set `ffi.enable=1` in `php.ini` for a program that you trust. A web request can then call FFI.
- Keep `ffi.enable=preload`, set `opcache.preload` to a file that you write, and load the package from this file with `require`. Preloading loads the files `src/*.php` one time when the server starts. Restart the server after each change of the package.

## Quick start

The library has no random generator of its own. You give it a random source: a function that returns 64 random bits as a PHP integer (any integer, also a negative one). The example below uses a small generator. A method of the library can call your source many times. When your source throws an exception, the method stops using it and throws the same exception again in your program.

This program gets three results and one error:

```php
<?php

declare(strict_types=1);

require __DIR__ . '/vendor/autoload.php';

use RiceMath\Sampling\Sampling;
use RiceMath\Sampling\SamplingException;

// A small random source (xorshift64). In real work, use a generator of good quality.
$state = 88172645463325252;
$source = function () use (&$state): int {
    $state ^= $state << 13;
    $state ^= ($state >> 7) & 0x01FFFFFFFFFFFFFF;
    $state ^= $state << 17;
    return $state;
};

echo 'normal: ', Sampling::normal(10.0, 2.0, $source), "\n";
echo 'exponential: ', Sampling::exponential(0.5, $source), "\n";
$items = [0, 1, 2, 3, 4, 5];
Sampling::shuffleU64($items, $source);
echo 'shuffled: ', implode(', ', $items), "\n";
try {
    Sampling::exponential(-1.0, $source);
} catch (SamplingException $e) {
    echo 'error: ', $e->kind->name, ' in ', $e->field(), ': ', $e->reason(), "\n";
}
```

It prints:

```text
normal: 8.8511989219534
exponential: 0.25151849440599
shuffled: 0, 3, 5, 1, 4, 2
error: InvalidInput in rate: must be finite and positive
```

## Errors

Each method that fails throws `RiceMath\Sampling\SamplingException`. It is the only exception of the package. Read it like this:

- `$e->kind` is an `ErrorKind`: `InvalidInput`, `NoValue`, `NoConvergence`, `NullPointer`, `Panic`, `UnknownError`, or `Library` when the C library cannot be loaded.
- `$e->field()` gives the name of the argument at fault, for example `rate`. `$e->detail->argumentIndex()` gives its place (from 0), or -1.
- `$e->reason()` gives the reason in plain words.
- `$e->detail` is a read-only `ErrorDetail` with the fields `code`, `field`, `reason`, `expected`, `found`, `index`, `expectedValue` and `foundValue`. A field that the library did not set is `null`.

When your random source throws an exception, you get that exception, not a `SamplingException`.

## Results with a standard deviation

The functions of this version give one number, a list or a yes or no. None of them gives a result with a standard deviation and a note, so there is no such result to read.

## Number types

PHP has one kind of float. A method with the name of a function gives the `double` result of the C library. The method with the end `F32` calls the `float` form of the C library: it rounds the inputs and the result to 32 bits, and it still returns a PHP float. A whole number is a PHP integer of 64 bits with a sign. A value above 2^63 - 1 shows as a negative integer with the same bits; print it with `sprintf('%u', $n)`. A list that the library fills (`array &$out`) must have the size that you want before the call; the method fills it in place. Call a method with `declare(strict_types=1);` for the clearest errors.

## Functions

The table has one line for each function. A line with `F32` covers the `double` and the `float` form. The sections after the table use the words of the main function page.

<!-- php-functions:begin -->

| PHP method (the `float` form ends with `F32`) | Inputs, with units | Result |
| --- | --- | --- |
| `standardNormal`, `standardNormalF32` | `out` (a number or a list, no unit) | A finite number. Most results are between -3 and 3. |
| `normal`, `normalF32` | `mean` (any unit), `standard_deviation` (same unit) | A finite number. |
| `normalTail`, `normalTailF32` | `a` (same unit as the result, in standard deviations) | A number at or above `a`. |
| `vonMises`, `vonMisesF32` | `location` (a number or a list, no unit), `concentration` (a number or a list, no unit), `out` (a number or a list, no unit) | An angle in radians, in `(-pi, pi]`. For a large concentration `k` the variance of the angle is about `1/k`. |
| `exponential`, `exponentialF32` | `rate` (events per unit of time) | A time above 0. Its average is 1 divided by the rate. |
| `weibull`, `weibullF32` | `shape` (no unit), `scale` (same unit as the result) | A lifetime above 0. |
| `gumbel`, `gumbelF32` | `location` (any unit), `scale` (same unit) | Any finite number. |
| `logistic`, `logisticF32` | `location` (any unit), `scale` (same unit) | Any finite number. |
| `cauchy`, `cauchyF32` | `location` (any unit), `scale` (same unit) | Any finite number. The average of many results does not settle. |
| `pareto`, `paretoF32` | `shape` (no unit), `scale` (same unit as the result) | A number at or above the scale. |
| `gamma`, `gammaF32` | `shape` (no unit), `scale` (unit of the result) | A number above 0. |
| `beta`, `betaF32` | `a` (no unit), `b` (no unit) | A number from 0 to 1. |
| `chiSquared`, `chiSquaredF32` | `degrees_of_freedom` (a count, may be a fraction) | A number above 0. |
| `studentT`, `studentTF32` | `degrees_of_freedom` (a count, may be a fraction) | A finite number. |
| `uniformFine`, `uniformFineF32` | `out` (a number or a list, no unit) | A number above 0 and below 1. Very small values occur with the right chance. |
| `uniformOpen`, `uniformOpenF32` | `bits` (64 random bits, any value) | A number strictly between 0 and 1. |
| `bernoulli`, `bernoulliF32` | `p` (chance, no unit) | true or false. |
| `geometric`, `geometricF32` | `p` (chance, no unit) | A whole number, 0 or more. |
| `bernoulliRatio` | `numerator` (whole number), `denominator` (whole number) | true or false. The chance of true is exactly numerator divided by denominator. |
| `uniformBelow` | `n` (a count, whole number) | A whole number from 0 to n minus 1. Each value has the same chance. |
| `shuffleU64` | `items` (a number or a list, no unit) | a number, or a list that you give filled in place (no unit) |
| `chooseSorted` | `n` (a count), `out` (a list that you own) | The list `out` holds k different numbers in increasing order. |
| `reservoirOffer` | `items` (a list that you own), `seen` (a count), `item` (a whole number) | Nothing. `items` and `seen` change in place. |
| `weightedReservoirOffer`, `weightedReservoirOfferF32` | `items` (a list that you own), `keys` (a list that you own), `len` (a count), `item` (a whole number), `weight` (no unit) | Nothing. The lists and `len` change in place. |
| `aliasBuild` | `weights` (whole numbers, no unit) | The sum of the weights. The table is in `threshold` and `alias`. |
| `aliasSample` | `total` (whole number) | The number of the chosen item, from 0. |
| `stratified`, `stratifiedF32` | `out` (a list that you own) | The list `out` holds one point in each part, in order: part 0 first. |
| `latinHypercube`, `latinHypercubeF32` | `n` (a count), `out` (a list that you own), `perm` (a list that you own) | The list `out` holds the points. Each dimension has one point in each of `n` equal parts. |
| `normalTruncated`, `normalTruncatedF32` | `lower` (a number or a list, no unit), `upper` (a number or a list, no unit), `out` (a number or a list, no unit) | a number, or a list that you give filled in place (no unit) |
| `normalBetween`, `normalBetweenF32` | `mean` (a number or a list, no unit), `std_dev` (a number or a list, no unit), `lower` (a number or a list, no unit), `upper` (a number or a list, no unit), `out` (a number or a list, no unit) | a number, or a list that you give filled in place (no unit) |
| `aliasWeightsFromFloat`, `aliasWeightsFromFloatF32` | `weights` (a number or a list, no unit), `scaled` (a number or a list, no unit), `out` (a number or a list, no unit) | a number, or a list that you give filled in place (no unit) |
| `aliasBuildFloat`, `aliasBuildFloatF32` | `weights` (a number or a list, no unit), `scaled` (a number or a list, no unit), `threshold` (a number or a list, no unit), `alias` (a number or a list, no unit), `work` (a number or a list, no unit), `out` (a number or a list, no unit) | a number, or a list that you give filled in place (no unit) |
| `choleskyLower`, `choleskyLowerF32` | `covariance` (unit squared), `n` (no unit) | The factor `L` with `L L^T = covariance`, in the unit of the deviation. The part above the diagonal is 0. |
| `multivariateNormal`, `multivariateNormalF32` | `mean` (any unit), `lower` (unit of the deviation) | `mean + L z`, in the unit of `mean`. |
| `unitSphere`, `unitSphereF32` | `out` (a number or a list, no unit) | Numbers without a unit; their squares add up to 1. |
| `unitBall`, `unitBallF32` | `out` (a number or a list, no unit) | Numbers without a unit; their squares add up to 1 or less. |
| `fisherF`, `fisherFF32` | `d1` (a number or a list, no unit), `d2` (a number or a list, no unit), `out` (a number or a list, no unit) | a number, or a list that you give filled in place (no unit) |
| `dirichlet`, `dirichletF32` | `alpha` (a number or a list, no unit), `out` (a number or a list, no unit) | a number, or a list that you give filled in place (no unit) |
| `poisson`, `poissonF32` | `mean` (a number or a list, no unit), `out` (a number or a list, no unit) | a number, or a list that you give filled in place (no unit) |
| `binomial`, `binomialF32` | `n` (a number or a list, no unit), `p` (a number or a list, no unit), `out` (a number or a list, no unit) | a number, or a list that you give filled in place (no unit) |
| `multinomial`, `multinomialF32` | `n` (a number or a list, no unit), `weights` (a number or a list, no unit), `out` (a number or a list, no unit) | a number, or a list that you give filled in place (no unit) |
| `latinHypercubeCentered`, `latinHypercubeCenteredF32` | `n` (a number or a list, no unit), `out` (a number or a list, no unit), `perm` (a number or a list, no unit) | a number, or a list that you give filled in place (no unit) |
| `latinHypercubeCentred`, `latinHypercubeCentredF32` | `n` (a number or a list, no unit), `out` (a number or a list, no unit), `perm` (a number or a list, no unit) | a number, or a list that you give filled in place (no unit) |
| `jitteredGrid`, `jitteredGridF32` | `k` (a number or a list, no unit), `d` (a number or a list, no unit), `out` (a number or a list, no unit) | a number, or a list that you give filled in place (no unit) |
| `reservoirSkipStart`, `reservoirSkipStartF32` | `k` (a number or a list, no unit), `out` (a number or a list, no unit) | a number, or a list that you give filled in place (no unit) |
| `reservoirSkipNext`, `reservoirSkipNextF32` | `k` (a number or a list, no unit), `w` (a number or a list, no unit), `out` (a number or a list, no unit), `slot` (a number or a list, no unit) | a number, or a list that you give filled in place (no unit) |
| `hypergeometric` | `population` (a number or a list, no unit), `successes` (a number or a list, no unit), `draws` (a number or a list, no unit), `out` (a number or a list, no unit) | a number, or a list that you give filled in place (no unit) |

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

Not in this language: shuffle

<!-- php-functions:end -->

## Release notes

No release yet.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-sampling/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-sampling/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
