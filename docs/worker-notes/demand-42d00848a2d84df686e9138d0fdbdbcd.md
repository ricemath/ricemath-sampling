# demand-42d00848a2d84df686e9138d0fdbdbcd notes
- Plan: add python3 to musl apk line; add .github/cross.toml with per-target pre-build; CROSS_CONFIG env on cross test step; list test programs in docs/ci-template.md; add test for cross.toml coverage; sync docs/sources copy.
- Not running full gate (time limit). Run focused tests only.
- Edited release-ci (both copies), added cross.toml, added capi/tests/release_ci_python.rs. Next: docs list, changelog, run test.
- Focused tests pass (c_release_workflow 11, release_ci_python 5). Committing. Last line.
