Implement exact hypergeometric sampling within the assigned file set.
Read the plan and provenance, inspect the existing data and implementation, then write failing tests first.
Use integer-ratio trials with symmetry and preserve the prescribed draw order.
Run the focused Rust tests and project gate, recording any blockers here.
Inherited implementation and all named artifacts are present; focused replay/properties and gate started, strict generator lint passes. Checking inherited failures before changing the sampler.
Inherited focused tests passed (360 replay rows); expanded moment coverage to the remaining nondegenerate cases and no-draw validation to overlapping invalid inputs and the 2^32 boundary. Clarified public error conditions; retained common replay use because required helpers deny dead code.
Oracle generator completed successfully with independent scipy chi-square checks and reproduced the data byte for byte. Initial gate passed lint and standard tests; awaiting no_std and final focused tests, then rerunning gate for the final files.
