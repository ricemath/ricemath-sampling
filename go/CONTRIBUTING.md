# Contributing

The Go code is a port. Behaviour comes from the Rust crate and spec/ of this repository. A change starts there.

## Test

- Run `go test ./...` in go/.
- Run `tools/gate.sh` at the repository root for everything.

## Format and lint

tools/gate.sh runs `gofumpt`, `goimports`, `go vet`, `staticcheck` and `golangci-lint`. The settings of golangci-lint are in [.golangci.yml](.golangci.yml).

## Fixtures

The files in testdata/fixtures are copies of tests/fixtures. The gate checks this. Do not edit them.

## Problems

Report problems at https://github.com/ricemath/ricemath-sampling/issues.
