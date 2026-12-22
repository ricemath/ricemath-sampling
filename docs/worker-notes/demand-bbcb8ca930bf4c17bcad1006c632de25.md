I will compare the platform workflows with the supplied pinned templates.
I will preserve the sampling wheel replay and the existing PyPI publish job.
I will fix portable tests within the task scope and run focused tests and the project gate.
No remote sources or git writes are needed for the supplied template copies.
The offline templates are present. I added workflow regression checks and started their failing run; next I will adapt both replay routes and retain publish verbatim.
The seven focused workflow tests pass. Templates and documentation are copied, and both wheel paths stage the ctypes library before maturin and run sampling replay. The full gate is running.
The first gate reached Clippy and found an inverted conditional in the new workflow test. I reordered it and will rerun the gate. The Python startup skip now leaves the WASM checks active.
The gate now passes Clippy and the workflow checks. All three saved source files match the supplied pinned copies byte for byte. Existing wheels_manylinux.rs is absent; workflow coverage is in capi/tests/c_release_workflow.rs.
The gate is compiling the workspace tests. Wheel matrix values are unchanged from the template, publish has an exact regression assertion, and the Rust-toolchain pin comment uses the template Rust version to satisfy the existing wheel checker.
- 2026-12-22T18:02:15Z launcher: no commit for 60 s; 272 s elapsed. Files changed so far: .github/workflows/c-release.yml, .github/workflows/release-ci.yml, .github/workflows/wheels.yml, capi/tests/c_release_workflow.rs, docs/ci-template.md, docs/sources/ci-template/c-release.yml, docs/sources/ci-template/release-ci.yml, docs/sources/ci-template/wheels.yml, docs/worker-notes/demand-bbcb8ca930bf4c17bcad1006c632de25.md, tests/sverif.rs, wasm/tests/centered.mjs.
Workspace tests passed, including sampler validation and the workflow regressions. The gate is continuing with SIMD and cross-target checks; no further source changes are planned.
The gate continues through its feature variants with no failures. Native workflow execution on hosted runners remains outside this offline run; the local checks verify structure, source adaptation, replay commands and publish preservation.
Rust feature variants, documentation builds, no_std microcontroller builds and C smoke checks passed. The gate has reached Go and the remaining language bindings.
Go lint, race tests and benchmarks passed. Cross builds are running. All changes remain within workflow, documentation and portable-test paths, plus this required work record.
Go cross builds and standalone-module tests passed. Ada proved all 33 checks and passed 20 AUnit tests. WebAssembly compilation and replay checks are next.
WebAssembly replay passed 7293 rows; the updated centered test passed 82 Python and 82 WASM rows. Python ctypes tests passed (272 passed, 3 existing skips). The gate is building and replaying an installed wheel.
The installed wheel passed all six replay tests. Perl lint, fixture tests and distribution checks passed. MATLAB/Octave checks are running; source files need no changes.
MATLAB/Octave passed, with all 7293 replay rows equal. Excel lint, type checks and all 40 Node tests passed. The gate continues with packaging and native bindings.
Excel packaging and Windows XLL checks passed; XLL replay had zero differences. The gate has reached R package validation, with no task-related failures remaining.
Completed: tools/gate.sh exited 0 and its last line was GATE GREEN. The focused workflow suite passed seven tests, source copies match the pin, and the installed-wheel replay passed six tests. No workflow tests were weakened; the absent wheels_manylinux.rs was not recreated.
