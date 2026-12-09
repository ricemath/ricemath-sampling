// Package sampling provides random samplers for float32 and float64.
// It ports the Rust crate ricemath-sampling in this repository.
// The API is unit-neutral: locations, scales, and samples have the quantity’s
// unit; rates have its inverse unit; probabilities, shapes, and degrees of
// freedom are dimensionless.
package sampling

// Version is the version of the Rust crate ported by this package.
const Version = "0.1.1"

// Float permits either supported floating-point representation, including named types.
type Float interface{ ~float32 | ~float64 }
