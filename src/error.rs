//! The error type of every function, and the helper that makes an input error.
//!
//! Design point G4 (`PLAN.md`). A function checks its inputs first, in the order of its
//! arguments (a slice element by element), draws no random number and changes no output
//! before they pass. The first input that fails is the name in the error.

use core::fmt;

/// Why a function gave no value.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Error {
    /// An input is not valid: NaN, infinite where a finite value is needed, outside its
    /// domain, or a slice of the wrong length.
    InvalidInput {
        /// The name of the argument, as in the signature (`"n"`, `"items"`, `"rate"`,
        /// `"scale"`, `"p"`, `"weights"`, ...).
        name: &'static str,
        /// What is wrong.
        reason: &'static str,
    },
    /// The inputs are valid, but the sample has no finite value of the type (for example a
    /// result above the largest value of the type).
    NoValue {
        /// Why.
        reason: &'static str,
    },
    /// A rejection loop did not accept within its stated round limit (a probability below
    /// `2^-60` for a good random source; a broken source, for example one that gives the
    /// same word each time, ends here and not in an endless loop).
    NoConvergence {
        /// Which iteration.
        reason: &'static str,
    },
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidInput { name, reason } => write!(f, "invalid input {name}: {reason}"),
            Self::NoValue { reason } => write!(f, "no value: {reason}"),
            Self::NoConvergence { reason } => write!(f, "no convergence: {reason}"),
        }
    }
}

impl core::error::Error for Error {}

/// The error of an input that is not valid.
pub(crate) fn invalid(name: &'static str, reason: &'static str) -> Error {
    Error::InvalidInput { name, reason }
}

#[cfg(test)]
mod tests {
    use super::{Error, invalid};

    #[test]
    fn invalid_names_the_argument() {
        assert_eq!(
            invalid("p", "x"),
            Error::InvalidInput {
                name: "p",
                reason: "x"
            }
        );
    }

    #[cfg(feature = "std")]
    #[test]
    fn errors_display() {
        use std::string::ToString;
        let e = Error::InvalidInput {
            name: "n",
            reason: "x",
        };
        assert_eq!(e.to_string(), "invalid input n: x");
        assert_eq!(Error::NoValue { reason: "r" }.to_string(), "no value: r");
        assert_eq!(
            Error::NoConvergence { reason: "r" }.to_string(),
            "no convergence: r"
        );
        let e: &dyn core::error::Error = &e;
        assert!(e.source().is_none());
    }
}
