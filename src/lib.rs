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
//! The crate is `no_std` without the default feature `std`. It allocates nothing. All
//! transcendental math goes through `libm`, so results are the same bits on every platform.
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
mod float;
mod newton;
mod solve;
mod special;
mod types;

mod generated {
    pub(crate) mod consts;
}

pub mod batch;
#[cfg(all(feature = "simd", feature = "std", target_arch = "x86_64"))]
mod simd {
    // The only module with unsafe code: AVX2 intrinsics need `unsafe` to call and to store.
    #[expect(
        unsafe_code,
        reason = "AVX2 intrinsics: each unsafe block has a SAFETY comment"
    )]
    pub(crate) mod x86_64;
}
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

pub use error::Error;
pub use float::Float;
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

/// The crate version, from `Cargo.toml`.
///
/// Range: a semantic version text such as `0.1.1`. Unit: not applicable.
/// Provenance: the `version` key of `Cargo.toml`.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

#[cfg(test)]
mod tests {
    #[test]
    fn version_is_set() {
        assert_ne!(super::VERSION, "");
    }
}
