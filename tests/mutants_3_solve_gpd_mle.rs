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
fn equality_at_upper_search_boundary_is_not_a_strict_crossing() {
    // Given critical equal to deviance at shape 3, when searching, then no strict crossing exists.
    let data: Vec<_> = (1..100)
        .map(|i| {
            let p = f64::from(i) / 100.0;
            ((1.0 - p).powi(-2) - 1.0) / 2.0
        })
        .collect();
    let fit = gpd_fit_mle(&data, 0.0).unwrap();
    let lm = ricemath_extreme::gpd_log_likelihood(&data, 0.0, fit.scale, fit.shape).unwrap();
    let critical = 2.0 * (lm - profile(&data, 0.0, 3.0).unwrap()[1]);
    assert_eq!(
        ricemath_extreme::gpd_mle::gpd_shape_profile_interval(&data, 0.0, critical),
        Err(Error::NoValue {
            reason: "profile endpoint outside search range"
        })
    );
}

#[test]
fn explore_unsorted_starts() {
    for shape in [-0.4_f64, -0.2, 0.1, 0.4, 0.8] {
        for n in [3, 4, 5, 8, 12, 20, 50] {
            let mut data: Vec<_> = (1..=n)
                .map(|i| {
                    let p = f64::from(i) / f64::from(n + 1);
                    ((-libm::log(p)).powf(-shape) - 1.0) / shape
                })
                .collect();
            data.reverse();
            println!("start {shape} {n}: {:?}", gev_fit_mle(&data).map(|_| ()));
        }
    }
}
