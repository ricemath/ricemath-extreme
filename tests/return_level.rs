//! Return-level fixture replays (routes O and X) and distribution properties (route P).
mod common;
use common::Out;

use ricemath_extreme::Error;
use ricemath_extreme::gev::gev_quantile;
use ricemath_extreme::return_level::{gev_return_level, gpd_return_level};

#[test]
fn gev_replay_f64() {
    let r = common::replay::<f64, _>("gev_return_level", |_, a| {
        gev_return_level(a[0], a[1], a[2], a[3]).map(Out::Value)
    });
    assert_eq!(r.counts(), (280, 7));
}

#[test]
fn gev_replay_f32() {
    let r = common::replay::<f32, _>("gev_return_level", |_, a| {
        gev_return_level(a[0], a[1], a[2], a[3]).map(Out::Value)
    });
    assert_eq!(r.counts(), (280, 7));
}

#[test]
fn gpd_replay_f64() {
    let r = common::replay::<f64, _>("gpd_return_level", |_, a| {
        gpd_return_level(a[0], a[1], a[2], a[3], a[4]).map(Out::Value)
    });
    assert_eq!(r.counts(), (598, 208));
}

#[test]
fn gpd_replay_f32() {
    let r = common::replay::<f32, _>("gpd_return_level", |_, a| {
        gpd_return_level(a[0], a[1], a[2], a[3], a[4]).map(Out::Value)
    });
    assert_eq!(r.counts(), (598, 208));
}

#[test]
fn gev_agrees_with_exact_probability_quantile() -> Result<(), Error> {
    for shape in [-0.3, 0.0, 0.4] {
        for period in [2.0_f64, 4.0, 1024.0] {
            let level = gev_return_level(period, 2.0, 1.5, shape)?;
            let quantile = gev_quantile(1.0 - 1.0 / period, 2.0, 1.5, shape)?;
            assert!((level - quantile).abs() <= 1e-14 * quantile.abs());
        }
    }
    Ok(())
}

#[test]
fn levels_rise_with_period() -> Result<(), Error> {
    for shape in [-0.3, 0.0, 0.4] {
        let mut previous = f64::NEG_INFINITY;
        for period in [1.5_f64, 10.0, 100.0, 1e4] {
            let level = gev_return_level(period, 2.0, 1.5, shape)?;
            assert!(level > previous);
            previous = level;
        }
        previous = f64::NEG_INFINITY;
        for period in [20.0_f64, 100.0, 1e4] {
            let level = gpd_return_level(period, 0.05, 2.0, 1.5, shape)?;
            assert!(level > previous);
            previous = level;
        }
    }
    Ok(())
}

#[test]
fn one_expected_exceedance_returns_threshold() -> Result<(), Error> {
    for shape in [-0.3, 0.0, 0.4] {
        let level = gpd_return_level(20.0_f64, 0.05, 2.0, 1.5, shape)?;
        assert_eq!(level.to_bits(), 2.0_f64.to_bits());
    }
    Ok(())
}

#[test]
fn continuous_at_zero_shape() -> Result<(), Error> {
    for period in [20.0_f64, 100.0, 1e4] {
        let gev = gev_return_level(period, 2.0, 1.5, 0.0)?;
        let gpd = gpd_return_level(period, 0.05, 2.0, 1.5, 0.0)?;
        for shape in [-1e-12, 1e-12] {
            let near_gev = gev_return_level(period, 2.0, 1.5, shape)?;
            let near_gpd = gpd_return_level(period, 0.05, 2.0, 1.5, shape)?;
            assert!((near_gev - gev).abs() <= 1e-11 * gev.abs());
            assert!((near_gpd - gpd).abs() <= 1e-11 * gpd.abs());
        }
    }
    Ok(())
}

#[test]
fn invalid_period_rate_and_level_below_threshold() {
    assert!(matches!(
        gev_return_level(1.0_f64, 0.0, 1.0, 0.0),
        Err(Error::InvalidInput { name: "period", .. })
    ));
    assert!(matches!(
        gpd_return_level(10.0_f64, 0.05, 2.0, 1.5, 0.0),
        Err(Error::NoValue { .. })
    ));
    assert!(matches!(
        gpd_return_level(10.0_f64, 1.5, 2.0, 1.5, 0.0),
        Err(Error::InvalidInput { name: "rate", .. })
    ));
}

#[test]
fn invalid_inputs_are_checked_in_argument_order() {
    let nan = f64::NAN;
    for (args, name) in [
        ([nan, nan, 0.0, nan], "period"),
        ([2.0, nan, 0.0, nan], "loc"),
        ([2.0, 0.0, 0.0, nan], "scale"),
        ([2.0, 0.0, 1.0, nan], "shape"),
    ] {
        let [period, loc, scale, shape] = args;
        assert!(matches!(
            gev_return_level(period, loc, scale, shape),
            Err(Error::InvalidInput { name: got, .. }) if got == name
        ));
    }
    for (args, name) in [
        ([nan, nan, nan, 0.0, nan], "period"),
        ([10.0, nan, nan, 0.0, nan], "rate"),
        ([10.0, 0.05, nan, 0.0, nan], "threshold"),
        ([10.0, 0.05, 0.0, 0.0, nan], "scale"),
        ([10.0, 0.05, 0.0, 1.0, nan], "shape"),
    ] {
        let [period, rate, threshold, scale, shape] = args;
        assert!(matches!(
            gpd_return_level(period, rate, threshold, scale, shape),
            Err(Error::InvalidInput { name: got, .. }) if got == name
        ));
    }
}
