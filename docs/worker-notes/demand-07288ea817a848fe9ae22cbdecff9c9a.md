Will address the author post-check by reducing the four Go files to the 400-line budget.
Read the project plan and rules, preserve replay formulas and uniform behavior, and run focused tests and the gate.
No plan, fixture, shared API, or git metadata changes are intended.
Baseline focused race tests pass: both float replay sets are exact; refactoring repeated indexed draws and seed parsing to reduce line count.
Refactoring now shares indexed draws and reports failures per fixture row; tolerance formulas and all required uniform property tests remain.
Focused replays passed after the replay-report refactor; consolidating conversion and zero-source assertions into the matching property tests. A renamed test source caused a compile error and was corrected.
