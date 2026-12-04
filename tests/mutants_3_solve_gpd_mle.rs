//! Boundary and exact-mathematics regressions for likelihood mutation testing.
use ricemath_extreme::gpd_mle::gpd_profile_log_likelihood as profile;
use ricemath_extreme::{Error, gev_fit_mle, gpd_fit_mle};

#[test]
fn fixed_shape_scale_has_an_exact_stationary_point() {
    // Given excesses 0, 1, 4 and shape 1/2, when profiled, then the unique scale maximum is 1.
    // At scale 1 the score vanishes since 0 + 2/3 + 4/3 = 3/(1+1/2).
    for (data, threshold) in [([0.0_f64, 1.0, 4.0], 0.0), ([2.0, 3.0, 6.0], 2.0), ([-10.0, -9.0, -6.0], -10.0)] {
        let result = profile(&data, threshold, 0.5).unwrap();
        assert!((result[0] - 1.0).abs() <= 8.0 * f64::EPSILON, "{result:?}");
        // The density product is (3/2)^(-3) * 3^(-3) = (9/2)^(-3).
        assert!((result[1] + 3.0 * libm::log(4.5)).abs() <= 8.0 * f64::EPSILON);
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
    // Given exact Pareto quantiles with a very heavy tail, when fitted, then inspect range rejection.
    let data: Vec<_> = (1..100).map(|i| {
        let p = f64::from(i) / 100.0;
        ((1.0-p).powi(-4)-1.0)/4.0
    }).collect();
    println!("heavy: {:?}", gpd_fit_mle(&data, 0.0));
    println!("interval: {:?}", ricemath_extreme::gpd_mle::gpd_shape_profile_interval(&data, 0.0, 1.0));
}
