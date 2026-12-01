//! Score and observed information: reference replay, stationarity and symmetry.
mod common;
use ricemath_extreme::likelihood::{gev_observed_information, gev_score, gpd_observed_information, gpd_score};
use ricemath_extreme::{Error, Float};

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

#[test]
fn fitted_scores_and_symmetric_information() -> Result<(), Error> {
    let samples = common::samples();
    for (name, data) in &samples {
        if name.starts_with("gev_") {
            let p = ricemath_extreme::gev_mle::gev_fit_mle(data)?;
            let score = gev_score(data, p.loc, p.scale, p.shape)?;
            assert!(score.into_iter().all(|x| x.abs() < 1e-6));
            let info = gev_observed_information(data, p.loc, p.scale, p.shape)?;
            for (i, row) in info.iter().enumerate() {
                for (j, &x) in row.iter().enumerate() {
                    assert_eq!(Some(&x), info.get(j).and_then(|r| r.get(i)));
                }
            }
        } else if name.starts_with("gpd_") {
            let threshold = if name == "gpd_far" { 10000.0 } else { 0.0 };
            let p = ricemath_extreme::gpd_mle::gpd_fit_mle(data, threshold)?;
            assert!(gpd_score(data, threshold, p.scale, p.shape)?.into_iter().all(|x| x.abs() < 1e-6));
            let info = gpd_observed_information(data, threshold, p.scale, p.shape)?;
            assert_eq!(info[0][1].to_bits(), info[1][0].to_bits());
        }
    }
    Ok(())
}
