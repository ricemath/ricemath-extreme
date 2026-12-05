//! Boundary regressions for the fourth mutation-test group.
use ricemath_extreme::likelihood::{gev_score, gpd_score};
use ricemath_extreme::threshold::intervals_extremal_index;
use ricemath_extreme::{Error, gev_quantile, gpd_quantile};

#[test]
fn unbounded_endpoints_keep_the_specific_error() {
    for shape in [0.0_f64, -0.0] {
        assert_eq!(
            gev_quantile(0.0, 0.0, 1.0, shape),
            Err(Error::NoValue {
                reason: "the support has no lower end"
            })
        );
        assert_eq!(
            gev_quantile(1.0, 0.0, 1.0, shape),
            Err(Error::NoValue {
                reason: "the support has no upper end"
            })
        );
        assert_eq!(
            gpd_quantile(1.0, 0.0, 1.0, shape),
            Err(Error::NoValue {
                reason: "the support has no upper end"
            })
        );
    }
}

#[test]
fn overflow_is_rejected_before_derivative_arithmetic() {
    let expected = Err(Error::NoValue {
        reason: "an observation is outside the support or not finite",
    });
    // Standardization overflows; zero shape then makes u NaN.
    assert_eq!(gev_score(&[f64::MAX], -f64::MAX, 1.0, 0.0), expected);
    // z stays finite while shape * z overflows positively.
    assert_eq!(gev_score(&[2.0_f64], 0.0, 1.0, f64::MAX), expected);
    assert_eq!(
        gpd_score(&[2.0_f64], 0.0, 1.0, f64::MAX),
        Err(Error::NoValue {
            reason: "an observation is outside the support or not finite"
        })
    );
}

#[test]
fn intervals_small_gaps_and_no_exceedance() {
    // Every gap is one: the index saturates at one, including many intervals.
    for count in [2, 3, 20] {
        assert_eq!(
            intervals_extremal_index(&vec![2.0_f64; count], 1.0),
            Ok(1.0)
        );
    }
    assert_eq!(
        intervals_extremal_index(&[0.0_f64, 0.0], 1.0),
        Err(Error::NoValue {
            reason: "fewer than two exceedances or a zero denominator"
        })
    );
}
