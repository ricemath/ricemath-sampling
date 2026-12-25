//! The Python module `pyrmathsampling._native_pyo3`: the sampling crate through pyo3.
//!
//! Part (a) holds the exception classes only. They have the names, the bases, the fields and the
//! status numbers of `python/pyrmathsampling/_errors.py`, and a core error maps to the class that
//! the ctypes layer raises for the same C status. The sampling functions are grouped by source
//! module, one Rust module each, with the names and parameter names of the ctypes package.

mod buffer;
mod directional;
mod inversion;
mod keep;
mod source;
mod uniform;

use pyo3::exceptions::{PyArithmeticError, PyException, PyValueError};
use pyo3::prelude::*;
use pyo3::sync::PyOnceLock;
use pyo3::types::{PyDict, PyTuple, PyType};
use ricemath_sampling::Error;

/// The full name of the module; the classes give it as `__module__`.
const MODULE: &str = "pyrmathsampling._native_pyo3";

/// The names of the C error kinds, indexed by kind (as `rm_sampling_error_kind_name`).
const KIND_NAMES: [&str; 7] = [
    "ok",
    "invalid_input",
    "no_value",
    "no_convergence",
    "null_pointer",
    "panic",
    "unknown_error",
];

/// The classes of the kinds 1 to 6 in kind order; `true` adds `ValueError` as the second base,
/// `false` adds `ArithmeticError` (as `_errors.py`).
const CLASSES: [(&str, bool); 6] = [
    ("InvalidInputError", true),
    ("NoValueError", false),
    ("NoConvergenceError", false),
    ("NullPointerError", true),
    ("PanicError", false),
    ("UnknownError", false),
];

/// The numeric detail fields in the bit order of the C detail; the core errors set none of them.
const DETAIL_FIELDS: [&str; 5] = ["expected", "found", "index", "expected_value", "found_value"];

/// `SamplingError` and then the classes of the kinds 1 to 6, made once per interpreter.
static CLASS_TUPLE: PyOnceLock<Py<PyTuple>> = PyOnceLock::new();

/// Make one class with `type(name, bases, namespace)`.
fn make_class<'py>(
    py: Python<'py>,
    name: &str,
    bases: &Bound<'py, PyTuple>,
    doc: &str,
) -> PyResult<Bound<'py, PyAny>> {
    let namespace = PyDict::new(py);
    namespace.set_item("__module__", MODULE)?;
    namespace.set_item("__doc__", doc)?;
    py.get_type::<PyType>().call1((name, bases, namespace))
}

/// Make `SamplingError` and the six kind classes.
fn build_classes(py: Python<'_>) -> PyResult<Py<PyTuple>> {
    let exception = PyTuple::new(py, [py.get_type::<PyException>()])?;
    let base = make_class(
        py,
        "SamplingError",
        &exception,
        "A C failure with its argument position, text and marked numeric fields.",
    )?;
    let mut classes = Vec::with_capacity(CLASSES.len() + 1);
    classes.push(base.clone());
    for (name, value_error) in CLASSES {
        let second = if value_error {
            py.get_type::<PyValueError>()
        } else {
            py.get_type::<PyArithmeticError>()
        };
        let bases = PyTuple::new(py, [base.clone(), second.into_any()])?;
        classes.push(make_class(py, name, &bases, "")?);
    }
    Ok(PyTuple::new(py, classes)?.unbind())
}

/// The class tuple of this interpreter.
fn classes(py: Python<'_>) -> PyResult<Bound<'_, PyTuple>> {
    CLASS_TUPLE
        .get_or_try_init(py, || build_classes(py))
        .map(|tuple| tuple.bind(py).clone())
}

/// Make the exception of a C status with the fields that `_errors.SamplingError` sets.
fn build_status_error(py: Python<'_>, status: i32, name: &str, reason: &str) -> PyResult<PyErr> {
    let kind = status & 255;
    let slot = usize::try_from(kind).unwrap_or(0);
    // As `ERRORS[(code & 255) - 1]`: kind 0 and an unknown kind give `UnknownError`.
    let index = if (1..=CLASSES.len()).contains(&slot) { slot } else { CLASSES.len() };
    let kind_name = KIND_NAMES.get(slot).copied().unwrap_or("unknown");
    let value = classes(py)?
        .get_item(index)?
        .call1((format!("{kind_name}: {name}: {reason}"),))?;
    value.setattr("status", status)?;
    value.setattr("kind", kind)?;
    value.setattr("kind_name", kind_name)?;
    value.setattr("name", name)?;
    value.setattr("reason", reason)?;
    value.setattr("position", (status >= 256).then_some((status >> 8) - 1))?;
    for field in DETAIL_FIELDS {
        value.setattr(field, py.None())?;
    }
    Ok(PyErr::from_value(value))
}

/// The exception of a C status; an error while making it is raised instead.
fn status_error(py: Python<'_>, status: i32, name: &str, reason: &str) -> PyErr {
    build_status_error(py, status, name, reason).unwrap_or_else(|error| error)
}

/// The exception of a core error, with the status that the C library gives for it: the kind,
/// plus 256 times the one-based position of the named input in `inputs` (if it is there).
fn core_error(py: Python<'_>, error: &Error, inputs: &[&str]) -> PyErr {
    let (kind, name, reason) = match *error {
        Error::InvalidInput { name, reason } => (1, name, reason),
        Error::NoValue { reason } => (2, "", reason),
        Error::NoConvergence { reason } => (3, "", reason),
        _ => (6, "", "unknown error"),
    };
    let position = if kind == 1 {
        inputs.iter().position(|&input| input == name)
    } else {
        None
    };
    let status = position
        .and_then(|p| i32::try_from(p + 1).ok())
        .map_or(kind, |p| kind + 256 * p);
    status_error(py, status, name, reason)
}

/// Test helper: raise the exception of a C status with a name and a reason.
///
/// # Errors
///
/// Always: the exception of `status`.
#[pyfunction]
#[pyo3(name = "_raise_status")]
fn raise_status(py: Python<'_>, status: i32, name: &str, reason: &str) -> PyResult<()> {
    Err(status_error(py, status, name, reason))
}

/// Test helper: raise the exception of a core error of kind 1, 2 or 3 (other kinds give the
/// non-exhaustive branch). The inputs are `("n", "rate")`; an invalid input names `"rate"` when
/// `named` is true and `"other"` when it is false.
///
/// # Errors
///
/// Always: the exception of the core error.
#[pyfunction]
#[pyo3(name = "_raise_core")]
fn raise_core(py: Python<'_>, kind: u8, named: bool) -> PyResult<()> {
    let error = match kind {
        1 => Error::InvalidInput {
            name: if named { "rate" } else { "other" },
            reason: "must be finite",
        },
        2 => Error::NoValue {
            reason: "above the largest value",
        },
        _ => Error::NoConvergence {
            reason: "round limit",
        },
    };
    Err(core_error(py, &error, &["n", "rate"]))
}

/// The module: `SamplingError`, the six kind classes, `ERRORS` (kinds 1 to 6, as `_errors.py`)
/// and the two test helpers.
#[cfg_attr(not(feature = "free-threaded"), pymodule(name = "_native_pyo3"))]
#[cfg_attr(feature = "free-threaded", pymodule(name = "_native_pyo3", gil_used = false))]
fn native_pyo3(module: &Bound<'_, PyModule>) -> PyResult<()> {
    let all = classes(module.py())?;
    module.add("SamplingError", all.get_item(0)?)?;
    for (index, (name, _)) in CLASSES.iter().enumerate() {
        module.add(*name, all.get_item(index + 1)?)?;
    }
    module.add("ERRORS", all.get_slice(1, CLASSES.len() + 1))?;
    module.add_function(wrap_pyfunction!(raise_status, module)?)?;
    module.add_function(wrap_pyfunction!(raise_core, module)?)?;
    uniform::register(module)?;
    inversion::register(module)?;
    directional::register(module)?;
    Ok(())
}
