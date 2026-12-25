# ricemath-sampling, for Excel

**Languages:** [Rust](https://github.com/ricemath/ricemath-sampling/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-sampling/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-sampling/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-sampling/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-sampling/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-sampling/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-sampling/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-sampling/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-sampling/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-sampling/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-sampling/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-sampling/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-sampling/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-sampling/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-sampling/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-sampling/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-sampling/blob/main/docs/pages/under-construction.md#vb) | [COBOL](https://github.com/ricemath/ricemath-sampling/blob/main/cobol/README.md)

This library makes random numbers for you. A computer cannot roll a die, so it needs a method to make numbers that look random. Many jobs need random numbers in a special pattern, for example the waiting time for a bus or the height of a random person. This library gives you each of those patterns. People use it for games, simulations, tests and experiments. For example, you can make 1,000 random heights of adults to test a program. The numbers are exact, and the library never fails without telling you.

## Install

Two add-ins give these formulas. Choose one. **Load only one at a time**, because both register the names `SAMPLING.*`.

- **Office add-in (Office.js).** It runs in Excel on the web, Mac and Windows. It needs a small local web server for sideloading. Choose it on a Mac or in Excel on the web, or when you want every function documented here.
- **XLL add-in.** It is a native file for 64-bit Excel for Windows only. It needs no web server. Choose it for Windows desktop Excel. See [the XLL page](https://github.com/ricemath/ricemath-sampling/blob/main/docs/excel-xll.md) for its install steps and technical text.

Nothing is in a package registry or in an add-in store today. Build from a checkout of the repository. The steps for the Office add-in follow. They are **owner steps**: the gate does not run them.

1. Install the `wasm32-unknown-unknown` Rust target and the host JavaScript tools described below.
2. Build and copy the wasm module, then build the add-in:

   ```sh
   cargo build --offline --locked --release -j 2 --target wasm32-unknown-unknown -p ricemath-sampling-wasm
   mkdir -p target/wasm
   cp target/wasm32-unknown-unknown/release/ricemath_sampling_wasm.wasm target/wasm/sampling.wasm
   node excel/tools/addin.mjs build target/excel/dist
   ```

3. Serve `target/excel/dist` as the HTTPS document root at `https://localhost:3000`, with a certificate trusted by the Excel host. Preserve the emitted `excel/` and `wasm/` paths. Check that `/excel/src/functions.html`, `/excel/generated/functions.json`, `/excel/src/register.js` and `/excel/src/sampling.wasm` are reachable.
4. In Excel, use **Insert > Add-ins > Upload My Add-in** and select `target/excel/dist/excel/manifest.xml`. The host must support the manifest's `CustomFunctionsRuntime` and `SharedRuntime` requirement sets. Enter formulas using `SAMPLING` and caller-provided ranges of random words.

The manifest's `https://localhost:3000` URLs are sideload placeholders, not a hosted service. The local manifest check requires that origin and the declared build resource paths. Before distribution, the owner must arrange hosting and review the manifest URLs and permissions. The online `office-addin-manifest validate target/excel/dist/excel/manifest.xml` command is an additional owner check; it is not run by the gate and the local check does not replace it.

The supported platforms are Excel with custom functions and the `CustomFunctionsRuntime` and `SharedRuntime` requirement sets (Excel on the web, Mac or Windows). Node 22 or later builds the add-in. To use a formula, type it in a cell, for example `=SAMPLING.EXPONENTIAL(2,A1:H8)`.

## Quick start

The cells A1:H8 are the sheet of every example on this page. They hold the four numbers 2^63, 2^62, 2^61 and 2^60, again and again, row by row. They are the random words. The first four formulas give a result. The last two show an error.

In a worksheet, set `A1:D1` to `2^63`, `2^62`, `2^61`, `2^60` (enter each as an Excel formula such as `=2^63`). Set `A3` to `=2^63`. The first four formulas show a uniform value, an exponential sample, a standard normal sample and a Boolean trial. The last two demonstrate an invalid rate and an insufficient word range. Numbers are displayed here with 12 significant digits; worksheet cell formatting may show fewer digits. The text after an error is its hover message.

Run the same adapters from Node 22 or later, passing the wasm path as the first argument:

```sh
node --experimental-strip-types excel/examples/example.ts target/wasm/sampling.wasm
```

<!-- expected output of excel/examples/example.ts -->
```text
Formula | Cell value (12 significant digits); hover message
=SAMPLING.UNIFORM_OPEN(2^63) | 0.500000000000
=SAMPLING.EXPONENTIAL(2,A1:D1) | 0.980829253012
=SAMPLING.STANDARD_NORMAL(A1:D1) | 1.95537897976
=SAMPLING.BERNOULLI(0.75,A1:D1) | TRUE
=SAMPLING.EXPONENTIAL(-1,A1:D1) | #NUM!; rate: must be finite and positive
=SAMPLING.GAMMA(2,1,A3) | #VALUE!; invalid argument list
```

An error cell shows `#NUM!` or `#VALUE!`. Hover over it to read the message. See [Errors](#errors).

## Functions

You type a formula such as `=SAMPLING.NAME(A1, B1)` in a cell. Each name starts with `SAMPLING.`. The index below links to the section of each function. Each section gives the call, the inputs, the result, the errors, an example with its real result, and the method.

Use the namespace `SAMPLING`, for example `=SAMPLING.EXPONENTIAL(2,A1:D1)`. All computations use double precision (`f64`); there are no `f32` Excel functions. The Rust function column names root exports from `ricemath_sampling`.

The caller supplies the random words; the add-in does not generate them. In the table, `rng: R` means a rectangular range of independent, dimensionless u64 words, each a whole number in `[0, 2^64)`, consumed row by row. Each formula starts reading its own range from the beginning. Supply enough words for rejection methods; a short range gives `#VALUE!`. The fixed words in the example are for replay, not a source for statistical work.

Excel numbers cannot represent every u64 word. Above `2^53`, only some integers are representable; conversion uses the actual numeric cell value. Integer results greater than `2^53` are returned as decimal digit text. This preserves the returned integer, but the input adapters accept numbers, so such text must not be treated as a lossless numeric input. Indices are zero-based. Other numeric inputs must meet the ranges below.

Input matrices are flattened row by row. Vector outputs spill as columns; compound records spill as one row in the order shown. Coordinates of point sets are returned in point-major order. The wasm wrapper limits lists to 16,777,216 slots; dimension products and output buffers must fit that limit. Units are those of the caller: locations, scales and samples share units; rates have inverse units; probabilities and shapes are dimensionless.

| Formula | Rust name | What it gives |
|---|---|---|
| [`SAMPLING.UNIFORM_OPEN`](#uniform_open) | `uniform_open` | Dimensionless value from 2^-53 to 1 - 2^-53. |
| [`SAMPLING.UNIFORM_FINE`](#uniform_fine) | `uniform_fine` | Dimensionless value in (0, 1), reaching the smallest normal f64. |
| [`SAMPLING.UNIFORM_BELOW`](#uniform_below) | `uniform_below` | Dimensionless index in [0, n); large integers are digit text. |
| [`SAMPLING.SHUFFLE`](#shuffle) | `shuffle` | Column with the input units; large integers are digit text. |
| [`SAMPLING.EXPONENTIAL`](#exponential) | `exponential` | Time in the unit of 1/rate, >= 0. |
| [`SAMPLING.WEIBULL`](#weibull) | `weibull` | Value in the unit of scale, >= 0. |
| [`SAMPLING.GUMBEL`](#gumbel) | `gumbel` | Value in the unit of location. |
| [`SAMPLING.LOGISTIC`](#logistic) | `logistic` | Value in the unit of location. |
| [`SAMPLING.CAUCHY`](#cauchy) | `cauchy` | Value in the unit of location. |
| [`SAMPLING.PARETO`](#pareto) | `pareto` | Value in the unit of scale, >= scale. |
| [`SAMPLING.STANDARD_NORMAL`](#standard_normal) | `standard_normal` | Dimensionless value. |
| [`SAMPLING.NORMAL`](#normal) | `normal` | Value in the unit of mean. |
| [`SAMPLING.NORMAL_TAIL`](#normal_tail) | `normal_tail` | Dimensionless value >= a. |
| [`SAMPLING.GAMMA`](#gamma) | `gamma` | Value in the unit of scale, > 0. |
| [`SAMPLING.BETA`](#beta) | `beta` | Dimensionless value in [0, 1]. |
| [`SAMPLING.ALIAS_BUILD`](#alias_build) | `alias_build` | One row: total, then n thresholds, n aliases and n work entries (n = weight count). |
| [`SAMPLING.ALIAS_SAMPLE`](#alias_sample) | `alias_sample` | Dimensionless index in [0, n). |
| [`SAMPLING.CHI_SQUARED`](#chi_squared) | `chi_squared` | Dimensionless sample >= 0. |
| [`SAMPLING.STUDENT_T`](#student_t) | `student_t` | Dimensionless sample. |
| [`SAMPLING.BERNOULLI`](#bernoulli) | `bernoulli` | Dimensionless TRUE with probability p, otherwise FALSE. |
| [`SAMPLING.BERNOULLI_RATIO`](#bernoulli_ratio) | `bernoulli_ratio` | Dimensionless TRUE with probability numerator/denominator, otherwise FALSE. |
| [`SAMPLING.GEOMETRIC`](#geometric) | `geometric` | Dimensionless whole-number count >= 0; large integers are digit text. |
| [`SAMPLING.STRATIFIED`](#stratified) | `stratified` | Column of dimensionless samples in their respective strata of [0, 1). |
| [`SAMPLING.LATIN_HYPERCUBE`](#latin_hypercube) | `latin_hypercube` | Column of dimensionless coordinates in [0, 1), in point-major order. |
| [`SAMPLING.CHOOSE_SORTED`](#choose_sorted) | `choose_sorted` | Column of distinct dimensionless indices in [0, n); large integers are digit text. |
| [`SAMPLING.RESERVOIR_OFFER`](#reservoir_offer) | `reservoir_offer` | One row: updated items (caller units), then seen (dimensionless); large integers are digit text. |
| [`SAMPLING.WEIGHTED_RESERVOIR_OFFER`](#weighted_reservoir_offer) | `weighted_reservoir_offer` | One row: items (caller units), keys, len (dimensionless); large integers are digit text. |
| `SAMPLING.NORMAL_TRUNCATED` | `normal_truncated` | Dimensionless value in [lower, upper]. |
| `SAMPLING.NORMAL_BETWEEN` | `normal_between` | Value in the unit of mean, in [lower, upper]. |
| `SAMPLING.ALIAS_WEIGHTS_FROM_FLOAT` | `alias_weights_from_float` | One row: lost count, then the scaled whole-number weights (large ones as digit text). |
| `SAMPLING.ALIAS_BUILD_FLOAT` | `alias_build_float` | One row: total, n scaled weights, n thresholds, n aliases and n work entries. |
| `SAMPLING.CHOLESKY_LOWER` | `cholesky_lower` | Column of n times n factor entries, row by row, in the unit of the input roots. |
| `SAMPLING.MULTIVARIATE_NORMAL` | `multivariate_normal` | Column of sample values in the units of mean. |
| `SAMPLING.UNIT_SPHERE` | `unit_sphere` | Column of coordinates with squares that sum to 1. |
| `SAMPLING.UNIT_BALL` | `unit_ball` | Column of coordinates with squares that sum to at most 1. |
| `SAMPLING.DIRICHLET` | `dirichlet` | Column of dimensionless proportions in [0, 1], summing to 1 up to rounding. |
| `SAMPLING.FISHER_F` | `fisher_f` | Dimensionless sample >= 0. |
| `SAMPLING.POISSON` | `poisson` | Dimensionless whole-number count; large integers are digit text. |
| `SAMPLING.BINOMIAL` | `binomial` | Dimensionless count in [0, n]. |
| `SAMPLING.HYPERGEOMETRIC` | `hypergeometric` | Dimensionless whole-number marked count. |
| `SAMPLING.MULTINOMIAL` | `multinomial` | Column of dimensionless whole-number counts summing to n. |
| `SAMPLING.LATIN_HYPERCUBE_CENTERED` | `latin_hypercube_centered` | Column of dimensionless stratum midpoints in [0, 1), in point-major order. |
| `SAMPLING.JITTERED_GRID` | `jittered_grid` | Column of k^d times d dimensionless coordinates in lexicographic cell order. |
| `SAMPLING.RESERVOIR_SKIP_START` | `reservoir_skip_start` | Dimensionless starting weight exp(ln(U)/k). |
| `SAMPLING.RESERVOIR_SKIP_NEXT` | `reservoir_skip_next` | One row: w, skip, slot, all dimensionless; large integers are digit text. |
| `SAMPLING.VON_MISES` | `von_mises` | Angle in radians in (-pi, pi]. |
| `SAMPLING.LATIN_HYPERCUBE_CENTRED` | `latin_hypercube_centered` | Deprecated forwarding alias of `SAMPLING.LATIN_HYPERCUBE_CENTERED`; same arguments, same column of midpoints. |

`SAMPLING.LATIN_HYPERCUBE_CENTRED` is a deprecated forwarding alias of
`SAMPLING.LATIN_HYPERCUBE_CENTERED`. Existing worksheets keep the same arguments,
column shape, errors and sample bits.


### UNIFORM_OPEN

**In plain words:** Gives you one random number between 0 and 1, never 0 and never 1. Use it when you need a plain random fraction.

- **Call:** `=SAMPLING.UNIFORM_OPEN(bits)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `bits` | number | dimensionless | 64 random bits, any value | u64 word, whole number in [0, 2^64) |

- **Result:** Dimensionless value from 2^-53 to 1 - 2^-53. A result with many values spills into the cells next to the formula.
- **Errors:**
- `#NUM!`: not given for a valid call.
- `#VALUE!`: an argument has a wrong type or shape. Give numbers or a range as the table says.
- **Single precision:** the add-in has no single-precision form. It uses double precision only.
- **Example:** the cells A1:H8 hold the example words (see Quick start).

<!-- page-example -->
```text
=SAMPLING.UNIFORM_OPEN(9223372036854775808) | 0.5
```

- **Method:** Turns the bits into a fraction with exact spacing.

### UNIFORM_FINE

**In plain words:** Gives you one random number between 0 and 1, with fine detail near 0. Use it when very small values must also occur.

- **Call:** `=SAMPLING.UNIFORM_FINE(rng)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `rng` | range | dimensionless | the random words, one in each cell | whole numbers in [0, 2^64), read row by row; enough for the method |

- **Result:** Dimensionless value in (0, 1), reaching the smallest normal f64. A result with many values spills into the cells next to the formula.
- **Errors:**
- `#NUM!`: not given for a valid call.
- `#VALUE!`: the range has too few words, or a word is not a whole number in [0, 2^64). Give a larger range of whole numbers.
- **Single precision:** the add-in has no single-precision form. It uses double precision only.
- **Example:** the cells A1:H8 hold the example words (see Quick start).

<!-- page-example -->
```text
=SAMPLING.UNIFORM_FINE(A1:H8) | 0.625
```

- **Method:** Draws bits again to add detail, so tiny values keep their true chance.

### UNIFORM_BELOW

**In plain words:** Gives you a random whole number from 0 up to, but not including, n. Use it to roll a die or to pick a random position in a list.

- **Call:** `=SAMPLING.UNIFORM_BELOW(n, rng)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | number | dimensionless | a count, whole number | whole-number bound in [1, 2^64) |
| `rng` | range | dimensionless | the random words, one in each cell | whole numbers in [0, 2^64), read row by row; enough for the method |

- **Result:** Dimensionless index in [0, n); large integers are digit text. A result with many values spills into the cells next to the formula.
- **Errors:**
- `#NUM!`: an input is not valid or the result cannot be shown. Cause: `n` is 0. It also fails if the random source keeps giving bad bits (a source that repeats one value). Correct the input.
- `#VALUE!`: the range has too few words, or a word is not a whole number in [0, 2^64). Give a larger range of whole numbers.
- **Single precision:** the add-in has no single-precision form. It uses double precision only.
- **Example:** the cells A1:H8 hold the example words (see Quick start).

<!-- page-example -->
```text
=SAMPLING.UNIFORM_BELOW(10,A1:H8) | 2
```

- **Method:** Throws away bits that would favour some values, so the result has no bias.

### SHUFFLE

**In plain words:** Puts the items of a list in a random order. Use it to deal cards or to mix test data.

- **Call:** `=SAMPLING.SHUFFLE(items, rng)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `items` | range | Values with caller units | a list that you own | whole numbers in [0, 2^64), read row by row; may be empty |
| `rng` | range | dimensionless | the random words, one in each cell | whole numbers in [0, 2^64), read row by row; enough for the method |

- **Result:** Column with the input units; large integers are digit text. A result with many values spills into the cells next to the formula.
- **Errors:**
- `#NUM!`: an input is not valid or the result cannot be shown. Cause: the list length does not fit in a 64-bit count, or the random source is bad. Correct the input.
- `#VALUE!`: the range has too few words, or a word is not a whole number in [0, 2^64). Give a larger range of whole numbers.
- **Single precision:** the add-in has no single-precision form. It uses double precision only.
- **Example:** the cells A1:H8 hold the example words (see Quick start).

<!-- page-example -->
```text
=SAMPLING.SHUFFLE({1,2,3,4,5},A1:H8) | 4 5 1 2 3
```

- **Method:** Fisher and Yates method: go through the list and swap each item with a random earlier place.

### EXPONENTIAL

**In plain words:** Gives you a random waiting time between events that arrive at a steady average rate. Use it for the time until the next phone call or the next failure.

- **Call:** `=SAMPLING.EXPONENTIAL(rate, rng)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `rate` | number | Events per unit of time | events per unit of time | Finite, > 0 |
| `rng` | range | dimensionless | the random words, one in each cell | whole numbers in [0, 2^64), read row by row; enough for the method |

- **Result:** Time in the unit of 1/rate, >= 0. A result with many values spills into the cells next to the formula.
- **Errors:**
- `#NUM!`: an input is not valid or the result cannot be shown. Cause: an input is outside its range, or the result is too large for the number type, or the random source is bad. Correct the input.
- `#VALUE!`: the range has too few words, or a word is not a whole number in [0, 2^64). Give a larger range of whole numbers.
- **Single precision:** the add-in has no single-precision form. It uses double precision only.
- **Example:** the cells A1:H8 hold the example words (see Quick start).

<!-- page-example -->
```text
=SAMPLING.EXPONENTIAL(2,A1:H8) | 0.980829253012
```

- **Method:** Turns a uniform number into a time with the inverse of the cumulative chance.

### WEIBULL

**In plain words:** Gives you a random lifetime of a part that wears out or fails early. Use it to model how long a machine part lasts.

- **Call:** `=SAMPLING.WEIBULL(shape, scale, rng)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `shape` | number | dimensionless | no unit | Finite, > 0 |
| `scale` | number | Unit of the result | same unit as the result | Finite, > 0 |
| `rng` | range | dimensionless | the random words, one in each cell | whole numbers in [0, 2^64), read row by row; enough for the method |

- **Result:** Value in the unit of scale, >= 0. A result with many values spills into the cells next to the formula.
- **Errors:**
- `#NUM!`: an input is not valid or the result cannot be shown. Cause: an input is outside its range, or the result is too large for the number type, or the random source is bad. Correct the input.
- `#VALUE!`: the range has too few words, or a word is not a whole number in [0, 2^64). Give a larger range of whole numbers.
- **Single precision:** the add-in has no single-precision form. It uses double precision only.
- **Example:** the cells A1:H8 hold the example words (see Quick start).

<!-- page-example -->
```text
=SAMPLING.WEIBULL(1.5,2,A1:H8) | 3.13409579096
```

- **Method:** Turns a uniform number into a lifetime with the inverse of the cumulative chance.

### GUMBEL

**In plain words:** Gives you a random value for the largest of many things, such as the highest flood in a year. Use it to model extremes.

- **Call:** `=SAMPLING.GUMBEL(location, scale, rng)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `location` | number | Unit of the result | any unit | finite |
| `scale` | number | Unit of the result | same unit | Finite, > 0 |
| `rng` | range | dimensionless | the random words, one in each cell | whole numbers in [0, 2^64), read row by row; enough for the method |

- **Result:** Value in the unit of location. A result with many values spills into the cells next to the formula.
- **Errors:**
- `#NUM!`: an input is not valid or the result cannot be shown. Cause: an input is outside its range, or the result is too large for the number type, or the random source is bad. Correct the input.
- `#VALUE!`: the range has too few words, or a word is not a whole number in [0, 2^64). Give a larger range of whole numbers.
- **Single precision:** the add-in has no single-precision form. It uses double precision only.
- **Example:** the cells A1:H8 hold the example words (see Quick start).

<!-- page-example -->
```text
=SAMPLING.GUMBEL(0,1,A1:H8) | 1.88684034768
```

- **Method:** Turns a uniform number into a value with the inverse of the cumulative chance.

### LOGISTIC

**In plain words:** Gives you a random value with a bell shape that has longer tails than the normal bell. Use it for noise with some far values.

- **Call:** `=SAMPLING.LOGISTIC(location, scale, rng)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `location` | number | Unit of the result | any unit | finite |
| `scale` | number | Unit of the result | same unit | Finite, > 0 |
| `rng` | range | dimensionless | the random words, one in each cell | whole numbers in [0, 2^64), read row by row; enough for the method |

- **Result:** Value in the unit of location. A result with many values spills into the cells next to the formula.
- **Errors:**
- `#NUM!`: an input is not valid or the result cannot be shown. Cause: an input is outside its range, or the result is too large for the number type, or the random source is bad. Correct the input.
- `#VALUE!`: the range has too few words, or a word is not a whole number in [0, 2^64). Give a larger range of whole numbers.
- **Single precision:** the add-in has no single-precision form. It uses double precision only.
- **Example:** the cells A1:H8 hold the example words (see Quick start).

<!-- page-example -->
```text
=SAMPLING.LOGISTIC(0,1,A1:H8) | 1.8101086079
```

- **Method:** Turns a uniform number into a value with the inverse of the cumulative chance.

### CAUCHY

**In plain words:** Gives you random values that are often near the centre but sometimes very far from it. Use it to test code against wild outliers.

- **Call:** `=SAMPLING.CAUCHY(location, scale, rng)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `location` | number | Unit of the result | any unit | finite |
| `scale` | number | Unit of the result | same unit | Finite, > 0 |
| `rng` | range | dimensionless | the random words, one in each cell | whole numbers in [0, 2^64), read row by row; enough for the method |

- **Result:** Value in the unit of location. A result with many values spills into the cells next to the formula.
- **Errors:**
- `#NUM!`: an input is not valid or the result cannot be shown. Cause: an input is outside its range, or the result is too large for the number type, or the random source is bad. Correct the input.
- `#VALUE!`: the range has too few words, or a word is not a whole number in [0, 2^64). Give a larger range of whole numbers.
- **Single precision:** the add-in has no single-precision form. It uses double precision only.
- **Example:** the cells A1:H8 hold the example words (see Quick start).

<!-- page-example -->
```text
=SAMPLING.CAUCHY(0,1,A1:H8) | 2.11432235755
```

- **Method:** Turns a uniform number into a value with the inverse of the cumulative chance.

### PARETO

**In plain words:** Gives you a random size where small sizes are common and huge sizes are rare. Use it for income, city size or file size.

- **Call:** `=SAMPLING.PARETO(shape, scale, rng)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `shape` | number | dimensionless | no unit | Finite, > 0 |
| `scale` | number | Unit of the result | same unit as the result | Finite, > 0 |
| `rng` | range | dimensionless | the random words, one in each cell | whole numbers in [0, 2^64), read row by row; enough for the method |

- **Result:** Value in the unit of scale, >= scale. A result with many values spills into the cells next to the formula.
- **Errors:**
- `#NUM!`: an input is not valid or the result cannot be shown. Cause: an input is outside its range, or the result is too large for the number type, or the random source is bad. Correct the input.
- `#VALUE!`: the range has too few words, or a word is not a whole number in [0, 2^64). Give a larger range of whole numbers.
- **Single precision:** the add-in has no single-precision form. It uses double precision only.
- **Example:** the cells A1:H8 hold the example words (see Quick start).

<!-- page-example -->
```text
=SAMPLING.PARETO(3,1,A1:H8) | 1.92299942708
```

- **Method:** Turns a uniform number into a size with the inverse of the cumulative chance.

### STANDARD_NORMAL

**In plain words:** Gives you a random number from the bell curve with centre 0 and spread 1. Use it as noise or as a building block.

- **Call:** `=SAMPLING.STANDARD_NORMAL(rng)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `rng` | range | dimensionless | the random words, one in each cell | whole numbers in [0, 2^64), read row by row; enough for the method |

- **Result:** Dimensionless value. A result with many values spills into the cells next to the formula.
- **Errors:**
- `#NUM!`: an input is not valid or the result cannot be shown. Cause: the random source is bad. Correct the input.
- `#VALUE!`: the range has too few words, or a word is not a whole number in [0, 2^64). Give a larger range of whole numbers.
- **Single precision:** the add-in has no single-precision form. It uses double precision only.
- **Example:** the cells A1:H8 hold the example words (see Quick start).

<!-- page-example -->
```text
=SAMPLING.STANDARD_NORMAL(A1:H8) | 1.95537897976
```

- **Method:** Ziggurat method: cut the bell into 256 layers and pick a layer. A short exact step handles the far tail.

### NORMAL

**In plain words:** Gives you a random number from a bell curve with the centre and spread that you choose. Use it for heights, measurement errors or noise.

- **Call:** `=SAMPLING.NORMAL(mean, standard_deviation, rng)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `mean` | number | Unit of the result | any unit | finite |
| `standard_deviation` | number | Unit of the result | same unit | finite and > 0 |
| `rng` | range | dimensionless | the random words, one in each cell | whole numbers in [0, 2^64), read row by row; enough for the method |

- **Result:** Value in the unit of mean. A result with many values spills into the cells next to the formula.
- **Errors:**
- `#NUM!`: an input is not valid or the result cannot be shown. Cause: an input is outside its range, the result is too large, or the random source is bad. Correct the input.
- `#VALUE!`: the range has too few words, or a word is not a whole number in [0, 2^64). Give a larger range of whole numbers.
- **Single precision:** the add-in has no single-precision form. It uses double precision only.
- **Example:** the cells A1:H8 hold the example words (see Quick start).

<!-- page-example -->
```text
=SAMPLING.NORMAL(1,2,A1:H8) | 4.91075795952
```

- **Method:** Draws a standard normal number, then multiplies by the spread and adds the centre.

### NORMAL_TAIL

**In plain words:** Gives you a random number from the bell curve that is known to be above a limit. Use it to study rare, large values.

- **Call:** `=SAMPLING.NORMAL_TAIL(a, rng)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | number | dimensionless | same unit as the result, in standard deviations | cut, finite and > 0 |
| `rng` | range | dimensionless | the random words, one in each cell | whole numbers in [0, 2^64), read row by row; enough for the method |

- **Result:** Dimensionless value >= a. A result with many values spills into the cells next to the formula.
- **Errors:**
- `#NUM!`: an input is not valid or the result cannot be shown. Cause: `a` is not finite, is below 0 or is above 2^32. Or the random source is bad. Correct the input.
- `#VALUE!`: the range has too few words, or a word is not a whole number in [0, 2^64). Give a larger range of whole numbers.
- **Single precision:** the add-in has no single-precision form. It uses double precision only.
- **Example:** the cells A1:H8 hold the example words (see Quick start).

<!-- page-example -->
```text
=SAMPLING.NORMAL_TAIL(2,A1:H8) | 2.1946818776
```

- **Method:** Rejection method: draw candidates from a simple shape and keep one with the right chance.

### GAMMA

**In plain words:** Gives you a random waiting time until several events have happened. Use it for the total time of a few steps.

- **Call:** `=SAMPLING.GAMMA(shape, scale, rng)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `shape` | number | dimensionless | no unit | Finite, > 0 |
| `scale` | number | Unit of the result | unit of the result | Finite, > 0 |
| `rng` | range | dimensionless | the random words, one in each cell | whole numbers in [0, 2^64), read row by row; enough for the method |

- **Result:** Value in the unit of scale, > 0. A result with many values spills into the cells next to the formula.
- **Errors:**
- `#NUM!`: an input is not valid or the result cannot be shown. Cause: an input is outside its range, the result is too large for the number type, or the random source is bad. Correct the input.
- `#VALUE!`: the range has too few words, or a word is not a whole number in [0, 2^64). Give a larger range of whole numbers.
- **Single precision:** the add-in has no single-precision form. It uses double precision only.
- **Example:** the cells A1:H8 hold the example words (see Quick start).

<!-- page-example -->
```text
=SAMPLING.GAMMA(2,1,A1:H8) | 5.68004122658
```

- **Method:** Marsaglia and Tsang style rejection from a normal number and a uniform number.

### BETA

**In plain words:** Gives you a random fraction between 0 and 1. Use it to model a unknown rate, such as a click rate, with a prior belief.

- **Call:** `=SAMPLING.BETA(a, b, rng)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | number | dimensionless | no unit | Finite, > 0 |
| `b` | number | dimensionless | no unit | Finite, > 0 |
| `rng` | range | dimensionless | the random words, one in each cell | whole numbers in [0, 2^64), read row by row; enough for the method |

- **Result:** Dimensionless value in [0, 1]. A result with many values spills into the cells next to the formula.
- **Errors:**
- `#NUM!`: an input is not valid or the result cannot be shown. Cause: an input is outside its range, the result is too large for the number type, or the random source is bad. Correct the input.
- `#VALUE!`: the range has too few words, or a word is not a whole number in [0, 2^64). Give a larger range of whole numbers.
- **Single precision:** the add-in has no single-precision form. It uses double precision only.
- **Example:** the cells A1:H8 hold the example words (see Quick start).

<!-- page-example -->
```text
=SAMPLING.BETA(2,3,A1:H8) | 0.6479558304
```

- **Method:** Draws two gamma numbers and divides the first by their sum.

### ALIAS_BUILD

**In plain words:** Prepares a table so that you can pick items with unequal chances very fast. Use it once, then pick many times.

- **Call:** `=SAMPLING.ALIAS_BUILD(weights)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `weights` | range | dimensionless | whole numbers, no unit | whole numbers in [0, 2^64), read row by row; sum below 2^64 |

- **Result:** One row: total, then n thresholds, n aliases and n work entries (n = weight count). A result with many values spills into the cells next to the formula.
- **Errors:**
- `#NUM!`: an input is not valid or the result cannot be shown. Cause: the weights are empty, too many, or have a sum of 0 or too large. Or a list has the wrong length. Correct the input.
- `#VALUE!`: an argument has a wrong type or shape. Give numbers or a range as the table says.
- **Single precision:** the add-in has no single-precision form. It uses double precision only.
- **Example:** the cells A1:H8 hold the example words (see Quick start).

<!-- page-example -->
```text
=SAMPLING.ALIAS_BUILD({3,1,2}) | 6 6 3 3 0 2 0 2 2 0
```

- **Method:** Walker and Vose alias method with whole numbers, so there is no rounding.

### ALIAS_SAMPLE

**In plain words:** Picks one item from a prepared table. An item with a higher weight comes more often. Use it for a loaded die or a lottery.

- **Call:** `=SAMPLING.ALIAS_SAMPLE(threshold, alias, total, rng)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `threshold` | range | dimensionless | threshold | whole numbers in [0, 2^64), one per weight, read row by row |
| `alias` | range | dimensionless | alias | indices in [0, n), one per weight, read row by row |
| `total` | number | dimensionless | whole number | whole number in [1, 2^64), the weight total |
| `rng` | range | dimensionless | the random words, one in each cell | whole numbers in [0, 2^64), read row by row; enough for the method |

- **Result:** Dimensionless index in [0, n). A result with many values spills into the cells next to the formula.
- **Errors:**
- `#NUM!`: an input is not valid or the result cannot be shown. Cause: the table is empty, the lists differ in length, `total` is 0, or the table has a bad index. Or the random source is bad. Correct the input.
- `#VALUE!`: the range has too few words, or a word is not a whole number in [0, 2^64). Give a larger range of whole numbers.
- **Single precision:** the add-in has no single-precision form. It uses double precision only.
- **Example:** the cells A1:H8 hold the example words (see Quick start).

<!-- page-example -->
```text
=SAMPLING.ALIAS_SAMPLE({6,3,3},{0,2,0},6,A1:H8) | 1
```

- **Method:** Picks a random table place, then keeps it or takes its alias, with exact whole-number tests.

### CHI_SQUARED

**In plain words:** Gives you a random number that behaves like a sum of squared bell-curve numbers. Use it to test how large a spread is.

- **Call:** `=SAMPLING.CHI_SQUARED(degrees_of_freedom, rng)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `degrees_of_freedom` | number | dimensionless | a count, may be a fraction | finite and > 0 |
| `rng` | range | dimensionless | the random words, one in each cell | whole numbers in [0, 2^64), read row by row; enough for the method |

- **Result:** Dimensionless sample >= 0. A result with many values spills into the cells next to the formula.
- **Errors:**
- `#NUM!`: an input is not valid or the result cannot be shown. Cause: an input is outside its range, the result is too large for the number type, or the random source is bad. Correct the input.
- `#VALUE!`: the range has too few words, or a word is not a whole number in [0, 2^64). Give a larger range of whole numbers.
- **Single precision:** the add-in has no single-precision form. It uses double precision only.
- **Example:** the cells A1:H8 hold the example words (see Quick start).

<!-- page-example -->
```text
=SAMPLING.CHI_SQUARED(3,A1:H8) | 9.61916572883
```

- **Method:** Draws a gamma number and doubles it.

### STUDENT_T

**In plain words:** Gives you a random number from the t shape, a bell curve with heavy tails. Use it for small samples or for noise with outliers.

- **Call:** `=SAMPLING.STUDENT_T(degrees_of_freedom, rng)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `degrees_of_freedom` | number | dimensionless | a count, may be a fraction | finite and > 0 |
| `rng` | range | dimensionless | the random words, one in each cell | whole numbers in [0, 2^64), read row by row; enough for the method |

- **Result:** Dimensionless sample. A result with many values spills into the cells next to the formula.
- **Errors:**
- `#NUM!`: an input is not valid or the result cannot be shown. Cause: an input is outside its range, the result is too large for the number type, or the random source is bad. Correct the input.
- `#VALUE!`: the range has too few words, or a word is not a whole number in [0, 2^64). Give a larger range of whole numbers.
- **Single precision:** the add-in has no single-precision form. It uses double precision only.
- **Example:** the cells A1:H8 hold the example words (see Quick start).

<!-- page-example -->
```text
=SAMPLING.STUDENT_T(5,A1:H8) | 1.55602433266
```

- **Method:** Divides a normal number by the square root of a scaled chi-squared number.

### BERNOULLI

**In plain words:** Gives you true or false, where true has the chance that you set. Use it for a coin flip or for a yes or no event.

- **Call:** `=SAMPLING.BERNOULLI(p, rng)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | number | dimensionless | chance, no unit | finite probability in [0, 1] |
| `rng` | range | dimensionless | the random words, one in each cell | whole numbers in [0, 2^64), read row by row; enough for the method |

- **Result:** Dimensionless TRUE with probability p, otherwise FALSE. A result with many values spills into the cells next to the formula.
- **Errors:**
- `#NUM!`: an input is not valid or the result cannot be shown. Cause: `p` is not finite or is outside 0 to 1. Correct the input.
- `#VALUE!`: the range has too few words, or a word is not a whole number in [0, 2^64). Give a larger range of whole numbers.
- **Single precision:** the add-in has no single-precision form. It uses double precision only.
- **Example:** the cells A1:H8 hold the example words (see Quick start).

<!-- page-example -->
```text
=SAMPLING.BERNOULLI(0.75,A1:H8) | TRUE
```

- **Method:** Compares random bits with the exact binary value of `p`.

### BERNOULLI_RATIO

**In plain words:** Gives you true or false, where the chance is a fraction of two whole numbers. Use it when the chance is exact, such as 3 in 7.

- **Call:** `=SAMPLING.BERNOULLI_RATIO(numerator, denominator, rng)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `numerator` | number | dimensionless | whole number | whole number in [0, denominator] |
| `denominator` | number | dimensionless | whole number | whole number in [1, 2^64) |
| `rng` | range | dimensionless | the random words, one in each cell | whole numbers in [0, 2^64), read row by row; enough for the method |

- **Result:** Dimensionless TRUE with probability numerator/denominator, otherwise FALSE. A result with many values spills into the cells next to the formula.
- **Errors:**
- `#NUM!`: an input is not valid or the result cannot be shown. Cause: the denominator is 0, or the numerator is above the denominator. Correct the input.
- `#VALUE!`: the range has too few words, or a word is not a whole number in [0, 2^64). Give a larger range of whole numbers.
- **Single precision:** the add-in has no single-precision form. It uses double precision only.
- **Example:** the cells A1:H8 hold the example words (see Quick start).

<!-- page-example -->
```text
=SAMPLING.BERNOULLI_RATIO(3,4,A1:H8) | TRUE
```

- **Method:** Picks a whole number below the denominator and tests if it is below the numerator.

### GEOMETRIC

**In plain words:** Gives you the number of failures before the first success. Use it to count how many tries you need.

- **Call:** `=SAMPLING.GEOMETRIC(p, rng)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | number | dimensionless | chance, no unit | finite probability in (0, 1] |
| `rng` | range | dimensionless | the random words, one in each cell | whole numbers in [0, 2^64), read row by row; enough for the method |

- **Result:** Dimensionless whole-number count >= 0; large integers are digit text. A result with many values spills into the cells next to the formula.
- **Errors:**
- `#NUM!`: an input is not valid or the result cannot be shown. Cause: `p` is not finite, is 0 or is above 1. Or the random source is bad. Correct the input.
- `#VALUE!`: the range has too few words, or a word is not a whole number in [0, 2^64). Give a larger range of whole numbers.
- **Single precision:** the add-in has no single-precision form. It uses double precision only.
- **Example:** the cells A1:H8 hold the example words (see Quick start).

<!-- page-example -->
```text
=SAMPLING.GEOMETRIC(0.2,A1:H8) | 2
```

- **Method:** Turns a uniform number into a count with the inverse of the cumulative chance.

### STRATIFIED

**In plain words:** Splits the range 0 to 1 into equal parts and puts one random point in each part. Use it to cover a range evenly.

- **Call:** `=SAMPLING.STRATIFIED(out, rng)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `out` | number | dimensionless | a list that you own | whole-number output length in [1, 2^32) |
| `rng` | range | dimensionless | the random words, one in each cell | whole numbers in [0, 2^64), read row by row; enough for the method |

- **Result:** Column of dimensionless samples in their respective strata of [0, 1). A result with many values spills into the cells next to the formula.
- **Errors:**
- `#NUM!`: an input is not valid or the result cannot be shown. Cause: the length of `out` is 0 or 2^32 or more. Correct the input.
- `#VALUE!`: the range has too few words, or a word is not a whole number in [0, 2^64). Give a larger range of whole numbers.
- **Single precision:** the add-in has no single-precision form. It uses double precision only.
- **Example:** the cells A1:H8 hold the example words (see Quick start).

<!-- page-example -->
```text
=SAMPLING.STRATIFIED(4,A1:H8) | 0.125 0.3125 0.53125 0.765625
```

- **Method:** Draws one random point in each part: point i is (i + U) / n for a random fraction U.

### LATIN_HYPERCUBE

**In plain words:** Makes random points in several dimensions so that each dimension is covered evenly. Use it to plan computer experiments.

- **Call:** `=SAMPLING.LATIN_HYPERCUBE(n, out, rng)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | number | dimensionless | a count | whole-number point count in [1, 2^32) |
| `out` | number | dimensionless | a list that you own | whole-number output length, at least n and divisible by n |
| `rng` | range | dimensionless | the random words, one in each cell | whole numbers in [0, 2^64), read row by row; enough for the method |

- **Result:** Column of dimensionless coordinates in [0, 1), in point-major order. A result with many values spills into the cells next to the formula.
- **Errors:**
- `#NUM!`: an input is not valid or the result cannot be shown. Cause: `n` is outside its range, `out` has the wrong length, or `perm` is not of length `n`. Correct the input.
- `#VALUE!`: the range has too few words, or a word is not a whole number in [0, 2^64). Give a larger range of whole numbers.
- **Single precision:** the add-in has no single-precision form. It uses double precision only.
- **Example:** the cells A1:H8 hold the example words (see Quick start).

<!-- page-example -->
```text
=SAMPLING.LATIN_HYPERCUBE(3,6,A1:H8) | 0.708333333333 0.354166666667 0.0208333333333 0.833333333333 0.5 0.0833333333333
```

- **Method:** Mixes the order of the parts in each dimension and draws a random point inside each part.

### CHOOSE_SORTED

**In plain words:** Picks k different numbers from 0 up to n minus 1, in increasing order. Use it to choose a random sample without repeats.

- **Call:** `=SAMPLING.CHOOSE_SORTED(n, out, rng)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | number | dimensionless | a count | whole-number population size in [0, 2^64) |
| `out` | number | dimensionless | a list that you own | whole-number subset size in [0, n] |
| `rng` | range | dimensionless | the random words, one in each cell | whole numbers in [0, 2^64), read row by row; enough for the method |

- **Result:** Column of distinct dimensionless indices in [0, n); large integers are digit text. A result with many values spills into the cells next to the formula.
- **Errors:**
- `#NUM!`: an input is not valid or the result cannot be shown. Cause: the length of `out` is above `n`, or the random source is bad. Correct the input.
- `#VALUE!`: the range has too few words, or a word is not a whole number in [0, 2^64). Give a larger range of whole numbers.
- **Single precision:** the add-in has no single-precision form. It uses double precision only.
- **Example:** the cells A1:H8 hold the example words (see Quick start).

<!-- page-example -->
```text
=SAMPLING.CHOOSE_SORTED(10,3,A1:H8) | 1 2 4
```

- **Method:** Floyd method: it gives each group of k the same chance.

### RESERVOIR_OFFER

**In plain words:** Keeps a fair random sample of a stream when you do not know how long the stream is. Call it once for each item.

- **Call:** `=SAMPLING.RESERVOIR_OFFER(items, seen, item, rng)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `items` | range | Caller-unit whole numbers in [0 | a list that you own | 2^64), nonempty, read row by row |
| `seen` | number | dimensionless | a count | whole-number prior offer count in [0, 2^64 - 1) |
| `item` | number | Caller-unit whole-number identifier in [0 | a whole number | 2^64) |
| `rng` | range | dimensionless | the random words, one in each cell | whole numbers in [0, 2^64), read row by row; enough for the method |

- **Result:** One row: updated items (caller units), then seen (dimensionless); large integers are digit text. A result with many values spills into the cells next to the formula.
- **Errors:**
- `#NUM!`: an input is not valid or the result cannot be shown. Cause: `items` is empty, or `seen` is at the largest 64-bit number. Or the random source is bad. Correct the input.
- `#VALUE!`: the range has too few words, or a word is not a whole number in [0, 2^64). Give a larger range of whole numbers.
- **Single precision:** the add-in has no single-precision form. It uses double precision only.
- **Example:** the cells A1:H8 hold the example words (see Quick start).

<!-- page-example -->
```text
=SAMPLING.RESERVOIR_OFFER({10,20,30},5,99,A1:H8) | 10 99 30 6
```

- **Method:** Algorithm R: fill the places first, then replace a random place with a falling chance.

### WEIGHTED_RESERVOIR_OFFER

**In plain words:** Keeps a random sample of a stream where some items count more than others. Call it once for each item with its weight.

- **Call:** `=SAMPLING.WEIGHTED_RESERVOIR_OFFER(items, keys, len, item, weight, rng)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `items` | range | Caller-unit whole numbers in [0 | a list that you own | 2^64), nonempty, read row by row |
| `keys` | range | dimensionless | a list that you own | keys, same length as items, read row by row |
| `len` | number | dimensionless | a count | whole-number filled length in [0, items.length] |
| `item` | number | Caller-unit whole-number identifier in [0 | a whole number | 2^64) |
| `weight` | number | Finite nonnegative relative weight, common units across offers | no unit | none stated |
| `rng` | range | dimensionless | the random words, one in each cell | whole numbers in [0, 2^64), read row by row; enough for the method |

- **Result:** One row: items (caller units), keys, len (dimensionless); large integers are digit text. A result with many values spills into the cells next to the formula.
- **Errors:**
- `#NUM!`: an input is not valid or the result cannot be shown. Cause: `items` is empty, `keys` has a different length, `len` is too large, or `weight` is not finite or is below 0. Correct the input.
- `#VALUE!`: the range has too few words, or a word is not a whole number in [0, 2^64). Give a larger range of whole numbers.
- **Single precision:** the add-in has no single-precision form. It uses double precision only.
- **Example:** the cells A1:H8 hold the example words (see Quick start).

<!-- page-example -->
```text
=SAMPLING.WEIGHTED_RESERVOIR_OFFER({10,20,30},{0,0,0},0,99,2,A1:H8) | 99 20 30 -0.235001814623 0 0 1
```

- **Method:** Gives each item a random key from its weight and keeps the items with the best keys.

### VON_MISES

**In plain words:** Gives you a random direction as an angle in radians. You set the preferred angle and how tightly the directions group around it. Concentration 0 gives any direction with equal chance.

- **Call:** `=SAMPLING.VON_MISES(location, concentration, rng)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `location` | number | radians | the preferred angle | finite |
| `concentration` | number | dimensionless | the spread; a large value groups the angles near `location` | finite, in [0, 1e15] |
| `rng` | range | dimensionless | the random words, one in each cell | whole numbers in [0, 2^64), read row by row; two words for each try |

- **Result:** Angle in radians in (-pi, pi].
- **Errors:**
- `#NUM!`: an input is not valid. Cause: `location` is not finite, or `concentration` is not finite, is below 0 or is above 1e15. Correct the input.
- `#VALUE!`: the range has too few words, or a word is not a whole number in [0, 2^64). Give a larger range of whole numbers.
- **Single precision:** the add-in has no single-precision form. It uses double precision only.
- **Example:** the cells A1:H8 hold the example words (see Quick start).

<!-- page-example -->
```text
=SAMPLING.VON_MISES(1,2,A1:H8) | 1
```

- **Method:** Rejection method: draw an angle from a simple shape and keep it with the right chance.

## Errors

| Sampling error | Excel cell |
|---|---|
| `invalid_input` (including invalid integer cells) | `#NUM!` |
| `no_value` (a result cannot be represented) | `#NUM!` |
| `no_convergence` (round limit reached) | `#VALUE!` |
| `bad_call` (including exhausted random words) | `#VALUE!` |
| `null_pointer`, `panic`, `unknown_error` | `#VALUE!` |

Hover over an error cell to see its message: the core input field followed by `: ` and the reason, or just the reason if there is no field. For example, a negative exponential rate reports `rate: must be finite and positive`. The runtime constructs `CustomFunctions.Error` with this message. `#N/A` is available in the runtime's error factory but no current sampling error maps to it. Exceptions outside `SamplingError`, such as initialization failures, are rethrown rather than translated by the adapter.

## Number types

Excel has one number type, the double (64-bit floating point). The add-in uses double precision only. There are no single-precision functions.

- A random word is a whole number in [0, 2^64). Excel can hold only some of them exactly above 2^53. Use powers of two, or numbers that Excel shows exactly.
- A whole-number result above 2^53 is shown as text made of its decimal digits. Do not use that text as a number input.
- A result with many values spills into the cells next to the formula. A matrix input is read row by row. A point set is written point by point.
- TRUE and FALSE are the results of `SAMPLING.BERNOULLI` and `SAMPLING.BERNOULLI_RATIO`.
- Indices start at zero.

## Accuracy

The add-in does not calculate samples in JavaScript. It calls the same compiled code as the other languages. The same words and arguments give the same result bits as the Rust library. The library was compared with independent methods; see [the validation report](https://github.com/ricemath/ricemath-sampling/blob/main/docs/validation-report.json) for the checks and the largest errors. Excel shows 12 significant digits in the examples; the cell holds more.

The batch functions are in the Rust library only.
Not in this language: uniform_open_batch, stratified_batch, batch_kernel

## Release notes

No version of the Excel add-in is released. It is only in this repository. These releases of the library change nothing for an Excel user today: JavaScript 0.1.1 (2026-12-12) on npm, Python 0.1.1 (2026-12-10) on PyPI, Rust 0.1.1 (2026-12-09) and 0.1.0 (2026-12-08) on crates.io. Build the add-in from a checkout to get the newest functions.

Read the full list in [CHANGELOG.md](https://github.com/ricemath/ricemath-sampling/blob/main/CHANGELOG.md).

## Help

Report a problem or ask a question on [the issues page](https://github.com/ricemath/ricemath-sampling/issues).

## Technical notes

### Status

The Office.js add-in is implemented in `excel/`. Nothing is published: no AppSource listing or npm package. The native Excel XLL chain follows this Office.js chain. This document covers the Office.js add-in only.

### How it works

The manifest declares a long-lived shared runtime page, `excel/src/functions.html`. It loads Office.js and the compiled `register.js`. After `Office.onReady`, registration fetches the adjacent `sampling.wasm`, loads it through `wasm/js/sampling.js`, calls `setEngine`, installs the Office error factory and associates every function ID with its implementation.

`excel/tools/addin.mjs functions-json` generates `excel/generated/functions.json` from the JSDoc descriptions, argument documentation and signatures in `excel/src/functions.ts`. The manifest points Excel to that metadata and the `SAMPLING` namespace. `functions-json --check` detects stale generated metadata without changing it.

The TypeScript functions adapt cell numbers, booleans and ranges to the wasm wrapper and reshape its results. The sampling arithmetic stays in Rust, with transcendental operations through `libm`. The wrapper uses f64 slots and transports u64 values as raw bits; it does not recalculate samples in JavaScript. See [the WebAssembly interface](wasm.md) for the ABI and fixture replay. A wasm instance has shared call state: use one per thread and do not call the same instance concurrently.

### Lint and tests

Install host tools once, outside the project (not in the gate):

```sh
npm install --prefix ~/.local/share/ricemath-js-tools typescript eslint typescript-eslint prettier @types/node
export PATH="$HOME/.local/share/ricemath-js-tools/node_modules/.bin:$PATH"
```

`RICEMATH_JS_TOOLS` can override that prefix for the gate and ESLint configuration. The add-in has no runtime npm dependency and `excel/package.json` is private. TypeScript is erasable and imports are rewritten to `.js` by the build.

Run the project gate with `nice -n 10 tools/gate.sh`. Its Excel steps are:

| Gate step | Check |
|---|---|
| `Excel: functions.json matches the JSDoc` | `node excel/tools/addin.mjs functions-json --check` |
| `Excel: tsc --strict --noEmit` | Check `excel/tsconfig.json` and every `excel/tests/*.test.ts`, with Node types from the host prefix. The docs test imports the example, so it is also type checked. |
| `Excel: eslint (typescript-eslint strict) and prettier --check` | Strict typed ESLint on `excel/src` and `excel/tests`; Prettier on all of `excel/`. |
| `Excel: manifest check` | `node excel/tools/addin.mjs check-manifest` checks local XML structure, version, namespace and resource paths. |
| `Excel: custom functions under Node over the wasm module` | `node --experimental-strip-types --test excel/tests/*.test.ts` with the module and native replay paths in the environment. No Excel host is needed. |
| `Excel: add-in build` | `node excel/tools/addin.mjs build target/excel/dist` compiles and copies resources, including the already-built wasm module. |

An ESLint exception must be on the smallest applicable line, with the syntax `// eslint-disable-next-line <rule> -- <reason>`. No unnamed or blanket exception is allowed. Keep every Excel file Prettier clean. The gate never runs `npm install`.

The Node tests cover dispatch, integer conversion, errors, spill layouts, fixture replay, generated metadata, manifest checks, registration and build resources. `excel/tests/docs.test.ts` checks every function ID, the document sections, the exact example source and the output line by line. Its mutation check proves that a changed output line fails with that line number. Each new test runs in under one minute.

After building wasm, run the documentation check alone:

```sh
RICEMATH_SAMPLING_WASM="$PWD/target/wasm/sampling.wasm" node --experimental-strip-types --test excel/tests/docs.test.ts
```

`excel/tests/page_examples.test.ts` evaluates every `<!-- page-example -->` block of this page through the adapter code over the wasm module. It compares each line with the page.

### Example source

```ts
import { readFile } from "node:fs/promises";
import { pathToFileURL } from "node:url";
import { load } from "../../wasm/js/sampling.js";
import { setEngine } from "../src/engine.ts";
import * as sampling from "../src/functions.ts";

export async function example(path: string): Promise<string> {
  setEngine(await load(await readFile(path)));
  // These powers of two are exact Excel numbers, used only to replay this example.
  const rng = [[2 ** 63, 2 ** 62, 2 ** 61, 2 ** 60]];
  const rows: [string, () => number | boolean][] = [
    ["=SAMPLING.UNIFORM_OPEN(2^63)", (): number => sampling.uniform_open(2 ** 63)],
    ["=SAMPLING.EXPONENTIAL(2,A1:D1)", (): number => sampling.exponential(2, rng)],
    ["=SAMPLING.STANDARD_NORMAL(A1:D1)", (): number => sampling.standard_normal(rng)],
    ["=SAMPLING.BERNOULLI(0.75,A1:D1)", (): boolean => sampling.bernoulli(0.75, rng)],
    ["=SAMPLING.EXPONENTIAL(-1,A1:D1)", (): number => sampling.exponential(-1, rng)],
    ["=SAMPLING.GAMMA(2,1,A3)", (): number => sampling.gamma(2, 1, [[2 ** 63]])],
  ];
  const lines = ["Formula | Cell value (12 significant digits); hover message"];
  for (const [formula, calculate] of rows) {
    try {
      const value = calculate();
      const display =
        typeof value === "boolean" ? (value ? "TRUE" : "FALSE") : value.toPrecision(12);
      lines.push(`${formula} | ${display}`);
    } catch (error) {
      if (!(error instanceof Error) || !("code" in error) || typeof error.code !== "string") {
        throw error;
      }
      lines.push(`${formula} | ${error.code}; ${error.message}`);
    }
  }
  return lines.join("\n") + "\n";
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) {
  const path = process.argv[2];
  if (!path) throw new Error("Pass the path of ricemath_sampling_wasm.wasm as the first argument");
  process.stdout.write(await example(path));
}
```

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-sampling/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-sampling/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
