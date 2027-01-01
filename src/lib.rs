//! Extreme value statistics for `f32` and `f64`: the generalized extreme value (GEV) and
//! generalized Pareto (GPD) distributions, return levels, moments and L-moments, and fits by
//! probability-weighted moments and by maximum likelihood.
//!
//! Evaluation rule: each function takes the caller's float type (`f32` or `f64`) and computes
//! in that type; coefficients are converted from the stored `f64` constants to that type.
//!
//! The shape `xi` follows Coles: the GEV distribution function is
//! `exp(-(1 + xi z)^(-1/xi))` and the GPD distribution function is `1 - (1 + xi z)^(-1/xi)`,
//! with `z = (x - loc) / scale`; `xi = 0` is the Gumbel and the exponential limit. scipy's
//! `genextreme` uses `c = -xi`; its `genpareto` uses `c = xi`. Each formula keeps its
//! accuracy for a shape near 0: the limit is a branch of its own helper, not a division by a
//! tiny `xi`. Every function returns a value or an [`Error`]. The functions are generic over
//! the sealed trait [`Float`].
//!
//! The crate is unit-neutral: `x`, `loc`, `scale`, a threshold and a return level are in the
//! unit of the data; probabilities, the shape, a return period (in blocks or in observations)
//! and a rate of exceedance have no unit.
//!
//! # Evaluation
//!
//! Floating arithmetic runs in the caller type (`f32` or `f64`), including series and solvers.
//! Transcendental calls use matching `libm` widths. Stored f64 method coefficients are converted
//! to the caller type before arithmetic; the algorithm is not evaluated in f64 and rounded once.
//! Per-function documentation gives units and the defining spec's provenance/read status.
//!
//! `PLAN.md` in the repository lists the rows that build the crate. Every function module is
//! written, and each function is re-exported at the crate root: `ricemath_extreme::gev_cdf`
//! is `ricemath_extreme::gev::gev_cdf`. `docs/validation-report.json` in the repository states
//! the measured agreement of every function with the fixtures.
//!
//! The crate is `no_std` without the default feature `std`. It allocates nothing. It depends on
//! `libm` for transcendental math and `ricemath-core` for the shared measured-number types used by
//! the uncertainty API. Transcendental math goes through `libm`, so results are the same bits on
//! every platform.
//!
//! The `_f32` forms take `f32`. The `_ratio` forms take integers and exact ratios ([`ExactNumber`]).
//!
//! ```
//! use ricemath_extreme::{gev_cdf, gev_quantile};
//! // The 100-block return level of a GEV(loc 10, scale 2, shape 0.1) maximum.
//! let level = gev_quantile(0.99_f64, 10.0, 2.0, 0.1).unwrap();
//! let p = gev_cdf(level, 10.0, 2.0, 0.1).unwrap();
//! assert!((p - 0.99).abs() < 1e-15);
//! ```
#![cfg_attr(not(feature = "std"), no_std)]
#![cfg_attr(not(feature = "simd"), forbid(unsafe_code))]
#![cfg_attr(feature = "simd", deny(unsafe_code))]

mod error;
mod extreme_u;
mod numeric_slope;
mod rest_u;
mod float;
mod newton;
mod number;
mod solve;
mod special;
mod types;

mod generated {
    pub(crate) mod consts;
}

#[cfg(feature = "simd")]
#[cfg_attr(
    any(target_arch = "x86_64", target_arch = "aarch64"),
    expect(
        unsafe_code,
        reason = "SIMD kernels: std::arch intrinsics, scalar kernels are the reference"
    )
)]
mod simd;

pub mod batch;
pub mod gev;
pub mod gev_mle;
pub mod gpd;
pub mod gpd_mle;
pub mod likelihood;
pub mod lmoments;
pub mod moments;
pub mod pwm_fit;
pub mod return_level;
pub mod sample;
pub mod threshold;
pub mod uncertain;

pub use error::Error;
pub use extreme_u::{
    GradientPropagated, GradientU, LMomentsPropagated, LMomentsU, gev_cdf_propagate, gev_cdf_u,
    gev_l_kurtosis_propagate, gev_l_kurtosis_u, gev_l_moments_propagate, gev_l_moments_u,
    gev_ln_pdf_propagate, gev_ln_pdf_u, gev_mean_propagate, gev_mean_u, gev_pdf_propagate,
    gev_pdf_u, gev_quantile_propagate, gev_quantile_u, gev_return_level_gradient_propagate,
    gev_return_level_gradient_u, gev_return_level_propagate, gev_return_level_u,
    gev_return_period_propagate, gev_return_period_u, gev_sf_propagate, gev_sf_u,
    gev_variance_propagate, gev_variance_u, gpd_cdf_propagate, gpd_cdf_u, gpd_l_kurtosis_propagate,
    gpd_l_kurtosis_u, gpd_l_moments_propagate, gpd_l_moments_u, gpd_ln_pdf_propagate, gpd_ln_pdf_u,
    gpd_mean_excess_propagate, gpd_mean_excess_u, gpd_mean_propagate, gpd_mean_u,
    gpd_pdf_propagate, gpd_pdf_u, gpd_quantile_propagate, gpd_quantile_u,
    gpd_return_level_gradient_propagate, gpd_return_level_gradient_u, gpd_return_level_propagate,
    gpd_return_level_u, gpd_return_period_propagate, gpd_return_period_u, gpd_sf_propagate,
    gpd_sf_u, gpd_variance_propagate, gpd_variance_u,
};
pub use float::Float;
pub use number::{ExactNumber, Fraction};
pub use types::{LMoments, Params};

// Root-level re-exports of the functions. A function row adds nothing here: the report row of
// release 0.1 adds the re-exports of the functions that the other rows wrote.
pub use gev::{gev_cdf, gev_ln_pdf, gev_pdf, gev_quantile, gev_sf};
pub use gev_mle::gev_fit_mle;
pub use gpd::{gpd_cdf, gpd_ln_pdf, gpd_pdf, gpd_quantile, gpd_sf};
pub use gpd_mle::gpd_fit_mle;
pub use likelihood::{gev_log_likelihood, gpd_log_likelihood};
pub use lmoments::{gev_l_moments, gpd_l_moments};
pub use moments::{gev_mean, gev_variance, gpd_mean, gpd_variance};
pub use pwm_fit::{gev_fit_pwm, gpd_fit_pwm};
pub use return_level::{gev_return_level, gpd_return_level};
pub use sample::sample_l_moments;
pub use threshold::{gpd_mean_excess, mean_excess};

// Generated number forms follow their plain functions at the crate root.
pub use gev::{gev_cdf_ratio, gev_ln_pdf_ratio, gev_pdf_ratio, gev_quantile_ratio, gev_sf_ratio};
pub use gev_mle::gev_fit_mle_ratio;
pub use gpd::{gpd_cdf_ratio, gpd_ln_pdf_ratio, gpd_pdf_ratio, gpd_quantile_ratio, gpd_sf_ratio};
pub use gpd_mle::{
    gpd_fit_mle_ratio, gpd_profile_log_likelihood_ratio, gpd_shape_profile_interval_ratio,
};
pub use likelihood::{
    gev_log_likelihood_ratio, gev_observed_information_ratio, gev_r_largest_log_likelihood_ratio,
    gev_score_ratio, gpd_log_likelihood_ratio, gpd_observed_information_ratio, gpd_score_ratio,
    point_process_log_likelihood_ratio,
};
pub use lmoments::{
    gev_l_kurtosis_ratio, gev_l_moments_ratio, gpd_l_kurtosis_ratio, gpd_l_moments_ratio,
};
pub use moments::{gev_mean_ratio, gev_variance_ratio, gpd_mean_ratio, gpd_variance_ratio};
pub use pwm_fit::{gev_fit_pwm_ratio, gpd_fit_pwm_ratio};
pub use return_level::{
    gev_return_level_gradient_ratio, gev_return_level_interval_ratio, gev_return_level_ratio,
    gev_return_level_variance_ratio, gev_return_period_ratio, gpd_return_level_gradient_ratio,
    gpd_return_level_interval_ratio, gpd_return_level_ratio, gpd_return_level_variance_ratio,
    gpd_return_period_ratio,
};
pub use sample::sample_l_moments_ratio;
pub use threshold::{
    gpd_mean_excess_ratio, hill_estimator_ratio, intervals_extremal_index_ratio, mean_excess_ratio,
    moment_estimator_ratio, pickands_estimator_ratio, runs_cluster_count_ratio,
    runs_extremal_index_ratio,
};

/// The crate version, from `Cargo.toml`.
///
/// Range: a semantic version text such as `0.1.2`. Unit: not applicable.
/// Provenance: the `version` key of `Cargo.toml`.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

#[cfg(test)]
mod tests {
    #[test]
    fn version_is_set() {
        assert_ne!(super::VERSION, "");
    }
}
