# Methods of src/batch.rs

## uniform_open_batch

Calculates, for each index `i`, `out[i] = uniform_open(words[i])`: the exact value `(2 j + 1) / 2^M` with `j` the top
`M - 1` bits of the word (`M` = 53 for `f64`, 24 for `f32`).

**Definition.** The function is defined as the scalar `uniform_open` applied to the words in order: word `i` makes
lane `i`. The lanes run in chunks of at most 64 on the stack. A lane does not use a fused multiply-add and does not
reorder a sum, so each lane has the bits of the scalar function. Range: `words.len() == out.len()`, any length from
0. Errors: `BatchError::LengthMismatch` (nothing is written).

## stratified_batch

Calculates `out[i] = (i + uniform_open(words[i])) / n` with `n = out.len()`: one number in each of `n` equal parts of
(0, 1).

**Definition.** The function is defined as `stratified` with a random source that returns `words` in order. Steps:
check `words.len() == out.len()` (`BatchError::LengthMismatch`); check `1 <= n < 2^32` (`BatchError::Scalar` with
`InvalidInput` named `out`); then each chunk of at most 64 lanes is computed by the kernel with the index of its
first lane. Nothing is written on an error.

## batch_kernel

Returns the name of the kernel that the batch functions use now: `"avx2"` or `"neon"` or the name of the scalar
kernel.

**Definition.** The function is defined by its test: with the `simd` feature and `simd::available()` true it returns
`"neon"` on `aarch64` and `"avx2"` on other targets; in every other case it returns the name of the compiled scalar
kernel. It draws no word and cannot fail.

## with_scalar_kernel

Runs the closure `f` and returns its result, with the scalar kernel forced for the batch calls that `f` makes.

**Definition.** The function is defined as `simd::with_scalar(f)`; it exists with the features `simd` and `std`. The
forced kernel gives the same bits as the vector kernels (see `uniform_open_batch`), so the function only changes
which code runs. It draws no word and cannot fail.
