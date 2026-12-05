//! Fixture replay and invariants for the GPD maximum likelihood estimator.
mod common;
use common::Out;
use ricemath_extreme::gpd_mle::gpd_fit_mle;
use ricemath_extreme::{Error, Float};

#[test]
fn replay_f64() {
    let r = common::replay::<f64, _>("gpd_fit_mle", |d, a| gpd_fit_mle(d, a[0]).map(Out::from));
    assert_eq!(r.counts(), (36, 27));
}

#[test]
fn replay_f32() {
    let r = common::replay::<f32, _>("gpd_fit_mle", |d, a| gpd_fit_mle(d, a[0]).map(Out::from));
    assert_eq!(r.counts(), (36, 27));
}

#[test]
fn order_scale_location_and_score() -> Result<(), Error> {
    let samples = common::samples();
    for row in common::load::<f64>()
        .iter()
        .filter(|r| r.function == "gpd_fit_mle" && r.error == "-" && r.field == "scale")
    {
        let data = samples.get(&row.sample).map_or(&[][..], Vec::as_slice);
        let threshold = row.args.first().copied().unwrap_or(f64::NAN);
        let p = gpd_fit_mle(data, threshold)?;
        assert_eq!(p.loc.to_bits(), threshold.to_bits());
        let reversed: Vec<_> = data.iter().rev().copied().collect();
        let q = gpd_fit_mle(&reversed, threshold)?;
        assert!((p.scale - q.scale).abs() <= 1e-12 * p.scale.abs());
        assert!((p.shape - q.shape).abs() <= 1e-12 * p.shape.abs());
        let scaled: Vec<_> = data.iter().map(|x| x * 3.0).collect();
        let q = gpd_fit_mle(&scaled, threshold * 3.0)?;
        assert!((q.scale - 3.0 * p.scale).abs() <= 1e-11 * 3.0 * p.scale);
        assert!((q.shape - p.shape).abs() <= 1e-11);
        // Central differences independently check stationarity of the likelihood.
        let likelihood = |s: f64, xi: f64| -> f64 {
            data.iter()
                .map(|x| {
                    let z = (x - threshold) / s.exp();
                    -s - (1.0 + xi) * (xi * z).ln_1p() / xi
                })
                .sum()
        };
        let h = 1e-5;
        let s = p.scale.ln();
        let ds = likelihood(s + h, p.shape) - likelihood(s - h, p.shape);
        let dx = likelihood(s, p.shape + h) - likelihood(s, p.shape - h);
        let count = data.iter().fold(0.0, |n, _| n + 1.0);
        assert!(ds.abs() / (2.0 * h * count) < 1e-6);
        assert!(dx.abs() / (2.0 * h * count) < 1e-6);
    }
    Ok(())
}

#[test]
fn invalid_and_constant_data() {
    assert!(matches!(
        gpd_fit_mle(&[0.0, 1.0, 2.0], 1.0),
        Err(Error::InvalidInput { name: "data", .. })
    ));
    assert!(matches!(
        gpd_fit_mle(&[2.0; 4], 1.0),
        Err(Error::NoValue { .. })
    ));
}

#[test]
fn bounded_dense_moment_start_matches_oracle_domain() {
    // Given unsupported moment starts, when fitting, then the oracle and both types report NoValue.
    let samples = common::samples();
    let rows = common::load::<f64>();
    for name in ["gpd_b_dense1", "gpd_b_dense4", "gpd_b_dense9"] {
        let data = samples.get(name).expect("generated regression sample");
        let mean = data.iter().sum::<f64>() / 150.0;
        let variance = data.iter().map(|x| (x - mean).powi(2)).sum::<f64>() / 150.0;
        let shape = ((1.0 - mean * mean / variance) * 0.5).clamp(-0.4, 0.4);
        let scale = mean * (1.0 - shape);
        assert!(data.iter().any(|x| 1.0 + shape * x / scale <= 0.0));
        let expected: Vec<_> = rows
            .iter()
            .filter(|r| r.function == "gpd_fit_mle" && r.sample == name)
            .collect();
        assert_eq!(expected.len(), 3);
        assert!(expected.iter().all(|r| r.error == "NoValue"), "{name}");
        for factor in [1.0, 3.0] {
            let moved: Vec<_> = data.iter().rev().map(|x| factor * x).collect();
            assert!(matches!(
                gpd_fit_mle(&moved, 0.0),
                Err(Error::NoValue { .. })
            ));
            let data32: Vec<_> = moved.iter().map(|&x| f32::from_f64(x)).collect();
            assert!(matches!(
                gpd_fit_mle(&data32, 0.0),
                Err(Error::NoValue { .. })
            ));
        }
    }
}
