# Methods of src/bernoulli.rs

## bernoulli

Calculates `true` with probability exactly `p` (`p` a float in [0, 1], no unit).

Steps: `p` not finite or outside [0, 1] is `InvalidInput` named `p`. `p >= 1` gives `true` and `p <= 0` gives
`false`, with no draw. Else `p` is split into an integer significand and an exponent (`p = sig * 2^exp`). Loop over
index `i = 0, 1, ...`: draw a word `w`, take the 64 digits `D_i` of `p` at that place (digits after the last bit
are 0); if `w != D_i` return `w < D_i`; if the digits of `p` are used up return `false`; else continue.

**Derivation.** Take a uniform real `U` in [0, 1) whose base-2^64 digits are the words, drawn one by one. Order of
reals is the lexicographic order of their digits, so `U < p` is decided by the first digit where they differ:
`true` when the word is smaller. If every digit of `p` equals the word, then `U >= p`, so the result is `false`.
`P(U < p) = p` because `U` is uniform. The loop stops with probability 1 (each word equals the digit with
probability 2^-64) and at the latest after `ceil(frac_bits / 64)` words. Devroye (1986) discusses the comparison
of binary expansions; it was not read, so it is `see-also` with `read: none`.

## bernoulli_ratio

Calculates `true` with probability exactly `numerator / denominator` (integers).

Steps: `denominator == 0` is `InvalidInput` named `denominator`; `numerator > denominator` is `InvalidInput` named
`numerator`; else draw `r = uniform_below(denominator)` and return `r < numerator`.

**Derivation.** `r` is uniform on `{0, ..., denominator - 1}` (`uniform_below` is unbiased), so `r < numerator` has
probability `numerator / denominator`.

## geometric

Calculates the number of failures `K` before the first success of trials with probability `p` (`P(K = k) =
(1 - p)^k p`).

Steps: `p` outside (0, 1] or not finite is `InvalidInput` named `p`; `p >= 1` gives 0 with no draw; else
`u = uniform_fine` in (0, 1) and `K = floor(ln(u) / ln1p(-p))`. A value not below 2^64 is `Error::NoValue`.

**Derivation.** `ln1p(-p) = ln(1 - p) < 0`, so for an integer `k >= 0`: `K >= k` iff `ln(u) <= k ln(1 - p)` iff
`u <= (1 - p)^k`, which has probability `(1 - p)^k`. This is the tail of the geometric law, so
`P(K = k) = (1 - p)^k - (1 - p)^(k+1) = (1 - p)^k p`.

## poisson

Calculates a count with mean `mean` (`0 <= mean < 2^M`, `M` the significand bits).

Steps (at most 1000 rounds): while `mean <= 16`: add exponential gaps `-ln(uniform_fine)` to a sum and count the
gaps until the sum exceeds `mean` (zero mean gives the count so far). Else `m = floor(7 mean / 8)`,
`x = gamma(m, 1)`; if `x < mean` then `k += m` and `mean -= x`; else return `k + binomial(m - 1, mean / x)`.
`InvalidInput` named `mean`; `NoConvergence` after the round limit.

**Source.** No source is named in the spec and no derivation is written yet. The function stays in the gap list.

## binomial

Calculates the number of successes in `n` trials of probability `p` (`n < 2^M`, `p` in [0, 1]).

Steps: while `n > 16` and `0 < p < 1`: `a = n/2 + 1`, `b = n + 1 - a`, `x = beta(a, b)`; if `x >= p` then
`n = a - 1`, `p = p / x`; else `k += a`, `n = b - 1`, `p = (p - x) / (1 - x)`. `p <= 0` or `n = 0` ends with `k`;
`p >= 1` ends with `k + n`. With `n <= 16`: add `n` calls of `bernoulli(p)`. `InvalidInput` named `n` or `p`.

**Source.** No source is named in the spec and no derivation is written yet. The function stays in the gap list.

## hypergeometric

Calculates the number of marked items among `draws` items taken without replacement from `population` items of
which `successes` are marked (`population < 2^32`).

Steps: `successes` and `draws` at most `population` (`InvalidInput` with the name). Work with the smaller of each
(`draws` or its complement, `successes` or its complement) and flip the result back. For each item taken, until
no marked item is left or all remaining are marked: `hit = bernoulli_ratio(marked, remaining)`, `hits += hit`,
`marked -= hit`, `remaining -= 1`.

**Source.** No source is named in the spec and no derivation is written yet. The function stays in the gap list.

## multinomial

Fills `out` with counts of `n` items in categories of the given `weights` (`n < 2^M`; weights finite, not
negative, positive sum).

Steps: the sum uses compensated summation. For each category in index order, except the last (it takes what is
left): `0` when nothing is left or the weight is 0, else `binomial(left, weight / sum of the weights from here)`.
`InvalidInput` named `n`, `weights` or `out`.

**Source.** No source is named in the spec and no derivation is written yet. The function stays in the gap list.
