//! Tail-index estimators: independent reference replay, errors, and invariance properties.
use ricemath_extreme::threshold::{hill_estimator, moment_estimator, pickands_estimator};
use ricemath_extreme::{Error, Float};
fn sample<T: Float>(name: &str) -> Vec<T> {
    let mut data: Vec<T> = include_str!("fixtures/samples.tsv")
        .lines()
        .filter_map(|line| {
            let fields: Vec<_> = line.split('\t').collect();
            (fields[0] == name).then(|| T::from_f64(fields[2].parse().unwrap()))
        })
        .collect();
    data.sort_by(|a, b| a.partial_cmp(b).unwrap());
    data
}
fn replay<T: Float>(text: &str) -> [(usize, usize); 3] {
    let mut counts = [(0, 0); 3];
    for line in text.lines().filter(|line| !line.starts_with('#')) {
        let fields: Vec<_> = line.split('\t').collect();
        assert!(fields.len() > 2 && (fields.len() - 2) % 6 == 0);
        let (function, name) = (&fields[0], &fields[1]);
        for block in fields[2..].chunks(6) {
            let [k, error, oracle, scale, bound, x] = block else {
                panic!("bad row {line}")
            };
            let index = ["hill_estimator", "moment_estimator", "pickands_estimator"]
                .iter()
                .position(|f| f == function)
                .unwrap();
            counts[index].0 += 1;
            let data = sample::<T>(name);
            let estimator = match *function {
                "hill_estimator" => hill_estimator::<T>,
                "moment_estimator" => moment_estimator::<T>,
                "pickands_estimator" => pickands_estimator::<T>,
                _ => panic!("unknown function {function}"),
            };
            let k = k.parse().unwrap();
            let result = estimator(&data, k);
            if *error != "-" {
                counts[index].1 += 1;
                match result {
                    Err(Error::InvalidInput { name, .. }) => {
                        assert_eq!(*error, format!("InvalidInput:{name}"));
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
            let tolerance = bound * T::EPSILON.to_f64() * scale;
            assert!((y - o).abs() <= tolerance, "O: {line}: {y}");
            let x: f64 = x.parse().unwrap();
            assert!((x - o).abs() <= 1e-6 * scale, "X: {line}");
            let original = result.unwrap();
            let scaled: Vec<_> = data.iter().map(|&x| x * T::TWO).collect();
            let tolerance = T::from_f64(128.0) * T::EPSILON * (T::ONE + original.abs());
            assert!((original - estimator(&scaled, k).unwrap()).abs() <= tolerance);
            if *function == "pickands_estimator" {
                let shifted: Vec<_> = data.iter().map(|&x| x + T::TWO).collect();
                assert!((original - estimator(&shifted, k).unwrap()).abs() <= tolerance);
            }
        }
    }
    counts
}
#[test]
fn replay_f64_and_f32() {
    let expected = [(35, 6), (35, 12), (34, 6)];
    assert_eq!(replay::<f64>(include_str!("data/tail_index.tsv")), expected);
    assert_eq!(
        replay::<f32>(include_str!("data/tail_index_f32.tsv")),
        expected
    );
}
#[test]
fn rank_boundaries_and_extreme_finite_values() {
    for estimator in [hill_estimator, moment_estimator, pickands_estimator] {
        let tied = estimator(&[0.0_f64, 0.0, 0.0, 1.0], 1);
        assert!(matches!(tied, Err(Error::NoValue { .. })));
        for k in [0, 4, usize::MAX] {
            let result = estimator(&[1.0_f64, 2.0, 4.0, 8.0], k);
            assert!(matches!(result, Err(Error::InvalidInput { name: "k", .. })));
        }
        for x in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
            let result = estimator(&[x], 0);
            assert!(matches!(
                result,
                Err(Error::InvalidInput { name: "data", .. })
            ));
        }
    }
    assert!(hill_estimator(&[f64::MIN_POSITIVE, 1.0, f64::MAX], 2).is_ok());
    assert!(moment_estimator(&[f32::MIN_POSITIVE, 1.0, f32::MAX], 2).is_ok());
    let wide = [-f64::MAX, -f64::MAX, -f64::MAX / 2.0, f64::MAX];
    assert!(pickands_estimator(&wide, 1).is_ok());
    assert_eq!(hill_estimator(&[1.0_f64, 1.0], 1), Ok(0.0));
}
