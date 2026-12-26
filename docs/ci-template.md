# CI template

This repository holds its own full workflow files. No workflow calls a workflow of another repository.
The files use the template at commit `15fc77b485c44db343662499f8178473234f911f`.
The source copies are in `docs/sources/ci-template/`.

## Values to change

Each file has one `env` block at the top. Change only these values for another library.

| Name | Value | Files |
| --- | --- | --- |
| `LIB_CRATE` | `ricemath-sampling` | `release-ci.yml` |
| `LIB_CAPI_PACKAGE` | `ricemath-sampling-capi` | all three |
| `LIB_CAPI_FILE` | `ricemath_sampling_capi` | `release-ci.yml`, `c-release.yml` |
| `LIB_HEADER` | `ricemath_sampling.h` | `c-release.yml` |
| `LIB_WASM_PACKAGE` | `ricemath-sampling-wasm` | `release-ci.yml`, `wheels.yml` |
| `LIB_PYTHON_PACKAGE` | `pyrmathsampling` | `release-ci.yml`, `wheels.yml` |
| `LIB_REPLAY_EXAMPLE` | `fixture_results` | `release-ci.yml`, `wheels.yml` |

The `publish` job of `wheels.yml` has fixed text, because PyPI and `tools/gate.sh` check it.
Change its package name and URL by hand.

## Layers a library may lack

- No C library: delete `c-release.yml` and the C steps of `release-ci.yml`.
- No wasm crate: remove `LIB_WASM_PACKAGE` and the replay steps that use it in `wheels.yml`.
- No Python package: delete `wheels.yml`.

## Fixed rules

- Pin each action to a full commit id.
- Do not use `-march=native` or `target-cpu=native`.
- Do not use `macos-13` or `macos-14`.
- Line ends stay LF: the `GIT_CONFIG_*` values in `env` set `core.autocrlf` and `core.eol` before the checkout.

## s390x and powerpc64le runners

The s390x and powerpc64le tables of `.github/cross.toml` set `runner = "native"`. The QEMU 5.1.0 of the cross image computes some f32 operations of optimized code wrongly (for s390x and, for NaN and infinity, for powerpc64le), so the test programs run through the QEMU handlers registered on the runner (QEMU 8 or later, checked by a step before `cross test` for both targets).

## crates.io

`release.yml` publishes the crate by trusted publishing. It uses no stored token.
The job `check` runs the tests and a package check. The job `publish-crate` runs only for a pushed `v*` tag.

Values to change in the `env` block of `release.yml`:

- `LIB_CRATE_INDEX_PATH`: the crates.io index path of the crate, for example `ri/ce/ricemath-sampling`.
- `LIB_TOOLCHAIN`: the pinned Rust toolchain.

Steps the owner does by hand:

1. Create the GitHub environment `crates-io` in the repository settings.
2. On crates.io, open the crate settings, then Trusted Publishing. Add this repository, the workflow file `release.yml` and the environment `crates-io`.
3. Push one `v*` tag. The publish runs without the token.
4. After that run works, delete the repository secret `CARGO_REGISTRY_TOKEN`.

## Programs the tests start

Each test below starts a program. The job that runs it must have the program.

| Test | Program | Jobs with the program |
| --- | --- | --- |
| `tests/bibliography/main.rs` | `python3` | `musl` (apk line), `emulated` (`.github/cross.toml`), `native` (runner has Python) |
| `tests/sverif.rs` (skips without python3) | `python3` | `musl`, `emulated`, `native` |
| `tests/stratified_grid.rs` (skips without cc) | `cc`, `rustc` | `musl` (build-base), `emulated` (cross image), `native` |
| `tests/sverif.rs` (runs the crate build, line 2622) | `cargo` | `musl`, `emulated`, `native` (Rust toolchain in every job) |
| `tests/tool_present/mod.rs` (probe only) | the program named by the caller | as above |

`cc` is needed only by `stratified_grid.rs`. Test `every_emulated_target_has_python_table` in `capi/tests/release_ci_python.rs` checks the `cross.toml` tables.
