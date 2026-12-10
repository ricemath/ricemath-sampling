// Package sampling provides random samplers for float32 and float64.
// It ports the Rust crate ricemath-sampling of the same repository.
//
// The package is pure Go. It uses the standard library only.
// It needs no cgo and no other module.
//
// # Functions
//
// The package holds uniform draws, shuffles, inversion samplers
// ([Exponential], [Weibull], [Gumbel], [Logistic], [Cauchy], [Pareto]),
// normal samplers ([StandardNormal], [Normal], [NormalTruncated],
// [MultivariateNormal], [UnitSphere], [UnitBall]), gamma-family samplers
// ([Gamma], [Beta], [ChiSquared], [StudentT], [Dirichlet], [FisherF]),
// discrete samplers ([Bernoulli], [Geometric], [Poisson], [Binomial],
// [Hypergeometric], [Multinomial]), alias tables ([AliasBuild], [AliasSample]),
// subset and reservoir sampling ([ChooseSorted], [ReservoirOffer],
// [WeightedReservoirOffer]), and stratified designs ([Stratified],
// [LatinHypercube], [JitteredGrid]).
//
// # Types
//
// [Float] is the type set ~float32 | ~float64. Named types are allowed.
// Give the type in a call such as sampling.StandardNormal[float64] when
// Go cannot infer it from the arguments.
// [RandomSource] supplies independent uniform 64-bit words through NextU64.
// The package supplies no production generator. The caller supplies buffers.
//
// The API is unit-neutral. Locations, scales and samples have the unit of the
// quantity. Rates have the inverse unit. Probabilities, shapes and degrees of
// freedom are dimensionless.
//
// # Errors
//
// Functions return an error. A nil error means success.
// The package checks the inputs in argument order before it draws.
// The error types are [InvalidInputError], [NoValueError] and
// [NoConvergenceError]. Use errors.Is with [ErrInvalidInput], [ErrNoValue]
// and [ErrNoConvergence] to classify an error. Use errors.As to read the
// fields.
//
// # Examples
//
// See the examples of this package, for example [ExampleUniformOpen] in
// example_test.go, and the file docs/go.md of the repository.
package sampling
