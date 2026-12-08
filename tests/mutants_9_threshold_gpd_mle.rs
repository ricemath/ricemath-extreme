//! Tests for the mutation run of `docs/mutants/9-threshold-gpd-mle.md`.

use ricemath_extreme::{Error, gev_fit_mle};

#[test]
fn gev_fit_never_returns_a_scale_that_underflowed_to_zero() {
    // Given sorted f32 maxima, written as counts of the smallest subnormal step, whose
    // fitted scale is below that step, when fitted, then the answer is NoValue and not
    // parameters with scale 0.
    let step = f32::from_bits(1);
    let samples: [[u32; 8]; 3] = [
        [0, 0, 2, 50, 4_205_422, 9_372_689, 11_230_555, 31_503_000],
        [0, 0, 2, 53, 4_505_000, 10_040_000, 12_031_000, 33_749_000],
        [0, 0, 1, 44, 3_748_000, 8_353_000, 10_010_000, 28_080_000],
    ];
    for sample in samples {
        let data = sample.map(|k| k as f32 * step);
        let result = gev_fit_mle(&data);
        assert!(
            matches!(result, Err(Error::NoValue { .. })),
            "{sample:?}: {result:?}"
        );
    }
}
