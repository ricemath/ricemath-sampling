Finish MATLAB error forms and fixture replay from the existing revision.
Check wrapper output compatibility and C status/detail transport first.
Add focused Octave coverage, then run the declared project gate.
Existing error/replay implementation is present; added a C-position regression before changes and started the focused Octave run.
Focused replay exposes private workspace outputs, uint64 decoding and reference C-position mismatches; fixing these without changing C statuses.
