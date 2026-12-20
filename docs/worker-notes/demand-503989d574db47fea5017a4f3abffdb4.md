Verify the requested release metadata on the existing base without merging or changing branches.
Most listed release edits already exist; inspect the explicitly authorized Ada and Python lockfile follow-ups.
Change only stale present-version text or root-guard expectations, preserving historical versions and sub-crate guards.
Run focused checks and the declared project gate; record any blocking validation result.
Focused locked Python build failed because its own-package lock entries still said 0.1.1; updated only python/pyo3/Cargo.lock:103,120, ada/alire.toml:4 and ada/src/ricemath_sampling.ads:13. Ada Test_Main already compares versions dynamically and has no root guard requirement.
