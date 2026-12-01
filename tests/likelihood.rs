//! Likelihood replay routes O and X, and route P properties and input boundaries.

mod common;

use common::Out;
use ricemath_extreme::Error;
use ricemath_extreme::gev::gev_ln_pdf;
use ricemath_extreme::likelihood::{gev_log_likelihood, gpd_log_likelihood};

#[test]
fn gev_replay_f64() {
    let r = common::replay::<f64, _>("gev_log_likelihood", |d, a| {
        gev_log_likelihood(d, a[0], a[1], a[2]).map(Out::Value)
    });
    assert_eq!(r.counts(), (25, 6));
}

#[test]
fn gev_replay_f32() {
    let r = common::replay::<f32, _>("gev_log_likelihood", |d, a| {
        gev_log_likelihood(d, a[0], a[1], a[2]).map(Out::Value)
    });
    assert_eq!(r.counts(), (25, 6));
}

#[test]
fn gpd_replay_f64() {
    let r = common::replay::<f64, _>("gpd_log_likelihood", |d, a| {
        gpd_log_likelihood(d, a[0], a[1], a[2]).map(Out::Value)
    });
    assert_eq!(r.counts(), (21, 5));
}

#[test]
fn gpd_replay_f32() {
    let r = common::replay::<f32, _>("gpd_log_likelihood", |d, a| {
        gpd_log_likelihood(d, a[0], a[1], a[2]).map(Out::Value)
    });
    assert_eq!(r.counts(), (21, 5));
}

fn close(actual: f64, expected: f64, relative: f64) {
    assert!((actual - expected).abs() <= relative * expected.abs());
}

#[test]
fn gev_matches_sum_of_log_densities() {
    let data = [-0.5_f64, 0.0, 2.0, 0.25, 1.0];
    for shape in [-0.25, -1e-12, 0.0, 1e-12, 0.5] {
        let sum: f64 = data
            .iter()
            .map(|&x| gev_ln_pdf(x, 0.5, 2.0, shape).unwrap())
            .sum();
        close(
            gev_log_likelihood(&data, 0.5, 2.0, shape).unwrap(),
            sum,
            1e-13,
        );
    }
}

#[test]
fn reversing_data_preserves_likelihood() {
    let mut data = [0.0_f64, 2.0, 0.25, 1.0, 3.0];
    for shape in [-0.25, 0.0, 0.5] {
        let gev = gev_log_likelihood(&data, 0.5, 2.0, shape).unwrap();
        let gpd = gpd_log_likelihood(&data, 0.0, 2.0, shape).unwrap();
        data.reverse();
        close(
            gev_log_likelihood(&data, 0.5, 2.0, shape).unwrap(),
            gev,
            1e-13,
        );
        close(
            gpd_log_likelihood(&data, 0.0, 2.0, shape).unwrap(),
            gpd,
            1e-13,
        );
    }
}

#[test]
fn continuous_at_shape_zero() {
    let data = [0.0_f64, 2.0, 0.25, 1.0, 3.0];
    let gev = gev_log_likelihood(&data, 0.5, 2.0, 0.0).unwrap();
    let gpd = gpd_log_likelihood(&data, 0.0, 2.0, 0.0).unwrap();
    for shape in [-1e-12, 1e-12] {
        close(
            gev_log_likelihood(&data, 0.5, 2.0, shape).unwrap(),
            gev,
            1e-10,
        );
        close(
            gpd_log_likelihood(&data, 0.0, 2.0, shape).unwrap(),
            gpd,
            1e-10,
        );
    }
}

#[test]
fn outside_and_at_support_ends() {
    for x in [-2.0_f64, -1.0] {
        assert!(matches!(
            gev_log_likelihood(&[x], 0.0, 1.0, 1.0),
            Err(Error::NoValue { .. })
        ));
    }
    for x in [1.0_f64, 2.0] {
        assert!(matches!(
            gev_log_likelihood(&[x], 0.0, 1.0, -1.0),
            Err(Error::NoValue { .. })
        ));
        assert!(matches!(
            gpd_log_likelihood(&[x], 0.0, 1.0, -1.0),
            Err(Error::NoValue { .. })
        ));
    }
    assert!(matches!(
        gpd_log_likelihood(&[-0.5_f64], 0.0, 1.0, 0.0),
        Err(Error::NoValue { .. })
    ));
    assert_eq!(gpd_log_likelihood(&[0.0_f64], 0.0, 1.0, 0.5), Ok(0.0));
}

#[test]
fn empty_and_nonfinite_data_checked_before_parameters() {
    for data in [&[][..], &[f64::NAN][..], &[f64::INFINITY][..]] {
        assert!(matches!(
            gev_log_likelihood(data, f64::NAN, 0.0, f64::NAN),
            Err(Error::InvalidInput { name: "data", .. })
        ));
        assert!(matches!(
            gpd_log_likelihood(data, f64::NAN, 0.0, f64::NAN),
            Err(Error::InvalidInput { name: "data", .. })
        ));
    }
}
