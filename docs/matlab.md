# ricemath-sampling, for MATLAB and Octave

**Languages:** [Rust](https://github.com/ricemath/ricemath-sampling/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-sampling/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-sampling/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-sampling/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-sampling/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-sampling/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-sampling/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-sampling/blob/main/java/README.md) | [Ada (under construction)](https://github.com/ricemath/ricemath-sampling/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-sampling/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-sampling/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-sampling/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-sampling/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-sampling/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-sampling/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-sampling/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-sampling/blob/main/docs/pages/under-construction.md#vb) | [COBOL](https://github.com/ricemath/ricemath-sampling/blob/main/cobol/README.md)

This library makes random numbers for you. A computer cannot roll a die, so it needs a method to make numbers that look random. Many jobs need random numbers in a special pattern, for example the waiting time for a bus or the height of a random person. This library gives you each of those patterns. People use it for games, simulations, tests and experiments. For example, you can make 1,000 random heights of adults to test a program. The numbers are exact, and the library never fails without telling you.

## Install

The package `ricemath.sampling` is not in a package registry. Build it from a checkout of the repository. It calls the C library through one MEX gateway (a compiled file that MATLAB and Octave can call). The MEX is for one host: build it again for another platform, processor type or Octave version.

Supported: Octave 8 or newer (the gate tests it on Linux), and MATLAB with a C compiler set up for `mex` (the build uses `-R2018a`). The MATLAB build is an owner step: the gate has no MATLAB licence.

Run from the repository root with Rust, Python 3, Octave 8 or newer and its `mkoctfile` development tools installed. These are the gate's host build commands:

```sh
nice -n 10 cargo build --offline --locked -j 2 --release -p ricemath-sampling-capi
mkdir -p target/matlab
CFLAGS="-std=c99 -Wall -Wextra -Werror" mkoctfile --mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c target/release/libricemath_sampling_capi.a -ldl -lpthread -lm -o target/matlab/ricemath_sampling_mex.mex
```

In Octave, still from the repository root:

```octave
addpath(fullfile(pwd, 'matlab/src'), fullfile(pwd, 'matlab/generated'), ...
        fullfile(pwd, 'target/matlab'));
run('matlab/examples/example.m');
addpath('matlab/pkg');
archive = build_pkg(tempname(), which('ricemath_sampling_mex'));
pkg('install', '-local', archive);
pkg('load', 'ricemath-sampling');
```

`build_pkg(out_dir, mex_file)` returns `ricemath-sampling-0.1.2.tar.gz` as an absolute path outside the checkout. It checks the Cargo version and stages the
helper, namespace, MEX, DESCRIPTION, INDEX from `--list`, and both licences. Staging is cleaned on return or failure; the archive remains in `out_dir`. Building
requires Python 3; use does not. In later sessions, run `pkg load ricemath-sampling`; remove with `pkg uninstall ricemath-sampling`.

### Build with MATLAB

Build the same Rust static library first. On a Linux host with a configured MATLAB C compiler, run this at the MATLAB prompt from the repository root:

```matlab
mex('-R2018a', '-Icapi/include', '-Imatlab/src', '-Imatlab/generated', ...
    'matlab/src/mex_core.c', 'target/release/libricemath_sampling_capi.a', ...
    '-ldl', '-lpthread', '-lm', '-outdir', 'target/matlab', ...
    '-output', 'ricemath_sampling_mex');
addpath(fullfile(pwd, 'matlab/src'), fullfile(pwd, 'matlab/generated'), ...
        fullfile(pwd, 'target/matlab'));
```

Adjust library names and linker options for other platforms. The gate runs Octave; no MATLAB licence is available. MATLAB compilation and `checkcode` are owner
steps (D54). MATLAB users add the directories directly; the package builder and `%!test` runner require Octave.

The import line is the path setup: `addpath(fullfile(pwd, 'matlab/src'), fullfile(pwd, 'matlab/generated'), fullfile(pwd, 'target/matlab'));`. After that, call functions with the prefix `ricemath.sampling.`.

## Quick start

This program gets results and then shows an error. Each call starts at the beginning of the demonstration word vector.

```matlab
% Typical calls with caller-supplied words; these fixed words are for demonstration only.
% Copyright (c) 2026 Kevin J. Rice
word = bitor(bitshift(uint64(hex2dec('81234567')), 32), uint64(hex2dec('89abcdef')));
words = repmat(word, 128, 1);
fprintf('uniform: %.12g\n', ricemath.sampling.uniform_open(words(1)));
fprintf('exponential: %.12g\n', ricemath.sampling.exponential(2, words));
fprintf('normal: %.12g\n', ricemath.sampling.normal(1, 2, words));
fprintf('beta single: %.12g\n', ricemath.sampling.beta(single(2), single(3), words));
fprintf('subset: %.12g %.12g\n', ricemath.sampling.choose_sorted(10, 2, words));
[value, err] = ricemath.sampling.exponential(-1, uint64([]));
fprintf('error: %s (%s), empty=%d\n', err.kind_name, err.field, isempty(value));
```

<!-- expected output of matlab/examples/example.m -->
```text
uniform: 0.504444444444
exponential: 0.488935335486
normal: 0.34755587875
beta single: 0.371160179377
subset: 4 5
error: invalid_input (rate), empty=1
```

The last line shows the error: the call with `rate = -1` returns an empty value and an error struct, and the program prints its kind and field.

## Functions

Calls use the prefix `ricemath.sampling.`. Supply a `uint64` vector of random `words` in draw order. Each call starts at the vector's beginning; no generator or
persistent state is supplied. Repeated fixed words are for demonstrations only. Exhaustion throws `ricemath:sampling:words` in either output form.

Real arguments default to `double`; any `single` argument selects `_f32` where available. Real outputs follow precision; integer outputs retain their types.
`uniform_open`, `uniform_fine`, `standard_normal` and `reservoir_skip_start` accept optional `precision`: `'double'` (default) or `'single'`. Integer-only
functions share exports. Use `uint64` for exact 64-bit inputs. Scalars broadcast to a common array shape; non-scalar shapes must agree. Arrays consume words in
column order. Slice operations take full real vectors and return columns. Indices, aliases and slots remain zero-based.

C names omit `rm_sampling_`; `/ _f32` denotes both precisions. MATLAB arguments and results are listed in order; brackets mark optional arguments. Optional
`err` follows all normal results.

| Function | C export suffix | MATLAB arguments | Results |
|---|---|---|---|
| [`alias_build`](#alias_build) | `alias_build` | `weights` | threshold (uint64), alias (uint32), out (uint64 total) |
| [`alias_sample`](#alias_sample) | `alias_sample` | `threshold, alias, total, words` | out (uint64) |
| [`bernoulli`](#bernoulli) | `bernoulli / _f32` | `p, words` | out (int32, 0 or 1) |
| [`bernoulli_ratio`](#bernoulli_ratio) | `bernoulli_ratio` | `numerator, denominator, words` | out (int32, 0 or 1) |
| [`beta`](#beta) | `beta / _f32` | `a, b, words` | out (real) |
| [`cauchy`](#cauchy) | `cauchy / _f32` | `location, scale, words` | out (real) |
| [`chi_squared`](#chi_squared) | `chi_squared / _f32` | `degrees_of_freedom, words` | out (real) |
| [`choose_sorted`](#choose_sorted) | `choose_sorted` | `n, count, words` | out (uint64) |
| [`exponential`](#exponential) | `exponential / _f32` | `rate, words` | out (real) |
| [`gamma`](#gamma) | `gamma / _f32` | `shape, scale, words` | out (real) |
| [`geometric`](#geometric) | `geometric / _f32` | `p, words` | out (uint64) |
| [`gumbel`](#gumbel) | `gumbel / _f32` | `location, scale, words` | out (real) |
| [`latin_hypercube`](#latin_hypercube) | `latin_hypercube / _f32` | `n, d, words` | out (real) |
| [`logistic`](#logistic) | `logistic / _f32` | `location, scale, words` | out (real) |
| [`normal`](#normal) | `normal / _f32` | `mean, standard_deviation, words` | out (real) |
| [`normal_tail`](#normal_tail) | `normal_tail / _f32` | `a, words` | out (real) |
| [`pareto`](#pareto) | `pareto / _f32` | `shape, scale, words` | out (real) |
| [`reservoir_offer`](#reservoir_offer) | `reservoir_offer` | `items, seen, item, words` | items (uint64), seen (uint64) |
| [`shuffle`](#shuffle) | `shuffle_u64` | `items, words` | items (uint64) |
| [`standard_normal`](#standard_normal) | `standard_normal / _f32` | `words, [precision]` | out (real) |
| [`stratified`](#stratified) | `stratified / _f32` | `count, words` | out (real) |
| [`student_t`](#student_t) | `student_t / _f32` | `degrees_of_freedom, words` | out (real) |
| [`uniform_below`](#uniform_below) | `uniform_below` | `n, words` | out (uint64) |
| [`uniform_fine`](#uniform_fine) | `uniform_fine / _f32` | `words, [precision]` | out (real) |
| [`uniform_open`](#uniform_open) | `uniform_open / _f32` | `bits, [precision]` | out (real) |
| [`von_mises`](#von_mises) | `von_mises / _f32` | `location, concentration, words` | out (real) |
| [`weibull`](#weibull) | `weibull / _f32` | `shape, scale, words` | out (real) |
| [`weighted_reservoir_offer`](#weighted_reservoir_offer) | `weighted_reservoir_offer / _f32` | `items, keys, len, item, weight, words` | items (uint64), keys (real), len (uint64) |
| `alias_build_float` | `alias_build_float / _f32` | `weights` | scaled (uint64), threshold (uint64), alias (uint64), out (uint64 total) |
| `alias_weights_from_float` | `alias_weights_from_float / _f32` | `weights` | scaled (uint64), out (uint32 lost flag) |
| `binomial` | `binomial / _f32` | `n, p, words` | out (uint64) |
| `cholesky_lower` | `cholesky_lower / _f32` | `covariance, n, [count]` | lower (real) |
| `dirichlet` | `dirichlet / _f32` | `alpha, words` | out (real) |
| `fisher_f` | `fisher_f / _f32` | `d1, d2, words` | out (real) |
| `hypergeometric` | `hypergeometric` | `population, successes, draws, words` | out (uint64) |
| `jittered_grid` | `jittered_grid / _f32` | `k, d, words` | out (real) |
| `latin_hypercube_centered` | `latin_hypercube_centered / _f32` | `n, d, words` | out (real) |
| `multinomial` | `multinomial / _f32` | `n, weights, words, [count]` | out (uint64) |
| `multivariate_normal` | `multivariate_normal / _f32` | `mean, lower, words, [count]` | out (real) |
| `normal_between` | `normal_between / _f32` | `mean, std_dev, lower, upper, words` | out (real) |
| `normal_truncated` | `normal_truncated / _f32` | `lower, upper, words` | out (real) |
| `poisson` | `poisson / _f32` | `mean, words` | out (uint64) |
| `reservoir_skip_next` | `reservoir_skip_next / _f32` | `k, w, words` | out (uint64 skip), slot (uint64), w (real) |
| `reservoir_skip_start` | `reservoir_skip_start / _f32` | `k, words, [precision]` | out (real) |
| `unit_ball` | `unit_ball / _f32` | `count, words` | out (real) |
| `unit_sphere` | `unit_sphere / _f32` | `count, words` | out (real) |
| `version` | `version` | `none` | text (char) |

Optional `count` defaults: `cholesky_lower` uses `n*n`, `multivariate_normal` uses `numel(mean)`, `multinomial` uses `numel(weights)`.
Matrices use flattened C row-major order. Latin hypercubes return `n*d` values; `jittered_grid` returns `k^d*d`.
`stratified`, `unit_sphere`, `unit_ball` and `choose_sorted` return `count` elements. Work buffers are allocated internally;
see [the C API](c-api.md) for parameter ranges and buffer preconditions.

`latin_hypercube_centred` is a deprecated forwarding alias of
`latin_hypercube_centered`. Both accept single and double inputs and return the
same values and errors.


### `alias_build`

**In plain words:** Prepares a table so that you can pick items with unequal chances very fast. Use it once, then pick many times.

- **Call:** `[threshold, alias, out] = ricemath.sampling.alias_build(weights)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `weights` | double vector | dimensionless | whole numbers, no unit | whole numbers in [0, 2^64), read row by row; sum below 2^64 |

- **Result:** threshold (uint64), alias (uint32), out (uint64 total). This function has no single-precision form.
- **Errors:**
- `ricemath:sampling:invalid_input`: an argument is outside its limits, or has a wrong shape. Cause: the weights are empty, too many, or have a sum of 0 or too large. Or a list has the wrong length. Correct the argument.
- Catch an error with `try ... catch err` and read `err.identifier`. Or ask for the output `err`: the call then returns an error struct instead of throwing (words and shape errors always throw).
- **Example:**

<!-- page-example -->
```matlab
[threshold, alias, out] = ricemath.sampling.alias_build(uint64([3 1 2]));
disp(['threshold: ', strtrim(sprintf('%.12g ', threshold(:)))]);
disp(['alias: ', strtrim(sprintf('%.12g ', alias(:)))]);
disp(['out: ', strtrim(sprintf('%.12g ', out(:)))]);
```

```text
threshold: 6 3 3
alias: 0 2 0
out: 6
```

- **Method:** Walker and Vose alias method with whole numbers, so there is no rounding.

### `alias_sample`

**In plain words:** Picks one item from a prepared table. An item with a higher weight comes more often. Use it for a loaded die or a lottery.

- **Call:** `out = ricemath.sampling.alias_sample(threshold, alias, total, words)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `threshold` | uint64 vector | dimensionless | threshold | whole numbers in [0, 2^64), one per weight, read row by row |
| `alias` | uint64 vector | dimensionless | alias | indices in [0, n), one per weight, read row by row |
| `total` | double scalar | dimensionless | whole number | whole number in [1, 2^64), the weight total |
| `words` | uint64 vector | dimensionless | random words, used from the start in draw order | at least as many as the method needs; else `ricemath:sampling:words` |

- **Result:** out (uint64). This function has no single-precision form.
- **Errors:**
- `ricemath:sampling:invalid_input`: an argument is outside its limits, or has a wrong shape. Cause: the table is empty, the lists differ in length, `total` is 0, or the table has a bad index. Or the random source is bad. Correct the argument.
- `ricemath:sampling:words`: the `words` vector is empty, invalid or too short. Give more `uint64` words.
- Catch an error with `try ... catch err` and read `err.identifier`. Or ask for the output `err`: the call then returns an error struct instead of throwing (words and shape errors always throw).
- **Example:**

<!-- page-example -->
```matlab
words = repmat(uint64([2^63; 2^62; 2^61; 2^60]), 16, 1);
out = ricemath.sampling.alias_sample(uint64([6 3 3]), uint64([0 2 0]), uint64(6), words);
disp(strtrim(sprintf('%.12g ', out(:))));
```

```text
1
```

- **Method:** Picks a random table place, then keeps it or takes its alias, with exact whole-number tests.

### `bernoulli`

**In plain words:** Gives you true or false, where true has the chance that you set. Use it for a coin flip or for a yes or no event.

- **Call:** `out = ricemath.sampling.bernoulli(p, words)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | double scalar | dimensionless | chance, no unit | finite probability in [0, 1] |
| `words` | uint64 vector | dimensionless | random words, used from the start in draw order | at least as many as the method needs; else `ricemath:sampling:words` |

- **Result:** out (int32, 0 or 1). Pass a `single` argument to select single precision. The real results are then `single`.
- **Errors:**
- `ricemath:sampling:invalid_input`: an argument is outside its limits, or has a wrong shape. Cause: `p` is not finite or is outside 0 to 1. Correct the argument.
- `ricemath:sampling:words`: the `words` vector is empty, invalid or too short. Give more `uint64` words.
- Catch an error with `try ... catch err` and read `err.identifier`. Or ask for the output `err`: the call then returns an error struct instead of throwing (words and shape errors always throw).
- **Example:**

<!-- page-example -->
```matlab
words = repmat(uint64([2^63; 2^62; 2^61; 2^60]), 16, 1);
out = ricemath.sampling.bernoulli(0.75, words);
disp(strtrim(sprintf('%.12g ', out(:))));
```

```text
1
```

- **Method:** Compares random bits with the exact binary value of `p`.

### `bernoulli_ratio`

**In plain words:** Gives you true or false, where the chance is a fraction of two whole numbers. Use it when the chance is exact, such as 3 in 7.

- **Call:** `out = ricemath.sampling.bernoulli_ratio(numerator, denominator, words)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `numerator` | double scalar | dimensionless | whole number | whole number in [0, denominator] |
| `denominator` | double scalar | dimensionless | whole number | whole number in [1, 2^64) |
| `words` | uint64 vector | dimensionless | random words, used from the start in draw order | at least as many as the method needs; else `ricemath:sampling:words` |

- **Result:** out (int32, 0 or 1). This function has no single-precision form.
- **Errors:**
- `ricemath:sampling:invalid_input`: an argument is outside its limits, or has a wrong shape. Cause: the denominator is 0, or the numerator is above the denominator. Correct the argument.
- `ricemath:sampling:words`: the `words` vector is empty, invalid or too short. Give more `uint64` words.
- Catch an error with `try ... catch err` and read `err.identifier`. Or ask for the output `err`: the call then returns an error struct instead of throwing (words and shape errors always throw).
- **Example:**

<!-- page-example -->
```matlab
words = repmat(uint64([2^63; 2^62; 2^61; 2^60]), 16, 1);
out = ricemath.sampling.bernoulli_ratio(3, 4, words);
disp(strtrim(sprintf('%.12g ', out(:))));
```

```text
1
```

- **Method:** Picks a whole number below the denominator and tests if it is below the numerator.

### `beta`

**In plain words:** Gives you a random fraction between 0 and 1. Use it to model a unknown rate, such as a click rate, with a prior belief.

- **Call:** `out = ricemath.sampling.beta(a, b, words)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | double scalar | dimensionless | no unit | Finite, > 0 |
| `b` | double scalar | dimensionless | no unit | Finite, > 0 |
| `words` | uint64 vector | dimensionless | random words, used from the start in draw order | at least as many as the method needs; else `ricemath:sampling:words` |

- **Result:** out (real). Pass a `single` argument to select single precision. The real results are then `single`.
- **Errors:**
- `ricemath:sampling:invalid_input`: an argument is outside its limits, or has a wrong shape. Cause: an input is outside its range, the result is too large for the number type, or the random source is bad. Correct the argument.
- `ricemath:sampling:words`: the `words` vector is empty, invalid or too short. Give more `uint64` words.
- Catch an error with `try ... catch err` and read `err.identifier`. Or ask for the output `err`: the call then returns an error struct instead of throwing (words and shape errors always throw).
- **Example:**

<!-- page-example -->
```matlab
words = repmat(uint64([2^63; 2^62; 2^61; 2^60]), 16, 1);
out = ricemath.sampling.beta(2, 3, words);
disp(strtrim(sprintf('%.12g ', out(:))));
```

```text
0.6479558304
```

- **Method:** Draws two gamma numbers and divides the first by their sum.

### `cauchy`

**In plain words:** Gives you random values that are often near the centre but sometimes very far from it. Use it to test code against wild outliers.

- **Call:** `out = ricemath.sampling.cauchy(location, scale, words)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `location` | double scalar | Unit of the result | any unit | finite |
| `scale` | double scalar | Unit of the result | same unit | Finite, > 0 |
| `words` | uint64 vector | dimensionless | random words, used from the start in draw order | at least as many as the method needs; else `ricemath:sampling:words` |

- **Result:** out (real). Pass a `single` argument to select single precision. The real results are then `single`.
- **Errors:**
- `ricemath:sampling:invalid_input`: an argument is outside its limits, or has a wrong shape. Cause: an input is outside its range, or the result is too large for the number type, or the random source is bad. Correct the argument.
- `ricemath:sampling:words`: the `words` vector is empty, invalid or too short. Give more `uint64` words.
- Catch an error with `try ... catch err` and read `err.identifier`. Or ask for the output `err`: the call then returns an error struct instead of throwing (words and shape errors always throw).
- **Example:**

<!-- page-example -->
```matlab
words = repmat(uint64([2^63; 2^62; 2^61; 2^60]), 16, 1);
out = ricemath.sampling.cauchy(0, 1, words);
disp(strtrim(sprintf('%.12g ', out(:))));
```

```text
2.11432235755
```

- **Method:** Turns a uniform number into a value with the inverse of the cumulative chance.

### `chi_squared`

**In plain words:** Gives you a random number that behaves like a sum of squared bell-curve numbers. Use it to test how large a spread is.

- **Call:** `out = ricemath.sampling.chi_squared(degrees_of_freedom, words)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `degrees_of_freedom` | double scalar | dimensionless | a count, may be a fraction | finite and > 0 |
| `words` | uint64 vector | dimensionless | random words, used from the start in draw order | at least as many as the method needs; else `ricemath:sampling:words` |

- **Result:** out (real). Pass a `single` argument to select single precision. The real results are then `single`.
- **Errors:**
- `ricemath:sampling:invalid_input`: an argument is outside its limits, or has a wrong shape. Cause: an input is outside its range, the result is too large for the number type, or the random source is bad. Correct the argument.
- `ricemath:sampling:words`: the `words` vector is empty, invalid or too short. Give more `uint64` words.
- Catch an error with `try ... catch err` and read `err.identifier`. Or ask for the output `err`: the call then returns an error struct instead of throwing (words and shape errors always throw).
- **Example:**

<!-- page-example -->
```matlab
words = repmat(uint64([2^63; 2^62; 2^61; 2^60]), 16, 1);
out = ricemath.sampling.chi_squared(3, words);
disp(strtrim(sprintf('%.12g ', out(:))));
```

```text
9.61916572883
```

- **Method:** Draws a gamma number and doubles it.

### `choose_sorted`

**In plain words:** Picks k different numbers from 0 up to n minus 1, in increasing order. Use it to choose a random sample without repeats.

- **Call:** `out = ricemath.sampling.choose_sorted(n, count, words)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | double scalar | dimensionless | a count | whole-number population size in [0, 2^64) |
| `count` | double scalar | dimensionless | a list that you own | whole-number subset size in [0, n] |
| `words` | uint64 vector | dimensionless | random words, used from the start in draw order | at least as many as the method needs; else `ricemath:sampling:words` |

- **Result:** out (uint64). This function has no single-precision form.
- **Errors:**
- `ricemath:sampling:invalid_input`: an argument is outside its limits, or has a wrong shape. Cause: the length of `out` is above `n`, or the random source is bad. Correct the argument.
- `ricemath:sampling:words`: the `words` vector is empty, invalid or too short. Give more `uint64` words.
- Catch an error with `try ... catch err` and read `err.identifier`. Or ask for the output `err`: the call then returns an error struct instead of throwing (words and shape errors always throw).
- **Example:**

<!-- page-example -->
```matlab
words = repmat(uint64([2^63; 2^62; 2^61; 2^60]), 16, 1);
out = ricemath.sampling.choose_sorted(10, 3, words);
disp(strtrim(sprintf('%.12g ', out(:))));
```

```text
1 2 4
```

- **Method:** Floyd method: it gives each group of k the same chance.

### `exponential`

**In plain words:** Gives you a random waiting time between events that arrive at a steady average rate. Use it for the time until the next phone call or the next failure.

- **Call:** `out = ricemath.sampling.exponential(rate, words)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `rate` | double scalar | Events per unit of time | events per unit of time | Finite, > 0 |
| `words` | uint64 vector | dimensionless | random words, used from the start in draw order | at least as many as the method needs; else `ricemath:sampling:words` |

- **Result:** out (real). Pass a `single` argument to select single precision. The real results are then `single`.
- **Errors:**
- `ricemath:sampling:invalid_input`: an argument is outside its limits, or has a wrong shape. Cause: an input is outside its range, or the result is too large for the number type, or the random source is bad. Correct the argument.
- `ricemath:sampling:words`: the `words` vector is empty, invalid or too short. Give more `uint64` words.
- Catch an error with `try ... catch err` and read `err.identifier`. Or ask for the output `err`: the call then returns an error struct instead of throwing (words and shape errors always throw).
- **Example:**

<!-- page-example -->
```matlab
words = repmat(uint64([2^63; 2^62; 2^61; 2^60]), 16, 1);
out = ricemath.sampling.exponential(2, words);
disp(strtrim(sprintf('%.12g ', out(:))));
```

```text
0.980829253012
```

- **Method:** Turns a uniform number into a time with the inverse of the cumulative chance.

### `gamma`

**In plain words:** Gives you a random waiting time until several events have happened. Use it for the total time of a few steps.

- **Call:** `out = ricemath.sampling.gamma(shape, scale, words)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `shape` | double scalar | dimensionless | no unit | Finite, > 0 |
| `scale` | double scalar | Unit of the result | unit of the result | Finite, > 0 |
| `words` | uint64 vector | dimensionless | random words, used from the start in draw order | at least as many as the method needs; else `ricemath:sampling:words` |

- **Result:** out (real). Pass a `single` argument to select single precision. The real results are then `single`.
- **Errors:**
- `ricemath:sampling:invalid_input`: an argument is outside its limits, or has a wrong shape. Cause: an input is outside its range, the result is too large for the number type, or the random source is bad. Correct the argument.
- `ricemath:sampling:words`: the `words` vector is empty, invalid or too short. Give more `uint64` words.
- Catch an error with `try ... catch err` and read `err.identifier`. Or ask for the output `err`: the call then returns an error struct instead of throwing (words and shape errors always throw).
- **Example:**

<!-- page-example -->
```matlab
words = repmat(uint64([2^63; 2^62; 2^61; 2^60]), 16, 1);
out = ricemath.sampling.gamma(2, 1, words);
disp(strtrim(sprintf('%.12g ', out(:))));
```

```text
5.68004122658
```

- **Method:** Marsaglia and Tsang style rejection from a normal number and a uniform number.

### `geometric`

**In plain words:** Gives you the number of failures before the first success. Use it to count how many tries you need.

- **Call:** `out = ricemath.sampling.geometric(p, words)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | double scalar | dimensionless | chance, no unit | finite probability in (0, 1] |
| `words` | uint64 vector | dimensionless | random words, used from the start in draw order | at least as many as the method needs; else `ricemath:sampling:words` |

- **Result:** out (uint64). Pass a `single` argument to select single precision. The real results are then `single`.
- **Errors:**
- `ricemath:sampling:invalid_input`: an argument is outside its limits, or has a wrong shape. Cause: `p` is not finite, is 0 or is above 1. Or the random source is bad. Correct the argument.
- `ricemath:sampling:words`: the `words` vector is empty, invalid or too short. Give more `uint64` words.
- Catch an error with `try ... catch err` and read `err.identifier`. Or ask for the output `err`: the call then returns an error struct instead of throwing (words and shape errors always throw).
- **Example:**

<!-- page-example -->
```matlab
words = repmat(uint64([2^63; 2^62; 2^61; 2^60]), 16, 1);
out = ricemath.sampling.geometric(0.2, words);
disp(strtrim(sprintf('%.12g ', out(:))));
```

```text
2
```

- **Method:** Turns a uniform number into a count with the inverse of the cumulative chance.

### `gumbel`

**In plain words:** Gives you a random value for the largest of many things, such as the highest flood in a year. Use it to model extremes.

- **Call:** `out = ricemath.sampling.gumbel(location, scale, words)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `location` | double scalar | Unit of the result | any unit | finite |
| `scale` | double scalar | Unit of the result | same unit | Finite, > 0 |
| `words` | uint64 vector | dimensionless | random words, used from the start in draw order | at least as many as the method needs; else `ricemath:sampling:words` |

- **Result:** out (real). Pass a `single` argument to select single precision. The real results are then `single`.
- **Errors:**
- `ricemath:sampling:invalid_input`: an argument is outside its limits, or has a wrong shape. Cause: an input is outside its range, or the result is too large for the number type, or the random source is bad. Correct the argument.
- `ricemath:sampling:words`: the `words` vector is empty, invalid or too short. Give more `uint64` words.
- Catch an error with `try ... catch err` and read `err.identifier`. Or ask for the output `err`: the call then returns an error struct instead of throwing (words and shape errors always throw).
- **Example:**

<!-- page-example -->
```matlab
words = repmat(uint64([2^63; 2^62; 2^61; 2^60]), 16, 1);
out = ricemath.sampling.gumbel(0, 1, words);
disp(strtrim(sprintf('%.12g ', out(:))));
```

```text
1.88684034768
```

- **Method:** Turns a uniform number into a value with the inverse of the cumulative chance.

### `latin_hypercube`

**In plain words:** Makes random points in several dimensions so that each dimension is covered evenly. Use it to plan computer experiments.

- **Call:** `out = ricemath.sampling.latin_hypercube(n, d, words)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | double scalar | dimensionless | a count | whole-number point count in [1, 2^32) |
| `d` | double scalar | dimensionless | d | see the C API |
| `words` | uint64 vector | dimensionless | random words, used from the start in draw order | at least as many as the method needs; else `ricemath:sampling:words` |

- **Result:** out (real). Pass a `single` argument to select single precision. The real results are then `single`.
- **Errors:**
- `ricemath:sampling:invalid_input`: an argument is outside its limits, or has a wrong shape. Cause: `n` is outside its range, `out` has the wrong length, or `perm` is not of length `n`. Correct the argument.
- `ricemath:sampling:words`: the `words` vector is empty, invalid or too short. Give more `uint64` words.
- Catch an error with `try ... catch err` and read `err.identifier`. Or ask for the output `err`: the call then returns an error struct instead of throwing (words and shape errors always throw).
- **Example:**

<!-- page-example -->
```matlab
words = repmat(uint64([2^63; 2^62; 2^61; 2^60]), 16, 1);
out = ricemath.sampling.latin_hypercube(3, 2, words);
disp(strtrim(sprintf('%.12g ', out(:))));
```

```text
0.708333333333 0.354166666667 0.0208333333333 0.833333333333 0.5 0.0833333333333
```

- **Method:** Mixes the order of the parts in each dimension and draws a random point inside each part.

### `logistic`

**In plain words:** Gives you a random value with a bell shape that has longer tails than the normal bell. Use it for noise with some far values.

- **Call:** `out = ricemath.sampling.logistic(location, scale, words)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `location` | double scalar | Unit of the result | any unit | finite |
| `scale` | double scalar | Unit of the result | same unit | Finite, > 0 |
| `words` | uint64 vector | dimensionless | random words, used from the start in draw order | at least as many as the method needs; else `ricemath:sampling:words` |

- **Result:** out (real). Pass a `single` argument to select single precision. The real results are then `single`.
- **Errors:**
- `ricemath:sampling:invalid_input`: an argument is outside its limits, or has a wrong shape. Cause: an input is outside its range, or the result is too large for the number type, or the random source is bad. Correct the argument.
- `ricemath:sampling:words`: the `words` vector is empty, invalid or too short. Give more `uint64` words.
- Catch an error with `try ... catch err` and read `err.identifier`. Or ask for the output `err`: the call then returns an error struct instead of throwing (words and shape errors always throw).
- **Example:**

<!-- page-example -->
```matlab
words = repmat(uint64([2^63; 2^62; 2^61; 2^60]), 16, 1);
out = ricemath.sampling.logistic(0, 1, words);
disp(strtrim(sprintf('%.12g ', out(:))));
```

```text
1.8101086079
```

- **Method:** Turns a uniform number into a value with the inverse of the cumulative chance.

### `normal`

**In plain words:** Gives you a random number from a bell curve with the centre and spread that you choose. Use it for heights, measurement errors or noise.

- **Call:** `out = ricemath.sampling.normal(mean, standard_deviation, words)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `mean` | double scalar | Unit of the result | any unit | finite |
| `standard_deviation` | double scalar | Unit of the result | same unit | finite and > 0 |
| `words` | uint64 vector | dimensionless | random words, used from the start in draw order | at least as many as the method needs; else `ricemath:sampling:words` |

- **Result:** out (real). Pass a `single` argument to select single precision. The real results are then `single`.
- **Errors:**
- `ricemath:sampling:invalid_input`: an argument is outside its limits, or has a wrong shape. Cause: an input is outside its range, the result is too large, or the random source is bad. Correct the argument.
- `ricemath:sampling:words`: the `words` vector is empty, invalid or too short. Give more `uint64` words.
- Catch an error with `try ... catch err` and read `err.identifier`. Or ask for the output `err`: the call then returns an error struct instead of throwing (words and shape errors always throw).
- **Example:**

<!-- page-example -->
```matlab
words = repmat(uint64([2^63; 2^62; 2^61; 2^60]), 16, 1);
out = ricemath.sampling.normal(1, 2, words);
disp(strtrim(sprintf('%.12g ', out(:))));
```

```text
4.91075795952
```

- **Method:** Draws a standard normal number, then multiplies by the spread and adds the centre.

### `normal_tail`

**In plain words:** Gives you a random number from the bell curve that is known to be above a limit. Use it to study rare, large values.

- **Call:** `out = ricemath.sampling.normal_tail(a, words)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | double scalar | dimensionless | same unit as the result, in standard deviations | cut, finite and > 0 |
| `words` | uint64 vector | dimensionless | random words, used from the start in draw order | at least as many as the method needs; else `ricemath:sampling:words` |

- **Result:** out (real). Pass a `single` argument to select single precision. The real results are then `single`.
- **Errors:**
- `ricemath:sampling:invalid_input`: an argument is outside its limits, or has a wrong shape. Cause: `a` is not finite, is below 0 or is above 2^32. Or the random source is bad. Correct the argument.
- `ricemath:sampling:words`: the `words` vector is empty, invalid or too short. Give more `uint64` words.
- Catch an error with `try ... catch err` and read `err.identifier`. Or ask for the output `err`: the call then returns an error struct instead of throwing (words and shape errors always throw).
- **Example:**

<!-- page-example -->
```matlab
words = repmat(uint64([2^63; 2^62; 2^61; 2^60]), 16, 1);
out = ricemath.sampling.normal_tail(2, words);
disp(strtrim(sprintf('%.12g ', out(:))));
```

```text
2.1946818776
```

- **Method:** Rejection method: draw candidates from a simple shape and keep one with the right chance.

### `pareto`

**In plain words:** Gives you a random size where small sizes are common and huge sizes are rare. Use it for income, city size or file size.

- **Call:** `out = ricemath.sampling.pareto(shape, scale, words)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `shape` | double scalar | dimensionless | no unit | Finite, > 0 |
| `scale` | double scalar | Unit of the result | same unit as the result | Finite, > 0 |
| `words` | uint64 vector | dimensionless | random words, used from the start in draw order | at least as many as the method needs; else `ricemath:sampling:words` |

- **Result:** out (real). Pass a `single` argument to select single precision. The real results are then `single`.
- **Errors:**
- `ricemath:sampling:invalid_input`: an argument is outside its limits, or has a wrong shape. Cause: an input is outside its range, or the result is too large for the number type, or the random source is bad. Correct the argument.
- `ricemath:sampling:words`: the `words` vector is empty, invalid or too short. Give more `uint64` words.
- Catch an error with `try ... catch err` and read `err.identifier`. Or ask for the output `err`: the call then returns an error struct instead of throwing (words and shape errors always throw).
- **Example:**

<!-- page-example -->
```matlab
words = repmat(uint64([2^63; 2^62; 2^61; 2^60]), 16, 1);
out = ricemath.sampling.pareto(3, 1, words);
disp(strtrim(sprintf('%.12g ', out(:))));
```

```text
1.92299942708
```

- **Method:** Turns a uniform number into a size with the inverse of the cumulative chance.

### `reservoir_offer`

**In plain words:** Keeps a fair random sample of a stream when you do not know how long the stream is. Call it once for each item.

- **Call:** `[items, seen] = ricemath.sampling.reservoir_offer(items, seen, item, words)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `items` | uint64 vector | Caller-unit whole numbers in [0 | a list that you own | 2^64), nonempty, read row by row |
| `seen` | double scalar | dimensionless | a count | whole-number prior offer count in [0, 2^64 - 1) |
| `item` | double scalar | Caller-unit whole-number identifier in [0 | a whole number | 2^64) |
| `words` | uint64 vector | dimensionless | random words, used from the start in draw order | at least as many as the method needs; else `ricemath:sampling:words` |

- **Result:** items (uint64), seen (uint64). This function has no single-precision form.
- **Errors:**
- `ricemath:sampling:invalid_input`: an argument is outside its limits, or has a wrong shape. Cause: `items` is empty, or `seen` is at the largest 64-bit number. Or the random source is bad. Correct the argument.
- `ricemath:sampling:words`: the `words` vector is empty, invalid or too short. Give more `uint64` words.
- Catch an error with `try ... catch err` and read `err.identifier`. Or ask for the output `err`: the call then returns an error struct instead of throwing (words and shape errors always throw).
- **Example:**

<!-- page-example -->
```matlab
words = repmat(uint64([2^63; 2^62; 2^61; 2^60]), 16, 1);
[items, seen] = ricemath.sampling.reservoir_offer(uint64([10 20 30]), uint64(5), uint64(99), words);
disp(['items: ', strtrim(sprintf('%.12g ', items(:)))]);
disp(['seen: ', strtrim(sprintf('%.12g ', seen(:)))]);
```

```text
items: 10 99 30
seen: 6
```

- **Method:** Algorithm R: fill the places first, then replace a random place with a falling chance.

### `shuffle`

**In plain words:** Puts the items of a list in a random order. Use it to deal cards or to mix test data.

- **Call:** `items = ricemath.sampling.shuffle(items, words)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `items` | uint64 vector | Values with caller units | a list that you own | whole numbers in [0, 2^64), read row by row; may be empty |
| `words` | uint64 vector | dimensionless | random words, used from the start in draw order | at least as many as the method needs; else `ricemath:sampling:words` |

- **Result:** items (uint64). This function has no single-precision form.
- **Errors:**
- `ricemath:sampling:invalid_input`: an argument is outside its limits, or has a wrong shape. Cause: the list length does not fit in a 64-bit count, or the random source is bad. Correct the argument.
- `ricemath:sampling:words`: the `words` vector is empty, invalid or too short. Give more `uint64` words.
- Catch an error with `try ... catch err` and read `err.identifier`. Or ask for the output `err`: the call then returns an error struct instead of throwing (words and shape errors always throw).
- **Example:**

<!-- page-example -->
```matlab
words = repmat(uint64([2^63; 2^62; 2^61; 2^60]), 16, 1);
items = ricemath.sampling.shuffle(uint64([1 2 3 4 5]), words);
disp(strtrim(sprintf('%.12g ', items(:))));
```

```text
4 5 1 2 3
```

- **Method:** Fisher and Yates method: go through the list and swap each item with a random earlier place.

### `standard_normal`

**In plain words:** Gives you a random number from the bell curve with centre 0 and spread 1. Use it as noise or as a building block.

- **Call:** `out = ricemath.sampling.standard_normal(words, precision)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `words` | uint64 vector | dimensionless | random words, used from the start in draw order | at least as many as the method needs; else `ricemath:sampling:words` |
| `precision` | char (optional) | none | `'double'` or `'single'` | default `'double'` |

- **Result:** out (real). Pass a `single` argument to select single precision. The real results are then `single`.
- **Errors:**
- `ricemath:sampling:invalid_input`: an argument is outside its limits, or has a wrong shape. Cause: the random source is bad. Correct the argument.
- `ricemath:sampling:words`: the `words` vector is empty, invalid or too short. Give more `uint64` words.
- Catch an error with `try ... catch err` and read `err.identifier`. Or ask for the output `err`: the call then returns an error struct instead of throwing (words and shape errors always throw).
- **Example:**

<!-- page-example -->
```matlab
words = repmat(uint64([2^63; 2^62; 2^61; 2^60]), 16, 1);
out = ricemath.sampling.standard_normal(words);
disp(strtrim(sprintf('%.12g ', out(:))));
```

```text
1.95537897976
```

- **Method:** Ziggurat method: cut the bell into 256 layers and pick a layer. A short exact step handles the far tail.

### `stratified`

**In plain words:** Splits the range 0 to 1 into equal parts and puts one random point in each part. Use it to cover a range evenly.

- **Call:** `out = ricemath.sampling.stratified(count, words)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `count` | double scalar | dimensionless | a list that you own | whole-number output length in [1, 2^32) |
| `words` | uint64 vector | dimensionless | random words, used from the start in draw order | at least as many as the method needs; else `ricemath:sampling:words` |

- **Result:** out (real). Pass a `single` argument to select single precision. The real results are then `single`.
- **Errors:**
- `ricemath:sampling:invalid_input`: an argument is outside its limits, or has a wrong shape. Cause: the length of `out` is 0 or 2^32 or more. Correct the argument.
- `ricemath:sampling:words`: the `words` vector is empty, invalid or too short. Give more `uint64` words.
- Catch an error with `try ... catch err` and read `err.identifier`. Or ask for the output `err`: the call then returns an error struct instead of throwing (words and shape errors always throw).
- **Example:**

<!-- page-example -->
```matlab
words = repmat(uint64([2^63; 2^62; 2^61; 2^60]), 16, 1);
out = ricemath.sampling.stratified(4, words);
disp(strtrim(sprintf('%.12g ', out(:))));
```

```text
0.125 0.3125 0.53125 0.765625
```

- **Method:** Draws one random point in each part: point i is (i + U) / n for a random fraction U.

### `student_t`

**In plain words:** Gives you a random number from the t shape, a bell curve with heavy tails. Use it for small samples or for noise with outliers.

- **Call:** `out = ricemath.sampling.student_t(degrees_of_freedom, words)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `degrees_of_freedom` | double scalar | dimensionless | a count, may be a fraction | finite and > 0 |
| `words` | uint64 vector | dimensionless | random words, used from the start in draw order | at least as many as the method needs; else `ricemath:sampling:words` |

- **Result:** out (real). Pass a `single` argument to select single precision. The real results are then `single`.
- **Errors:**
- `ricemath:sampling:invalid_input`: an argument is outside its limits, or has a wrong shape. Cause: an input is outside its range, the result is too large for the number type, or the random source is bad. Correct the argument.
- `ricemath:sampling:words`: the `words` vector is empty, invalid or too short. Give more `uint64` words.
- Catch an error with `try ... catch err` and read `err.identifier`. Or ask for the output `err`: the call then returns an error struct instead of throwing (words and shape errors always throw).
- **Example:**

<!-- page-example -->
```matlab
words = repmat(uint64([2^63; 2^62; 2^61; 2^60]), 16, 1);
out = ricemath.sampling.student_t(5, words);
disp(strtrim(sprintf('%.12g ', out(:))));
```

```text
1.55602433266
```

- **Method:** Divides a normal number by the square root of a scaled chi-squared number.

### `uniform_below`

**In plain words:** Gives you a random whole number from 0 up to, but not including, n. Use it to roll a die or to pick a random position in a list.

- **Call:** `out = ricemath.sampling.uniform_below(n, words)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | double scalar | dimensionless | a count, whole number | whole-number bound in [1, 2^64) |
| `words` | uint64 vector | dimensionless | random words, used from the start in draw order | at least as many as the method needs; else `ricemath:sampling:words` |

- **Result:** out (uint64). This function has no single-precision form.
- **Errors:**
- `ricemath:sampling:invalid_input`: an argument is outside its limits, or has a wrong shape. Cause: `n` is 0. It also fails if the random source keeps giving bad bits (a source that repeats one value). Correct the argument.
- `ricemath:sampling:words`: the `words` vector is empty, invalid or too short. Give more `uint64` words.
- Catch an error with `try ... catch err` and read `err.identifier`. Or ask for the output `err`: the call then returns an error struct instead of throwing (words and shape errors always throw).
- **Example:**

<!-- page-example -->
```matlab
words = repmat(uint64([2^63; 2^62; 2^61; 2^60]), 16, 1);
out = ricemath.sampling.uniform_below(10, words);
disp(strtrim(sprintf('%.12g ', out(:))));
```

```text
2
```

- **Method:** Throws away bits that would favour some values, so the result has no bias.

### `uniform_fine`

**In plain words:** Gives you one random number between 0 and 1, with fine detail near 0. Use it when very small values must also occur.

- **Call:** `out = ricemath.sampling.uniform_fine(words, precision)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `words` | uint64 vector | dimensionless | random words, used from the start in draw order | at least as many as the method needs; else `ricemath:sampling:words` |
| `precision` | char (optional) | none | `'double'` or `'single'` | default `'double'` |

- **Result:** out (real). Pass a `single` argument to select single precision. The real results are then `single`.
- **Errors:**
- `ricemath:sampling:invalid_input`: a shape or class is wrong. Correct the argument.
- `ricemath:sampling:words`: the `words` vector is empty, invalid or too short. Give more `uint64` words.
- Catch an error with `try ... catch err` and read `err.identifier`. Or ask for the output `err`: the call then returns an error struct instead of throwing (words and shape errors always throw).
- **Example:**

<!-- page-example -->
```matlab
words = repmat(uint64([2^63; 2^62; 2^61; 2^60]), 16, 1);
out = ricemath.sampling.uniform_fine(words);
disp(strtrim(sprintf('%.12g ', out(:))));
```

```text
0.625
```

- **Method:** Draws bits again to add detail, so tiny values keep their true chance.

### `uniform_open`

**In plain words:** Gives you one random number between 0 and 1, never 0 and never 1. Use it when you need a plain random fraction.

- **Call:** `out = ricemath.sampling.uniform_open(bits, precision)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `bits` | double scalar | dimensionless | 64 random bits, any value | u64 word, whole number in [0, 2^64) |
| `precision` | char (optional) | none | `'double'` or `'single'` | default `'double'` |

- **Result:** out (real). Pass a `single` argument to select single precision. The real results are then `single`.
- **Errors:**
- `ricemath:sampling:invalid_input`: a shape or class is wrong. Correct the argument.
- Catch an error with `try ... catch err` and read `err.identifier`. Or ask for the output `err`: the call then returns an error struct instead of throwing (words and shape errors always throw).
- **Example:**

<!-- page-example -->
```matlab
out = ricemath.sampling.uniform_open(9223372036854775808);
disp(strtrim(sprintf('%.12g ', out(:))));
```

```text
0.5
```

- **Method:** Turns the bits into a fraction with exact spacing.

### `von_mises`

**In plain words:** Gives you a random direction on a circle, as an angle. Directions fall near the centre angle that you choose. A high concentration keeps them close to it. Use it for wind directions or compass bearings.

- **Call:** `out = ricemath.sampling.von_mises(location, concentration, words)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `location` | double scalar | radians | centre angle | finite |
| `concentration` | double scalar | none | how close the angles stay to the centre; 0 gives all angles with the same chance | finite, from 0 to 1e15 |
| `words` | uint64 vector | dimensionless | random words, used from the start in draw order | at least as many as the method needs; else `ricemath:sampling:words` |

- **Result:** out (real), an angle in radians in the range from -pi to pi. Pass a `single` argument to select single precision. The real results are then `single`.
- **Errors:**
- `ricemath:sampling:invalid_input`: an argument is outside its limits, or has a wrong shape. Correct the argument.
- `ricemath:sampling:words`: the `words` vector is empty, invalid or too short. Give more `uint64` words.
- **Example:**

<!-- page-example -->
```matlab
words = repmat(uint64([2^63; 2^62; 2^61; 2^60]), 16, 1);
out = ricemath.sampling.von_mises(0.5, 2, words);
disp(strtrim(sprintf('%.12g ', out(:))));
```

```text
0.5
```

- **Method:** Rejection from a wrapped Cauchy proposal. For a very small concentration it uses a uniform proposal.

### `weibull`

**In plain words:** Gives you a random lifetime of a part that wears out or fails early. Use it to model how long a machine part lasts.

- **Call:** `out = ricemath.sampling.weibull(shape, scale, words)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `shape` | double scalar | dimensionless | no unit | Finite, > 0 |
| `scale` | double scalar | Unit of the result | same unit as the result | Finite, > 0 |
| `words` | uint64 vector | dimensionless | random words, used from the start in draw order | at least as many as the method needs; else `ricemath:sampling:words` |

- **Result:** out (real). Pass a `single` argument to select single precision. The real results are then `single`.
- **Errors:**
- `ricemath:sampling:invalid_input`: an argument is outside its limits, or has a wrong shape. Cause: an input is outside its range, or the result is too large for the number type, or the random source is bad. Correct the argument.
- `ricemath:sampling:words`: the `words` vector is empty, invalid or too short. Give more `uint64` words.
- Catch an error with `try ... catch err` and read `err.identifier`. Or ask for the output `err`: the call then returns an error struct instead of throwing (words and shape errors always throw).
- **Example:**

<!-- page-example -->
```matlab
words = repmat(uint64([2^63; 2^62; 2^61; 2^60]), 16, 1);
out = ricemath.sampling.weibull(1.5, 2, words);
disp(strtrim(sprintf('%.12g ', out(:))));
```

```text
3.13409579096
```

- **Method:** Turns a uniform number into a lifetime with the inverse of the cumulative chance.

### `weighted_reservoir_offer`

**In plain words:** Keeps a random sample of a stream where some items count more than others. Call it once for each item with its weight.

- **Call:** `[items, keys, len] = ricemath.sampling.weighted_reservoir_offer(items, keys, len, item, weight, words)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `items` | uint64 vector | Caller-unit whole numbers in [0 | a list that you own | 2^64), nonempty, read row by row |
| `keys` | double vector | dimensionless | a list that you own | keys, same length as items, read row by row |
| `len` | double scalar | dimensionless | a count | whole-number filled length in [0, items.length] |
| `item` | double scalar | Caller-unit whole-number identifier in [0 | a whole number | 2^64) |
| `weight` | double scalar | Finite nonnegative relative weight, common units across offers | no unit | none stated |
| `words` | uint64 vector | dimensionless | random words, used from the start in draw order | at least as many as the method needs; else `ricemath:sampling:words` |

- **Result:** items (uint64), keys (real), len (uint64). Pass a `single` argument to select single precision. The real results are then `single`.
- **Errors:**
- `ricemath:sampling:invalid_input`: an argument is outside its limits, or has a wrong shape. Cause: `items` is empty, `keys` has a different length, `len` is too large, or `weight` is not finite or is below 0. Correct the argument.
- `ricemath:sampling:words`: the `words` vector is empty, invalid or too short. Give more `uint64` words.
- Catch an error with `try ... catch err` and read `err.identifier`. Or ask for the output `err`: the call then returns an error struct instead of throwing (words and shape errors always throw).
- **Example:**

<!-- page-example -->
```matlab
words = repmat(uint64([2^63; 2^62; 2^61; 2^60]), 16, 1);
[items, keys, len] = ricemath.sampling.weighted_reservoir_offer(uint64([10 20 30]), [0 0 0], uint64(0), uint64(99), 2, words);
disp(['items: ', strtrim(sprintf('%.12g ', items(:)))]);
disp(['keys: ', strtrim(sprintf('%.12g ', keys(:)))]);
disp(['len: ', strtrim(sprintf('%.12g ', len(:)))]);
```

```text
items: 99 20 30
keys: -0.235001814623 0 0
len: 1
```

- **Method:** Gives each item a random key from its weight and keeps the items with the best keys.


## Errors

`out = ricemath.sampling.exponential(rate, words)` throws on C failure; `[out, err] = ricemath.sampling.exponential(rate, words)`
returns `out=[]` and an error struct. Success gives `err=[]`. Request `err` after all normal results, for example:
`[threshold, alias, total, err] = ricemath.sampling.alias_build(weights)`. C errors empty all results; `version()` has no error output.

C error identifiers share `ricemath:sampling:`: `invalid_input`, `no_value`, `no_convergence`, `null_pointer`, `panic`, `unknown_error`.
Gateway checks always throw, even with `err` requested: `ricemath:sampling:invalid_input` for arguments/shapes,
`ricemath:sampling:words` for invalid/exhausted words, `ricemath:sampling:unknown_function` for unknown dispatch names.

| Error field | Meaning |
|---|---|
| `status` | Complete C status, kind plus encoded C argument position |
| `kind_name` | C kind name, such as `invalid_input` |
| `argument_position` | Zero-based C position, or -1 when none applies |
| `field` | Core parameter name, possibly empty |
| `reason` | Copied C detail text |
| `message` | Rust Display form constructed from kind, field and reason |
| `set` | uint32 mask of available numeric details |
| `expected`, `found`, `index` | uint64 fields, present only if their mask bits are set |
| `expected_value`, `found_value` | double fields, present only if their mask bits are set |

The current C library writes `set=0`, so no numeric detail fields are present. Each call owns its buffers and details; no error state is retained between calls.

To catch an error:

```matlab
try
    ricemath.sampling.exponential(-1, uint64([]));
catch err
    disp(err.identifier);
end
```

## Number types

- Real arguments default to `double`. Any `single` argument selects single precision (the `_f32` form, when the function has one). Real results follow the precision.
- Whole-number results keep their class (`uint64`, `uint32`, `int32`). Use `uint64` for exact 64-bit inputs.
- `words` is a `uint64` vector. Scalars broadcast to a common shape. Arrays use words in column order.
- Indices, aliases and slots start at zero.
- `uniform_open`, `uniform_fine`, `standard_normal` and `reservoir_skip_start` take an optional `precision`: `'double'` (default) or `'single'`.
- MATLAB and Octave differ only in how you build and install. Octave uses `mkoctfile`, `build_pkg` and `pkg install`. MATLAB uses `mex` and `addpath`. The calls and results are the same. The package builder and the `%!test` runner need Octave.

## Accuracy

The same input precision, arguments and random words give the same result bits in MATLAB, Octave, C and Rust. The library uses `libm` for the transcendental functions. A single-precision call can take other branches and use other words than a double call. The library was compared with independent methods; see [the validation report](https://github.com/ricemath/ricemath-sampling/blob/main/docs/validation-report.json) for the checks and the largest errors.

The batch functions are in the Rust library only.
Not in this language: uniform_open_batch, stratified_batch, batch_kernel

## Release notes

No version of the MATLAB and Octave package is released. It is only in this repository. These releases of the library change nothing for a MATLAB or Octave user today: JavaScript 0.1.1 (2026-12-12) on npm, Python 0.1.1 (2026-12-10) on PyPI, Rust 0.1.1 (2026-12-09) and 0.1.0 (2026-12-08) on crates.io.

Read the full list in [CHANGELOG.md](https://github.com/ricemath/ricemath-sampling/blob/main/CHANGELOG.md).

## Help

Report a problem or ask a question on [the issues page](https://github.com/ricemath/ricemath-sampling/issues).

## Technical notes

### Status

`ricemath.sampling` calls the C library through one MEX gateway. It is not published. The package contains a host-specific MEX; rebuild for another platform, architecture or Octave ABI.

### Bits

Equal input precision, argument bits, buffers and ordered random words give equal result bits through C/Rust. Transcendentals use `libm`. Match source algorithm
and draw order, not just seeds; single precision can change branches and word consumption. See [the C API](c-api.md) for the bit contract.

### Lint and tests

Run `nice -n 10 tools/gate.sh` from the repository root. Its MATLAB checks cover:

- Generated wrappers: `python3 -I tools/matlab/gen_mex.py --check`.
- `mh_style`, `mh_lint`, `mh_metric --ci` over `matlab/` (`--brief` if `--ci` is unavailable).
- Gateway C: GCC warnings and analyzer, clang-tidy and cppcheck.
- MEX compilation and every `matlab/tests/test_*.m` through `run_tests()`.
- Both precisions' fixture bits, status and details via `RICEMATH_SAMPLING_RESULTS`.
- `test_docs.m`: script, output, changed-line rejection and every `--list` name.
- `test_pkg.m`: temporary build/install/load/call/uninstall in a fresh process, with cleanup.

Lint exceptions use `%| pragma Justify(mh_metric, "<metric>", "<reason>");` or `% mh:ignore_style -- <reason>`. Octave `%!test` documentation and package checks
finish in under one minute.

`matlab/tests/test_page_examples.m` runs every `<!-- page-example -->` block of this page and compares its output with the block after it.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-sampling/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-sampling/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
