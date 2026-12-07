//! Slice inputs: the Python buffer protocol first, then the sequence form that ctypes accepts.

use pyo3::buffer::PyBuffer;
use pyo3::prelude::*;

/// Read a sequence of unsigned 64-bit integers. A buffer of item format `Q` (or `L` of 8 bytes)
/// is copied through the buffer protocol; any other object (a list, or a buffer of another item
/// format) is read item by item, as `(c_uint64 * len(source))(*source)` does, so a float item
/// raises `TypeError` as in the ctypes layer.
pub(crate) fn read_u64(source: &Bound<'_, PyAny>) -> PyResult<Vec<u64>> {
    if let Ok(buffer) = PyBuffer::<u64>::get(source) {
        return buffer.to_vec(source.py());
    }
    source.try_iter()?.map(|item| item?.extract::<u64>()).collect()
}
