I will inspect the weighted reservoir implementation and tests against the packet and owner rules.
I will reduce the changed work to the reported 150-line budget while preserving replay and property coverage.
I will run focused tests, spec validation, and the repository gate; no fixture or protected path changes.
Trimmed replay/property tests into compact helpers while retaining all five criteria. Focused tests next.
Both test configurations pass; spec checker passes. Measured 187 code/spec lines; compacted test preamble. Running gate and final budget check.
Gate is green, including workspace tests, no_std tests, lint, docs, and microcontroller build. The scope line budget is ambiguous against unchanged implementation/spec, so I will report measured totals and the remaining post-check gap.
