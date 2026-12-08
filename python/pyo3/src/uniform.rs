//! Source module `uniform`: `uniform_open`, `uniform_fine`, `uniform_below` and `shuffle`, each
//! with its `_f32` form, as `pyrmathsampling._functions.PUBLIC`.

use pyo3::prelude::*;
use pyo3::types::PySlice;
use ricemath_sampling::uniform::{shuffle as core_shuffle, uniform_below as core_below};
use ricemath_sampling::uniform::{uniform_fine as core_fine, uniform_open as core_open};

use crate::buffer::read_u64;
use crate::source::run;

/// Convert one word to an open uniform sample; pure math, so the GIL is released.
#[pyfunction]
#[pyo3(signature = (bits))]
fn uniform_open(py: Python<'_>, bits: u64) -> f64 {
    py.detach(|| core_open::<f64>(bits))
}

/// Convert one word to an open uniform sample of width f32; the GIL is released.
#[pyfunction]
#[pyo3(signature = (bits))]
fn uniform_open_f32(py: Python<'_>, bits: u64) -> f32 {
    py.detach(|| core_open::<f32>(bits))
}

/// Draw a fine uniform sample; rng is a callable or iterator.
#[pyfunction]
#[pyo3(signature = (rng))]
fn uniform_fine(rng: &Bound<'_, PyAny>) -> PyResult<f64> {
    run(rng, &["next_u64", "ctx", "out"], |source| {
        Ok(core_fine::<f64, _>(source))
    })
}

/// Draw a fine uniform sample of width f32; rng is a callable or iterator.
#[pyfunction]
#[pyo3(signature = (rng))]
fn uniform_fine_f32(rng: &Bound<'_, PyAny>) -> PyResult<f32> {
    run(rng, &["next_u64", "ctx", "out"], |source| {
        Ok(core_fine::<f32, _>(source))
    })
}

/// Draw an unbiased integer in [0, n).
#[pyfunction]
#[pyo3(signature = (n, rng))]
fn uniform_below(n: u64, rng: &Bound<'_, PyAny>) -> PyResult<u64> {
    run(rng, &["n", "next_u64", "ctx", "out"], |source| {
        core_below(n, source)
    })
}

/// Draw an unbiased integer in [0, n) (the same core call as `uniform_below`).
#[pyfunction]
#[pyo3(signature = (n, rng))]
fn uniform_below_f32(n: u64, rng: &Bound<'_, PyAny>) -> PyResult<u64> {
    uniform_below(n, rng)
}

/// Shuffle items in place; as the ctypes layer, the result is written back with `items[:] = ...`
/// before a callback or core error is raised.
#[pyfunction]
#[pyo3(signature = (items, rng))]
fn shuffle(items: &Bound<'_, PyAny>, rng: &Bound<'_, PyAny>) -> PyResult<()> {
    let mut values = read_u64(items)?;
    let mut failure = None;
    let result = run(rng, &["items", "items_len", "next_u64", "ctx"], |source| {
        let outcome = core_shuffle(&mut values, source);
        failure = source.take_failure();
        outcome
    });
    items.set_item(PySlice::full(items.py()), values)?;
    if let Some(error) = failure {
        return Err(error);
    }
    result
}

/// Shuffle items in place (the same core call as `shuffle`).
#[pyfunction]
#[pyo3(signature = (items, rng))]
fn shuffle_f32(items: &Bound<'_, PyAny>, rng: &Bound<'_, PyAny>) -> PyResult<()> {
    shuffle(items, rng)
}

/// Add the functions of this source module.
pub(crate) fn register(module: &Bound<'_, PyModule>) -> PyResult<()> {
    module.add_function(wrap_pyfunction!(uniform_open, module)?)?;
    module.add_function(wrap_pyfunction!(uniform_open_f32, module)?)?;
    module.add_function(wrap_pyfunction!(uniform_fine, module)?)?;
    module.add_function(wrap_pyfunction!(uniform_fine_f32, module)?)?;
    module.add_function(wrap_pyfunction!(uniform_below, module)?)?;
    module.add_function(wrap_pyfunction!(uniform_below_f32, module)?)?;
    module.add_function(wrap_pyfunction!(shuffle, module)?)?;
    module.add_function(wrap_pyfunction!(shuffle_f32, module)?)?;
    Ok(())
}
