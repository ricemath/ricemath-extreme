//! GPD profile reference replay and likelihood-ratio interval properties.
mod common;
use ricemath_extreme::gpd_mle::{
    gpd_fit_mle, gpd_profile_log_likelihood, gpd_shape_profile_interval,
};
use ricemath_extreme::{Error, Float, gpd_log_likelihood};

fn properties<T: Float>() -> Result<(), Error> {
    let samples = common::samples();
    for (name, threshold) in [("gpd_a", 5.0), ("gpd_c", 2.0)] {
        let data: Vec<_> = samples[name].iter().map(|&x| T::from_f64(x)).collect();
        let threshold = T::from_f64(threshold);
        let fit = gpd_fit_mle(&data, threshold)?;
        let [scale, lp] = gpd_profile_log_likelihood(&data, threshold, fit.shape)?;
        let lm = gpd_log_likelihood(&data, threshold, fit.scale, fit.shape)?;
        let tolerance = T::from_f64(1024.0) * T::EPSILON;
        assert!((scale - fit.scale).abs() <= tolerance * (T::ONE + fit.scale));
        assert!((lp - lm).abs() <= tolerance * (T::ONE + lm.abs()));
        let mut previous = [fit.shape; 2];
        for critical in [2.0, 4.0] {
            let c = T::from_f64(critical);
            let [lo, hi] = gpd_shape_profile_interval(&data, threshold, c)?;
            assert!(lo < previous[0] && hi > previous[1]);
            for end in [lo, hi] {
                let p = gpd_profile_log_likelihood(&data, threshold, end)?;
                assert!((T::TWO * (lm - p[1]) - c).abs() <= tolerance * (T::ONE + lm.abs()));
            }
            previous = [lo, hi];
        }
    }
    Ok(())
}
#[test]
fn properties_f64() -> Result<(), Error> { properties::<f64>() }
#[test]
fn properties_f32() -> Result<(), Error> { properties::<f32>() }
