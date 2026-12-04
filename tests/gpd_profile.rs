//! GPD profiles: independent references, input errors and interval properties.
mod common;
use ricemath_extreme::gpd_mle::{
    gpd_fit_mle, gpd_profile_log_likelihood as profile, gpd_shape_profile_interval as interval,
};
use ricemath_extreme::{Error, Float, gpd_log_likelihood};
fn replay<T: Float>(text: &str) {
    let samples = common::samples();
    let (mut count, mut errors) = (0, 0);
    for line in text.lines().filter(|l| !l.starts_with('#')).skip(1) {
        let f: Vec<_> = line.split('\t').collect();
        assert_eq!(f.len(), 9);
        let num = |s: &str| s.parse::<f64>().unwrap();
        let data: Vec<_> = match f[1] {
            "empty" => vec![],
            "nonfinite" => vec![T::NAN; 3],
            "constant" => vec![T::ONE; 3],
            name => samples[name].iter().map(|&v| T::from_f64(v)).collect(),
        };
        let (threshold, arg) = (T::from_f64(num(f[2])), T::from_f64(num(f[3])));
        let function = match f[0] {
            "gpd_profile_log_likelihood" => profile,
            "gpd_shape_profile_interval" => interval,
            _ => panic!("unknown function"),
        };
        let result = function(&data, threshold, arg);
        count += 1;
        if f[4] == "-" {
            let actual = result.unwrap();
            let columns: Vec<Vec<_>> = f[5..7]
                .iter()
                .map(|s| s.split(',').map(num).collect())
                .collect();
            let k = num(f[7]);
            assert!(k >= 1024.0 && k.log2().fract() == 0.0);
            for (i, y) in actual.into_iter().enumerate() {
                assert!(
                    (y.to_f64() - columns[0][i]).abs() <= k * T::EPSILON.to_f64() * columns[1][i],
                    "O: {line}: {y}"
                );
                if f[8] != "-" {
                    let x: Vec<_> = f[8].split(',').map(num).collect();
                    assert!(
                        (y.to_f64() - x[i]).abs() <= 1e-4 * x[i].abs().max(1.0),
                        "X: {line}: {y}"
                    );
                }
            }
        } else {
            errors += 1;
            match f[4].strip_prefix("InvalidInput:") {
                Some(name) => assert!(
                    matches!(result, Err(Error::InvalidInput {name: n, ..}) if n == name),
                    "{line}: {result:?}"
                ),
                None => assert!(
                    matches!(result, Err(Error::NoValue { .. })),
                    "{line}: {result:?}"
                ),
            }
        }
    }
    assert_eq!((count, errors), (30, 11));
    assert_eq!(
        common::replay::<T, _>("gpd_fit_mle", |d, a| gpd_fit_mle(d, a[0])
            .map(common::Out::from))
        .counts(),
        (36, 27)
    );
}
fn properties<T: Float>() -> Result<(), Error> {
    for (name, threshold) in [("gpd_a", 5.0), ("gpd_c", 2.0)] {
        let data: Vec<_> = common::samples()[name]
            .iter()
            .map(|&x| T::from_f64(x))
            .collect();
        let threshold = T::from_f64(threshold);
        let fit = gpd_fit_mle(&data, threshold)?;
        let lm = gpd_log_likelihood(&data, threshold, fit.scale, fit.shape)?;
        let tolerance = T::from_f64(1024.0) * T::EPSILON * (T::ONE + lm.abs());
        assert!((profile(&data, threshold, fit.shape)?[1] - lm).abs() <= tolerance);
        let mut previous = [fit.shape; 2];
        for c in [T::TWO, T::from_f64(4.0)] {
            let [lo, hi] = interval(&data, threshold, c)?;
            assert!(lo < previous[0] && hi > previous[1]);
            for end in [lo, hi] {
                assert!(
                    (T::TWO * (lm - profile(&data, threshold, end)?[1]) - c).abs() <= tolerance
                );
            }
            previous = [lo, hi];
        }
    }
    let d = [T::ZERO, T::ONE, T::TWO];
    assert!((profile(&d, T::ZERO, T::ZERO)?[0] - T::ONE).abs() <= T::from_f64(16.0) * T::EPSILON);
    assert!(matches!(
        profile(&d, T::ZERO, -T::ONE),
        Err(Error::NoValue { .. })
    ));
    Ok(())
}
#[test]
fn replay_f64() -> Result<(), Error> {
    replay::<f64>(include_str!("data/gpd_profile.tsv"));
    properties::<f64>()
}
#[test]
fn replay_f32() -> Result<(), Error> {
    replay::<f32>(include_str!("data/gpd_profile_f32.tsv"));
    properties::<f32>()
}
