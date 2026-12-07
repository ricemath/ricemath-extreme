//! Probe.
use ricemath_extreme::{gev_fit_mle, gpd_fit_mle};
#[test]
fn probe() {
    let sets: [&[f64]; 5] = [
        &[1.0, 1.0, 1.0, 1.0, 1.0],
        &[1.0, 2.0, 3.0, 4.0, 1000.0, 1e6],
        &[0.5, 0.5, 0.5, 100.0, 100.0],
        &[1.0, 2.0, 3.0],
        &[1.0, 1.0, 1.0, 2.0, 2.0, 2.0, 3.0],
    ];
    for s in sets {
        println!("gev {:?} -> {:?}", s, gev_fit_mle(s));
        println!("gpd {:?} -> {:?}", s, gpd_fit_mle(s, 0.0));
    }
}
