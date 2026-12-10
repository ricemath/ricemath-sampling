# sampling

[![Go Reference](https://pkg.go.dev/badge/ricemath.com/sampling.svg)](https://pkg.go.dev/ricemath.com/sampling)

Package `sampling` calculates random samples: uniform draws, shuffles, inversion, normal, gamma-family and discrete samplers, alias tables, subset and reservoir sampling, and stratified designs. It is a port of the Rust crate of this repository. The caller supplies the random words and the buffers.

## Install

```sh
go get ricemath.com/sampling@latest
```

Use Go 1.24 or later. The package is pure Go. It needs no cgo and no other module.

## Example

```go
package main

import (
	"fmt"

	sampling "ricemath.com/sampling"
)

func main() {
	value := sampling.UniformOpen[float64](0)
	fmt.Printf("uniform_open %.10g\n", value)
}
```

```text
uniform_open 1.110223025e-16
```

## Functions

| Name | Use |
|---|---|
| `UniformOpen`, `UniformFine`, `UniformBelow` | Uniform numbers and integers. |
| `Shuffle` | Shuffle a slice. |
| `Exponential`, `Weibull`, `Gumbel`, `Logistic`, `Cauchy`, `Pareto` | Samplers by inversion. |
| `StandardNormal`, `Normal`, `NormalTail`, `NormalTruncated`, `NormalBetween` | Normal samplers. |
| `CholeskyLower`, `MultivariateNormal` | Multivariate normal samples. |
| `UnitSphere`, `UnitBall` | Points on and in the unit sphere. |
| `Gamma`, `Beta`, `ChiSquared`, `StudentT`, `Dirichlet`, `FisherF` | Gamma-family samplers. |
| `Bernoulli`, `BernoulliRatio`, `Geometric`, `Poisson`, `Binomial`, `Hypergeometric`, `Multinomial` | Discrete samplers. |
| `AliasBuild`, `AliasSample`, `AliasWeightsFromFloat`, `AliasBuildFloat` | Alias tables. |
| `ChooseSorted`, `ReservoirOffer`, `ReservoirSkipStart`, `ReservoirSkipNext`, `WeightedReservoirOffer` | Subset and reservoir sampling. |
| `Stratified`, `LatinHypercube`, `LatinHypercubeCentered`, `LatinHypercubeCentred`, `JitteredGrid` | Stratified designs. |
| `Float` | Type set `~float32 \| ~float64`. |
| `RandomSource` | Interface with `NextU64() uint64`. |
| `Version` | Version of the Rust crate. |

## Errors

A nil error means success. The package checks the inputs in argument order before it draws. Use `errors.Is` with `ErrInvalidInput`, `ErrNoValue` and `ErrNoConvergence`. Use `errors.As` with `*InvalidInputError`, `*NoValueError` and `*NoConvergenceError` to read the fields.

## Accuracy

Go `math` functions differ from `libm` of the Rust crate. Results can differ in the last bits. They are not bit-identical to Rust. The tests hold every result within the tolerance of each fixture row.

## Versions

Each release is the git tag `go/vX.Y.Z`. The version is the version of the Rust crate. Version v0 makes no stability promise. See [CHANGELOG.md](CHANGELOG.md).

## Documentation

- https://pkg.go.dev/ricemath.com/sampling
- https://github.com/ricemath/ricemath-sampling/blob/HEAD/docs/go.md

## Licence

MIT OR Apache-2.0. See [LICENSE-MIT](LICENSE-MIT) and [LICENSE-APACHE](LICENSE-APACHE).
