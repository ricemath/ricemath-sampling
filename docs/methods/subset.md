# Methods of src/subset.rs

`U` below is `uniform_fine(rng)`; `uniform_below(n)` is an unbiased integer in `[0, n)`.

## choose_sorted

Calculates `k = out.len()` different integers of `[0, n)` in increasing order; each `k`-subset has the same
probability. `k <= n`, else `InvalidInput` named `out`. `k = 0` draws nothing.

Steps (Floyd): `m = 0`; for `j` from `n - k` to `n - 1`: `t = uniform_below(j + 1)`; `v = j` when `t` is in
`out[..m]` (binary search), else `v = t`; insert `v` into `out[..=m]` at its sorted place (the larger values move
up by one); `m += 1`. Exactly `k` draws, `O(k^2)` work, no allocation. `NoConvergence` from `uniform_below`
propagates.

**Source.** Bentley and Floyd (1987) is named in the spec as the source of the method; it was not read
(`read: none`, locator `missing`), so the function stays in the gap list.

## reservoir_offer

One step of a reservoir of size `k = items.len()` (Algorithm R). `*seen` is the number of items offered before.
Errors: `InvalidInput` named `items` when empty, named `seen` when `*seen = u64::MAX`.

Steps: when `*seen < k`, `items[*seen] = item` and no word is drawn. Else `j = uniform_below(*seen + 1)`; when
`j < k`, `items[j] = item`. Then `*seen += 1`. After each step the first `min(*seen, k)` slots hold a uniform subset
of the items offered.

**Source.** Vitter (1985) is named in the spec for Algorithm R; it was not read (`read: none`, locator `missing`),
so the function stays in the gap list.

## reservoir_skip_start

Calculates the first weight `W = exp(ln(U) / k)` of Algorithm L, `0 < W <= 1` (dimensionless). `k >= 1`, else
`InvalidInput` named `k`, before any draw. One `uniform_fine` word group is drawn.

**Source.** Li (1994) is named in the spec; it was not read and its publication data were not checked
(`read: none`, locator `missing`). The function stays in the gap list.

## reservoir_skip_next

One step of Algorithm L. `k >= 1` (`k`); `w` finite and in `(0, 1)` (`w`); both checks come before any draw.

Steps, in this order: `skip = geometric(w)`; `slot = uniform_below(k)`; `w = w * exp(ln(U) / k)`. Returns
`(skip, slot)`: skip that many stream items, then put the next item in slot `slot`. Errors of `geometric`
(`NoValue`) and `uniform_below` (`NoConvergence`) propagate and leave `w` unchanged. Rounding can give a weight of
1 or 0; the next call then rejects `w`.

**Source.** Li (1994), as for `reservoir_skip_start`; not read. The function stays in the gap list.
