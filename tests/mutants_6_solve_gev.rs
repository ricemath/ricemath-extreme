//! Boundary regressions for the sixth mutation-test group (`solve`, `gev`, `gev_mle`, `newton`).
//!
//! The one mutant of this group that a test can kill is in the private `direction` of
//! `src/newton.rs`; its test is in the `#[cfg(test)]` module of that file. The tests here pin
//! the public boundaries that `docs/mutants/6-solve-gev.md` names for the equivalent mutants.
use ricemath_extreme::gev::{gev_cdf, gev_sf};
use ricemath_extreme::gev_mle::gev_fit_mle;

#[test]
fn support_endpoints_give_exact_probabilities() {
    // Given shape 1/2, loc 0, scale 1, the lower support end is x = -2 (1 + shape * z = 0).
    assert_eq!(gev_cdf(-2.0_f64, 0.0, 1.0, 0.5).unwrap().to_bits(), 0);
    assert_eq!(gev_sf(-2.0_f64, 0.0, 1.0, 0.5).unwrap(), 1.0);
    assert_eq!(gev_cdf(-3.0_f64, 0.0, 1.0, 0.5).unwrap().to_bits(), 0);
    assert_eq!(gev_sf(-3.0_f64, 0.0, 1.0, 0.5).unwrap(), 1.0);
    // Given shape -1/2, the upper support end is x = 2.
    assert_eq!(gev_cdf(2.0_f64, 0.0, 1.0, -0.5).unwrap(), 1.0);
    assert_eq!(gev_sf(2.0_f64, 0.0, 1.0, -0.5).unwrap().to_bits(), 0);
    assert_eq!(gev_cdf(3.0_f32, 0.0, 1.0, -0.5).unwrap(), 1.0);
    assert_eq!(gev_sf(3.0_f32, 0.0, 1.0, -0.5).unwrap().to_bits(), 0);
}

#[test]
fn gumbel_tails_saturate_for_both_signed_zeros() {
    // Given shape +0 or -0 the support is the whole line: far tails round to 0 and 1.
    for shape in [0.0_f64, -0.0] {
        assert_eq!(gev_cdf(-1.0e3, 0.0, 1.0, shape).unwrap().to_bits(), 0);
        assert_eq!(gev_sf(-1.0e3, 0.0, 1.0, shape).unwrap(), 1.0);
        assert_eq!(gev_cdf(1.0e3, 0.0, 1.0, shape).unwrap(), 1.0);
        assert_eq!(gev_sf(1.0e3, 0.0, 1.0, shape).unwrap(), 0.0);
    }
}

#[test]
fn fit_returns_finite_estimates() {
    // Given unsorted, nonconstant maxima, when fitted, then every estimate is finite.
    let data = [3.0_f64, 1.0, 4.0, 1.5, 5.0, 9.0, 2.6];
    let fit = gev_fit_mle(&data).unwrap();
    assert!(fit.loc.is_finite());
    assert!(fit.scale.is_finite() && fit.scale > 0.0);
    assert!(fit.shape.is_finite());
}
