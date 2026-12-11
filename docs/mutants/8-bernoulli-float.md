13 mutants were not caught before this row; this row kills 1 (reservoir_offer) by test and lists 12 as equivalent (cargo-mutants was not re-run here, so these counts come from reading the code).

# Equivalent mutants

| Location | Mutation | Reason |
|---|---|---|
| src/alias.rs `pair`, `while counts.small > 0 && counts.large > 0` | `large > 0` to `>= 0` | Exact integer mass is conserved, so the last small index cannot remain when no large index is left. |
| src/alias.rs `alias_weights_from_float`, `bits > 0 && (sig & ((1 << bits) - 1)) != 0` | `bits > 0` to `>= 0` | Here `power < 0`, so `bits >= 1`; for `bits == 0` the mask would be 0 anyway. |
| src/bernoulli.rs `bernoulli`, `return Ok(word < digits)` | `<` to `<=` | The line is reached only when `word != digits`, so `<` and `<=` give the same value. |
| src/bernoulli.rs `hypergeometric`, `hits += count - index` (3 mutants: `+=` to `*=`, `+=` to `-=`, `-` to `+`, `-` to `/` count as 4) | all four | `marked` is at most `population / 2` and `index < count <= population / 2`, so `remaining > marked` and the `marked == remaining` branch never runs. |
| src/float.rs `f32_from_f64`, `0x7f80_0000 \| payload` | `\|` to `^` | `payload` is below 2^23, and `0x7f80_0000` has no bit below 2^23. |
| src/float.rs `f32_from_f64`, `fraction \| (1 << 52)` (normal range) | `\|` to `^` | `fraction` is below 2^52, so bit 52 is never set in it. |
| src/float.rs `f32_from_f64`, `fraction \| (1 << 52)` (subnormal range) | `\|` to `^` | Same fact: `fraction` is below 2^52. |
| src/float.rs `f32_from_f64`, `sign \| magnitude` | `\|` to `^` | `sign` is bit 31 only and `magnitude` is at most `0x7f80_0000`. |
| src/float.rs `split`, `frac \| (1 << m)` | `\|` to `^` | `frac` is masked to `m` bits, so bit `m` is never set in it. |

The table covers 12 mutants (the hypergeometric line has 4); the killed one is `reservoir_offer` `*seen < k` to `<=`, tested in `tests/mutants_8_bernoulli_float.rs`.

# TIMEOUT mutants (src/alias.rs `alias_weights_from_float`)

The search `loop { ... shift += 1 }` has no iteration limit. It stops only because a positive weight makes `sum` reach 2^64 when `shift` grows.

- line 352 `>` to `>=` (`*weight > ZERO`): at a zero weight the check passes, then the loop below has no positive term and never ends.
- line 361 `==` to `!=` and `<` to `>`: terms of zero weights or the wrong sign of `power` stay 0 or huge; the loop can run with no end.
- line 377 `+=` to `*=` or `-=`: `shift` stays at -2200 or falls, so `sum` never reaches 2^64; the loop runs with no limit.

Location for the owner: the `loop` of `alias_weights_from_float` in src/alias.rs has no explicit bound. Not changed in this row.
