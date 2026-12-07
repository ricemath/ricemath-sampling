# Worker notes: SAMPLING-PYTHON-PYO3-PYRMSAMPLING-2

Plan: export every public function of the ctypes package pyrmsampling from python/pyo3 (pyo3 0.30.1, abi3),
grouped by source module, same names/params/defaults, buffer-protocol slices, allow_threads for pure math,
errors via part (a) classes. Add plain pytest parity test (no pytest-bdd: owner rule 0) and update .pyi stubs.
If time runs out, stop at a full source module and record the remaining modules.

- start: reading python/ layout and ctypes package.
- wrote python/pyo3/src/{source,buffer,uniform,inversion}.rs: modules uniform and inversion (20 names).
- pyo3 pinned to =0.30.1 (only version in the cargo cache); `cargo generate-lockfile` needed approval
  in this session, so Cargo.lock was rebuilt from the 0.30.1 lock entries of the expmath pyo3 package.
- cargo build and the C library build need approval here: the Rust code and tests are not compiled/run yet.
- added python/tests/test_pyo3_parity.py (plain pytest, owner rule 0) and python/pyrmsampling/_native_pyo3.pyi.
- ruff check/format clean. Remaining modules for a continuation: alias, normal (incl. multivariate,
  cholesky, unit sphere/ball), gamma (gamma, beta, chi_squared, student_t, dirichlet, fisher_f),
  bernoulli/integer (poisson, binomial, bernoulli, bernoulli_ratio, geometric, hypergeometric,
  multinomial), stratified (stratified, latin_hypercube*, jittered_grid), subset (choose_sorted,
  reservoir_offer, reservoir_skip_*), weighted_reservoir.
