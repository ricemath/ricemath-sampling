package sampling

// Version is the version of the Rust crate ported by this package.
const Version = "0.1.1"

// Float permits either supported floating-point representation, including named types.
type Float interface{ ~float32 | ~float64 }
