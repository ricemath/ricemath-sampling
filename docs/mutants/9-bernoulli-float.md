Not caught before this row: 15; killed by this row: 0; listed as equivalent: 15.

The 15 supplied MISSED mutations are equivalent under the callers' invariants below.
`tests/mutants_9_bernoulli_float.rs` exercises the observable boundary behavior with exact
binary values, finite word scripts, draw counts and the existing independent O/X fixtures;
these witnesses are not claimed to distinguish equivalent code.
Locations refer to the supplied source revision (production code is unchanged).

| Location | Mutation | Reason |
|---|---|---|
| `src/alias.rs:127`, `pair` | `counts.large > 0` to `>= 0` | Remaining columns have average mass `total`, while every small column has less than `total`, so a nonempty small stack cannot coexist with an empty large stack. |
| `src/alias.rs:391`, `alias_weights_from_float` | `bits > 0` to `>= 0` | This branch requires negative `power`, making `bits` at least one, so the comparison is true in both versions. |
| `src/bernoulli.rs:233`, `bernoulli` | `word < digits` to `<=` | The enclosing `word != digits` condition excludes equality. |
| `src/bernoulli.rs:394`, `hypergeometric` | `hits += count - index` to `*=` | At index `i < count <= floor(population/2)`, `remaining = population - i > floor(population/2) >= marked`, so the enclosing equality is unreachable. |
| `src/bernoulli.rs:394`, `hypergeometric` | `hits += count - index` to `-=` | The same invariant `remaining > marked` makes the mutated branch unreachable. |
| `src/bernoulli.rs:394`, `hypergeometric` | `count - index` to `count + index` | The same invariant `remaining > marked` makes the mutated expression unreachable. |
| `src/bernoulli.rs:394`, `hypergeometric` | `count - index` to `count / index` | The same invariant `remaining > marked` makes the division unreachable, including at index zero. |
| `src/float.rs:138` column 25, `f32_from_f64` | first bitwise OR to XOR | `payload = fraction >> 29` occupies only bits 0 through 22 and therefore cannot overlap `0x7f80_0000`. |
| `src/float.rs:144`, `f32_from_f64` | bitwise OR to XOR | The masked `fraction` is below `2^52`, so bit 52 is clear before adding the hidden bit. |
| `src/float.rs:149`, `f32_from_f64` | bitwise OR to XOR | The same masked `fraction` is below `2^52`, so bit 52 is clear before adding the hidden bit. |
| `src/float.rs:153`, `f32_from_f64` | bitwise OR to XOR | `sign` occupies only bit 31 and every `magnitude` arm leaves bit 31 clear. |
| `src/float.rs:184`, `split` | bitwise OR to XOR | `frac` is masked to the low `m` bits, disjoint from the hidden bit `1 << m`. |
| `src/subset.rs:154`, `reservoir_offer` | `j < k` to `<=` | For the added case `j == k == items.len()`, `items.get_mut(k)` returns `None`, preserving items, seen and draw count. |
| `src/uniform.rs:150`, `uniform_fine` | bitwise OR to XOR | Shifting the word by `65 - m` leaves only `m - 1` bits in `t`, disjoint from `1 << (m - 1)`. |
| `src/uniform.rs:204`, `uniform_below` | `lo < n` to `<=` | At equality the rejection threshold `2^64 mod n` is strictly below `lo == n`, so the added branch makes no draws and returns the same high product. |

The second OR on line 138 is a different mutation: it combines the quiet bit with a
possibly already quiet payload and is not equivalent; the supplied column 25 identifies
the first OR only. The NaN test checks that the quiet bit is retained.

All float bit arguments apply to the sealed `f32` and `f64` implementations; private
helpers are considered only with inputs their callers can supply.

## Timeout review

These are the eight supplied TIMEOUT mutations; no production loop is changed.
A stopping condition controlled by the mutated variable is not an independent iteration limit.

| Location | Mutation | Does a limit stop the mutated loop? |
|---|---|---|
| `src/alias.rs:352`, `alias_weights_from_float` | positive-weight `>` to `>=` | No: all-zero weights pass validation and the shift-search sum remains zero; the loop has no iteration counter. |
| `src/alias.rs:361`, `alias_weights_from_float` | `sig == 0` to `!=` | No: for `[1.0]` the nonzero significand always contributes zero, so the shift-search loop cannot reach its mass threshold and has no iteration counter. |
| `src/alias.rs:361`, `alias_weights_from_float` | `power < 0` to `>` | No: for `[1.0]` negative powers contribute only its significand and positive powers contribute zero, so the sum stays below the mass threshold and there is no iteration counter. |
| `src/alias.rs:377`, `alias_weights_from_float` | `shift += 1` to `*=` | No: shift stays at -2200 and the loop has no independent iteration counter. |
| `src/alias.rs:377`, `alias_weights_from_float` | `shift += 1` to `-=` | No: shift decreases away from the threshold, with no iteration counter; debug arithmetic eventually panics on overflow rather than converging. |
| `src/subset.rs:93`, `choose_sorted` | `j += 1` to `*=` | No: `j` starts at zero for a full subset and remains zero, defeating the only outer-loop bound `j < n`. |
| `src/uniform.rs:143`, `uniform_fine` | `zeros += 64` to `*=` | No: an all-zero source keeps `zeros` at zero, defeating the cap, and there is no independent word counter. |
| `src/uniform.rs:214`, `uniform_below` | `rounds += 1` to `*=` | No: repeated rejected words keep `rounds` at one, defeating `BELOW_ROUND_LIMIT`, and there is no independent counter. |

The unmutated alias shift search terminates because validation ensures a positive finite
weight; the other unmutated loops advance their bounded counters. This review found no
incorrect result in the production code at the listed sites.

## Validation

The nine new tests pass together in 0.08 seconds (0.01 seconds in the workspace gate run),
and workspace Clippy passes. Two full cargo-mutants 27.1.0 attempts failed their baseline
builds in the full `/tmp` filesystem. Moving scratch space under `target/` let the full
unmutated baseline pass (350 seconds building and 334 seconds testing), but the scan was
interrupted because the full run could not finish within the session budget. A separate
focused scan reported the first OR mutations at `src/float.rs:138:25` and
`src/float.rs:144:50` as MISSED, matching the proofs above; their builds took 324 and
364 seconds respectively. No completed full scan or new TIMEOUT result is claimed.
`NEEDS_INPUT.json` requests the complete structured outcomes for follow-up review.

The gate passed formatting, workspace Clippy, fixture/spec checks, workspace tests and
doctests; the nine new tests also passed in no_std mode. The full gate was interrupted
before completion at the session deadline, so `GATE GREEN` is not claimed and the gate
must be rerun with the requested full mutation scan.
