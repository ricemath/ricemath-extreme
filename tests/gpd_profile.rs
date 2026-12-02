//! GPD profile reference replay and likelihood-ratio interval properties.
mod common;
use ricemath_extreme::gpd_mle::{
    gpd_fit_mle, gpd_profile_log_likelihood, gpd_shape_profile_interval,
};
use ricemath_extreme::{Error, Float, gpd_log_likelihood};

fn properties<T: Float>() -> Result<(), Error> {
    let samples = common::samples();
    for (name, threshold) in [("gpd_a", 5.0), ("gpd_c", 2.0)] {
        let data: Vec<_> = samples[name].iter().map(|&x| T::from_f64(x)).collect();
        let threshold = T::from_f64(threshold);
        let fit = gpd_fit_mle(&data, threshold)?;
        let [scale, lp] = gpd_profile_log_likelihood(&data, threshold, fit.shape)?;
        let lm = gpd_log_likelihood(&data, threshold, fit.scale, fit.shape)?;
        let tolerance = T::from_f64(1024.0) * T::EPSILON;
        assert!((scale - fit.scale).abs() <= tolerance * (T::ONE + fit.scale));
        assert!((lp - lm).abs() <= tolerance * (T::ONE + lm.abs()));
        let mut previous = [fit.shape; 2];
        for critical in [2.0, 4.0] {
            let c = T::from_f64(critical);
            let [lo, hi] = gpd_shape_profile_interval(&data, threshold, c)?;
            assert!(lo < previous[0] && hi > previous[1]);
            for end in [lo, hi] {
                let p = gpd_profile_log_likelihood(&data, threshold, end)?;
                assert!((T::TWO * (lm - p[1]) - c).abs() <= tolerance * (T::ONE + lm.abs()));
            }
            previous = [lo, hi];
        }
    }
    let data = [T::ZERO, T::ONE, T::TWO];
    let p = gpd_profile_log_likelihood(&data, T::ZERO, T::ZERO)?;
    assert!((p[0] - T::ONE).abs() <= T::from_f64(16.0) * T::EPSILON);
    for xi in [-T::EPSILON, T::EPSILON] {
        let q = gpd_profile_log_likelihood(&data, T::ZERO, xi)?;
        assert!((p[1] - q[1]).abs() <= T::from_f64(64.0) * T::EPSILON);
    }
    assert!(matches!(
        gpd_profile_log_likelihood(&data, T::ZERO, -T::ONE),
        Err(Error::NoValue { .. })
    ));
    Ok(())
}
#[test]
fn properties_f64() -> Result<(), Error> {
    properties::<f64>()
}
#[test]
fn properties_f32() -> Result<(), Error> {
    properties::<f32>()
}

fn replay<T: Float>(text: &str) {
    let samples = common::samples();
    let mut count = 0;
    let mut errors = 0;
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
        let result = match f[0] {
            "gpd_profile_log_likelihood" => gpd_profile_log_likelihood(&data, threshold, arg),
            "gpd_shape_profile_interval" => gpd_shape_profile_interval(&data, threshold, arg),
            _ => panic!("unknown profile function"),
        };
        count += 1;
        if f[4] != "-" {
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
            continue;
        }
        let actual = result.unwrap();
        let oracle: Vec<_> = f[5].split(',').map(num).collect();
        let scale: Vec<_> = f[6].split(',').map(num).collect();
        let k = num(f[7]);
        assert!(k >= 1024.0 && k.log2().fract() == 0.0);
        for (i, y) in actual.into_iter().enumerate() {
            assert!(
                (y.to_f64() - oracle[i]).abs() <= k * T::EPSILON.to_f64() * scale[i],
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
    }
    assert_eq!((count, errors), (30, 11));
    // Use the shared replay machinery as well as the new array-valued rows.
    assert_eq!(
        common::replay::<T, _>("gpd_fit_mle", |d, a| {
            gpd_fit_mle(d, a[0]).map(common::Out::from)
        })
        .counts(),
        (27, 18)
    );
}
#[test]
fn replay_f64() {
    replay::<f64>(include_str!("data/gpd_profile.tsv"));
}
#[test]
fn replay_f32() {
    replay::<f32>(include_str!("data/gpd_profile_f32.tsv"));
}
