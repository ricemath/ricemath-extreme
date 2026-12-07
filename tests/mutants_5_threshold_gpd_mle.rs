//! Boundary regressions for the fifth mutation-test group.
use ricemath_extreme::threshold::intervals_extremal_index;
use ricemath_extreme::{Error, gev_cdf, gev_sf};

#[test]
fn zero_shape_has_no_support_end() {
    for shape in [0.0_f64, -0.0] {
        let c = gev_cdf(-3.0, 0.0, 1.0, shape).unwrap();
        let s = gev_sf(-3.0, 0.0, 1.0, shape).unwrap();
        assert!(c > 0.0 && c < 1e-8);
        assert!(s > 0.999 && s < 1.0);
    }
}

#[test]
fn outside_a_finite_support_end() {
    assert_eq!(gev_cdf(-3.0, 0.0, 1.0, 0.5), Ok(0.0));
    assert_eq!(gev_sf(-3.0, 0.0, 1.0, 0.5), Ok(1.0));
    assert_eq!(gev_cdf(3.0, 0.0, 1.0, -0.5), Ok(1.0));
    assert_eq!(gev_sf(3.0, 0.0, 1.0, -0.5), Ok(0.0));
}

fn series(positions: &[usize], len: usize) -> Vec<f64> {
    let mut d = vec![0.0; len];
    for &p in positions {
        d[p] = 1.0;
    }
    d
}

#[test]
fn extremal_index_large_gaps_exact() {
    // gaps 10, 10 and eight gaps of 1: 2 * (18 / 10) * (18 / 144) = 0.45
    let d = series(&[0, 10, 20, 21, 22, 23, 24, 25, 26, 27, 28], 29);
    let v = intervals_extremal_index(&d, 0.5).unwrap();
    assert!((v - 0.45).abs() < 1e-15, "{v}");
}

#[test]
fn extremal_index_small_gaps_and_errors() {
    let d = series(&[0, 1, 3, 4, 5], 6);
    assert_eq!(intervals_extremal_index(&d, 0.5), Ok(1.0));
    let one = series(&[2], 6);
    assert!(matches!(
        intervals_extremal_index(&one, 0.5),
        Err(Error::NoValue { .. })
    ));
}

#[test]
fn support_endpoints_are_exact_in_single_precision() {
    // Given an exact endpoint, when evaluated, then return exact tail probabilities.
    for (x, shape, cdf, sf) in [(-2.0_f32, 0.5, 0.0, 1.0), (2.0, -0.5, 1.0, 0.0)] {
        assert_eq!(
            gev_cdf(x, 0.0, 1.0, shape).unwrap().to_bits(),
            f32::to_bits(cdf)
        );
        assert_eq!(
            gev_sf(x, 0.0, 1.0, shape).unwrap().to_bits(),
            f32::to_bits(sf)
        );
    }
}

#[test]
fn no_strict_exceedances_have_no_interval_estimate() {
    // Given values equal to the threshold, when evaluated, then report no estimate.
    assert!(matches!(
        intervals_extremal_index(&[0.5_f64; 4], 0.5),
        Err(Error::NoValue { .. })
    ));
    assert!(matches!(
        intervals_extremal_index(&[0.5_f32; 4], 0.5),
        Err(Error::NoValue { .. })
    ));
}
