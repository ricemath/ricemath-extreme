//! The threshold tools: the replay of every fixture row and the route P properties.

mod common;

use common::Out;
use ricemath_extreme::moments::gpd_mean;
use ricemath_extreme::threshold::{gpd_mean_excess, mean_excess};
use ricemath_extreme::{Error, Float};

fn replay_all<T: Float>() -> Vec<(usize, usize)> {
    vec![
        common::replay::<T, _>("mean_excess", |d, a| mean_excess(d, a[0]).map(Out::Value)).counts(),
        common::replay::<T, _>("gpd_mean_excess", |_, a| {
            gpd_mean_excess(a[0], a[1], a[2], a[3]).map(Out::Value)
        })
        .counts(),
    ]
}

/// (rows, error rows) of `mean_excess`, `gpd_mean_excess`.
const COUNTS_F64: [(usize, usize); 2] = [(39, 12), (82, 16)];
const COUNTS_F32: [(usize, usize); 2] = [(39, 12), (82, 16)];

#[test]
fn replay_f64() {
    assert_eq!(replay_all::<f64>(), COUNTS_F64);
}

#[test]
fn replay_f32() {
    assert_eq!(replay_all::<f32>(), COUNTS_F32);
}

#[test]
fn sample_mean_excess_is_exact_and_ignores_order() {
    // Exceedances of 2 are 3 and 6: (1 + 4) / 2 = 2.5. The value 2 is not above the threshold.
    assert_eq!(mean_excess(&[1.0_f64, 2.0, 3.0, 6.0], 2.0), Ok(2.5));
    assert_eq!(mean_excess(&[1.0_f32, 2.0, 3.0, 6.0], 2.0), Ok(2.5));
    assert_eq!(mean_excess(&[6.0_f64, 1.0, 2.0, 3.0], 2.0), Ok(2.5));
    assert_eq!(mean_excess(&[3.0_f64, 6.0, 1.0, 2.0], 2.0), Ok(2.5));
    // A repeated threshold still does not count, and a longer order gives the same mean.
    assert_eq!(mean_excess(&[2.0_f64, 2.0, 6.0, 3.0, 1.0], 2.0), Ok(2.5));
}

#[test]
fn gpd_mean_excess_at_the_threshold_is_the_mean_minus_the_threshold() {
    // At level = threshold the formula is scale / (1 - shape), which is gpd_mean - threshold.
    for (u, s, k) in [
        (0.0_f64, 1.0, 0.0),
        (1.0, 1.0, 0.3),
        (0.0, 4.0, -0.5),
        (2.0, 2.0, 0.25),
    ] {
        let excess = gpd_mean_excess(u, u, s, k).unwrap();
        let from_mean = gpd_mean(u, s, k).unwrap() - u;
        assert!(
            (excess - from_mean).abs() <= 1e-15 * from_mean.abs(),
            "u={u} s={s} k={k}: {excess} vs {from_mean}"
        );
    }
}

#[test]
fn gpd_mean_excess_rises_or_falls_with_the_level() {
    let up = [0.0_f64, 1.0, 4.0, 10.0].map(|level| gpd_mean_excess(level, 0.0, 1.0, 0.3).unwrap());
    assert!(up[0] < up[1] && up[1] < up[2] && up[2] < up[3]);
    // Shape -0.3, scale 1: the upper end is 1/0.3. Levels 0, 0.5, 1, 2 stay inside it.
    let down =
        [0.0_f64, 0.5, 1.0, 2.0].map(|level| gpd_mean_excess(level, 0.0, 1.0, -0.3).unwrap());
    assert!(down[0] > down[1] && down[1] > down[2] && down[2] > down[3]);
}

#[test]
fn errors_for_no_exceedance_a_low_level_and_the_upper_end() {
    assert!(matches!(
        mean_excess(&[1.0_f64, 2.0, 2.0], 2.0),
        Err(Error::NoValue { .. })
    ));
    assert!(matches!(
        mean_excess(&[1.0_f32], 5.0),
        Err(Error::NoValue { .. })
    ));
    assert!(matches!(
        gpd_mean_excess(-0.1_f64, 0.0, 1.0, 0.3),
        Err(Error::InvalidInput { name: "level", .. })
    ));
    // Shape -0.5, scale 1, threshold 0: the upper end is 2. At the end the numerator is 0.
    assert!(matches!(
        gpd_mean_excess(2.0_f64, 0.0, 1.0, -0.5),
        Err(Error::NoValue { .. })
    ));
    assert!(matches!(
        gpd_mean_excess(4.0_f64, 0.0, 1.0, -0.5),
        Err(Error::NoValue { .. })
    ));
    assert!(matches!(
        gpd_mean_excess(0.0_f64, 0.0, 1.0, 1.0),
        Err(Error::NoValue { .. })
    ));
}
