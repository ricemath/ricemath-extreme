//! Tail-index estimators: independent reference replay, errors, and invariance properties.

use ricemath_extreme::threshold::{hill_estimator, moment_estimator, pickands_estimator};
use ricemath_extreme::{Error, Float};

fn estimate<T: Float>(function: &str, data: &[T], k: usize) -> Result<T, Error> {
    match function {
        "hill_estimator" => hill_estimator(data, k),
        "pickands_estimator" => pickands_estimator(data, k),
        "moment_estimator" => moment_estimator(data, k),
        _ => panic!("unknown function {function}"),
    }
}

fn sample<T: Float>(name: &str) -> Vec<T> {
    let special: Option<&[f64]> = match name {
        "empty" => Some(&[]),
        "unsorted" => Some(&[2.0, 1.0, 3.0, 4.0]),
        "nan" => Some(&[1.0, f64::NAN, 3.0, 4.0]),
        "inf" => Some(&[1.0, 2.0, 3.0, f64::INFINITY]),
        "ties" => Some(&[1.0, 1.0, 1.0, 1.0]),
        "zero" => Some(&[0.0, 0.0, 0.0, 1.0]),
        "negative" => Some(&[-2.0, -2.0, -2.0, -1.0]),
        _ => None,
    };
    if let Some(values) = special {
        return values.iter().copied().map(T::from_f64).collect();
    }
    let mut data: Vec<T> = include_str!("fixtures/samples.tsv")
        .lines()
        .filter_map(|line| {
            let mut fields = line.split('\t');
            (fields.next()? == name).then_some(())?;
            let _ = fields.next()?;
            Some(T::from_f64(fields.next()?.parse().unwrap()))
        })
        .collect();
    assert!(!data.is_empty(), "missing sample {name}");
    data.sort_by(|a, b| a.partial_cmp(b).unwrap());
    data
}

fn replay<T: Float>(text: &str) -> [(usize, usize); 3] {
    let mut counts = [(0, 0); 3];
    for line in text.lines().filter(|line| !line.starts_with('#')) {
        let fields: Vec<_> = line.split('\t').collect();
        let [function, name, k, error, oracle, scale, bound, x] = fields.as_slice() else {
            panic!("bad row {line}");
        };
        let index = ["hill_estimator", "moment_estimator", "pickands_estimator"]
            .iter()
            .position(|f| f == function)
            .unwrap();
        counts[index].0 += 1;
        let data = sample::<T>(name);
        let result = estimate(function, &data, k.parse().unwrap());
        if *error != "-" {
            counts[index].1 += 1;
            match result {
                Err(Error::InvalidInput { name, .. }) => {
                    assert_eq!(*error, format!("InvalidInput:{name}"))
                }
                Err(Error::NoValue { .. }) => assert_eq!(*error, "NoValue"),
                other => panic!("{line}: {other:?}"),
            }
            continue;
        }
        let y = result.unwrap().to_f64();
        let o: f64 = oracle.parse().unwrap();
        let scale: f64 = scale.parse().unwrap();
        let bound: f64 = bound.parse().unwrap();
        assert!(
            (y - o).abs() <= bound * T::EPSILON.to_f64() * scale,
            "O: {line}: {y}"
        );
        let x: f64 = x.parse().unwrap();
        assert!((x - o).abs() <= 1e-6 * scale, "X: {line}");
    }
    counts
}

#[test]
fn replay_f64() {
    let counts = replay::<f64>(include_str!("data/tail_index.tsv"));
    assert!(
        counts
            .iter()
            .all(|&(rows, errors)| rows >= 35 && errors >= 8)
    );
}

#[test]
fn replay_f32() {
    let counts = replay::<f32>(include_str!("data/tail_index_f32.tsv"));
    assert!(
        counts
            .iter()
            .all(|&(rows, errors)| rows >= 35 && errors >= 8)
    );
}

fn properties<T: Float>() {
    for function in ["hill_estimator", "moment_estimator", "pickands_estimator"] {
        for k in [1, 2, 5, 10] {
            let data = sample::<T>("gpd_a");
            let Ok(original) = estimate(function, &data, k) else {
                continue;
            };
            let scaled: Vec<_> = data.iter().map(|&x| x * T::TWO).collect();
            let result = estimate(function, &scaled, k).unwrap();
            let tolerance = T::from_f64(128.0) * T::EPSILON * (T::ONE + original.abs());
            assert!((original - result).abs() <= tolerance);
            if function == "pickands_estimator" {
                let shifted: Vec<_> = data.iter().map(|&x| x + T::TWO).collect();
                assert!((original - estimate(function, &shifted, k).unwrap()).abs() <= tolerance);
            }
        }
    }
}

#[test]
fn scale_and_shift_invariance() {
    properties::<f64>();
    properties::<f32>();
}
