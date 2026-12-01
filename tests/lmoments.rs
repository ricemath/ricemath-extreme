//! Replay of the GEV and GPD distribution L-moments, and the route P properties.

mod common;

use common::Out;
use ricemath_extreme::lmoments::{gev_l_moments, gpd_l_moments};
use ricemath_extreme::moments::{gev_mean, gpd_mean};
use ricemath_extreme::{Error, Float};

#[test]
fn replay_gev_l_moments_f64() {
    let r = common::replay::<f64, _>("gev_l_moments", |_, a| {
        gev_l_moments(a[0], a[1], a[2]).map(Out::from)
    });
    assert_eq!(r.counts(), (344, 56));
}

#[test]
fn replay_gev_l_moments_f32() {
    let r = common::replay::<f32, _>("gev_l_moments", |_, a| {
        gev_l_moments(a[0], a[1], a[2]).map(Out::from)
    });
    assert_eq!(r.counts(), (344, 56));
}

#[test]
fn replay_gpd_l_moments_f64() {
    let r = common::replay::<f64, _>("gpd_l_moments", |_, a| {
        gpd_l_moments(a[0], a[1], a[2]).map(Out::from)
    });
    assert_eq!(r.counts(), (344, 56));
}

#[test]
fn replay_gpd_l_moments_f32() {
    let r = common::replay::<f32, _>("gpd_l_moments", |_, a| {
        gpd_l_moments(a[0], a[1], a[2]).map(Out::from)
    });
    assert_eq!(r.counts(), (344, 56));
}

fn rel_close(got: f64, want: f64, tol: f64) -> bool {
    (got - want).abs() <= tol * got.abs().max(want.abs())
}

fn l1_matches_the_mean<T: Float>() {
    for shape in [-1.0_f64, -0.2, 0.0, 0.3, 0.9] {
        for (loc, scale) in [(0.0_f64, 1.0), (10.0, 2.5)] {
            let loc = T::from_f64(loc);
            let scale = T::from_f64(scale);
            let shape = T::from_f64(shape);
            let gev = gev_l_moments(loc, scale, shape).unwrap();
            let gpd = gpd_l_moments(loc, scale, shape).unwrap();
            let gev_m = gev_mean(loc, scale, shape).unwrap();
            let gpd_m = gpd_mean(loc, scale, shape).unwrap();
            assert!(
                rel_close(gev.l1.to_f64(), gev_m.to_f64(), 1e-15),
                "gev l1 {loc} {scale} {shape}: {} {}",
                gev.l1,
                gev_m
            );
            assert!(
                rel_close(gpd.l1.to_f64(), gpd_m.to_f64(), 1e-15),
                "gpd l1 {loc} {scale} {shape}: {} {}",
                gpd.l1,
                gpd_m
            );
        }
    }
}

#[test]
fn l1_matches_the_mean_f64() {
    l1_matches_the_mean::<f64>();
}

#[test]
fn l1_matches_the_mean_f32() {
    l1_matches_the_mean::<f32>();
}

fn positive_scale_and_product<T: Float>() {
    for shape in [-1.0_f64, -0.2, 0.0, 0.3, 0.9] {
        let shape = T::from_f64(shape);
        for (loc, scale) in [(0.0_f64, 1.0), (10.0, 2.5)] {
            let loc = T::from_f64(loc);
            let scale = T::from_f64(scale);
            for m in [
                gev_l_moments(loc, scale, shape).unwrap(),
                gpd_l_moments(loc, scale, shape).unwrap(),
            ] {
                assert!(m.l2 > T::ZERO, "{loc} {scale} {shape}");
                let product = m.t3 * m.l2;
                assert!(
                    (m.l3 - product).abs() <= T::EPSILON * product.abs().max(m.l2),
                    "{loc} {scale} {shape}: {} {}",
                    m.l3,
                    product
                );
            }
        }
    }
}

#[test]
fn l2_positive_and_l3_equals_t3_times_l2() {
    positive_scale_and_product::<f64>();
    positive_scale_and_product::<f32>();
}

fn t3_rises<T: Float>() {
    let shapes = [-2.0_f64, -0.5, 0.0, 0.5, 0.9];
    let mut prev_gev = -T::INFINITY;
    let mut prev_gpd = -T::INFINITY;
    for shape in shapes {
        let shape = T::from_f64(shape);
        let gev = gev_l_moments(T::ZERO, T::ONE, shape).unwrap();
        let gpd = gpd_l_moments(T::ZERO, T::ONE, shape).unwrap();
        assert!(gev.t3 > prev_gev, "{shape}");
        assert!(gpd.t3 > prev_gpd, "{shape}");
        prev_gev = gev.t3;
        prev_gpd = gpd.t3;
    }
}

#[test]
fn t3_rises_with_the_shape() {
    t3_rises::<f64>();
    t3_rises::<f32>();
}

#[test]
fn gev_gumbel_limit_within_8_eps_and_nearby_shapes() {
    let ln2 = core::f64::consts::LN_2;
    let scale = 2.5_f64;
    let l2 = scale * ln2;
    let t3 = 2.0 * 3.0_f64.ln() / ln2 - 3.0;
    let m = gev_l_moments(10.0, scale, 0.0).unwrap();
    assert!(
        (m.l2 - l2).abs() <= 8.0 * f64::EPSILON,
        "{} {l2}",
        m.l2
    );
    assert!(
        (m.t3 - t3).abs() <= 8.0 * f64::EPSILON,
        "{} {t3}",
        m.t3
    );
    for shape in [1e-12_f64, -1e-12] {
        let near = gev_l_moments(10.0, scale, shape).unwrap();
        assert!(
            rel_close(near.l2, m.l2, 1e-11),
            "{shape}: {} {}",
            near.l2,
            m.l2
        );
        assert!(
            rel_close(near.t3, m.t3, 1e-11),
            "{shape}: {} {}",
            near.t3,
            m.t3
        );
    }
}

#[test]
fn shape_at_least_one_and_scale_zero_are_errors() {
    assert!(matches!(
        gev_l_moments(0.0_f64, 1.0, 1.0),
        Err(Error::NoValue { .. })
    ));
    assert!(matches!(
        gev_l_moments(0.0_f32, 1.0, 1.0),
        Err(Error::NoValue { .. })
    ));
    assert!(matches!(
        gpd_l_moments(0.0_f64, 1.0, 1.0),
        Err(Error::NoValue { .. })
    ));
    assert!(matches!(
        gev_l_moments(0.0_f64, 0.0, 0.1),
        Err(Error::InvalidInput { name: "scale", .. })
    ));
    assert!(matches!(
        gpd_l_moments(0.0_f32, 0.0, 0.1),
        Err(Error::InvalidInput { name: "scale", .. })
    ));
}
