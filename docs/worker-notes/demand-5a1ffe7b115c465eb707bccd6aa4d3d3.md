Apply only the requested 0.1.2 release metadata, notes, and publish-guard edits.
The base still declares 0.1.1; retain all unrelated implementation and historical text.
First extend the existing README release test and confirm it fails, then apply the listed edits.
Run focused checks and the declared repository gate; record any environment blockers.
The new README release assertion failed on 0.1.1 as expected; all requested replacements matched their source text and were applied in 33 listed files. Focused README tests and the full gate are now running.
All seven README tests passed. Release assertions confirm version 0.1.2, removal of only the root publish guard, and preservation of other manifest guards; full gate has reached Rust tests after passing initial consistency and lint checks.
The gate is progressing through Rust tests with no failures, including fixture replay, batch behavior, and the release-note regression. No further edits are needed while validation continues.
Rust, C binding, WebAssembly, and doctest suites passed. The full gate is now checking SIMD and remaining package integrations; git diff --check against the original base is clean.
SIMD suites passed, including scalar fallback and dispatch equality. The gate has moved to ARM64/NEON cross-target checks; no code changes since the requested release edits.
ARM64/NEON tests passed both configurations; host no_std tests are progressing without failures, including release notes. Continue waiting for the complete declared gate.
Host no_std, docs, microcontroller builds, C smoke tests (1088 checks), and C example comparisons passed. Gate reached Go package checks.
Go formatting, staticcheck, and golangci-lint passed with zero issues. Race-detector tests and benchmark smoke checks are running.
Go race-detector, cgo, and benchmark checks passed. Gate continues with Go cross builds for all declared targets.
Go cross builds and the standalone module copy passed. Ada build and static checks are now running; no gate failure reported.
Gate stopped at Ada Test_Version: ada/src/ricemath_sampling.ads:13 remains 0.1.1 while Cargo.toml is now 0.1.2; 19/20 Ada tests and all 33 proof checks passed. Ada source and alire metadata are outside the packet's explicit file list.
Stopping with every requested release edit written and focused README tests passing. NEEDS_OWNER.json requests a separate Ada alignment task or replacement packet; no out-of-scope Ada edits made. The gate has not reached GATE GREEN, and later gate stages remain unrun.
