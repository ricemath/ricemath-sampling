Finish MATLAB error forms and fixture replay from the existing revision.
Check wrapper output compatibility and C status/detail transport first.
Add focused Octave coverage, then run the declared project gate.
Existing error/replay implementation is present; added a C-position regression before changes and started the focused Octave run.
Focused replay exposes private workspace outputs, uint64 decoding and reference C-position mismatches; fixing these without changing C statuses.
Added optional output lengths for fixture buffer errors and explicit uniform_open precision; corrected wasm C argument maps while preserving existing output forms.
Rust wasm tests pass. Reduced replay checks and split result encoding to meet MATLAB complexity metrics; focused Octave rerun is active.
Added explicit precision selection for scalar calls with no real inputs; this fixes f32 replay without rounding uint64 arguments. MATLAB style and complexity checks pass.
