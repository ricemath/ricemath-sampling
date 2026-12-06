Mutants not caught before this row: 5; killed by this row: 4; listed as equivalent: 1.

| Location | Mutation | Reason |
| --- | --- | --- |
| src/subset.rs `reservoir_offer`, `if j < k` | `<` to `<=` | The draw `j == k` selects slot `k`, and `items.get_mut(k)` is `None` because the slice length is `k`, so nothing is written. |

Killed mutants and their tests (all in `tests/mutants_2_stratified_weighted_reservoir.rs`):

- `latin_hypercube_centered` `||` to `&&`: `latin_hypercube_centered_rejects_empty_out` (empty `out` is a multiple of `n` but shorter than `n`).
- `jittered_grid` `<` to `<=`: `jittered_grid_cell_count_limit_is_exclusive` (`k^d = 2^32` must give the error `d`).
- `weighted_reservoir_offer` line 91: `weighted_reservoir_tie_for_smallest_key_replaces_first_slot`.
- `weighted_reservoir_offer` line 96: `weighted_reservoir_equal_new_key_does_not_replace`.

Timeout mutant: `src/subset.rs` `choose_sorted`, `j += 1` to `j *= 1`.
The loop `while j < n` has no iteration limit of its own. It stops only because `j` grows by one each pass. With the mutation `j` never changes (for `k > 0`), so the loop never ends. The real code is not changed. The test `choose_sorted_stops_after_k_steps` uses a random source that fails after 1000 draws, so this mutant now fails fast instead of timing out.
