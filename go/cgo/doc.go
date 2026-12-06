// Package samplingcgo calls the Rust samplers through the C static library.
// It requires cgo and target/release/libricemath_sampling_capi.a; the pure Go
// sampling package is the default. Float samplers cover float64 and F32 forms;
// integer buffers use uint64 and alias indices use uint32. Shuffle covers uint64.
// Pure Go only: AliasWeightsFromFloat, AliasBuildFloat, Poisson, Binomial,
// Hypergeometric, Multinomial, Dirichlet, FisherF, NormalTruncated, NormalBetween,
// CholeskyLower, MultivariateNormal, UnitSphere, UnitBall, ReservoirSkipStart,
// ReservoirSkipNext, LatinHypercubeCentered (deprecated alias LatinHypercubeCentred), and JitteredGrid.
package samplingcgo
