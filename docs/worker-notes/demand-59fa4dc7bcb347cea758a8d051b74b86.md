# Worker notes
- Plan: read gate failure (packaged crate test reads tests/fixtures/integers.tsv, not in package).
- Then add capi SONAME test + build.rs, workflow steps, docs line.
- Keep gate green; commit often.
- Cause: packaged crate tests read tests/fixtures/* (not in Cargo.toml include). Fix: include /tests/fixtures/** in Cargo.toml. C-library work already on branch (3282b231, 4aa15946).
- Added /tests/fixtures/** to Cargo.toml include; alias replay_fixtures passes. Running gate.
- Package test binary was cached in target/package-test with an old CARGO_MANIFEST_DIR; cleaning that build dir (build output) and rerunning gate.
- soname.rs: fixed clippy pedantic errors (no expect/panic). Both soname tests pass. Rerunning gate.
