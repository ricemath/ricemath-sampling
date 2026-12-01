# Changelog

## Unreleased

- Repository seeded (gate, rules, licences, lint standard v1 from the first commit).
- Shared API: the sealed `Float` trait (f32, f64, libm) and `Error` with the input checks.
- `uniform`: the trait `RandomSource`, the exact uniform values `uniform_open` and `uniform_fine`,
  `uniform_below` and `shuffle`. Unit tests, the replay of every fixture row (f64, f32 and integers) and a
  proof that the replay helpers reject wrong values.
- The 256-layer ziggurat table of the normal distribution, generated in mpmath (`src/tables.rs`).
- Stub modules and specs for the other 23 functions; fixtures for all 27 functions with an mpmath oracle,
  an independent route (distribution-function roots, exact table probabilities, enumeration of draws,
  distribution tests) and values of scipy and a numpy mirror; fixture, spec and lint checks in the gate.
