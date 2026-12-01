//! The sample L-moments of the seed: the replay of every fixture row and the route P
//! properties.

mod common;

use common::Out;
use ricemath_extreme::sample::sample_l_moments;
use ricemath_extreme::{Error, Float};

fn replay<T: Float>() -> (usize, usize) {
    common::replay::<T, _>("sample_l_moments", |d, _| {
        sample_l_moments(d).map(Out::from)
    })
    .counts()
}

#[test]
fn replay_f64() {
    assert_eq!(replay::<f64>(), (52, 16));
}

#[test]
fn replay_f32() {
    assert_eq!(replay::<f32>(), (52, 16));
}

#[test]
fn shift_scale_and_reflection() {
    let data = [0.5_f64, 1.25, 2.0, 2.5, 4.0, 7.5, 12.0];
    let m = sample_l_moments(&data).unwrap();
    let moved: Vec<f64> = data.iter().map(|v| 10.0 + 4.0 * v).collect();
    let mm = sample_l_moments(&moved).unwrap();
    assert!((mm.l1 - (10.0 + 4.0 * m.l1)).abs() <= 1e-13 * mm.l1);
    assert!((mm.l2 - 4.0 * m.l2).abs() <= 1e-13 * mm.l2);
    assert!((mm.t3 - m.t3).abs() <= 1e-13);
    let mut reflected: Vec<f64> = data.iter().map(|v| -v).collect();
    reflected.reverse();
    let r = sample_l_moments(&reflected).unwrap();
    assert!((r.t3 + m.t3).abs() <= 1e-13 && (r.l2 - m.l2).abs() <= 1e-13 * m.l2);
    assert!(matches!(
        sample_l_moments(&[3.0_f64, 2.0, 1.0]),
        Err(Error::InvalidInput { name: "data", .. })
    ));
}
