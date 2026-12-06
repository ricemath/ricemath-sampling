Previously uncaught: 1; killed by this row: 0; equivalent: 1.

| Location | Mutation | Reason |
|---|---|---|
| `src/subset.rs:154`, `reservoir_offer` | `j < k` to `j <= k` | The only added case is `j == k == items.len()`, where `items.get_mut(j)` returns `None`, so the items, draw count, result and increment of `seen` are unchanged. |

The boundary test `reservoir_full_boundary_replaces_only_valid_slots` in
`tests/mutants_4_subset.rs` covers the last valid index, the first invalid index
and an index above it, including unchanged reservoir contents and the draw count.
The equivalent mutant must remain uncaught.

## Timeout mutant

| Location | Mutation | Iteration limit |
|---|---|---|
| `src/subset.rs:93`, `choose_sorted` | `j += 1` to `j *= 1` | The outer `while j < n` has no independent iteration limit; multiplying by one leaves `j` fixed, and the per-draw rejection limit in `uniform_below` does not bound successful draws. |

`choose_sorted_single_slot_finishes_after_one_draw` uses one scripted word for
`n = 2`, `k = 1`: the correct result is exactly `[1]`, and a second draw fails
immediately if the mutation prevents progress.
`replay_subset_reference_rows` also uses finite scripts to bound fixture replay.
Production code is unchanged; the unbounded loop is introduced by the mutation.

## Validation

With cargo-mutants 27.1.0, the full subset run tests 49 mutants: 44 caught,
3 unviable, the equivalent comparison above missed, and the loop-progress
mutation above timed out (107-second test limit).
A focused run using `--re ':93:|:154:' --caught -- --test mutants_4_subset`
tests five variants: four caught and only the equivalent comparison missed;
the `+=` to `*=` mutation fails in 0 seconds of test execution.
The full run can time out in an earlier integration test before reaching the
finite-script regression; that regression bounds its own draws only.
All four regression tests pass in 0.00 seconds with the original code.

The gate passes through the XLL cross build, but its Wine harness cannot start:
`wineserver` cannot create its server directory under read-only `/run/user/1000`.
Setting or unsetting `XDG_RUNTIME_DIR`, including a writable directory under
`target/`, does not change that failure; the gate has not reached `GATE GREEN`.

A second full mutation run gives the same counts (149-second test limit).
A second gate run stops on the existing Python thread replay timing assertion:
all result comparisons pass, but elapsed time is 48.8 seconds against a
20-second limit while mutation validation is also running.
The Python thread test passes alone in 14.11 seconds with the same native
reference stream. A final focused subset run passes all four tests in 0.00
seconds; formatting and diff whitespace checks also pass.
