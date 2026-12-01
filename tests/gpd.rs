//! The GPD distribution functions: the replay of every fixture row (routes O and X, the error
//! rows) and the route P properties.

mod common;

use common::Out;
use ricemath_extreme::Error;
use ricemath_extreme::gpd::{gpd_cdf, gpd_ln_pdf, gpd_pdf, gpd_quantile, gpd_sf};

#[test]
fn replay_gpd_pdf_f64() {
    let r = common::replay::<f64, _>("gpd_pdf", |_, a| {
        gpd_pdf(a[0], a[1], a[2], a[3]).map(Out::Value)
    });
    assert_eq!(r.counts(), (452, 14));
}

#[test]
fn replay_gpd_pdf_f32() {
    let r = common::replay::<f32, _>("gpd_pdf", |_, a| {
        gpd_pdf(a[0], a[1], a[2], a[3]).map(Out::Value)
    });
    assert_eq!(r.counts(), (435, 14));
}

#[test]
fn replay_gpd_ln_pdf_f64() {
    let r = common::replay::<f64, _>("gpd_ln_pdf", |_, a| {
        gpd_ln_pdf(a[0], a[1], a[2], a[3]).map(Out::Value)
    });
    assert_eq!(r.counts(), (467, 128));
}

#[test]
fn replay_gpd_ln_pdf_f32() {
    let r = common::replay::<f32, _>("gpd_ln_pdf", |_, a| {
        gpd_ln_pdf(a[0], a[1], a[2], a[3]).map(Out::Value)
    });
    assert_eq!(r.counts(), (467, 132));
}

#[test]
fn replay_gpd_cdf_f64() {
    let r = common::replay::<f64, _>("gpd_cdf", |_, a| {
        gpd_cdf(a[0], a[1], a[2], a[3]).map(Out::Value)
    });
    assert_eq!(r.counts(), (467, 14));
}

#[test]
fn replay_gpd_cdf_f32() {
    let r = common::replay::<f32, _>("gpd_cdf", |_, a| {
        gpd_cdf(a[0], a[1], a[2], a[3]).map(Out::Value)
    });
    assert_eq!(r.counts(), (467, 14));
}

#[test]
fn replay_gpd_sf_f64() {
    let r = common::replay::<f64, _>("gpd_sf", |_, a| {
        gpd_sf(a[0], a[1], a[2], a[3]).map(Out::Value)
    });
    assert_eq!(r.counts(), (452, 14));
}

#[test]
fn replay_gpd_sf_f32() {
    let r = common::replay::<f32, _>("gpd_sf", |_, a| {
        gpd_sf(a[0], a[1], a[2], a[3]).map(Out::Value)
    });
    assert_eq!(r.counts(), (435, 14));
}

#[test]
fn replay_gpd_quantile_f64() {
    let r = common::replay::<f64, _>("gpd_quantile", |_, a| {
        gpd_quantile(a[0], a[1], a[2], a[3]).map(Out::Value)
    });
    assert_eq!(r.counts(), (484, 37));
}

#[test]
fn replay_gpd_quantile_f32() {
    let r = common::replay::<f32, _>("gpd_quantile", |_, a| {
        gpd_quantile(a[0], a[1], a[2], a[3]).map(Out::Value)
    });
    assert_eq!(r.counts(), (484, 79));
}

const SHAPES: [f64; 7] = [-1.5, -0.3, -1e-9, 0.0, 1e-9, 0.3, 2.0];
const ZS: [f64; 4] = [0.0, 0.01, 0.7, 3.0];

/// `z` is inside the support (`z >= 0` and `1 + xi z > 0`).
fn inside(z: f64, shape: f64) -> bool {
    z >= 0.0 && shape.mul_add(z, 1.0) > 0.0
}

#[test]
fn cdf_plus_sf_is_one_and_quantile_inverts_cdf() {
    let loc = 0.0_f64;
    let scale = 1.0_f64;
    for &k in &SHAPES {
        for &z in &ZS {
            if !inside(z, k) {
                continue;
            }
            let x = loc + scale * z;
            let c = gpd_cdf(x, loc, scale, k).unwrap();
            let s = gpd_sf(x, loc, scale, k).unwrap();
            assert!(
                (c + s - 1.0).abs() <= 4.0 * f64::EPSILON,
                "{k} {z}: {c} {s}"
            );
            let back = gpd_quantile(c, loc, scale, k).unwrap();
            assert!((back - x).abs() <= 1e-9 * x.abs(), "{k} {z}: {back} {x}");
        }
    }
}

#[test]
fn pdf_at_the_threshold_is_one_over_scale() {
    let scales = [1.0_f64, 2.5, 4.0];
    let locs = [0.0_f64, 10.0, 20.0];
    for &k in &SHAPES {
        for (&loc, &scale) in locs.iter().zip(&scales) {
            let d = gpd_pdf(loc, loc, scale, k).unwrap();
            let want = 1.0 / scale;
            assert!(
                (d - want).abs() <= 4.0 * f64::EPSILON * want,
                "{loc} {scale} {k}: {d}"
            );
        }
    }
    let d32 = gpd_pdf(10.0_f32, 10.0, 2.5, 0.3).unwrap();
    assert!((d32 - 0.4).abs() <= 4.0 * f32::EPSILON);
}

#[test]
fn pdf_matches_exp_ln_pdf_and_ln_pdf_below_threshold_is_no_value() {
    for &k in &SHAPES {
        assert!(
            matches!(
                gpd_ln_pdf(-0.5_f64, 0.0, 1.0, k),
                Err(Error::NoValue { .. })
            ),
            "{k}"
        );
        for &z in &ZS {
            if !inside(z, k) {
                continue;
            }
            let d = gpd_pdf(z, 0.0, 1.0, k).unwrap();
            let l = gpd_ln_pdf(z, 0.0, 1.0, k).unwrap();
            assert!(
                (l.exp() - d).abs() <= 4.0 * f64::EPSILON * (1.0 + d),
                "{k} {z}: {l} {d}"
            );
        }
    }
}

#[test]
fn shape_zero_is_exponential_and_near_zero_cdf_is_continuous() {
    for &x in &ZS {
        let s = gpd_sf(x, 0.0, 2.0, 0.0).unwrap();
        let want = (-x / 2.0).exp();
        assert!((s - want).abs() <= 4.0 * f64::EPSILON, "{x}: {s} {want}");
        let g = gpd_cdf(x, 0.0, 1.0, 0.0).unwrap();
        for k in [1e-12_f64, -1e-12] {
            let near = gpd_cdf(x, 0.0, 1.0, k).unwrap();
            assert!((near - g).abs() <= 1e-11 * g.abs(), "{x} {k}: {near} {g}");
        }
    }
}

#[test]
fn quantile_at_one_is_the_upper_end_only_when_the_shape_is_negative() {
    let upper = gpd_quantile(1.0_f64, 0.0, 1.0, -0.5).unwrap();
    assert!((upper - 2.0).abs() <= f64::EPSILON);
    assert!(matches!(
        gpd_quantile(1.0_f64, 0.0, 1.0, 0.5),
        Err(Error::NoValue { .. })
    ));
}

#[test]
fn nan_x_is_invalid_input() {
    assert!(matches!(
        gpd_cdf(f64::NAN, 0.0, 1.0, 0.0),
        Err(Error::InvalidInput { name: "x", .. })
    ));
}
