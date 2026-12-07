# Release 0.1.0: owner checklist

Release 0.1 is ready for the owner. Nothing is published. This dry run keeps
`publish = false`; no publish command or tag is made by the release row.

## First publish

1. Review the package contents and open points below, then remove `publish = false`
   from `Cargo.toml` when ready to publish the name.
2. Run `nice -n 10 tools/gate.sh`; require exit status 0 and the final line `GATE GREEN`.
3. Run `cargo package --offline --locked --list` from the clean release checkout.
   Review the list again if any package inclusion rules changed.
4. Run `cargo publish --dry-run` and inspect its result.
5. Run `cargo publish` for the first release.
6. Tag the published release commit `v0.1.0`.

## Package contents observed in this dry run

Command: `cargo package --offline --locked --list --allow-dirty`.
The command exits 0. The file list below includes `tests/fixtures/` and `tools/`.
The task estimates fixtures at about 0.2 MB; their measured size here is 302,863
bytes (about 0.30 MB). The owner decides whether to retain them in the package.
The list also includes the required worker notes; review their inclusion before publishing.
Cargo supplies `.cargo_vcs_info.json`, normalizes `Cargo.toml`, and preserves the
original manifest as `Cargo.toml.orig`.

- `.cargo/config.toml`
- `.cargo_vcs_info.json`
- `.gitignore`
- `AGENTS.md`
- `CHANGELOG.md`
- `CITATION.cff`
- `CLAUDE.md`
- `Cargo.lock`
- `Cargo.toml`
- `Cargo.toml.orig`
- `LICENSE-APACHE`
- `LICENSE-MIT`
- `NOTICE`
- `PLAN.md`
- `PROVENANCE.md`
- `README.md`
- `deny.toml`
- `docs/release-checklist-0.1.md`
- `docs/validation-report.json`
- `docs/worker-notes/demand-99ffaa99365d4d5ea15f015fd7820c1d.md`
- `rust-toolchain.toml`
- `spec/alias.yaml`
- `spec/bernoulli.yaml`
- `spec/gamma.yaml`
- `spec/inversion.yaml`
- `spec/normal.yaml`
- `spec/stratified.yaml`
- `spec/subset.yaml`
- `spec/uniform.yaml`
- `spec/uniform_integers.yaml`
- `spec/weighted_reservoir.yaml`
- `src/alias.rs`
- `src/bernoulli.rs`
- `src/error.rs`
- `src/float.rs`
- `src/gamma.rs`
- `src/inversion.rs`
- `src/lib.rs`
- `src/normal.rs`
- `src/stratified.rs`
- `src/subset.rs`
- `src/tables.rs`
- `src/uniform.rs`
- `src/weighted_reservoir.rs`
- `tests/alias.rs`
- `tests/bernoulli.rs`
- `tests/common/ints.rs`
- `tests/common/mod.rs`
- `tests/common/rng.rs`
- `tests/fixtures/MANIFEST`
- `tests/fixtures/integers.tsv`
- `tests/fixtures/values.tsv`
- `tests/fixtures/values_f32.tsv`
- `tests/gamma.rs`
- `tests/inversion.rs`
- `tests/normal.rs`
- `tests/replay_guard.rs`
- `tests/stratified.rs`
- `tests/subset.rs`
- `tests/uniform.rs`
- `tests/validation_report.rs`
- `tests/weighted_reservoir.rs`
- `tools/check_fixtures.py`
- `tools/check_specs.py`
- `tools/gate.sh`
- `tools/lint/baseline.txt`
- `tools/lint/check_lints.py`
- `tools/lint/clang-tidy.yaml`
- `tools/lint/clippy.toml`
- `tools/lint/ruff-baseline.toml`
- `tools/lint/ruff.toml`
- `tools/lint/tsconfig.lint.json`
- `tools/oracle/README.md`
- `tools/oracle/gen_fixtures.py`
- `tools/oracle/methods.py`
- `tools/oracle/tables.py`

## Open points from PLAN.md

- The seed's missing stub implementations are complete; all 27 functions have tests
  and the committed validation report. This is no longer an open point.
- Route S for rejection samplers is statistical (4000 samples), not proof of every
  value; route O replays individual values.
- No comparison with published tables has been made; source papers were not read.
- The gate passes host tests without default features and the microcontroller build
  for `thumbv7em-none-eabihf` in this dry run. Future runs skip that build if the
  target is not installed; the broader platform matrix remains open.
- MSRV 1.85 is declared and checked by clippy's `incompatible_msrv` lint, but a build
  with the 1.85 toolchain has not been performed.
- No CI workflow exists; adding one remains an owner step.
- Speed is not measured. The platform matrix and language bindings remain later work.

## Seed decisions the owner can change

PLAN.md identifies these nine seed decisions as changeable by the owner. This
release preserves them; changes require their own work and validation.

1. The caller supplies the random source; the crate has no built-in generator.
2. Tail samplers use `uniform_fine`; bounded wedge tests and strata use `uniform_open`.
3. Inversion draws a side bit and `uniform_fine / 2`, using `ln_1p` for the lower side.
4. Rejection limits are 64 words for `uniform_below` and 1000 normal/gamma rounds,
   followed by `NoConvergence`.
5. The ziggurat uses 256 generated layers stored as f64 bits and rounded for f32;
   tail and gamma acceptance tests use `uniform_fine`.
6. Alias weights are integers with a sum below `2^64`; float weights are later work.
7. Poisson, binomial and hypergeometric samplers follow 0.1, using gamma/beta methods
   and a longer oracle.
8. The weighted reservoir uses an `O(k)` scan for the smallest key, with no heap.
9. Nonfinite samples give `NoValue`; results below the smallest normal value are
   returned as rounded, including underflow.

## crates.io package

Gate step `crates.io package: file list and size` (output on 2026-12-07):

    crates.io package: 70 files, archive 375068 bytes

Extra paths of the `include` list of `Cargo.toml` (the tuple `EXTRA` of the gate step): none.

Files left out of the package with a `"!/tests/<file>.rs"` entry of `include` (owner answer
2026-12-07: the package holds the tests of the crate's functions, not the tests of the
repository):

- `tests/doc_examples.rs`: reads `docs/guide/` and checks the links of the guide and the
  README to `docs/*.md` and `spec/*.yaml`.
- `tests/stratified_grid.rs`: reads `capi/include/ricemath_sampling.h`, a file of the nested
  package `capi` that cargo does not pack.
- `tests/sverif.rs`: reads `PLAN.md`, `wasm/js/` and the Go, Perl and Python folders.
- `tests/validation_report.rs`: compares the report with the committed
  `docs/validation-report.json`.

Trusted publishing, owner steps after the first publish by hand:

1. crates.io, crate `ricemath-sampling`, Settings, Trusted Publishing: add GitHub repository
   `ricemath/ricemath-sampling-rust`, workflow `release.yml`, environment `crates-io`.
2. GitHub, repository settings, Environments: add the environment `crates-io` with required
   reviewers.
3. Push a tag `v<version>` equal to the version of `Cargo.toml`. The workflow publishes nothing
   for a version that is already on crates.io.

Proof (run once, not a gate step):

- `cargo package --allow-dirty --offline`, last line:
  ``Finished `dev` profile [unoptimized + debuginfo] target(s) in 1m 18s``
- `cargo test --offline` in a copy of `package/ricemath-sampling-0.1.0/` outside the
  repository, last line: `all doctests ran in 1.29s; merged doctests compilation took 1.08s`
  (every test target passed).
