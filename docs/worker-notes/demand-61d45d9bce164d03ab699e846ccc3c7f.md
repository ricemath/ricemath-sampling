Finish MATLAB error forms and fixture replay from the existing revision.
Check wrapper output compatibility and C status/detail transport first.
Add focused Octave coverage, then run the declared project gate.
Existing error/replay implementation is present; added a C-position regression before changes and started the focused Octave run.
Focused replay exposes private workspace outputs, uint64 decoding and reference C-position mismatches; fixing these without changing C statuses.
Added optional output lengths for fixture buffer errors and explicit uniform_open precision; corrected wasm C argument maps while preserving existing output forms.
Rust wasm tests pass. Reduced replay checks and split result encoding to meet MATLAB complexity metrics; focused Octave rerun is active.
Added explicit precision selection for scalar calls with no real inputs; this fixes f32 replay without rounding uint64 arguments. MATLAB style and complexity checks pass.
Replay now has only two differences: zero grid dimensions throw before the C call. The full Octave suite takes 29.454 seconds; next fix lets C report those statuses.
All nine wasm tests pass, including f32/f64 C-position regressions. Zero grid dimensions now reach the C validator. Full project gate is running.
Gate lint and generator checks pass. Verified the widened file scope, preserved existing output positions, and kept all fixture files unchanged.
Gate has passed Rust workspace tests and is running no_std coverage; no failures so far.
Gate passed Rust, no_std, C smoke (416 checks), and documentation checks; language-binding checks are still running.
Go lint and race tests pass. Running final timed Octave suite to record the required line count and elapsed time; gate continues through cross-builds.
Final timed Octave run passed all 14 test blocks: 7293 replay rows, zero differences, replay 25.003 seconds, full Octave step 36.600 seconds.
- 2026-12-04T17:35:58Z launcher: no commit for 60 s; 519 s elapsed. Files changed so far: docs/worker-notes/demand-61d45d9bce164d03ab699e846ccc3c7f.md, matlab/generated/+ricemath/+sampling/alias_build.m, matlab/generated/+ricemath/+sampling/alias_build_float.m, matlab/generated/+ricemath/+sampling/alias_sample.m, matlab/generated/+ricemath/+sampling/alias_weights_from_float.m, matlab/generated/+ricemath/+sampling/bernoulli.m, matlab/generated/+ricemath/+sampling/bernoulli_ratio.m, matlab/generated/+ricemath/+sampling/beta.m, matlab/generated/+ricemath/+sampling/binomial.m, matlab/generated/+ricemath/+sampling/cauchy.m, matlab/generated/+ricemath/+sampling/chi_squared.m, matlab/generated/+ricemath/+sampling/cholesky_lower.m.
Full gate stopped at Python: 220 tests passed, two replay tests failed because they remap the now-correct C statuses a second time. Python edits are explicitly outside this row.
Stopped with NEEDS_OWNER.json requesting permission to update python/tests/test_replay.py. MATLAB is complete: 7293 rows, zero differences; full Octave step 36.600 seconds. No Python file, fixture, or gate file was changed.
