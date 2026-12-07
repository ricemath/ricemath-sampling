Not caught before this row: 18; killed by this row: 2; listed as equivalent: 16. Of the 8 timeout mutants, this row kills 3 with finite word scripts; 5 stay timeouts (no draw, no loop limit).

# Mutants 5: float, bernoulli, alias, uniform, subset

Tests: `tests/mutants_5_float_bernoulli.rs`. Each was checked by hand: apply the change, run the
file, see a failure, undo the change.

## Killed

| Location | Mutation | Test |
|---|---|---|
| `src/float.rs:136` (`f32_from_f64`) | `>>` to `<<` | `f32_from_f64_keeps_the_high_nan_payload_bits` |
| `src/float.rs:140` (`f32_from_f64`) | delete arm `1151..` | `f32_from_f64_overflows_to_infinity_from_exponent_1151` |

## Equivalent

| Location | Mutation | Why no test can see it |
|---|---|---|
| `src/alias.rs:127` (`pair`) | `counts.large > 0` to `>=` | The stack columns hold `W` per column in total, small ones less than `W` and large ones at least `W`, so `small > 0` with `large == 0` cannot occur and the extra iteration never runs. |
| `src/alias.rs:391` (`alias_weights_from_float`) | `bits > 0` to `>=` | This branch runs only for `power < 0`, so `bits >= 1`; and for `bits == 0` the mask `(1 << 0) - 1` is 0, so the clause is false both ways. |
| `src/bernoulli.rs:233` (`bernoulli`) | `word < digits` to `<=` | The comparison is inside `if word != digits`, so the two words are never equal there. |
| `src/bernoulli.rs:394` (`hypergeometric`) | `+=` to `*=` | `marked == remaining` at index `i` needs `pop - marked0 >= ceil(pop/2) >= count > i` misses after only `i` draws, so the branch is dead. |
| `src/bernoulli.rs:394` (`hypergeometric`) | `+=` to `-=` | Same dead branch: `marked == remaining` is never true inside the loop. |
| `src/bernoulli.rs:394` (`hypergeometric`) | `count - index` to `count + index` | Same dead branch: `marked == remaining` is never true inside the loop. |
| `src/bernoulli.rs:394` (`hypergeometric`) | `count - index` to `count / index` | Same dead branch: `marked == remaining` is never true inside the loop. |
| `src/bernoulli.rs:460` (`multinomial`) | `left == 0 \|\| weight <= 0` to `&&` | `binomial` returns 0 with no draw for `n == 0` and for `p <= 0`, and a zero suffix sum with `left > 0` cannot occur because the last positive weight before it gets `p = w / w = 1`. |
| `src/float.rs:138` (`f32_from_f64`) | first `\|` to `^` | `payload = fraction >> 29` is below `2^23`, so it shares no bit with `0x7f80_0000`. |
| `src/float.rs:144` (`f32_from_f64`) | `\|` to `^` | `fraction` is below `2^52`, so it shares no bit with `1 << 52`. |
| `src/float.rs:149` (`f32_from_f64`) | `\|` to `^` | `fraction` is below `2^52`, so it shares no bit with `1 << 52`. |
| `src/float.rs:153` (`f32_from_f64`) | `\|` to `^` | `sign` is only bit 31 and `magnitude` is at most `0x7fff_ffff`, so they share no bit. |
| `src/float.rs:184` (`split`) | `\|` to `^` | `frac = word & ((1 << m) - 1)` is below `2^m`, so it shares no bit with `1 << m`. |
| `src/subset.rs:154` (`reservoir_offer`) | `j < k` to `<=` | For `j == k` the slot `items.get_mut(k)` is `None`, so nothing is written either way. |
| `src/uniform.rs:150` (`uniform_fine`) | `\|` to `^` | `t = w >> (65 - m)` is below `2^(m-1)`, so it shares no bit with `1 << (m - 1)`. |
| `src/uniform.rs:204` (`uniform_below`) | `lo < n` to `<=` | For `lo == n` the bound `t = 2^64 mod n` is below `n`, so `lo < t` is false and the result is the same `hi`. |

## Timeouts (test run over 120 seconds)

| Location | Mutation | Loop limit | This row |
|---|---|---|---|
| `src/uniform.rs:143` (`uniform_fine`) | `zeros += 64` to `*=` | The cap on `zeros` is the only limit; `0 * 64` stays 0, so all-zero words never stop the loop. | Killed: `uniform_fine_f64_stops_counting_zero_words_at_the_cap`, `uniform_fine_f32_...` (the script panics on the extra draw). |
| `src/uniform.rs:214` (`uniform_below`) | `rounds += 1` to `*=` | `BELOW_ROUND_LIMIT` on `rounds` is the only limit; `1 * 1` stays 1, so rejected words never stop the loop. | Killed: `uniform_below_stops_after_the_round_limit`, `replay_uniform_below_reference_rows`. |
| `src/subset.rs:93` (`choose_sorted`) | `j += 1` to `*=` | The loop ends at `j == n`; with `n == k` the start `j = 0` stays 0, so there is no limit. | Killed: `choose_sorted_full_subset_draws_one_word_per_slot`. |
| `src/alias.rs:352` (`alias_weights_from_float`) | `*weight > 0` to `>=` | All-zero weights pass the check; the shift loop then has no iteration limit (the sum stays 0). | Not killable by a script: the loop draws no word. |
| `src/alias.rs:361` (`alias_weights_from_float`) | `sig == 0` to `!=` | Every nonzero weight gives term 0, so the sum never reaches `2^64`; the shift loop has no iteration limit. | Not killable by a script: the loop draws no word. |
| `src/alias.rs:361` (`alias_weights_from_float`) | `power < 0` to `>` | Once `power > 0` every term is 0, so the sum never reaches `2^64`; the shift loop has no iteration limit. | Not killable by a script: the loop draws no word. |
| `src/alias.rs:377` (`alias_weights_from_float`) | `shift += 1` to `*=` | `shift` stays at `-2200`; the shift loop has no iteration limit. | Not killable by a script: the loop draws no word. |
| `src/alias.rs:377` (`alias_weights_from_float`) | `shift += 1` to `-=` | `shift` only falls; the shift loop has no iteration limit until `i32` overflow. | Not killable by a script: the loop draws no word. |

The shift loop of `alias_weights_from_float` (`src/alias.rs:356`) has no iteration counter: the
real code ends because one weight is positive and finite, so the sum reaches `2^64` after a
bounded number of steps. The code is not changed in this row.
