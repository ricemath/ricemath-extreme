//! The GEV distribution functions of the seed: the replay of every fixture row (routes O and
//! X, the error rows) and the route P properties.

mod common;

use common::Out;
use ricemath_extreme::gev::{gev_cdf, gev_ln_pdf, gev_pdf, gev_quantile, gev_sf};
use ricemath_extreme::{Error, Float};

fn replay_all<T: Float>() -> Vec<(usize, usize)> {
    vec![
        common::replay::<T, _>("gev_pdf", |_, a| {
            gev_pdf(a[0], a[1], a[2], a[3]).map(Out::Value)
        })
        .counts(),
        common::replay::<T, _>("gev_ln_pdf", |_, a| {
            gev_ln_pdf(a[0], a[1], a[2], a[3]).map(Out::Value)
        })
        .counts(),
        common::replay::<T, _>("gev_cdf", |_, a| {
            gev_cdf(a[0], a[1], a[2], a[3]).map(Out::Value)
        })
        .counts(),
        common::replay::<T, _>("gev_sf", |_, a| {
            gev_sf(a[0], a[1], a[2], a[3]).map(Out::Value)
        })
        .counts(),
        common::replay::<T, _>("gev_quantile", |_, a| {
            gev_quantile(a[0], a[1], a[2], a[3]).map(Out::Value)
        })
        .counts(),
    ]
}

#[test]
fn replay_f64() {
    assert_eq!(replay_all::<f64>(), COUNTS_F64);
}

#[test]
fn replay_f32() {
    assert_eq!(replay_all::<f32>(), COUNTS_F32);
}

/// (rows, error rows) of `gev_pdf`, `gev_ln_pdf`, `gev_cdf`, `gev_sf`, `gev_quantile`.
const COUNTS_F64: [(usize, usize); 5] = [(443, 14), (452, 104), (443, 14), (452, 14), (484, 58)];
const COUNTS_F32: [(usize, usize); 5] = [(429, 14), (452, 113), (445, 14), (435, 14), (484, 121)];

const SHAPES: [f64; 9] = [-1.5, -0.3, -1e-9, -1e-300, 0.0, 1e-300, 1e-9, 0.3, 2.0];

#[test]
fn cdf_and_sf_sum_to_one_and_quantile_inverts_cdf() {
    for &k in &SHAPES {
        for z in [-0.4_f64, 0.0, 0.7, 3.0] {
            let x = 5.0 + 2.0 * z;
            let c = gev_cdf(x, 5.0, 2.0, k).unwrap();
            let s = gev_sf(x, 5.0, 2.0, k).unwrap();
            assert!(
                (c + s - 1.0).abs() <= 4.0 * f64::EPSILON,
                "{k} {z}: {c} {s}"
            );
            if c > 0.0 && c < 1.0 {
                let back = gev_quantile(c, 5.0, 2.0, k).unwrap();
                assert!(
                    (back - x).abs() <= 1e-9 * (1.0 + x.abs()),
                    "{k} {z}: {back} {x}"
                );
            }
        }
    }
}

#[test]
fn pdf_is_exp_of_ln_pdf_and_cdf_rises() {
    for &k in &SHAPES {
        let mut last = 0.0_f64;
        for i in 0..40_u8 {
            let x = -3.0 + 0.2 * f64::from(i);
            let c = gev_cdf(x, 0.0, 1.0, k).unwrap();
            assert!(c >= last, "{k} {x}");
            last = c;
            let d = gev_pdf(x, 0.0, 1.0, k).unwrap();
            match gev_ln_pdf(x, 0.0, 1.0, k) {
                Ok(l) => assert!((l.exp() - d).abs() <= 1e-14 * (d + 1e-300), "{k} {x}"),
                Err(Error::NoValue { .. }) => assert_eq!(d.to_bits(), 0),
                Err(e) => panic!("{e:?}"),
            }
        }
    }
}

#[test]
fn shape_zero_is_continuous_and_f32_agrees() {
    for x in [-1.0_f64, 0.5, 4.0] {
        let g = gev_cdf(x, 0.0, 1.0, 0.0).unwrap();
        for k in [1e-12_f64, -1e-12] {
            let near = gev_cdf(x, 0.0, 1.0, k).unwrap();
            assert!((near - g).abs() <= 1e-11 * g, "{x} {k}");
        }
        let g32 = gev_cdf(Float::from_f64(x), 0.0_f32, 1.0, 0.0).unwrap();
        assert!((f64::from(g32) - g).abs() <= 4.0 * f64::from(f32::EPSILON) * g);
    }
}
