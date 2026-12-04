# SAMPLING-XLL-2 worker notes

Intent: add the part-2 XLL UDFs (alias, inversion, normal, gamma, bernoulli, stratified, subset, weighted_reservoir) plus harness replay of fixture rows, keeping the gate green.

Plan: read the existing excel-xll sources and the C API, see what commit 20583ec already landed, then finish any missing UDF rows, replay, and harness checks. Owner R6(j) skips fixture integers above 2^53; R6(h) allows one NOLINT plus one tools/lint/baseline.txt line.

Next: read udf_list.h, xll.c, harness.c, replay.c and the C header.
Clang-tidy reported only the replay.c include. Random words now travel as IEEE bits; integer arguments above 2^53 still return #NUM! and those rows are skipped. Building the windows-gnu capi with a private sysroot because the host toolchain directory is not writable.
- 2026-12-04T17:31:19Z launcher: no commit for 60 s; 90 s elapsed. Files changed so far: docs/worker-notes/demand-2f1c3e4aef784ecfac9956802a594aa7.md.
- 2026-12-04T17:32:19Z launcher: no commit for 60 s; 151 s elapsed. Files changed so far: docs/worker-notes/demand-2f1c3e4aef784ecfac9956802a594aa7.md.
- 2026-12-04T17:33:20Z launcher: no commit for 60 s; 211 s elapsed. Files changed so far: docs/worker-notes/demand-2f1c3e4aef784ecfac9956802a594aa7.md.
- 2026-12-04T17:34:22Z launcher: no commit for 60 s; 273 s elapsed. Files changed so far: docs/worker-notes/demand-2f1c3e4aef784ecfac9956802a594aa7.md.
- 2026-12-04T17:35:22Z launcher: no commit for 60 s; 333 s elapsed. Files changed so far: docs/worker-notes/demand-2f1c3e4aef784ecfac9956802a594aa7.md.
- 2026-12-04T17:36:23Z launcher: no commit for 60 s; 394 s elapsed. Files changed so far: docs/worker-notes/demand-2f1c3e4aef784ecfac9956802a594aa7.md.
- 2026-12-04T17:37:26Z launcher: no commit for 60 s; 457 s elapsed. Files changed so far: docs/worker-notes/demand-2f1c3e4aef784ecfac9956802a594aa7.md.
- 2026-12-04T17:38:27Z launcher: no commit for 60 s; 518 s elapsed. Files changed so far: docs/worker-notes/demand-2f1c3e4aef784ecfac9956802a594aa7.md.
- 2026-12-04T17:39:28Z launcher: no commit for 60 s; 579 s elapsed. Files changed so far: docs/worker-notes/demand-2f1c3e4aef784ecfac9956802a594aa7.md.
- 2026-12-04T17:40:29Z launcher: no commit for 60 s; 640 s elapsed. Files changed so far: docs/worker-notes/demand-2f1c3e4aef784ecfac9956802a594aa7.md.
- 2026-12-04T17:41:30Z launcher: no commit for 60 s; 701 s elapsed. Files changed so far: docs/worker-notes/demand-2f1c3e4aef784ecfac9956802a594aa7.md.
- 2026-12-04T17:42:31Z launcher: no commit for 60 s; 762 s elapsed. Files changed so far: docs/worker-notes/demand-2f1c3e4aef784ecfac9956802a594aa7.md.
- 2026-12-04T17:43:32Z launcher: no commit for 60 s; 823 s elapsed. Files changed so far: docs/worker-notes/demand-2f1c3e4aef784ecfac9956802a594aa7.md.
- 2026-12-04T17:45:33Z launcher: no commit for 60 s; 944 s elapsed. Files changed so far: docs/worker-notes/demand-2f1c3e4aef784ecfac9956802a594aa7.md, excel-xll/src/xll.c, excel-xll/tests/harness.c, excel-xll/tests/replay.c, tools/lint/baseline.txt.
- 2026-12-04T17:47:33Z launcher: no commit for 60 s; 1064 s elapsed. Files changed so far: docs/worker-notes/demand-2f1c3e4aef784ecfac9956802a594aa7.md, excel-xll/src/xll.c, excel-xll/tests/harness.c, excel-xll/tests/replay.c, tools/lint/baseline.txt.
