# One lint script for the languages other than Rust and Python

- New `tools/lint.sh`: lints the languages whose folder this branch changed, or all with `--all`. A missing tool is an error. The gate runs `sh tools/lint.sh --all`.
- New test `tests/lint_script.sh` (a temporary git repository and a false linter; no tool needed).
