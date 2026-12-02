I will update the row line cap in AGENTS.md from 400 to 800.
I will check whether gate scripts enforce this value, then run tools/gate.sh.
I will keep the requested rule wording and all other files unchanged.
The rule now says 800, and tools/tests contain no numeric cap check.
Gate passed Rust/C checks; Go staticcheck reported read-only cache errors.
Next I will record gate outcome and verify final changed files.
Gate stopped before its final marker after staticcheck cache errors.
No source test failed; requested AGENTS.md change is complete.
- 2026-12-02T19:20:12Z launcher: no commit for 60 s; 90 s elapsed. Files changed so far: AGENTS.md, docs/worker-notes/demand-9fe1b7b7fa2d406bb64d6aee1f11ab54.md.
