//! Independent-input measured forms of sample sums and means.
use crate::Error;
use crate::likelihood::{
    gev_log_likelihood, gev_r_largest_log_likelihood, gpd_log_likelihood,
    point_process_log_likelihood,
};
use crate::special::log1p_ratio;
use crate::threshold::mean_excess;

use crate::uncertain::{Measured, Uncertain, UncertainError};

/// Propagate independent observations and shared parameters through a likelihood sum.
fn likelihood_uncertainty<const N: usize>(
    data: &[Measured<f64>],
    params: [Measured<f64>; N],
    names: [&'static str; N],
    work: &mut [f64],
    plain: impl Fn(&[f64], &[f64; N]) -> Result<f64, Error>,
    observation_slope: impl Fn(usize, f64) -> f64,
) -> Result<Uncertain<f64>, UncertainError> {
    let sample = crate::numeric_slope::sample(data, work)?;
    let values = params.map(|p| p.value());
    let deviations = params.map(|p| p.std_dev());
    let value = plain(sample, &values)?;
    let ([mut sd], warning) = crate::numeric_slope::std_devs(
        |x| plain(sample, x).ok().map(|v| [v]),
        &names,
        &values,
        &deviations,
    )?;
    for (i, x) in data.iter().enumerate() {
        if x.std_dev() > 0.0 {
            sd = libm::hypot(sd, observation_slope(i, x.value()) * x.std_dev());
        }
    }
    crate::numeric_slope::finish(value, sd, warning)
}

/// Derivative of a log-density contribution with respect to its observation.
fn observation_slope(x: f64, loc: f64, scale: f64, shape: f64, last: bool) -> f64 {
    let z = (x - loc) / scale;
    let tail = if last {
        libm::exp(-z * log1p_ratio(shape * z))
    } else {
        0.0
    };
    (tail - (1.0 + shape)) / (scale * (1.0 + shape * z))
}

/// Independent-input uncertainty of [`gev_log_likelihood`].
///
/// # Usage
/// Supply measured observations and measured shared parameters, and `work` with at least
/// `data.len()` elements. Shared parameter effects are summed before squaring.
/// Range and units: as the plain function; standard deviation has the result's unit.
/// Precision: f64; analytic observation slopes and checked central differences for parameters.
/// Provenance: differentiation of the plain formula and independent-input variance addition.
/// # Errors
/// Plain errors, a short workspace, or `Unavailable` for a nonfinite or ambiguous slope.
/// # Examples
/// ```
/// use ricemath_extreme::{likelihood::gev_log_likelihood_u, uncertain::Measured};
/// let m = |v| Measured::new(v, 0.001).unwrap();
/// let mut work = [0.0; 2];
/// let result = gev_log_likelihood_u(&[m(1.0), m(2.0)], m(0.0), m(2.0), m(0.0), &mut work).unwrap();
/// assert!(result.std_dev > 0.0);
/// ```
///
/// # References
/// - No outside source: kind derived.
/// - Method: `docs/methods/uncertain-rest.md#gev_log_likelihood_u`
/// <!-- end references -->
/// # See also
/// [`gev_log_likelihood`] for support, data ordering and parameter units.
/// # References
/// - No outside source: kind derived.
/// - Method: `docs/methods/uncertain-rest.md#gev_log_likelihood_u`
/// <!-- end references -->
pub fn gev_log_likelihood_u(
    data: &[Measured<f64>],
    loc: Measured<f64>,
    scale: Measured<f64>,
    shape: Measured<f64>,
    work: &mut [f64],
) -> Result<Uncertain<f64>, UncertainError> {
    likelihood_uncertainty(
        data,
        [loc, scale, shape],
        ["loc", "scale", "shape"],
        work,
        |sample, x| gev_log_likelihood(sample, x[0], x[1], x[2]),
        |_i, x| observation_slope(x, loc.value(), scale.value(), shape.value(), true),
    )
}

/// Independent-input uncertainty of [`gpd_log_likelihood`].
///
/// # Usage
/// Supply measured observations and measured shared parameters, and `work` with at least
/// `data.len()` elements. Shared parameter effects are summed before squaring.
/// Range and units: as the plain function; standard deviation has the result's unit.
/// Precision: f64; analytic observation slopes and checked central differences for parameters.
/// Provenance: differentiation of the plain formula and independent-input variance addition.
/// # Errors
/// Plain errors, a short workspace, or `Unavailable` for a nonfinite or ambiguous slope.
/// # Examples
/// ```
/// use ricemath_extreme::{likelihood::gpd_log_likelihood_u, uncertain::Measured};
/// let m = |v| Measured::new(v, 0.001).unwrap();
/// let mut work = [0.0; 2];
/// let result = gpd_log_likelihood_u(&[m(1.0), m(2.0)], m(0.0), m(2.0), m(0.0), &mut work).unwrap();
/// assert!(result.std_dev > 0.0);
/// ```
///
/// # References
/// - No outside source: kind derived.
/// - Method: `docs/methods/uncertain-rest.md#gpd_log_likelihood_u`
/// <!-- end references -->
/// # See also
/// [`gpd_log_likelihood`] for support, data ordering and parameter units.
/// # References
/// - No outside source: kind derived.
/// - Method: `docs/methods/uncertain-rest.md#gpd_log_likelihood_u`
/// <!-- end references -->
pub fn gpd_log_likelihood_u(
    data: &[Measured<f64>],
    threshold: Measured<f64>,
    scale: Measured<f64>,
    shape: Measured<f64>,
    work: &mut [f64],
) -> Result<Uncertain<f64>, UncertainError> {
    likelihood_uncertainty(
        data,
        [threshold, scale, shape],
        ["threshold", "scale", "shape"],
        work,
        |sample, x| gpd_log_likelihood(sample, x[0], x[1], x[2]),
        |_i, x| observation_slope(x, threshold.value(), scale.value(), shape.value(), false),
    )
}

/// Independent-input uncertainty of [`gev_r_largest_log_likelihood`].
///
/// # Usage
/// Supply measured observations and measured shared parameters, and `work` with at least
/// `data.len()` elements. Shared parameter effects are summed before squaring.
/// Range and units: as the plain function; standard deviation has the result's unit.
/// Precision: f64; analytic observation slopes and checked central differences for parameters.
/// Provenance: differentiation of the plain formula and independent-input variance addition.
/// # Errors
/// Plain errors, a short workspace, or `Unavailable` for a nonfinite or ambiguous slope.
/// # Examples
/// ```
/// use ricemath_extreme::{likelihood::gev_r_largest_log_likelihood_u, uncertain::Measured};
/// let m = |v| Measured::new(v, 0.001).unwrap();
/// let mut work = [0.0; 2];
/// let result = gev_r_largest_log_likelihood_u(&[m(2.0), m(1.0)], 2, m(0.0), m(2.0), m(0.0), &mut work).unwrap();
/// assert!(result.std_dev > 0.0);
/// ```
///
/// # References
/// - No outside source: kind derived.
/// - Method: `docs/methods/uncertain-rest.md#gev_r_largest_log_likelihood_u`
/// <!-- end references -->
/// # See also
/// [`gev_r_largest_log_likelihood`] for support, data ordering and parameter units.
/// # References
/// - No outside source: kind derived.
/// - Method: `docs/methods/uncertain-rest.md#gev_r_largest_log_likelihood_u`
/// <!-- end references -->
pub fn gev_r_largest_log_likelihood_u(
    data: &[Measured<f64>],
    r: usize,
    loc: Measured<f64>,
    scale: Measured<f64>,
    shape: Measured<f64>,
    work: &mut [f64],
) -> Result<Uncertain<f64>, UncertainError> {
    likelihood_uncertainty(
        data,
        [loc, scale, shape],
        ["loc", "scale", "shape"],
        work,
        |sample, x| gev_r_largest_log_likelihood(sample, r, x[0], x[1], x[2]),
        |i, x| {
            observation_slope(
                x,
                loc.value(),
                scale.value(),
                shape.value(),
                (i + 1) % r == 0,
            )
        },
    )
}

/// Independent-input uncertainty of [`point_process_log_likelihood`].
///
/// # Usage
/// Supply measured observations and measured shared parameters, and `work` with at least
/// `data.len()` elements. Shared parameter effects are summed before squaring.
/// Range and units: as the plain function; standard deviation has the result's unit.
/// Precision: f64; analytic observation slopes and checked central differences for parameters.
/// Provenance: differentiation of the plain formula and independent-input variance addition.
/// # Errors
/// Plain errors, a short workspace, or `Unavailable` for a nonfinite or ambiguous slope.
/// # Examples
/// ```
/// use ricemath_extreme::{likelihood::point_process_log_likelihood_u, uncertain::Measured};
/// let m = |v| Measured::new(v, 0.001).unwrap();
/// let mut work = [0.0; 2];
/// let result = point_process_log_likelihood_u(&[m(1.0), m(2.0)], m(0.0), m(1.0), m(0.0), m(2.0), m(0.0), &mut work).unwrap();
/// assert!(result.std_dev > 0.0);
/// ```
///
/// # References
/// - No outside source: kind derived.
/// - Method: `docs/methods/uncertain-rest.md#point_process_log_likelihood_u`
/// <!-- end references -->
/// # See also
/// [`point_process_log_likelihood`] for support, data ordering and parameter units.
/// # References
/// - No outside source: kind derived.
/// - Method: `docs/methods/uncertain-rest.md#point_process_log_likelihood_u`
/// <!-- end references -->
pub fn point_process_log_likelihood_u(
    data: &[Measured<f64>],
    threshold: Measured<f64>,
    blocks: Measured<f64>,
    loc: Measured<f64>,
    scale: Measured<f64>,
    shape: Measured<f64>,
    work: &mut [f64],
) -> Result<Uncertain<f64>, UncertainError> {
    likelihood_uncertainty(
        data,
        [threshold, blocks, loc, scale, shape],
        ["threshold", "blocks", "loc", "scale", "shape"],
        work,
        |sample, x| point_process_log_likelihood(sample, x[0], x[1], x[2], x[3], x[4]),
        |_i, x| observation_slope(x, loc.value(), scale.value(), shape.value(), false),
    )
}

/// Independent-input uncertainty of [`mean_excess`].
///
/// # Usage
/// Pass measured data and threshold and a workspace of at least `data.len()` numbers.
/// Within a fixed exceedance set, each contributing observation has slope `1/count`
/// and the threshold has slope `-1`. A measured value on the threshold has no slope.
/// Range and units: as the plain mean; standard deviation is in the data unit.
/// Precision: f64 analytic first-order propagation for independent inputs.
/// Provenance: differentiation of the sample mean definition.
/// # Errors
/// Plain errors, a short workspace, or `Unavailable` at a measured classification boundary.
/// # Examples
/// ```
/// use ricemath_extreme::{threshold::mean_excess_u, uncertain::Measured};
/// let m = |v| Measured::new(v, 0.01).unwrap();
/// let r = mean_excess_u(&[m(1.0), m(2.0)], m(0.0), &mut [0.0; 2]).unwrap();
/// assert_eq!(r.value, 1.5);
/// ```
///
/// # References
/// - No outside source: kind derived.
/// - Method: `docs/methods/uncertain-rest.md#mean_excess_u`
/// <!-- end references -->
/// # See also
/// [`mean_excess`] for the strict exceedance rule.
/// # References
/// - No outside source: kind derived.
/// - Method: `docs/methods/uncertain-rest.md#mean_excess_u`
/// <!-- end references -->
pub fn mean_excess_u(
    data: &[Measured<f64>],
    threshold: Measured<f64>,
    work: &mut [f64],
) -> Result<Uncertain<f64>, UncertainError> {
    use crate::uncertain::{Unavailable, UncertainError, Warning, WarningKind};
    let sample = crate::numeric_slope::sample(data, work)?;
    let value = mean_excess(sample, threshold.value())?;
    let mut count = 0.0;
    let mut sd = 0.0;
    let mut warning = None;
    for x in data {
        let gap = x.value() - threshold.value();
        if gap.abs() <= 0.0 && (x.std_dev() > 0.0 || threshold.std_dev() > 0.0) {
            return Err(UncertainError::Unavailable(Unavailable {
                reason: "an uncertain observation is on the threshold",
            }));
        }
        if gap.abs() <= 2.0 * libm::hypot(x.std_dev(), threshold.std_dev())
            && (x.std_dev() > 0.0 || threshold.std_dev() > 0.0)
        {
            warning = Some(Warning {
                kind: WarningKind::NearLimit,
                input: "data",
            });
        }
        if gap > 0.0 {
            count += 1.0;
            sd = libm::hypot(sd, x.std_dev());
        }
    }
    crate::numeric_slope::finish(value, libm::hypot(sd / count, threshold.std_dev()), warning)
}
