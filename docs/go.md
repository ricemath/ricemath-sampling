# Go library

`go/` is a pure Go port of every public sampling function of the Rust crate.
The caller supplies the random words and output buffers. The package uses only
the Go standard library. Nothing is published.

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
| 9: cgo package | Planned |

## Use

The module path is `github.com/ricemath/ricemath-sampling-rust/go`; the package
name is `sampling`. Use Go 1.24 or newer. There are no third-party modules,
`require` directives or `go.sum` in the library module.

Until publication, use a local clone. In your application's `go.mod`, add the
following, replacing `/absolute/path/to/clone` with the clone's location:

```go
require github.com/ricemath/ricemath-sampling-rust/go v0.0.0

replace github.com/ricemath/ricemath-sampling-rust/go => /absolute/path/to/clone/go
```

Import the module path in your Go code:

```go
import "github.com/ricemath/ricemath-sampling-rust/go"
```

Use `sampling.UniformOpen[float32](bits)` or
`sampling.UniformOpen[float64](bits)` to choose a representation. The type set
`Float` is `~float32 | ~float64`, so named types with these underlying types also
work. Most functions infer the type from their arguments; functions with no
floating-point argument, such as `StandardNormal`, need an explicit type.

Implement `RandomSource` with `NextU64() uint64` to supply independent uniform
64-bit words. Source quality determines sample quality. `UniformOpen` takes a
word directly, and table construction draws no words. The package supplies no
production random generator. Use separate sources and mutable buffers for
concurrent calls; the package keeps no shared sampling state.

## API

Function arguments follow the Rust order. Go slices replace Rust slices, `int`
replaces `usize`, and pointers such as `*uint64`, `*int` and `*T` replace mutable
scalar references. `Shuffle` accepts a slice of any element type. A fallible
scalar call returns its value and `error`; a buffer call returns `error`.
`ReservoirSkipNext` returns `(skip, slot, error)` and updates `*w` on success.
`UniformOpen` and `UniformFine` return a value without an error.

The tables map every Rust function, public type and error variant to Go.
Function names in the first column are relative to their Rust module.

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
| stratified | `latin_hypercube_centred` | `LatinHypercubeCentred` |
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

The API is unit-neutral: locations, scales and samples have the unit of the
quantity, rates have its inverse unit, and probabilities, shapes and degrees of
freedom are dimensionless. Standard normals, uniform coordinates, sphere and
ball points, trials, counts and indices are dimensionless. A covariance matrix
has squared quantity units; its Cholesky factor has quantity units. Alias
weights share a common unit, with dimensionless selection probabilities.
Weighted reservoir items retain caller units; keys have inverse-weight units.

The caller allocates buffers. Retain alias thresholds, aliases and total together;
float alias construction also requires a `scaled` slice. Initialize a uniform
reservoir's `seen` to zero, a weighted reservoir's length to zero, and retain
these values and buffers between offers. For skip sampling, obtain `w` from
`ReservoirSkipStart` and retain it for `ReservoirSkipNext`. Matrix buffers are
row-major; Latin hypercube coordinates are point-major. See the Go function
comments for parameter domains, buffer lengths and draw order.

## Errors

A nil error means success. Inputs are checked in argument order before draws;
the first invalid input supplies the name. Some algorithms can leave partial
buffer results on a later sampling failure, so always check the error.

| Sentinel for `errors.Is` | Type for `errors.As` | Rust `Display` / Go `Error()` text |
|---|---|---|
| `ErrInvalidInput` | `*InvalidInputError` | `invalid input {name}: {reason}` |
| `ErrNoValue` | `*NoValueError` | `no value: {reason}` |
| `ErrNoConvergence` | `*NoConvergenceError` | `no convergence: {reason}` |

`InvalidInputError` exposes `Name` and `Reason`; the other types expose `Reason`.
Use `errors.Is(err, sampling.ErrInvalidInput)` to classify an error, including
one wrapped with `%w`. To read its fields, declare
`var detail *sampling.InvalidInputError`, then call `errors.As(err, &detail)`.
The other two types work the same way. `NoValueError` describes an unrepresentable
result; `NoConvergenceError` describes a round limit, including a broken source
whose words always cause rejection. Error names and reasons follow Rust.

## Results and bits

The Go functions take the steps of the Rust code. However, the transcendental
functions in Go's `math` package use different algorithms from Rust's `libm`,
and Go evaluates the `float32` transcendental functions in `float64` before
rounding. Go results can differ from Rust results in the last bits; they are
not guaranteed bit-identical to Rust.

The Go tests hold every result within each fixture row's tolerance, using the
same bounds as the Rust tests. For route O the bound is
`|y - o| <= k * eps * scale`; a zero bound requires exact bits. Route X uses
`|y - x| <= k * eps * scale + |x - o|`. Integer replays compare exactly.
Products that feed a sum are written `T(x*y) + z`, with explicit rounding to
`T`, so no architecture fuses them into an FMA (fused multiply-add).

## Tests

The Go tests replay `tests/fixtures/values.tsv`, `values_f32.tsv` and
`integers.tsv`. They also replay these tables under `tests/data/`:
`alias_float.tsv`, `poisson_binomial.tsv`, `hypergeometric.tsv`, `multinomial.tsv`,
`normal_truncated.tsv`, `normal_truncated_f32.tsv`, `multivariate_normal.tsv`,
`multivariate_normal_f32.tsv`, `sphere.tsv`, `sphere_f32.tsv`, `dirichlet.tsv`,
`dirichlet_f32.tsv`, `stratified_grid.tsv`, `stratified_grid_f32.tsv` and
`reservoir_skip.tsv`. Property tests check support, moments, frequencies,
repeatability, argument errors and rejection limits.

From the repository root, run `nice -n 10 tools/gate.sh`. Its Go steps build
and vet the module, check that it has no external dependencies, check formatting
with gofumpt and goimports, run staticcheck and golangci-lint using
`go/.golangci.yml`, run race tests and one iteration of each benchmark, then
cross-build five targets. Equivalent Go commands are:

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

Both format commands must print nothing. The gate skips optional tools when
unavailable and uses non-race tests if a C compiler is absent. The s390x build
and vet check the big-endian target. To run just the checked examples and this
document's tests: `cd go && go test -race -run 'Example|Docs' -v ./...`.

## Example

[go/example_test.go](../go/example_test.go) contains five executable examples:
`ExampleUniformOpen`, `ExampleAliasBuild`, `ExampleStandardNormal`,
`ExampleNormalTruncated` and `Example_errors`. Each prints values to 10
significant digits and has an output block checked by `go test` (integer table
values print exactly). They use the arguments and source words of the first
successful fixture row for each function; the error example uses the first
`exponential` error row, `InvalidInput:rate`. AliasBuild's row is in
`integers.tsv`; NormalTruncated's row is in `tests/data/normal_truncated.tsv`.
The seeded examples use the test source from `go/replay_test.go` with seed 1.

The following two excerpts need the `sampling`, `fmt` and (for errors) `errors`
imports shown in the example file. The document tests keep each excerpt and
the combined output below equal to the marked examples.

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
