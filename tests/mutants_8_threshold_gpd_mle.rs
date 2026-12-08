//! Boundary facts behind the equivalent mutants of `docs/mutants/8-threshold-gpd-mle.md`.

use ricemath_extreme::Error;
use ricemath_extreme::gev::{gev_cdf, gev_sf};
use ricemath_extreme::threshold::intervals_extremal_index;

#[test]
fn gumbel_signed_zero_shape_gives_the_same_bits() -> Result<(), Error> {
    // Given shape 0 or -0, when x is far below loc, then the result is on the support for both.
    for x in [-700.0_f64, 0.0, 700.0] {
        assert_eq!(
            gev_cdf(x, 0.0, 1.0, 0.0)?.to_bits(),
            gev_cdf(x, 0.0, 1.0, -0.0)?.to_bits()
        );
        assert_eq!(
            gev_sf(x, 0.0, 1.0, 0.0)?.to_bits(),
            gev_sf(x, 0.0, 1.0, -0.0)?.to_bits()
        );
    }
    Ok(())
}

#[test]
fn small_gaps_always_clamp_to_one() {
    // Given gaps of only 1 and 2, the estimate 2 mu^2 / E[t^2] is at least 16/9, so it is 1.
    for data in [
        &[2.0_f64, 2.0, 2.0][..],
        &[2.0, 0.0, 2.0, 2.0][..],
        &[2.0, 2.0, 0.0, 2.0, 0.0, 2.0, 2.0][..],
    ] {
        assert_eq!(intervals_extremal_index(data, 1.0), Ok(1.0));
    }
}

#[test]
fn large_gaps_give_an_exact_unclamped_estimate() {
    // Given gaps 1, 1 and 10: sum(t-1) = 9, sum((t-1)(t-2)) = 72, m = 3,
    // then 2 * (9/3) * (9/72) = 0.75 exactly.
    let mut data = [0.0_f64; 13];
    for i in [0, 1, 2, 12] {
        data[i] = 2.0;
    }
    assert_eq!(intervals_extremal_index(&data, 1.0), Ok(0.75));
}

#[test]
fn one_exceedance_has_no_value() {
    // Given one exceedance, then the count and the denominator are both zero.
    assert!(matches!(
        intervals_extremal_index(&[2.0_f64, 0.0, 0.0], 1.0),
        Err(Error::NoValue { .. })
    ));
}
