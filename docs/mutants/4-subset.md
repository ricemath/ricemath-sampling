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
