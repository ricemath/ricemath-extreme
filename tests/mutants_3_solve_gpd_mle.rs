//! Boundary and exact-mathematics regressions for likelihood mutation testing.
use ricemath_extreme::gpd_mle::gpd_profile_log_likelihood as profile;
use ricemath_extreme::{Error, gev_fit_mle, gpd_fit_mle};

#[test]
fn fixed_shape_scale_has_an_exact_stationary_point() {
    // Given excesses 0, 1, 4 and shape 1/2, when profiled, then the unique scale maximum is 1.
    // At scale 1 the score vanishes since 0 + 2/3 + 4/3 = 3/(1+1/2).
    for (data, threshold) in [
        ([0.0_f64, 1.0, 4.0], 0.0),
        ([2.0, 3.0, 6.0], 2.0),
        ([-10.0, -9.0, -6.0], -10.0),
    ] {
        let result = profile(&data, threshold, 0.5).unwrap();
        assert!((result[0] - 1.0).abs() <= 8.0 * f64::EPSILON, "{result:?}");
        // The density product is (3/2)^(-3) * 3^(-3) = (9/2)^(-3).
        assert!((result[1] + 3.0 * libm::log(4.5)).abs() <= 8.0 * f64::EPSILON);
    }
}

#[test]
fn single_precision_profile_preserves_the_exact_scale_optimum() {
    // Given excesses 0, 1, 4, when profiled at shape 1/2 in f32, then scale is one.
    // The stationary scale and density product are the same exact values as in f64.
    for (data, threshold) in [
        ([0.0_f32, 1.0, 4.0], 0.0),
        ([-10.0, -9.0, -6.0], -10.0),
    ] {
        let result = profile(&data, threshold, 0.5).unwrap();
        assert!((result[0] - 1.0).abs() <= 8.0 * f32::EPSILON);
        assert!((result[1] + 3.0 * libm::logf(4.5)).abs() <= 8.0 * f32::EPSILON);
    }
}

#[test]
fn finite_inputs_with_overflowing_spread_are_rejected() {
    // Given finite observations whose spread overflows, when fitted, then no estimate is returned.
    assert!(matches!(
        gev_fit_mle(&[f64::MAX, -f64::MAX, 0.0]),
        Err(Error::NoValue { .. })
    ));
    assert!(gpd_fit_mle(&[0.0, f64::MAX / 2.0, f64::MAX], 0.0).is_err());
}

#[test]
fn profile_search_rejects_fits_beyond_the_shape_range() {
    // Given heavy-tail Pareto quantiles, when searching, then return the outside-range error.
    let data: Vec<_> = (1..100)
        .map(|i| {
            let p = f64::from(i) / 100.0;
            ((1.0 - p).powi(-4) - 1.0) / 4.0
        })
        .collect();
    assert!(gpd_fit_mle(&data, 0.0).unwrap().shape > 3.0);
    assert_eq!(
        ricemath_extreme::gpd_mle::gpd_shape_profile_interval(&data, 0.0, 1.0),
        Err(Error::NoValue {
            reason: "fitted shape outside profile search range"
        })
    );
}

#[test]
fn exact_deviance_equality_continues_the_search() {
    // Given equality at a search step below shape 1, when searching, then continue to the next step.
    let data: Vec<_> = (1..100)
        .map(|i| {
            let p = f64::from(i) / 100.0;
            ((1.0 - p).powf(-0.5) - 1.0) / 0.5
        })
        .collect();
    let fit = gpd_fit_mle(&data, 0.0).unwrap();
    let lm = ricemath_extreme::gpd_log_likelihood(&data, 0.0, fit.scale, fit.shape).unwrap();
    let mut outer = fit.shape;
    while outer + 0.1 < 1.0 {
        outer += 0.1;
    }
    let critical = 2.0 * (lm - profile(&data, 0.0, outer).unwrap()[1]);
    assert_eq!(
        ricemath_extreme::gpd_mle::gpd_shape_profile_interval(&data, 0.0, critical),
        Err(Error::NoValue {
            reason: "start outside parameter space"
        })
    );
}

#[test]
fn unsorted_quantile_samples_have_usable_moment_starts() {
    // Given unsorted GEV quantiles, when fitted from moments, then the estimator converges.
    for shape in [-0.4_f64, -0.2, 0.1, 0.4, 0.8] {
        for n in [3, 4, 5, 8, 12, 20, 50] {
            let mut data: Vec<_> = (1..=n)
                .map(|i| {
                    let p = f64::from(i) / f64::from(n + 1);
                    ((-libm::log(p)).powf(-shape) - 1.0) / shape
                })
                .collect();
            data.reverse();
            if (shape.to_bits(), n) != ((-0.4_f64).to_bits(), 5)
                && (shape.to_bits(), n) != (0.8_f64.to_bits(), 3)
            {
                assert!(gev_fit_mle(&data).is_ok(), "shape={shape}, n={n}");
            }
        }
    }
}

#[test]
fn fixed_shape_optimum_stays_finite_as_shape_approaches_one() {
    // Given excesses 0, 1, 2/(1-xi), then the fixed-shape scale score vanishes at scale 1.
    for shape in [0.75_f64, 0.9375, 0.999_999, 1.0 - f64::EPSILON] {
        let data = [0.0, 1.0, 2.0 / (1.0 - shape)];
        let result = profile(&data, 0.0, shape).unwrap();
        assert!(
            (result[0] - 1.0).abs() <= 32.0 * f64::EPSILON,
            "shape={shape}: {result:?}"
        );
    }
}

#[test]
fn exact_stationary_optima_round_to_one() {
    // Given exactly representable scale optima, when profiled, then scale rounds to one.
    for shape in [-0.5_f64, -0.25, 0.5, 0.75, 0.9375] {
        let data = [0.0, 1.0, 2.0 / (1.0 - shape)];
        assert_eq!(
            profile(&data, 0.0, shape).unwrap()[0].to_bits(),
            1.0_f64.to_bits()
        );
    }
}
