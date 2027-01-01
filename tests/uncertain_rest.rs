//! Given measured samples, the remaining uncertainty forms preserve values and analytic slopes.
use ricemath_extreme::{likelihood, threshold, uncertain::Measured};

fn m(value: f64, sd: f64) -> Measured<f64> {
    Measured::new(value, sd).unwrap()
}

#[test]
fn sums_and_mean_have_analytic_observation_slopes_and_plain_bits() {
    let data = [m(1.0, 0.03), m(2.0, 0.04)];
    let mut work = [0.0; 2];
    let (loc, scale, shape) = (m(0.0, 0.0), m(2.0, 0.0), m(0.0, 0.0));
    let gpd = likelihood::gpd_log_likelihood_u(&data, loc, scale, shape, &mut work).unwrap();
    assert_eq!(
        gpd.value.to_bits(),
        likelihood::gpd_log_likelihood(&[1.0_f64, 2.0], 0.0, 2.0, 0.0)
            .unwrap()
            .to_bits()
    );
    assert!((gpd.std_dev - 0.025).abs() < 1e-12);
    let gev = likelihood::gev_log_likelihood_u(&data, loc, scale, shape, &mut work).unwrap();
    let slope = |x: f64| (libm::exp(-x / 2.0) - 1.0) / 2.0;
    let sd = libm::hypot(0.03 * slope(1.0), 0.04 * slope(2.0));
    assert!((gev.std_dev - sd).abs() < 1e-12);
    assert_eq!(
        gev.value.to_bits(),
        likelihood::gev_log_likelihood(&[1.0_f64, 2.0], 0.0, 2.0, 0.0)
            .unwrap()
            .to_bits()
    );
    let r = likelihood::gev_r_largest_log_likelihood_u(
        &[data[1], data[0]],
        2,
        loc,
        scale,
        shape,
        &mut work,
    )
    .unwrap();
    assert!((r.std_dev - libm::hypot(0.02, 0.03 * slope(1.0))).abs() < 1e-12);
    assert_eq!(
        r.value.to_bits(),
        likelihood::gev_r_largest_log_likelihood(&[2.0_f64, 1.0], 2, 0.0, 2.0, 0.0)
            .unwrap()
            .to_bits()
    );
    let pp = likelihood::point_process_log_likelihood_u(
        &data,
        loc,
        m(1.0, 0.0),
        loc,
        scale,
        shape,
        &mut work,
    )
    .unwrap();
    assert!((pp.std_dev - 0.025).abs() < 1e-12);
    assert_eq!(
        pp.value.to_bits(),
        likelihood::point_process_log_likelihood(&[1.0_f64, 2.0], 0.0, 1.0, 0.0, 2.0, 0.0)
            .unwrap()
            .to_bits()
    );
    let mean = threshold::mean_excess_u(&data, m(0.0, 0.02), &mut work).unwrap();
    assert!((mean.std_dev - libm::hypot(0.025, 0.02)).abs() < 1e-12);
    assert_eq!(
        mean.value.to_bits(),
        threshold::mean_excess(&[1.0_f64, 2.0], 0.0)
            .unwrap()
            .to_bits()
    );
}

#[test]
fn shared_parameters_are_summed_before_squaring() {
    let data = [m(1.0, 0.0), m(2.0, 0.0)];
    let mut work = [0.0; 2];
    // Exponential scale score: -n/scale + sum(x)/scale^2 = -1/4.
    let result =
        likelihood::gpd_log_likelihood_u(&data, m(0.0, 0.0), m(2.0, 0.1), m(0.0, 0.0), &mut work)
            .unwrap();
    assert!((result.std_dev / 0.025 - 1.0).abs() < 1e-6);
    // Shared Gumbel location slope is sum(1-exp(-z))/scale.
    let result =
        likelihood::gev_log_likelihood_u(&data, m(0.0, 0.1), m(2.0, 0.0), m(0.0, 0.0), &mut work)
            .unwrap();
    let expected = 0.05 * (2.0 - libm::exp(-0.5) - libm::exp(-1.0));
    assert!((result.std_dev / expected - 1.0).abs() < 1e-6);
    let result = likelihood::gev_r_largest_log_likelihood_u(
        &[data[1], data[0]],
        2,
        m(0.0, 0.1),
        m(2.0, 0.0),
        m(0.0, 0.0),
        &mut work,
    )
    .unwrap();
    let expected = 0.05 * (2.0 - libm::exp(-0.5));
    assert!((result.std_dev / expected - 1.0).abs() < 1e-6);
    let result = likelihood::point_process_log_likelihood_u(
        &data,
        m(0.0, 0.0),
        m(2.0, 0.1),
        m(0.0, 0.0),
        m(2.0, 0.0),
        m(0.0, 0.0),
        &mut work,
    )
    .unwrap();
    assert!((result.std_dev / 0.1 - 1.0).abs() < 1e-6);
}

#[test]
fn zero_uncertainty_errors_workspaces_and_threshold_boundaries() {
    use ricemath_extreme::uncertain::{UncertainError, WarningKind};
    let data = [m(1.0, 0.0), m(2.0, 0.0)];
    let exact = threshold::mean_excess_u(&data, m(1.0, 0.0), &mut [0.0; 2]).unwrap();
    assert_eq!(exact.std_dev.to_bits(), 0.0_f64.to_bits());
    assert!(threshold::mean_excess_u(&data, m(1.0, 0.1), &mut [0.0; 2]).is_err());
    let near = threshold::mean_excess_u(&data, m(0.9, 0.1), &mut [0.0; 2]).unwrap();
    assert_eq!(near.warning.unwrap().kind, WarningKind::NearLimit);
    assert!(threshold::mean_excess_u(&data, m(0.0, 0.0), &mut [0.0; 1]).is_err());
    assert!(matches!(
        threshold::mean_excess_u(&data, m(3.0, 0.0), &mut [0.0; 2]),
        Err(UncertainError::Plain(_))
    ));
    assert!(
        likelihood::gpd_log_likelihood_u(
            &data,
            m(0.0, 0.0),
            m(-1.0, 0.0),
            m(0.0, 0.0),
            &mut [0.0; 2]
        )
        .is_err()
    );
    let pp = likelihood::point_process_log_likelihood_u(
        &[],
        m(0.0, 0.0),
        m(2.0, 0.1),
        m(0.0, 0.0),
        m(2.0, 0.0),
        m(0.0, 0.0),
        &mut [],
    )
    .unwrap();
    assert!((pp.std_dev - 0.1).abs() < 1e-8);
}
