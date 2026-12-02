//! Extremal-index reference replay, validation, and time-series properties.
use ricemath_extreme::threshold::{
    intervals_extremal_index, runs_cluster_count, runs_extremal_index,
};
use ricemath_extreme::{Error, Float};

fn evaluate<T: Float>(function: &str, data: &[T], threshold: T, run: usize) -> Result<T, Error> {
    match function {
        "runs_cluster_count" => runs_cluster_count(data, threshold, run)
            .map(|count| T::from_f64(f64::from(u32::try_from(count).unwrap()))),
        "runs_extremal_index" => runs_extremal_index(data, threshold, run),
        "intervals_extremal_index" => intervals_extremal_index(data, threshold),
        _ => panic!("unknown function {function}"),
    }
}
fn replay<T: Float>(text: &str) -> [(usize, usize); 3] {
    let mut counts = [(0, 0); 3];
    for line in text
        .lines()
        .filter(|line| !line.starts_with('#'))
        .flat_map(|line| line.split(';'))
    {
        let fields: Vec<_> = line.split('\t').collect();
        let data: Vec<T> = fields[2]
            .split(',')
            .filter(|s| !s.is_empty())
            .map(|s| T::from_f64(s.parse().unwrap()))
            .collect();
        let index = [
            "runs_cluster_count",
            "runs_extremal_index",
            "intervals_extremal_index",
        ]
        .iter()
        .position(|&name| name == fields[0])
        .unwrap();
        assert_eq!((fields.len() - 3) % 7, 0);
        for block in fields[3..].chunks(7) {
            let [threshold, run, error, oracle, scale, k, x] = block else {
                panic!("bad row")
            };
            counts[index].0 += 1;
            let threshold = T::from_f64(threshold.parse().unwrap());
            let run = run.parse().unwrap();
            let result = evaluate(fields[0], &data, threshold, run);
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
            let oracle: f64 = oracle.parse().unwrap();
            let scale: f64 = scale.parse().unwrap();
            let tolerance = k.parse::<f64>().unwrap() * T::EPSILON.to_f64() * scale;
            let x: f64 = x.parse().unwrap();
            assert!(
                (y - oracle).abs() <= tolerance,
                "O: {} {}: {y}",
                fields[0],
                fields[1]
            );
            assert!((y - x).abs() <= tolerance, "X: {line}: {y}");
            if index == 0 {
                assert_eq!(y, oracle);
            }
            let scaled: Vec<_> = data.iter().map(|&v| v * T::TWO).collect();
            assert_eq!(
                result,
                evaluate(fields[0], &scaled, threshold * T::TWO, run)
            );
            let reversed: Vec<_> = data.iter().copied().rev().collect();
            assert!(
                (y - evaluate(fields[0], &reversed, threshold, run)
                    .unwrap()
                    .to_f64())
                .abs()
                    <= tolerance
            );
        }
    }
    counts
}
#[test]
fn replay_f64_and_f32() {
    let a = replay::<f64>(include_str!("data/extremal_index.tsv"));
    let b = replay::<f32>(include_str!("data/extremal_index_f32.tsv"));
    assert_eq!(a, [(38, 6), (38, 7), (38, 8)]);
    assert_eq!(a, b);
}
#[test]
fn isolated_exceedances_and_run_boundaries() {
    for run in [1, 2, 5, usize::MAX] {
        let data = [2.0_f64, 0.0, 0.0, 2.0];
        assert_eq!(
            runs_cluster_count(&data, 1.0, run),
            Ok(if run <= 2 { 2 } else { 1 })
        );
    }
    for run in [1, 2, 5] {
        let mut data = vec![0.0_f32; 20];
        data[1] = 2.0;
        data[10] = 2.0;
        assert_eq!(runs_extremal_index(&data, 1.0, run), Ok(1.0));
        assert_eq!(intervals_extremal_index(&data, 1.0), Ok(1.0));
    }
}
