# ricemath-sampling

**Perl install:** `cpanm Math::RiceMath::Sampling`. See [docs/perl.md](https://github.com/ricemath/ricemath-sampling/blob/main/docs/perl.md).

**Languages:** [Rust](https://github.com/ricemath/ricemath-sampling/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-sampling/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-sampling/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-sampling/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-sampling/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-sampling/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-sampling/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-sampling/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-sampling/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-sampling/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-sampling/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-sampling/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-sampling/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-sampling/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-sampling/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-sampling/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-sampling/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-sampling/blob/main/cobol/README.md)

This library makes random numbers for you. A computer cannot roll a die, so it needs a method to make numbers that look random. Many jobs need random numbers in a special pattern, for example the waiting time for a bus or the height of a random person. This library gives you each of those patterns. People use it for games, simulations, tests and experiments. For example, you can make 1,000 random heights of adults to test a program. The numbers are exact, and the library never fails without telling you.

The crate makes random samples from the normal (Gaussian), exponential, gamma, beta, Weibull and other distributions. It also draws random subsets, weighted choices and Latin hypercube samples. It is for engineers and scientists who need repeatable samples.

You give the random bits. The crate has no random number generator of its own.

**Ada:** the native Ada 2022 port is in `ada/`. For installation steps, see [docs/ada.md](https://github.com/ricemath/ricemath-sampling/blob/main/docs/ada.md).

- It works with `f32` and `f64`.
- It gives the same bits on every platform: the 64-bit words of your source fix each sample.
- It works with `no_std`.
- It does not allocate memory: you give the slices.
- No unsafe code in the default build. The optional feature `simd` uses unsafe code for the processor instructions, in `src/simd/` only.
- It has one dependency (`libm`).

## Install

Run this command in your project:

```sh
cargo add ricemath-sampling
```

Or add this line to the `[dependencies]` table of your Cargo.toml:

```toml
ricemath-sampling = "0.1"
```

For `no_std`, turn off the default feature `std`:

```toml
ricemath-sampling = { version = "0.1", default-features = false }
```

- **Rust version:** 1.85 or later.
- **Platforms:** the crate is pure Rust, so it builds on any platform that Rust supports. It is built for Linux, Windows, WebAssembly (`wasm32-unknown-unknown`) and bare-metal ARM (`thumbv7em-none-eabihf`).
- **Import:** the functions are at the crate root.

See [worked examples](https://github.com/ricemath/ricemath-sampling/blob/main/docs/pages/examples.md) for repeatable sampling tasks.

```rust
use ricemath_sampling::{RandomSource, normal};
```

## Quick start

This program draws one normal sample: a random height with mean 170 and standard deviation 8. The `Counter` only makes the example repeatable. It is not a good random generator: use your own. A `Counter` is also the source in the examples below.

```rust
use ricemath_sampling::{RandomSource, normal};
struct Counter(u64); // example only: use your own generator
impl RandomSource for Counter {
    fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        self.0
    }
}
fn main() {
    let mut rng = Counter(1);
    // mean 170, spread 8
    let height: f64 = normal(170.0, 8.0, &mut rng).unwrap();
    println!("{height:.2}");
}
```

```text
182.70
```

This program shows an error. The rate of an exponential sample must be above 0. The function checks its inputs and gives an `Error`.

```rust
use ricemath_sampling::{RandomSource, exponential};
struct Zero; // example only: always gives the same bits
impl RandomSource for Zero {
    fn next_u64(&mut self) -> u64 {
        0
    }
}
fn main() {
    match exponential(-1.0_f64, &mut Zero) {
        Ok(wait) => println!("{wait}"),
        Err(error) => println!("{error}"),
    }
}
```

```text
invalid input rate: must be finite and positive
```

## Functions

These are the public functions at the crate root. Each name links to its section. In the sections, `T` is `f32` or `f64`, and `R` is your type that implements `RandomSource`. The crate does not fix units: "unit of x" means any unit that you choose (m, s, Pa, ...). "None" means a pure number. All functions except `uniform_open` and `uniform_fine` return a `Result`.

| Function | Gives | Section |
|---|---|---|
| [`uniform_open`](#uniform_open) | a number in (0, 1) from 64 bits | Random numbers and shuffling |
| [`uniform_fine`](#uniform_fine) | a number in (0, 1) with fine detail near 0 | Random numbers and shuffling |
| [`uniform_below`](#uniform_below) | a whole number in [0, n) | Random numbers and shuffling |
| [`shuffle`](#shuffle) | your list in random order | Random numbers and shuffling |
| [`exponential`](#exponential) | a waiting time | Waiting times, lifetimes and heavy tails |
| [`weibull`](#weibull) | a lifetime | Waiting times, lifetimes and heavy tails |
| [`gumbel`](#gumbel) | an extreme value | Waiting times, lifetimes and heavy tails |
| [`logistic`](#logistic) | a value with a bell shape and longer tails | Waiting times, lifetimes and heavy tails |
| [`cauchy`](#cauchy) | a value with very heavy tails | Waiting times, lifetimes and heavy tails |
| [`pareto`](#pareto) | a size with rare huge values | Waiting times, lifetimes and heavy tails |
| [`standard_normal`](#standard_normal) | a bell-curve number, centre 0, spread 1 | Normal numbers |
| [`normal`](#normal) | a bell-curve number with your centre and spread | Normal numbers |
| [`normal_tail`](#normal_tail) | a bell-curve number above a limit | Normal numbers |
| [`gamma`](#gamma) | a gamma number | Gamma family |
| [`beta`](#beta) | a fraction from 0 to 1 | Gamma family |
| [`chi_squared`](#chi_squared) | a chi-squared number | Gamma family |
| [`student_t`](#student_t) | a t number | Gamma family |
| [`bernoulli`](#bernoulli) | true or false with a chance that you set | Yes or no trials and counts |
| [`bernoulli_ratio`](#bernoulli_ratio) | true or false with an exact fraction | Yes or no trials and counts |
| [`geometric`](#geometric) | the number of failures before the first success | Yes or no trials and counts |
| [`alias_build`](#alias_build) | a table for weighted choice | Weighted choice, subsets and streams |
| [`alias_sample`](#alias_sample) | one weighted choice | Weighted choice, subsets and streams |
| [`choose_sorted`](#choose_sorted) | k different numbers in order | Weighted choice, subsets and streams |
| [`reservoir_offer`](#reservoir_offer) | a fair sample of a stream | Weighted choice, subsets and streams |
| [`weighted_reservoir_offer`](#weighted_reservoir_offer) | a weighted sample of a stream | Weighted choice, subsets and streams |
| [`stratified`](#stratified) | one point in each part of 0 to 1 | Space-filling sample points |
| [`latin_hypercube`](#latin_hypercube) | points that cover each dimension evenly | Space-filling sample points |

The module `ricemath_sampling::bernoulli` also has the public functions `poisson` (a Poisson count) and `binomial` (a binomial count). They are not at the crate root and they have no section here. Their tests are in `tests/poisson_binomial.rs`.

These guides explain the functions in groups:

- [Uniform random numbers, unbiased integers and a shuffle](https://github.com/ricemath/ricemath-sampling/blob/main/docs/guide/uniform-random-numbers-integers-and-shuffle.md)
- [Exponential, Weibull, Gumbel, logistic, Cauchy and Pareto samples by inversion](https://github.com/ricemath/ricemath-sampling/blob/main/docs/guide/inversion-sampling-exponential-weibull-gumbel-logistic-cauchy-pareto.md)
- [Normal (Gaussian) random numbers and the normal tail, by ziggurat](https://github.com/ricemath/ricemath-sampling/blob/main/docs/guide/normal-random-numbers-with-ziggurat.md)
- [Gamma, beta, chi-squared and Student t samples](https://github.com/ricemath/ricemath-sampling/blob/main/docs/guide/gamma-beta-chi-squared-student-t-samples.md)
- [Bernoulli trials, geometric, Poisson and binomial counts](https://github.com/ricemath/ricemath-sampling/blob/main/docs/guide/bernoulli-binomial-poisson-geometric-samples.md)
- [Weighted random choice with an alias table](https://github.com/ricemath/ricemath-sampling/blob/main/docs/guide/weighted-random-choice-with-alias-table.md)
- [Random subsets, reservoir sampling and weighted reservoir sampling](https://github.com/ricemath/ricemath-sampling/blob/main/docs/guide/random-subsets-and-reservoir-sampling.md)
- [Latin hypercube and stratified sampling](https://github.com/ricemath/ricemath-sampling/blob/main/docs/guide/latin-hypercube-and-stratified-sampling.md)

Words to know:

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

**Random numbers and shuffling**

### `uniform_open`

- **In plain words:** Gives you one random number between 0 and 1, never 0 and never 1. Use it when you need a plain random fraction.
- **Call:**

```rust
pub fn uniform_open<T: Float>(bits: u64) -> T
```

- **Inputs:**

- `bits` (`u64`, none): the random bits to turn into a number. Limits: any value.

- **Result:** `T` (`f32` or `f64`), no unit. A number strictly between 0 and 1. `T` is any type that implements the sealed trait `Float`. Only `f32` and `f64` do. The type of your variable selects it.
- **Errors:** none. The function never fails, and it does not return a `Result`.
- **Example:**

```rust
use ricemath_sampling::uniform_open;
let x: f64 = uniform_open(0x8000_0000_0000_0000);
println!("{x}");
```

```text
0.5000000000000001
```

- **Method:** Turns the bits into a fraction on the exact grid `(2j + 1) 2^-M`, where `M` is the number of significand bits of the type.

### `uniform_fine`

- **In plain words:** Gives you one random number between 0 and 1, with fine detail near 0. Use it when very small values must also occur.
- **Call:**

```rust
pub fn uniform_fine<T: Float, R: RandomSource>(rng: &mut R) -> T
```

- **Inputs:**

- `rng` (`&mut R` (`R: RandomSource`), none): your source of random bits. Limits: any source.

`RandomSource` is a trait with one method, `fn next_u64(&mut self) -> u64`. It must give 64 random bits each time you call it. The library does not check the quality of your source.

- **Result:** `T` (`f32` or `f64`), no unit. A number above 0 and below 1. Very small values occur with the right chance.
- **Errors:** none. The function never fails, and it does not return a `Result`.
- **Example:**

```rust
use ricemath_sampling::uniform_fine;
let mut rng = Counter(1);
let x: f64 = uniform_fine(&mut rng);
println!("{x:.4}");
```

```text
0.6180
```

- **Method:** Draws bits again to add detail (leading zero bits, then a significand word), so tiny values keep their true chance.

### `uniform_below`

- **In plain words:** Gives you a random whole number from 0 up to, but not including, n. Use it to roll a die or to pick a random position in a list.
- **Call:**

```rust
pub fn uniform_below<R: RandomSource>(
    n: u64,
    rng: &mut R,
) -> Result<u64, Error>
```

- **Inputs:**

- `n` (`u64`, count): how many values to pick from. Limits: 1 or more.
- `rng` (`&mut R` (`R: RandomSource`), none): your source of random bits. Limits: any source.

- **Result:** `u64`, a count. A whole number from 0 to n minus 1. Each value has the same chance.
- **Errors:** The type is `ricemath_sampling::Error`, a `#[non_exhaustive]` enum. All functions use it. It has these variants:
  - `InvalidInput { name, reason }`: an input is NaN, infinite or outside its domain, or a slice has the wrong length. `name` is the argument name (a `&'static str`). `reason` is a short text (a `&'static str`). The crate checks the inputs in argument order, before any draw.
  - `NoValue { reason }`: the inputs are valid, but the result is not a value of the type.
  - `NoConvergence { reason }`: a rejection loop reached its limit. The limit is 64 words for `uniform_below` (the constant `BELOW_ROUND_LIMIT`).

  This function gives `InvalidInput` with `name: "n"` when `n` is 0: use 1 or more. It gives `NoConvergence` when the random source keeps giving bad bits (a source that repeats one value): use a good source.
- **Example:**

```rust
use ricemath_sampling::uniform_below;
let mut rng = Counter(1);
let roll = uniform_below(6, &mut rng).unwrap() + 1; // a die: 1 to 6
println!("{roll}");
```

```text
4
```

- **Method:** Multiply and reject (Lemire): the method throws away bits that would favour some values, so the result has no bias.

### `shuffle`

- **In plain words:** Puts the items of a list in a random order. Use it to deal cards or to mix test data.
- **Call:**

```rust
pub fn shuffle<V, R: RandomSource>(
    items: &mut [V],
    rng: &mut R,
) -> Result<(), Error>
```

- **Inputs:**

- `items` (`&mut [V]`, none): the list to mix. Limits: any item type; any length that fits in a 64-bit count.
- `rng` (`&mut R` (`R: RandomSource`), none): your source of random bits. Limits: any source.

- **Result:** `()`. The list is changed in place. Each order has the same chance.
- **Errors:** `InvalidInput` with `name: "items"` when the list length does not fit in a 64-bit count: use a shorter list. `NoConvergence` when the random source is bad: use a good source.
- **Example:**

```rust
use ricemath_sampling::shuffle;
let mut rng = Counter(1);
let mut cards = [1, 2, 3, 4, 5];
shuffle(&mut cards, &mut rng).unwrap();
println!("{cards:?}");
```

```text
[2, 5, 3, 1, 4]
```

- **Method:** Fisher and Yates shuffle (Durstenfeld form): go through the list and swap each item with a random earlier place.

**Waiting times, lifetimes and heavy tails**

The six functions of this group use inversion. They have the same errors: `InvalidInput` when an input is not finite or is outside its limits (correct the input that `name` gives), and `NoValue` when the result is too large for the number type (use smaller inputs, or use `f64`).

### `exponential`

- **In plain words:** Gives you a random waiting time between events that arrive at a steady average rate. Use it for the time until the next phone call or the next failure.
- **Call:**

```rust
pub fn exponential<T: Float, R: RandomSource>(
    rate: T,
    rng: &mut R,
) -> Result<T, Error>
```

- **Inputs:**

- `rate` (`T`, events per unit of time): how often events come. Limits: finite and above 0.
- `rng` (`&mut R` (`R: RandomSource`), none): your source of random bits. Limits: any source.

- **Result:** `T`, in the unit of time that matches `rate`. A time above 0. Its average is 1 divided by the rate.
- **Errors:** `InvalidInput` with `name: "rate"` when `rate` is NaN, infinite, 0 or below 0: give a finite rate above 0. `NoValue` when the result is not finite.
- **Example:**

```rust
use ricemath_sampling::exponential;
let mut rng = Counter(1);
// 0.5 calls each minute
let minutes: f64 = exponential(0.5, &mut rng).unwrap();
println!("{minutes:.4}");
```

```text
4.3104
```

- **Method:** Two-sided inversion of the cumulative chance: `-ln(1 - u) / rate`, with exact far tails.

### `weibull`

- **In plain words:** Gives you a random lifetime of a part that wears out or fails early. Use it to model how long a machine part lasts.
- **Call:**

```rust
pub fn weibull<T: Float, R: RandomSource>(
    shape: T,
    scale: T,
    rng: &mut R,
) -> Result<T, Error>
```

- **Inputs:**

- `shape` (`T`, none): below 1 means early failures, above 1 means wear out. Limits: finite and above 0.
- `scale` (`T`, unit of the result): a typical lifetime. Limits: finite and above 0.
- `rng` (`&mut R` (`R: RandomSource`), none): your source of random bits. Limits: any source.

- **Result:** `T`, in the unit of `scale`. A lifetime above 0.
- **Errors:** `InvalidInput` with `name: "shape"` or `name: "scale"` when that input is not finite or is not above 0. `NoValue` when the result is not finite.
- **Example:**

```rust
use ricemath_sampling::weibull;
let mut rng = Counter(1);
// wear out, typical 1000 h
let hours: f64 = weibull(1.5, 1000.0, &mut rng).unwrap();
println!("{hours:.2}");
```

```text
1668.49
```

- **Method:** Two-sided inversion of the cumulative chance: `scale * (-ln(1 - u))^(1/shape)`.

### `gumbel`

- **In plain words:** Gives you a random value for the largest of many things, such as the highest flood in a year. Use it to model extremes.
- **Call:**

```rust
pub fn gumbel<T: Float, R: RandomSource>(
    location: T,
    scale: T,
    rng: &mut R,
) -> Result<T, Error>
```

- **Inputs:**

- `location` (`T`, any unit): the most likely value. Limits: any finite number.
- `scale` (`T`, same unit as `location`): the spread. Limits: finite and above 0.
- `rng` (`&mut R` (`R: RandomSource`), none): your source of random bits. Limits: any source.

- **Result:** `T`, in the unit of `location`. Any finite number.
- **Errors:** `InvalidInput` with `name: "location"` or `name: "scale"` when that input is not finite, or `scale` is not above 0. `NoValue` when the result is not finite.
- **Example:**

```rust
use ricemath_sampling::gumbel;
let mut rng = Counter(1);
let flood: f64 = gumbel(5.0, 1.2, &mut rng).unwrap(); // metres
println!("{flood:.4}");
```

```text
7.5131
```

- **Method:** Two-sided inversion of the cumulative chance: `location - scale * ln(-ln(u))`.

### `logistic`

- **In plain words:** Gives you a random value with a bell shape that has longer tails than the normal bell. Use it for noise with some far values.
- **Call:**

```rust
pub fn logistic<T: Float, R: RandomSource>(
    location: T,
    scale: T,
    rng: &mut R,
) -> Result<T, Error>
```

- **Inputs:**

- `location` (`T`, any unit): the centre. Limits: any finite number.
- `scale` (`T`, same unit as `location`): the spread. Limits: finite and above 0.
- `rng` (`&mut R` (`R: RandomSource`), none): your source of random bits. Limits: any source.

- **Result:** `T`, in the unit of `location`. Any finite number.
- **Errors:** `InvalidInput` with `name: "location"` or `name: "scale"` when that input is not finite, or `scale` is not above 0. `NoValue` when the result is not finite.
- **Example:**

```rust
use ricemath_sampling::logistic;
let mut rng = Counter(1);
let noise: f64 = logistic(0.0, 1.0, &mut rng).unwrap();
println!("{noise:.4}");
```

```text
2.0320
```

- **Method:** Two-sided inversion of the cumulative chance: `location + scale * ln(u / (1 - u))`.

### `cauchy`

- **In plain words:** Gives you random values that are often near the centre but sometimes very far from it. Use it to test code against wild outliers.
- **Call:**

```rust
pub fn cauchy<T: Float, R: RandomSource>(
    location: T,
    scale: T,
    rng: &mut R,
) -> Result<T, Error>
```

- **Inputs:**

- `location` (`T`, any unit): the centre. Limits: any finite number.
- `scale` (`T`, same unit as `location`): the spread. Limits: finite and above 0.
- `rng` (`&mut R` (`R: RandomSource`), none): your source of random bits. Limits: any source.

- **Result:** `T`, in the unit of `location`. Any finite number. The average of many results does not settle.
- **Errors:** `InvalidInput` with `name: "location"` or `name: "scale"` when that input is not finite, or `scale` is not above 0. `NoValue` when the result is not finite.
- **Example:**

```rust
use ricemath_sampling::cauchy;
let mut rng = Counter(1);
let outlier: f64 = cauchy(0.0, 1.0, &mut rng).unwrap();
println!("{outlier:.4}");
```

```text
2.6244
```

- **Method:** Two-sided inversion of the cumulative chance: `location + scale * tan(pi * (u - 1/2))`.

### `pareto`

- **In plain words:** Gives you a random size where small sizes are common and huge sizes are rare. Use it for income, city size or file size.
- **Call:**

```rust
pub fn pareto<T: Float, R: RandomSource>(
    shape: T,
    scale: T,
    rng: &mut R,
) -> Result<T, Error>
```

- **Inputs:**

- `shape` (`T`, none): a higher value makes huge sizes rarer. Limits: finite and above 0.
- `scale` (`T`, unit of the result): the smallest possible size. Limits: finite and above 0.
- `rng` (`&mut R` (`R: RandomSource`), none): your source of random bits. Limits: any source.

- **Result:** `T`, in the unit of `scale`. A number at or above the scale.
- **Errors:** `InvalidInput` with `name: "shape"` or `name: "scale"` when that input is not finite or is not above 0. `NoValue` when the result is not finite.
- **Example:**

```rust
use ricemath_sampling::pareto;
let mut rng = Counter(1);
// never below 100
let size: f64 = pareto(2.0, 100.0, &mut rng).unwrap();
println!("{size:.2}");
```

```text
293.76
```

- **Method:** Two-sided inversion of the cumulative chance: `scale * (1 - u)^(-1/shape)`.

**Normal numbers**

### `standard_normal`

- **In plain words:** Gives you a random number from the bell curve with centre 0 and spread 1. Use it as noise or as a building block.
- **Call:**

```rust
pub fn standard_normal<T: Float, R: RandomSource>(
    rng: &mut R,
) -> Result<T, Error>
```

- **Inputs:**

- `rng` (`&mut R` (`R: RandomSource`), none): your source of random bits. Limits: any source.

- **Result:** `T` (`f32` or `f64`), no unit. A finite number. Most results are between -3 and 3. The tails reach about 41 for `f64` and about 17 for `f32`.
- **Errors:** `NoConvergence` when the random source is bad and the rejection loop reaches its limit of 1000 rounds: use a good source.
- **Example:**

```rust
use ricemath_sampling::standard_normal;
let mut rng = Counter(1);
let z: f32 = standard_normal(&mut rng).unwrap();
println!("{z:.4}");
```

```text
1.5878
```

- **Method:** Ziggurat method (Marsaglia and Tsang) with 256 layers. A short exact step handles the far tail.

### `normal`

- **In plain words:** Gives you a random number from a bell curve with the centre and spread that you choose. Use it for heights, measurement errors or noise.
- **Call:**

```rust
pub fn normal<T: Float, R: RandomSource>(
    mean: T,
    standard_deviation: T,
    rng: &mut R,
) -> Result<T, Error>
```

- **Inputs:**

- `mean` (`T`, any unit): the centre. Limits: any finite number.
- `standard_deviation` (`T`, same unit as `mean`): the spread. Limits: finite and 0 or more.
- `rng` (`&mut R` (`R: RandomSource`), none): your source of random bits. Limits: any source.

- **Result:** `T`, in the unit of `mean`. A finite number.
- **Errors:** `InvalidInput` with `name: "mean"` or `name: "standard_deviation"` when that input is not finite, or the spread is below 0. `NoValue` when the result is not finite. `NoConvergence` when the random source is bad.
- **Example:**

```rust
use ricemath_sampling::normal;
let mut rng = Counter(1);
// mean 0, spread 0.5
let error: f64 = normal(0.0, 0.5, &mut rng).unwrap();
println!("{error:.4}");
```

```text
0.7939
```

- **Method:** Draws a standard normal number, then multiplies by the spread and adds the centre.

### `normal_tail`

- **In plain words:** Gives you a random number from the bell curve that is known to be above a limit. Use it to study rare, large values.
- **Call:**

```rust
pub fn normal_tail<T: Float, R: RandomSource>(
    a: T,
    rng: &mut R,
) -> Result<T, Error>
```

- **Inputs:**

- `a` (`T`, standard deviations): the limit. Limits: finite, from 0 to 2^32.
- `rng` (`&mut R` (`R: RandomSource`), none): your source of random bits. Limits: any source.

- **Result:** `T`, in standard deviations. A number at or above `a`.
- **Errors:** `InvalidInput` with `name: "a"` when `a` is not finite, is below 0 or is above 2^32: give a limit from 0 to 2^32. `NoConvergence` when the random source is bad.
- **Example:**

```rust
use ricemath_sampling::normal_tail;
let mut rng = Counter(1);
let x: f64 = normal_tail(3.0, &mut rng).unwrap(); // always 3 or more
println!("{x:.4}");
```

```text
3.1457
```

- **Method:** Exponential rejection (Robert): draw candidates from a simple shape and keep one with the right chance.

**Gamma family**

### `gamma`

- **In plain words:** Gives you a random waiting time until several events have happened. Use it for the total time of a few steps.
- **Call:**

```rust
pub fn gamma<T: Float, R: RandomSource>(
    shape: T,
    scale: T,
    rng: &mut R,
) -> Result<T, Error>
```

- **Inputs:**

- `shape` (`T`, none): how many events, can be a fraction. Limits: finite and above 0.
- `scale` (`T`, unit of the result): the time for one event. Limits: finite and above 0.
- `rng` (`&mut R` (`R: RandomSource`), none): your source of random bits. Limits: any source.

- **Result:** `T`, in the unit of `scale`. A number above 0. A shape below about 0.01 can underflow to 0.
- **Errors:** `InvalidInput` with `name: "shape"` or `name: "scale"` when that input is not finite or is not above 0. `NoValue` when the result is not finite. `NoConvergence` when the random source is bad.
- **Example:**

```rust
use ricemath_sampling::gamma;
let mut rng = Counter(1);
// 3 steps of 2 minutes
let minutes: f64 = gamma(3.0, 2.0, &mut rng).unwrap();
println!("{minutes:.4}");
```

```text
12.3811
```

- **Method:** Marsaglia and Tsang rejection from a normal number and a uniform number.

### `beta`

- **In plain words:** Gives you a random fraction between 0 and 1. Use it to model a unknown rate, such as a click rate, with a prior belief.
- **Call:**

```rust
pub fn beta<T: Float, R: RandomSource>(
    a: T,
    b: T,
    rng: &mut R,
) -> Result<T, Error>
```

- **Inputs:**

- `a` (`T`, none): the first shape. Limits: finite and above 0.
- `b` (`T`, none): the second shape. Limits: finite and above 0.
- `rng` (`&mut R` (`R: RandomSource`), none): your source of random bits. Limits: any source.

- **Result:** `T`, no unit. A number from 0 to 1.
- **Errors:** `InvalidInput` with `name: "a"` or `name: "b"` when that input is not finite or is not above 0. `NoValue` when the sum of the two gamma numbers is 0 (use larger shapes). `NoConvergence` when the random source is bad.
- **Example:**

```rust
use ricemath_sampling::beta;
let mut rng = Counter(1);
let rate: f64 = beta(2.0, 8.0, &mut rng).unwrap();
println!("{rate:.4}");
```

```text
0.3112
```

- **Method:** Draws two gamma numbers and divides the first by their sum (`X / (X + Y)`).

### `chi_squared`

- **In plain words:** Gives you a random number that behaves like a sum of squared bell-curve numbers. Use it to test how large a spread is.
- **Call:**

```rust
pub fn chi_squared<T: Float, R: RandomSource>(
    degrees_of_freedom: T,
    rng: &mut R,
) -> Result<T, Error>
```

- **Inputs:**

- `degrees_of_freedom` (`T`, count (may be a fraction)): how many squares. Limits: finite and above 0.
- `rng` (`&mut R` (`R: RandomSource`), none): your source of random bits. Limits: any source.

- **Result:** `T`, no unit. A number above 0.
- **Errors:** `InvalidInput` with `name: "degrees_of_freedom"` when it is not finite or is not above 0. `NoValue` when the result is not finite. `NoConvergence` when the random source is bad.
- **Example:**

```rust
use ricemath_sampling::chi_squared;
let mut rng = Counter(1);
let x: f64 = chi_squared(4.0, &mut rng).unwrap();
println!("{x:.4}");
```

```text
9.3432
```

- **Method:** Draws a gamma number with shape `degrees_of_freedom / 2` and doubles it.

### `student_t`

- **In plain words:** Gives you a random number from the t shape, a bell curve with heavy tails. Use it for small samples or for noise with outliers.
- **Call:**

```rust
pub fn student_t<T: Float, R: RandomSource>(
    degrees_of_freedom: T,
    rng: &mut R,
) -> Result<T, Error>
```

- **Inputs:**

- `degrees_of_freedom` (`T`, count (may be a fraction)): a low value gives heavier tails. Limits: finite and above 0.
- `rng` (`&mut R` (`R: RandomSource`), none): your source of random bits. Limits: any source.

- **Result:** `T`, no unit. A finite number.
- **Errors:** `InvalidInput` with `name: "degrees_of_freedom"` when it is not finite or is not above 0. `NoValue` when the result is not finite. `NoConvergence` when the random source is bad.
- **Example:**

```rust
use ricemath_sampling::student_t;
let mut rng = Counter(1);
let t: f64 = student_t(5.0, &mut rng).unwrap();
println!("{t:.4}");
```

```text
1.4386
```

- **Method:** Divides a standard normal number by the square root of a chi-squared number over its degrees of freedom.

**Yes or no trials and counts**

### `bernoulli`

- **In plain words:** Gives you true or false, where true has the chance that you set. Use it for a coin flip or for a yes or no event.
- **Call:**

```rust
pub fn bernoulli<T: Float, R: RandomSource>(
    p: T,
    rng: &mut R,
) -> Result<bool, Error>
```

- **Inputs:**

- `p` (`T`, chance, no unit): the chance of true. Limits: finite, from 0 to 1.
- `rng` (`&mut R` (`R: RandomSource`), none): your source of random bits. Limits: any source.

- **Result:** `bool`. True with probability `p`. The chance is exact for any float `p`.
- **Errors:** `InvalidInput` with `name: "p"` when `p` is not finite or is outside 0 to 1: give a chance from 0 to 1.
- **Example:**

```rust
use ricemath_sampling::bernoulli;
let mut rng = Counter(1);
let hit = bernoulli(0.25_f64, &mut rng).unwrap(); // true in 1 case of 4
println!("{hit}");
```

```text
false
```

- **Method:** Compares random bits with the exact binary value of `p` (Devroye).

### `bernoulli_ratio`

- **In plain words:** Gives you true or false, where the chance is a fraction of two whole numbers. Use it when the chance is exact, such as 3 in 7.
- **Call:**

```rust
pub fn bernoulli_ratio<R: RandomSource>(
    numerator: u64,
    denominator: u64,
    rng: &mut R,
) -> Result<bool, Error>
```

- **Inputs:**

- `numerator` (`u64`, count): the top of the fraction. Limits: 0 up to the denominator.
- `denominator` (`u64`, count): the bottom of the fraction. Limits: 1 or more.
- `rng` (`&mut R` (`R: RandomSource`), none): your source of random bits. Limits: any source.

- **Result:** `bool`. The chance of true is exactly numerator divided by denominator.
- **Errors:** `InvalidInput` with `name: "denominator"` when it is 0, or with `name: "numerator"` when it is above the denominator. `NoConvergence` when the random source is bad.
- **Example:**

```rust
use ricemath_sampling::bernoulli_ratio;
let mut rng = Counter(1);
// true in 3 cases of 7
let hit = bernoulli_ratio(3, 7, &mut rng).unwrap();
println!("{hit}");
```

```text
false
```

- **Method:** Picks a whole number below the denominator (`uniform_below`) and tests if it is below the numerator.

### `geometric`

- **In plain words:** Gives you the number of failures before the first success. Use it to count how many tries you need.
- **Call:**

```rust
pub fn geometric<T: Float, R: RandomSource>(
    p: T,
    rng: &mut R,
) -> Result<u64, Error>
```

- **Inputs:**

- `p` (`T`, chance, no unit): the chance of success in one try. Limits: finite, above 0, up to 1.
- `rng` (`&mut R` (`R: RandomSource`), none): your source of random bits. Limits: any source.

- **Result:** `u64`, a count. A whole number, 0 or more.
- **Errors:** `InvalidInput` with `name: "p"` when `p` is not finite, is 0 or is above 1. `NoValue` when the result is not below 2^64: use a larger `p`.
- **Example:**

```rust
use ricemath_sampling::geometric;
let mut rng = Counter(1);
// success in 1 try of 5
let failures = geometric(0.2_f64, &mut rng).unwrap();
println!("{failures}");
```

```text
2
```

- **Method:** Inversion of the cumulative chance: `ln(u) / ln(1 - p)`, rounded down.

**Weighted choice, subsets and streams**

### `alias_build`

- **In plain words:** Prepares a table so that you can pick items with unequal chances very fast. Use it once, then pick many times.
- **Call:**

```rust
pub fn alias_build(
    weights: &[u64],
    threshold: &mut [u64],
    alias: &mut [u32],
    work: &mut [u32],
) -> Result<u64, Error>
```

- **Inputs:**

- `weights` (`&[u64]`, none): the weight of each item. Limits: not empty; fewer than 2^32 items; sum from 1 to below 2^64.
- `threshold` (`&mut [u64]`, none): space for the table. Limits: one place for each weight.
- `alias` (`&mut [u32]`, none): space for the table. Limits: one place for each weight.
- `work` (`&mut [u32]`, none): work space. Limits: one place for each weight.

- **Result:** `u64`, the sum of the weights. The table is in `threshold` and `alias`.
- **Errors:** `InvalidInput` with `name: "weights"` when the weights are empty, too many, or have a sum of 0 or too large. `InvalidInput` with the name of a list (`threshold`, `alias` or `work`) when it has the wrong length: give it one place for each weight.
- **Example:**

```rust
use ricemath_sampling::alias_build;
let weights = [1_u64, 2, 7];
let mut threshold = [0_u64; 3];
let mut alias = [0_u32; 3];
let mut work = [0_u32; 3];
let total = alias_build(
    &weights,
    &mut threshold,
    &mut alias,
    &mut work,
).unwrap();
println!("total {total}, alias {alias:?}");
```

```text
total 10, alias [2, 2, 2]
```

- **Method:** Alias method (Walker; Vose) with whole numbers, so there is no rounding.

### `alias_sample`

- **In plain words:** Picks one item from a prepared table. An item with a higher weight comes more often. Use it for a loaded die or a lottery.
- **Call:**

```rust
pub fn alias_sample<R: RandomSource>(
    threshold: &[u64],
    alias: &[u32],
    total: u64,
    rng: &mut R,
) -> Result<usize, Error>
```

- **Inputs:**

- `threshold` (`&[u64]`, none): the table from `alias_build`. Limits: not empty; same length as `alias`.
- `alias` (`&[u32]`, none): the table from `alias_build`. Limits: not empty; same length as `threshold`.
- `total` (`u64`, none): the sum from `alias_build`. Limits: 1 or more.
- `rng` (`&mut R` (`R: RandomSource`), none): your source of random bits. Limits: any source.

- **Result:** `usize`, an item number from 0. The chance of an item is its weight divided by the total.
- **Errors:** `InvalidInput` when the table is empty (`threshold`), the lists differ in length (`alias`), `total` is 0 (`total`), or the table has a bad index (`alias`; this error can come after the draws). Pass the table that `alias_build` made. `NoConvergence` when the random source is bad.
- **Example:**

```rust
use ricemath_sampling::{alias_build, alias_sample};
let mut rng = Counter(1);
let weights = [1_u64, 2, 7];
let mut threshold = [0_u64; 3];
let mut alias = [0_u32; 3];
let mut work = [0_u32; 3];
let total = alias_build(
    &weights,
    &mut threshold,
    &mut alias,
    &mut work,
).unwrap();
let index = alias_sample(&threshold, &alias, total, &mut rng).unwrap();
println!("{index}");
```

```text
1
```

- **Method:** Picks a random table place, then keeps it or takes its alias, with exact whole-number tests.

### `choose_sorted`

- **In plain words:** Picks k different numbers from 0 up to n minus 1, in increasing order. Use it to choose a random sample without repeats.
- **Call:**

```rust
pub fn choose_sorted<R: RandomSource>(
    n: u64,
    out: &mut [u64],
    rng: &mut R,
) -> Result<(), Error>
```

- **Inputs:**

- `n` (`u64`, count): the size of the population. Limits: at least the length of `out`.
- `out` (`&mut [u64]`, none): the place for the result; its length is k, the count to pick. Limits: length at most `n`.
- `rng` (`&mut R` (`R: RandomSource`), none): your source of random bits. Limits: any source.

- **Result:** `()`. The list `out` holds k different numbers from 0 to n minus 1, in increasing order.
- **Errors:** `InvalidInput` with `name: "out"` when its length is above `n`: use a shorter `out` or a larger `n`. `NoConvergence` when the random source is bad.
- **Example:**

```rust
use ricemath_sampling::choose_sorted;
let mut rng = Counter(1);
let mut picked = [0_u64; 3];
choose_sorted(10, &mut picked, &mut rng).unwrap(); // 3 of 0 to 9
println!("{picked:?}");
```

```text
[2, 4, 8]
```

- **Method:** Floyd's method for a random k-subset without replacement (Bentley and Floyd): it gives each group of k the same chance.

### `reservoir_offer`

- **In plain words:** Keeps a fair random sample of a stream when you do not know how long the stream is. Call it once for each item.
- **Call:**

```rust
pub fn reservoir_offer<R: RandomSource>(
    items: &mut [u64],
    seen: &mut u64,
    item: u64,
    rng: &mut R,
) -> Result<(), Error>
```

- **Inputs:**

- `items` (`&mut [u64]`, none): the sample. Limits: not empty.
- `seen` (`&mut u64`, count): how many items you offered before; start at 0. Limits: below the largest 64-bit number.
- `item` (`u64`, none): the new item. Limits: any value.
- `rng` (`&mut R` (`R: RandomSource`), none): your source of random bits. Limits: any source.

- **Result:** `()`. `items` and `seen` change in place.
- **Errors:** `InvalidInput` with `name: "items"` when it is empty, or with `name: "seen"` when it is at the largest 64-bit number. `NoConvergence` when the random source is bad.
- **Example:**

```rust
use ricemath_sampling::reservoir_offer;
let mut rng = Counter(1);
let mut sample = [0_u64; 3];
let mut seen = 0_u64;
for item in 1..=10 {
    reservoir_offer(&mut sample, &mut seen, item, &mut rng).unwrap();
}
println!("{sample:?} after {seen} items");
```

```text
[8, 5, 4] after 10 items
```

- **Method:** Reservoir sampling, Algorithm R (Vitter): fill the places first, then replace a random place with a falling chance.

### `weighted_reservoir_offer`

- **In plain words:** Keeps a random sample of a stream where some items count more than others. Call it once for each item with its weight.
- **Call:**

```rust
pub fn weighted_reservoir_offer<T: Float, R: RandomSource>(
    items: &mut [u64],
    keys: &mut [T],
    len: &mut usize,
    item: u64,
    weight: T,
    rng: &mut R,
) -> Result<(), Error>
```

- **Inputs:**

- `items` (`&mut [u64]`, none): the sample. Limits: not empty.
- `keys` (`&mut [T]`, none): the random keys of the items. Limits: same length as `items`.
- `len` (`&mut usize`, count): how many places are in use; start at 0. Limits: not above the length of `items`.
- `item` (`u64`, none): the new item. Limits: any value.
- `weight` (`T`, any unit): how much the item counts. Limits: finite and 0 or more.
- `rng` (`&mut R` (`R: RandomSource`), none): your source of random bits. Limits: any source.

- **Result:** `()`. The lists and `len` change in place.
- **Errors:** `InvalidInput` with `name: "items"` when it is empty, `"keys"` when its length is different, `"len"` when it is too large, or `"weight"` when it is not finite or is below 0.
- **Example:**

```rust
use ricemath_sampling::weighted_reservoir_offer;
let mut rng = Counter(1);
let mut items = [0_u64; 2];
let mut keys = [0.0_f64; 2];
let mut len = 0_usize;
for item in 1_u32..=5 {
    let weight = f64::from(item); // a higher number counts more
    let item = u64::from(item);
    weighted_reservoir_offer(
        &mut items,
        &mut keys,
        &mut len,
        item,
        weight,
        &mut rng,
    )
        .unwrap();
}
println!("{items:?} with {len} in use");
```

```text
[5, 2] with 2 in use
```

- **Method:** Weighted reservoir sampling (Efraimidis and Spirakis): gives each item a random key from its weight and keeps the items with the best keys.

**Space-filling sample points**

### `stratified`

- **In plain words:** Splits the range 0 to 1 into equal parts and puts one random point in each part. Use it to cover a range evenly.
- **Call:**

```rust
pub fn stratified<T: Float, R: RandomSource>(
    out: &mut [T],
    rng: &mut R,
) -> Result<(), Error>
```

- **Inputs:**

- `out` (`&mut [T]`, none): the place for the points; its length is the number of parts. Limits: length from 1 to below 2^32.
- `rng` (`&mut R` (`R: RandomSource`), none): your source of random bits. Limits: any source.

- **Result:** `()`. The list `out` holds one point in each part of [0, 1), in order: part 0 first.
- **Errors:** `InvalidInput` with `name: "out"` when its length is 0 or 2^32 or more: give a length from 1 to below 2^32.
- **Example:**

```rust
use ricemath_sampling::stratified;
let mut rng = Counter(1);
let mut points = [0.0_f64; 4];
stratified(&mut points, &mut rng).unwrap();
println!("{points:.2?}");
```

```text
[0.15, 0.31, 0.71, 0.87]
```

- **Method:** Draws one random point in each part: point i is (i + U) / n for a random fraction U.

### `latin_hypercube`

- **In plain words:** Makes random points in several dimensions so that each dimension is covered evenly. Use it to plan computer experiments.
- **Call:**

```rust
pub fn latin_hypercube<T: Float, R: RandomSource>(
    n: usize,
    out: &mut [T],
    perm: &mut [u32],
    rng: &mut R,
) -> Result<(), Error>
```

- **Inputs:**

- `n` (`usize`, count): the number of points. Limits: from 1 to below 2^32.
- `out` (`&mut [T]`, none): the place for the points, point by point. Limits: length a multiple of `n`, at least `n`.
- `perm` (`&mut [u32]`, none): work space. Limits: length `n`.
- `rng` (`&mut R` (`R: RandomSource`), none): your source of random bits. Limits: any source.

- **Result:** `()`. The list `out` holds `n` points of [0, 1)^d, where `d` is the length of `out` divided by `n`. Each dimension has one point in each of `n` equal parts.
- **Errors:** `InvalidInput` with `name: "n"` when it is outside its range, `"out"` when its length is wrong, or `"perm"` when its length is not `n`. `NoConvergence` when the random source is bad.
- **Example:**

```rust
use ricemath_sampling::latin_hypercube;
let mut rng = Counter(1);
let mut points = [0.0_f64; 8]; // 4 points, 2 values each
let mut perm = [0_u32; 4];
latin_hypercube(4, &mut points, &mut perm, &mut rng).unwrap();
println!("{points:.2?}");
```

```text
[0.87, 0.70, 0.27, 0.10, 0.18, 0.26, 0.58, 0.91]
```

- **Method:** Latin hypercube sampling (McKay, Beckman and Conover): mixes the order of the parts in each dimension and draws a random point inside each part.

## Errors

Functions return `ricemath_sampling::Error`, a `#[non_exhaustive]` enum. The fields of its variants are in the section of [`uniform_below`](#uniform_below). The crate checks all inputs in argument order, before any draw. There are three variants:

- `InvalidInput { name, reason }`: an input is NaN, infinite or outside its domain, or a slice has the wrong length. `name` is the argument name.
- `NoValue { reason }`: the result is not a value of the type. `exponential`, `weibull`, `gumbel`, `logistic`, `cauchy`, `pareto`, `normal`, `gamma`, `beta`, `chi_squared` and `student_t` give it when the result is not finite. `geometric` gives it when the result is not below 2^64.
- `NoConvergence { reason }`: a rejection loop reached its limit. The limit is 64 words for `uniform_below`, and 1000 rounds for the normal and gamma loops. These functions can give it: `uniform_below`, `shuffle`, `bernoulli_ratio`, `alias_sample`, `choose_sorted`, `reservoir_offer`, `latin_hypercube`, `standard_normal`, `normal`, `normal_tail`, `gamma`, `beta`, `chi_squared` and `student_t`. A good random source almost never gives it.

## Number types

- For functions with number forms, `name` takes `f64`. `name_f32` takes `f32` and rounds once. `name_u` takes measured numbers. `name_ratio` takes integers and exact ratios. A ratio result is exact when the function's formula is exact; an integer that `f64` cannot hold is an error instead of being rounded. The full list is in `docs/number-forms.tsv`.
- Examples of the input forms: `name(0.5)` gives the `f64` value `0.5`; `name_f32(0.5)` gives the `f32` value `0.5`; `name_u(3)` uses measured value `3`; `name_ratio((1, 2))` uses the exact ratio `1/2`.
- **`f32` and `f64`:** the float functions are generic over the sealed trait `Float`. Only `f32` and `f64` implement it. The type of your parameters or of your output variable selects it.
- **`no_std`:** turn off the default feature `std` (see [Install](#install)). The crate allocates nothing. You give the slices.
- **Integers:** counts and weights are `u64`, `u32` or `usize`, as the signatures show.

## Accuracy

The file [docs/validation-report.json](https://github.com/ricemath/ricemath-sampling/blob/main/docs/validation-report.json) lists the checks of the results. It replays the test rows (error rows too) of each function that has reference rows. A function that is checked only by a property is not in it. The rows are compared in three ways:

- The same method in the mpmath package at 60 digits, or in Python integers.
- The scipy package or a numpy copy of the method (2095 values).
- Property tests.

The largest difference of a float sampler from the 60-digit method is 4.847e-1 in units of `eps * scale`. The allowed bound is `k * eps * scale`. Integer results agree exactly. This measures agreement with the stated method. It does not measure the statistical quality of your random source. The report does not include `poisson` and `binomial`; their tests are in `tests/poisson_binomial.rs`.

## Sources

The [bibliography](https://github.com/ricemath/ricemath-sampling/blob/main/docs/pages/bibliography.md) names the source of each function.

The code is written from the mathematics. The authors did not read the text of the sources below while they wrote it. The methods are:

- **Inversion** (also for geometric counts, Bernoulli trials, and Poisson and binomial counts): turn a uniform number into a value with the inverse of the cumulative chance. See Devroye (1986).
- **Normal numbers:** the Marsaglia and Tsang ziggurat (2000), and Robert's exponential rejection for the tail (1995).
- **Gamma numbers:** the Marsaglia and Tsang method (2000).
- **Fine uniform numbers:** Downey (2007). **Unbiased integers:** Lemire (2019). **Shuffle:** Fisher and Yates (1938), Durstenfeld (1964).
- **Weighted choice:** the Walker (1977) and Vose (1991) alias table.
- **Subsets and streams:** Bentley and Floyd (1987), Vitter (1985), and Efraimidis and Spirakis (2006).
- **Latin hypercube:** McKay, Beckman and Conover (1979).

[PROVENANCE.md](https://github.com/ricemath/ricemath-sampling/blob/main/PROVENANCE.md) has the full titles and the details. [NOTICE](https://github.com/ricemath/ricemath-sampling/blob/main/NOTICE) has the legal notes.

## Batch functions (Rust library only)

These functions work on whole lists. Each result has the same bits as the single function. They are in the Rust library only.

### `uniform_open_batch`

**In plain words:** Turns a list of random 64-bit words into a list of random numbers between 0 and 1, never 0 and never 1. Use it when you need many plain random fractions at once.

**Inputs:** `words` (list of 64 random bits each): the random bits to turn into numbers. `out` (list of numbers, same length as `words`): receives the results.
**Result:** Each number is the same as `uniform_open` gives for its word.
**It fails when:** The two lists have different lengths. Then `out` is not changed.
**Method:** Runs `uniform_open` on each word, in chunks of at most 64.

### `stratified_batch`

**In plain words:** Fills a list with stratified numbers from a list of random 64-bit words. Use it when you have the words and want one number in each of n equal parts of 0 to 1.

**Inputs:** `words` (list of 64 random bits each): one word for each number. `out` (list of numbers, same length as `words`, at least 1): receives the results.
**Result:** Number i lies in part i of n equal parts. It is the same as `stratified` gives for the same words.
**It fails when:** The lists have different lengths, or the list is empty. Then `out` is not changed.
**Method:** Adds the index to the fraction of the word and divides by n.

### The feature `simd`

The feature `simd` is off by default. It adds fast code for x86-64 (AVX2) and ARM64 (NEON). Turn it on in `Cargo.toml`:

```toml
ricemath-sampling = { version = "0.1", features = ["simd"] }
```

It can make the batch functions faster. The gain depends on the processor and the batch size. Results do not change: each result has the same bits as the single function, with or without the feature. `batch_kernel` tells which code runs. [docs/benchmarks.md](https://github.com/ricemath/ricemath-sampling/blob/main/docs/benchmarks.md) has the measured times and the command to repeat them.

### `batch_kernel`

**In plain words:** Tells you which code the batch functions use. The answer is "scalar", "avx2" or "neon".

**Inputs:** None.
**Result:** The name of the kernel.
**It fails when:** It never fails.
**Method:** Returns a fixed text.

## Release notes

The newest release is first. The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-sampling/blob/main/CHANGELOG.md).

### Rust 0.1.2 (2026-12-14)

- New pages. Each function has a section in plain words with its inputs, its result, its errors and an example.
- New module `batch` with `uniform_open_batch` and `stratified_batch`: one call fills a slice. Each value has the same bits as the function for one value. A wrong slice length or a rejected call gives `BatchError`. `batch_kernel` gives the name of the code that they use.
- No change to the other functions or their results.

### Rust 0.1.1 (2026-12-09)

- Version 0.1.1 of the crate `ricemath-sampling`; its functions stay the same as 0.1.0.

### Rust 0.1.0 (2026-12-08)

Version 0.1.0 of the crate `ricemath-sampling`, with all samplers described in this page.

- Exact uniform numbers and permutations: `uniform_open`, `uniform_fine`, `uniform_below`, `shuffle`.
- Waiting times, lifetimes and heavy tails, with exact far tails: `exponential`, `weibull`, `gumbel`, `logistic`, `cauchy`, `pareto`.
- Bell-curve numbers: `standard_normal`, `normal`, `normal_tail`.
- Gamma family: `gamma`, `beta`, `chi_squared`, `student_t`.
- Exact trials and counts: `bernoulli`, `bernoulli_ratio`, `geometric`.
- Weighted choice with whole-number weights: `alias_build`, `alias_sample`.
- Random subsets and streams: `choose_sorted`, `reservoir_offer`, `weighted_reservoir_offer`.
- Evenly spread points: `stratified`, `latin_hypercube`.
- All 27 functions are at the crate root and in their modules.
- You give the random source. The library checks each input and reports a clear error.
- It does not allocate memory, has no unsafe code in the default build (the optional feature `simd` uses unsafe code in `src/simd/` only), works with `no_std`, and uses only `libm`.

## Help

Report a problem or ask a question on the [issues page](https://github.com/ricemath/ricemath-sampling/issues).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-sampling/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-sampling/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
