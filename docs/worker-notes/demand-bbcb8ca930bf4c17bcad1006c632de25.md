I will compare the platform workflows with the supplied pinned templates.
I will preserve the sampling wheel replay and the existing PyPI publish job.
I will fix portable tests within the task scope and run focused tests and the project gate.
No remote sources or git writes are needed for the supplied template copies.
The offline templates are present. I added workflow regression checks and started their failing run; next I will adapt both replay routes and retain publish verbatim.
The seven focused workflow tests pass. Templates and documentation are copied, and both wheel paths stage the ctypes library before maturin and run sampling replay. The full gate is running.
The first gate reached Clippy and found an inverted conditional in the new workflow test. I reordered it and will rerun the gate. The Python startup skip now leaves the WASM checks active.
The gate now passes Clippy and the workflow checks. All three saved source files match the supplied pinned copies byte for byte. Existing wheels_manylinux.rs is absent; workflow coverage is in capi/tests/c_release_workflow.rs.
The gate is compiling the workspace tests. Wheel matrix values are unchanged from the template, publish has an exact regression assertion, and the Rust-toolchain pin comment uses the template Rust version to satisfy the existing wheel checker.
