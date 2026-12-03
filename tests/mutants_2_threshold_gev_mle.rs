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

#[test]
fn unsorted_gev_fit_preserves_units_at_small_scales() {
    // Given the same maxima in different units, when fit, then location and scale follow those units.
    let sorted = [0.0_f64, 1.0, 2.0, 3.0, 4.0, 6.0, 9.0, 13.0, 20.0];
    let reference = gev_fit_mle(&sorted).unwrap();
    for factor in [1e-6, 1e-3, 1.0, 1e3, 1e6] {
        let moved: Vec<_> = sorted.iter().rev().map(|x| x * factor).collect();
        let fit = gev_fit_mle(&moved).unwrap();
        assert!((fit.loc / factor - reference.loc).abs() < 1e-8);
        assert!((fit.scale / factor - reference.scale).abs() < 1e-8);
        assert!((fit.shape - reference.shape).abs() < 1e-8);
    }
}

#[test]
fn gpd_fit_preserves_threshold_translation() {
    let data = [0.0_f64, 0.25, 0.5, 1.0, 2.0, 4.0, 8.0];
    let reference = gpd_fit_mle(&data, 0.0).unwrap();
    for shift in [-8.0, 8.0, 1024.0] {
        let moved: Vec<_> = data.iter().map(|x| x + shift).collect();
        let fit = gpd_fit_mle(&moved, shift).unwrap();
        assert_eq!(fit.loc.to_bits(), shift.to_bits());
        assert!((fit.scale - reference.scale).abs() < 1e-12);
        assert!((fit.shape - reference.shape).abs() < 1e-12);
    }
}

#[test]
fn constant_intervals_have_unit_extremal_index() {
    // Given exceedance gaps of exactly two, when estimated, then regular spacing clamps to one.
    assert_eq!(
        intervals_extremal_index(&[2.0_f64, 0.0, 2.0, 0.0, 2.0], 1.0),
        Ok(1.0)
    );
}

#[test]
fn equal_tail_observations_have_zero_hill_index() {
    // Given a positive constant tail, when its log ratios are averaged, then the index is zero.
    assert_eq!(hill_estimator(&[2.0_f64; 4], 3), Ok(0.0));
}

#[test]
fn exponential_stationary_sample_is_returned_exactly() {
    // Given mean=variance=1 and second raw moment=2, when fit, then the exponential score is zero.
    // The third raw moment is 5, so the stationary point has a negative definite Hessian.
    let fit = gpd_fit_mle(&[0.0_f64, 0.0, 1.0, 1.0, 1.0, 3.0], 0.0).unwrap();
    assert_eq!(fit.scale.to_bits(), 1.0_f64.to_bits());
    assert_eq!(fit.shape.to_bits(), 0.0_f64.to_bits());
}

#[test]
fn location_stopping_rule_rejects_an_unfinished_fit() {
    // Given a translated small-range sample, when location steps remain unresolved, then the fit fails.
    let data = [3.0_f64, 2.0, 1.0, 0.0].map(|x| 8.0 + 0.1 * x);
    assert_eq!(
        gev_fit_mle(&data),
        Err(Error::NoConvergence {
            reason: "Newton iteration limit"
        })
    );
}

#[test]
fn extreme_ranges_never_return_nonfinite_parameters() {
    // Given finite observations across the type's range, when a fit succeeds, then its parameters are finite.
    fn check<T: ricemath_extreme::Float>(data: &[T], threshold: T) {
        for fit in [gev_fit_mle(data), gpd_fit_mle(data, threshold)]
            .into_iter()
            .flatten()
        {
            assert!(fit.loc.is_finite() && fit.scale.is_finite() && fit.shape.is_finite());
            assert!(fit.scale > T::ZERO);
        }
    }
    for pattern in [
        [-1.0, -1.0, 1.0],
        [-1.0, 0.0, 1.0],
        [0.0, 0.0, 1.0],
        [0.0, 1.0, 1.0],
    ] {
        for unit in [
            f64::MIN_POSITIVE / 4.0,
            1.0,
            1e150,
            1e154,
            1e155,
            1e300,
            f64::MAX / 2.0,
            f64::MAX,
        ] {
            check(&pattern.map(|x| x * unit), -unit);
        }
        for unit in [
            f32::MIN_POSITIVE / 4.0,
            1.0_f32,
            1e18,
            1e19,
            1e20,
            1e35,
            f32::MAX / 2.0,
            f32::MAX,
        ] {
            let data = pattern.map(|x| <f32 as ricemath_extreme::Float>::from_f64(x) * unit);
            check(&data, -unit);
        }
    }
}

#[test]
fn zero_log_moments_keep_the_degeneracy_reason() {
    // Given a constant positive tail, when both log moments vanish, then degeneracy is reported.
    assert_eq!(
        moment_estimator(&[2.0_f64; 4], 3),
        Err(Error::NoValue {
            reason: "the log moments are degenerate"
        })
    );
}

#[test]
fn strict_exceedance_boundaries_agree_for_both_precisions() {
    // Given only threshold ties, when counted, then there are no clusters or index values.
    fn check<T: ricemath_extreme::Float>() {
        let data = [T::ONE; 3];
        assert_eq!(runs_cluster_count(&data, T::ONE, 1), Ok(0));
        assert_eq!(
            runs_extremal_index(&data, T::ONE, 1),
            Err(Error::NoValue {
                reason: "no value is above the threshold"
            })
        );
        assert_eq!(
            intervals_extremal_index(&data, T::ONE),
            Err(Error::NoValue {
                reason: "fewer than two exceedances or a zero denominator"
            })
        );
    }
    check::<f32>();
    check::<f64>();
}

#[test]
fn exponential_stationary_sample_keeps_exact_units() {
    // Given exact exponential score zeros in binary units, when fit, then no step changes them.
    for unit in [0.25_f64, 0.5, 2.0, 4.0] {
        let data = [0.0, 0.0, 1.0, 1.0, 1.0, 3.0].map(|x| x * unit);
        let fit = gpd_fit_mle(&data, 0.0).unwrap();
        assert_eq!(fit.scale.to_bits(), unit.to_bits());
        assert_eq!(fit.shape.to_bits(), 0.0_f64.to_bits());
    }
}

#[test]
fn gpd_initialization_preserves_the_iteration_limit() {
    // Given this short sample in binary units, when fit, then Newton exhausts its iteration limit.
    let unit = 2.0_f64.powi(20);
    let data = [5.0, 17.0, 1.0, 6.0].map(|x| x * unit);
    assert_eq!(
        gpd_fit_mle(&data, 0.0),
        Err(Error::NoConvergence {
            reason: "Newton iteration limit"
        })
    );
}

#[test]
fn integer_stationary_samples_have_exact_exponential_fits() {
    // Given these integer samples, both mean and variance are exactly one and the score vanishes.
    for (k, maximum) in [(3, 3.0_f64), (4, 4.0), (5, 5.0), (6, 6.0)] {
        let mut data = vec![0.0; k - 1];
        data.resize(k - 1 + k * (k - 2), 1.0);
        data.push(maximum);
        let fit = gpd_fit_mle(&data, 0.0).unwrap();
        assert_eq!(fit.scale.to_bits(), 1.0_f64.to_bits());
        assert_eq!(fit.shape.to_bits(), 0.0_f64.to_bits());
    }
}

#[test]
fn translated_stationary_samples_keep_exact_parameters() {
    // Given binary threshold shifts, when exact exponential score zeros are fit, then parameters persist.
    for threshold in [-1.0_f64, -0.25, 0.125, 0.25, 0.5, 1.0, 2.0] {
        let data = [0.0, 0.0, 1.0, 1.0, 1.0, 3.0].map(|x| x + threshold);
        let fit = gpd_fit_mle(&data, threshold).unwrap();
        assert_eq!(fit.loc.to_bits(), threshold.to_bits());
        assert_eq!(fit.scale.to_bits(), 1.0_f64.to_bits());
        assert_eq!(fit.shape.to_bits(), 0.0_f64.to_bits());
    }
}
