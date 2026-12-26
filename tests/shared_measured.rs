//! The shared measured-value type of `ricemath-core` is the type of the `_u` functions.

use ricemath_extreme::gev_return_level_u;
use ricemath_extreme::uncertain::UncertainError;

#[test]
fn shared_measured_goes_into_u_function() {
    use num_core::measured::Measured;
    let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
    let r = gev_return_level_u(m(100.0, 0.0), m(10.0, 0.5), m(2.0, 0.1), m(0.1, 0.02)).unwrap();
    assert!(r.value.is_finite() && r.std_dev > 0.0);
}

#[test]
fn from_fraction_has_no_uncertainty() {
    use num_core::{Fraction, measured::Measured};
    let m = Measured::<f64>::from_fraction(Fraction::new(1, 4).unwrap()).unwrap();
    assert_eq!(m.value(), 0.25);
    assert_eq!(m.std_dev(), 0.0);
    let same =
        ricemath_extreme::uncertain::Measured::<f64>::from_fraction(Fraction::new(1, 4).unwrap())
            .unwrap();
    assert_eq!(same, m);
}

#[test]
fn shared_error_text_is_unchanged() -> Result<(), UncertainError> {
    use num_core::measured::Measured;
    let e = (|| -> Result<(), UncertainError> {
        Measured::new(1.0_f64, -1.0)?;
        Ok(())
    })()
    .unwrap_err();
    assert_eq!(e, UncertainError::BadStdDev { input: "" });
    assert_eq!(e.to_string(), "std_dev is negative, infinite or NaN");
    Ok(())
}
