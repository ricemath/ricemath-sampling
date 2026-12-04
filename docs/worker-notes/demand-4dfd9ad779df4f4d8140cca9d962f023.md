Implement the native Excel XLL ABI, registration and first four UDFs within the named paths.
Read the project contracts and write the Windows harness before the implementation.
Add the owner-approved provenance entry and XLL quality rule, then append XLL gate steps.
Validate with available cross tools and the complete project gate; record unavailable tools explicitly.
- 2026-12-04T14:14:23Z launcher: no commit for 60 s; 91 s elapsed. Files changed so far: docs/worker-notes/demand-4dfd9ad779df4f4d8140cca9d962f023.md.
Wrote the harness first; its initial cross compile fails because xll_abi.h does not exist. Windows Rust target is absent, while mingw, wine and analyzers are installed; proceed with C compile/lint and gate skip verification.
Added the ABI assertions, four X-macro dispatch/registration entries, checked range coercion, thread-local output and all four gate steps. Harness compiles with strict mingw flags; fixed mingw isfinite conversion warning in adapter, then starting analyzer checks.
Full gate is running. First analyzer pass identified direct includes, complex helpers, and pointer-conversion style issues; split conversion and harness helpers and replaced float memcmp with explicit bit copies, without weakening checks.
Both C translation units now pass mingw -Werror and cppcheck without diagnostics. Added integer-bound, fractional, exhausted-source, zero-weight and malformed-range edge checks; correcting harness buffer initial contents to match the direct C call.
The initial tidy rerun still has a harness complexity finding; inspect and split the scalar checks next. A temporary ignored native loader shim runs the same harness against the actual C static library while the Windows Rust target remains unavailable.
Native execution of the same harness against the real C library passes: zero failures. Tidy's remaining findings are Windows umbrella-header attribution (not harness complexity); mark the ABI Windows include as an exported interface, then rerun unchanged checks.
Native harness and absent-MdCallBack12 checks pass. Tidy is clean; adjust one edge test initializer to avoid cppcheck's false unread-write finding. Full gate passed normal Rust tests and continues through no_std and binding checks.
The native edge checks pass. Tidy completed later than the prior status check and still needs direct Windows component includes; added the declarations' component headers rather than disabling include-cleaner. Full gate remains in the no_std build.
Mingw still compiles the final harness cleanly. Added independent static checks for the special callback numbers and procedure-name registration checks. Full gate has entered no_std tests; awaiting final analyzer completion.
Final scope audit shows only authorized paths plus required worker notes, 367 added lines. Native harness rerun covers final registration and edge checks; full gate passed no_std tests/docs and is building the microcontroller target.
Final native harness reports zero failures; final strict mingw compiles and cppcheck checks completed cleanly. Full gate passed microcontroller and C library checks and is running the language bindings.
All focused checks are green; the full gate is still checking Go tooling. A scope-audit helper selected the wrong snapshot base; use the parent of the first XLL creation snapshot for the final preservation comparison.
No further implementation changes are needed. Waiting for the full gate; Windows-linked wine execution and fresh/kept-prefix timings cannot run without the installed Rust windows-gnu target.
- 2026-12-04T14:25:50Z launcher: no commit for 60 s; 778 s elapsed. Files changed so far: AGENTS.md, PROVENANCE.md, docs/worker-notes/demand-4dfd9ad779df4f4d8140cca9d962f023.md, excel-xll/.clang-tidy, excel-xll/src/udf_list.h, excel-xll/src/xll.c, excel-xll/src/xll_abi.h, excel-xll/tests/harness.c, tools/gate.sh.
The complete gate continues through existing binding checks; focused XLL checks remain green, with no further source changes.
The complete gate continues through existing binding checks; focused XLL checks remain green, with no further source changes.
Clarified the ABI size derivation comment: the 20-byte single-reference variant rounds the union to 24, then the complete object to 32. No layout or executable code changed.
The complete gate continues through existing binding checks; focused XLL checks remain green, with no further source changes.
Finished: tools/gate.sh exited 0 with last line GATE GREEN. XLL gate seconds: static library 0, cross build 0, analyzers 1, wine 0 (all skipped for missing Rust windows-gnu target); fresh/kept wine-prefix timings unavailable. Separate mingw -Werror, clang-tidy, cppcheck, native harness (zero failures) and missing-callback checks passed.
