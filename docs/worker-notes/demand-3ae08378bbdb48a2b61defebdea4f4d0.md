Plan: fix the gate failure mutant_docs_count_every_missed_mutant_with_a_reason (tests/sverif.rs).
Cause: count line of docs/mutants/5-float-bernoulli.md had extra text after "equivalent: 16" (parse fails),
and the equivalent table header third column was not one of the accepted names.
Fix: end the count line at the count, move the timeout sentence to its own line, rename header to "Reason".
Then run the sverif test and tools/gate.sh.
- edited the doc; running the sverif test next.
- 2026-12-07T22:40:00Z launcher: no commit for 60 s; 90 s elapsed. Files changed so far: .github/workflows/gate-prerequisites.mjs, .github/workflows/release.yml, .gitignore, Cargo.toml, README.md, docs/mutants/5-float-bernoulli.md, docs/release-checklist-0.1.md, docs/worker-notes/demand-3ae08378bbdb48a2b61defebdea4f4d0.md, python/pyo3/Cargo.lock, python/pyo3/Cargo.toml, python/pyo3/src/buffer.rs, python/pyo3/src/inversion.rs.
- 2026-12-07T22:41:01Z launcher: no commit for 60 s; 150 s elapsed. Files changed so far: .github/workflows/gate-prerequisites.mjs, .github/workflows/release.yml, .gitignore, Cargo.toml, README.md, docs/mutants/5-float-bernoulli.md, docs/release-checklist-0.1.md, docs/worker-notes/demand-3ae08378bbdb48a2b61defebdea4f4d0.md, python/pyo3/Cargo.lock, python/pyo3/Cargo.toml, python/pyo3/src/buffer.rs, python/pyo3/src/inversion.rs.
- 2026-12-07T22:42:01Z launcher: no commit for 60 s; 210 s elapsed. Files changed so far: .github/workflows/gate-prerequisites.mjs, .github/workflows/release.yml, .gitignore, Cargo.toml, README.md, docs/mutants/5-float-bernoulli.md, docs/release-checklist-0.1.md, docs/worker-notes/demand-3ae08378bbdb48a2b61defebdea4f4d0.md, python/pyo3/Cargo.lock, python/pyo3/Cargo.toml, python/pyo3/src/buffer.rs, python/pyo3/src/inversion.rs.
