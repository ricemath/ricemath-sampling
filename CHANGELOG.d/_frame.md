# Release notes

This file lists what is new for a user of `ricemath-sampling`, one release at a time.

## Rust (unreleased)

<!-- parts -->
- Repository basics: `tools/check_basics.py` checks files, versions, workflows, links and words in the gate; releases make a parts list (SBOM) and a build proof; the C archives hold a pkg-config file.
- Pages for Kotlin, PHP, Swift and Visual Basic say that each package is in preparation; the Languages line links to them.
- C library: the shared library now names itself (`libricemath_sampling_capi.so`, or `@rpath/libricemath_sampling_capi.dylib` on macOS), so a program still starts when the library is moved out of the build folder.
- Python: every public name of `pyrmathsampling` has a complete type (`py.typed`); the gate runs `pyright --verifytypes` and fails below 100 percent. No behaviour changed.
- Platform CI: the Alpine and native jobs read the `.crate` file from `CARGO_TARGET_DIR/package` and fail unless there is exactly one; Windows converts the runner path with `cygpath -u` before `tar`.
- New function `von_mises` in the Rust crate (`directional` module): random directions on a circle from the von Mises distribution, for `f32` and `f64`.
- `von_mises` is in Go, Ada, WebAssembly and JavaScript and the Excel add-in (`SAMPLING.VON_MISES`).
- `von_mises` is in the C library and in the C#, Java, Python, Perl, MATLAB and Octave, R, Fortran, COBOL and Excel XLL bindings.

## Unreleased

- The gate and the platform run test the crate package as a user gets it: it is unpacked in an empty folder and `cargo test` runs there. Tests that read files outside the package are not in the package. Alpine and the cross images install no python3; `capi/tests/release_ci_python.rs` checks it.
- Platform CI: the native, musl and emulated jobs run all tests of the C package (`cargo test -p ricemath-sampling-capi`, `cross test` on the emulated targets). The exception list of `release-ci.yml` is empty; `capi/tests/release_ci_package.rs` fails when a `capi/tests/*.rs` file is in neither place. The C smoke build uses `--target-dir target`, so it finds the library when `CARGO_TARGET_DIR` is set. This run could not start the workflow (no network).
- The gate workflow runs for pushes to `main`, `dev-*` and `release/**` branches, for tags and for pull requests, not for each `task/...` branch push.
- The powerpc64le tests run on the registered emulator (QEMU 8 or later, checked by the workflow step), not the QEMU 5.1.0 of the cross image, as s390x already does.

- The gate prints the findings of gnatcheck (file, line and rule text) when the Ada rule check fails, and no longer prints findings of an earlier run.
- The crate package includes the folder `benches/`, so a build from the package finds each `[[bench]]` file.
- Python: a source package and wheels for free-threaded Python 3.14t are built in the wheels workflow (not on PyPI yet).
- C archives for Windows on ARM64 and for x86-64-v3 and x86-64-v4 (Linux and Windows); the normal archives stay baseline.
- Fortran has a user page, and the gate runs its tests. COBOL calls `cholesky_lower`, `alias_weights_from_float` and `alias_build_float`, `unit_sphere`, `unit_ball`, `dirichlet` and `multinomial`.

- Python tests: the mypy stub test runs the `mypy` program when it is on the path, and `python -m mypy` when only the module is installed; it is skipped when neither exists.

## Ada (unreleased)

- New in the Ada package `Ricemath_Sampling.Normal`: `Cholesky_Lower`, `Multivariate_Normal`, `Unit_Sphere` and `Unit_Ball`, with the same results as the Rust crate.

## C# 0.1.2 (2026-12-23)

- First release of the C# and .NET package `RiceMath.Sampling`, with a page for C#, F# and Visual Basic users.
- The NuGet package has the C library for Linux, macOS and Windows (x64), and Linux and macOS (arm64). It needs no other install.

## Rust 0.1.2 and Python 0.1.2 (2026-12-14)

- Optional `simd` feature: AVX2 batch kernels use runtime detection with `std`. ARM64 builds use NEON, also without `std`. Other builds use scalar kernels. Each lane keeps the scalar bits.
- New in the Rust library: the batch functions `uniform_open_batch` and `stratified_batch`, and `batch_kernel`. Each lane has the same bits as the single function.

## JavaScript and TypeScript 0.1.1 (2026-12-12)

- First release of the npm package `@ricemath/sampling`.
- It runs the samplers of the library in a browser or in Node, as a WebAssembly module with a JavaScript wrapper.
- Install it with `npm install @ricemath/sampling`. See [the page for JavaScript](wasm/js/README.md).

## Python 0.1.1 (2026-12-10)

- First release of the PyPI package `pyrmathsampling`.
- It gives Python programs the samplers of the library, with checked inputs and the same results as the Rust crate.
- Install it with `pip install pyrmathsampling`. See [the page for Python](python/README.md).

## Rust 0.1.1 (2026-12-09)

- Update of the crate `ricemath-sampling` on crates.io. The functions of 0.1.0 stay the same.

## Rust 0.1.0 (2026-12-08)

First release of the crate `ricemath-sampling` on crates.io.

- Exact uniform numbers and permutations: `uniform_open`, `uniform_fine`, `uniform_below`, `shuffle`.
- Waiting times, lifetimes and heavy tails, with exact far tails: `exponential`, `weibull`, `gumbel`, `logistic`, `cauchy`, `pareto`.
- Bell-curve numbers: `standard_normal`, `normal`, `normal_tail`.
- Gamma family: `gamma`, `beta`, `chi_squared`, `student_t`.
- Exact trials and counts: `bernoulli`, `bernoulli_ratio`, `geometric`.
- Weighted choice with whole-number weights: `alias_build`, `alias_sample`.
- Random subsets and streams: `choose_sorted`, `reservoir_offer`, `weighted_reservoir_offer`.
- Evenly spread points: `stratified`, `latin_hypercube`.
- All 27 functions are at the crate root and in their modules.
- You give the random source. The library checks each input and reports a clear error.
- It does not allocate memory, has no `unsafe` code, works with `no_std`, and uses only `libm`.
- The [validation report](docs/validation-report.json) lists the checks of the results against independent methods.

## Not in a package registry

These parts are in this repository. You build them from a checkout.

- Go: `go get` does not work yet. See [the page for Go](go/README.md).
- C library, Perl, MATLAB and Octave, and Excel: see [the C page](docs/c-api.md), [Perl](docs/perl.md), [MATLAB and Octave](docs/matlab.md) and [Excel](docs/excel.md).
