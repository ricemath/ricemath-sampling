# Methods of src/alias.rs

All arithmetic is integer arithmetic (`u128` for products). `W` is the sum of the weights, `n` their count.

## alias_build

Calculates the tables `threshold` and `alias` so that index `i` has probability exactly `w_i / W`. Returns `W`.

Steps: check `weights` (not empty, `n < 2^32`, sum below 2^64 and above 0), then `threshold`, `alias`, `work`
of length `n` (`InvalidInput` with the name). With `s_i = w_i n`: indices with `s_i < W` go on a small stack
(`threshold[i] = s_i`), the others on a large stack, both in `work`. While both stacks are not empty: pop small
`l`, take large `g` from the top; `alias[l] = g`; the large column gives away `W - threshold[l]`; if the rest is
below `W` it becomes `threshold[g]` and `g` moves to the small stack. Columns left on a stack get
`threshold = W` and `alias` = themselves.

**Source.** Walker (1977) and Vose (1991) are named in the spec. Nobody read them for this register: `read: none`,
locator missing. The function stays in the gap list.

## alias_sample

Calculates an index from the tables: `i = uniform_below(n)`, then `r = uniform_below(total)` (both always drawn,
in this order); the result is `i` when `r < threshold[i]`, else `alias[i]`. `InvalidInput` named `threshold`,
`alias` (also when an alias is not below `n`) or `total` (at least 1).

**Source.** Same sources and state as `alias_build`. The function stays in the gap list.

## alias_weights_from_float

Converts nonnegative finite float weights to integer weights with a shared binary shift (the largest shift whose
sum stays below 2^64; low bits that do not fit are dropped). Returns the number of weights that lost bits.
`InvalidInput` named `weights` (empty, not finite, negative, or sum 0) or `scaled` (wrong length).

**Source.** The spec says the conversion was derived for this crate; the derivation is not written yet. The
function stays in the gap list.

## alias_build_float

Calls `alias_weights_from_float(weights, scaled)` and then `alias_build(scaled, ...)`. Returns the integer sum.

**Source.** No source and no derivation yet. The function stays in the gap list.
