# Worker notes
- Plan: read gate failure (packaged crate test reads tests/fixtures/integers.tsv, not in package).
- Then add capi SONAME test + build.rs, workflow steps, docs line.
- Keep gate green; commit often.
- Cause: packaged crate tests read tests/fixtures/* (not in Cargo.toml include). Fix: include /tests/fixtures/** in Cargo.toml. C-library work already on branch (3282b231, 4aa15946).
- Added /tests/fixtures/** to Cargo.toml include; alias replay_fixtures passes. Running gate.
- Package test binary was cached in target/package-test with an old CARGO_MANIFEST_DIR; cleaning that build dir (build output) and rerunning gate.
- soname.rs: fixed clippy pedantic errors (no expect/panic). Both soname tests pass. Rerunning gate.
- 2026-12-27T18:32:37Z launcher: no commit for 60 s; 272 s elapsed. Files changed so far: .github/workflows/c-release.yml, CHANGELOG.md, Cargo.toml, capi/build.rs, capi/tests/soname.rs, docs/c-api.md, docs/sources/ci-template/c-release.yml, docs/worker-notes/demand-59fa4dc7bcb347cea758a8d051b74b86.md.
- 2026-12-27T18:33:37Z launcher: no commit for 60 s; 332 s elapsed. Files changed so far: .github/workflows/c-release.yml, CHANGELOG.md, Cargo.toml, capi/build.rs, capi/tests/soname.rs, docs/c-api.md, docs/sources/ci-template/c-release.yml, docs/worker-notes/demand-59fa4dc7bcb347cea758a8d051b74b86.md.
