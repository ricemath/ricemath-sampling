# Changelog

## Unreleased

- Python package `python/ricemath_sampling` via ctypes, fixture replay, thread checks and a checked example in `docs/python.md` (not published, no wheel).
- C library `capi/` (static and shared library, generated header `capi/include/ricemath_sampling.h`, every sampler in f64 and f32 with a caller random source and an optional error detail struct, not published).
- WebAssembly module `wasm/` with the JavaScript wrapper `wasm/js/sampling.js`, `docs/wasm.md` and a Node example checked by the gate (not published).

## 0.1.0 (not yet published)

- Exact uniforms and permutations: `uniform_open`, `uniform_fine`, `uniform_below`, `shuffle`.
- Two-sided deep-tail inversion: `exponential`, `weibull`, `gumbel`, `logistic`, `cauchy`, `pareto`.
- Normal samples: `standard_normal`, `normal`, `normal_tail`, with a generated 256-layer ziggurat table.
- Gamma family: `gamma`, `beta`, `chi_squared`, `student_t`.
- Exact trials and geometric samples: `bernoulli`, `bernoulli_ratio`, `geometric`.
- Integer-weight alias tables: `alias_build`, `alias_sample`.
- Subsets and reservoirs: `choose_sorted`, `reservoir_offer`, `weighted_reservoir_offer`.
- Stratified designs: `stratified`, `latin_hypercube`.
- All 27 functions are available at the crate root and through their modules.
- Caller-provided `RandomSource`, sealed `Float` for f32/f64, checked inputs and `Error`;
  no allocation, no unsafe code, `no_std` support, and `libm` as the only dependency.
- Specs and generated fixtures validate replay against route O (mpmath/Python integers),
  route X (scipy/numpy where applicable), independent method checks, and properties.
  [Validation report](docs/validation-report.json) records row counts, errors and measured agreement.
- Offline gate checks fixtures, specs, lint standard v1, tests, docs and available no_std targets.
- Release metadata and the [owner checklist](docs/release-checklist-0.1.md) prepare the first publish;
  `publish = false` remains set. Nothing has been published.
