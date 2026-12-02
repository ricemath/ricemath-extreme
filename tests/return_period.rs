//! Return-period and normal-interval oracle replays and inverse properties.
use ricemath_extreme::return_level::{
    gev_return_level, gev_return_level_interval, gev_return_period, gpd_return_level,
    gpd_return_level_interval, gpd_return_period,
};
use ricemath_extreme::{Error, Float};

fn properties<T: Float>() -> Result<(), Error> {
    let t = T::from_f64;
    let zero = [[T::ZERO; 3]; 3];
    let cov = [[t(0.01), T::ZERO, T::ZERO]; 3];
    for shape in [-0.1, -1e-12, 0.0, 0.1, 1.0].map(t) {
        for period in [2.0, 10.0, 100.0, 1e4, 1e6].map(t) {
            let level = gev_return_level(period, T::ZERO, T::ONE, shape)?;
            let back = gev_return_period(level, T::ZERO, T::ONE, shape)?;
            assert!((back - period).abs() <= t(64.0) * T::EPSILON * period);
            let level_g = gpd_return_level(period, T::ONE, T::ZERO, T::ONE, shape)?;
            let back = gpd_return_period(level_g, T::ONE, T::ZERO, T::ONE, shape)?;
            assert!((back - period).abs() <= t(64.0) * T::EPSILON * period);
            for c in [zero, cov.map(|_| [T::ZERO; 3])] {
                assert_eq!(gev_return_level_interval(period, T::ZERO, T::ONE, shape, &c, t(1.96))?, [level; 2]);
                assert_eq!(gpd_return_level_interval(period, T::ONE, T::ZERO, T::ONE, shape, &c, t(2.576))?, [level_g; 2]);
            }
        }
    }
    Ok(())
}

#[test]
fn route_p_round_trips_and_zero_width() -> Result<(), Error> {
    properties::<f64>()?;
    properties::<f32>()
}

#[test]
fn support_and_input_order() -> Result<(), Error> {
    assert_eq!(gev_return_period(-2.0_f64, 0.0, 1.0, 1.0)?, 1.0);
    assert!(matches!(gev_return_period(2.0_f64, 0.0, 1.0, -0.5), Err(Error::NoValue { .. })));
    assert!(matches!(gpd_return_period(-1.0_f64, 0.5, 0.0, 1.0, 0.0), Err(Error::InvalidInput { name: "level", .. })));
    assert!(matches!(gev_return_period(f64::NAN, f64::NAN, 0.0, 0.0), Err(Error::InvalidInput { name: "level", .. })));
    Ok(())
}
