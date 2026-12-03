//! Boundary and extreme-range regressions for threshold tools and likelihood fits.
use ricemath_extreme::threshold::{
    hill_estimator, intervals_extremal_index, moment_estimator, pickands_estimator,
    runs_cluster_count, runs_extremal_index,
};
use ricemath_extreme::{Error, gev_fit_mle, gpd_fit_mle};

#[test]
fn equality_is_not_an_exceedance() {
    // Given observations on the threshold, when clustered, then only strict excesses count.
    let data = [2.0_f64, 1.0, 2.0, 1.0, 1.0];
    assert_eq!(runs_cluster_count(&data, 1.0, 1), Ok(2));
    assert_eq!(runs_extremal_index(&data, 1.0, 1), Ok(1.0));
    assert_eq!(
        intervals_extremal_index(&[1.0, 2.0, 1.0], 1.0),
        Err(Error::NoValue {
            reason: "fewer than two exceedances or a zero denominator"
        })
    );
}

#[test]
fn intervals_with_one_long_gap_are_not_clamped() {
    // Given gaps 1,1,1,6, when estimated, then the exact result is 5/8.
    let data = [2.0_f64, 2.0, 2.0, 2.0, 0.0, 0.0, 0.0, 0.0, 0.0, 2.0];
    assert_eq!(intervals_extremal_index(&data, 1.0), Ok(0.625));
}

#[test]
fn hill_handles_overflowing_ratios() {
    // Given a power-of-two ratio beyond MAX, when logs are taken, then their difference is finite.
    let low = 2.0_f64.powi(-600);
    let high = 2.0_f64.powi(600);
    let actual = hill_estimator(&[low, high], 1).unwrap();
    assert!((actual - 1200.0 * core::f64::consts::LN_2).abs() < 1e-12);
}

#[test]
fn degenerate_moments_and_one_equal_rank_gap_are_rejected() {
    assert!(matches!(
        moment_estimator(&[1.0_f64, 2.0, 2.0], 2),
        Err(Error::NoValue { .. })
    ));
    for data in [[1.0_f64, 2.0, 3.0, 3.0], [1.0, 1.0, 1.0, 2.0]] {
        assert!(matches!(
            pickands_estimator(&data, 1),
            Err(Error::NoValue { .. })
        ));
    }
}

#[test]
fn pickands_handles_overflowing_rank_gaps() {
    // Given gaps 2.5*2^1023 and 0.5*2^1023, when estimated, then the index is log2(5).
    let unit = 2.0_f64.powi(1023);
    let data = [-1.5 * unit, -unit, -unit, 1.5 * unit];
    let actual = pickands_estimator(&data, 1).unwrap();
    assert!((actual - 5.0_f64.log2()).abs() < 5e-13, "{actual}");
}

#[test]
fn gpd_accepts_an_observation_equal_to_threshold() {
    let data = [0.0_f64, 0.25, 0.5, 1.0, 2.0, 4.0, 8.0];
    let fit = gpd_fit_mle(&data, 0.0).unwrap();
    assert_eq!(fit.loc.to_bits(), 0.0_f64.to_bits());
    assert!(fit.scale > 0.0);
}

#[test]
fn overflowing_starting_scales_are_no_value() {
    // Given finite nonconstant samples with overflowing variance, then the start is rejected.
    assert!(matches!(
        gev_fit_mle(&[1e200_f64, -1e200, 0.0]),
        Err(Error::NoValue { .. })
    ));
    assert!(matches!(
        gpd_fit_mle(&[0.0_f64, 1e308, 1.5e308], 0.0),
        Err(Error::NoValue { .. })
    ));
}

#[test]
fn rejection_reasons_identify_the_failed_check() {
    assert_eq!(
        gev_fit_mle(&[2.0_f64; 4]),
        Err(Error::NoValue {
            reason: "constant data"
        })
    );
    assert_eq!(
        gev_fit_mle(&[1e200_f64, -1e200, 0.0]),
        Err(Error::NoValue {
            reason: "nonfinite starting scale"
        })
    );
    assert_eq!(
        moment_estimator(&[1.0_f64, 2.0, 2.0], 2),
        Err(Error::NoValue {
            reason: "the log moments are degenerate"
        })
    );
    for data in [[1.0_f64, 2.0, 3.0, 3.0], [1.0, 1.0, 1.0, 2.0]] {
        assert_eq!(
            pickands_estimator(&data, 1),
            Err(Error::NoValue {
                reason: "the rank gaps must be positive"
            })
        );
    }
}
