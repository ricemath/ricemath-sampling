Continue the retained implementation and resolve the reported generated-form documentation lint findings.
Read the repository rules and inspect the affected checker before changing it.
Keep generated output intact and run focused documentation and lint checks; the factory runs the full gate.
Reproduced all three FURB124 findings; changed the adjacent self-test comparisons into one equality chain while retaining all checked paths and names. Running focused documentation, generation and lint checks next.
Documentation scan and self-test pass; refurb, repository Python ruff, Rust formatting, workspace clippy and lint baseline checks pass. Number-form generation check passes for all ten modules; both generated ratio tests pass, and fixture hashes remain unchanged. Awaiting focused sampler test completion.
Complete: all 56 focused sampler tests and both generated ratio tests pass. All requested focused lint checks pass; full gate intentionally deferred to the factory as instructed. No generated source or fixture was changed in this attempt.
