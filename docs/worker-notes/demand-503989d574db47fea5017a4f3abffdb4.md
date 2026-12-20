Verify the requested release metadata on the existing base without merging or changing branches.
Most listed release edits already exist; inspect the explicitly authorized Ada and Python lockfile follow-ups.
Change only stale present-version text or root-guard expectations, preserving historical versions and sub-crate guards.
Run focused checks and the declared project gate; record any blocking validation result.
Focused locked Python build failed because its own-package lock entries still said 0.1.1; updated only python/pyo3/Cargo.lock:103,120, ada/alire.toml:4 and ada/src/ricemath_sampling.ads:13. Ada Test_Main already compares versions dynamically and has no root guard requirement.
The diff contains only the four authorized version replacements plus this required notes file; historical version text and sub-crate guards remain untouched. README release checks and the locked Python build are running alongside the project gate.
Locked Python build now passes; all 7 README tests pass; metadata assertions confirm root 0.1.2 and no root guard, with all three sub-crate guards preserved. The initial Ada build overlapped the declaration edit and required recompilation; its fresh build is running.
All 20 Ada AUnit tests pass, including Version equals Cargo.toml and Alire fields. No more source changes are needed; waiting for the full gate, which is compiling the Rust suites.
Gate prerequisites, metadata, fixture integrity, lint and formatting checks have passed; Rust suites are now executing. Diff from the starting head remains four version replacements and required worker notes, with no whitespace errors.
- 2026-12-20T18:32:46Z launcher: no commit for 60 s; 243 s elapsed. Files changed so far: ada/alire.toml, ada/src/ricemath_sampling.ads, docs/worker-notes/demand-503989d574db47fea5017a4f3abffdb4.md, python/pyo3/Cargo.lock.
The main Rust test suite and all 51 doctests passed. Gate continues with SIMD and no_std checks before the language binding stages.
SIMD clippy passed; the feature-specific test build is still compiling. No new failure or source change.
SIMD batch equality, scalar fallback, and feature-enabled Rust tests are passing. The gate has reported no release-version mismatch after the four replacements.
Feature-enabled tests, 52 SIMD doctests and the no_std scalar batch checks passed. Gate is now checking ARM64 NEON under emulation.
ARM64 lint and all 13 NEON batch tests passed across std and no_std. Gate is compiling the full host no_std test suite; release changes remain complete.
The full host no_std suite compiled and is passing its tests. Waiting for the remaining gate stages without changing source files.
Host no_std fixture replay and cross-module verification tests are passing. Full gate remains running; no additional edits or failures.
Host no_std tests, documentation warnings checks, microcontroller builds and all 1,088 C smoke checks passed. Gate has reached Go lint and tests.
Go lint reported 0 issues; Go and cgo race tests and benchmark smoke runs passed. Gate is checking Go cross-builds before Ada and the remaining bindings.
Go cross-builds passed. Gate is testing a standalone copy of the Go module; source changes remain limited to the authorized release-version lines.
Standalone Go module passed. Ada warning-free build, formatting, lint and all 33 GNATprove checks passed; gate is running AUnit tests.
Gate Ada AUnit passed all 20 tests, including both version checks; WebAssembly replay matched 7,293 fixture rows and documentation checks passed. Python binding tests are running.
Python binding suite passed: 272 passed, 3 skipped. Gate is building and validating the 0.1.2 wheel with the corrected locked package versions.
The 0.1.2 Python wheel built and passed all 6 installation tests. Perl syntax, POD, lint, formatting and checkout tests passed; standalone distribution testing is in progress.
Standalone Perl archive passed 153 tests. MATLAB generation, style, lint, metrics and C gateway lint passed; Octave documentation, error, example and package tests are passing.
MATLAB replay passed 7,293 rows with zero differences. All 40 Excel Node tests, strict TypeScript, lint, formatting, manifest and add-in build passed. Gate has reached the final XLL, R and COBOL stages.
XLL static library and warnings-as-errors cross-build passed. Static analysis is still running; no further source edits are needed.
Final: tools/gate.sh exited 0 with GATE GREEN. Focused Python locked build, 7 README tests and 20 Ada tests passed. Final scope assertions passed: only ada/alire.toml:4, ada/src/ricemath_sampling.ads:13 and python/pyo3/Cargo.lock:103,120 changed beyond required notes; root 0.1.2/no guard and sub-crate guards verified. No merge, publish or git writes performed.
Final scope verification was rerun using a zero-context diff because the command wrapper shortens long source lines in git-show output. It passed all four version-only edits and preserved guard checks; GATE GREEN remains the final validation result.
