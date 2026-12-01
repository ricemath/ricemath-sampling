# SAMPLING-GAMMA-FAMILY

Implement `gamma`, `beta`, `chi_squared` and `student_t` in `src/gamma.rs` from the module doc (Marsaglia–Tsang, boost for shape < 1, beta as X/(X+Y), chi-squared as 2 G(k/2), t as Z/sqrt(chi-squared/nu)), with `tests/gamma.rs` replay and route P. Only those files plus `status: implemented` in `spec/gamma.yaml`.

- Minute 0: read AGENTS.md, PLAN.md, the gamma stub, `spec/gamma.yaml`, the normal sampler, and the oracle `gamma_std` so the draw order matches the fixtures.
- Next: write `tests/gamma.rs` and confirm it fails, then implement the four functions and run `tools/gate.sh`.
