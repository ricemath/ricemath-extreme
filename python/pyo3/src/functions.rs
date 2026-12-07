//! The public functions of the ctypes package `pyrmextreme`, in f64 and f32 forms.
//!
//! Each function has the name, the parameter names and the defaults (none) of the ctypes function.
//! A slice input is read through the buffer protocol when its item type is the precision of the
//! function, else item by item as the ctypes layer reads it. The math runs with the GIL released.
//! A core error raises the class that the ctypes layer raises for the same C result code.

use pyo3::buffer::{Element, PyBuffer};
use pyo3::exceptions::PyValueError;
use pyo3::prelude::*;
use pyo3::types::{PyInt, PyTuple};
use ricemath_extreme::{
    Error, LMoments, Params, gev, gev_mle, gpd, gpd_mle, likelihood, lmoments, moments, pwm_fit,
    return_level, sample, threshold,
};

use crate::error_of;

/// A float type of the library: f64 or f32.
trait Number: Element + Copy + Send + Sync {
    /// Reads one item as the ctypes layer reads it with `float(item)`.
    fn read(item: &Bound<'_, PyAny>) -> PyResult<Self>;
    /// The value as a Python float.
    fn wide(self) -> f64;
}

impl Number for f64 {
    fn read(item: &Bound<'_, PyAny>) -> PyResult<Self> {
        item.extract()
    }
    fn wide(self) -> f64 {
        self
    }
}

impl Number for f32 {
    fn read(item: &Bound<'_, PyAny>) -> PyResult<Self> {
        item.extract()
    }
    fn wide(self) -> f64 {
        f64::from(self)
    }
}

/// The values of a slice input: through the buffer protocol when the item type is `T`, else item
/// by item.
fn slice_of<T: Number>(data: &Bound<'_, PyAny>) -> PyResult<Vec<T>> {
    if let Ok(buffer) = PyBuffer::<T>::get(data) {
        return buffer.to_vec(data.py());
    }
    data.try_iter()?.map(|item| T::read(&item?)).collect()
}

/// A count input: `int(value)`, and `ValueError` when it does not fit `size_t` (as the ctypes layer).
fn count_of(value: &Bound<'_, PyAny>) -> PyResult<usize> {
    let number: i128 = value.py().get_type::<PyInt>().call1((value,))?.extract()?;
    usize::try_from(number).map_err(|_| PyValueError::new_err("count must fit size_t"))
}

/// A 3 by 3 covariance input, row by row; `ValueError` for another shape (as the ctypes layer).
fn cov_of<T: Number>(cov: &Bound<'_, PyAny>) -> PyResult<[[T; 3]; 3]> {
    let rows: Vec<Vec<Bound<'_, PyAny>>> = cov
        .try_iter()?
        .map(|row| row?.try_iter()?.collect::<PyResult<Vec<_>>>())
        .collect::<PyResult<_>>()?;
    let shape_error = || PyValueError::new_err("cov must be a 3 by 3 matrix");
    let [a, b, c] = <[Vec<Bound<'_, PyAny>>; 3]>::try_from(rows).map_err(|_| shape_error())?;
    let mut out = [[T::from_zero(); 3]; 3];
    for (dst, row) in out.iter_mut().zip([a, b, c]) {
        let row = <[Bound<'_, PyAny>; 3]>::try_from(row).map_err(|_| shape_error())?;
        for (slot, item) in dst.iter_mut().zip(row.iter()) {
            *slot = T::read(item)?;
        }
    }
    Ok(out)
}

/// A zero of the float type.
trait Zero {
    /// Zero.
    fn from_zero() -> Self;
}

impl Zero for f64 {
    fn from_zero() -> Self {
        0.0
    }
}

impl Zero for f32 {
    fn from_zero() -> Self {
        0.0
    }
}

/// Runs the math with the GIL released and maps a core error to its Python class.
fn run<R: Send>(
    py: Python<'_>,
    inputs: &[&str],
    body: impl FnOnce() -> Result<R, Error> + Send,
) -> PyResult<R> {
    py.detach(body).map_err(|e| error_of(py, &e, inputs))
}

/// A tuple of the values.
fn tuple_of<'py, T: Number>(py: Python<'py>, values: &[T]) -> PyResult<Bound<'py, PyTuple>> {
    PyTuple::new(py, values.iter().map(|v| v.wide()))
}

/// A tuple of the rows of a matrix, each a tuple.
fn matrix_of<'py, T: Number, const N: usize>(
    py: Python<'py>,
    rows: &[[T; N]],
) -> PyResult<Bound<'py, PyTuple>> {
    let rows = rows
        .iter()
        .map(|row| tuple_of(py, row))
        .collect::<PyResult<Vec<_>>>()?;
    PyTuple::new(py, rows)
}

/// An instance of a dataclass of `pyrmextreme._functions`.
fn record<'py>(py: Python<'py>, class: &str, values: &[f64]) -> PyResult<Bound<'py, PyAny>> {
    PyModule::import(py, "pyrmextreme._functions")?
        .getattr(class)?
        .call1(PyTuple::new(py, values)?)
}

/// The `Params` of the ctypes layer.
fn params_of<T: Number>(py: Python<'_>, p: &Params<T>) -> PyResult<Bound<'_, PyAny>> {
    record(py, "Params", &[p.loc.wide(), p.scale.wide(), p.shape.wide()])
}

/// The `LMoments` of the ctypes layer.
fn l_moments_of<T: Number>(py: Python<'_>, m: &LMoments<T>) -> PyResult<Bound<'_, PyAny>> {
    record(
        py,
        "LMoments",
        &[m.l1.wide(), m.l2.wide(), m.l3.wide(), m.t3.wide()],
    )
}

/// Functions of numbers with a number result.
macro_rules! numbers {
    ($f:ident, $f32:ident, $m:ident::$core:ident, $($arg:ident),+) => {
        numbers! { @one $f, f64, $m::$core, $($arg),+ }
        numbers! { @one $f32, f32, $m::$core, $($arg),+ }
    };
    (@one $f:ident, $t:ty, $m:ident::$core:ident, $($arg:ident),+) => {
        #[doc = concat!("`", stringify!($m), "::", stringify!($core), "` at ", stringify!($t), ".")]
        #[pyfunction]
        #[pyo3(signature = ($($arg),+))]
        fn $f(py: Python<'_>, $($arg: $t),+) -> PyResult<f64> {
            run(py, &[$(stringify!($arg),)+ "out"], || $m::$core($($arg),+)).map(Number::wide)
        }
    };
}

/// Functions of numbers with an `LMoments` result.
macro_rules! l_moments {
    ($f:ident, $f32:ident, $m:ident::$core:ident, $($arg:ident),+) => {
        l_moments! { @one $f, f64, $m::$core, $($arg),+ }
        l_moments! { @one $f32, f32, $m::$core, $($arg),+ }
    };
    (@one $f:ident, $t:ty, $m:ident::$core:ident, $($arg:ident),+) => {
        #[doc = concat!("`", stringify!($m), "::", stringify!($core), "` at ", stringify!($t), ".")]
        #[pyfunction]
        #[pyo3(signature = ($($arg),+))]
        fn $f(py: Python<'_>, $($arg: $t),+) -> PyResult<Bound<'_, PyAny>> {
            let value = run(py, &[$(stringify!($arg),)+ "out"], || $m::$core($($arg),+))?;
            l_moments_of(py, &value)
        }
    };
}

/// Functions of numbers with three outputs, returned as a tuple.
macro_rules! gradient {
    ($f:ident, $f32:ident, $m:ident::$core:ident, $($arg:ident),+; $($out:literal),+) => {
        gradient! { @one $f, f64, $m::$core, $($arg),+; $($out),+ }
        gradient! { @one $f32, f32, $m::$core, $($arg),+; $($out),+ }
    };
    (@one $f:ident, $t:ty, $m:ident::$core:ident, $($arg:ident),+; $($out:literal),+) => {
        #[doc = concat!("`", stringify!($m), "::", stringify!($core), "` at ", stringify!($t), ".")]
        #[pyfunction]
        #[pyo3(signature = ($($arg),+))]
        fn $f(py: Python<'_>, $($arg: $t),+) -> PyResult<Bound<'_, PyTuple>> {
            let value = run(py, &[$(stringify!($arg),)+ $($out),+], || $m::$core($($arg),+))?;
            tuple_of(py, &value)
        }
    };
}

/// Functions of numbers and a 3 by 3 `cov`, with a number result.
macro_rules! variance {
    ($f:ident, $f32:ident, $m:ident::$core:ident, $($arg:ident),+) => {
        variance! { @one $f, f64, $m::$core, $($arg),+ }
        variance! { @one $f32, f32, $m::$core, $($arg),+ }
    };
    (@one $f:ident, $t:ty, $m:ident::$core:ident, $($arg:ident),+) => {
        #[doc = concat!("`", stringify!($m), "::", stringify!($core), "` at ", stringify!($t), ".")]
        #[pyfunction]
        #[pyo3(signature = ($($arg,)+ cov))]
        fn $f($($arg: $t,)+ cov: &Bound<'_, PyAny>) -> PyResult<f64> {
            let cov = cov_of::<$t>(cov)?;
            run(cov_py(), &[$(stringify!($arg),)+ "cov", "out"], || {
                $m::$core($($arg,)+ &cov)
            })
            .map(Number::wide)
        }
    };
}

/// Functions of numbers, a 3 by 3 `cov` and `z`, with a pair result.
macro_rules! interval {
    ($f:ident, $f32:ident, $m:ident::$core:ident, $($arg:ident),+) => {
        interval! { @one $f, f64, $m::$core, $($arg),+ }
        interval! { @one $f32, f32, $m::$core, $($arg),+ }
    };
    (@one $f:ident, $t:ty, $m:ident::$core:ident, $($arg:ident),+) => {
        #[doc = concat!("`", stringify!($m), "::", stringify!($core), "` at ", stringify!($t), ".")]
        #[pyfunction]
        #[pyo3(signature = ($($arg,)+ cov, z))]
        fn $f<'py>($($arg: $t,)+ cov: &Bound<'py, PyAny>, z: $t) -> PyResult<Bound<'py, PyTuple>> {
            let py = cov.py();
            let cov = cov_of::<$t>(cov)?;
            let value = run(py, &[$(stringify!($arg),)+ "cov", "z", "out"], || {
                $m::$core($($arg,)+ &cov, z)
            })?;
            tuple_of(py, &value)
        }
    };
}

/// Functions of `data` and numbers; `$conv` makes the Python result.
macro_rules! data {
    ($conv:ident, $r:ty, $f:ident, $f32:ident, $m:ident::$core:ident $(, $arg:ident)*) => {
        data! { @one $conv, $r, $f, f64, $m::$core $(, $arg)* }
        data! { @one $conv, $r, $f32, f32, $m::$core $(, $arg)* }
    };
    (@one $conv:ident, $r:ty, $f:ident, $t:ty, $m:ident::$core:ident $(, $arg:ident)*) => {
        #[doc = concat!("`", stringify!($m), "::", stringify!($core), "` at ", stringify!($t), ".")]
        #[pyfunction]
        #[pyo3(signature = (data $(, $arg)*))]
        fn $f<'py>(data: &Bound<'py, PyAny> $(, $arg: $t)*) -> PyResult<$r> {
            let py = data.py();
            let data = slice_of::<$t>(data)?;
            let value = run(py, &["data", "data_len", $(stringify!($arg),)* "out"], || {
                $m::$core(&data $(, $arg)*)
            })?;
            $conv(py, &value)
        }
    };
}

/// Functions of `data`, numbers and a trailing count `$index`.
macro_rules! data_index {
    ($conv:ident, $r:ty, $f:ident, $f32:ident, $m:ident::$core:ident $(, $arg:ident)*; $index:ident) => {
        data_index! { @one $conv, $r, $f, f64, $m::$core $(, $arg)*; $index }
        data_index! { @one $conv, $r, $f32, f32, $m::$core $(, $arg)*; $index }
    };
    (@one $conv:ident, $r:ty, $f:ident, $t:ty, $m:ident::$core:ident $(, $arg:ident)*; $index:ident) => {
        #[doc = concat!("`", stringify!($m), "::", stringify!($core), "` at ", stringify!($t), ".")]
        #[pyfunction]
        #[pyo3(signature = (data, $($arg,)* $index))]
        fn $f<'py>(
            data: &Bound<'py, PyAny>,
            $($arg: $t,)*
            $index: &Bound<'py, PyAny>,
        ) -> PyResult<$r> {
            let py = data.py();
            let data = slice_of::<$t>(data)?;
            let $index = count_of($index)?;
            let value = run(
                py,
                &["data", "data_len", $(stringify!($arg),)* stringify!($index), "out"],
                || $m::$core(&data $(, $arg)*, $index),
            )?;
            $conv(py, &value)
        }
    };
}

/// The GEV r-largest log-likelihood: `data`, the count `r`, then numbers.
macro_rules! data_count {
    ($f:ident, $t:ty) => {
        #[doc = concat!("`likelihood::gev_r_largest_log_likelihood` at ", stringify!($t), ".")]
        #[pyfunction]
        #[pyo3(signature = (data, r, loc, scale, shape))]
        fn $f(data: &Bound<'_, PyAny>, r: &Bound<'_, PyAny>, loc: $t, scale: $t, shape: $t) -> PyResult<f64> {
            let py = data.py();
            let data = slice_of::<$t>(data)?;
            let r = count_of(r)?;
            run(
                py,
                &["data", "data_len", "r", "loc", "scale", "shape", "out"],
                || likelihood::gev_r_largest_log_likelihood(&data, r, loc, scale, shape),
            )
            .map(Number::wide)
        }
    };
}

/// A Python float of a number result.
fn number<T: Number>(_: Python<'_>, value: &T) -> PyResult<f64> {
    Ok(value.wide())
}

/// A Python int of a count result.
#[expect(
    clippy::trivially_copy_pass_by_ref,
    reason = "every result converter takes the result by reference"
)]
fn count(_: Python<'_>, value: &usize) -> PyResult<usize> {
    Ok(*value)
}

/// A tuple of a vector result.
fn vector<'py, T: Number, const N: usize>(
    py: Python<'py>,
    value: &[T; N],
) -> PyResult<Bound<'py, PyTuple>> {
    tuple_of(py, value)
}

/// A tuple of tuples of a matrix result.
fn matrix<'py, T: Number, const N: usize, const M: usize>(
    py: Python<'py>,
    value: &[[T; N]; M],
) -> PyResult<Bound<'py, PyTuple>> {
    matrix_of(py, value)
}

numbers! { gev_pdf, gev_pdf_f32, gev::gev_pdf, x, loc, scale, shape }
numbers! { gev_ln_pdf, gev_ln_pdf_f32, gev::gev_ln_pdf, x, loc, scale, shape }
numbers! { gev_cdf, gev_cdf_f32, gev::gev_cdf, x, loc, scale, shape }
numbers! { gev_sf, gev_sf_f32, gev::gev_sf, x, loc, scale, shape }
numbers! { gev_quantile, gev_quantile_f32, gev::gev_quantile, p, loc, scale, shape }
numbers! { gpd_pdf, gpd_pdf_f32, gpd::gpd_pdf, x, loc, scale, shape }
numbers! { gpd_ln_pdf, gpd_ln_pdf_f32, gpd::gpd_ln_pdf, x, loc, scale, shape }
numbers! { gpd_cdf, gpd_cdf_f32, gpd::gpd_cdf, x, loc, scale, shape }
numbers! { gpd_sf, gpd_sf_f32, gpd::gpd_sf, x, loc, scale, shape }
numbers! { gpd_quantile, gpd_quantile_f32, gpd::gpd_quantile, p, loc, scale, shape }
numbers! { gev_mean, gev_mean_f32, moments::gev_mean, loc, scale, shape }
numbers! { gev_variance, gev_variance_f32, moments::gev_variance, loc, scale, shape }
numbers! { gpd_mean, gpd_mean_f32, moments::gpd_mean, loc, scale, shape }
numbers! { gpd_variance, gpd_variance_f32, moments::gpd_variance, loc, scale, shape }
numbers! { gev_l_kurtosis, gev_l_kurtosis_f32, lmoments::gev_l_kurtosis, shape }
numbers! { gpd_l_kurtosis, gpd_l_kurtosis_f32, lmoments::gpd_l_kurtosis, shape }
numbers! { gev_return_level, gev_return_level_f32, return_level::gev_return_level, period, loc, scale, shape }
numbers! { gpd_return_level, gpd_return_level_f32, return_level::gpd_return_level, period, rate, threshold, scale, shape }
numbers! { gev_return_period, gev_return_period_f32, return_level::gev_return_period, level, loc, scale, shape }
numbers! { gpd_return_period, gpd_return_period_f32, return_level::gpd_return_period, level, rate, threshold, scale, shape }
numbers! { gpd_mean_excess, gpd_mean_excess_f32, threshold::gpd_mean_excess, level, threshold, scale, shape }
l_moments! { gev_l_moments, gev_l_moments_f32, lmoments::gev_l_moments, loc, scale, shape }
l_moments! { gpd_l_moments, gpd_l_moments_f32, lmoments::gpd_l_moments, loc, scale, shape }
gradient! { gev_return_level_gradient, gev_return_level_gradient_f32, return_level::gev_return_level_gradient, period, loc, scale, shape; "out_loc", "out_scale", "out_shape" }
gradient! { gpd_return_level_gradient, gpd_return_level_gradient_f32, return_level::gpd_return_level_gradient, period, rate, threshold, scale, shape; "out_rate", "out_scale", "out_shape" }
variance! { gev_return_level_variance, gev_return_level_variance_f32, return_level::gev_return_level_variance, period, loc, scale, shape }
variance! { gpd_return_level_variance, gpd_return_level_variance_f32, return_level::gpd_return_level_variance, period, rate, threshold, scale, shape }
interval! { gev_return_level_interval, gev_return_level_interval_f32, return_level::gev_return_level_interval, period, loc, scale, shape }
interval! { gpd_return_level_interval, gpd_return_level_interval_f32, return_level::gpd_return_level_interval, period, rate, threshold, scale, shape }
data! { l_moments_of, Bound<'py, PyAny>, sample_l_moments, sample_l_moments_f32, sample::sample_l_moments }
data! { params_of, Bound<'py, PyAny>, gev_fit_pwm, gev_fit_pwm_f32, pwm_fit::gev_fit_pwm }
data! { params_of, Bound<'py, PyAny>, gpd_fit_pwm, gpd_fit_pwm_f32, pwm_fit::gpd_fit_pwm, threshold }
data! { params_of, Bound<'py, PyAny>, gev_fit_mle, gev_fit_mle_f32, gev_mle::gev_fit_mle }
data! { params_of, Bound<'py, PyAny>, gpd_fit_mle, gpd_fit_mle_f32, gpd_mle::gpd_fit_mle, threshold }
data! { number, f64, gev_log_likelihood, gev_log_likelihood_f32, likelihood::gev_log_likelihood, loc, scale, shape }
data! { number, f64, gpd_log_likelihood, gpd_log_likelihood_f32, likelihood::gpd_log_likelihood, threshold, scale, shape }
data! { number, f64, point_process_log_likelihood, point_process_log_likelihood_f32, likelihood::point_process_log_likelihood, threshold, blocks, loc, scale, shape }
data! { number, f64, mean_excess, mean_excess_f32, threshold::mean_excess, threshold }
data! { number, f64, intervals_extremal_index, intervals_extremal_index_f32, threshold::intervals_extremal_index, threshold }
data! { vector, Bound<'py, PyTuple>, gev_score, gev_score_f32, likelihood::gev_score, loc, scale, shape }
data! { matrix, Bound<'py, PyTuple>, gev_observed_information, gev_observed_information_f32, likelihood::gev_observed_information, loc, scale, shape }
data! { vector, Bound<'py, PyTuple>, gpd_score, gpd_score_f32, likelihood::gpd_score, threshold, scale, shape }
data! { matrix, Bound<'py, PyTuple>, gpd_observed_information, gpd_observed_information_f32, likelihood::gpd_observed_information, threshold, scale, shape }
data! { vector, Bound<'py, PyTuple>, gpd_profile_log_likelihood, gpd_profile_log_likelihood_f32, gpd_mle::gpd_profile_log_likelihood, threshold, shape }
data! { vector, Bound<'py, PyTuple>, gpd_shape_profile_interval, gpd_shape_profile_interval_f32, gpd_mle::gpd_shape_profile_interval, threshold, critical }
data_count! { gev_r_largest_log_likelihood, f64 }
data_count! { gev_r_largest_log_likelihood_f32, f32 }
data_index! { count, usize, runs_cluster_count, runs_cluster_count_f32, threshold::runs_cluster_count, threshold; run }
data_index! { number, f64, runs_extremal_index, runs_extremal_index_f32, threshold::runs_extremal_index, threshold; run }
data_index! { number, f64, hill_estimator, hill_estimator_f32, threshold::hill_estimator; k }
data_index! { number, f64, moment_estimator, moment_estimator_f32, threshold::moment_estimator; k }
data_index! { number, f64, pickands_estimator, pickands_estimator_f32, threshold::pickands_estimator; k }

/// Adds the functions to the module.
macro_rules! add_all {
    ($module:ident; $($f:ident),+ $(,)?) => {
        $($module.add_function(wrap_pyfunction!($f, $module)?)?;)+
    };
}

/// Adds every public function of the ctypes package to the module.
pub(crate) fn add_functions(module: &Bound<'_, PyModule>) -> PyResult<()> {
    add_all!(module;
        gev_pdf, gev_pdf_f32, gev_ln_pdf, gev_ln_pdf_f32, gev_cdf, gev_cdf_f32, gev_sf, gev_sf_f32,
        gev_quantile, gev_quantile_f32, gpd_pdf, gpd_pdf_f32, gpd_ln_pdf, gpd_ln_pdf_f32,
        gpd_cdf, gpd_cdf_f32, gpd_sf, gpd_sf_f32, gpd_quantile, gpd_quantile_f32,
        gev_mean, gev_mean_f32, gev_variance, gev_variance_f32, gpd_mean, gpd_mean_f32,
        gpd_variance, gpd_variance_f32, gev_l_kurtosis, gev_l_kurtosis_f32,
        gpd_l_kurtosis, gpd_l_kurtosis_f32, gev_return_level, gev_return_level_f32,
        gpd_return_level, gpd_return_level_f32, gev_return_period, gev_return_period_f32,
        gpd_return_period, gpd_return_period_f32, gpd_mean_excess, gpd_mean_excess_f32,
        gev_l_moments, gev_l_moments_f32, gpd_l_moments, gpd_l_moments_f32,
        gev_return_level_gradient, gev_return_level_gradient_f32,
        gpd_return_level_gradient, gpd_return_level_gradient_f32,
        gev_return_level_variance, gev_return_level_variance_f32,
        gpd_return_level_variance, gpd_return_level_variance_f32,
        gev_return_level_interval, gev_return_level_interval_f32,
        gpd_return_level_interval, gpd_return_level_interval_f32,
        sample_l_moments, sample_l_moments_f32, gev_fit_pwm, gev_fit_pwm_f32,
        gpd_fit_pwm, gpd_fit_pwm_f32, gev_fit_mle, gev_fit_mle_f32, gpd_fit_mle, gpd_fit_mle_f32,
        gev_log_likelihood, gev_log_likelihood_f32, gpd_log_likelihood, gpd_log_likelihood_f32,
        point_process_log_likelihood, point_process_log_likelihood_f32,
        mean_excess, mean_excess_f32, intervals_extremal_index, intervals_extremal_index_f32,
        gev_score, gev_score_f32, gev_observed_information, gev_observed_information_f32,
        gpd_score, gpd_score_f32, gpd_observed_information, gpd_observed_information_f32,
        gpd_profile_log_likelihood, gpd_profile_log_likelihood_f32,
        gpd_shape_profile_interval, gpd_shape_profile_interval_f32,
        gev_r_largest_log_likelihood, gev_r_largest_log_likelihood_f32,
        runs_cluster_count, runs_cluster_count_f32, runs_extremal_index, runs_extremal_index_f32,
        hill_estimator, hill_estimator_f32, moment_estimator, moment_estimator_f32,
        pickands_estimator, pickands_estimator_f32,
    );
    Ok(())
}
