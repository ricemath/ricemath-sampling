# Go library

`go/` ports every public Rust sampling function using only the Go standard library. Callers supply random words and buffers. Each release is the git tag `go/v<version>`.

## Status

| Go part | Status |
|---|---|
| 1 | Done |
| 2 | Done |
| 3 | Done |
| 4 | Done |
| 5 | Done |
| 6 | Done |
| 7 | Done |
| 8: document and checked examples | Done |
| 9: cgo package | Done |

## Use

Use Go 1.24 or newer. Module `ricemath.com/sampling`, package `sampling`, has no third-party modules, `require` directives or `go.sum`.

Install the module with `go get ricemath.com/sampling@v0.1.2`. To build it from a checkout of the repository instead, run `cd go && go build ./...`.

See [go/README.md](../go/README.md) and [go/INSTALL.md](../go/INSTALL.md).

`Float` is the type set `~float32 | ~float64`, including named types. Choose `sampling.UniformOpen[float32](bits)` or `[float64](bits)`. Functions such as `StandardNormal` need an explicit type; most infer it from arguments.

`RandomSource.NextU64() uint64` must supply independent uniform words; source quality determines sample quality. `UniformOpen` takes a word directly; table construction draws none. No production generator is supplied. Use separate sources and mutable buffers for concurrent calls.

## API

| Rust module | Rust function | Go function |
|---|---|---|
| uniform | `uniform_open` | `UniformOpen` |
| uniform | `uniform_fine` | `UniformFine` |
| uniform | `uniform_below` | `UniformBelow` |
| uniform | `shuffle` | `Shuffle` |
| inversion | `exponential` | `Exponential` |
| inversion | `weibull` | `Weibull` |
| inversion | `gumbel` | `Gumbel` |
| inversion | `logistic` | `Logistic` |
| inversion | `cauchy` | `Cauchy` |
| inversion | `pareto` | `Pareto` |
| normal | `standard_normal` | `StandardNormal` |
| normal | `normal` | `Normal` |
| normal | `normal_tail` | `NormalTail` |
| normal | `normal_truncated` | `NormalTruncated` |
| normal | `normal_between` | `NormalBetween` |
| normal | `cholesky_lower` | `CholeskyLower` |
| normal | `multivariate_normal` | `MultivariateNormal` |
| normal | `unit_sphere` | `UnitSphere` |
| normal | `unit_ball` | `UnitBall` |
| directional | `von_mises` | `VonMises` |
| gamma | `gamma` | `Gamma` |
| gamma | `beta` | `Beta` |
| gamma | `chi_squared` | `ChiSquared` |
| gamma | `student_t` | `StudentT` |
| gamma | `dirichlet` | `Dirichlet` |
| gamma | `fisher_f` | `FisherF` |
| bernoulli | `bernoulli` | `Bernoulli` |
| bernoulli | `bernoulli_ratio` | `BernoulliRatio` |
| bernoulli | `geometric` | `Geometric` |
| bernoulli | `poisson` | `Poisson` |
| bernoulli | `binomial` | `Binomial` |
| bernoulli | `hypergeometric` | `Hypergeometric` |
| bernoulli | `multinomial` | `Multinomial` |
| alias | `alias_build` | `AliasBuild` |
| alias | `alias_sample` | `AliasSample` |
| alias | `alias_weights_from_float` | `AliasWeightsFromFloat` |
| alias | `alias_build_float` | `AliasBuildFloat` |
| subset | `choose_sorted` | `ChooseSorted` |
| subset | `reservoir_offer` | `ReservoirOffer` |
| subset | `reservoir_skip_start` | `ReservoirSkipStart` |
| subset | `reservoir_skip_next` | `ReservoirSkipNext` |
| weighted_reservoir | `weighted_reservoir_offer` | `WeightedReservoirOffer` |
| stratified | `stratified` | `Stratified` |
| stratified | `latin_hypercube` | `LatinHypercube` |
| stratified | `latin_hypercube_centered` | `LatinHypercubeCentered` |
| stratified | `latin_hypercube_centred` (deprecated alias) | `LatinHypercubeCentred` |
| stratified | `jittered_grid` | `JitteredGrid` |

| Rust type, variant or constant | Go name |
|---|---|
| `f32`, `f64` | `float32`, `float64` |
| `Float` | `Float` (type set; math helpers are internal) |
| `RandomSource::next_u64` | `RandomSource.NextU64` |
| `Error` | `error` interface, with the three concrete types below |
| `Error::InvalidInput { name, reason }` | `*InvalidInputError { Name, Reason }`, `ErrInvalidInput` |
| `Error::NoValue { reason }` | `*NoValueError { Reason }`, `ErrNoValue` |
| `Error::NoConvergence { reason }` | `*NoConvergenceError { Reason }`, `ErrNoConvergence` |
| `BELOW_ROUND_LIMIT` | `BelowRoundLimit` (64) |
| `ROUND_LIMIT` | `RoundLimit` (1000) |
| Crate version | `Version` |

The API is unit-neutral. Locations, scales and samples have quantity units; rates have inverse units; probabilities, shapes and degrees of freedom are dimensionless. Standard normals, uniform coordinates, sphere/ball points, trials, counts and indices are dimensionless. Covariances have squared quantity units; Cholesky factors have quantity units. Alias weights share a unit; weighted-reservoir keys have inverse-weight units.

## Von Mises directions

`VonMises[T](location, concentration T, rng RandomSource) (T, error)` gives a random direction on a circle. It is a native port of the Rust function `von_mises`. `location` is the preferred angle in radians and must be finite. `concentration` has no unit; it must be finite, at least 0 and at most `MaxConcentration` (1e15). Concentration 0 gives any direction with equal chance. The result is an angle in radians above -pi and at most pi. A bad input gives an `InvalidInputError` with the name `location` or `concentration`, before any word is drawn. If no try is accepted in 10000 tries, the error is a `NoConvergenceError`. The test `TestVonMisesMeanCosMatchesReference` compares the mean of cos with `tests/fixtures/von_mises.tsv` within 5 standard errors. The example `ExampleVonMises` shows a call and an error.

```go
angle, err := sampling.VonMises(1.0, 2.0, rng) // angle in radians
```

## Errors

A nil error means success. Inputs are checked in argument order before draws. Check errors: a later sampling failure can leave partial buffer results.

| Sentinel for `errors.Is` | Type for `errors.As` | Rust `Display` / Go `Error()` text |
|---|---|---|
| `ErrInvalidInput` | `*InvalidInputError` | `invalid input {name}: {reason}` |
| `ErrNoValue` | `*NoValueError` | `no value: {reason}` |
| `ErrNoConvergence` | `*NoConvergenceError` | `no convergence: {reason}` |

`InvalidInputError` exposes `Name` and `Reason`; the other types expose `Reason`. Classify even wrapped errors with `errors.Is(err, sampling.ErrInvalidInput)`. Read fields with `var detail *sampling.InvalidInputError` and `errors.As(err, &detail)`; likewise for the other types. Error names and reasons follow Rust. `NoValueError` means an unrepresentable result; `NoConvergenceError` means a round limit, including a broken source.

## Results and bits

Go follows the Rust steps, but Go's `math` transcendental algorithms differ from `libm`; `float32` transcendental operations use `float64` before rounding. Results can differ in the last bits and are not guaranteed bit-identical to Rust.

Go tests hold every result within each fixture row's tolerance, with the same bounds as Rust: route O uses `|y - o| <= k * eps * scale` (zero bounds require exact bits), route X uses `|y - x| <= k * eps * scale + |x - o|`, and integers compare exactly. Products feeding a sum are written `T(x*y) + z`, explicitly rounding to `T` to prevent architecture-dependent FMA (fused multiply-add).

## Tests

Tests replay `tests/fixtures/values.tsv`, `values_f32.tsv`, `integers.tsv`, and these `tests/data/` tables: `alias_float.tsv`, `poisson_binomial.tsv`, `hypergeometric.tsv`, `multinomial.tsv`, `normal_truncated.tsv`, `normal_truncated_f32.tsv`, `multivariate_normal.tsv`, `multivariate_normal_f32.tsv`, `sphere.tsv`, `sphere_f32.tsv`, `dirichlet.tsv`, `dirichlet_f32.tsv`, `stratified_grid.tsv`, `stratified_grid_f32.tsv`, `reservoir_skip.tsv`. Properties check support, moments, frequencies, repeatability, errors and rejection limits.

Run `nice -n 10 tools/gate.sh` at the root. Its Go steps check standard-library-only dependencies and run these commands (golangci-lint uses `go/.golangci.yml`):

```sh
cd go
go build ./...
gofumpt -l .
goimports -l .
go vet ./...
staticcheck ./...
golangci-lint run ./...
CGO_ENABLED=1 go test -race -count=1 ./...
CGO_ENABLED=1 go test -run '^$' -bench . -benchtime 1x ./...
for pair in linux/arm64 darwin/arm64 windows/amd64 js/wasm linux/s390x; do
  CGO_ENABLED=0 GOOS=${pair%/*} GOARCH=${pair#*/} go build ./...
done
CGO_ENABLED=0 GOOS=linux GOARCH=s390x go vet ./...
```

Format commands must print nothing. The gate skips unavailable optional tools and uses non-race tests without a C compiler. The s390x target checks big-endian builds and vet. Focused checks: `cd go && go test -race -run 'Example|Docs' -v ./...`.

## Example

[go/example_test.go](../go/example_test.go) checks five examples: `ExampleUniformOpen`, `ExampleAliasBuild`, `ExampleStandardNormal`, `ExampleNormalTruncated`, `Example_errors`. Floats print to 10 significant digits; integers print exactly. Arguments and source words come from the first successful fixture rows (`values.tsv`, `integers.tsv` for AliasBuild, `tests/data/normal_truncated.tsv` for NormalTruncated); errors use the first exponential error, `InvalidInput:rate`. Seeded examples repeat `go/replay_test.go` with seed 1.

These excerpts need `sampling`, `fmt` and (for errors) `errors` imports. Document tests keep them and their combined output equal to the marked examples.

```go
value := sampling.UniformOpen[float64](0)
fmt.Printf("uniform_open %.10g\n", value)
```

```go
// Invalid input is rejected before drawing, so no source is needed here.
_, err := sampling.Exponential[float64](0, nil)
fmt.Printf("invalid input: %t\n", errors.Is(err, sampling.ErrInvalidInput))
var detail *sampling.InvalidInputError
if errors.As(err, &detail) {
	fmt.Printf("argument %s: %s\n", detail.Name, detail.Reason)
}
fmt.Printf("%v\n", err)
```

<!-- expected output of go/example_test.go -->
```text
uniform_open 1.110223025e-16
invalid input: true
argument rate: must be finite and positive
invalid input rate: must be finite and positive
```

## cgo package

Import `ricemath.com/sampling/cgo` as `samplingcgo`. First build the Rust static library from the repository root:

```sh
cargo build --release -p ricemath-sampling-capi
```

The optional package calls the C library and gives the Rust results for the same random words. It requires cgo, a C compiler and the static library at `target/release/libricemath_sampling_capi.a`; the supplied linker flags target a Unix host. Float functions use `float64`, with `F32` suffixes for `float32`. Integer buffers use `uint64`; `Shuffle` shuffles `[]uint64`. The package documentation lists functions available only in pure Go.

Pass a `sampling.RandomSource` and separate source state and mutable buffers for concurrent calls. Buffers borrowed by C must not overlap. Each call owns its error record and maps Rust errors to the `sampling` error types, preserving input names and reasons. A panic in `NextU64` is recovered at the callback boundary and resumed after C returns. The integer callback cannot return NaN: after a panic it supplies zero words until the bounded sampler returns.

With `CGO_ENABLED=0`, only the package documentation is built; use `sampling` for portable builds. Choose pure Go by default for portability and to avoid callback overhead. Choose `samplingcgo` when the exact Rust result matters.

One run on Intel Xeon E5-2650 v4, using the first valid fixture row of each function:

| Benchmark | ns/op |
|---|---:|
| UniformOpenGo | 1039 |
| UniformOpenCgo | 22666 |
| StratifiedGo | 1203 |
| StratifiedCgo | 13072 |

Command: `cd go && go test -run '^$' -bench . -benchtime 1x ./cgo/`. These single-iteration measurements include first-call overhead and are smoke benchmarks, not stable throughput estimates. Stratified uses the first valid row's one-element output; larger buffers add one Go callback per random word.

Agreement tests replay 1,105 `values.tsv` rows and 1,090 `values_f32.tsv` rows. Respectively 1,046 and 1,025 value rows have identical Go and cgo bits; all successful rows meet the oracle and pairwise bounds. Integer and buffer calls, eight concurrent callers, and callback panic recovery are also tested in `go/cgo/samplingcgo_test.go`.

`LatinHypercubeCentered[T]` supports `float32` and `float64`.
`LatinHypercubeCentred[T]` is a deprecated forwarding alias for both precisions.
