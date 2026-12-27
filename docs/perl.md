# Math::RiceMath::Sampling, for Perl

**Languages:** [Rust](https://github.com/ricemath/ricemath-sampling/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-sampling/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-sampling/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-sampling/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-sampling/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-sampling/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-sampling/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-sampling/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-sampling/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-sampling/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-sampling/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-sampling/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-sampling/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-sampling/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-sampling/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-sampling/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-sampling/blob/main/docs/pages/under-construction.md#vb) | [COBOL](https://github.com/ricemath/ricemath-sampling/blob/main/cobol/README.md)

This library makes random numbers for you. A computer cannot roll a die, so it needs a method to make numbers that look random. Many jobs need random numbers in a special pattern, for example the waiting time for a bus or the height of a random person. This library gives you each of those patterns. People use it for games, simulations, tests and experiments. For example, you can make 1,000 random heights of adults to test a program. The numbers are exact, and the library never fails without telling you.

`Math::RiceMath::Sampling` is the Perl version of the library. It calls the C library of this repository with FFI::Platypus (a module that calls C functions). It has no sampling formulas of its own and gives no random generator.

### Words to know

- **Random source:** the part that gives raw random bits. You supply it. The library turns the bits into useful numbers.
- **Bit:** one yes or no value. A computer stores numbers as bits.
- **Distribution:** the pattern of how often each value comes. For example, most people are of middle height.
- **Normal distribution (bell curve):** a pattern where values near the centre are common and far values are rare.
- **Mean:** the centre value of a pattern.
- **Standard deviation:** how far values are from the centre, on average.
- **Tail:** the far ends of a pattern, where rare values are.
- **Inversion:** a method that turns a plain random fraction into a value of a chosen pattern.
- **Rejection method:** a method that makes candidates and throws away the wrong ones.
- **Ziggurat:** a fast method for bell-curve numbers. It cuts the bell into layers.
- **Alias table:** a prepared table for fast picks with unequal chances.
- **Reservoir:** a small list that keeps a fair sample of a stream.
- **Stream:** items that come one at a time, with unknown total.
- **Latin hypercube:** a set of points that covers each dimension evenly.
- **In place:** the function changes your list and does not make a new one.
- **Degrees of freedom:** a number that sets the shape of a chi-squared or t pattern.

## Install

Install the Perl module from CPAN with `cpanm`. The module is on MetaCPAN: [Math::RiceMath::Sampling](https://metacpan.org/pod/Math::RiceMath::Sampling).

```sh
cpanm Math::RiceMath::Sampling
```

The module needs the C library `ricemath-sampling-capi`. Download a prebuilt library from the [GitHub releases page](https://github.com/ricemath/ricemath-sampling/releases) for your platform. Set `RICEMATH_SAMPLING_LIB` to its absolute path, or install the library in a system library directory. Then run `cpanm Math::RiceMath::Sampling`.

- set the environment variable `RICEMATH_SAMPLING_LIB` to the absolute path of the library, or
- install the library in a system library directory.

The loader reads `RICEMATH_SAMPLING_LIB` first. Then it looks in the system library path.

To build the module from source, follow the steps below.

- Perl 5.20 or later, with 64-bit unsigned integers.
- FFI::Platypus 2.00 or later. It is the only runtime dependency outside the Perl standard library.
- A Rust toolchain, to build the C library. Linux (`.so`) and macOS (`.dylib`) are supported. The architecture of the library must match the Perl process.

```sh
git clone https://github.com/ricemath/ricemath-sampling.git
cd ricemath-sampling
cargo build --release -p ricemath-sampling-capi
perl -I perl/lib perl/examples/example.pl
```

The loader tries the environment variable `RICEMATH_SAMPLING_LIB` first. Then it tries `target/release/libricemath_sampling_capi.so` (`.dylib` on macOS). Set the variable to the absolute path of the library to choose another one.

Import line: `use Math::RiceMath::Sampling qw(normal);`. The module exports nothing by default.

## Quick start

This program gets five results, then catches an error. It uses fixed words so that the output repeats. In your programs, use a source of independent uniform 64-bit words.

```perl
use feature 'say';
package main;

use 5.020;
use strict;
use warnings;
use Carp qw(croak);

# Load at runtime so a syntax check needs no FFI dependency or shared library.
require Math::RiceMath::Sampling;
Math::RiceMath::Sampling->import(qw(uniform_open exponential normal bernoulli stratified));

# Fixed words make this example repeatable; use a uniform random-bit source in applications.
my $rng = sub { return 1 << 63 };
printf "uniform: %.6f\n",     uniform_open( 1 << 63 );
printf "exponential: %.6f\n", exponential( 2, $rng );
printf "normal: %.6f\n",      normal( 10, 2, $rng );
printf "bernoulli: %d\n",     bernoulli( 0.25, $rng );
my @strata = (0) x 4;
stratified( \@strata, $rng );
printf "stratified: %s\n", join q{ }, map { sprintf '%.6f', $_ } @strata;

my $success = eval { exponential( -1, $rng ); 1 };
if ( !$success ) {
    my $error = $@;
    croak $error if !ref $error || !$error->isa('Math::RiceMath::Sampling::Error::InvalidInput');
    printf "error: %s (%s)\n", $error->kind_name, $error->field;
}

1;
```

<!-- expected output of perl/examples/example.pl -->

```text
uniform: 0.500000
exponential: 0.490415
normal: 13.910758
bernoulli: 0
stratified: 0.125000 0.375000 0.625000 0.875000
error: invalid_input (rate)
```

## Functions

Click a name to read its section.

| Name | Use |
|---|---|
| [`uniform_open`](#uniform_open), [`uniform_fine`](#uniform_fine), [`uniform_below`](#uniform_below), [`shuffle`](#shuffle) | Random numbers and shuffling. |
| [`exponential`](#exponential), [`weibull`](#weibull), [`gumbel`](#gumbel), [`logistic`](#logistic), [`cauchy`](#cauchy), [`pareto`](#pareto) | Waiting times, lifetimes and heavy tails. |
| [`standard_normal`](#standard_normal), [`normal`](#normal), [`normal_tail`](#normal_tail) | Normal (bell curve) numbers. |
| [`von_mises`](#von_mises) | Directions on a circle. |
| [`gamma`](#gamma), [`beta`](#beta), [`chi_squared`](#chi_squared), [`student_t`](#student_t) | Gamma family. |
| [`bernoulli`](#bernoulli), [`bernoulli_ratio`](#bernoulli_ratio), [`geometric`](#geometric) | Yes or no trials and counts. |
| [`alias_build`](#alias_build), [`alias_sample`](#alias_sample), [`choose_sorted`](#choose_sorted), [`reservoir_offer`](#reservoir_offer), [`weighted_reservoir_offer`](#weighted_reservoir_offer) | Weighted choice, subsets and streams. |
| [`stratified`](#stratified), [`latin_hypercube`](#latin_hypercube) | Space-filling sample points. |

Each example below sets `$rng` to an array reference of fixed words, so that the output repeats. In your programs, use a code reference that gives independent uniform 64-bit words.

### `uniform_open`

- **In plain words:** Gives you one random number between 0 and 1, never 0 and never 1. Use it when you need a plain random fraction.
- **Call:** `my $result = uniform_open( $bits );` (module `Math::RiceMath::Sampling`; load it with `use Math::RiceMath::Sampling qw(uniform_open);`)
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `bits` | integer | 64 random bits, any value | the random bits to turn into a number. | none |

- **Result:** A Perl number. A number strictly between 0 and 1. Single precision: `uniform_open_f32` takes the same arguments and rounds to `f32`.
- **Errors:** None. The function does not throw.
- **Example:**

```perl
use feature 'say';
use Math::RiceMath::Sampling qw(uniform_open);

printf "%.6g\n", uniform_open( 1 << 63 );
```

```text
0.5
```

- **Method:** Turns the bits into a fraction with exact spacing.

### `uniform_fine`

- **In plain words:** Gives you one random number between 0 and 1, with fine detail near 0. Use it when very small values must also occur.
- **Call:** `my $result = uniform_fine( $rng );` (module `Math::RiceMath::Sampling`; load it with `use Math::RiceMath::Sampling qw(uniform_fine);`)
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `rng` | code ref or array ref of 64-bit words | random source | gives 64 random bits each time you ask. You choose it. The library does not check its quality. | none |

- **Result:** A Perl number. A number above 0 and below 1. Very small values occur with the right chance. Single precision: `uniform_fine_f32` takes the same arguments and rounds to `f32`.
- **Errors:** None. The function does not throw.
- **Example:**

```perl
use feature 'say';
use Math::RiceMath::Sampling qw(uniform_fine);

my $rng = [ (0x9e3779b97f4a7c15, 0xbf58476d1ce4e5b9, 0x94d049bb133111eb, 0x2545f4914f6cdd1d) x 8 ];
printf "%.6g\n", uniform_fine($rng);
```

```text
0.87372
```

- **Method:** Draws bits again to add detail, so tiny values keep their true chance.

### `uniform_below`

- **In plain words:** Gives you a random whole number from 0 up to, but not including, n. Use it to roll a die or to pick a random position in a list.
- **Call:** `my $result = uniform_below( $n, $rng );` (module `Math::RiceMath::Sampling`; load it with `use Math::RiceMath::Sampling qw(uniform_below);`)
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | integer | a count, whole number | how many values to pick from. | 1 or more |
  | `rng` | code ref or array ref of 64-bit words | random source | gives 64 random bits each time you ask. You choose it. The library does not check its quality. | none |

- **Result:** An integer. A whole number from 0 to n minus 1. Each value has the same chance. Single precision: `uniform_below_f32` takes the same arguments and rounds to `f32`.
- **Errors:** Cause: `n` is 0. It also fails if the random source keeps giving bad bits (a source that repeats one value). The call throws `Math::RiceMath::Sampling::Error::InvalidInput` or `Math::RiceMath::Sampling::Error::NoConvergence`. To correct it: for an invalid input, read `field` and `reason` of the error and correct that input; for a bad random source, supply a source of independent 64-bit words.
- **Example:**

```perl
use feature 'say';
use Math::RiceMath::Sampling qw(uniform_below);

my $rng = [ (0x9e3779b97f4a7c15, 0xbf58476d1ce4e5b9, 0x94d049bb133111eb, 0x2545f4914f6cdd1d) x 8 ];
printf "%d\n", uniform_below( 6, $rng );
```

```text
3
```

- **Method:** Throws away bits that would favour some values, so the result has no bias.

### `shuffle`

- **In plain words:** Puts the items of a list in a random order. Use it to deal cards or to mix test data.
- **Call:** `shuffle( \@items, $rng );` (module `Math::RiceMath::Sampling`; load it with `use Math::RiceMath::Sampling qw(shuffle);`)
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `items` | array ref | a list that you own | the list to mix. Any length that fits in a 64-bit count. | none |
  | `rng` | code ref or array ref of 64-bit words | random source | gives 64 random bits each time you ask. You choose it. The library does not check its quality. | none |

- **Result:** `undef`. Nothing. The list is changed in place. Each order has the same chance. Single precision: `shuffle_f32` takes the same arguments and rounds to `f32`.
- **Errors:** Cause: The list length does not fit in a 64-bit count, or the random source is bad. The call throws `Math::RiceMath::Sampling::Error::InvalidInput` or `Math::RiceMath::Sampling::Error::NoConvergence`. To correct it: for an invalid input, read `field` and `reason` of the error and correct that input; for a bad random source, supply a source of independent 64-bit words.
- **Example:**

```perl
use feature 'say';
use Math::RiceMath::Sampling qw(shuffle);

my $rng = [ (0x9e3779b97f4a7c15, 0xbf58476d1ce4e5b9, 0x94d049bb133111eb, 0x2545f4914f6cdd1d) x 8 ];
my @items = ( 1 .. 5 );
shuffle( \@items, $rng );
say "[@items]";
```

```text
[5 1 2 3 4]
```

- **Method:** Fisher and Yates method: go through the list and swap each item with a random earlier place.

### `exponential`

- **In plain words:** Gives you a random waiting time between events that arrive at a steady average rate. Use it for the time until the next phone call or the next failure.
- **Call:** `my $result = exponential( $rate, $rng );` (module `Math::RiceMath::Sampling`; load it with `use Math::RiceMath::Sampling qw(exponential);`)
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `rate` | number | events per unit of time | how often events come. | finite and above 0 |
  | `rng` | code ref or array ref of 64-bit words | random source | gives 64 random bits each time you ask. You choose it. The library does not check its quality. | none |

- **Result:** A Perl number. A time above 0. Its average is 1 divided by the rate. Single precision: `exponential_f32` takes the same arguments and rounds to `f32`.
- **Errors:** Cause: An input is outside its range, or the result is too large for the number type, or the random source is bad. The call throws `Math::RiceMath::Sampling::Error::InvalidInput` or `Math::RiceMath::Sampling::Error::NoValue` or `Math::RiceMath::Sampling::Error::NoConvergence`. To correct it: for an invalid input, read `field` and `reason` of the error and correct that input; for a result that is too large, use smaller inputs; for a bad random source, supply a source of independent 64-bit words.
- **Example:**

```perl
use feature 'say';
use Math::RiceMath::Sampling qw(exponential);

my $rng = [ (0x9e3779b97f4a7c15, 0xbf58476d1ce4e5b9, 0x94d049bb133111eb, 0x2545f4914f6cdd1d) x 8 ];
printf "%.6g\n", exponential( 2, $rng );
```

```text
0.464023
```

- **Method:** Turns a uniform number into a time with the inverse of the cumulative chance.

### `weibull`

- **In plain words:** Gives you a random lifetime of a part that wears out or fails early. Use it to model how long a machine part lasts.
- **Call:** `my $result = weibull( $shape, $scale, $rng );` (module `Math::RiceMath::Sampling`; load it with `use Math::RiceMath::Sampling qw(weibull);`)
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `shape` | number | no unit | below 1 means early failures, above 1 means wear out. | finite and above 0 |
  | `scale` | number | same unit as the result | a typical lifetime. | finite and above 0 |
  | `rng` | code ref or array ref of 64-bit words | random source | gives 64 random bits each time you ask. You choose it. The library does not check its quality. | none |

- **Result:** A Perl number. A lifetime above 0. Single precision: `weibull_f32` takes the same arguments and rounds to `f32`.
- **Errors:** Cause: An input is outside its range, or the result is too large for the number type, or the random source is bad. The call throws `Math::RiceMath::Sampling::Error::InvalidInput` or `Math::RiceMath::Sampling::Error::NoValue` or `Math::RiceMath::Sampling::Error::NoConvergence`. To correct it: for an invalid input, read `field` and `reason` of the error and correct that input; for a result that is too large, use smaller inputs; for a bad random source, supply a source of independent 64-bit words.
- **Example:**

```perl
use feature 'say';
use Math::RiceMath::Sampling qw(weibull);

my $rng = [ (0x9e3779b97f4a7c15, 0xbf58476d1ce4e5b9, 0x94d049bb133111eb, 0x2545f4914f6cdd1d) x 8 ];
printf "%.6g\n", weibull( 1.5, 10, $rng );
```

```text
9.51436
```

- **Method:** Turns a uniform number into a lifetime with the inverse of the cumulative chance.

### `gumbel`

- **In plain words:** Gives you a random value for the largest of many things, such as the highest flood in a year. Use it to model extremes.
- **Call:** `my $result = gumbel( $location, $scale, $rng );` (module `Math::RiceMath::Sampling`; load it with `use Math::RiceMath::Sampling qw(gumbel);`)
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `location` | number | any unit | the most likely value. | any finite number |
  | `scale` | number | same unit | the spread. | finite and above 0 |
  | `rng` | code ref or array ref of 64-bit words | random source | gives 64 random bits each time you ask. You choose it. The library does not check its quality. | none |

- **Result:** A Perl number. Any finite number. Single precision: `gumbel_f32` takes the same arguments and rounds to `f32`.
- **Errors:** Cause: An input is outside its range, or the result is too large for the number type, or the random source is bad. The call throws `Math::RiceMath::Sampling::Error::InvalidInput` or `Math::RiceMath::Sampling::Error::NoValue` or `Math::RiceMath::Sampling::Error::NoConvergence`. To correct it: for an invalid input, read `field` and `reason` of the error and correct that input; for a result that is too large, use smaller inputs; for a bad random source, supply a source of independent 64-bit words.
- **Example:**

```perl
use feature 'say';
use Math::RiceMath::Sampling qw(gumbel);

my $rng = [ (0x9e3779b97f4a7c15, 0xbf58476d1ce4e5b9, 0x94d049bb133111eb, 0x2545f4914f6cdd1d) x 8 ];
printf "%.6g\n", gumbel( 0, 1, $rng );
```

```text
0.687035
```

- **Method:** Turns a uniform number into a value with the inverse of the cumulative chance.

### `logistic`

- **In plain words:** Gives you a random value with a bell shape that has longer tails than the normal bell. Use it for noise with some far values.
- **Call:** `my $result = logistic( $location, $scale, $rng );` (module `Math::RiceMath::Sampling`; load it with `use Math::RiceMath::Sampling qw(logistic);`)
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `location` | number | any unit | the centre. | any finite number |
  | `scale` | number | same unit | the spread. | finite and above 0 |
  | `rng` | code ref or array ref of 64-bit words | random source | gives 64 random bits each time you ask. You choose it. The library does not check its quality. | none |

- **Result:** A Perl number. Any finite number. Single precision: `logistic_f32` takes the same arguments and rounds to `f32`.
- **Errors:** Cause: An input is outside its range, or the result is too large for the number type, or the random source is bad. The call throws `Math::RiceMath::Sampling::Error::InvalidInput` or `Math::RiceMath::Sampling::Error::NoValue` or `Math::RiceMath::Sampling::Error::NoConvergence`. To correct it: for an invalid input, read `field` and `reason` of the error and correct that input; for a result that is too large, use smaller inputs; for a bad random source, supply a source of independent 64-bit words.
- **Example:**

```perl
use feature 'say';
use Math::RiceMath::Sampling qw(logistic);

my $rng = [ (0x9e3779b97f4a7c15, 0xbf58476d1ce4e5b9, 0x94d049bb133111eb, 0x2545f4914f6cdd1d) x 8 ];
printf "%.6g\n", logistic( 0, 1, $rng );
```

```text
0.42498
```

- **Method:** Turns a uniform number into a value with the inverse of the cumulative chance.

### `cauchy`

- **In plain words:** Gives you random values that are often near the centre but sometimes very far from it. Use it to test code against wild outliers.
- **Call:** `my $result = cauchy( $location, $scale, $rng );` (module `Math::RiceMath::Sampling`; load it with `use Math::RiceMath::Sampling qw(cauchy);`)
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `location` | number | any unit | the centre. | any finite number |
  | `scale` | number | same unit | the spread. | finite and above 0 |
  | `rng` | code ref or array ref of 64-bit words | random source | gives 64 random bits each time you ask. You choose it. The library does not check its quality. | none |

- **Result:** A Perl number. Any finite number. The average of many results does not settle. Single precision: `cauchy_f32` takes the same arguments and rounds to `f32`.
- **Errors:** Cause: An input is outside its range, or the result is too large for the number type, or the random source is bad. The call throws `Math::RiceMath::Sampling::Error::InvalidInput` or `Math::RiceMath::Sampling::Error::NoValue` or `Math::RiceMath::Sampling::Error::NoConvergence`. To correct it: for an invalid input, read `field` and `reason` of the error and correct that input; for a result that is too large, use smaller inputs; for a bad random source, supply a source of independent 64-bit words.
- **Example:**

```perl
use feature 'say';
use Math::RiceMath::Sampling qw(cauchy);

my $rng = [ (0x9e3779b97f4a7c15, 0xbf58476d1ce4e5b9, 0x94d049bb133111eb, 0x2545f4914f6cdd1d) x 8 ];
printf "%.6g\n", cauchy( 0, 1, $rng );
```

```text
0.341233
```

- **Method:** Turns a uniform number into a value with the inverse of the cumulative chance.

### `pareto`

- **In plain words:** Gives you a random size where small sizes are common and huge sizes are rare. Use it for income, city size or file size.
- **Call:** `my $result = pareto( $shape, $scale, $rng );` (module `Math::RiceMath::Sampling`; load it with `use Math::RiceMath::Sampling qw(pareto);`)
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `shape` | number | no unit | a higher value makes huge sizes rarer. | finite and above 0 |
  | `scale` | number | same unit as the result | the smallest possible size. | finite and above 0 |
  | `rng` | code ref or array ref of 64-bit words | random source | gives 64 random bits each time you ask. You choose it. The library does not check its quality. | none |

- **Result:** A Perl number. A number at or above the scale. Single precision: `pareto_f32` takes the same arguments and rounds to `f32`.
- **Errors:** Cause: An input is outside its range, or the result is too large for the number type, or the random source is bad. The call throws `Math::RiceMath::Sampling::Error::InvalidInput` or `Math::RiceMath::Sampling::Error::NoValue` or `Math::RiceMath::Sampling::Error::NoConvergence`. To correct it: for an invalid input, read `field` and `reason` of the error and correct that input; for a result that is too large, use smaller inputs; for a bad random source, supply a source of independent 64-bit words.
- **Example:**

```perl
use feature 'say';
use Math::RiceMath::Sampling qw(pareto);

my $rng = [ (0x9e3779b97f4a7c15, 0xbf58476d1ce4e5b9, 0x94d049bb133111eb, 0x2545f4914f6cdd1d) x 8 ];
printf "%.6g\n", pareto( 3, 2, $rng );
```

```text
2.72507
```

- **Method:** Turns a uniform number into a size with the inverse of the cumulative chance.

### `standard_normal`

- **In plain words:** Gives you a random number from the bell curve with centre 0 and spread 1. Use it as noise or as a building block.
- **Call:** `my $result = standard_normal( $rng );` (module `Math::RiceMath::Sampling`; load it with `use Math::RiceMath::Sampling qw(standard_normal);`)
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `rng` | code ref or array ref of 64-bit words | random source | gives 64 random bits each time you ask. You choose it. The library does not check its quality. | none |

- **Result:** A Perl number. A finite number. Most results are between -3 and 3. Single precision: `standard_normal_f32` takes the same arguments and rounds to `f32`.
- **Errors:** Cause: The random source is bad. The call throws `Math::RiceMath::Sampling::Error::NoConvergence`. To correct it: for a bad random source, supply a source of independent 64-bit words.
- **Example:**

```perl
use feature 'say';
use Math::RiceMath::Sampling qw(standard_normal);

my $rng = [ (0x9e3779b97f4a7c15, 0xbf58476d1ce4e5b9, 0x94d049bb133111eb, 0x2545f4914f6cdd1d) x 8 ];
printf "%.6g\n", standard_normal( $rng );
```

```text
1.60045
```

- **Method:** Ziggurat method: cut the bell into 256 layers and pick a layer. A short exact step handles the far tail.

### `normal`

- **In plain words:** Gives you a random number from a bell curve with the centre and spread that you choose. Use it for heights, measurement errors or noise.
- **Call:** `my $result = normal( $mean, $standard_deviation, $rng );` (module `Math::RiceMath::Sampling`; load it with `use Math::RiceMath::Sampling qw(normal);`)
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `mean` | number | any unit | the centre. | any finite number |
  | `standard_deviation` | number | same unit | the spread. | finite and 0 or more |
  | `rng` | code ref or array ref of 64-bit words | random source | gives 64 random bits each time you ask. You choose it. The library does not check its quality. | none |

- **Result:** A Perl number. A finite number. Single precision: `normal_f32` takes the same arguments and rounds to `f32`.
- **Errors:** Cause: An input is outside its range, the result is too large, or the random source is bad. The call throws `Math::RiceMath::Sampling::Error::InvalidInput` or `Math::RiceMath::Sampling::Error::NoValue` or `Math::RiceMath::Sampling::Error::NoConvergence`. To correct it: for an invalid input, read `field` and `reason` of the error and correct that input; for a result that is too large, use smaller inputs; for a bad random source, supply a source of independent 64-bit words.
- **Example:**

```perl
use feature 'say';
use Math::RiceMath::Sampling qw(normal);

my $rng = [ (0x9e3779b97f4a7c15, 0xbf58476d1ce4e5b9, 0x94d049bb133111eb, 0x2545f4914f6cdd1d) x 8 ];
printf "%.6g\n", normal( 10, 2, $rng );
```

```text
13.2009
```

- **Method:** Draws a standard normal number, then multiplies by the spread and adds the centre.

### `normal_tail`

- **In plain words:** Gives you a random number from the bell curve that is known to be above a limit. Use it to study rare, large values.
- **Call:** `my $result = normal_tail( $a, $rng );` (module `Math::RiceMath::Sampling`; load it with `use Math::RiceMath::Sampling qw(normal_tail);`)
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `a` | number | same unit as the result, in standard deviations | the limit. | finite, from 0 to 2^32 |
  | `rng` | code ref or array ref of 64-bit words | random source | gives 64 random bits each time you ask. You choose it. The library does not check its quality. | none |

- **Result:** A Perl number. A number at or above `a`. Single precision: `normal_tail_f32` takes the same arguments and rounds to `f32`.
- **Errors:** Cause: `a` is not finite, is below 0 or is above 2^32. Or the random source is bad. The call throws `Math::RiceMath::Sampling::Error::InvalidInput` or `Math::RiceMath::Sampling::Error::NoConvergence`. To correct it: for an invalid input, read `field` and `reason` of the error and correct that input; for a bad random source, supply a source of independent 64-bit words.
- **Example:**

```perl
use feature 'say';
use Math::RiceMath::Sampling qw(normal_tail);

my $rng = [ (0x9e3779b97f4a7c15, 0xbf58476d1ce4e5b9, 0x94d049bb133111eb, 0x2545f4914f6cdd1d) x 8 ];
printf "%.6g\n", normal_tail( 3, $rng );
```

```text
3.04087
```

- **Method:** Rejection method: draw candidates from a simple shape and keep one with the right chance.

### `von_mises`

- **In plain words:** Gives you a random direction on a circle, as an angle in radians. Most angles fall near `location`. A larger `concentration` keeps them closer.
- **Call:** `my $result = von_mises( $location, $concentration, $rng );` (module `Math::RiceMath::Sampling`; load it with `use Math::RiceMath::Sampling qw(von_mises);`)
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `location` | number | radians | the mean direction. | finite |
  | `concentration` | number | none | how tight the angles are. 0 gives a uniform angle. | finite, from 0 to 1e15 |
  | `rng` | code ref or array ref of 64-bit words | random source | gives 64 random bits each time you ask. You choose it. The library does not check its quality. | none |

- **Result:** A Perl number. An angle in radians, above -pi and at most pi. Single precision: `von_mises_f32` takes the same arguments and rounds to `f32`.
- **Errors:** Cause: `location` is not finite, or `concentration` is below 0, not finite or above 1e15. Or the random source is bad. The call throws `Math::RiceMath::Sampling::Error::InvalidInput` or `Math::RiceMath::Sampling::Error::NoConvergence`. To correct it: for an invalid input, read `field` and `reason` of the error and correct that input; for a bad random source, supply a source of independent 64-bit words. An error that your source throws passes through unchanged.
- **Example:**

```perl
use feature 'say';
use Math::RiceMath::Sampling qw(von_mises);

my $rng = [ (0x9e3779b97f4a7c15, 0xbf58476d1ce4e5b9, 0x94d049bb133111eb, 0x2545f4914f6cdd1d) x 8 ];
printf "%.6f\n", von_mises( 0, 2, $rng );
```

```text
0.271159
```

- **Method:** Rejection method with a wrapped Cauchy curve. See `docs/expansion/von-mises.md`.

### `gamma`

- **In plain words:** Gives you a random waiting time until several events have happened. Use it for the total time of a few steps.
- **Call:** `my $result = gamma( $shape, $scale, $rng );` (module `Math::RiceMath::Sampling`; load it with `use Math::RiceMath::Sampling qw(gamma);`)
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `shape` | number | no unit | how many events, can be a fraction. | finite and above 0 |
  | `scale` | number | unit of the result | the time for one event. | finite and above 0 |
  | `rng` | code ref or array ref of 64-bit words | random source | gives 64 random bits each time you ask. You choose it. The library does not check its quality. | none |

- **Result:** A Perl number. A number above 0. Single precision: `gamma_f32` takes the same arguments and rounds to `f32`.
- **Errors:** Cause: An input is outside its range, the result is too large for the number type, or the random source is bad. The call throws `Math::RiceMath::Sampling::Error::InvalidInput` or `Math::RiceMath::Sampling::Error::NoValue` or `Math::RiceMath::Sampling::Error::NoConvergence`. To correct it: for an invalid input, read `field` and `reason` of the error and correct that input; for a result that is too large, use smaller inputs; for a bad random source, supply a source of independent 64-bit words.
- **Example:**

```perl
use feature 'say';
use Math::RiceMath::Sampling qw(gamma);

my $rng = [ (0x9e3779b97f4a7c15, 0xbf58476d1ce4e5b9, 0x94d049bb133111eb, 0x2545f4914f6cdd1d) x 8 ];
printf "%.6g\n", gamma( 2, 3, $rng );
```

```text
14.1128
```

- **Method:** Marsaglia and Tsang style rejection from a normal number and a uniform number.

### `beta`

- **In plain words:** Gives you a random fraction between 0 and 1. Use it to model a unknown rate, such as a click rate, with a prior belief.
- **Call:** `my $result = beta( $a, $b, $rng );` (module `Math::RiceMath::Sampling`; load it with `use Math::RiceMath::Sampling qw(beta);`)
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `a` | number | no unit | the first shape. | finite and above 0 |
  | `b` | number | no unit | the second shape. | finite and above 0 |
  | `rng` | code ref or array ref of 64-bit words | random source | gives 64 random bits each time you ask. You choose it. The library does not check its quality. | none |

- **Result:** A Perl number. A number from 0 to 1. Single precision: `beta_f32` takes the same arguments and rounds to `f32`.
- **Errors:** Cause: An input is outside its range, the result is too large for the number type, or the random source is bad. The call throws `Math::RiceMath::Sampling::Error::InvalidInput` or `Math::RiceMath::Sampling::Error::NoValue` or `Math::RiceMath::Sampling::Error::NoConvergence`. To correct it: for an invalid input, read `field` and `reason` of the error and correct that input; for a result that is too large, use smaller inputs; for a bad random source, supply a source of independent 64-bit words.
- **Example:**

```perl
use feature 'say';
use Math::RiceMath::Sampling qw(beta);

my $rng = [ (0x9e3779b97f4a7c15, 0xbf58476d1ce4e5b9, 0x94d049bb133111eb, 0x2545f4914f6cdd1d) x 8 ];
printf "%.6g\n", beta( 2, 5, $rng );
```

```text
0.544221
```

- **Method:** Draws two gamma numbers and divides the first by their sum.

### `chi_squared`

- **In plain words:** Gives you a random number that behaves like a sum of squared bell-curve numbers. Use it to test how large a spread is.
- **Call:** `my $result = chi_squared( $degrees_of_freedom, $rng );` (module `Math::RiceMath::Sampling`; load it with `use Math::RiceMath::Sampling qw(chi_squared);`)
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `degrees_of_freedom` | number | a count, may be a fraction | how many squares. | finite and above 0 |
  | `rng` | code ref or array ref of 64-bit words | random source | gives 64 random bits each time you ask. You choose it. The library does not check its quality. | none |

- **Result:** A Perl number. A number above 0. Single precision: `chi_squared_f32` takes the same arguments and rounds to `f32`.
- **Errors:** Cause: An input is outside its range, the result is too large for the number type, or the random source is bad. The call throws `Math::RiceMath::Sampling::Error::InvalidInput` or `Math::RiceMath::Sampling::Error::NoValue` or `Math::RiceMath::Sampling::Error::NoConvergence`. To correct it: for an invalid input, read `field` and `reason` of the error and correct that input; for a result that is too large, use smaller inputs; for a bad random source, supply a source of independent 64-bit words.
- **Example:**

```perl
use feature 'say';
use Math::RiceMath::Sampling qw(chi_squared);

my $rng = [ (0x9e3779b97f4a7c15, 0xbf58476d1ce4e5b9, 0x94d049bb133111eb, 0x2545f4914f6cdd1d) x 8 ];
printf "%.6g\n", chi_squared( 4, $rng );
```

```text
9.4085
```

- **Method:** Draws a gamma number and doubles it.

### `student_t`

- **In plain words:** Gives you a random number from the t shape, a bell curve with heavy tails. Use it for small samples or for noise with outliers.
- **Call:** `my $result = student_t( $degrees_of_freedom, $rng );` (module `Math::RiceMath::Sampling`; load it with `use Math::RiceMath::Sampling qw(student_t);`)
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `degrees_of_freedom` | number | a count, may be a fraction | a low value gives heavier tails. | finite and above 0 |
  | `rng` | code ref or array ref of 64-bit words | random source | gives 64 random bits each time you ask. You choose it. The library does not check its quality. | none |

- **Result:** A Perl number. A finite number. Single precision: `student_t_f32` takes the same arguments and rounds to `f32`.
- **Errors:** Cause: An input is outside its range, the result is too large for the number type, or the random source is bad. The call throws `Math::RiceMath::Sampling::Error::InvalidInput` or `Math::RiceMath::Sampling::Error::NoValue` or `Math::RiceMath::Sampling::Error::NoConvergence`. To correct it: for an invalid input, read `field` and `reason` of the error and correct that input; for a result that is too large, use smaller inputs; for a bad random source, supply a source of independent 64-bit words.
- **Example:**

```perl
use feature 'say';
use Math::RiceMath::Sampling qw(student_t);

my $rng = [ (0x9e3779b97f4a7c15, 0xbf58476d1ce4e5b9, 0x94d049bb133111eb, 0x2545f4914f6cdd1d) x 8 ];
printf "%.6g\n", student_t( 5, $rng );
```

```text
2.37674
```

- **Method:** Divides a normal number by the square root of a scaled chi-squared number.

### `bernoulli`

- **In plain words:** Gives you true or false, where true has the chance that you set. Use it for a coin flip or for a yes or no event.
- **Call:** `my $result = bernoulli( $p, $rng );` (module `Math::RiceMath::Sampling`; load it with `use Math::RiceMath::Sampling qw(bernoulli);`)
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `p` | number | chance, no unit | the chance of true. | finite, from 0 to 1 |
  | `rng` | code ref or array ref of 64-bit words | random source | gives 64 random bits each time you ask. You choose it. The library does not check its quality. | none |

- **Result:** `1` or `0`. true or false. Single precision: `bernoulli_f32` takes the same arguments and rounds to `f32`.
- **Errors:** Cause: `p` is not finite or is outside 0 to 1. The call throws `Math::RiceMath::Sampling::Error::InvalidInput`. To correct it: for an invalid input, read `field` and `reason` of the error and correct that input.
- **Example:**

```perl
use feature 'say';
use Math::RiceMath::Sampling qw(bernoulli);

my $rng = [ (0x9e3779b97f4a7c15, 0xbf58476d1ce4e5b9, 0x94d049bb133111eb, 0x2545f4914f6cdd1d) x 8 ];
print bernoulli( 0.25, $rng ) ? "true\n" : "false\n";
```

```text
false
```

- **Method:** Compares random bits with the exact binary value of `p`.

### `bernoulli_ratio`

- **In plain words:** Gives you true or false, where the chance is a fraction of two whole numbers. Use it when the chance is exact, such as 3 in 7.
- **Call:** `my $result = bernoulli_ratio( $numerator, $denominator, $rng );` (module `Math::RiceMath::Sampling`; load it with `use Math::RiceMath::Sampling qw(bernoulli_ratio);`)
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `numerator` | integer | whole number | the top of the fraction. | 0 up to the denominator |
  | `denominator` | integer | whole number | the bottom. | 1 or more |
  | `rng` | code ref or array ref of 64-bit words | random source | gives 64 random bits each time you ask. You choose it. The library does not check its quality. | none |

- **Result:** `1` or `0`. true or false. The chance of true is exactly numerator divided by denominator. Single precision: `bernoulli_ratio_f32` takes the same arguments and rounds to `f32`.
- **Errors:** Cause: The denominator is 0, or the numerator is above the denominator. The call throws `Math::RiceMath::Sampling::Error::InvalidInput`. To correct it: for an invalid input, read `field` and `reason` of the error and correct that input.
- **Example:**

```perl
use feature 'say';
use Math::RiceMath::Sampling qw(bernoulli_ratio);

my $rng = [ (0x9e3779b97f4a7c15, 0xbf58476d1ce4e5b9, 0x94d049bb133111eb, 0x2545f4914f6cdd1d) x 8 ];
print bernoulli_ratio( 1, 4, $rng ) ? "true\n" : "false\n";
```

```text
false
```

- **Method:** Picks a whole number below the denominator and tests if it is below the numerator.

### `geometric`

- **In plain words:** Gives you the number of failures before the first success. Use it to count how many tries you need.
- **Call:** `my $result = geometric( $p, $rng );` (module `Math::RiceMath::Sampling`; load it with `use Math::RiceMath::Sampling qw(geometric);`)
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `p` | number | chance, no unit | the chance of success in one try. | finite, above 0, up to 1 |
  | `rng` | code ref or array ref of 64-bit words | random source | gives 64 random bits each time you ask. You choose it. The library does not check its quality. | none |

- **Result:** An integer. A whole number, 0 or more. Single precision: `geometric_f32` takes the same arguments and rounds to `f32`.
- **Errors:** Cause: `p` is not finite, is 0 or is above 1. Or the random source is bad. The call throws `Math::RiceMath::Sampling::Error::InvalidInput` or `Math::RiceMath::Sampling::Error::NoConvergence`. To correct it: for an invalid input, read `field` and `reason` of the error and correct that input; for a bad random source, supply a source of independent 64-bit words.
- **Example:**

```perl
use feature 'say';
use Math::RiceMath::Sampling qw(geometric);

my $rng = [ (0x9e3779b97f4a7c15, 0xbf58476d1ce4e5b9, 0x94d049bb133111eb, 0x2545f4914f6cdd1d) x 8 ];
printf "%d\n", geometric( 0.2, $rng );
```

```text
0
```

- **Method:** Turns a uniform number into a count with the inverse of the cumulative chance.

### `alias_build`

- **In plain words:** Prepares a table so that you can pick items with unequal chances very fast. Use it once, then pick many times.
- **Call:** `my $result = alias_build( \@weights, \@threshold, \@alias, \@work );` (module `Math::RiceMath::Sampling`; load it with `use Math::RiceMath::Sampling qw(alias_build);`)
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `weights` | array ref | whole numbers, no unit | the weight of each item. | not empty, fewer than 2^32 items, sum from 1 to below 2^64 |
  | `threshold` | array ref | lists that you own | space for the table. Each must have one place for each weight. | none |
  | `alias` | array ref | lists that you own | space for the table. Each must have one place for each weight. | none |
  | `work` | array ref | lists that you own | space for the table. Each must have one place for each weight. | none |

- **Result:** An integer. The sum of the weights. The table is in `threshold` and `alias`. Single precision: `alias_build_f32` takes the same arguments and rounds to `f32`.
- **Errors:** Cause: The weights are empty, too many, or have a sum of 0 or too large. Or a list has the wrong length. The call throws `Math::RiceMath::Sampling::Error::InvalidInput` or `Math::RiceMath::Sampling::Error::NoValue`. To correct it: for an invalid input, read `field` and `reason` of the error and correct that input; for a result that is too large, use smaller inputs.
- **Example:**

```perl
use feature 'say';
use Math::RiceMath::Sampling qw(alias_build);

my @weights   = ( 3, 1, 2 );
my @threshold = (0) x 3;
my @alias     = (0) x 3;
my @work      = (0) x 3;
my $total = alias_build( \@weights, \@threshold, \@alias, \@work );
say "$total [@threshold] [@alias]";
```

```text
6 [6 3 3] [0 2 0]
```

- **Method:** Walker and Vose alias method with whole numbers, so there is no rounding.

### `alias_sample`

- **In plain words:** Picks one item from a prepared table. An item with a higher weight comes more often. Use it for a loaded die or a lottery.
- **Call:** `my $result = alias_sample( \@threshold, \@alias, $total, $rng );` (module `Math::RiceMath::Sampling`; load it with `use Math::RiceMath::Sampling qw(alias_sample);`)
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `threshold` | array ref | the table from `alias_build` | not empty, same length. | none |
  | `alias` | array ref | the table from `alias_build` | not empty, same length. | none |
  | `total` | integer | whole number | the sum from `alias_build`. | 1 or more |
  | `rng` | code ref or array ref of 64-bit words | random source | gives 64 random bits each time you ask. You choose it. The library does not check its quality. | none |

- **Result:** An integer. The number of the chosen item, from 0. Single precision: `alias_sample_f32` takes the same arguments and rounds to `f32`.
- **Errors:** Cause: The table is empty, the lists differ in length, `total` is 0, or the table has a bad index. Or the random source is bad. The call throws `Math::RiceMath::Sampling::Error::InvalidInput` or `Math::RiceMath::Sampling::Error::NoConvergence`. To correct it: for an invalid input, read `field` and `reason` of the error and correct that input; for a bad random source, supply a source of independent 64-bit words.
- **Example:**

```perl
use feature 'say';
use Math::RiceMath::Sampling qw(alias_build alias_sample);

my $rng = [ (0x9e3779b97f4a7c15, 0xbf58476d1ce4e5b9, 0x94d049bb133111eb, 0x2545f4914f6cdd1d) x 8 ];
my @weights   = ( 3, 1, 2 );
my @threshold = (0) x 3;
my @alias     = (0) x 3;
my @work      = (0) x 3;
my $total = alias_build( \@weights, \@threshold, \@alias, \@work );
say alias_sample( \@threshold, \@alias, $total, $rng );
```

```text
2
```

- **Method:** Picks a random table place, then keeps it or takes its alias, with exact whole-number tests.

### `choose_sorted`

- **In plain words:** Picks k different numbers from 0 up to n minus 1, in increasing order. Use it to choose a random sample without repeats.
- **Call:** `choose_sorted( $n, \@out, $rng );` (module `Math::RiceMath::Sampling`; load it with `use Math::RiceMath::Sampling qw(choose_sorted);`)
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | integer | a count | the size of the population. | at least the length of `out` |
  | `out` | array ref | a list that you own | its length is k, the count to pick. | none |
  | `rng` | code ref or array ref of 64-bit words | random source | gives 64 random bits each time you ask. You choose it. The library does not check its quality. | none |

- **Result:** `undef`. The list `out` holds k different numbers in increasing order. Single precision: `choose_sorted_f32` takes the same arguments and rounds to `f32`.
- **Errors:** Cause: The length of `out` is above `n`, or the random source is bad. The call throws `Math::RiceMath::Sampling::Error::InvalidInput` or `Math::RiceMath::Sampling::Error::NoConvergence`. To correct it: for an invalid input, read `field` and `reason` of the error and correct that input; for a bad random source, supply a source of independent 64-bit words.
- **Example:**

```perl
use feature 'say';
use Math::RiceMath::Sampling qw(choose_sorted);

my $rng = [ (0x9e3779b97f4a7c15, 0xbf58476d1ce4e5b9, 0x94d049bb133111eb, 0x2545f4914f6cdd1d) x 8 ];
my @out = (0) x 4;
choose_sorted( 10, \@out, $rng );
say "[@out]";
```

```text
[1 4 5 8]
```

- **Method:** Floyd method: it gives each group of k the same chance.

### `reservoir_offer`

- **In plain words:** Keeps a fair random sample of a stream when you do not know how long the stream is. Call it once for each item.
- **Call:** `reservoir_offer( \@items, \$seen, $item, $rng );` (module `Math::RiceMath::Sampling`; load it with `use Math::RiceMath::Sampling qw(reservoir_offer);`)
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `items` | array ref | a list that you own | the sample. | not empty |
  | `seen` | scalar ref | a count | how many items you offered before. Start at 0. | below the largest 64-bit number |
  | `item` | integer | a whole number | the new item. | none |
  | `rng` | code ref or array ref of 64-bit words | random source | gives 64 random bits each time you ask. You choose it. The library does not check its quality. | none |

- **Result:** `undef`. Nothing. `items` and `seen` change in place. Single precision: `reservoir_offer_f32` takes the same arguments and rounds to `f32`.
- **Errors:** Cause: `items` is empty, or `seen` is at the largest 64-bit number. Or the random source is bad. The call throws `Math::RiceMath::Sampling::Error::InvalidInput` or `Math::RiceMath::Sampling::Error::NoConvergence`. To correct it: for an invalid input, read `field` and `reason` of the error and correct that input; for a bad random source, supply a source of independent 64-bit words.
- **Example:**

```perl
use feature 'say';
use Math::RiceMath::Sampling qw(reservoir_offer);

my $rng = [ (0x9e3779b97f4a7c15, 0xbf58476d1ce4e5b9, 0x94d049bb133111eb, 0x2545f4914f6cdd1d) x 8 ];
my @items = (0) x 3;
my $seen  = 0;
reservoir_offer( \@items, \$seen, $_, $rng ) for 1 .. 10;
say "[@items] $seen";
```

```text
[1 7 4] 10
```

- **Method:** Algorithm R: fill the places first, then replace a random place with a falling chance.

### `weighted_reservoir_offer`

- **In plain words:** Keeps a random sample of a stream where some items count more than others. Call it once for each item with its weight.
- **Call:** `weighted_reservoir_offer( \@items, \@keys, \$len, $item, $weight, $rng );` (module `Math::RiceMath::Sampling`; load it with `use Math::RiceMath::Sampling qw(weighted_reservoir_offer);`)
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `items` | array ref | a list that you own | the sample. | not empty |
  | `keys` | array ref | a list that you own | same length as `items`. | none |
  | `len` | scalar ref | a count | how many places are in use. Start at 0. | not above the length of `items` |
  | `item` | integer | a whole number | the new item. | none |
  | `weight` | number | no unit | how much the item counts. | finite and 0 or more |
  | `rng` | code ref or array ref of 64-bit words | random source | gives 64 random bits each time you ask. You choose it. The library does not check its quality. | none |

- **Result:** `undef`. Nothing. The lists and `len` change in place. Single precision: `weighted_reservoir_offer_f32` takes the same arguments and rounds to `f32`.
- **Errors:** Cause: `items` is empty, `keys` has a different length, `len` is too large, or `weight` is not finite or is below 0. The call throws `Math::RiceMath::Sampling::Error::InvalidInput` or `Math::RiceMath::Sampling::Error::NoValue`. To correct it: for an invalid input, read `field` and `reason` of the error and correct that input; for a result that is too large, use smaller inputs.
- **Example:**

```perl
use feature 'say';
use Math::RiceMath::Sampling qw(weighted_reservoir_offer);

my $rng = [ (0x9e3779b97f4a7c15, 0xbf58476d1ce4e5b9, 0x94d049bb133111eb, 0x2545f4914f6cdd1d) x 8 ];
my @items = (0) x 3;
my @keys  = (0) x 3;
my $len   = 0;
weighted_reservoir_offer( \@items, \@keys, \$len, $_, $_, $rng ) for 1 .. 5;
say "[@items] $len";
```

```text
[1 5 3] 3
```

- **Method:** Gives each item a random key from its weight and keeps the items with the best keys.

### `stratified`

- **In plain words:** Splits the range 0 to 1 into equal parts and puts one random point in each part. Use it to cover a range evenly.
- **Call:** `stratified( \@out, $rng );` (module `Math::RiceMath::Sampling`; load it with `use Math::RiceMath::Sampling qw(stratified);`)
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `out` | array ref | a list that you own | its length is the number of parts. | from 1 to below 2^32 |
  | `rng` | code ref or array ref of 64-bit words | random source | gives 64 random bits each time you ask. You choose it. The library does not check its quality. | none |

- **Result:** `undef`. The list `out` holds one point in each part, in order: part 0 first. Single precision: `stratified_f32` takes the same arguments and rounds to `f32`.
- **Errors:** Cause: The length of `out` is 0 or 2^32 or more. The call throws `Math::RiceMath::Sampling::Error::InvalidInput`. To correct it: for an invalid input, read `field` and `reason` of the error and correct that input.
- **Example:**

```perl
use feature 'say';
use Math::RiceMath::Sampling qw(stratified);

my $rng = [ (0x9e3779b97f4a7c15, 0xbf58476d1ce4e5b9, 0x94d049bb133111eb, 0x2545f4914f6cdd1d) x 8 ];
my @out = (0) x 4;
stratified( \@out, $rng );
say '[', join( q{ }, map { sprintf '%.6g', $_ } @out ), ']';
```

```text
[0.154508 0.43686 0.645326 0.7864]
```

- **Method:** Draws one random point in each part: point i is (i + U) / n for a random fraction U.

### `latin_hypercube`

- **In plain words:** Makes random points in several dimensions so that each dimension is covered evenly. Use it to plan computer experiments.
- **Call:** `latin_hypercube( $n, \@out, \@perm, $rng );` (module `Math::RiceMath::Sampling`; load it with `use Math::RiceMath::Sampling qw(latin_hypercube);`)
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | integer | a count | the number of points. | from 1 to below 2^32 |
  | `out` | array ref | a list that you own | the points. Its length is a multiple of `n`, at least `n`. | none |
  | `perm` | array ref | a list that you own | work space with `n` places. | none |
  | `rng` | code ref or array ref of 64-bit words | random source | gives 64 random bits each time you ask. You choose it. The library does not check its quality. | none |

- **Result:** `undef`. The list `out` holds the points. Each dimension has one point in each of `n` equal parts. Single precision: `latin_hypercube_f32` takes the same arguments and rounds to `f32`.
- **Errors:** Cause: `n` is outside its range, `out` has the wrong length, or `perm` is not of length `n`. The call throws `Math::RiceMath::Sampling::Error::InvalidInput`. To correct it: for an invalid input, read `field` and `reason` of the error and correct that input.
- **Example:**

```perl
use feature 'say';
use Math::RiceMath::Sampling qw(latin_hypercube);

my $rng = [ (0x9e3779b97f4a7c15, 0xbf58476d1ce4e5b9, 0x94d049bb133111eb, 0x2545f4914f6cdd1d) x 8 ];
my @out  = (0) x 6;
my @perm = (0) x 3;
latin_hypercube( 3, \@out, \@perm, $rng );
say '[', join( q{ }, map { sprintf '%.6g', $_ } @out ), ']';
```

```text
[0.193768 0.0485329 0.7152 0.539345 0.539345 0.915814]
```

- **Method:** Mixes the order of the parts in each dimension and draws a random point inside each part.

### All names

Every function has a base name (64-bit floats) and an `_f32` twin. Arguments are in the order shown. The functions without a section above call the same C library in the same way.

| Functions | Arguments | Result / updates |
|---|---|---|
| `uniform_open`, `uniform_open_f32` | `bits` | Perl number |
| `uniform_fine`, `uniform_fine_f32` | `rng` | Perl number |
| `uniform_below`, `uniform_below_f32` | `n, rng` | integer |
| `shuffle`, `shuffle_f32` | `items, rng` | `undef`; updates items |
| `alias_build`, `alias_build_f32` | `weights, threshold, alias, work` | integer; updates threshold, alias, work |
| `alias_sample`, `alias_sample_f32` | `threshold, alias, total, rng` | integer |
| `alias_weights_from_float`, `alias_weights_from_float_f32` | `weights, scaled` | integer; updates scaled |
| `alias_build_float`, `alias_build_float_f32` | `weights, scaled, threshold, alias, work` | integer; updates scaled, threshold, alias, work |
| `exponential`, `exponential_f32` | `rate, rng` | Perl number |
| `weibull`, `weibull_f32` | `shape, scale, rng` | Perl number |
| `gumbel`, `gumbel_f32` | `location, scale, rng` | Perl number |
| `logistic`, `logistic_f32` | `location, scale, rng` | Perl number |
| `cauchy`, `cauchy_f32` | `location, scale, rng` | Perl number |
| `pareto`, `pareto_f32` | `shape, scale, rng` | Perl number |
| `standard_normal`, `standard_normal_f32` | `rng` | Perl number |
| `normal`, `normal_f32` | `mean, standard_deviation, rng` | Perl number |
| `normal_tail`, `normal_tail_f32` | `a, rng` | Perl number |
| `normal_truncated`, `normal_truncated_f32` | `lower, upper, rng` | Perl number |
| `normal_between`, `normal_between_f32` | `mean, std_dev, lower, upper, rng` | Perl number |
| `von_mises`, `von_mises_f32` | `location, concentration, rng` | Perl number |
| `cholesky_lower`, `cholesky_lower_f32` | `covariance, n, lower` | `undef`; updates lower |
| `multivariate_normal`, `multivariate_normal_f32` | `mean, lower, out, rng` | `undef`; updates out |
| `unit_sphere`, `unit_sphere_f32` | `out, rng` | `undef`; updates out |
| `unit_ball`, `unit_ball_f32` | `out, rng` | `undef`; updates out |
| `gamma`, `gamma_f32` | `shape, scale, rng` | Perl number |
| `beta`, `beta_f32` | `a, b, rng` | Perl number |
| `chi_squared`, `chi_squared_f32` | `degrees_of_freedom, rng` | Perl number |
| `student_t`, `student_t_f32` | `degrees_of_freedom, rng` | Perl number |
| `dirichlet`, `dirichlet_f32` | `alpha, out, rng` | `undef`; updates out |
| `fisher_f`, `fisher_f_f32` | `d1, d2, rng` | Perl number |
| `poisson`, `poisson_f32` | `mean, rng` | integer |
| `binomial`, `binomial_f32` | `n, p, rng` | integer |
| `bernoulli`, `bernoulli_f32` | `p, rng` | integer |
| `bernoulli_ratio`, `bernoulli_ratio_f32` | `numerator, denominator, rng` | integer |
| `geometric`, `geometric_f32` | `p, rng` | integer |
| `hypergeometric`, `hypergeometric_f32` | `population, successes, draws, rng` | integer |
| `multinomial`, `multinomial_f32` | `n, weights, out, rng` | `undef`; updates out |
| `stratified`, `stratified_f32` | `out, rng` | `undef`; updates out |
| `latin_hypercube`, `latin_hypercube_f32` | `n, out, perm, rng` | `undef`; updates out, perm |
| `latin_hypercube_centered`, `latin_hypercube_centered_f32` | `n, out, perm, rng` | `undef`; updates out, perm |
| `jittered_grid`, `jittered_grid_f32` | `k, d, out, rng` | `undef`; updates out |
| `choose_sorted`, `choose_sorted_f32` | `n, out, rng` | `undef`; updates out |
| `reservoir_offer`, `reservoir_offer_f32` | `items, seen, item, rng` | `undef`; updates items, seen |
| `reservoir_skip_start`, `reservoir_skip_start_f32` | `k, rng` | Perl number |
| `reservoir_skip_next`, `reservoir_skip_next_f32` | `k, w, rng` | `(skip, slot)` in list context; updates w |
| `weighted_reservoir_offer`, `weighted_reservoir_offer_f32` | `items, keys, len, item, weight, rng` | `undef`; updates items, keys, len |

`latin_hypercube_centered` and `latin_hypercube_centered_f32` are canonical.
`latin_hypercube_centred` and `latin_hypercube_centred_f32` are deprecated
forwarding aliases of the corresponding centered functions.

## Errors

C errors throw objects derived from `Math::RiceMath::Sampling::Error`. Catch
with `eval`, save `$@` immediately, and use `->isa` as in the example below.
The subclasses in that namespace are `InvalidInput`, `NoValue`, `NoConvergence`,
`NullPointer`, `Panic`, `UnknownError` and `LibraryNotFound`.

Objects stringify to a message and expose `status` (C code), `kind`, `kind_name`,
`field`, `reason` and `position` (zero-based C argument position, or `undef`).
The accessors `expected`, `found`, `index`, `expected_value` and `found_value`
return values only when the C detail marks them as present; otherwise `undef`.
A missing library throws `LibraryNotFound` with the tried paths in its reason.
Wrong argument counts and random-source failures are plain Perl exceptions,
so test for an object before calling `->isa`. See [C errors](https://github.com/ricemath/ricemath-sampling/blob/main/docs/c-api.md) for the
status encoding and error detail contract. Buffer updates are copied back even
when a C call reports an error; do not assume rollback.

The C library stores no state between calls. Keep callbacks and mutable buffers
separate for concurrent calls, and use one random source per thread.

## Number types

- A Perl number is a floating-point number. The base functions use `f64` (64-bit floats). The `_f32` twins round float arguments and buffer elements to `f32` (32-bit floats) and give the result back as a Perl number.
- Integer arguments and results must fit in an unsigned 64-bit integer. The binding packs each argument into its C type. You must give values in range.
- `rng` is a code reference that gives one unsigned 64-bit word for each call, or an array reference of words that the call uses from the front. Perl `rand` alone does not give a full 64-bit word. A used-up array or an error in the code reference is thrown again after the C call returns.
- Bernoulli results are the integers `1` and `0`.
- Array arguments are array references. Give output arrays their final length before the call. Read-only inputs stay unchanged. Output arrays are copied back in place. `seen`, `len` and `w` are scalar references, for example `\$seen`.
- Buffer-only functions return `undef`. `reservoir_skip_next` gives `(skip, slot)` in list context and updates `w`: `my ($skip, $slot) = reservoir_skip_next($k, \$w, $rng)`.

## Accuracy

The Perl module gives the Rust results for the same random words, because it calls the same C library. The tests replay the same random words and compare each result with a value from an independent high-precision method. Every result stays within the bound of its row. The bound is a small multiple of the machine epsilon (the size of one rounding step) times the size of the value, and whole-number results must be exactly equal. So the largest error that the tests allow is that bound. The file [docs/validation-report.json](https://github.com/ricemath/ricemath-sampling/blob/main/docs/validation-report.json) lists, for each function that has reference rows, the rows that were compared and the worst case.

The batch functions are in the Rust library only.
Not in this language: uniform_open_batch, stratified_batch, batch_kernel

## Release notes

Newest first. The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-sampling/blob/main/CHANGELOG.md).

### Unreleased

- The Perl module is on CPAN: `cpanm Math::RiceMath::Sampling`. Build it from a checkout, as the Install section shows.

### Rust 0.1.1 (2026-12-09)

- The crate `ricemath-sampling` on crates.io is updated. The functions of 0.1.0 stay the same. The Perl code follows this crate version, 0.1.1.

### Rust 0.1.0 (2026-12-08)

- First release of the crate `ricemath-sampling` on crates.io. It has all the samplers that this page lists.

## Help

Report a problem or ask a question on the [issues page](https://github.com/ricemath/ricemath-sampling/issues).

## Technical notes

These notes are for people who work on the library.

- FFI::Platypus calls the same shared C library that C callers use. Perl handles arguments, callbacks and buffers. Rust computes the samples.
- For a local Perl installation, run `perl Makefile.PL`, `make`, `make test` and `make install` in the `perl/` folder of a separate copy of the repository. The tests use the sibling documents and tables, and `RICEMATH_SAMPLING_LIB` must hold the absolute path of the library. The Perl tarball does not contain the C library.
- The C library stores no state between calls. Keep callbacks and mutable buffers separate for concurrent calls, and use one random source per thread.
- See [the C page](https://github.com/ricemath/ricemath-sampling/blob/main/docs/c-api.md) for domains, buffer lengths and integer widths.

### Lint and tests

Run `tools/gate.sh` from the repository root. Its Perl steps are:

- `perl -Iperl/lib -c` for every Perl source, plus `podchecker` for modules.
  Syntax checks need neither FFI::Platypus nor the C library; running the example
  needs both.
- `perlcritic --profile perl/.perlcriticrc` at severity 3 when installed.
- `perltidy --profile=perl/.perltidyrc -st` compared with each source when installed.
- Build the release C library and Rust fixture-result stream, then
  `prove -I perl/lib -r perl/t` when FFI::Platypus and Test2::V0 are installed.

Test2::V0 is a test dependency only. A lint exception must use the exact form
`## no critic (Policy::Name) -- reason`, with a named policy and a specific reason.
The gate checks that form. The gate ends with `GATE GREEN` on success.

`perl/t/20-docs.t` runs the example, compares every output line with the marked
block below, checks the Perl block against the script, and checks every name in
`@EXPORT_OK`. `perl/t/21-dist.t` copies the manifest files into a temporary
directory outside the checkout, then runs `perl Makefile.PL`, `make distcheck`
and `make dist`. It checks that a nonempty tarball was made and removes the
temporary directory automatically. It skips with a reason if `make` is absent.
No MakeMaker files or tarballs are left in the source tree.

`perl/t/20-docs.t` runs the example of the Quick start and compares each output line with the marked block. It also runs each example block of the Functions section in its own process and compares its output with the block after it.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-sampling/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-sampling/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
