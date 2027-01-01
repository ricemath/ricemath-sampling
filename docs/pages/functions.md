# ricemath-sampling

**Languages:** [Rust](https://github.com/ricemath/ricemath-sampling/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-sampling/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-sampling/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-sampling/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-sampling/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-sampling/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-sampling/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-sampling/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-sampling/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-sampling/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-sampling/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-sampling/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-sampling/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-sampling/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-sampling/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-sampling/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-sampling/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-sampling/blob/main/cobol/README.md)

## In plain words

This library makes random numbers for you. It turns the raw bits of a <abbr title="The part of your program that gives raw random bits. You write it or take it from another library.">random source</abbr> into numbers with the [pattern of chances](https://en.wikipedia.org/wiki/Probability_distribution) that you choose.

**What you can do with it:**

- Roll a die or pick a random position: [uniform_below](#uniform_below). Mix a list into a random order: [shuffle](#shuffle).
- Make noise or errors with a bell-curve pattern: [standard_normal](#standard_normal), [normal](#normal). Study only the rare large values: [normal_tail](#normal_tail).
- Make waiting times and lifetimes: [exponential](#exponential), [weibull](#weibull). Model sizes with a heavy tail: [pareto](#pareto), [cauchy](#cauchy).
- Make the values that statistics tests need: [chi_squared](#chi_squared), [student_t](#student_t), [beta](#beta), [gamma](#gamma).
- Flip a coin with an exact chance: [bernoulli](#bernoulli), [bernoulli_ratio](#bernoulli_ratio). Count the failures before the first success: [geometric](#geometric).
- Pick items with unequal chances: [alias_build](#alias_build), then [alias_sample](#alias_sample). Pick k different numbers: [choose_sorted](#choose_sorted).
- Keep a fair sample of a stream: [reservoir_offer](#reservoir_offer), [weighted_reservoir_offer](#weighted_reservoir_offer).
- Spread sample points evenly over a range or a box: [stratified](#stratified), [latin_hypercube](#latin_hypercube).

**Who uses it:**

- Reliability engineers: they draw failure times from a [Weibull distribution](https://en.wikipedia.org/wiki/Weibull_distribution) to test how long a machine part lasts.
- Hydrologists: they draw yearly flood peaks from a [Gumbel distribution](https://en.wikipedia.org/wiki/Gumbel_distribution) to plan for rare floods.
- Scientists who run computer experiments: they use a Latin hypercube to cover many input settings with few runs.
- Data scientists: they draw a fair sample from a data stream of unknown length with a reservoir.
- Software testers: they make bell-curve data and wild outliers to test a program.

**Main topics:**

- [Pseudo-random number generation](https://en.wikipedia.org/wiki/Pseudorandom_number_generator): you supply the random source. The library turns its bits into samples.
- [Probability distributions](https://en.wikipedia.org/wiki/Probability_distribution): each function draws from one named pattern of chances.
- [Inverse transform sampling](https://en.wikipedia.org/wiki/Inverse_transform_sampling): a plain random fraction becomes a sample of a chosen pattern.
- [Normal distribution](https://en.wikipedia.org/wiki/Normal_distribution): the bell curve, made with the [ziggurat algorithm](https://en.wikipedia.org/wiki/Ziggurat_algorithm).
- [Rejection sampling](https://en.wikipedia.org/wiki/Rejection_sampling): the method makes candidates and drops the wrong ones. The gamma family uses it.
- [Bernoulli trials](https://en.wikipedia.org/wiki/Bernoulli_trial): yes or no events and counts of them.
- [Alias method](https://en.wikipedia.org/wiki/Alias_method): fast picks with unequal chances from an exact table of whole numbers.
- [Reservoir sampling](https://en.wikipedia.org/wiki/Reservoir_sampling): a fair sample of a stream.
- [Stratified sampling](https://en.wikipedia.org/wiki/Stratified_sampling) and the [Latin hypercube](https://en.wikipedia.org/wiki/Latin_hypercube_sampling): sample points that cover a range evenly.

**A small example.** The library takes the random bits from a source that you write. With the word `3 << 62` (that is 3/4 of the way through the range of 64-bit words), `uniform_below(10, ...)` gives `7`, because 10 times 3/4 is 7.5 and the whole part is 7. With the word `1 << 63` for every call, `shuffle` turns `[1, 2, 3]` into `[1, 3, 2]`. Both results come from the examples in the rustdoc of the library.

```rust
use ricemath_sampling::{RandomSource, uniform_below};
struct ThreeQuarters;
impl RandomSource for ThreeQuarters {
    fn next_u64(&mut self) -> u64 { 3 << 62 }
}
assert_eq!(uniform_below(10, &mut ThreeQuarters), Ok(7));
```

The numbers are exact. A function that cannot give a valid result returns an error, so it never fails without telling you.

## Words to know

For functions with number forms, `name` takes `f64`, `name_f32` takes `f32` and rounds once, `name_u` takes measured numbers, and `name_ratio` takes integers and exact ratios. For example, `name(0.5)` gives `0.5` as an `f64`; `name_f32(0.5)` gives `0.5` as an `f32`; `name_u(3)` uses measured value `3`; and `name_ratio((1, 2))` uses the exact ratio `1/2`. A ratio result is exact when the function's formula is exact. An integer that `f64` cannot hold is an error instead of being rounded. The complete list is in `docs/number-forms.tsv`.

Each term has a link to its article, or a hover definition (hold the mouse over the dotted word).

- **<abbr title="The part of your program that gives raw random bits. You write it or take it from another library. This library has no source of its own.">Random source</abbr>:** the part that gives raw random bits. You supply it. The library turns the bits into useful numbers. See [pseudo-random number generator](https://en.wikipedia.org/wiki/Pseudorandom_number_generator).
- **[Bit](https://en.wikipedia.org/wiki/Bit):** one yes or no value. A computer stores numbers as bits.
- **<abbr title="A whole number that uses 64 bits. It runs from 0 to 18,446,744,073,709,551,615.">64-bit word</abbr>:** one call of the random source gives one word of 64 random bits.
- **[Probability distribution](https://en.wikipedia.org/wiki/Probability_distribution):** the pattern of how often each value comes. For example, most people are of middle height. This page says "distribution" or "pattern".
- **[Normal distribution](https://en.wikipedia.org/wiki/Normal_distribution) (bell curve):** a pattern where values near the centre are common and far values are rare.
- **[Mean](https://en.wikipedia.org/wiki/Mean):** the centre value of a pattern.
- **[Standard deviation](https://en.wikipedia.org/wiki/Standard_deviation):** how far values are from the centre, on average.
- **[Tail](https://en.wikipedia.org/wiki/Heavy-tailed_distribution):** the far ends of a pattern, where rare values are. A heavy tail means that large values still come often.
- **[Outlier](https://en.wikipedia.org/wiki/Outlier):** a value that is far from the others.
- **[Inversion](https://en.wikipedia.org/wiki/Inverse_transform_sampling):** a method that turns a plain random fraction into a value of a chosen pattern.
- **[Rejection method](https://en.wikipedia.org/wiki/Rejection_sampling):** a method that makes candidates and throws away the wrong ones.
- **[Ziggurat](https://en.wikipedia.org/wiki/Ziggurat_algorithm):** a fast method for bell-curve numbers. It cuts the bell into layers.
- **[Alias table](https://en.wikipedia.org/wiki/Alias_method):** a prepared table for fast picks with unequal chances.
- **[Reservoir](https://en.wikipedia.org/wiki/Reservoir_sampling):** a small list that keeps a fair sample of a stream.
- **<abbr title="Items that come one at a time, and you do not know how many will come.">Stream</abbr>:** items that come one at a time, with unknown total.
- **[Latin hypercube](https://en.wikipedia.org/wiki/Latin_hypercube_sampling):** a set of points that covers each dimension evenly.
- **[Stratum](https://en.wikipedia.org/wiki/Stratified_sampling) (part):** one of the equal parts of a range. The page also says "part" for it.
- **<abbr title="The function changes the list that you give it. It does not make a new list.">In place</abbr>:** the function changes your list and does not make a new one.
- **[Degrees of freedom](https://en.wikipedia.org/wiki/Degrees_of_freedom_(statistics)):** a number that sets the shape of a chi-squared or t pattern.
- **[Floating-point number](https://en.wikipedia.org/wiki/Floating-point_arithmetic):** the computer's number type with a decimal point. The library works in `f64` (about 16 digits) or `f32` (about 7 digits).
- **[Permutation](https://en.wikipedia.org/wiki/Permutation):** one order of the items of a list.
- **[Cumulative distribution function](https://en.wikipedia.org/wiki/Cumulative_distribution_function):** the chance that a value is at or below a given number. The page says "cumulative chance".

## How the parts fit together

![A map of the function groups: the random source feeds the uniform values, and six groups of samplers build on them](../images/sampling-call-map.svg)

- **Start with a random source.** You write a type with `next_u64`. Every function that has an `rng` input takes it.
- **Uniform values come first.** [uniform_open](#uniform_open) turns one word that you give into a fraction. [uniform_fine](#uniform_fine) and [uniform_below](#uniform_below) draw the words themselves. [shuffle](#shuffle) calls `uniform_below`.
- **Inversion functions** ([exponential](#exponential), [weibull](#weibull), [gumbel](#gumbel), [logistic](#logistic), [cauchy](#cauchy), [pareto](#pareto)) draw one fine uniform value and turn it into a sample. [exponential](#exponential), [weibull](#weibull) and [pareto](#pareto) are close relatives.
- **Bell-curve functions:** [standard_normal](#standard_normal) is the base. [normal](#normal) moves and scales it. [normal_tail](#normal_tail) gives only values above a limit.
- **The gamma family** starts from [gamma](#gamma). [beta](#beta) and [chi_squared](#chi_squared) call it. [student_t](#student_t) uses a chi-squared value and a standard normal value.
- **Trials:** [bernoulli](#bernoulli) for a float chance, [bernoulli_ratio](#bernoulli_ratio) for a chance that is a fraction of whole numbers, [geometric](#geometric) to count the failures before a success.
- **Weighted choice:** call [alias_build](#alias_build) once, then [alias_sample](#alias_sample) as often as you like. For one trial with a ratio use `bernoulli_ratio`.
- **Subsets and streams:** [choose_sorted](#choose_sorted) when you know the population size. [reservoir_offer](#reservoir_offer) when you do not. [weighted_reservoir_offer](#weighted_reservoir_offer) when the items have weights.
- **Even coverage:** [stratified](#stratified) for one dimension, [latin_hypercube](#latin_hypercube) for several.
- **Batch functions** (Rust only) do the same as the single functions on whole lists of words.

The alias table that [alias_build](#alias_build) makes for the weights 1, 2 and 3:

![The alias table for the weights 1, 2 and 3](../images/sampling-alias-table.svg)

[stratified](#stratified) and [latin_hypercube](#latin_hypercube) compared:

![A stratified sample in one dimension and a Latin hypercube sample in two dimensions](../images/sampling-latin-hypercube.svg)

The idea of the ziggurat method in [standard_normal](#standard_normal):

![The bell curve cut into layers, the idea of the ziggurat method](../images/sampling-ziggurat-layers.svg)

## Random numbers and shuffling

### `uniform_open`

**In plain words:** Gives you one random number between 0 and 1, never 0 and never 1. Use it when you need a plain random fraction.

**Sources:** [method note](https://github.com/ricemath/ricemath-sampling/blob/main/docs/methods/uniform.md#uniform_open); complete

**Inputs:**

- `bits` (64 random bits, any value): the random bits to turn into a number.

**Result:** A number strictly between 0 and 1.

**It fails when:** It never fails.

**Method:** Turns the bits into a fraction with exact spacing.

**More detail:** The result is a fraction on an exact grid. For `f64` it is `(2 j + 1) / 2^53`, where `j` is the top 52 bits of the word. The smallest value is 2^-53 and the largest is 1 - 2^-53, so neither 0 nor 1 comes out. For `f32` the grid uses 24 bits instead of 53. Nothing is rounded, so the same word gives the same number on every machine. The idea is a [continuous uniform distribution](https://en.wikipedia.org/wiki/Continuous_uniform_distribution) on (0, 1), cut into a fine grid.

**How it fits:** [uniform_fine](#uniform_fine) reaches much smaller values. [uniform_below](#uniform_below) gives whole numbers. [stratified](#stratified) and [latin_hypercube](#latin_hypercube) call this function.

### `uniform_fine`

**In plain words:** Gives you one random number between 0 and 1, with fine detail near 0. Use it when very small values must also occur.

**Sources:** [method note](https://github.com/ricemath/ricemath-sampling/blob/main/docs/methods/uniform.md#uniform_fine); complete

**Inputs:**

- `rng` (random source): gives 64 random bits each time you ask. You choose it. The library does not check its quality.

**Result:** A number above 0 and below 1. Very small values occur with the right chance.

**It fails when:** It never fails.

**Method:** Draws bits again to add detail, so tiny values keep their true chance.

**More detail:** The result is a [uniform](https://en.wikipedia.org/wiki/Continuous_uniform_distribution) real number between 0 and 1, cut off to the number type. Small values keep full detail, so a value near 2^-100 has all its digits. The function counts the leading zero bits of the words to find the size of the value, then one more word gives the digits. It uses two words most of the time. The smallest value is the smallest normal number of the type (`f64::MIN_POSITIVE` or `f32::MIN_POSITIVE`). The result is never 0 or 1. Subtracting it from 1 can round to 1.

**How it fits:** The inversion functions such as [exponential](#exponential) and the tail sampler [normal_tail](#normal_tail) call it, so they reach far tails. For one word and a fixed grid use [uniform_open](#uniform_open).

### `uniform_below`

**In plain words:** Gives you a random whole number from 0 up to, but not including, n. Use it to roll a die or to pick a random position in a list.

**Sources:** [method note](https://github.com/ricemath/ricemath-sampling/blob/main/docs/methods/uniform.md#uniform_below); Lemire (2019), algorithm, not read; only the publication data were checked; open gap: no source text was read; locator missing

**Inputs:**

- `n` (a count, whole number): how many values to pick from. Allowed: 1 or more.
- `rng` (random source): gives 64 random bits each time you ask. You choose it. The library does not check its quality.

**Result:** A whole number from 0 to n minus 1. Each value has the same chance.

**It fails when:** `n` is 0. It also fails if the random source keeps giving bad bits (a source that repeats one value).

**Method:** Throws away bits that would favour some values, so the result has no bias.

**More detail:** The result is a whole number from 0 to n - 1, and each has the chance 1/n exactly. The method multiplies the 64-bit word by n and keeps the high 64 bits of the 128-bit product. It then throws away the few words that would favour some values ([rejection sampling](https://en.wikipedia.org/wiki/Rejection_sampling)). A word is rejected with a chance below 1/2, and after 64 rejected words the function gives up with an error. Do not use the remainder of a word divided by n: it favours small values when n does not divide the number of words ([modulo bias](https://en.wikipedia.org/wiki/Fisher%E2%80%93Yates_shuffle#Modulo_bias)). The function draws at least one word, also when n is 1.

**How it fits:** [shuffle](#shuffle), [bernoulli_ratio](#bernoulli_ratio), [alias_sample](#alias_sample), [choose_sorted](#choose_sorted) and [reservoir_offer](#reservoir_offer) call it. For a fraction use [uniform_open](#uniform_open).

### `shuffle`

**In plain words:** Puts the items of a list in a random order. Use it to deal cards or to mix test data.

**Sources:** [method note](https://github.com/ricemath/ricemath-sampling/blob/main/docs/methods/uniform.md#shuffle); Durstenfeld (1964), algorithm, not read; only the publication data were checked; open gap: no source text was read; locator missing

**Inputs:**

- `items` (a list that you own): the list to mix. Any length that fits in a 64-bit count.
- `rng` (random source): gives 64 random bits each time you ask. You choose it. The library does not check its quality.

**Result:** Nothing. The list is changed in place. Each order has the same chance.

**It fails when:** The list length does not fit in a 64-bit count, or the random source is bad.

**Method:** Fisher and Yates method: go through the list and swap each item with a random earlier place.

**More detail:** The result is a uniform [permutation](https://en.wikipedia.org/wiki/Permutation): each of the `len!` possible orders has the same chance. The method is the [Fisher and Yates shuffle](https://en.wikipedia.org/wiki/Fisher%E2%80%93Yates_shuffle). It goes from the last place down to place 1 and swaps each item with a random place at or before it. That takes `len - 1` calls of [uniform_below](#uniform_below) and none for a list of 0 or 1 items. For example, with the word `1 << 63` for every call, `[1, 2, 3]` becomes `[1, 3, 2]`.

**How it fits:** It calls [uniform_below](#uniform_below). To pick a few items and not mix the whole list use [choose_sorted](#choose_sorted). [latin_hypercube](#latin_hypercube) calls it for each dimension.

## Waiting times, lifetimes and heavy tails

### `exponential`

**In plain words:** Gives you a random waiting time between events that arrive at a steady average rate. Use it for the time until the next phone call or the next failure.

**Sources:** [method note](https://github.com/ricemath/ricemath-sampling/blob/main/docs/methods/inversion.md#exponential); Devroye (1986), see-also, not read; only the publication data were checked; complete

**Inputs:**

- `rate` (events per unit of time): how often events come. Allowed: finite and above 0.
- `rng` (random source): gives 64 random bits each time you ask. You choose it. The library does not check its quality.

**Result:** A time above 0. Its average is 1 divided by the rate.

**It fails when:** An input is outside its range, or the result is too large for the number type, or the random source is bad.

**Method:** Turns a uniform number into a time with the inverse of the cumulative chance.

**More detail:** The result is a waiting time. It is the time between events of a [Poisson process](https://en.wikipedia.org/wiki/Poisson_point_process) that has the given rate, and its mean is 1 / rate. The method is [inverse transform sampling](https://en.wikipedia.org/wiki/Inverse_transform_sampling): the function takes a fine uniform value p and returns `-ln(p) / rate`, which inverts the cumulative chance of the [exponential distribution](https://en.wikipedia.org/wiki/Exponential_distribution). For a rate of 1 the largest result is about 709 in `f64` and about 88 in `f32`. Beware: `rate` is events per time, not the mean wait.

**How it fits:** [weibull](#weibull) with shape 1 is the same pattern. [gamma](#gamma) with shape 1 is the same pattern too. [geometric](#geometric) counts whole tries and not continuous time. It draws from [uniform_fine](#uniform_fine).

### `weibull`

**In plain words:** Gives you a random lifetime of a part that wears out or fails early. Use it to model how long a machine part lasts.

**Sources:** [method note](https://github.com/ricemath/ricemath-sampling/blob/main/docs/methods/inversion.md#weibull); Devroye (1986), see-also, not read; only the publication data were checked; complete

**Inputs:**

- `shape` (no unit): below 1 means early failures, above 1 means wear out. Allowed: finite and above 0.
- `scale` (same unit as the result): a typical lifetime. Allowed: finite and above 0.
- `rng` (random source): gives 64 random bits each time you ask. You choose it. The library does not check its quality.

**Result:** A lifetime above 0.

**It fails when:** An input is outside its range, or the result is too large for the number type, or the random source is bad.

**Method:** Turns a uniform number into a lifetime with the inverse of the cumulative chance.

**More detail:** The result is a lifetime. With shape 1 the failure rate stays constant. With shape above 1 the failure rate rises with age (wear out), and with shape below 1 it falls (early failures). The method is [inverse transform sampling](https://en.wikipedia.org/wiki/Inverse_transform_sampling): take an exponential value e and return `scale * e^(1 / shape)`, a sample of the [Weibull distribution](https://en.wikipedia.org/wiki/Weibull_distribution). The result is above 0. Take care not to swap shape and scale.

**How it fits:** [exponential](#exponential) is the case of shape 1. [gumbel](#gumbel) is the mirrored pattern of the logarithm. [pareto](#pareto) is a positive pattern with a heavier tail.

### `gumbel`

**In plain words:** Gives you a random value for the largest of many things, such as the highest flood in a year. Use it to model extremes.

**Sources:** [method note](https://github.com/ricemath/ricemath-sampling/blob/main/docs/methods/inversion.md#gumbel); Devroye (1986), see-also, not read; only the publication data were checked; complete

**Inputs:**

- `location` (any unit): the most likely value. Allowed: any finite number.
- `scale` (same unit): the spread. Allowed: finite and above 0.
- `rng` (random source): gives 64 random bits each time you ask. You choose it. The library does not check its quality.

**Result:** Any finite number.

**It fails when:** An input is outside its range, or the result is too large for the number type, or the random source is bad.

**Method:** Turns a uniform number into a value with the inverse of the cumulative chance.

**More detail:** The result models the largest of many values, such as the highest flood of a year. This is the idea of [extreme value theory](https://en.wikipedia.org/wiki/Extreme_value_theory). The method is [inverse transform sampling](https://en.wikipedia.org/wiki/Inverse_transform_sampling): the function returns `location - scale * ln(g)` for a fine uniform value g, a sample of the [Gumbel distribution](https://en.wikipedia.org/wiki/Gumbel_distribution). Here `location` is the most likely value (the mode), and not the mean. For the smallest of many values, negate the location and the result.

**How it fits:** [weibull](#weibull) is the lifetime form. [logistic](#logistic) has the same two inputs but symmetric tails.

### `logistic`

**In plain words:** Gives you a random value with a bell shape that has longer tails than the normal bell. Use it for noise with some far values.

**Sources:** [method note](https://github.com/ricemath/ricemath-sampling/blob/main/docs/methods/inversion.md#logistic); Devroye (1986), see-also, not read; only the publication data were checked; complete

**Inputs:**

- `location` (any unit): the centre. Allowed: any finite number.
- `scale` (same unit): the spread. Allowed: finite and above 0.
- `rng` (random source): gives 64 random bits each time you ask. You choose it. The library does not check its quality.

**Result:** Any finite number.

**It fails when:** An input is outside its range, or the result is too large for the number type, or the random source is bad.

**Method:** Turns a uniform number into a value with the inverse of the cumulative chance.

**More detail:** The result looks like a bell curve with heavier tails than the normal one. The method is [inverse transform sampling](https://en.wikipedia.org/wiki/Inverse_transform_sampling): with a fine uniform value p, the function returns `location + scale * (ln(p) - ln(1 - p))`, a sample of the [logistic distribution](https://en.wikipedia.org/wiki/Logistic_distribution) (the sign follows the side that the word picks). The distribution is symmetric around `location`.

**How it fits:** [normal](#normal) has lighter tails. [cauchy](#cauchy) has much heavier tails. [gumbel](#gumbel) leans to one side.

### `cauchy`

**In plain words:** Gives you random values that are often near the centre but sometimes very far from it. Use it to test code against wild outliers.

**Sources:** [method note](https://github.com/ricemath/ricemath-sampling/blob/main/docs/methods/inversion.md#cauchy); Devroye (1986), see-also, not read; only the publication data were checked; complete

**Inputs:**

- `location` (any unit): the centre. Allowed: any finite number.
- `scale` (same unit): the spread. Allowed: finite and above 0.
- `rng` (random source): gives 64 random bits each time you ask. You choose it. The library does not check its quality.

**Result:** Any finite number. The average of many results does not settle.

**It fails when:** An input is outside its range, or the result is too large for the number type, or the random source is bad.

**Method:** Turns a uniform number into a value with the inverse of the cumulative chance.

**More detail:** The result is usually near the centre, but now and then it is very far away. The distribution has no mean, so the average of many samples does not settle. `location` is the median and `scale` is the half width at half height. The method is [inverse transform sampling](https://en.wikipedia.org/wiki/Inverse_transform_sampling): the function returns `location + scale / tan(PI * p)` or its mirror for a fine uniform value p, a sample of the [Cauchy distribution](https://en.wikipedia.org/wiki/Cauchy_distribution). It also describes the ratio of two independent normal values.

**How it fits:** [student_t](#student_t) with 1 degree of freedom has the same shape. [logistic](#logistic) has much lighter tails with the same two inputs.

### `pareto`

**In plain words:** Gives you a random size where small sizes are common and huge sizes are rare. Use it for income, city size or file size.

**Sources:** [method note](https://github.com/ricemath/ricemath-sampling/blob/main/docs/methods/inversion.md#pareto); Devroye (1986), see-also, not read; only the publication data were checked; complete

**Inputs:**

- `shape` (no unit): a higher value makes huge sizes rarer. Allowed: finite and above 0.
- `scale` (same unit as the result): the smallest possible size. Allowed: finite and above 0.
- `rng` (random source): gives 64 random bits each time you ask. You choose it. The library does not check its quality.

**Result:** A number at or above the scale.

**It fails when:** An input is outside its range, or the result is too large for the number type, or the random source is bad.

**Method:** Turns a uniform number into a size with the inverse of the cumulative chance.

**More detail:** The result is a size with a power-law tail. It is never below `scale`. A larger `shape` makes huge sizes rarer. The method is [inverse transform sampling](https://en.wikipedia.org/wiki/Inverse_transform_sampling): with an exponential value e the function returns `scale * exp(e / shape)`, a sample of the [Pareto distribution](https://en.wikipedia.org/wiki/Pareto_distribution). The exponent can reach about 709 / shape in `f64` (88 / shape in `f32`), so a very small shape can overflow and give an error.

**How it fits:** The logarithm of a Pareto value over `scale` is an [exponential](#exponential) value divided by shape. [weibull](#weibull) is another positive pattern, with a lighter tail.

## Normal (bell curve) numbers

### `standard_normal`

**In plain words:** Gives you a random number from the bell curve with centre 0 and spread 1. Use it as noise or as a building block.

**Sources:** [method note](https://github.com/ricemath/ricemath-sampling/blob/main/docs/methods/normal.md#standard_normal); Marsaglia and Tsang (2000), algorithm, not read; only the publication data were checked; open gap: no source text was read; locator missing

**Inputs:**

- `rng` (random source): gives 64 random bits each time you ask. You choose it. The library does not check its quality.

**Result:** A finite number. Most results are between -3 and 3.

**It fails when:** The random source is bad.

**Method:** Ziggurat method: cut the bell into 256 layers and pick a layer. A short exact step handles the far tail.

**More detail:** The result is a sample of the [standard normal distribution](https://en.wikipedia.org/wiki/Normal_distribution#Standard_normal_distribution): mean 0 and variance 1. The method is the [ziggurat algorithm](https://en.wikipedia.org/wiki/Ziggurat_algorithm) with 256 layers. One word gives the layer, the sign and a fraction. When the point falls under the next layer up, the function returns at once. Otherwise it tests the thin edge of the layer, or, for the lowest layer, it calls [normal_tail](#normal_tail) beyond about 3.654. Results reach about 41 in `f64` and about 17 in `f32`. After 1000 rejected rounds the function gives an error.

**How it fits:** [normal](#normal) shifts and scales this value. [normal_tail](#normal_tail) gives only the far end. [gamma](#gamma) and [student_t](#student_t) call it.

### `normal`

**In plain words:** Gives you a random number from a bell curve with the centre and spread that you choose. Use it for heights, measurement errors or noise.

**Sources:** [method note](https://github.com/ricemath/ricemath-sampling/blob/main/docs/methods/normal.md#normal); complete

**Inputs:**

- `mean` (any unit): the centre. Allowed: any finite number.
- `standard_deviation` (same unit): the spread. Allowed: finite and 0 or more.
- `rng` (random source): gives 64 random bits each time you ask. You choose it. The library does not check its quality.

**Result:** A finite number.

**It fails when:** An input is outside its range, the result is too large, or the random source is bad.

**Method:** Draws a standard normal number, then multiplies by the spread and adds the centre.

**More detail:** The result has the given mean and standard deviation. The function draws a standard normal value z and returns `mean + standard_deviation * z`, an affine map of the [normal distribution](https://en.wikipedia.org/wiki/Normal_distribution). About 68 of 100 results lie within one standard deviation of the mean. It gives an error if the result is not finite.

**How it fits:** It calls [standard_normal](#standard_normal). For the far end use [normal_tail](#normal_tail). [logistic](#logistic) is a similar shape with heavier tails.

### `normal_tail`

**In plain words:** Gives you a random number from the bell curve that is known to be above a limit. Use it to study rare, large values.

**Sources:** [method note](https://github.com/ricemath/ricemath-sampling/blob/main/docs/methods/normal.md#normal_tail); Robert (1995), algorithm, not read; only the publication data were checked; open gap: no source text was read; locator missing

**Inputs:**

- `a` (same unit as the result, in standard deviations): the limit. Allowed: finite, from 0 to 2^32.

**Result:** A number at or above `a`.

**It fails when:** `a` is not finite, is below 0 or is above 2^32. Or the random source is bad.

**Method:** Rejection method: draw candidates from a simple shape and keep one with the right chance.

**More detail:** The result is a standard normal value that is known to lie above the limit `a`. The method is [rejection sampling](https://en.wikipedia.org/wiki/Rejection_sampling) from an exponential shape that starts at `a`. Each round draws two fine uniform values and accepts or rejects one candidate. This way you do not throw away the many values below `a`. `a` counts standard deviations: for a mean m and deviation s, pass `a = (limit - m) / s` and use `m + s * x`. Results reach about `lam + 37.6` in `f64` (`lam` is a little above `a`).

**How it fits:** [standard_normal](#standard_normal) calls it for its own tail. [normal](#normal) gives the whole pattern with a mean and a spread.

### `cholesky_lower`

**In plain words:** Takes a covariance matrix (how several numbers vary and move together) and gives you its lower-triangle factor. You pass the factor to [multivariate_normal](#multivariate_normal). It draws no random number.

**Sources:** [method note](https://github.com/ricemath/ricemath-sampling/blob/main/docs/methods/normal.md#cholesky_lower); complete

**Inputs:**

- `covariance` (unit squared): an `n` by `n` matrix, row by row. Allowed: finite, exactly symmetric, positive definite.
- `n` (no unit): the number of rows. Allowed: 1 or more.
- `lower`: your space for the result, with `n * n` entries.

**Result:** The factor `L` with `L L^T = covariance`, in the unit of the deviation. The part above the diagonal is 0.

**It fails when:** `n` is 0, a list has the wrong length, or `covariance` is not finite, not symmetric or not positive definite.

**Method:** Cholesky factorisation, row by row.

**Example:** `cholesky_lower([4, 2, 2, 5], 2)` gives `[2, 0, 1, 2]`. `[1, 2, 2, 1]` gives the error `invalid input covariance: must be positive definite`.

**How it fits:** [multivariate_normal](#multivariate_normal) uses the factor.

### `multivariate_normal`

**In plain words:** Gives you one random point of several numbers that vary together, with the means and the spread that you choose. Use it for linked measurements.

**Sources:** [method note](https://github.com/ricemath/ricemath-sampling/blob/main/docs/methods/normal.md#multivariate_normal); complete

**Inputs:**

- `mean` (any unit): the centres. Allowed: not empty, finite.
- `lower` (unit of the deviation): the factor from [cholesky_lower](#cholesky_lower). Allowed: `n * n` finite entries, diagonal above 0.
- `out`: your space for the result, with the length of `mean`.
- `rng` (random source): gives 64 random bits each time you ask. You choose it. The library does not check its quality.

**Result:** `mean + L z`, in the unit of `mean`.

**It fails when:** an input is outside its range (no number is drawn), or a result is not finite.

**Method:** Draws one standard normal number for each entry in index order, then applies the factor.

**Example (Ada, source SplitMix64 from state 1):** mean `[1, 2]` and the factor of `[4, 2, 2, 5]` give `[2.23355343094182, 5.16718574182281]`.

**How it fits:** It calls [standard_normal](#standard_normal). [normal](#normal) is the case of one variable.

### `unit_sphere`

**In plain words:** Gives you a random direction: a point on the surface of a sphere with radius 1, in as many dimensions as the length of your list.

**Sources:** [method note](https://github.com/ricemath/ricemath-sampling/blob/main/docs/methods/normal.md#unit_sphere); Muller (1959), see-also, not read; only the publication data were checked; complete

**Inputs:**

- `out`: your space for the result. Its length is the number of dimensions. Allowed: 1 or more.
- `rng` (random source): gives 64 random bits each time you ask. You choose it. The library does not check its quality.

**Result:** Numbers without a unit; their squares add up to 1.

**It fails when:** `out` is empty (no number is drawn), or every try gives a zero norm.

**Method:** Draws a standard normal number for each entry and divides by the norm.

**Example (Ada, source SplitMix64 from state 1):** 3 dimensions give `[-0.783488765930240, -0.576661956962975, -0.231530432238920]`.

**How it fits:** [unit_ball](#unit_ball) scales this result. It calls [standard_normal](#standard_normal).

### `unit_ball`

**In plain words:** Gives you a random point inside a ball with radius 1, in as many dimensions as the length of your list, spread evenly through the volume.

**Sources:** [method note](https://github.com/ricemath/ricemath-sampling/blob/main/docs/methods/normal.md#unit_ball); Muller (1959), see-also, not read; only the publication data were checked; complete

**Inputs:**

- `out`: your space for the result. Its length is the number of dimensions. Allowed: 1 or more.
- `rng` (random source): gives 64 random bits each time you ask. You choose it. The library does not check its quality.

**Result:** Numbers without a unit; their squares add up to 1 or less.

**It fails when:** the same as [unit_sphere](#unit_sphere).

**Method:** Draws a point of [unit_sphere](#unit_sphere), then one more word to scale it by `exp(ln(u) / d)`.

**Example (Ada, source SplitMix64 from state 1):** 2 dimensions give `[0.520726989795497, 0.501906945508330]`.

**How it fits:** It calls [unit_sphere](#unit_sphere).

## Directions on a circle

### `von_mises`

**In plain words:** Gives you a random direction on a circle, as an angle in radians. Most directions fall near a location you choose; a concentration sets how close.

**Sources:** [method note](https://github.com/ricemath/ricemath-sampling/blob/main/docs/methods/directional.md#von_mises); Best and Fisher (1979), algorithm, not read; only the publication data were checked; open gap: no source text was read; locator missing

**Inputs:**

- `location`: the most likely angle, in radians. Allowed: any finite number (the result is brought back into `(-pi, pi]`).
- `concentration`: how strongly the directions cluster around the location. Allowed: from 0 to `1e15`. 0 gives a direction with no preferred side.
- `rng` (random source): gives 64 random bits each time you ask. You choose it. The library does not check its quality.

**Result:** An angle in radians, in `(-pi, pi]`. For a large concentration `k` the variance of the angle is about `1/k`.

**It fails when:** `location` is not finite (`InvalidInput`, name `location`); `concentration` is not finite, is negative, or is above `1e15` (`InvalidInput`, name `concentration`); or a rejection loop does not accept within its try limit (`NoConvergence`, not expected for a good source).

**Method:** Rejection from a wrapped Cauchy curve for `concentration` 0.001 or more; a uniform angle for smaller values. Each try draws two words. See `docs/expansion/von-mises.md`.

**Example:** `let angle = von_mises(0.0_f64, 2.0, &mut rng)?;` gives an angle whose mean cosine is `I1(2)/I0(2)` (the ratio of modified Bessel functions).

**Example (C, source SplitMix-style words of the C page):** `rm_sampling_von_mises(0, 2, next_word, &index, &out, &detail)` returns status 0 and an angle in radians in `(-pi, pi]`; the `_f32` call does the same for `float`. A `concentration` below 0 returns status 1 with the field name `concentration` and leaves `out` unchanged. The checked program is in the C page, `docs/c-api.md`.

**How it fits:** It uses the uniform helpers of [uniform_open](#uniform_open) and the random source you give.

**Other languages (R, Fortran, COBOL, Excel):** R has `rm_von_mises(location, concentration, rng, single = FALSE)`; the plain call gives an angle in radians and a bad input raises an error of class `ricemath_error`. Fortran has `rm_sampling_von_mises` and `rm_sampling_von_mises_f32`; a bad input returns the code `invalid_input`. COBOL calls `rm_sampling_von_mises` and `rm_sampling_von_mises_f32` through the C library; a bad input returns a status of the kind `InvalidInput`. The Excel add-in has `=SAMPLING.VON_MISES(location, concentration, rng)`; a bad input gives `#NUM!`. The Excel add-in has no single-precision form, as for every other function. See `r/README.md`, `fortran/README.md`, `cobol/README.md` and `docs/excel-xll.md`.

**Other languages (Go, Ada, JavaScript, Excel add-in):** These have the function too, as a native port or a call of the WebAssembly module. The plain call comes first; a result is an angle in radians in `(-pi, pi]`. Go: `sampling.VonMises(location, concentration, rng)` returns the angle and an error; a bad input gives an `InvalidInputError` with the name `location` or `concentration`. Example: `sampling.VonMises(1.0, 2.0, rng)` with the source of `go/example_test.go` gives `1.148640532` (checked by `ExampleVonMises`). Ada: `D.Von_Mises (Location, Concentration, R)` in the package `Ricemath_Sampling.Directional` returns a record with `Err` and `Value`; a bad input gives `Err.Kind = Invalid_Input`. JavaScript: `m.f64.vonMises(location, concentration, words)` returns a number; a bad input throws a `SamplingError` with the code `invalid_input`. Excel add-in: `=SAMPLING.VON_MISES(1,2,A1:H8)` gives `1` (checked by the page examples of `docs/excel.md`); a bad input gives `#NUM!`. The Excel add-in has no single-precision form. Each language checks the mean of cos against the reference value within 5 standard errors and tests one invalid input. See `docs/go.md`, `docs/ada.md`, `docs/wasm.md` and `docs/excel.md`.

## Gamma family

### `gamma`

**In plain words:** Gives you a random waiting time until several events have happened. Use it for the total time of a few steps.

**Sources:** [method note](https://github.com/ricemath/ricemath-sampling/blob/main/docs/methods/gamma.md#gamma); Marsaglia and Tsang (2000), algorithm, not read; only the publication data were checked; open gap: no source text was read; locator missing

**Inputs:**

- `shape` (no unit): how many events, can be a fraction. Allowed: finite and above 0.
- `scale` (unit of the result): the time for one event. Allowed: finite and above 0.
- `rng` (random source): gives 64 random bits each time you ask. You choose it. The library does not check its quality.

**Result:** A number above 0.

**It fails when:** An input is outside its range, the result is too large for the number type, or the random source is bad.

**Method:** Marsaglia and Tsang style rejection from a normal number and a uniform number.

**More detail:** The result is the waiting time for `shape` events, where each wait has the mean `scale`. The mean of the result is `shape * scale`. The method is [rejection sampling](https://en.wikipedia.org/wiki/Rejection_sampling) as Marsaglia and Tsang describe it, for the [gamma distribution](https://en.wikipedia.org/wiki/Gamma_distribution). Each round draws a normal value and a fine uniform value. For a shape below 1 the function draws with shape + 1 and multiplies by `u^(1 / shape)`. A shape below about 0.01 can round the result to 0. Do not pass a rate as `scale`.

**How it fits:** [exponential](#exponential) is the case of shape 1. [beta](#beta), [chi_squared](#chi_squared) and [student_t](#student_t) are built on it. It calls [standard_normal](#standard_normal).

### `beta`

**In plain words:** Gives you a random fraction between 0 and 1. Use it to model a unknown rate, such as a click rate, with a prior belief.

**Sources:** [method note](https://github.com/ricemath/ricemath-sampling/blob/main/docs/methods/gamma.md#beta); complete

**Inputs:**

- `a` (no unit): the first shape. Allowed: finite and above 0.
- `b` (no unit): the second shape. Allowed: finite and above 0.
- `rng` (random source): gives 64 random bits each time you ask. You choose it. The library does not check its quality.

**Result:** A number from 0 to 1.

**It fails when:** An input is outside its range, the result is too large for the number type, or the random source is bad.

**Method:** Draws two gamma numbers and divides the first by their sum.

**More detail:** The result is a fraction between 0 and 1, a sample of the [beta distribution](https://en.wikipedia.org/wiki/Beta_distribution). The beta distribution is a common [prior](https://en.wikipedia.org/wiki/Prior_probability) for an unknown rate. A large `a` pulls the result towards 1 and a large `b` pulls it towards 0. The method draws two [gamma](#gamma) numbers X (shape `a`) and Y (shape `b`), with X first, and returns X / (X + Y).

**How it fits:** It calls [gamma](#gamma) twice. [bernoulli](#bernoulli) can use the result as the chance of a yes.

### `chi_squared`

**In plain words:** Gives you a random number that behaves like a sum of squared bell-curve numbers. Use it to test how large a spread is.

**Sources:** [method note](https://github.com/ricemath/ricemath-sampling/blob/main/docs/methods/gamma.md#chi_squared); complete

**Inputs:**

- `degrees_of_freedom` (a count, may be a fraction): how many squares. Allowed: finite and above 0.
- `rng` (random source): gives 64 random bits each time you ask. You choose it. The library does not check its quality.

**Result:** A number above 0.

**It fails when:** An input is outside its range, the result is too large for the number type, or the random source is bad.

**Method:** Draws a gamma number and doubles it.

**More detail:** The result follows the [chi-squared distribution](https://en.wikipedia.org/wiki/Chi-squared_distribution): the sum of the squares of k independent standard normal values has this pattern. Its mean is k, the number of degrees of freedom. The method is a [gamma](#gamma) draw with shape k / 2 and scale 2, which is the same as doubling a gamma draw of scale 1. The degrees of freedom may be a fraction.

**How it fits:** It is a special case of [gamma](#gamma). [student_t](#student_t) uses it. The values to square come from [standard_normal](#standard_normal).

### `student_t`

**In plain words:** Gives you a random number from the t shape, a bell curve with heavy tails. Use it for small samples or for noise with outliers.

**Sources:** [method note](https://github.com/ricemath/ricemath-sampling/blob/main/docs/methods/gamma.md#student_t); complete

**Inputs:**

- `degrees_of_freedom` (a count, may be a fraction): a low value gives heavier tails. Allowed: finite and above 0.
- `rng` (random source): gives 64 random bits each time you ask. You choose it. The library does not check its quality.

**Result:** A finite number.

**It fails when:** An input is outside its range, the result is too large for the number type, or the random source is bad.

**Method:** Divides a normal number by the square root of a scaled chi-squared number.

**More detail:** The result follows [Student's t-distribution](https://en.wikipedia.org/wiki/Student%27s_t-distribution), a bell shape with heavier tails than the normal one. The function draws a standard normal value Z and a chi-squared value V with the same degrees of freedom nu, and returns `Z / sqrt(V / nu)`. With few degrees of freedom large values are common. With many it looks like the normal pattern. With 1 it is the [Cauchy distribution](https://en.wikipedia.org/wiki/Cauchy_distribution).

**How it fits:** It calls [standard_normal](#standard_normal) and the same gamma draw as [chi_squared](#chi_squared). [cauchy](#cauchy) gives the 1-degree case by inversion.

## Yes or no trials and counts

### `bernoulli`

**In plain words:** Gives you true or false, where true has the chance that you set. Use it for a coin flip or for a yes or no event.

**Sources:** [method note](https://github.com/ricemath/ricemath-sampling/blob/main/docs/methods/bernoulli.md#bernoulli); Devroye (1986), see-also, not read; only the publication data were checked; complete

**Inputs:**

- `p` (chance, no unit): the chance of true. Allowed: finite, from 0 to 1.
- `rng` (random source): gives 64 random bits each time you ask. You choose it. The library does not check its quality.

**Result:** true or false.

**It fails when:** `p` is not finite or is outside 0 to 1.

**Method:** Compares random bits with the exact binary value of `p`.

**More detail:** The result is a [Bernoulli trial](https://en.wikipedia.org/wiki/Bernoulli_trial): true with chance exactly `p`. The function treats the random words as the binary digits of a uniform real number and compares them with the binary digits of `p`. The first digit that differs decides. It draws fewer than 1.1 words on average. For `p` of 1 it returns true and for `p` of 0 it returns false, and neither draws a word. The input is a fraction, so give 0.3 and not 30.

**How it fits:** [bernoulli_ratio](#bernoulli_ratio) does the same for a chance that is a fraction of whole numbers. [geometric](#geometric) counts the failures before a success.

### `bernoulli_ratio`

**In plain words:** Gives you true or false, where the chance is a fraction of two whole numbers. Use it when the chance is exact, such as 3 in 7.

**Sources:** [method note](https://github.com/ricemath/ricemath-sampling/blob/main/docs/methods/bernoulli.md#bernoulli_ratio); Devroye (1986), see-also, not read; only the publication data were checked; complete

**Inputs:**

- `numerator` (whole number): the top of the fraction. Allowed: 0 up to the denominator.
- `denominator` (whole number): the bottom. Allowed: 1 or more.
- `rng` (random source): gives 64 random bits each time you ask. You choose it. The library does not check its quality.

**Result:** true or false. The chance of true is exactly numerator divided by denominator.

**It fails when:** The denominator is 0, or the numerator is above the denominator.

**Method:** Picks a whole number below the denominator and tests if it is below the numerator.

**More detail:** The result is true with chance exactly numerator / denominator, with no rounding of the chance. A float such as 1.0 / 3.0 is not exactly one third, and this function avoids that problem. It draws a whole number below the denominator with [uniform_below](#uniform_below) and returns true if it is below the numerator. This is a [Bernoulli trial](https://en.wikipedia.org/wiki/Bernoulli_trial) with an exact chance.

**How it fits:** [bernoulli](#bernoulli) takes a float chance. It calls [uniform_below](#uniform_below). For many items with unequal weights use [alias_build](#alias_build).

### `geometric`

**In plain words:** Gives you the number of failures before the first success. Use it to count how many tries you need.

**Sources:** [method note](https://github.com/ricemath/ricemath-sampling/blob/main/docs/methods/bernoulli.md#geometric); Devroye (1986), see-also, not read; only the publication data were checked; complete

**Inputs:**

- `p` (chance, no unit): the chance of success in one try. Allowed: finite, above 0, up to 1.
- `rng` (random source): gives 64 random bits each time you ask. You choose it. The library does not check its quality.

**Result:** A whole number, 0 or more.

**It fails when:** `p` is not finite, is 0 or is above 1. Or the random source is bad.

**Method:** Turns a uniform number into a count with the inverse of the cumulative chance.

**More detail:** The result counts the failures before the first success. Add 1 to get the number of tries. The mean is (1 - p) / p. The method is [inverse transform sampling](https://en.wikipedia.org/wiki/Inverse_transform_sampling): with a fine uniform value U the function returns `floor(ln(U) / ln(1 - p))`, a sample of the [geometric distribution](https://en.wikipedia.org/wiki/Geometric_distribution). For `p` of 1 the result is 0 and no word is drawn. A very small `p` can give an error because the count would not fit in 64 bits. For example, `p = 0.1` with the word `1 << 63` gives 2.

**How it fits:** [bernoulli](#bernoulli) is one of the trials that it counts. [exponential](#exponential) is the waiting time in continuous time. It calls [uniform_fine](#uniform_fine).

## Weighted choice, subsets and streams

### `alias_build`

**In plain words:** Prepares a table so that you can pick items with unequal chances very fast. Use it once, then pick many times.

**Sources:** [method note](https://github.com/ricemath/ricemath-sampling/blob/main/docs/methods/alias.md#alias_build); Walker (1977), algorithm, not read; only the publication data were checked; Vose (1991), algorithm, not read; only the publication data were checked; open gap: no source text was read; locator missing

**Inputs:**

- `weights` (whole numbers, no unit): the weight of each item. Allowed: not empty, fewer than 2^32 items, sum from 1 to below 2^64.
- `threshold`, `alias`, `work` (lists that you own): space for the table. Each must have one place for each weight.

**Result:** The sum of the weights. The table is in `threshold` and `alias`.

**It fails when:** The weights are empty, too many, or have a sum of 0 or too large. Or a list has the wrong length.

**Method:** Walker and Vose alias method with whole numbers, so there is no rounding.

**More detail:** The function prepares the exact [alias table](https://en.wikipedia.org/wiki/Alias_method) of Walker, with the linear set-up of Vose. The table has one column for each item. A column holds the item itself up to a threshold, and the rest of the column belongs to another item (the alias). All arithmetic uses whole numbers, so item i later comes with the chance `weights[i] / total` exactly. For the weights 1, 2, 3 the total is 6, `threshold` is `[3, 6, 6]` and `alias` is `[2, 1, 2]`. The picture in [How the parts fit together](#how-the-parts-fit-together) shows this table.

**How it fits:** Call it once, then call [alias_sample](#alias_sample) as often as you want. For a single trial of one fixed ratio use [bernoulli_ratio](#bernoulli_ratio).

### `alias_sample`

**In plain words:** Picks one item from a prepared table. An item with a higher weight comes more often. Use it for a loaded die or a lottery.

**Sources:** [method note](https://github.com/ricemath/ricemath-sampling/blob/main/docs/methods/alias.md#alias_sample); Walker (1977), algorithm, not read; only the publication data were checked; Vose (1991), algorithm, not read; only the publication data were checked; open gap: no source text was read; locator missing

**Inputs:**

- `threshold` and `alias` (the table from `alias_build`): not empty, same length.
- `total` (whole number): the sum from `alias_build`. Allowed: 1 or more.
- `rng` (random source): gives 64 random bits each time you ask. You choose it. The library does not check its quality.

**Result:** The number of the chosen item, from 0.

**It fails when:** The table is empty, the lists differ in length, `total` is 0, or the table has a bad index. Or the random source is bad.

**Method:** Picks a random table place, then keeps it or takes its alias, with exact whole-number tests.

**More detail:** The function reads the table that [alias_build](#alias_build) made. It picks a column i with [uniform_below](#uniform_below) and a number r below `total`. It returns i when r is below `threshold[i]` and `alias[i]` otherwise. So it always draws exactly two numbers, and the work does not grow with the number of items. This is the [alias method](https://en.wikipedia.org/wiki/Alias_method).

**How it fits:** Call [alias_build](#alias_build) first. For equal chances [uniform_below](#uniform_below) is enough.

### `choose_sorted`

**In plain words:** Picks k different numbers from 0 up to n minus 1, in increasing order. Use it to choose a random sample without repeats.

**Sources:** [method note](https://github.com/ricemath/ricemath-sampling/blob/main/docs/methods/subset.md#choose_sorted); Bentley and Floyd (1987), algorithm, not read; only the publication data were checked; open gap: no source text was read; locator missing

**Inputs:**

- `n` (a count): the size of the population. Allowed: at least the length of `out`.
- `out` (a list that you own): its length is k, the count to pick.
- `rng` (random source): gives 64 random bits each time you ask. You choose it. The library does not check its quality.

**Result:** The list `out` holds k different numbers in increasing order.

**It fails when:** The length of `out` is above `n`, or the random source is bad.

**Method:** Floyd method: it gives each group of k the same chance.

**More detail:** The result is a random [combination](https://en.wikipedia.org/wiki/Combination): k different numbers out of n, where every group of k has the same chance. The method is Floyd's: it takes k steps, and each step draws one number with [uniform_below](#uniform_below) and inserts it in sorted order. The work grows with k squared. No numbers are repeated and nothing is allocated. This is a [simple random sample](https://en.wikipedia.org/wiki/Simple_random_sample) without replacement.

**How it fits:** Use [reservoir_offer](#reservoir_offer) when the population is a stream of unknown size. [shuffle](#shuffle) mixes the whole list.

### `reservoir_offer`

**In plain words:** Keeps a fair random sample of a stream when you do not know how long the stream is. Call it once for each item.

**Sources:** [method note](https://github.com/ricemath/ricemath-sampling/blob/main/docs/methods/subset.md#reservoir_offer); Vitter (1985), algorithm, not read; only the publication data were checked; open gap: no source text was read; locator missing

**Inputs:**

- `items` (a list that you own): the sample. Allowed: not empty.
- `seen` (a count): how many items you offered before. Start at 0. Allowed: below the largest 64-bit number.
- `item` (a whole number): the new item.
- `rng` (random source): gives 64 random bits each time you ask. You choose it. The library does not check its quality.

**Result:** Nothing. `items` and `seen` change in place.

**It fails when:** `items` is empty, or `seen` is at the largest 64-bit number. Or the random source is bad.

**Method:** Algorithm R: fill the places first, then replace a random place with a falling chance.

**More detail:** The function keeps a [reservoir](https://en.wikipedia.org/wiki/Reservoir_sampling) of k items, so that after any number of offers each offered item is in the sample with the same chance. The first k items fill the places and draw no word. Item number `seen + 1` after that draws j below `seen + 1` and takes place j if j is below k. This is Algorithm R. The sample is the first `min(seen, k)` places of `items`.

**How it fits:** [choose_sorted](#choose_sorted) is for a known population size. [weighted_reservoir_offer](#weighted_reservoir_offer) is the version for items with weights. It calls [uniform_below](#uniform_below).

### `weighted_reservoir_offer`

**In plain words:** Keeps a random sample of a stream where some items count more than others. Call it once for each item with its weight.

**Sources:** [method note](https://github.com/ricemath/ricemath-sampling/blob/main/docs/methods/weighted_reservoir.md#weighted_reservoir_offer); Efraimidis and Spirakis (2006), algorithm, not read; only the publication data were checked; open gap: no source text was read; locator missing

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

**More detail:** The function keeps a weighted sample without replacement from a stream. Each offered item gets the key `ln(U) / weight` with a fine uniform value U, and the reservoir keeps the items with the largest keys, as Efraimidis and Spirakis describe for [weighted reservoir sampling](https://en.wikipedia.org/wiki/Reservoir_sampling#Weighted_random_sampling). A heavier item gets a larger key on average, so it stays more often. An item with weight 0 is ignored and draws no word. A very small weight can give a key of minus infinity.

**How it fits:** [reservoir_offer](#reservoir_offer) is the version with equal weights. [alias_sample](#alias_sample) picks from a known list with weights.

## Space-filling sample points

### `stratified`

**In plain words:** Splits the range 0 to 1 into equal parts and puts one random point in each part. Use it to cover a range evenly.

**Sources:** [method note](https://github.com/ricemath/ricemath-sampling/blob/main/docs/methods/stratified.md#stratified); McKay et al. (1979), see-also, not read; only the publication data were checked; complete

**Inputs:**

- `out` (a list that you own): its length is the number of parts. Allowed: from 1 to below 2^32.
- `rng` (random source): gives 64 random bits each time you ask. You choose it. The library does not check its quality.

**Result:** The list `out` holds one point in each part, in order: part 0 first.

**It fails when:** The length of `out` is 0 or 2^32 or more.

**Method:** Draws one random point in each part: point i is (i + U) / n for a random fraction U.

**More detail:** The result is a set of n points that cover the range from 0 to 1 evenly. Point i is `(i + U) / n`, where U is a [uniform](#uniform_open) fraction, so it lies inside part i. This is [stratified sampling](https://en.wikipedia.org/wiki/Stratified_sampling) in one dimension. It spreads the points better than n independent draws, which can bunch up. The points come in order, part 0 first.

**How it fits:** [latin_hypercube](#latin_hypercube) does this in several dimensions. [uniform_open](#uniform_open) gives a single point. It calls [uniform_open](#uniform_open) once for each part.

### `latin_hypercube`

**In plain words:** Makes random points in several dimensions so that each dimension is covered evenly. Use it to plan computer experiments.

**Sources:** [method note](https://github.com/ricemath/ricemath-sampling/blob/main/docs/methods/stratified.md#latin_hypercube); McKay et al. (1979), see-also, not read; only the publication data were checked; complete

**Inputs:**

- `n` (a count): the number of points. Allowed: from 1 to below 2^32.
- `out` (a list that you own): the points. Its length is a multiple of `n`, at least `n`.
- `perm` (a list that you own): work space with `n` places.
- `rng` (random source): gives 64 random bits each time you ask. You choose it. The library does not check its quality.

**Result:** The list `out` holds the points. Each dimension has one point in each of `n` equal parts.

**It fails when:** `n` is outside its range, `out` has the wrong length, or `perm` is not of length `n`.

**Method:** Mixes the order of the parts in each dimension and draws a random point inside each part.

**More detail:** The result is n points in d dimensions, where d is the length of `out` divided by n. Each dimension is cut into n equal parts and each part holds exactly one point. That is a [Latin hypercube](https://en.wikipedia.org/wiki/Latin_hypercube_sampling). For each dimension the function shuffles the order of the parts and draws a point inside each part. The picture in [How the parts fit together](#how-the-parts-fit-together) shows 4 points in 2 dimensions. The points are stored one point after another, not one dimension after another.

**How it fits:** [stratified](#stratified) is the one-dimension case. It calls [shuffle](#shuffle) for each dimension and [uniform_open](#uniform_open) for each point.

## Batch functions (Rust library only)

These functions work on whole lists. Each result has the same bits as the single function. They are in the Rust library only.

### `uniform_open_batch`

**In plain words:** Turns a list of random 64-bit words into a list of random numbers between 0 and 1, never 0 and never 1. Use it when you need many plain random fractions at once.

**Sources:** [method note](https://github.com/ricemath/ricemath-sampling/blob/main/docs/methods/batch.md#uniform_open_batch); complete

**Inputs:** `words` (list of 64 random bits each): the random bits to turn into numbers. `out` (list of numbers, same length as `words`): receives the results.
**Result:** Each number is the same as `uniform_open` gives for its word.
**It fails when:** The two lists have different lengths. Then `out` is not changed.
**Method:** Runs `uniform_open` on each word, in chunks of at most 64.

**More detail:** The function does the work of [uniform_open](#uniform_open) on a whole list of words. Each result has the same bits as the single function. It handles the list in chunks of at most 64. If the lists differ in length, it gives an error and does not change `out`.

**How it fits:** You get the words from your own random source. [stratified_batch](#stratified_batch) uses the same chunks.

### `stratified_batch`

**In plain words:** Fills a list with stratified numbers from a list of random 64-bit words. Use it when you have the words and want one number in each of n equal parts of 0 to 1.

**Sources:** [method note](https://github.com/ricemath/ricemath-sampling/blob/main/docs/methods/batch.md#stratified_batch); complete

**Inputs:** `words` (list of 64 random bits each): one word for each number. `out` (list of numbers, same length as `words`, at least 1): receives the results.
**Result:** Number i lies in part i of n equal parts. It is the same as `stratified` gives for the same words.
**It fails when:** The lists have different lengths, or the list is empty. Then `out` is not changed.
**Method:** Adds the index to the fraction of the word and divides by n.

**More detail:** The function does the work of [stratified](#stratified) when you already have the random words. Number i is `(i + uniform_open(words[i])) / n`, so it lies in part i of n equal parts, where n is the length of `out`.

**How it fits:** [uniform_open_batch](#uniform_open_batch) gives plain fractions from the same kind of words. [stratified](#stratified) draws the words itself.

### `batch_kernel`

**In plain words:** Tells you which code the batch functions use. Today the answer is the text "scalar".

**Sources:** [method note](https://github.com/ricemath/ricemath-sampling/blob/main/docs/methods/batch.md#batch_kernel); complete

**Inputs:** None.
**Result:** The name of the kernel.
**It fails when:** It never fails.
**Method:** Returns a fixed text.

**More detail:** The function tells you which code the batch functions run on this machine. The code can be `scalar`, `avx2` or `neon`, and today the answer is `scalar`. The result of a batch function does not depend on the kernel.

**How it fits:** [uniform_open_batch](#uniform_open_batch) and [stratified_batch](#stratified_batch) run this kernel.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-sampling/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-sampling/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
