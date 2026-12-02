Implement unit sphere and ball sampling within the assigned file set.
Start with replay and property tests, then implement normalized normal sampling.
Generate oracle data with independent high-precision and float routes.
Run the focused test and project gate; preserve existing protected files.
CodeGraph has no indexed symbols; using direct reads. Existing oracle arithmetic and replay helpers can support the new generator without shared edits.
Wrote replay and distribution property tests before sampler implementation; next generate data and demonstrate the missing-API failure.
Generator written and running: mpmath replay, compensated normalization, six seeds per dimension, scipy KS checks, generated error rows.
Base test fails on missing sampler imports. Generated replay passes after implementation; checking properties and full gate next.
Focused tests pass in 5.93 seconds. Gate found test-helper complexity 21/20; split error checks into their own helper without weakening lints.
Rust lints now pass. Python annotations added; made the boolean argument keyword-only to meet the Python lint standard.
All static lint and spec checks now pass; full gate is running Rust tests and documentation checks.
Full gate reached GATE GREEN, including no_std host tests and microcontroller build. Final cleanup keeps the complete change below 330 lines outside generated data; rerunning gate on final files.
Final gate reached GATE GREEN after the last lint fix; 2022 generated replay rows and both property types pass. Work complete at 330 lines outside generated data.
