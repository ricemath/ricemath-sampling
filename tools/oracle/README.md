# tools/oracle

Python tools that make the fixtures and the ziggurat table. They need mpmath, numpy and scipy (the system
Python of the seed machine has them: mpmath 1.3.0, numpy 2.3.5, scipy 1.16.3). The gate does not run them;
it checks their output with `tools/check_fixtures.py`.

| File | Job |
|---|---|
| `methods.py` | SplitMix64 (the random source of the fixtures, also in `tests/common/rng.rs`), the seed maker (the inverse of the SplitMix64 output mix), and every sampling method of the crate in three arithmetics: mpmath at 60 digits with exact decisions (route O), and numpy float64 and float32 (the mirror: route X, the decision check and the tolerance factors). The integer methods (Lemire, shuffle, alias table, Floyd, reservoir, Bernoulli words) in Python integers. |
| `tables.py` | The 256-layer ziggurat table of the normal distribution: the tail point `r` by bisection at 60 digits, the layers, and the text of `src/tables.rs`. |
| `gen_fixtures.py` | The cases, the made seeds, the input error rows, the scales, the tolerance factors and route S (distribution-function roots, table areas, exact alias probabilities, enumeration of draws, distribution tests). Writes `values.tsv`, `values_f32.tsv`, `integers.tsv`, `src/tables.rs` and `MANIFEST`. It stops when route S fails or a row cannot be computed. |

Run from the repository root (about 15 seconds):

```
nice -n 10 python3 -I tools/oracle/gen_fixtures.py --date YYYY-MM-DD
python3 -I tools/check_fixtures.py
```

Option `--density K` (integer, default 1) makes K times the points of every grid and of every sampled
row count, and keeps today's points as a subset. For K above 1 the option `--out DIR` is required: the dense fixtures and a `MANIFEST` go to DIR, never to `tests/fixtures/`, and `src/tables.rs` stays as it is.

A change of a file of this directory changes its sha256 in `MANIFEST`, so the gate fails until the
generator is run again. Function rows do not run it and do not edit this directory.
