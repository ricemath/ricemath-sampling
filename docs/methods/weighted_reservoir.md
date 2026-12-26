# Methods of src/weighted_reservoir.rs

## weighted_reservoir_offer

Offers one item with weight `w` to a weighted reservoir of capacity `k = items.len()` held in caller slices; the
reservoir is a sample without replacement. The key of the item is `key = ln(U) / w` with `U = uniform_fine`
(`ln U < 0`, so `key <= 0`; weights and keys are dimensionless).

Checks, in this order and before any draw or write: `items` not empty, `keys.len() == k`, `*len <= k`, `w` finite
and not negative (`InvalidInput` named `items`, `keys`, `len`, `weight`).

Steps: `w = 0` returns with no draw. Else draw `U` and compute `key`. When `*len < k`, store the item and the key at
index `*len` and `*len += 1`. Else find the first smallest key in `keys`; when it is less than `key`, replace that
item and key. A very small weight can make `key` negative infinity; it is then kept only while the reservoir has a
free slot.

**Source.** Efraimidis and Spirakis (2006) is named in the spec as the source of the keys; it was not read
(`read: none`, locator `missing`), so the function stays in the gap list.
