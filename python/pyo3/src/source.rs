//! The Python random source and the call frame that every sampling function shares.

use pyo3::exceptions::PyOverflowError;
use pyo3::prelude::*;
use ricemath_sampling::Error;
use ricemath_sampling::uniform::RandomSource;

/// The word that the ctypes callback gives after a failure (as `_functions.draw`).
const FAILED_WORD: u64 = 1 << 63;

/// A Python random source: a callable or an iterator of unsigned 64-bit words.
///
/// As the ctypes callback, a failed draw gives `1 << 63` and keeps the first exception; the
/// caller raises it after the core call.
pub(crate) struct PySource<'a, 'py> {
    /// The `rng` argument.
    rng: &'a Bound<'py, PyAny>,
    /// The first exception of the callback.
    failure: Option<PyErr>,
}

impl<'a, 'py> PySource<'a, 'py> {
    /// A source that reads `rng`.
    pub(crate) fn new(rng: &'a Bound<'py, PyAny>) -> Self {
        Self { rng, failure: None }
    }

    /// One word: `rng()` or `next(rng)`, then `operator.index` and the range check.
    fn word(&self) -> PyResult<u64> {
        let py = self.rng.py();
        let value = if self.rng.is_callable() {
            self.rng.call0()?
        } else {
            py.import("builtins")?.getattr("next")?.call1((self.rng,))?
        };
        let word = py.import("operator")?.getattr("index")?.call1((value,))?;
        word.extract::<u64>().map_err(|_| {
            PyOverflowError::new_err("random source words must be unsigned 64-bit integers")
        })
    }

    /// The first exception of the callback, if there was one.
    pub(crate) fn take_failure(&mut self) -> Option<PyErr> {
        self.failure.take()
    }
}

impl RandomSource for PySource<'_, '_> {
    fn next_u64(&mut self) -> u64 {
        match self.word() {
            Ok(word) => word,
            Err(error) => {
                if self.failure.is_none() {
                    self.failure = Some(error);
                }
                FAILED_WORD
            }
        }
    }
}

/// Run one core call with a Python source. A callback exception comes first, then the core error
/// with the status that the C function gives for the C argument names `inputs`.
pub(crate) fn run<'a, 'py, T>(
    rng: &'a Bound<'py, PyAny>,
    inputs: &[&str],
    operation: impl FnOnce(&mut PySource<'a, 'py>) -> Result<T, Error>,
) -> PyResult<T> {
    let mut source = PySource::new(rng);
    let result = operation(&mut source);
    if let Some(failure) = source.take_failure() {
        return Err(failure);
    }
    result.map_err(|error| crate::core_error(rng.py(), &error, inputs))
}
