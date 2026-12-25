//! Source module `directional`: `von_mises` with its `_f32` form, as
//! `pyrmathsampling._functions.PUBLIC`.

use pyo3::prelude::*;
use ricemath_sampling::directional;

use crate::source::run;

/// One von Mises draw in the f64 and the f32 form, with the C argument names for the status.
macro_rules! draw {
    ($doc:literal, $name:ident, $t:ty) => {
        #[doc = $doc]
        #[pyfunction]
        #[pyo3(signature = (location, concentration, rng))]
        fn $name(location: $t, concentration: $t, rng: &Bound<'_, PyAny>) -> PyResult<$t> {
            run(
                rng,
                &["location", "concentration", "next_u64", "ctx", "out"],
                |source| directional::von_mises::<$t, _>(location, concentration, source),
            )
        }
    };
}

draw!("Draw a von Mises angle in radians.", von_mises, f64);
draw!(
    "Draw a von Mises angle in radians, single precision.",
    von_mises_f32,
    f32
);

/// Add the functions of this source module.
pub(crate) fn register(module: &Bound<'_, PyModule>) -> PyResult<()> {
    module.add_function(wrap_pyfunction!(von_mises, module)?)?;
    module.add_function(wrap_pyfunction!(von_mises_f32, module)?)?;
    Ok(())
}
