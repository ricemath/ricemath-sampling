I will improve the JavaScript/TypeScript and C user pages within the assigned paths.
I will preserve useful examples and explain every public function using the shared wording.
I will add binding tests that execute the documented examples and compare their output.
I will run focused checks and the declared project gate, without changing bindings or fixtures.

Added the example-execution test first; the old page fails its new layout and example checks. Next I will expand both pages and capture outputs from the bindings.
- 2026-12-14T00:19:38Z launcher: no commit for 60 s; 183 s elapsed. Files changed so far: capi/tests/pages.mjs, docs/worker-notes/demand-158c0f1cf4e44ab4994a1dcbd2fd32b2.md, wasm/tests/readme.mjs.
- 2026-12-14T00:20:38Z launcher: no commit for 60 s; 244 s elapsed. Files changed so far: capi/tests/pages.mjs, docs/worker-notes/demand-158c0f1cf4e44ab4994a1dcbd2fd32b2.md, wasm/tests/readme.mjs.
- 2026-12-14T00:21:40Z launcher: no commit for 60 s; 306 s elapsed. Files changed so far: capi/tests/pages.mjs, docs/worker-notes/demand-158c0f1cf4e44ab4994a1dcbd2fd32b2.md, wasm/tests/readme.mjs.

Expanded both pages from the public declarations and shared wording; complete example programs are ready for output capture. Preserved firmware, memory, error-layout and original C example facts.

Captured outputs for 51 JavaScript examples and 50 C programs. JavaScript replay passed; the first combined run raced output capture, so I am rerunning it against the finished pages. The full gate has started.

Focused replay is green. Refined all input tables to five columns, corrected binding-specific result ownership, and removed retry errors from functions that cannot return them. Full gate has passed page checks and lint steps.

Optimised C example replay to compile once and run each program separately. Added full per-function structure checks, clarified matrix terms, and replaced broad inherited error descriptions with the error classes each method can return.

Focused checks pass in about 17 seconds after compiling the C examples together. Each test is under one minute. The full gate is now running the existing Rust suite.

Latest focused checks pass in 14 seconds: every public function has the required fields and checked examples; five-column input tables and all links are validated. Full gate passed the standard Rust suite and is checking no_std.

Final page content and focused checks are complete. Waiting for the full project gate to finish its existing suites; no binding, core, fixture or generator file was changed.
- 2026-12-14T00:30:58Z launcher: no commit for 61 s; 863 s elapsed. Files changed so far: capi/tests/pages.mjs, docs/c-api.md, docs/worker-notes/demand-158c0f1cf4e44ab4994a1dcbd2fd32b2.md, wasm/js/README.md, wasm/tests/readme.mjs.

Gate passed Rust and no_std tests, the C smoke test, the firmware build, and static/shared C example output checks. The remaining language gate steps are running.

Go formatting and lint checks passed. Waiting for the remaining gate steps; the edited-page tests are already green and their measured run is under one minute.

Go tests and race checks passed. The full gate is checking cross builds before WebAssembly and the remaining bindings.

The existing Go cross-platform build step is still running without a reported failure. No further code changes are needed for the page work.

Full gate stopped at the standalone Go packaging step: tar rejected the git archive before the WebAssembly step. Investigating the checkout/archive environment; page checks and focused example tests pass.
- 2026-12-14T00:35:34Z launcher: no commit for 60 s; 1140 s elapsed. Files changed so far: capi/tests/pages.mjs, docs/c-api.md, docs/worker-notes/demand-158c0f1cf4e44ab4994a1dcbd2fd32b2.md, wasm/js/README.md, wasm/tests/readme.mjs.

The exact archive command now produces a valid tar file. Restarted the full gate without changing repository code or configuration; cached builds should make the retry faster.

Retry passed page and lint checks and is running cached Rust tests without failures. Tightened the ziggurat method description to one sentence, as requested.
- 2026-12-14T00:37:07Z launcher: no commit for 61 s; 1233 s elapsed. Files changed so far: capi/tests/pages.mjs, docs/c-api.md, docs/worker-notes/demand-158c0f1cf4e44ab4994a1dcbd2fd32b2.md, wasm/js/README.md, wasm/tests/readme.mjs.

Retry completed the Rust suites and is progressing through binding checks. The page changes and executable examples remain complete.

The gate retry failed at the same unrelated Git archive pipe. Investigating executable selection to restore the declared gate without changing it.

Confirmed the launcher Git shim breaks binary archive pipes, while /usr/bin/git produces a valid streamed archive. Running the unchanged gate with an exported shell function selecting system Git for read-only commands. No check is skipped or weakened.

The unchanged gate is running with system Git for its read-only Git operations. Waiting for its final result after resolving the launcher archive-stream issue.
- 2026-12-14T00:40:41Z launcher: no commit for 61 s; 1446 s elapsed. Files changed so far: capi/tests/pages.mjs, docs/c-api.md, docs/worker-notes/demand-158c0f1cf4e44ab4994a1dcbd2fd32b2.md, wasm/js/README.md, wasm/tests/readme.mjs.

System-Git gate run continues through the existing Rust checks without failures. No additional page or test change is pending.

The standalone Go archive check passed with system Git. Gate has reached WebAssembly replay and the expanded page tests. Added metadata helpers and the deprecated C spelling to the function index.
- 2026-12-14T00:42:12Z launcher: no commit for 60 s; 1537 s elapsed. Files changed so far: capi/tests/pages.mjs, docs/c-api.md, docs/worker-notes/demand-158c0f1cf4e44ab4994a1dcbd2fd32b2.md, wasm/js/README.md, wasm/tests/readme.mjs.
- 2026-12-14T00:43:13Z launcher: no commit for 61 s; 1599 s elapsed. Files changed so far: capi/tests/pages.mjs, docs/c-api.md, docs/worker-notes/demand-158c0f1cf4e44ab4994a1dcbd2fd32b2.md, wasm/js/README.md, wasm/tests/readme.mjs.

WebAssembly replay, package checks and expanded page tests passed in the full gate. The gate is now checking Python and the remaining language bindings.

Python and Perl checks passed, including 697 Perl tests. MATLAB style and lint checks passed; waiting for the remaining MEX and Excel checks.

MATLAB and Octave tests passed. The full gate is running its final add-in checks. All requested page content and replay tests are complete.
- 2026-12-14T00:46:49Z launcher: no commit for 62 s; 1814 s elapsed. Files changed so far: capi/tests/pages.mjs, docs/c-api.md, docs/worker-notes/demand-158c0f1cf4e44ab4994a1dcbd2fd32b2.md, wasm/js/README.md, wasm/tests/readme.mjs.

Excel tests passed (38 tests), and the add-in build passed. Waiting for the final XLL checks and GATE GREEN.

XLL static and cross builds passed with warnings treated as errors. Final XLL analysis and runtime checks are in progress.

The gate passed through XLL analysis, but Wine could not start because /run/user/1000 is read-only. Restarted the unchanged gate with XDG_RUNTIME_DIR in a private writable temporary directory, plus system Git for archive streaming. All page-specific tests passed in the full run.

About eight minutes remain. The final full gate run has started with the two environment issues corrected; separately checking Wine startup now to avoid another late environmental failure.
- 2026-12-14T00:48:51Z launcher: no commit for 60 s; 1936 s elapsed. Files changed so far: capi/tests/pages.mjs, docs/c-api.md, docs/worker-notes/demand-158c0f1cf4e44ab4994a1dcbd2fd32b2.md, wasm/js/README.md, wasm/tests/readme.mjs.

Wine still selects /run/user/1000/wine despite private runtime environment settings. This sandbox makes that path read-only. All requested changes, page checks and 102 executable examples are complete; the only blocked check is the existing XLL Wine harness.
- 2026-12-14T00:50:54Z launcher: no commit for 60 s; 2060 s elapsed. Files changed so far: capi/tests/pages.mjs, docs/c-api.md, docs/worker-notes/demand-158c0f1cf4e44ab4994a1dcbd2fd32b2.md, wasm/js/README.md, wasm/tests/readme.mjs.

About five minutes remain. The requested pages and all example tests are finished. Full-gate checks pass up to the existing XLL Wine harness, whose runtime path is read-only in this sandbox; the final rerun continues without source changes.

The final rerun passed the expanded page tests again (about 11 seconds), plus Python checks. Waiting for the final binding checks; the only known blocker remains Wine startup in the read-only runtime path.
- 2026-12-14T00:53:28Z launcher: no commit for 60 s; 2214 s elapsed. Files changed so far: capi/tests/pages.mjs, docs/c-api.md, docs/worker-notes/demand-158c0f1cf4e44ab4994a1dcbd2fd32b2.md, wasm/js/README.md, wasm/tests/readme.mjs.

Perl, MATLAB and Octave checks passed in the final rerun. The gate is finishing Excel and XLL; no requested implementation or documentation work remains unwritten.
- 2026-12-14T00:55:00Z launcher: no commit for 60 s; 2305 s elapsed. Files changed so far: capi/tests/pages.mjs, docs/c-api.md, docs/worker-notes/demand-158c0f1cf4e44ab4994a1dcbd2fd32b2.md, wasm/js/README.md, wasm/tests/readme.mjs.

Excel type checking passed. No page-related failure has occurred in any full gate attempt; the final run is completing the add-in checks.

FINAL: Both user pages and all function/example tests are complete. All 102 examples pass, and all full-gate steps pass through XLL analysis when system Git replaces the launcher archive shim. The existing XLL Wine harness cannot start because /run/user/1000/wine is read-only; full gate exits 1 and does not reach GATE GREEN. No core, binding, fixture, generator or gate file was changed.
- 2026-12-14T00:56:02Z launcher: about 60 s to the time limit of 40 minutes; 2368 s elapsed. Files changed so far: capi/tests/pages.mjs, docs/c-api.md, docs/worker-notes/demand-158c0f1cf4e44ab4994a1dcbd2fd32b2.md, wasm/js/README.md, wasm/tests/readme.mjs.
