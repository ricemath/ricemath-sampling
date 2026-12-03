I will trace the uniform oracle replay failure and identify the exact failing input.
I will add a focused regression and make the smallest authorized correction.
I will regenerate fixtures only through the oracle generator if needed, then check their manifest.
I will run the focused tests and the declared project gate, and record the outcome here.
The panic comes from dseeds expanding the large SplitMix64 seed beyond u64, while Python silently masks its state; there is no floating-point error to measure. I will retain the nine failing seeds as explicit oracle cases and canonicalize their labels.
The focused regression currently fails as expected (3 original rows versus 12 required). The generator cannot yet run because this Python lacks mpmath; I am checking locally cached dependencies without network access.
System Python and the normal package caches lack mpmath/scipy. I am checking existing local environments; no packages have been downloaded and no fixture values have been typed.
No local scipy installation is available. I will regenerate only the affected SplitMix64 rows by executing the actual oracle definitions with standard-library AST loading; all other fixture rows and their original provenance headers will stay byte-identical. The full documented generator command was attempted and fails on missing mpmath.
All eight uniform tests pass in 0.08 seconds, and check_fixtures passes. Nine oracle-generated integer rows were added; the three original SplitMix64 rows match exactly, and density-10 expansion now yields only u64 seeds. I am running the full gate.
The gate has passed lint checks and is running the test suites. I also made the generator replay accept additional dense rows while requiring all twelve committed cases, so its count assertion will not fail on the density-10 fixture set.
A separate Rust replay using the unchanged tests/common/rng.rs has now checked all 120 density-10 SplitMix64 rows against the oracle, with exact integer equality. This exercises the formerly failing seed parser on dense generated variants without replacing committed fixtures.
The first gate run passed all core tests but found the C replay's expected integer row count still at 493; the nine new regressions make it 502. I updated only that expected count and will rerun the focused C test and full gate.
The oracle manifest() function regenerated MANIFEST successfully, and its check remains green. Sampler implementations, tolerances, floating fixtures, table values, and the shared Rust RNG helper were not changed.
