I will implement the stratified sampling row from its stub and spec, keeping the change to the assigned module, its Rust tests, and spec status.
I will write replay tests first, then add property checks for strata, support, determinism, and input errors.
I will run focused tests and the repository gate; no fixture, helper, or shared API changes are planned.
Replay and property tests pass: both f64/f32 fixture counts match, columns have one value per stratum, and f32 support passes at 2^20 samples.
Next I will format, run no-default-feature tests, spec checks, and the required gate; then inspect the diff for scope and lint issues.
