# C library

`capi/` is a thin C layer over the Rust crate. It has no sampling formula or random
number generator of its own: on the same source words, each result has the bits of
the Rust result. The core allocates nothing and has no unsafe code; the C layer
uses unsafe code at the boundary. Nothing is published.

## Build and link

From the repository root, build the static and shared libraries:

```sh
cargo build --release -p ricemath-sampling-capi
```

Include `ricemath_sampling.h` in your C99 program. On Linux, link the static library:

```sh
cc -std=c99 -I capi/include prog.c target/release/libricemath_sampling_capi.a -ldl -lpthread -lm -o prog
./prog
```

Or link and run with the shared library:

```sh
cc -std=c99 -I capi/include prog.c -L target/release -lricemath_sampling_capi -lm -o prog
LD_LIBRARY_PATH=target/release ./prog
```

For firmware, with the Rust target installed, build the no_std static library:

```sh
cargo rustc --release -p ricemath-sampling-capi --lib --crate-type staticlib --no-default-features --target thumbv7em-none-eabihf
```

It is at `target/thumbv7em-none-eabihf/release/libricemath_sampling_capi.a`.
It holds a panic handler, so firmware must link one Rust static library only.
The host `std` build catches internal Rust panics and returns kind 5; the firmware
panic handler does not return.

The header `capi/include/ricemath_sampling.h` is generated from the C exports:

```sh
python3 -I tools/gen_capi.py
```

The gate checks that it matches. Do not edit the header by hand.

## Random source and threads

The caller supplies this callback and its context:

```c
typedef uint64_t (*rm_sampling_next_u64)(void *ctx);
```

Each call must supply 64 uniform random bits. `ctx` passes through unchanged and
may be null if the callback accepts it. The quality of the samples is the quality
of the source. The example uses the SplitMix64 source from `tests/common/rng.rs`.

The library stores no state between calls. Use one source per thread, with separate
mutable buffers and error details for concurrent calls. Callbacks must be callable
with their context and must return normally across the C boundary.

## Names and arguments

`rm_sampling_<function>` uses `double` for Rust f64; the `_f32` suffix uses `float`
for Rust f32. Integer-only functions have one version. Arguments follow the Rust
parameters in order, a slice becomes a pointer followed by its `_len` (`size_t`),
then come `next_u64` and `ctx`, then a scalar `out` pointer where needed. `detail`
is always last, after `out`. Buffer outputs retain their Rust argument position.
`uniform_open` takes source bits directly; `alias_build` draws no words, so neither
has a callback. `shuffle` is named `rm_sampling_shuffle_u64`: shuffle an index
array to permute data of another type.

All 45 exported core functions are listed below. Names omit `rm_sampling_`. In argument
lists, `R` expands to `rm_sampling_next_u64 next_u64, void *ctx`, and `D` to
`rm_sampling_error_detail *detail`. `T` means `double` (or `float` with `_f32`).
Each buffer pointer is immediately followed by its explicit element count.
Ranges describe successful results; rounding can reach stratum boundaries or
underflow a positive continuous value to zero. Nonfinite scalar results give
`no_value`. Float parameters are finite; positive parameters must be greater
than zero, except that `normal` allows zero standard deviation.

| Module | Function | C arguments | Result or buffer contents |
|---|---|---|---|
| uniform | `uniform_open` | `uint64_t bits, T *out, D` | Open grid in `(0, 1)` |
| uniform | `uniform_fine` | `R, T *out, D` | `[MIN_POSITIVE, 1)` |
| uniform | `uniform_below` | `uint64_t n, R, uint64_t *out, D` | Integer `[0, n)`, `n > 0` |
| uniform | `shuffle_u64` | `uint64_t *items, size_t items_len, R, D` | Permutation of the input items |
| inversion | `exponential` | `T rate, R, T *out, D` | Nonnegative, positive rate |
| inversion | `weibull` | `T shape, T scale, R, T *out, D` | Nonnegative, positive shape and scale |
| inversion | `gumbel` | `T location, T scale, R, T *out, D` | Finite real, positive scale |
| inversion | `logistic` | `T location, T scale, R, T *out, D` | Finite real, positive scale |
| inversion | `cauchy` | `T location, T scale, R, T *out, D` | Finite real, positive scale |
| inversion | `pareto` | `T shape, T scale, R, T *out, D` | At least scale, positive shape and scale |
| normal | `standard_normal` | `R, T *out, D` | Finite real |
| normal | `normal` | `T mean, T standard_deviation, R, T *out, D` | Finite real |
| normal | `normal_tail` | `T a, R, T *out, D` | At least `a`, `0 <= a <= 2^32` |
| normal | `normal_truncated` | `T lower, T upper, R, T *out, D` | Standard normal restricted to the bounds |
| normal | `normal_between` | `T mean, T std_dev, T lower, T upper, R, T *out, D` | Normal restricted to the bounds |
| normal | `cholesky_lower` | `const T *covariance, size_t covariance_len, size_t n, T *lower, size_t lower_len, D` | Lower triangular factor |
| normal | `multivariate_normal` | `const T *mean, size_t mean_len, const T *lower, size_t lower_len, T *out, size_t out_len, R, D` | Multivariate normal vector |
| normal | `unit_sphere`, `unit_ball` | `T *out, size_t out_len, R, D` | Vector on the sphere or in the ball |
| alias | `alias_weights_from_float` | `const T *weights, size_t weights_len, uint64_t *scaled, size_t scaled_len, uint32_t *out, D` | Number of positive weights lost in scaling |
| alias | `alias_build_float` | `const T *weights, size_t weights_len, uint64_t *scaled, size_t scaled_len, uint64_t *threshold, size_t threshold_len, uint32_t *alias, size_t alias_len, uint32_t *work, size_t work_len, uint64_t *out, D` | Total integer weight; fills buffers |
| gamma | `gamma` | `T shape, T scale, R, T *out, D` | Nonnegative, positive shape and scale |
| gamma | `beta` | `T a, T b, R, T *out, D` | `[0, 1]`, positive `a` and `b` |
| gamma | `chi_squared` | `T degrees_of_freedom, R, T *out, D` | Nonnegative, positive degrees of freedom |
| gamma | `student_t` | `T degrees_of_freedom, R, T *out, D` | Finite real, positive degrees of freedom |
| bernoulli | `bernoulli` | `T p, R, int32_t *out, D` | 0 or 1, `0 <= p <= 1` |
| bernoulli | `bernoulli_ratio` | `uint64_t numerator, uint64_t denominator, R, int32_t *out, D` | 0 or 1, `numerator <= denominator`, `denominator > 0` |
| bernoulli | `geometric` | `T p, R, uint64_t *out, D` | Failures before success, `[0, 2^64)`, `0 < p <= 1` |
| alias | `alias_build` | `const uint64_t *weights, size_t weights_len, uint64_t *threshold, size_t threshold_len, uint32_t *alias, size_t alias_len, uint32_t *work, size_t work_len, uint64_t *out, D` | Total weight in `[1, 2^64)`; fills table and scratch |
| alias | `alias_sample` | `const uint64_t *threshold, size_t threshold_len, const uint32_t *alias, size_t alias_len, uint64_t total, R, size_t *out, D` | Index `[0, threshold_len)` from a built table |
| subset | `choose_sorted` | `uint64_t n, uint64_t *out, size_t out_len, R, D` | `out_len` distinct sorted indices in `[0, n)` |
| subset | `reservoir_offer` | `uint64_t *items, size_t items_len, uint64_t *seen, uint64_t item, R, D` | Reservoir of offered item identifiers; increments `*seen` |
| weighted_reservoir | `weighted_reservoir_offer` | `uint64_t *items, size_t items_len, T *keys, size_t keys_len, size_t *len, uint64_t item, T weight, R, D` | Weighted reservoir, `*len <= items_len`, keys nonpositive (possibly negative infinity) |
| stratified | `stratified` | `T *out, size_t out_len, R, D` | Ordered strata of `[0, 1)`, subject to rounding |
| stratified | `latin_hypercube` | `size_t n, T *out, size_t out_len, uint32_t *perm, size_t perm_len, R, D` | Point-major coordinates of `[0, 1)^d`, `d = out_len / n`, subject to rounding |

Alias buffers have matching lengths, nonzero and below `2^32`; build requires
`work_len == weights_len` and a nonzero sum below `2^64`. Keep the built table
and total together. `choose_sorted` requires `out_len <= n`. Reservoirs are
nonempty; initialize `*seen` to zero for a uniform reservoir. For a weighted
reservoir, initialize `*len` to zero, use matching items and keys lengths, retain
them between calls, and supply finite nonnegative weights (zero is ignored).
Stratified lengths are in `1..2^32`. Latin hypercube requires `1 <= n < 2^32`,
`out_len >= n`, `out_len` divisible by `n`, and `perm_len == n`.

## Status codes and outputs

Every sampler returns `int32_t`. Zero means success. An error tied to a named C
argument has code `kind + 256 * (position + 1)`, with a zero-based position;
an error with no argument returns the kind alone. Decode the low byte with
`rm_sampling_error_kind(code)`, or obtain its static NUL-terminated name with
`rm_sampling_error_kind_name(code)`. Do not free returned strings, including
`rm_sampling_version()`.

| Kind | Name | Meaning |
|---|---|---|
| 0 | `ok` | Success |
| 1 | `invalid_input` | Invalid parameter or buffer length |
| 2 | `no_value` | Result cannot be represented as a finite value |
| 3 | `no_convergence` | A rejection loop reached its round limit |
| 4 | `null_pointer` | Required pointer or callback is null |
| 5 | `panic` | Internal Rust panic caught in a std build |
| 6 | `unknown_error` | Unrecognized core error variant |

For example, `1284 = 4 + 256 * (4 + 1)` means `null_pointer` at position 4 of
`rm_sampling_normal(mean, standard_deviation, next_u64, ctx, out, detail)`:
the C argument `out`.

Scalar outputs are written only on code 0. In/out buffers contain what the sampler
leaves, including partial changes on failure. Required null pointers are rejected
before any word is drawn, even for a zero-length slice; a null callback is also
an error. This rule does not apply to `ctx` or optional `detail`. Non-null pointers
must be aligned and valid for their declared lengths, with writable outputs and
no overlap between buffers or other mutable arguments. The library cannot check
these C memory requirements. No error handling uses shared mutable state.

## Error details

Every sampler takes an optional caller-owned `rm_sampling_error_detail *detail`
as its last argument. The three infallible metadata functions
`rm_sampling_error_kind`, `rm_sampling_error_kind_name`, and `rm_sampling_version`
do not take it. A null detail is allowed, never gives code 4, and does not alter
the return code. Use one struct for each call in progress; it must be aligned,
writable, and must not overlap another argument. The library writes the whole
struct once and stores no pointer to it. On code 0 all 208 bytes are zero.

The layout has size 208 on every target:

| Field | C type | Byte offset |
|---|---|---|
| `code` | `int32_t` | 0 |
| `set` | `uint32_t` | 4 |
| `expected` | `uint64_t` | 8 |
| `found` | `uint64_t` | 16 |
| `index` | `uint64_t` | 24 |
| `expected_value` | `double` | 32 |
| `found_value` | `double` | 40 |
| `field` | `char[32]` | 48 |
| `reason` | `char[128]` | 80 |

`code` repeats the return code. `field` is the core input name, while the code
identifies the C argument position; `field` is empty for `no_value` and
`no_convergence`. `reason` holds the core error text, `the pointer is null` for
a null pointer, or `the library had an internal error` for a caught panic.
Both text arrays are UTF-8 and NUL-terminated, truncated at a character boundary
if necessary.

The `set` bits declare which number fields are valid:

| Bit macro | Value | Field |
|---|---|---|
| `RM_SAMPLING_DETAIL_EXPECTED` | 1 | `expected` |
| `RM_SAMPLING_DETAIL_FOUND` | 2 | `found` |
| `RM_SAMPLING_DETAIL_INDEX` | 4 | `index` |
| `RM_SAMPLING_DETAIL_EXPECTED_VALUE` | 8 | `expected_value` |
| `RM_SAMPLING_DETAIL_FOUND_VALUE` | 16 | `found_value` |

This library writes `set` as 0: no core error holds a number. The number fields
are all zero; read a number field only when its bit is set.

## Example

The complete C99 program is [capi/examples/example.c](../capi/examples/example.c).
It checks successful call codes, uses seed 42 for consecutive samples, then seed
13 for a Pareto overflow and prints its error reason. Build and run it from the
repository root using the commands above with `prog.c` replaced by that path.
The gate builds both library variants and compares their output with this block.

<!-- expected output of capi/examples/example.c -->
```text
uniform_open 0.50000000000000011
standard_normal 1.0340455945312268
normal 8.9381167203282974
gamma 1.0804774217617457
alias total 10 3 3 2 1 2
choose_sorted 0 1 4
stratified_f32 0.0233568996 0.422236621 0.739331305 0.768263459
pareto 2 no_value 0.1.0 inversion result is not finite
```

## Additional gamma, count, design and reservoir calls

The following names have both base and `_f32` exports, except `hypergeometric`,
which uses integers only. They follow the same buffer and detail rules above.

| Function | Parameters before callback and detail | Output |
|---|---|---|
| `dirichlet` | `alpha, alpha_len, out, out_len` | Normalized gamma vector in `out` |
| `fisher_f` | `d1, d2, out` | Scalar F sample |
| `poisson` | `mean, out` | `uint64_t` count |
| `binomial` | `n, p, out` | `uint64_t` count |
| `hypergeometric` | `population, successes, draws, out` | `uint64_t` count |
| `multinomial` | `n, weights, weights_len, out, out_len` | `uint64_t` counts in `out` |
| `latin_hypercube_centered` | `n, out, out_len, perm, perm_len` | Centered points and scratch permutation |
| `jittered_grid` | `k, d, out, out_len` | Grid points; `k` is `uint32_t` |
| `reservoir_skip_start` | `k, out` | Initial weight |
| `reservoir_skip_next` | `k, w, out, slot` | Updated weight, skipped count and chosen slot |

`reservoir_skip_next` takes a mutable scalar weight pointer, a `uint64_t *out`
for the skipped count and a `uint64_t *slot` for the selected reservoir index.
Python represents mutable scalar references (`seen`, `len`, `w`) as one-element
mutable sequences; the skip call returns `(skip, slot)` and updates `w` in place.
Integer-only Python `_f32` calls share the base C export.

`rm_sampling_latin_hypercube_centred` and `rm_sampling_latin_hypercube_centred_f32`
are deprecated forwarding aliases of `rm_sampling_latin_hypercube_centered` and
`rm_sampling_latin_hypercube_centered_f32`. The header marks both old names with
`RM_SAMPLING_DEPRECATED`; their ABI and result bits remain unchanged.
