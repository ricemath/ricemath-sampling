Not caught before this row: 29; killed by this row (by reasoning and tests, cargo-mutants not re-run): 13; listed as equivalent: 11; not yet killed: 5.

## Equivalent mutants

| Location | Mutation | Why it equals the real code |
|---|---|---|
| src/alias.rs `pair` line 127 | `counts.large > 0` to `>= 0` | The columns on the stacks hold a total mass of `k W` for `k` columns, and small columns hold less than `W`, so `large == 0` with `small > 0` cannot happen. |
| src/alias.rs `alias_weights_from_float` line 388 | `bits > 0` to `>= 0` | In this branch `power < 0`, so `bits >= 1`; also for `bits == 0` the mask `(1 << 0) - 1` is 0 and the test is false. |
| src/bernoulli.rs `bernoulli` line 217 | `word < digits` to `<=` | The line runs only when `word != digits`. |
| src/bernoulli.rs `hypergeometric` line 378 (4 mutants) | `+=` to `*=` or `-=`; `-` to `+` or `/` | The branch `marked == remaining` is never reached: `marked <= population / 2` and `remaining >= population - count + 1 > population / 2`. |
| src/bernoulli.rs `multinomial` line 440 | `\|\|` to `&&` | `binomial` returns 0 and draws no word for `n == 0` or `p <= 0`, the two cases that the real test skips. |
| src/float.rs `split` line 155 | `\|` to `^` | `frac < 2^m`, so it shares no bit with `1 << m`. |
| src/uniform.rs `uniform_fine` line 144 | `\|` to `^` | `t` has `m - 1` bits, so it shares no bit with `1 << (m - 1)`. |
| src/uniform.rs `uniform_below` line 198 | `lo < n` to `<=` | With `lo == n` the threshold `t = (2^64 - n) mod n < n = lo`, so the loop does not run. |

## Killed by tests/mutants_1_bernoulli_alias.rs and src/bernoulli.rs

alias.rs lines 103 and 135 (`alias_build_equal_to_mean_weight_and_exact_remainder`); alias.rs line 358 `<` to `<=` and `<` to `==` (`alias_weights_from_float_sum_reaching_two_pow_64_exactly`); bernoulli.rs lines 53 (`poisson_sum_equal_to_mean_counts_the_event`), 220 (`bernoulli_stops_when_no_digits_remain`) and 453 (`multinomial_sum_keeps_the_lost_low_bits`); float.rs line 163 (`decompose_ignores_the_sign`); normal.rs lines 292 (`truncated_width_between_the_two_limits_uses_the_uniform_proposal`), 502 (`cholesky_rejects_a_zero_pivot`) and 620 (`unit_sphere_sum_of_squares_is_compensated`); uniform.rs line 32 (`reference_source_forwards_the_word`).

## Not killed by this row

Each needs an input where two floats are exactly equal; no such input was built in this row.

- src/bernoulli.rs `poisson` line 64: `x < mean` to `<=` (needs a gamma sample equal to the mean).
- src/gamma.rs `unit_gamma` line 54: `w > 0` to `>=` (needs `1 + c z == 0`; the mutant draws one more word).
- src/gamma.rs `unit_gamma` line 58: `u.ln() < rhs` to `<=`.
- src/normal.rs `standard_normal` lines 110 and 121: `<` to `<=` (need `x` equal to the table edge, and `y` equal to the density).

## Loops that made a test run longer than 120 seconds

| Location | Mutation | Iteration limit? |
|---|---|---|
| src/alias.rs line 349 | `>` to `>=` | No limit in the loop of `alias_weights_from_float` (`shift += 1`): with all weights zero the sum stays 0 and the loop does not end. The real code rejects zero input before the loop. |
| src/alias.rs line 358 | `==` to `!=`; `<` to `>` | Same loop, no limit: terms become 0 for all nonzero weights, so the sum never reaches `2^64`. |
| src/alias.rs line 374 | `+=` to `*=` or `-=` | Same loop, no limit: `shift` does not grow, or it falls. |
| src/uniform.rs line 137 | `+=` to `*=` | `zeros` stays 0 for zero words, so the cap is never reached; a source of only zero words loops without end. Killed by `uniform_fine_stops_on_zero_words`. |
| src/uniform.rs line 208 | `+=` to `*=` | `rounds` stays 1, so the limit 64 is never reached when all words are rejected. Killed by `uniform_below_stops_after_the_round_limit`. |

The loop in `alias_weights_from_float` (src/alias.rs line 353) has no iteration limit of its own. The input check before it ensures it ends, and the real code is not changed in this row.
