//! Public witnesses for the Newton iteration limit of the maximum likelihood fits.
use ricemath_extreme::{Error, gev_fit_mle, gpd_fit_mle};

#[test]
fn public_iteration_limit_witnesses() {
    // Given data that no Newton step can fit, when the fit runs, then the limit is reported in both widths.
    let gpd = [1.0_f64, 2.0, 3.0, 4.0, 1000.0, 1e6];
    let gev = [0.5_f64, 0.5, 0.5, 100.0, 100.0];
    let limit = Err(Error::NoConvergence {
        reason: "Newton iteration limit",
    });
    assert_eq!(gpd_fit_mle(&gpd, 0.0), limit);
    assert_eq!(gev_fit_mle(&gev), limit);
    let g32 = gpd.map(<f32 as ricemath_extreme::Float>::from_f64);
    let e32 = gev.map(<f32 as ricemath_extreme::Float>::from_f64);
    assert!(matches!(
        gpd_fit_mle(&g32, 0.0),
        Err(Error::NoConvergence { .. })
    ));
    assert!(matches!(
        gev_fit_mle(&e32),
        Err(Error::NoConvergence { .. })
    ));
}
