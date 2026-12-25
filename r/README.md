# sampling, for R

**Languages:** [Rust](https://github.com/ricemath/ricemath-sampling/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-sampling/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-sampling/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-sampling/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-sampling/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-sampling/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-sampling/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-sampling/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-sampling/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-sampling/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-sampling/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-sampling/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-sampling/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-sampling/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-sampling/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-sampling/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-sampling/blob/main/docs/pages/under-construction.md#vb) | [COBOL](https://github.com/ricemath/ricemath-sampling/blob/main/cobol/README.md)

This library makes random numbers and random samples. A computer cannot roll a die, so it needs a method to make numbers that look random. This package lets you use the library from R. You can draw from many patterns, such as the normal pattern, shuffle a list, pick items with unequal chances, and spread points for a study.

## Install

You need R 4.0 or later, a C compiler and Rust (`cargo`).

1. Get the source code from https://github.com/ricemath/ricemath-sampling
2. Open a terminal in the top folder of the source code.
3. Build the C library: `cargo build --release -p ricemath-sampling-capi`
4. Install the package:

```sh
RICEMATH_SAMPLING_INCLUDE="$PWD/capi/include" \
RICEMATH_SAMPLING_ARCHIVE="$PWD/target/release/libricemath_sampling_capi.a" \
R CMD INSTALL r
```

## One complete example

```r
library(ricemathsampling)

rng <- rm_rng_splitmix(2026)
heights <- replicate(3, rm_normal(170, 10, rng))
print(round(heights, 2))

die <- rm_u64_to_number(rm_uniform_below(6, rng)) + 1
print(die)

cards <- rm_u64_to_number(rm_shuffle(1:5, rng))
print(cards)
```

Output:

```text
[1] 149.82 161.59 179.62
[1] 3
[1] 1 2 5 3 4
```

## Random sources

Each draw needs a random source. You make it first.

- `rm_rng_splitmix(seed)`: a source that starts from a whole number. The same seed gives the same results.
- `rm_rng_words(words)`: a source that gives back the 64-bit words that you list, in order.
- `rm_words_left(rng)`: how many words a word source still has.

The library does not check the quality of a source.

Large whole numbers (64 bits) come back as hex text of 16 digits. `rm_u64_to_number(x)` changes such text into a number. It is exact up to 2^53. `rm_version()` gives the version of the C library as text.

Use `single = TRUE` to work in 32-bit numbers. Positions in a list are counted from 0.

## How to read an error

When an input is not allowed, the function stops with an R error of class `ricemath_error`. R keeps running. The error has these parts:

- `message`: the function name and what was wrong.
- `status`: the status number of the C library.
- `kind` and `kind_name`: the type of the problem.
- `field`: the name of the input that was wrong, when there is one.
- `reason`: more words about the problem.

```r
e <- tryCatch(rm_exponential(-1, rm_rng_splitmix(1)), ricemath_error = function(e) e)
conditionMessage(e)
e$field
```

Output:

```text
[1] "exponential: must be finite and positive"
[1] "rate"
```

A wrong R type, such as text where a number is needed, also gives an R error.

## Functions

## Uniform numbers and shuffles

### uniform_open

`rm_uniform_open(bits, single = FALSE)`

**In plain words:** Gives you one random number between 0 and 1, never 0 and never 1. Use it when you need a plain random fraction.

**Inputs:**

- `bits` (64 random bits, any value): the random bits to turn into a number.

**Result:** A number strictly between 0 and 1.

**It fails when:** It never fails.

### uniform_fine

`rm_uniform_fine(rng, single = FALSE)`

**In plain words:** Gives you one random number between 0 and 1, with fine detail near 0. Use it when very small values must also occur.

**Inputs:**

- `rng` (random source): gives 64 random bits each time you ask. You choose it. The library does not check its quality.

**Result:** A number above 0 and below 1. Very small values occur with the right chance.

**It fails when:** It never fails.

### uniform_below

`rm_uniform_below(n, rng)`

**In plain words:** Gives you a random whole number from 0 up to, but not including, n. Use it to roll a die or to pick a random position in a list.

**Inputs:**

- `n` (a count, whole number): how many values to pick from. Allowed: 1 or more.
- `rng` (random source): gives 64 random bits each time you ask. You choose it. The library does not check its quality.

**Result:** A whole number from 0 to n minus 1. Each value has the same chance.

**It fails when:** `n` is 0. It also fails if the random source keeps giving bad bits (a source that repeats one value).

### shuffle

`rm_shuffle(items, rng)`

**In plain words:** Puts the items of a list in a random order. Use it to deal cards or to mix test data.

**Inputs:**

- `items` (64-bit items: numbers up to 2^53 or hex text).
- `rng`: a random source.

**Result:** A new list with the same items in a random order, as hex text.

**It fails when:** The list length does not fit in a 64-bit count, or the random source is bad.

## Waiting times, lifetimes and heavy tails

### exponential

`rm_exponential(rate, rng, single = FALSE)`

**In plain words:** Gives you a random waiting time between events that arrive at a steady average rate. Use it for the time until the next phone call or the next failure.

**Inputs:**

- `rate` (events per unit of time): how often events come. Allowed: finite and above 0.
- `rng` (random source): gives 64 random bits each time you ask. You choose it. The library does not check its quality.

**Result:** A time above 0. Its average is 1 divided by the rate.

**It fails when:** An input is outside its range, or the result is too large for the number type, or the random source is bad.

### weibull

`rm_weibull(shape, scale, rng, single = FALSE)`

**In plain words:** Gives you a random lifetime of a part that wears out or fails early. Use it to model how long a machine part lasts.

**Inputs:**

- `shape` (no unit): below 1 means early failures, above 1 means wear out. Allowed: finite and above 0.
- `scale` (same unit as the result): a typical lifetime. Allowed: finite and above 0.
- `rng` (random source): gives 64 random bits each time you ask. You choose it. The library does not check its quality.

**Result:** A lifetime above 0.

**It fails when:** An input is outside its range, or the result is too large for the number type, or the random source is bad.

### gumbel

`rm_gumbel(location, scale, rng, single = FALSE)`

**In plain words:** Gives you a random value for the largest of many things, such as the highest flood in a year. Use it to model extremes.

**Inputs:**

- `location` (any unit): the most likely value. Allowed: any finite number.
- `scale` (same unit): the spread. Allowed: finite and above 0.
- `rng` (random source): gives 64 random bits each time you ask. You choose it. The library does not check its quality.

**Result:** Any finite number.

**It fails when:** An input is outside its range, or the result is too large for the number type, or the random source is bad.

### logistic

`rm_logistic(location, scale, rng, single = FALSE)`

**In plain words:** Gives you a random value with a bell shape that has longer tails than the normal bell. Use it for noise with some far values.

**Inputs:**

- `location` (any unit): the centre. Allowed: any finite number.
- `scale` (same unit): the spread. Allowed: finite and above 0.
- `rng` (random source): gives 64 random bits each time you ask. You choose it. The library does not check its quality.

**Result:** Any finite number.

**It fails when:** An input is outside its range, or the result is too large for the number type, or the random source is bad.

### cauchy

`rm_cauchy(location, scale, rng, single = FALSE)`

**In plain words:** Gives you random values that are often near the centre but sometimes very far from it. Use it to test code against wild outliers.

**Inputs:**

- `location` (any unit): the centre. Allowed: any finite number.
- `scale` (same unit): the spread. Allowed: finite and above 0.
- `rng` (random source): gives 64 random bits each time you ask. You choose it. The library does not check its quality.

**Result:** Any finite number. The average of many results does not settle.

**It fails when:** An input is outside its range, or the result is too large for the number type, or the random source is bad.

### pareto

`rm_pareto(shape, scale, rng, single = FALSE)`

**In plain words:** Gives you a random size where small sizes are common and huge sizes are rare. Use it for income, city size or file size.

**Inputs:**

- `shape` (no unit): a higher value makes huge sizes rarer. Allowed: finite and above 0.
- `scale` (same unit as the result): the smallest possible size. Allowed: finite and above 0.
- `rng` (random source): gives 64 random bits each time you ask. You choose it. The library does not check its quality.

**Result:** A number at or above the scale.

**It fails when:** An input is outside its range, or the result is too large for the number type, or the random source is bad.

### von_mises

`rm_von_mises(location, concentration, rng, single = FALSE)`

**In plain words:** Gives you a random direction on a circle, as an angle in radians. Most angles fall near `location`. A larger `concentration` keeps them closer.

**Inputs:**

- `location` (radians): the most likely angle. Allowed: any finite number.
- `concentration` (no unit): how tight the angles are. Allowed: from 0 to 1e15. 0 gives an angle with no preferred side.
- `rng` (random source): gives 64 random bits each time you ask. You choose it. The library does not check its quality.

**Result:** An angle in radians, above -pi and at most pi.

**It fails when:** `location` is not finite, or `concentration` is below 0, not finite or above 1e15. R raises an error of class `ricemath_error`. Its `field` says which input is wrong. A random source with no word left gives a plain R error.

**Example:**

```r
rng <- rm_rng_splitmix(7)
x <- rm_von_mises(0, 2, rng)
print(x > -pi && x <= pi)
```

Output:

```text
[1] TRUE
```

## Normal and related numbers

### standard_normal

`rm_standard_normal(rng, single = FALSE)`

**In plain words:** Gives you a random number from the bell curve with centre 0 and spread 1. Use it as noise or as a building block.

**Inputs:**

- `rng` (random source): gives 64 random bits each time you ask. You choose it. The library does not check its quality.

**Result:** A finite number. Most results are between -3 and 3.

**It fails when:** The random source is bad.

### normal

`rm_normal(mean, standard_deviation, rng, single = FALSE)`

**In plain words:** Gives you a random number from a bell curve with the centre and spread that you choose. Use it for heights, measurement errors or noise.

**Inputs:**

- `mean` (any unit): the centre. Allowed: any finite number.
- `standard_deviation` (same unit): the spread. Allowed: finite and 0 or more.
- `rng` (random source): gives 64 random bits each time you ask. You choose it. The library does not check its quality.

**Result:** A finite number.

**It fails when:** An input is outside its range, the result is too large, or the random source is bad.

### normal_tail

`rm_normal_tail(a, rng, single = FALSE)`

**In plain words:** Gives you a random number from the bell curve that is known to be above a limit. Use it to study rare, large values.

**Inputs:**

- `a` (same unit as the result, in standard deviations): the limit. Allowed: finite, from 0 to 2^32.

**Result:** A number at or above `a`.

**It fails when:** `a` is not finite, is below 0 or is above 2^32. Or the random source is bad.

### normal_truncated

`rm_normal_truncated(lower, upper, rng, single = FALSE)`

**In plain words:** Gives you a standard normal number that stays in a range.

**Inputs:**

- `lower`, `upper` (standard deviations): the ends of the range. They may be infinite.
- `rng`: a random source.

**Result:** One number from `lower` to `upper`.

**It fails when:** The range is not valid.

### normal_between

`rm_normal_between(mean, std_dev, lower, upper, rng, single = FALSE)`

**In plain words:** Gives you a normal number with your mean and spread that stays in a range.

**Inputs:**

- `mean`, `std_dev`, `lower`, `upper` (all in the unit of your data): `std_dev` is above 0.
- `rng`: a random source.

**Result:** One number from `lower` to `upper`.

**It fails when:** `mean` is not finite, `std_dev` is not above 0, or the range is not valid.

### cholesky_lower

`rm_cholesky_lower(covariance, n, lower_len = n * n, single = FALSE)`

**In plain words:** Prepares a covariance table for `rm_multivariate_normal`.

**Inputs:**

- `covariance` (squared unit of your data): an `n` by `n` table, row after row.
- `n` (a count): the number of rows.

**Result:** The lower factor, `n * n` numbers, row after row.

**It fails when:** The table is not positive definite or a length is wrong.

### multivariate_normal

`rm_multivariate_normal(mean, lower, out_len, rng, single = FALSE)`

**In plain words:** Gives you several normal numbers that are linked to each other.

**Inputs:**

- `mean` (unit of your data): one number for each value.
- `lower`: the result of `rm_cholesky_lower`.
- `out_len` (a count): the length of `mean`.
- `rng`: a random source.

**Result:** A list of numbers that vary together.

**It fails when:** An input is not finite or a length is wrong.

### unit_sphere

`rm_unit_sphere(out_len, rng, single = FALSE)`

**In plain words:** Gives you a random direction.

**Inputs:**

- `out_len` (a count): the number of dimensions, 1 or more.
- `rng`: a random source.

**Result:** A point at distance 1 from the middle.

**It fails when:** `out_len` is 0 or too large.

### unit_ball

`rm_unit_ball(out_len, rng, single = FALSE)`

**In plain words:** Gives you a random point inside a ball.

**Inputs:**

- `out_len` (a count): the number of dimensions, 1 or more.
- `rng`: a random source.

**Result:** A point at distance 1 or less from the middle.

**It fails when:** `out_len` is 0 or too large.

## Gamma, beta and related numbers

### gamma

`rm_gamma(shape, scale, rng, single = FALSE)`

**In plain words:** Gives you a random waiting time until several events have happened. Use it for the total time of a few steps.

**Inputs:**

- `shape` (no unit): how many events, can be a fraction. Allowed: finite and above 0.
- `scale` (unit of the result): the time for one event. Allowed: finite and above 0.
- `rng` (random source): gives 64 random bits each time you ask. You choose it. The library does not check its quality.

**Result:** A number above 0.

**It fails when:** An input is outside its range, the result is too large for the number type, or the random source is bad.

### beta

`rm_beta(a, b, rng, single = FALSE)`

**In plain words:** Gives you a random fraction between 0 and 1. Use it to model a unknown rate, such as a click rate, with a prior belief.

**Inputs:**

- `a` (no unit): the first shape. Allowed: finite and above 0.
- `b` (no unit): the second shape. Allowed: finite and above 0.
- `rng` (random source): gives 64 random bits each time you ask. You choose it. The library does not check its quality.

**Result:** A number from 0 to 1.

**It fails when:** An input is outside its range, the result is too large for the number type, or the random source is bad.

### chi_squared

`rm_chi_squared(degrees_of_freedom, rng, single = FALSE)`

**In plain words:** Gives you a random number that behaves like a sum of squared bell-curve numbers. Use it to test how large a spread is.

**Inputs:**

- `degrees_of_freedom` (a count, may be a fraction): how many squares. Allowed: finite and above 0.
- `rng` (random source): gives 64 random bits each time you ask. You choose it. The library does not check its quality.

**Result:** A number above 0.

**It fails when:** An input is outside its range, the result is too large for the number type, or the random source is bad.

### student_t

`rm_student_t(degrees_of_freedom, rng, single = FALSE)`

**In plain words:** Gives you a random number from the t shape, a bell curve with heavy tails. Use it for small samples or for noise with outliers.

**Inputs:**

- `degrees_of_freedom` (a count, may be a fraction): a low value gives heavier tails. Allowed: finite and above 0.
- `rng` (random source): gives 64 random bits each time you ask. You choose it. The library does not check its quality.

**Result:** A finite number.

**It fails when:** An input is outside its range, the result is too large for the number type, or the random source is bad.

### fisher_f

`rm_fisher_f(d1, d2, rng, single = FALSE)`

**In plain words:** Gives you a ratio of two scaled spreads, used to compare variances.

**Inputs:**

- `d1`, `d2` (degrees of freedom, no unit): both above 0.
- `rng`: a random source.

**Result:** A number of 0 or more.

**It fails when:** `d1` or `d2` is not finite and above 0, or there is no value to give.

### dirichlet

`rm_dirichlet(alpha, rng, single = FALSE)`

**In plain words:** Splits a whole into random shares.

**Inputs:**

- `alpha` (numbers, no unit): one number above 0 for each part.
- `rng`: a random source.

**Result:** A list of shares that add to 1.

**It fails when:** `alpha` is empty or has a number that is not above 0.

## Yes or no draws and counts

### bernoulli

`rm_bernoulli(p, rng, single = FALSE)`

**In plain words:** Gives you true or false, where true has the chance that you set. Use it for a coin flip or for a yes or no event.

**Inputs:**

- `p` (chance, no unit): the chance of true. Allowed: finite, from 0 to 1.
- `rng` (random source): gives 64 random bits each time you ask. You choose it. The library does not check its quality.

**Result:** true or false.

**It fails when:** `p` is not finite or is outside 0 to 1.

### bernoulli_ratio

`rm_bernoulli_ratio(numerator, denominator, rng)`

**In plain words:** Gives you true or false, where the chance is a fraction of two whole numbers. Use it when the chance is exact, such as 3 in 7.

**Inputs:**

- `numerator` (whole number): the top of the fraction. Allowed: 0 up to the denominator.
- `denominator` (whole number): the bottom. Allowed: 1 or more.
- `rng` (random source): gives 64 random bits each time you ask. You choose it. The library does not check its quality.

**Result:** true or false. The chance of true is exactly numerator divided by denominator.

**It fails when:** The denominator is 0, or the numerator is above the denominator.

### geometric

`rm_geometric(p, rng, single = FALSE)`

**In plain words:** Gives you the number of failures before the first success. Use it to count how many tries you need.

**Inputs:**

- `p` (chance, no unit): the chance of success in one try. Allowed: finite, above 0, up to 1.
- `rng` (random source): gives 64 random bits each time you ask. You choose it. The library does not check its quality.

**Result:** A whole number, 0 or more.

**It fails when:** `p` is not finite, is 0 or is above 1. Or the random source is bad.

### poisson

`rm_poisson(mean, rng, single = FALSE)`

**In plain words:** Counts random events in a fixed time.

**Inputs:**

- `mean` (events per interval): 0 or more.
- `rng`: a random source.

**Result:** A count, as hex text.

**It fails when:** `mean` is negative, not finite or too large.

### binomial

`rm_binomial(n, p, rng, single = FALSE)`

**In plain words:** Counts successes in a fixed number of tries.

**Inputs:**

- `n` (a count): the number of tries.
- `p` (chance, 0 to 1): the chance of success in one try.
- `rng`: a random source.

**Result:** A count of successes, as hex text.

**It fails when:** `p` is not from 0 to 1, or `n` is too large.

### hypergeometric

`rm_hypergeometric(population, successes, draws, rng)`

**In plain words:** Counts marked items when you draw without putting them back.

**Inputs:**

- `population`, `successes`, `draws` (counts): `successes` and `draws` are at most `population`, which is below 2^32.
- `rng`: a random source.

**Result:** A count of marked items taken, as hex text.

**It fails when:** A count is out of its range.

### multinomial

`rm_multinomial(n, weights, out_len, rng, single = FALSE)`

**In plain words:** Shares a number of tries among several groups by chance.

**Inputs:**

- `n` (a count): the number of tries.
- `weights` (numbers, no unit): the chance weight of each group, 0 or more, not all 0.
- `out_len` (a count): the length of `weights`.
- `rng`: a random source.

**Result:** One count for each group, as hex text.

**It fails when:** The weights are not valid or a length is wrong.

## Weighted picks

### alias_build

`rm_alias_build(weights)`

**In plain words:** Prepares a table so that you can pick items with unequal chances very fast. Use it once, then pick many times.

**Inputs:**

- `weights` (whole numbers, no unit): the weight of each item, not all 0.

**Result:** A list: `result` (the sum of the weights), `threshold`, `alias` and `work`.

**It fails when:** The weights are empty, too many, or have a sum of 0 or too large. Or a list has the wrong length.

### alias_sample

`rm_alias_sample(threshold, alias, total, rng)`

**In plain words:** Picks one item from a prepared table. An item with a higher weight comes more often. Use it for a loaded die or a lottery.

**Inputs:**

- `threshold`, `alias`: the table from `rm_alias_build`.
- `total`: the `result` of `rm_alias_build`.
- `rng`: a random source.

**Result:** The position of the picked item, counted from 0.

**It fails when:** The table is empty, the lists differ in length, `total` is 0, or the table has a bad index. Or the random source is bad.

### alias_weights_from_float

`rm_alias_weights_from_float(weights, single = FALSE)`

**In plain words:** Changes decimal weights into whole-number weights.

**Inputs:**

- `weights` (numbers, no unit): 0 or more, not all 0.

**Result:** Whole-number weights and the number of weights that lost small parts.

**It fails when:** A weight is negative or not finite, or all weights are 0.

### alias_build_float

`rm_alias_build_float(weights, single = FALSE)`

**In plain words:** Prepares a pick table from decimal weights.

**Inputs:**

- `weights` (numbers, no unit): 0 or more, not all 0.

**Result:** The whole-number weights and the table.

**It fails when:** A weight is negative or not finite, or all weights are 0.

## Samples of a list or a stream

### choose_sorted

`rm_choose_sorted(n, out_len, rng)`

**In plain words:** Picks k different numbers from 0 up to n minus 1, in increasing order. Use it to choose a random sample without repeats.

**Inputs:**

- `n` (a count): the size of the set to choose from.
- `out_len` (a count): how many to choose, at most `n`.
- `rng`: a random source.

**Result:** The chosen positions, counted from 0, in order, as hex text.

**It fails when:** The length of `out` is above `n`, or the random source is bad.

### reservoir_offer

`rm_reservoir_offer(items, seen, item, rng)`

**In plain words:** Keeps a fair random sample of a stream when you do not know how long the stream is. Call it once for each item.

**Inputs:**

- `items`: the sample that you have now.
- `seen` (a count): items seen before this one.
- `item`: the new item.
- `rng`: a random source.

**Result:** A list: `items` (the new sample) and `seen` (the new count).

**It fails when:** `items` is empty, or `seen` is at the largest 64-bit number. Or the random source is bad.

### weighted_reservoir_offer

`rm_weighted_reservoir_offer(items, keys, len, item, weight, rng, single = FALSE)`

**In plain words:** Keeps a random sample of a stream where some items count more than others. Call it once for each item with its weight.

**Inputs:**

- `items`, `keys`, `len`: the sample that you have now. Start with `len` of 0.
- `item`: the new item.
- `weight` (no unit): the chance weight of the new item.
- `rng`: a random source.

**Result:** A list: `items`, `keys` and `len` (the new sample).

**It fails when:** `items` is empty, `keys` has a different length, `len` is too large, or `weight` is not finite or is below 0.

### reservoir_skip_start

`rm_reservoir_skip_start(k, rng, single = FALSE)`

**In plain words:** Starts a fast way to sample a long stream.

**Inputs:**

- `k` (a count): the size of the sample, 1 or more.
- `rng`: a random source.

**Result:** A weight number to keep for `rm_reservoir_skip_next`.

**It fails when:** `k` is 0.

### reservoir_skip_next

`rm_reservoir_skip_next(k, w, rng, single = FALSE)`

**In plain words:** Tells you how many items of the stream to skip.

**Inputs:**

- `k` (a count): the same size as at the start.
- `w` (no unit): the weight from the last step, between 0 and 1.
- `rng`: a random source.

**Result:** A list: `w` (the new weight), `result` (items to skip) and `slot` (the place to fill, counted from 0).

**It fails when:** `k` is 0, or `w` is not between 0 and 1.

## Spread designs

### stratified

`rm_stratified(out_len, rng, single = FALSE)`

**In plain words:** Splits the range 0 to 1 into equal parts and puts one random point in each part. Use it to cover a range evenly.

**Inputs:**

- `out_len` (a count): the number of points.
- `rng`: a random source.

**Result:** A list of numbers from 0 to 1, one in each equal slice.

**It fails when:** The length of `out` is 0 or 2^32 or more.

### latin_hypercube

`rm_latin_hypercube(n, out_len, rng, single = FALSE)`

**In plain words:** Makes random points in several dimensions so that each dimension is covered evenly. Use it to plan computer experiments.

**Inputs:**

- `n` (a count): the number of points.
- `out_len` (a count): `n` times the number of dimensions.
- `rng`: a random source.

**Result:** The points, one after another, each value from 0 to 1.

**It fails when:** `n` is outside its range, `out` has the wrong length, or `perm` is not of length `n`.

### latin_hypercube_centered

`rm_latin_hypercube_centered(n, out_len, rng, single = FALSE)`

**In plain words:** Spreads points so that each one is in the middle of its own slice.

**Inputs:**

- `n` (a count): the number of points.
- `out_len` (a count): `n` times the number of dimensions.
- `rng`: a random source.

**Result:** The points, one after another, each value from 0 to 1.

**It fails when:** A size is not valid.

### jittered_grid

`rm_jittered_grid(k, d, rng, single = FALSE, out_len = k^d * d)`

**In plain words:** Puts one random point in each cell of a grid.

**Inputs:**

- `k` (a count): cells along each side.
- `d` (a count): dimensions.
- `rng`: a random source.

**Result:** The points, one after another, each value from 0 to 1.

**It fails when:** A size is not valid.

## Release notes

- 0.1.1: first release of the R package.

## Source

The source folder of this package: https://github.com/ricemath/ricemath-sampling/tree/main/r

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-sampling/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-sampling/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
