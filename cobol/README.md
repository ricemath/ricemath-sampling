# sampling, for COBOL

**Languages:** [Rust](https://github.com/ricemath/ricemath-sampling/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-sampling/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-sampling/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-sampling/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-sampling/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-sampling/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-sampling/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-sampling/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-sampling/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-sampling/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-sampling/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-sampling/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-sampling/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-sampling/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-sampling/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-sampling/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-sampling/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-sampling/blob/main/cobol/README.md)

This library makes random numbers for you. A computer cannot roll a die, so it needs a method to make numbers that look random. This page shows how to use the library from a COBOL program. You need GnuCOBOL 3 or later (`cobc`). Your program calls the C library of this project with `CALL`.

### Words to know

- **Random source:** the part that gives raw random bits. You supply it. A C function that gives 64 random bits is called a callback.
- **Status:** a whole number that each function returns. 0 means success.
- **Copybook:** a file of COBOL data descriptions that you include with `COPY`.

## Install

1. Install GnuCOBOL 3 or later. Check it with `cobc --version`.
2. Build the C library from this repository: `cargo build --release -p ricemath-sampling-capi`. This makes `target/release/libricemath_sampling_capi.so` (a shared library) and `.a` (a static library).
3. Put the folder `cobol/copy` on the copybook path of `cobc` (option `-I cobol/copy`). It holds `RMSTATUS.cpy` (status codes and constants) and `RMDETAIL.cpy` (the error detail record).
4. Link your program with the library: `-L target/release -lricemath_sampling_capi -lm`. For a shared library, set `LD_LIBRARY_PATH` to `target/release` when you run the program.

## Quick start

This program asks for the random number that 2 to the power 63 stands for. The answer is 0.5.

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. DEMO.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       COPY RMDETAIL.
       01 BITS   BINARY-DOUBLE UNSIGNED VALUE 9223372036854775808.
       01 RESULT COMP-2.
       01 SHOWN  PIC 9.999999.
       01 ST     BINARY-LONG.
       PROCEDURE DIVISION.
           CALL "rm_sampling_uniform_open" USING BY VALUE BITS
              BY REFERENCE RESULT RM-SAMPLING-ERROR-DETAIL RETURNING ST
           MOVE RESULT TO SHOWN
           DISPLAY "status " ST " value " SHOWN
           STOP RUN.
```

Build and run it:

```text
cobc -x -free -I cobol/copy -o demo demo.cob -L target/release -lricemath_sampling_capi -lm
LD_LIBRARY_PATH=target/release ./demo
```

```text
status +0000000000 value 0.500000
```

## How to call a function

- The C name is `rm_sampling_` and the name of the function. For single precision add `_f32`. Use a literal name or a data item with the name in the `CALL`.
- Types: `double` is `COMP-2`, `float` is `COMP-1`, `uint64_t` is `BINARY-DOUBLE UNSIGNED`, `int32_t` is `BINARY-LONG`, `uint32_t` is `BINARY-LONG UNSIGNED`. A pointer or an output is `BY REFERENCE`.
- A scalar that the C function takes by value is `BY VALUE`.
- Each call has a last argument, the error detail record `RM-SAMPLING-ERROR-DETAIL` of `RMDETAIL.cpy`. It is 208 bytes. Use `RETURNING` to get the status.
- A random source is a pointer to a C function (`next_u64`) and a context pointer (`ctx`). Pass the pointer `BY VALUE` and the context `BY REFERENCE`.
- The C names of the functions are in the header `capi/include/ricemath_sampling.h`.

### The random source

A COBOL program that you start with `SET ... TO ENTRY` gives a `PROCEDURE-POINTER`. A COBOL program returns a 32-bit number, and the library needs 64 random bits from the callback. For this reason a COBOL program cannot be the random source. Every function below that takes a random source cannot be called with a callback in COBOL. This is the same for all of them: `uniform_fine`, `uniform_below`, `shuffle`, `exponential`, `weibull`, `gumbel`, `logistic`, `cauchy`, `pareto`, `von_mises`, `standard_normal`, `normal`, `normal_tail`, `gamma`, `beta`, `chi_squared`, `student_t`, `bernoulli`, `bernoulli_ratio`, `geometric`, `choose_sorted`, `reservoir_offer`, `weighted_reservoir_offer`, `stratified`, `latin_hypercube` and `alias_sample`.

You have two ways. Call `uniform_open` and `alias_build` and the other functions that take bits directly. Or write the callback in C, and pass its address from a C function `BY VALUE`. The file `cobol/shim/rm_cobol_shim.c` shows a callback that reads 64-bit words from a table that your COBOL program fills. `uniform_open` takes the bits as a plain argument and needs no callback.

## Functions

Each section shows the C function and the plain words of the function. The input names are those of the library; the C function takes them in the order of the header.

### `alias_build`

**C function:** `rm_sampling_alias_build` (single precision: `rm_sampling_alias_build_f32` where the header has it).

**In plain words:** Prepares a table so that you can pick items with unequal chances very fast. Use it once, then pick many times.

**Inputs:**

- `weights` (whole numbers, no unit): the weight of each item. Allowed: not empty, fewer than 2^32 items, sum from 1 to below 2^64.
- `threshold`, `alias`, `work` (lists that you own): space for the table. Each must have one place for each weight.

**Result:** The sum of the weights. The table is in `threshold` and `alias`.

**It fails when:** The weights are empty, too many, or have a sum of 0 or too large. Or a list has the wrong length.

**Method:** Walker and Vose alias method with whole numbers, so there is no rounding.

### `alias_sample`

**C function:** `rm_sampling_alias_sample` (single precision: `rm_sampling_alias_sample_f32` where the header has it).

**In plain words:** Picks one item from a prepared table. An item with a higher weight comes more often. Use it for a loaded die or a lottery.

**Inputs:**

- `threshold` and `alias` (the table from `alias_build`): not empty, same length.
- `total` (whole number): the sum from `alias_build`. Allowed: 1 or more.
- `rng` (random source): gives 64 random bits each time you ask. You choose it. The library does not check its quality.

**Result:** The number of the chosen item, from 0.

**It fails when:** The table is empty, the lists differ in length, `total` is 0, or the table has a bad index. Or the random source is bad.

**Method:** Picks a random table place, then keeps it or takes its alias, with exact whole-number tests.

### `bernoulli`

**C function:** `rm_sampling_bernoulli` (single precision: `rm_sampling_bernoulli_f32` where the header has it).

**In plain words:** Gives you true or false, where true has the chance that you set. Use it for a coin flip or for a yes or no event.

**Inputs:**

- `p` (chance, no unit): the chance of true. Allowed: finite, from 0 to 1.
- `rng` (random source): gives 64 random bits each time you ask. You choose it. The library does not check its quality.

**Result:** true or false.

**It fails when:** `p` is not finite or is outside 0 to 1.

**Method:** Compares random bits with the exact binary value of `p`.

### `bernoulli_ratio`

**C function:** `rm_sampling_bernoulli_ratio` (single precision: `rm_sampling_bernoulli_ratio_f32` where the header has it).

**In plain words:** Gives you true or false, where the chance is a fraction of two whole numbers. Use it when the chance is exact, such as 3 in 7.

**Inputs:**

- `numerator` (whole number): the top of the fraction. Allowed: 0 up to the denominator.
- `denominator` (whole number): the bottom. Allowed: 1 or more.
- `rng` (random source): gives 64 random bits each time you ask. You choose it. The library does not check its quality.

**Result:** true or false. The chance of true is exactly numerator divided by denominator.

**It fails when:** The denominator is 0, or the numerator is above the denominator.

**Method:** Picks a whole number below the denominator and tests if it is below the numerator.

### `geometric`

**C function:** `rm_sampling_geometric` (single precision: `rm_sampling_geometric_f32` where the header has it).

**In plain words:** Gives you the number of failures before the first success. Use it to count how many tries you need.

**Inputs:**

- `p` (chance, no unit): the chance of success in one try. Allowed: finite, above 0, up to 1.
- `rng` (random source): gives 64 random bits each time you ask. You choose it. The library does not check its quality.

**Result:** A whole number, 0 or more.

**It fails when:** `p` is not finite, is 0 or is above 1. Or the random source is bad.

**Method:** Turns a uniform number into a count with the inverse of the cumulative chance.

## Weighted choice, subsets and streams

### `beta`

**C function:** `rm_sampling_beta` (single precision: `rm_sampling_beta_f32` where the header has it).

**In plain words:** Gives you a random fraction between 0 and 1. Use it to model a unknown rate, such as a click rate, with a prior belief.

**Inputs:**

- `a` (no unit): the first shape. Allowed: finite and above 0.
- `b` (no unit): the second shape. Allowed: finite and above 0.
- `rng` (random source): gives 64 random bits each time you ask. You choose it. The library does not check its quality.

**Result:** A number from 0 to 1.

**It fails when:** An input is outside its range, the result is too large for the number type, or the random source is bad.

**Method:** Draws two gamma numbers and divides the first by their sum.

### `chi_squared`

**C function:** `rm_sampling_chi_squared` (single precision: `rm_sampling_chi_squared_f32` where the header has it).

**In plain words:** Gives you a random number that behaves like a sum of squared bell-curve numbers. Use it to test how large a spread is.

**Inputs:**

- `degrees_of_freedom` (a count, may be a fraction): how many squares. Allowed: finite and above 0.
- `rng` (random source): gives 64 random bits each time you ask. You choose it. The library does not check its quality.

**Result:** A number above 0.

**It fails when:** An input is outside its range, the result is too large for the number type, or the random source is bad.

**Method:** Draws a gamma number and doubles it.

### `gamma`

**C function:** `rm_sampling_gamma` (single precision: `rm_sampling_gamma_f32` where the header has it).

**In plain words:** Gives you a random waiting time until several events have happened. Use it for the total time of a few steps.

**Inputs:**

- `shape` (no unit): how many events, can be a fraction. Allowed: finite and above 0.
- `scale` (unit of the result): the time for one event. Allowed: finite and above 0.
- `rng` (random source): gives 64 random bits each time you ask. You choose it. The library does not check its quality.

**Result:** A number above 0.

**It fails when:** An input is outside its range, the result is too large for the number type, or the random source is bad.

**Method:** Marsaglia and Tsang style rejection from a normal number and a uniform number.

### `student_t`

**C function:** `rm_sampling_student_t` (single precision: `rm_sampling_student_t_f32` where the header has it).

**In plain words:** Gives you a random number from the t shape, a bell curve with heavy tails. Use it for small samples or for noise with outliers.

**Inputs:**

- `degrees_of_freedom` (a count, may be a fraction): a low value gives heavier tails. Allowed: finite and above 0.
- `rng` (random source): gives 64 random bits each time you ask. You choose it. The library does not check its quality.

**Result:** A finite number.

**It fails when:** An input is outside its range, the result is too large for the number type, or the random source is bad.

**Method:** Divides a normal number by the square root of a scaled chi-squared number.

## Yes or no trials and counts

### `von_mises`

**C function:** `rm_sampling_von_mises` (single precision: `rm_sampling_von_mises_f32`).

**In plain words:** Gives you a random direction on a circle, as an angle in radians. Most angles fall near `location`. A larger `concentration` keeps them closer.

**Inputs:**

- `location` (radians): the most likely angle. Allowed: any finite number.
- `concentration` (no unit): how tight the angles are. Allowed: from 0 to 1e15. 0 gives an angle with no preferred side.
- `rng` (random source): gives 64 random bits each time you ask. You choose it. The library does not check its quality. In COBOL use the source of the C shim `cobol/shim/rm_cobol_shim.c`, because a COBOL program cannot be the source.

**Result:** An angle in radians, above -pi and at most pi.

**It fails when:** `location` is not finite, or `concentration` is below 0, not finite or above 1e15. The call returns a status with the kind `InvalidInput`, and the output keeps its value.

**Example:**

```cobol
CALL "rm_sampling_von_mises" USING BY VALUE LOC KK NEXT-PTR
   BY REFERENCE SEED OUTX RM-SAMPLING-ERROR-DETAIL RETURNING ST
```

Here `LOC` and `KK` are `COMP-2` numbers, `ST` is 0 and `OUTX` is an angle in radians.

### `cauchy`

**C function:** `rm_sampling_cauchy` (single precision: `rm_sampling_cauchy_f32` where the header has it).

**In plain words:** Gives you random values that are often near the centre but sometimes very far from it. Use it to test code against wild outliers.

**Inputs:**

- `location` (any unit): the centre. Allowed: any finite number.
- `scale` (same unit): the spread. Allowed: finite and above 0.
- `rng` (random source): gives 64 random bits each time you ask. You choose it. The library does not check its quality.

**Result:** Any finite number. The average of many results does not settle.

**It fails when:** An input is outside its range, or the result is too large for the number type, or the random source is bad.

**Method:** Turns a uniform number into a value with the inverse of the cumulative chance.

### `exponential`

**C function:** `rm_sampling_exponential` (single precision: `rm_sampling_exponential_f32` where the header has it).

**In plain words:** Gives you a random waiting time between events that arrive at a steady average rate. Use it for the time until the next phone call or the next failure.

**Inputs:**

- `rate` (events per unit of time): how often events come. Allowed: finite and above 0.
- `rng` (random source): gives 64 random bits each time you ask. You choose it. The library does not check its quality.

**Result:** A time above 0. Its average is 1 divided by the rate.

**It fails when:** An input is outside its range, or the result is too large for the number type, or the random source is bad.

**Method:** Turns a uniform number into a time with the inverse of the cumulative chance.

### `gumbel`

**C function:** `rm_sampling_gumbel` (single precision: `rm_sampling_gumbel_f32` where the header has it).

**In plain words:** Gives you a random value for the largest of many things, such as the highest flood in a year. Use it to model extremes.

**Inputs:**

- `location` (any unit): the most likely value. Allowed: any finite number.
- `scale` (same unit): the spread. Allowed: finite and above 0.
- `rng` (random source): gives 64 random bits each time you ask. You choose it. The library does not check its quality.

**Result:** Any finite number.

**It fails when:** An input is outside its range, or the result is too large for the number type, or the random source is bad.

**Method:** Turns a uniform number into a value with the inverse of the cumulative chance.

### `logistic`

**C function:** `rm_sampling_logistic` (single precision: `rm_sampling_logistic_f32` where the header has it).

**In plain words:** Gives you a random value with a bell shape that has longer tails than the normal bell. Use it for noise with some far values.

**Inputs:**

- `location` (any unit): the centre. Allowed: any finite number.
- `scale` (same unit): the spread. Allowed: finite and above 0.
- `rng` (random source): gives 64 random bits each time you ask. You choose it. The library does not check its quality.

**Result:** Any finite number.

**It fails when:** An input is outside its range, or the result is too large for the number type, or the random source is bad.

**Method:** Turns a uniform number into a value with the inverse of the cumulative chance.

### `pareto`

**C function:** `rm_sampling_pareto` (single precision: `rm_sampling_pareto_f32` where the header has it).

**In plain words:** Gives you a random size where small sizes are common and huge sizes are rare. Use it for income, city size or file size.

**Inputs:**

- `shape` (no unit): a higher value makes huge sizes rarer. Allowed: finite and above 0.
- `scale` (same unit as the result): the smallest possible size. Allowed: finite and above 0.
- `rng` (random source): gives 64 random bits each time you ask. You choose it. The library does not check its quality.

**Result:** A number at or above the scale.

**It fails when:** An input is outside its range, or the result is too large for the number type, or the random source is bad.

**Method:** Turns a uniform number into a size with the inverse of the cumulative chance.

## Normal (bell curve) numbers

### `weibull`

**C function:** `rm_sampling_weibull` (single precision: `rm_sampling_weibull_f32` where the header has it).

**In plain words:** Gives you a random lifetime of a part that wears out or fails early. Use it to model how long a machine part lasts.

**Inputs:**

- `shape` (no unit): below 1 means early failures, above 1 means wear out. Allowed: finite and above 0.
- `scale` (same unit as the result): a typical lifetime. Allowed: finite and above 0.
- `rng` (random source): gives 64 random bits each time you ask. You choose it. The library does not check its quality.

**Result:** A lifetime above 0.

**It fails when:** An input is outside its range, or the result is too large for the number type, or the random source is bad.

**Method:** Turns a uniform number into a lifetime with the inverse of the cumulative chance.

### `normal`

**C function:** `rm_sampling_normal` (single precision: `rm_sampling_normal_f32` where the header has it).

**In plain words:** Gives you a random number from a bell curve with the centre and spread that you choose. Use it for heights, measurement errors or noise.

**Inputs:**

- `mean` (any unit): the centre. Allowed: any finite number.
- `standard_deviation` (same unit): the spread. Allowed: finite and 0 or more.
- `rng` (random source): gives 64 random bits each time you ask. You choose it. The library does not check its quality.

**Result:** A finite number.

**It fails when:** An input is outside its range, the result is too large, or the random source is bad.

**Method:** Draws a standard normal number, then multiplies by the spread and adds the centre.

### `normal_tail`

**C function:** `rm_sampling_normal_tail` (single precision: `rm_sampling_normal_tail_f32` where the header has it).

**In plain words:** Gives you a random number from the bell curve that is known to be above a limit. Use it to study rare, large values.

**Inputs:**

- `a` (same unit as the result, in standard deviations): the limit. Allowed: finite, from 0 to 2^32.

**Result:** A number at or above `a`.

**It fails when:** `a` is not finite, is below 0 or is above 2^32. Or the random source is bad.

**Method:** Rejection method: draw candidates from a simple shape and keep one with the right chance.

## Gamma family

### `standard_normal`

**C function:** `rm_sampling_standard_normal` (single precision: `rm_sampling_standard_normal_f32` where the header has it).

**In plain words:** Gives you a random number from the bell curve with centre 0 and spread 1. Use it as noise or as a building block.

**Inputs:**

- `rng` (random source): gives 64 random bits each time you ask. You choose it. The library does not check its quality.

**Result:** A finite number. Most results are between -3 and 3.

**It fails when:** The random source is bad.

**Method:** Ziggurat method: cut the bell into 256 layers and pick a layer. A short exact step handles the far tail.

### `latin_hypercube`

**C function:** `rm_sampling_latin_hypercube` (single precision: `rm_sampling_latin_hypercube_f32` where the header has it).

**In plain words:** Makes random points in several dimensions so that each dimension is covered evenly. Use it to plan computer experiments.

**Inputs:**

- `n` (a count): the number of points. Allowed: from 1 to below 2^32.
- `out` (a list that you own): the points. Its length is a multiple of `n`, at least `n`.
- `perm` (a list that you own): work space with `n` places.
- `rng` (random source): gives 64 random bits each time you ask. You choose it. The library does not check its quality.

**Result:** The list `out` holds the points. Each dimension has one point in each of `n` equal parts.

**It fails when:** `n` is outside its range, `out` has the wrong length, or `perm` is not of length `n`.

**Method:** Mixes the order of the parts in each dimension and draws a random point inside each part.

## Batch functions (Rust library only)

These functions work on whole lists. Each result has the same bits as the single function. They are in the Rust library only.

### `stratified`

**C function:** `rm_sampling_stratified` (single precision: `rm_sampling_stratified_f32` where the header has it).

**In plain words:** Splits the range 0 to 1 into equal parts and puts one random point in each part. Use it to cover a range evenly.

**Inputs:**

- `out` (a list that you own): its length is the number of parts. Allowed: from 1 to below 2^32.
- `rng` (random source): gives 64 random bits each time you ask. You choose it. The library does not check its quality.

**Result:** The list `out` holds one point in each part, in order: part 0 first.

**It fails when:** The length of `out` is 0 or 2^32 or more.

**Method:** Draws one random point in each part: point i is (i + U) / n for a random fraction U.

### `choose_sorted`

**C function:** `rm_sampling_choose_sorted` (single precision: `rm_sampling_choose_sorted_f32` where the header has it).

**In plain words:** Picks k different numbers from 0 up to n minus 1, in increasing order. Use it to choose a random sample without repeats.

**Inputs:**

- `n` (a count): the size of the population. Allowed: at least the length of `out`.
- `out` (a list that you own): its length is k, the count to pick.
- `rng` (random source): gives 64 random bits each time you ask. You choose it. The library does not check its quality.

**Result:** The list `out` holds k different numbers in increasing order.

**It fails when:** The length of `out` is above `n`, or the random source is bad.

**Method:** Floyd method: it gives each group of k the same chance.

### `reservoir_offer`

**C function:** `rm_sampling_reservoir_offer` (single precision: `rm_sampling_reservoir_offer_f32` where the header has it).

**In plain words:** Keeps a fair random sample of a stream when you do not know how long the stream is. Call it once for each item.

**Inputs:**

- `items` (a list that you own): the sample. Allowed: not empty.
- `seen` (a count): how many items you offered before. Start at 0. Allowed: below the largest 64-bit number.
- `item` (a whole number): the new item.
- `rng` (random source): gives 64 random bits each time you ask. You choose it. The library does not check its quality.

**Result:** Nothing. `items` and `seen` change in place.

**It fails when:** `items` is empty, or `seen` is at the largest 64-bit number. Or the random source is bad.

**Method:** Algorithm R: fill the places first, then replace a random place with a falling chance.

### `shuffle`

**C function:** `rm_sampling_shuffle_u64` (single precision: `rm_sampling_shuffle_u64_f32` where the header has it).

**In plain words:** Puts the items of a list in a random order. Use it to deal cards or to mix test data.

**Inputs:**

- `items` (a list that you own): the list to mix. Any length that fits in a 64-bit count.
- `rng` (random source): gives 64 random bits each time you ask. You choose it. The library does not check its quality.

**Result:** Nothing. The list is changed in place. Each order has the same chance.

**It fails when:** The list length does not fit in a 64-bit count, or the random source is bad.

**Method:** Fisher and Yates method: go through the list and swap each item with a random earlier place.

## Waiting times, lifetimes and heavy tails

### `uniform_below`

**C function:** `rm_sampling_uniform_below` (single precision: `rm_sampling_uniform_below_f32` where the header has it).

**In plain words:** Gives you a random whole number from 0 up to, but not including, n. Use it to roll a die or to pick a random position in a list.

**Inputs:**

- `n` (a count, whole number): how many values to pick from. Allowed: 1 or more.
- `rng` (random source): gives 64 random bits each time you ask. You choose it. The library does not check its quality.

**Result:** A whole number from 0 to n minus 1. Each value has the same chance.

**It fails when:** `n` is 0. It also fails if the random source keeps giving bad bits (a source that repeats one value).

**Method:** Throws away bits that would favour some values, so the result has no bias.

### `uniform_fine`

**C function:** `rm_sampling_uniform_fine` (single precision: `rm_sampling_uniform_fine_f32` where the header has it).

**In plain words:** Gives you one random number between 0 and 1, with fine detail near 0. Use it when very small values must also occur.

**Inputs:**

- `rng` (random source): gives 64 random bits each time you ask. You choose it. The library does not check its quality.

**Result:** A number above 0 and below 1. Very small values occur with the right chance.

**It fails when:** It never fails.

**Method:** Draws bits again to add detail, so tiny values keep their true chance.

### `uniform_open`

**C function:** `rm_sampling_uniform_open` (single precision: `rm_sampling_uniform_open_f32` where the header has it).

**In plain words:** Gives you one random number between 0 and 1, never 0 and never 1. Use it when you need a plain random fraction.

**Inputs:**

- `bits` (64 random bits, any value): the random bits to turn into a number.

**Result:** A number strictly between 0 and 1.

**It fails when:** It never fails.

**Method:** Turns the bits into a fraction with exact spacing.

### `weighted_reservoir_offer`

**C function:** `rm_sampling_weighted_reservoir_offer` (single precision: `rm_sampling_weighted_reservoir_offer_f32` where the header has it).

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

## Functions with lists (added)

These functions take lists. A list is `BY REFERENCE`, and its length is a `BINARY-DOUBLE UNSIGNED` `BY VALUE` that follows it. The tests in `cobol/tests/arrays.cob` call them for the reference rows and for the rows with a bad input.

### `cholesky_lower`

**C function:** `rm_sampling_cholesky_lower`.

**Inputs:** `covariance` (list of `COMP-2`, `n * n` values, row by row; a symmetric positive definite matrix), its length, `n` (whole number), `lower` (list of `n * n` places that you own) and its length.

**Result:** The lower triangle matrix `L` with `L * transpose(L) = covariance`, in `lower`.

**It fails when:** The matrix is not symmetric, not positive definite or not finite, or `lower` has the wrong length. The status has the kind 1.

### `alias_weights_from_float`

**C function:** `rm_sampling_alias_weights_from_float`. The name has more than 31 characters, so COBOL calls it through the short name `rm_cobol_alias_weights_ff` of `cobol/shim/rm_cobol_shim.c`.

**Inputs:** `weights` (list of `COMP-2`, no unit; finite, 0 or more, not all 0) and its length, `scaled` (list of `BINARY-DOUBLE UNSIGNED`, one place for each weight) and its length, `out` (`BINARY-LONG UNSIGNED`).

**Result:** The weights as whole numbers in `scaled`, and the shift that was used in `out`. Example: the weights 0.5, 0.25, 0.25 give the shift 0 and the numbers 4611686018427387904, 2305843009213693952, 2305843009213693952.

**It fails when:** A weight is negative or not finite, the list is empty or all 0. The status has the kind 1.

### `alias_build_float`

**C function:** `rm_sampling_alias_build_float`.

**Inputs:** `weights` as above and its length; then `scaled`, `threshold` (`BINARY-DOUBLE UNSIGNED`), `alias` and `work` (`BINARY-LONG UNSIGNED`), each with one place for each weight and each followed by its length; and `out` (`BINARY-DOUBLE UNSIGNED`).

**Result:** The table for `alias_sample` in `threshold` and `alias`. `out` holds the total of the whole-number weights.

**It fails when:** The weights are not allowed, as above. The status has the kind 1.

## Functions with a random source (added)

`unit_sphere`, `unit_ball`, `dirichlet` and `multinomial` take a random source: the address of a `next_u64` function (`PROGRAM-POINTER`) and a context (`BY REFERENCE`). `cobol/shim/rm_cobol_shim.c` has the source `rm_cobol_splitmix_address` that the tests use. The tests in `cobol/tests/sources.cob` call them for the reference rows and for the rows with a bad input.

- `unit_sphere`, `unit_ball` (`rm_sampling_unit_sphere`, `rm_sampling_unit_ball`): inputs are `out` (list of `COMP-2`, one place for each dimension) and its length. Result: a point on the sphere or in the ball of radius 1. Fails with kind 1 when the length is 0.
- `dirichlet` (`rm_sampling_dirichlet`): inputs are `alpha` (list of `COMP-2`, each above 0) and its length, `out` (list of the same length). Result: positive numbers that add up to 1. Fails with kind 1 when `alpha` is empty or has a value that is not allowed.
- `multinomial` (`rm_sampling_multinomial`): inputs are `n` (`BINARY-DOUBLE UNSIGNED`), `weights` (list of `COMP-2`) and its length, `out` (list of `BINARY-DOUBLE UNSIGNED`) and its length. Result: the counts per item, which add up to `n`. Fails with kind 1 when `n` is too large or the weights are not allowed.

Open in COBOL: `jittered_grid`, `latin_hypercube_centered`, `latin_hypercube_centred`, `multivariate_normal` and `reservoir_skip_next`. Their reference rows need a table of the stream position or a state value that the COBOL tests do not drive yet. The tests of this section were written but not run in the session that wrote them (the session could not start programs).

## Space-filling sample points

## Errors

Each function returns a status. 0 means success. Any other value is an error, and the program goes on: the library does not stop it. A status is a kind (1 to 6), plus 256 times the position of the bad argument plus 1.

| Kind | Name in `RMSTATUS.cpy` | Meaning |
|---|---|---|
| 1 | `RM-SAMPLING-INVALID-INPUT` | An argument is not allowed. Correct it. |
| 2 | `RM-SAMPLING-NO-VALUE` | The result has no finite value that the number type can hold. Use smaller inputs. |
| 3 | `RM-SAMPLING-NO-CONVERGENCE` | A loop reached its round limit. A random source that repeats one value causes this. |
| 4 | `RM-SAMPLING-NULL-POINTER` | A pointer argument was null. |
| 5 | `RM-SAMPLING-PANIC` | The library met an internal fault. |
| 6 | `RM-SAMPLING-UNKNOWN-ERROR` | Any other fault. |

Call `rm_sampling_error_kind` with the status `BY VALUE` to get the kind. The record `RM-SAMPLING-ERROR-DETAIL` names the argument in `RM-DETAIL-FIELD` and the reason in `RM-DETAIL-REASON`.

## Number types

- `COMP-2` is a 64-bit float (`double`). `COMP-1` is a 32-bit float (`float`). The `_f32` functions use `COMP-1`.
- Counts and indices are 64-bit whole numbers (`BINARY-DOUBLE UNSIGNED`) unless the header says `uint32_t`. They have no unit.
- The quality of your random source sets the quality of the samples.

## Accuracy

The tests of this folder call the C functions from COBOL and compare each status and each result, bit for bit, with the results of the library for the same random words.

## Release notes

Newest first. The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-sampling/blob/main/CHANGELOG.md).

### Unreleased

- First COBOL binding, for GnuCOBOL 3 or later. Build it from a checkout, as the Install section shows.

## Source

The source folder is [cobol](https://github.com/ricemath/ricemath-sampling/tree/main/cobol).

## Help

Write to the issue tracker of [the repository](https://github.com/ricemath/ricemath-sampling/issues).


---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-sampling/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-sampling/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

## Functions that the replay test calls

`cobol/tests/replay.cob` calls these functions of the C library for their reference rows: `binomial`, `fisher_f`, `hypergeometric`, `normal_between`, `normal_truncated`, `poisson` and `reservoir_skip_start`. The call is `CALL "rm_sampling_<name>"` with the same arguments as in the C header.
