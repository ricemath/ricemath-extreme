//! Tests for the mutation run of `docs/mutants/9-threshold-gpd-mle.md`.

use ricemath_extreme::{Error, gev_fit_mle};

#[test]
fn gev_fit_never_returns_a_scale_that_underflowed_to_zero() {
    // Given sorted f32 maxima near the bottom of the type, written as bit patterns, whose
    // fitted scale is below the smallest positive value, when fitted, then the answer is
    // NoValue and not parameters with scale 0.
    let bits: [u32; 8] = [0, 0, 2, 50, 4_205_422, 9_372_689, 11_230_555, 24_140_108];
    let result = gev_fit_mle(&bits.map(f32::from_bits));
    assert!(matches!(result, Err(Error::NoValue { .. })), "{result:?}");
}
