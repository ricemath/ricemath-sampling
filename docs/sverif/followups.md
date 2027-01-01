KEY_TAIL: SVERIF-FIX-R4-1-GO-CGO-FRESH-WORDS
TITLE: Sampling SVERIF fix R4-1: fresh words in the Go cgo binding
SIZE: m
DEPENDS_ON: none
TEXT: Finding F1 of docs/sverif/report.md (D5.10, Go cgo part). Go pure runs the 9 fresh uniform_below points of tests/sverif/generated/fresh_points.tsv (go/replay_test.go TestD510FreshWordsEqualRust), but go/cgo/samplingcgo_test.go runs no fresh word. Add a test in go/cgo/samplingcgo_test.go that runs the same rows through the cgo UniformBelow and compares each value with the row, which tests/sverif.rs fresh_exact_points also checks for Rust; then mark D5.10 yes in the report. Ignored tests it turns on: none.
Files it may change: go/cgo/samplingcgo_test.go, docs/sverif/report.md
Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given the uniform_below rows of tests/sverif/generated/fresh_points.tsv, when the new Go cgo test runs under `CGO_ENABLED=1 go test -race -count=1 ./...`, then each cgo value equals the value of the row and the test counts at least one row.
2. Given the rows, when `cargo test --offline --test sverif fresh_exact_points` runs, then Rust gives the same values.
3. Given docs/sverif/report.md, when D5.10 is read, then it is yes and names the new Go cgo test.

STATUS SVERIF-FIX-R4-1-GO-CGO-FRESH-WORDS: repaired. Test: go/cgo/samplingcgo_test.go TestD510CgoFreshWordsEqualRust (`CGO_ENABLED=1 go test -tags ricemath_capi -count=1 -run D510 ./cgo` passes; it counts the rows and fails on a wrong value or no rows). D5.10 is yes in docs/sverif/report.md. Open items that need a page fetch or a mutation run: none named in this file.
