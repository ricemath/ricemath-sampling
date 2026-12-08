Not caught before this row: 16. Killed by this row: 0. Listed as equivalent: 16.

# Mutants of bernoulli, float, alias, uniform and subset

Mutation list: cargo-mutants 27.1.0 at commit b37655fbba (the list of the row). The line
numbers of that list match the head of this row. `src/` is not changed by this row.
`tests/mutants_6_bernoulli_float.rs` pins the boundaries that the reasons below use; those
tests pass with the real code and with each equivalent mutant.

## Equivalent mutants (16)

| Location | Mutation | Why it is equal |
|---|---|---|
| src/alias.rs:127 (`pair`) | `counts.large > 0` to `>= 0` | The areas `w_i n` are exact `u128` integers whose sum is `n W`, so the large stack is empty only when the small stack is empty too, and `counts.large == 0` with `counts.small > 0` never occurs. |
| src/alias.rs:391 (`alias_weights_from_float`) | `bits > 0` to `bits >= 0` | This branch has `power < 0`, so `bits = -power >= 1` and `bits > 0` is always true. |
| src/bernoulli.rs:233 (`bernoulli`) | `word < digits` to `<=` | The line runs only when `word != digits` (line 232), where `<` and `<=` agree. |
| src/bernoulli.rs:394 (`hypergeometric`) | `hits +=` to `*=` | Dead line: `marked <= population / 2` and `index < count <= population / 2` give `remaining = population - index > population / 2 >= marked`, so `marked == remaining` is never true in the loop. |
| src/bernoulli.rs:394 (`hypergeometric`) | `hits +=` to `-=` | Same dead line as above (`marked == remaining` is unreachable). |
| src/bernoulli.rs:394 (`hypergeometric`) | `count - index` to `count + index` | Same dead line as above. |
| src/bernoulli.rs:394 (`hypergeometric`) | `count - index` to `count / index` | Same dead line as above. |
| src/bernoulli.rs:460 (`multinomial`) | `left == 0 \|\| weight <= 0` to `&&` | `binomial` returns 0 and draws no word when `n == 0` or `p <= 0` (line 129); a zero weight with `left > 0` has a positive suffix sum (an earlier slot that holds all of the rest of the sum gets `p = 1` and takes all of `left`), so `0 / sum = 0` and the same 0 is stored with no draw. |
| src/float.rs:138 (`f32_from_f64`) | `0x7f80_0000 \| payload` to `^` | `payload = fraction >> 29 < 2^23` has no bit in common with `0x7f80_0000`, so OR and XOR give the same word. |
| src/float.rs:144 (`f32_from_f64`) | `fraction \| (1 << 52)` to `^` | `fraction < 2^52`, so bit 52 is clear and OR equals XOR. |
| src/float.rs:149 (`f32_from_f64`) | `fraction \| (1 << 52)` to `^` | `fraction < 2^52`, so bit 52 is clear and OR equals XOR. |
| src/float.rs:153 (`f32_from_f64`) | `sign \| magnitude` to `^` | `sign` is only bit 31 and every arm of `magnitude` is below `2^31` (at most `0x7fff_ffff`), so OR equals XOR. |
| src/float.rs:184 (`split`) | `frac \| (1 << m)` to `^` | `frac = word & ((1 << m) - 1) < 2^m`, so bit `m` is clear and OR equals XOR. |
| src/subset.rs:154 (`reservoir_offer`) | `j < k` to `j <= k` | When `j == k`, `items.get_mut(k)` is `None` (`k` is the length), so nothing is written, as with the real code. |
| src/uniform.rs:150 (`uniform_fine`) | `(1 << (m - 1)) \| t` to `^` | `t = word >> (65 - m) < 2^(m - 1)`, so bit `m - 1` is clear and OR equals XOR. |
| src/uniform.rs:204 (`uniform_below`) | `lo < n` to `lo <= n` | When `lo == n`, the threshold `t = 2^64 mod n` is below `n`, so `lo < t` is false and the first `hi` is returned with no extra word, as with the real code. |

## Mutants with a test run over 120 seconds (8)

Each of these mutants makes a loop run without an end, so a present test hangs: the
mutant is detected (as TIMEOUT), not missed. No change of `src/` is made in this row.

| Location | Mutation | Iteration limit of the loop |
|---|---|---|
| src/alias.rs:352 (`alias_weights_from_float`) | `*weight > 0` to `>=` | No limit. All-zero weights pass the check, and the shift loop (lines 356 to 378) has no counter: the sum stays 0 and `shift += 1` repeats until `i32` overflow. |
| src/alias.rs:361 (`alias_weights_from_float`) | `sig == 0` to `!=` | No limit. Every nonzero weight then adds 0, so the sum never reaches `2^64` and the shift loop does not end. |
| src/alias.rs:361 (`alias_weights_from_float`) | `power < 0` to `power > 0` | No limit. Terms with `power > 0` are 0, so the sum stays below `2^64` while the shift grows, and the shift loop does not end. |
| src/alias.rs:377 (`alias_weights_from_float`) | `shift += 1` to `*=` | No limit. `shift` stays `-2200`, the sum stays 0, and the loop repeats. |
| src/alias.rs:377 (`alias_weights_from_float`) | `shift += 1` to `-=` | No limit. `shift` decreases, the sum stays 0, and the loop repeats until `i32` overflow. |
| src/subset.rs:93 (`choose_sorted`) | `j += 1` to `*=` | No limit when `k = n` (`j` starts at 0 and stays 0); the loop `while j < n` has no counter of its own. |
| src/uniform.rs:143 (`uniform_fine`) | `zeros += 64` to `*=` | No limit. With all-zero words `zeros` stays 0, so the cap test `zeros >= cap` never stops the loop. |
| src/uniform.rs:214 (`uniform_below`) | `rounds += 1` to `*=` | No limit. `rounds` stays 1, so `rounds >= BELOW_ROUND_LIMIT` is never true for a source whose words are all rejected. |

The real loops do stop: `alias_weights_from_float` because a positive weight reaches
`2^64` as the shift grows, `choose_sorted` after `k` steps, `uniform_fine` at the cap
(17 words for `f64`), and `uniform_below` after `BELOW_ROUND_LIMIT` words. The shift loop of
`alias_weights_from_float` has no explicit iteration limit; it depends on the check of line 352.
