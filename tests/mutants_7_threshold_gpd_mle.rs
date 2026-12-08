//! Checks of the code facts that make the mutants of the seventh mutation-test group equivalent.
use ricemath_extreme::gpd_mle::{gpd_fit_mle, gpd_shape_profile_interval};
use ricemath_extreme::threshold::intervals_extremal_index;

/// A series of `len` zeros with ones after the given gaps (the first one at index 0).
fn series(gaps: &[usize]) -> Vec<f64> {
    let len = gaps.iter().sum::<usize>() + 1;
    let mut d = vec![0.0; len];
    let mut at = 0;
    d[0] = 1.0;
    for &g in gaps {
        at += g;
        d[at] = 1.0;
    }
    d
}

/// Every sequence of `n` gaps with values in `1..=max`.
fn gap_sets(n: usize, max: usize) -> Vec<Vec<usize>> {
    let mut all = vec![vec![]];
    for _ in 0..n {
        all = all
            .into_iter()
            .flat_map(|v| {
                (1..=max).map(move |g| {
                    let mut w = v.clone();
                    w.push(g);
                    w
                })
            })
            .collect();
    }
    all
}

#[test]
fn small_gaps_always_give_one() {
    // Given only gaps of 1 and 2, when the intervals estimator runs, then the result is exactly 1.
    for n in 1..=7 {
        for gaps in gap_sets(n, 2) {
            let v = intervals_extremal_index(&series(&gaps), 0.5);
            assert_eq!(v.map(f64::to_bits), Ok(1.0_f64.to_bits()), "{gaps:?}");
        }
    }
}

#[test]
fn every_counted_gap_gives_a_value() {
    // Given at least two exceedances, when the estimator runs, then the denominator is not zero.
    for n in 1..=4 {
        for gaps in gap_sets(n, 4) {
            let v = intervals_extremal_index(&series(&gaps), 0.5).unwrap();
            assert!(v > 0.0 && v <= 1.0, "{gaps:?}: {v}");
        }
    }
}

#[test]
fn profile_interval_brackets_the_fitted_shape() {
    // Given exponential plotting-position quantiles, when the profile interval is found,
    // then its ends lie strictly on the two sides of the fitted shape inside [-0.99, 3].
    let n = 40_u32;
    let data: Vec<f64> = (1..=n)
        .map(|i| -(1.0 - (f64::from(i) - 0.5) / f64::from(n)).ln())
        .collect();
    let fit = gpd_fit_mle(&data, 0.0).unwrap();
    let [lo, hi] = gpd_shape_profile_interval(&data, 0.0, 3.84).unwrap();
    assert!(-0.99 <= lo && lo < fit.shape, "{lo} {}", fit.shape);
    assert!(fit.shape < hi && hi <= 3.0, "{hi} {}", fit.shape);
}
