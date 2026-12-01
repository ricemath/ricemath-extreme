//! The PWM fits: replay of every fixture row and the route P properties.

mod common;

use common::Out;
use ricemath_extreme::pwm_fit::{gev_fit_pwm, gpd_fit_pwm};
use ricemath_extreme::sample::sample_l_moments;
use ricemath_extreme::{Error, Float};

fn replay_gev<T: Float>() -> (usize, usize) {
    let r = common::replay::<T, _>("gev_fit_pwm", |d, _| gev_fit_pwm(d).map(Out::from));
    r.counts()
}

fn replay_gpd<T: Float>() -> (usize, usize) {
    let r = common::replay::<T, _>("gpd_fit_pwm", |d, a| gpd_fit_pwm(d, a[0]).map(Out::from));
    r.counts()
}

#[test]
fn replay_gev_f64() {
    assert_eq!(replay_gev::<f64>(), (27, 12));
}

#[test]
fn replay_gev_f32() {
    assert_eq!(replay_gev::<f32>(), (27, 12));
}

#[test]
fn replay_gpd_f64() {
    assert_eq!(replay_gpd::<f64>(), (30, 18));
}

#[test]
fn replay_gpd_f32() {
    assert_eq!(replay_gpd::<f32>(), (30, 18));
}

/// `x_i = 5 + 2 i^1.3` for `i = 1 ..= n`, already sorted.
fn power_series(n: u8) -> Vec<f64> {
    let mut data = Vec::new();
    let mut i = 1u8;
    while i <= n {
        let t = f64::from(i);
        data.push(5.0 + 2.0 * t.powf(1.3));
        i += 1;
    }
    data
}

/// `tau3(xi) = 2 a(3) / a(2) - 3` with `a(c) = ln(c) exprel(xi ln c)` (module doc).
fn tau3(xi: f64) -> f64 {
    fn factor(c: f64, xi: f64) -> f64 {
        let ln_c = Float::ln(c);
        let v = xi * ln_c;
        let rel = if v.to_bits() == 0.0_f64.to_bits() {
            1.0
        } else {
            Float::exp_m1(v) / v
        };
        ln_c * rel
    }
    2.0 * factor(3.0, xi) / factor(2.0, xi) - 3.0
}

#[test]
fn shift_and_scale_move_location_and_scale() {
    let data = power_series(40);
    let fit = gev_fit_pwm(&data).unwrap();
    let moved: Vec<f64> = data.iter().map(|v| 100.0 + 3.0 * v).collect();
    let scaled = gev_fit_pwm(&moved).unwrap();
    let loc = 100.0 + 3.0 * fit.loc;
    let scale = 3.0 * fit.scale;
    assert!((scaled.loc - loc).abs() <= 1e-12 * loc.abs());
    assert!((scaled.scale - scale).abs() <= 1e-12 * scale.abs());
    assert!((scaled.shape - fit.shape).abs() <= 1e-12);

    let threshold = data[0];
    let gpd = gpd_fit_pwm(&data, threshold).unwrap();
    assert_eq!(gpd.loc.to_bits(), threshold.to_bits());
    let moved_threshold = 100.0 + 3.0 * threshold;
    let gpd_moved = gpd_fit_pwm(&moved, moved_threshold).unwrap();
    assert_eq!(gpd_moved.loc.to_bits(), moved_threshold.to_bits());
    assert!((gpd_moved.scale - 3.0 * gpd.scale).abs() <= 1e-12 * (3.0 * gpd.scale).abs());
    assert!((gpd_moved.shape - gpd.shape).abs() <= 1e-12);
}

#[test]
fn fitted_tau3_matches_sample_t3() {
    for shape in [-0.4_f64, -1.0e-9, 0.0, 0.2, 0.6] {
        let mut data = Vec::new();
        let mut i = 1u8;
        while i <= 40 {
            let p = f64::from(i) / 41.0;
            data.push(ricemath_extreme::gev_quantile(p, 5.0, 2.0, shape).unwrap());
            i += 1;
        }
        let fit = gev_fit_pwm(&data).unwrap();
        let t3 = sample_l_moments(&data).unwrap().t3;
        let gap = (tau3(fit.shape) - t3).abs();
        assert!(gap <= 1e-13, "shape {shape}: gap {gap}");
    }
}

#[test]
fn rejects_unsorted_short_and_flat_samples() {
    let unsorted = [1.0_f64, 3.0, 2.0, 4.0];
    assert!(matches!(
        gev_fit_pwm(&unsorted),
        Err(Error::InvalidInput { name: "data", .. })
    ));
    assert!(matches!(
        gev_fit_pwm(&[1.0_f64, 2.0]),
        Err(Error::InvalidInput { name: "data", .. })
    ));
    assert!(matches!(
        gev_fit_pwm(&[2.0_f64, 2.0, 2.0, 2.0]),
        Err(Error::NoValue { .. })
    ));
    assert!(matches!(
        gpd_fit_pwm(&unsorted, 0.0),
        Err(Error::InvalidInput { name: "data", .. })
    ));
    assert!(matches!(
        gpd_fit_pwm(&[1.0_f64, 2.0], 0.0),
        Err(Error::InvalidInput { name: "data", .. })
    ));
    assert!(matches!(
        gpd_fit_pwm(&[2.0_f64, 2.0, 2.0], 0.0),
        Err(Error::NoValue { .. })
    ));
}

#[test]
fn gpd_rejects_a_value_below_the_threshold_and_loc_is_the_threshold() {
    assert!(matches!(
        gpd_fit_pwm(&[1.0_f64, 2.0, 3.0], 1.5),
        Err(Error::InvalidInput { name: "data", .. })
    ));
    let fit = gpd_fit_pwm(&[1.0_f64, 2.0, 4.0], 1.0).unwrap();
    assert_eq!(fit.loc.to_bits(), 1.0_f64.to_bits());
}
