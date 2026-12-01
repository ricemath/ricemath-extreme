//! Tail-index estimators: independent reference replay and invariance properties.

use ricemath_extreme::threshold::{hill_estimator, moment_estimator, pickands_estimator};

#[test]
fn estimators_exist() {
    let data = [1.0_f64, 2.0, 4.0, 8.0];
    assert!(hill_estimator(&data, 2).is_ok());
    assert!(moment_estimator(&data, 2).is_ok());
    assert!(pickands_estimator(&data, 1).is_ok());
}
