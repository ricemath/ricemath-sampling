//! Source module `inversion`: `exponential`, `weibull`, `gumbel`, `logistic`, `cauchy` and
//! `pareto`, each with its `_f32` form, as `pyrmathsampling._functions.PUBLIC`.

use pyo3::prelude::*;
use ricemath_sampling::inversion;

use crate::source::run;

/// One draw function in the f64 and the f32 form, with the C argument names for the status.
macro_rules! draw {
    ($doc:literal, $f64:ident, $f32:ident, $core:ident $(, $p:ident)*) => {
        draw!(@one $doc, $f64, f64, $core $(, $p)*);
        draw!(@one $doc, $f32, f32, $core $(, $p)*);
    };
    (@one $doc:literal, $name:ident, $t:ty, $core:ident $(, $p:ident)*) => {
        #[doc = $doc]
        #[pyfunction]
        #[pyo3(signature = ($($p,)* rng))]
        fn $name($($p: $t,)* rng: &Bound<'_, PyAny>) -> PyResult<$t> {
            run(rng, &[$(stringify!($p),)* "next_u64", "ctx", "out"], |source| {
                inversion::$core::<$t, _>($($p,)* source)
            })
        }
    };
}

draw!("Draw an exponential sample.", exponential, exponential_f32, exponential, rate);
draw!("Draw a weibull sample.", weibull, weibull_f32, weibull, shape, scale);
draw!("Draw a gumbel sample.", gumbel, gumbel_f32, gumbel, location, scale);
draw!("Draw a logistic sample.", logistic, logistic_f32, logistic, location, scale);
draw!("Draw a cauchy sample.", cauchy, cauchy_f32, cauchy, location, scale);
draw!("Draw a pareto sample.", pareto, pareto_f32, pareto, shape, scale);

/// Add the functions of this source module.
pub(crate) fn register(module: &Bound<'_, PyModule>) -> PyResult<()> {
    module.add_function(wrap_pyfunction!(exponential, module)?)?;
    module.add_function(wrap_pyfunction!(exponential_f32, module)?)?;
    module.add_function(wrap_pyfunction!(weibull, module)?)?;
    module.add_function(wrap_pyfunction!(weibull_f32, module)?)?;
    module.add_function(wrap_pyfunction!(gumbel, module)?)?;
    module.add_function(wrap_pyfunction!(gumbel_f32, module)?)?;
    module.add_function(wrap_pyfunction!(logistic, module)?)?;
    module.add_function(wrap_pyfunction!(logistic_f32, module)?)?;
    module.add_function(wrap_pyfunction!(cauchy, module)?)?;
    module.add_function(wrap_pyfunction!(cauchy_f32, module)?)?;
    module.add_function(wrap_pyfunction!(pareto, module)?)?;
    module.add_function(wrap_pyfunction!(pareto_f32, module)?)?;
    Ok(())
}
