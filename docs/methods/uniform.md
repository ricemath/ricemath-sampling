# Methods of src/uniform.rs

`M` is the significand bits of the type `T`: 53 for `f64`, 24 for `f32`.

## uniform_open

Calculates `(2 j + 1) 2^-M` with `j = bits >> (65 - M)` (the top `M - 1` bits of the word): a number in `(0, 1)`,
dimensionless, exact. Any `bits` is valid; no error; no draw.

**Definition.** The function is defined by this expression. The smallest value is `2^-M` (`j = 0`), the largest is
`1 - 2^-M`, and `u(b) + u(!b) = 1`. The `2^(M-1)` values are the odd multiples of `2^-M` and are equally spaced,
so a uniform word gives a uniform value on this grid. The low `65 - M` bits are not used. Steps of the code:
shift, convert `2 j + 1` exactly to `T`, scale by `2^-M`.

## uniform_fine

Calculates a number in `(0, 1)` with the full precision of `T` near 0 (a uniform real number cut to the float
grid), dimensionless, exact. No error.

Steps: draw words until one is not 0, adding its leading zero bits to `zeros` (a zero word adds 64 and stops the
loop when `zeros >= -MIN_EXP`, which is 1021 for `f64` and 125 for `f32`). `z = min(zeros, -MIN_EXP)`. Draw one
more word and keep its top `M - 1` bits `t`. The result is `(2^(M-1) + t) 2^(-M - z)`, in `[2^-(z+1), 2^-z)`.
Usually two words are drawn. The code draws at most 17 words for `f64` and 3 for `f32`; the spec says 18 and 4.
The code is kept and the difference is in `functions.toml`.

**Definition.** The function is defined by these steps. A word has `z` leading zeros with probability `2^-(z+1)`, so
the binade `[2^-(z+1), 2^-z)` has that probability; its `2^(M-1)` values are equally likely because `t` is
uniform. The smallest value is `MIN_POSITIVE` (the capped binade also holds the probability below it); the
largest is `1 - 2^-M`. Downey (2007) is named in the spec for the idea; it was not read and is not cited as a
source of this definition.

## uniform_below

Calculates an unbiased integer in `[0, n)`. `n >= 1`, else `InvalidInput` named `n`.

Steps: draw `x`; `m = x n` (128 bits); `hi` and `lo` are its high and low 64 bits. When `lo < n`, set
`t = 2^64 mod n` (as `(-n) mod n` in 64 bits) and, while `lo < t`, draw a new word and recompute `hi`, `lo`. Return
`hi`. After `BELOW_ROUND_LIMIT = 64` words that were all rejected the function returns `NoConvergence` (probability
below `2^-64`). For `n = 1` or a power of two no word is rejected.

**Source.** Lemire (2019) is named in the spec; it was not read (`read: none`, locator `missing`), so the function
stays in the gap list.

## shuffle

Permutes `items` in place; each order has the same probability. No error for an empty slice or one item (no draw).

Steps: for `i` from `len - 1` down to 1: `j = uniform_below(i + 1)`, swap `items[i]` and `items[j]`. Errors:
`InvalidInput` named `items` when `i + 1` does not fit in `u64`; `NoConvergence` from `uniform_below` propagates
(items already swapped stay swapped).

**Source.** Durstenfeld (1964) is named in the spec, with Fisher and Yates (1938), which has no checked publication
data in the register. Neither was read (`read: none`, locator `missing`), so the function stays in the gap list.
