Not caught before this row: 16; killed by this row: 1; listed as equivalent: 15.

# Mutants of bernoulli, float, alias, uniform and subset (row 7)

The list is the one of cargo-mutants 27.1.0 at commit f0ea3a58b2; its line numbers match the
head of this row. The tool was not run in this row (the run was not permitted), so there is no
new MISSED list: changes were made by hand and undone. `src/` is not changed.

## Killed (1)

| Location | Mutation | Test and reason |
|---|---|---|
| src/bernoulli.rs:460 (`multinomial`) | `left == 0 \|\| weight <= 0` to `&&` | `multinomial_zero_weight_gets_no_trial_when_its_suffix_sum_overflows`: near `f64::MAX` the total is finite but the suffix sum at a zero weight is NaN, so the changed code calls `binomial` with `p = 1`. |

The documents `5-float-bernoulli.md` and `6-bernoulli-float.md` list this mutant as equivalent;
the test shows that it is not.

## Equivalent (15)

The 12 mutants outside line 394, and `*=` on line 394, were applied together and
`cargo test --offline` passed. The other three changes of line 394 are on the same dead line.

| Location | Mutation | Reason |
|---|---|---|
| src/alias.rs:127 (`pair`) | `counts.large > 0` to `>=` | The integer areas `w_i n` sum to `n W` exactly, so a small column never remains without a large one. |
| src/alias.rs:391 (`alias_weights_from_float`) | `bits > 0` to `>=` | The branch has `power < 0`, so `bits >= 1`. |
| src/bernoulli.rs:233 (`bernoulli`) | `word < digits` to `<=` | The line runs only when `word != digits`. |
| src/bernoulli.rs:394 (`hypergeometric`) | `+=` to `*=` | The line is dead: `index < count <= population / 2` gives `remaining = population - index > population / 2 >= marked`. |
| src/bernoulli.rs:394 (`hypergeometric`) | `+=` to `-=` | The same dead line: `marked == remaining` is never true in the loop. |
| src/bernoulli.rs:394 (`hypergeometric`) | `count - index` to `count + index` | The same dead line: `marked == remaining` is never true in the loop. |
| src/bernoulli.rs:394 (`hypergeometric`) | `count - index` to `count / index` | The same dead line: `marked == remaining` is never true in the loop. |
| src/float.rs:138 (`f32_from_f64`) | `0x7f80_0000 \| payload` to `^` | `payload = fraction >> 29` is below `2^23`, so the two have no common bit. |
| src/float.rs:144 (`f32_from_f64`) | `\|` to `^` | `fraction` is below `2^52`, so bit 52 is clear. |
| src/float.rs:149 (`f32_from_f64`) | `\|` to `^` | `fraction` is below `2^52`, so bit 52 is clear. |
| src/float.rs:153 (`f32_from_f64`) | `sign \| magnitude` to `^` | `sign` is only bit 31 and each arm of `magnitude` is below `2^31`. |
| src/float.rs:184 (`split`) | `\|` to `^` | `frac` is masked to below `2^m`, so bit `m` is clear. |
| src/subset.rs:154 (`reservoir_offer`) | `j < k` to `<=` | For `j == k`, `items.get_mut(k)` is `None`, so nothing is written. |
| src/uniform.rs:150 (`uniform_fine`) | `\|` to `^` | `t = word >> (65 - m)` is below `2^(m - 1)`, so bit `m - 1` is clear. |
| src/uniform.rs:204 (`uniform_below`) | `lo < n` to `<=` | For `lo == n`, `t = 2^64 mod n` is below `n`, so `lo < t` is false and the same `hi` is returned. |

## Timeouts (9)

No changed loop below has a limit that stops it for the input named.

| Location | Mutation | Iteration limit |
|---|---|---|
| src/alias.rs:348 (`alias_weights_from_float`) | `\|\|` to `&&` | None: an infinite weight passes the check, adds nothing to the sum, and the shift loop has no counter. |
| src/alias.rs:352 (`alias_weights_from_float`) | `>` to `>=` | None: all-zero weights pass the check and the sum stays 0. |
| src/alias.rs:361 (`alias_weights_from_float`) | `==` to `!=` | None: each nonzero weight adds 0. |
| src/alias.rs:361 (`alias_weights_from_float`) | `<` to `>` | None: each term with `power > 0` is 0, so the sum stays below `2^64`. |
| src/alias.rs:377 (`alias_weights_from_float`) | `+=` to `*=` | None: `shift` stays `-2200`. |
| src/alias.rs:377 (`alias_weights_from_float`) | `+=` to `-=` | None: `shift` only falls (until `i32` overflow). |
| src/subset.rs:93 (`choose_sorted`) | `j += 1` to `*=` | None: `j` does not change, so `while j < n` stays true for each nonempty `out`. |
| src/uniform.rs:143 (`uniform_fine`) | `+=` to `*=` | None for a source of zero words: `zeros` stays 0 and never reaches the cap. |
| src/uniform.rs:214 (`uniform_below`) | `+=` to `*=` | None for a source of rejected words: `rounds` stays 1, below `BELOW_ROUND_LIMIT`. |

## Fault in the real code (not fixed in this row)

`multinomial` (src/bernoulli.rs, the `binomial` call and `multinomial_sum`): the weights of the
new test are accepted because the total is finite, but the suffix sums at the second and third
slot are NaN. `min` then turns `NaN` into `p = 1`, so the third slot takes all trials that are
left, although the weights after it are larger.
