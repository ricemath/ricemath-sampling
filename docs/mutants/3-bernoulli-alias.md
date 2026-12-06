Not caught before this row: 16; killed by this row: 5; listed as equivalent: 11.

## Boundary regressions

`tests/mutants_3_bernoulli_alias.rs` uses finite word scripts: an unexpected draw
fails immediately rather than letting a faulty rejection loop hang. All expectations
are exact integer results, rounded zero-proposal identities, result bits or draw counts.
The hexadecimal words and parameter bits are boundary inputs, not fixture values.

| Location | Mutation | Test and observable outcome |
|---|---|---|
| `src/bernoulli.rs:64`, `poisson` | `<` to `<=` | `poisson_equal_gamma_split_uses_binomial_branch`: when the shape-15 gamma split equals the mean, the binomial branch returns 14 rather than 15, using three words. |
| `src/gamma.rs:54`, `unit_gamma` | `>` to `>=` | `gamma_zero_proposal_draws_no_acceptance_uniform`: a zero proposal skips the acceptance uniform, so the following zero normal proposal completes the sample in four words. |
| `src/gamma.rs:58`, `unit_gamma` | `<` to `<=` | `gamma_equal_log_acceptance_threshold_rejects`: equality at the binary32 log threshold is rejected, so the following proposal determines the result after six words. |
| `src/normal.rs:110`, `standard_normal` | `<` to `<=` | `normal_zero_at_top_layer_rejects_equal_wedge_height`: the top layer has zero next-edge width, so a zero proposal still draws a wedge uniform. |
| `src/normal.rs:121`, `standard_normal` | `<` to `<=` | `normal_zero_at_top_layer_rejects_equal_wedge_height`: the wedge height rounds to one, equal to the density at zero, so a third word is drawn. |

Given each boundary script, when its sampler runs, then the named test checks the
result and draw count above; changing the named comparison must fail that test.
`replay_normal_boundary_reference_rows` also replays the existing binary32 normal
fixtures through `tests/common/` (routes O and X).

## Equivalent mutants

Locations refer to the current source; `split` in `src/float.rs` moved from line 155
to line 184 since the original mutation run. Four entries describe the four separate
mutations in the unreachable hypergeometric branch.

| Location | Mutation | Checkable reason |
|---|---|---|
| `src/alias.rs:127`, `pair`, column 44 | `counts.large > 0` to `>= 0` | The remaining columns have total mass equal to their count times `total`, so they cannot all be small when `counts.small > 0`; thus `counts.large` is already positive. |
| `src/alias.rs:388`, `alias_weights_from_float`, column 37 | `bits > 0` to `>= 0` | This branch has negative `power`, making `bits` positive, and even at zero the mask would be zero. |
| `src/bernoulli.rs:217`, `bernoulli` | `<` to `<=` | The comparison is reached only inside `word != digits`, which excludes equality. |
| `src/bernoulli.rs:378`, `hypergeometric` | `+=` to `*=` | The branch is unreachable because `marked <= population / 2` while every executed iteration has `remaining > population / 2`. |
| `src/bernoulli.rs:378`, `hypergeometric` | `+=` to `-=` | The branch is unreachable because `marked <= population / 2` while every executed iteration has `remaining > population / 2`. |
| `src/bernoulli.rs:378`, `hypergeometric` | `-` to `+` | The branch is unreachable because `marked <= population / 2` while every executed iteration has `remaining > population / 2`. |
| `src/bernoulli.rs:378`, `hypergeometric` | `-` to `/` | The branch is unreachable because `marked <= population / 2` while every executed iteration has `remaining > population / 2`. |
| `src/bernoulli.rs:440`, `multinomial` | `\|\|` to `&&` | If just one skip condition holds, the added `binomial` call receives either zero trials or zero probability and returns zero without drawing, producing the same output. |
| `src/float.rs:184`, `split` | `\|` to `^` | The mask bounds `frac` below `2^m`, so it has no bit in common with the inserted bit `1 << m`. |
| `src/uniform.rs:144`, `uniform_fine` | `\|` to `^` | The right shift leaves `t` with at most `m - 1` bits, disjoint from `1 << (m - 1)`. |
| `src/uniform.rs:198`, `uniform_below` | `<` to `<=` | At the additional case `lo == n`, the rejection threshold is strictly below `n`, so the loop draws no word and returns the same `hi`. |

For hypergeometric, `count <= population / 2`, and the final executed iteration
starts with `remaining = population - count + 1`; reducing `marked` only strengthens
the inequality. For multinomial, a zero current weight with positive trials has a
positive suffix sum, since no preceding positive weight could leave trials after
exhausting all positive suffix mass (`p == 1` consumes all remaining trials).

## Timeout analysis (all seven original mutations)

These are properties of the mutated loops; production code is unchanged.

| Location | Mutation | Does an iteration limit stop it? |
|---|---|---|
| `src/alias.rs:349`, `alias_weights_from_float` | `>` to `>=` | No: all-zero weights pass validation and the sum stays zero in the unbounded shift loop at line 353. |
| `src/alias.rs:358`, `alias_weights_from_float` | `==` to `!=` | No: nonzero significands contribute zero, so the unbounded shift loop never reaches its sum threshold. |
| `src/alias.rs:358`, `alias_weights_from_float` | `<` to `>` | No: positive powers contribute zero, so the unbounded shift loop can never accumulate the overflow threshold. |
| `src/alias.rs:374`, `alias_weights_from_float` | `+=` to `*=` | No: multiplying the initially negative shift by one never increases it, leaving the unbounded loop below its threshold. |
| `src/alias.rs:374`, `alias_weights_from_float` | `+=` to `-=` | No: decreasing the shift prevents progress to the threshold in the unbounded loop (eventual integer overflow is not an iteration limit). |
| `src/uniform.rs:137`, `uniform_fine` | `+=` to `*=` | No: an all-zero source leaves `zeros` at zero, disabling the cap check and allowing unlimited draws. |
| `src/uniform.rs:208`, `uniform_below` | `+=` to `*=` | No: repeated rejected words leave `rounds` at one, disabling the 64-word limit. |

The real alias conversion has no explicit iteration limit; its finite, nonnegative,
positive-sum input checks and increasing shift ensure termination. The real uniform
loops terminate at the exponent cap and 64 words respectively. No defect in the
unmutated production code was found.

## Validation

The initial six-file cargo-mutants 27.1.0 scan found 844 candidates and passed its
unmutated baseline; it was interrupted to keep verification within the session
budget. The follow-up scan selects the 16 original survivors and seven timeout
mutations by current location, using two workers and a 30-second test timeout (the five-second baseline
was too short under concurrent validation).
This is targeted verification, not a completed exhaustive six-file rescan.

An exploratory filter also selected `src/alias.rs:127:44` replacements of `>`
with `<` and `==`; these were MISSED when only the new boundary suite ran,
because that suite does not construct alias tables. They are outside the original
16 survivors and are not claimed equivalent; the final verification includes the
existing alias and previous mutation suites and restricts the filter to the
requested mutations.

The completed targeted run reports: **23 tested, 11 MISSED, 5 caught, 7 TIMEOUT**
(exit 3, as expected for surviving/equivalent mutants). Its 11 MISSED mutations
are exactly the 11 entries in the equivalence table; its seven TIMEOUT mutations
are exactly the seven entries in the timeout table. The five caught mutations
are the five boundary comparisons above. The unmutated baseline passed.

`cargo test --offline --locked -j 2` passed, including 47 doctests; the five new
tests passed together in 0.10 seconds or less. Focused Clippy with warnings denied
also passed. No `src/` line was edited.

The full `tools/gate.sh` run passed all checks through the XLL cross build and
analyzers, but its final Wine UDF harness could not start:
`wineserver: mkdir /run/user/1000/wine/server-fc02-140f006f: Read-only file system`.
A full rerun with a writable `XDG_RUNTIME_DIR` was interrupted after a direct
harness retry confirmed the same failure; setting a writable `TMPDIR` also did
not redirect Wine. Thus **GATE GREEN was not reached** in this environment.
No gate check was removed or weakened, and no XLL source was changed.
