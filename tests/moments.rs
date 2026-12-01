//! The moments of the seed: the replay of every fixture row and the route P properties.

mod common;

use common::Out;
use ricemath_extreme::moments::{gev_mean, gev_variance, gpd_mean, gpd_variance};
use ricemath_extreme::{Error, Float};

fn replay_all<T: Float>() -> Vec<(usize, usize)> {
    vec![
        common::replay::<T, _>("gev_mean", |_, a| {
            gev_mean(a[0], a[1], a[2]).map(Out::Value)
        })
        .counts(),
        common::replay::<T, _>("gev_variance", |_, a| {
            gev_variance(a[0], a[1], a[2]).map(Out::Value)
        })
        .counts(),
        common::replay::<T, _>("gpd_mean", |_, a| {
            gpd_mean(a[0], a[1], a[2]).map(Out::Value)
        })
        .counts(),
        common::replay::<T, _>("gpd_variance", |_, a| {
            gpd_variance(a[0], a[1], a[2]).map(Out::Value)
        })
        .counts(),
    ]
}

/// (rows, error rows) of `gev_mean`, `gev_variance`, `gpd_mean`, `gpd_variance`.
const COUNTS_F64: [(usize, usize); 4] = [(86, 14), (86, 23), (86, 14), (86, 23)];
const COUNTS_F32: [(usize, usize); 4] = [(86, 14), (86, 23), (86, 14), (86, 23)];

#[test]
fn replay_f64() {
    assert_eq!(replay_all::<f64>(), COUNTS_F64);
}

#[test]
fn replay_f32() {
    assert_eq!(replay_all::<f32>(), COUNTS_F32);
}

#[test]
fn location_and_scale_rules() {
    for k in [-0.6_f64, -1e-10, 0.0, 0.2, 0.45] {
        let m = gev_mean(0.0, 1.0, k).unwrap();
        let v = gev_variance(0.0, 1.0, k).unwrap();
        let m2 = gev_mean(7.0, 3.0, k).unwrap();
        let v2 = gev_variance(7.0, 3.0, k).unwrap();
        assert!(
            (m2 - (7.0 + 3.0 * m)).abs() <= 1e-14 * (1.0 + m2.abs()),
            "{k}"
        );
        assert!((v2 - 9.0 * v).abs() <= 1e-14 * v2, "{k}");
        assert!(v > 0.0);
    }
}

#[test]
fn continuous_at_shape_zero() {
    let m0 = gev_mean(0.0_f64, 1.0, 0.0).unwrap();
    let v0 = gev_variance(0.0_f64, 1.0, 0.0).unwrap();
    for k in [1e-12_f64, -1e-12] {
        assert!((gev_mean(0.0, 1.0, k).unwrap() - m0).abs() <= 1e-11);
        assert!((gev_variance(0.0, 1.0, k).unwrap() - v0).abs() <= 1e-11);
    }
    assert!(matches!(
        gev_mean(0.0_f32, 1.0, 1.0),
        Err(Error::NoValue { .. })
    ));
    // GPD shape 0 is the exponential distribution: mean scale, variance scale^2.
    assert!((gpd_mean(2.0_f64, 3.0, 0.0).unwrap() - 5.0).abs() <= 1e-15);
    assert!((gpd_variance(2.0_f64, 3.0, 0.0).unwrap() - 9.0).abs() <= 1e-14);
}
