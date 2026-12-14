Not caught before this row: 15; killed by this row: 0; listed as equivalent: 15.

The tool was not re-run in this row; the reasons come from reading the code. Row 8 (`docs/mutants/8-bernoulli-float.md`) listed the same code places as equivalent, and the new list repeats them. Each place is in the `src/` code at the head of the row.

# Equivalent mutants

| Location | Mutation | Reason |
|---|---|---|
| src/alias.rs `pair`, `while counts.small > 0 && counts.large > 0` | `counts.large > 0` to `>= 0` | Exact integer mass is conserved, so the last small index cannot remain when no large index is left. |
| src/alias.rs `alias_weights_from_float`, `bits > 0 && (sig & ((1 << bits) - 1)) != 0` | `bits > 0` to `>= 0` | Here `power < 0`, so `bits >= 1`; for `bits == 0` the mask would be 0 anyway. |
| src/bernoulli.rs `bernoulli`, `return Ok(word < digits)` | `<` to `<=` | The line is reached only when `word != digits`, so `<` and `<=` give the same value. |
| src/bernoulli.rs `hypergeometric`, `hits += count - index` (4 mutants: `+=` to `*=`, `+=` to `-=`, `-` to `+`, `-` to `/`) | all four | `marked` is at most `population / 2` and `index < count <= population / 2`, and `remaining - marked` never falls, so `remaining > marked` and the `marked == remaining` branch never runs. |
| src/float.rs `f32_from_f64`, `0x7f80_0000 or-op payload` | `\|` to `^` | `payload` is below 2^23, and `0x7f80_0000` has no bit below 2^23. |
| src/float.rs `f32_from_f64`, `fraction or-op (1 << 52)` (normal range) | `\|` to `^` | `fraction` is below 2^52, so bit 52 is never set in it. |
| src/float.rs `f32_from_f64`, `fraction or-op (1 << 52)` (subnormal range) | `\|` to `^` | Same fact: `fraction` is below 2^52. |
| src/float.rs `f32_from_f64`, `sign or-op magnitude` | `\|` to `^` | `sign` is bit 31 only and `magnitude` is at most `0x7f80_0000`. |
| src/float.rs `split`, `frac or-op (1 << m)` | `\|` to `^` | `frac` is masked to `m` bits, so bit `m` is never set in it. |
| src/subset.rs `reservoir_offer`, `if j < k` | `<` to `<=` | For `j == k` the index is `items.len()`, and `items.get_mut(i)` gives `None`, so nothing is written. |
| src/uniform.rs `uniform_fine`, `(1 << (m - 1)) or-op t` | `\|` to `^` | `t` is `word >> (65 - m)`, below `2^(m-1)`, so bit `m - 1` is never set in it. |
| src/uniform.rs `uniform_below`, `if lo < n` | `<` to `<=` | `t = (-n) % n` is below `n`; for `lo == n` the test `lo < t` is false, so the rejection loop does not run. |

# TIMEOUT mutants

Each mutant below made a test run last more than 120 seconds.

| Location | Mutation | Iteration limit that stops the loop? |
|---|---|---|
| src/alias.rs `alias_weights_from_float`, `*weight > T::ZERO` | `>` to `>=` | No. A zero weight passes the check, and the search `loop` below then has no positive term. |
| src/alias.rs `alias_weights_from_float`, `sig == 0 \|\| power < 0` | `==` to `!=`, `<` to `>` | No. Terms stay 0 or huge, and the search `loop` can run with no end. |
| src/alias.rs `alias_weights_from_float`, `shift += 1` | `+=` to `*=`, `+=` to `-=` | No. `shift` stays at -2200 or falls, so `sum` never reaches 2^64. |
| src/subset.rs `choose_sorted`, `m += 1` | `+=` to `*=` | Yes. `j += 1` still ends the `while j < n` loop; the run is long only because `m` stays 0 and `n` is large. |
| src/uniform.rs `uniform_fine`, `zeros += 64` | `+=` to `*=` | No for a source that returns only zero words: `zeros` stays 0, so `zeros >= cap` is never true. A source with a nonzero word ends the loop. |
| src/uniform.rs `uniform_below`, `rounds += 1` | `+=` to `*=` | No. `rounds` stays 1, so `rounds >= BELOW_ROUND_LIMIT` is never true; the loop ends only when a word is accepted. |

Locations for the owner (code not changed in this row): the `loop` of `alias_weights_from_float` in src/alias.rs has no explicit bound; the loop of `uniform_fine` in src/uniform.rs has only the bound `cap` on `zeros`.
