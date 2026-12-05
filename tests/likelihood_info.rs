//! Score and observed information: reference replay, stationarity and symmetry.
mod common;
use ricemath_extreme::likelihood::{
    gev_observed_information, gev_score, gpd_observed_information, gpd_score,
};
use ricemath_extreme::{Error, Float, Params};

fn evaluate<T: Float>(name: &str, data: &[T], p: [T; 3]) -> Result<Vec<T>, Error> {
    match name {
        "gev_score" => gev_score(data, p[0], p[1], p[2]).map(Vec::from),
        "gpd_score" => gpd_score(data, p[0], p[1], p[2]).map(Vec::from),
        "gev_observed_information" => gev_observed_information(data, p[0], p[1], p[2])
            .map(|m| m.into_iter().flatten().collect()),
        _ => gpd_observed_information(data, p[0], p[1], p[2])
            .map(|m| m.into_iter().flatten().collect()),
    }
}

fn replay<T: Float>(text: &str) {
    let samples = common::samples();
    let mut counts = [0; 4];
    let mut errors = [0; 4];
    for line in text.lines().filter(|l| !l.starts_with('#')).skip(1) {
        let f: Vec<_> = line.split('\t').collect();
        assert_eq!(f.len(), 10);
        let number = |s: &str| s.parse::<f64>().unwrap();
        let p = core::array::from_fn(|i| T::from_f64(number(f[i + 2])));
        let data: Vec<T> = match f[1] {
            "unit" => vec![T::ONE],
            "empty" => vec![],
            "nonfinite" => vec![T::NAN],
            name => samples[name].iter().map(|&x| T::from_f64(x)).collect(),
        };
        let index = match f[0] {
            "gev_score" => 0,
            "gev_observed_information" => 1,
            "gpd_score" => 2,
            "gpd_observed_information" => 3,
            _ => panic!("unknown function"),
        };
        counts[index] += 1;
        let result = evaluate(f[0], &data, p);
        if f[5] != "-" {
            errors[index] += 1;
            match f[5].strip_prefix("InvalidInput:") {
                Some(name) => assert!(
                    matches!(result, Err(Error::InvalidInput {name: n, ..}) if n == name),
                    "{line}"
                ),
                None => assert!(
                    matches!(result, Err(Error::NoValue { .. })),
                    "{line}: {result:?}"
                ),
            }
            continue;
        }
        let actual = result.unwrap();
        let columns: Vec<Vec<f64>> = f[6..]
            .iter()
            .map(|s| s.split(',').map(number).collect())
            .collect();
        assert_eq!(actual.len(), columns[0].len());
        for (i, y) in actual.into_iter().enumerate() {
            let (o, scale, k, x) = (columns[0][i], columns[1][i], columns[2][i], columns[3][i]);
            assert!(k >= 16.0 && k.log2().fract() == 0.0);
            assert!(
                (y.to_f64() - o).abs() <= k * T::EPSILON.to_f64() * scale,
                "O: {line}, component {i}, got {y}"
            );
            assert!(
                (y.to_f64() - x).abs() <= 1e-4 * scale.max(1.0),
                "X: {line}, component {i}, got {y}"
            );
        }
    }
    assert_eq!(counts, [49, 49, 42, 42]);
    assert_eq!(errors, [8, 8, 9, 9]);
}

#[test]
fn replay_f64() {
    replay::<f64>(include_str!("data/likelihood_info.tsv"));
}
#[test]
fn replay_f32() {
    replay::<f32>(include_str!("data/likelihood_info_f32.tsv"));
}

// A likelihood oracle optimum need not be reachable from the prescribed moment start.
fn fitted_gpd(data: &[f64], threshold: f64) -> Result<Option<Params<f64>>, Error> {
    match ricemath_extreme::gpd_mle::gpd_fit_mle(data, threshold) {
        Err(Error::NoValue {
            reason: "start outside parameter space",
        }) => {
            let count = data.iter().fold(0.0, |n, _| n + 1.0);
            let mean = data.iter().map(|x| x - threshold).sum::<f64>() / count;
            let variance = data
                .iter()
                .map(|x| (x - threshold - mean).powi(2))
                .sum::<f64>()
                / count;
            let shape = ((1.0 - mean * mean / variance) * 0.5).clamp(-0.4, 0.4);
            let scale = mean * (1.0 - shape);
            assert!(scale.is_finite() && scale > 0.0 && shape < 0.0);
            assert!(
                data.iter()
                    .any(|x| 1.0 + shape * (x - threshold) / scale <= 0.0)
            );
            Ok(None)
        }
        result => result.map(Some),
    }
}

#[test]
fn moment_starts_outside_support_are_not_stationary_fits() -> Result<(), Error> {
    // Given bounded regression samples, when their moment start is outside support,
    // then only the corresponding NoValue is accepted instead of testing stationarity.
    let samples = common::samples();
    for name in ["gpd_b", "gpd_b_dense1", "gpd_b_dense4", "gpd_b_dense9"] {
        assert!(fitted_gpd(&samples[name], 0.0)?.is_none(), "{name}");
    }
    assert!(fitted_gpd(&samples["gpd_a"], 5.0)?.is_some());
    assert!(matches!(
        fitted_gpd(&[2.0; 4], 1.0),
        Err(Error::NoValue {
            reason: "constant exceedances"
        })
    ));
    Ok(())
}

#[test]
fn fitted_scores_and_symmetric_information() -> Result<(), Error> {
    let samples = common::samples();
    for row in common::load::<f64>()
        .iter()
        .filter(|r| r.function.ends_with("_fit_mle") && r.error == "-" && r.field == "scale")
    {
        let data = &samples[&row.sample];
        let gev = row.function.starts_with("gev");
        let p = if gev {
            ricemath_extreme::gev_mle::gev_fit_mle(data)?
        } else {
            let Some(p) = fitted_gpd(data, row.args[0])? else {
                continue;
            };
            p
        };
        let params = [p.loc, p.scale, p.shape];
        let score = evaluate(if gev { "gev_score" } else { "gpd_score" }, data, params)?;
        assert!(score.into_iter().all(|x| x.abs() < 1e-6));
        let info = evaluate(
            if gev {
                "gev_observed_information"
            } else {
                "gpd_observed_information"
            },
            data,
            params,
        )?;
        let n = if gev { 3 } else { 2 };
        for i in 0..n {
            for j in 0..n {
                assert_eq!(info[i * n + j].to_bits(), info[j * n + i].to_bits());
            }
        }
    }
    // Exercise the common validation route as well as the derivative fixtures.
    let report = common::replay::<f64, _>("gev_log_likelihood", |d, a| {
        ricemath_extreme::likelihood::gev_log_likelihood(d, a[0], a[1], a[2])
            .map(common::Out::Value)
    });
    assert_eq!(report.counts(), (25, 6));
    Ok(())
}
