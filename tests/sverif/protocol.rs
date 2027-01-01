//! Independent derivative, density normalization and fit protocols.
use super::call;
use ricemath_extreme::{Float, gev_mle::*, gpd_mle::*, likelihood::*, pwm_fit::*};

fn replay<T: Float>(kind: &str) {
    let text = std::fs::read_to_string("tests/sverif/generated/protocol_points.tsv").unwrap();
    let mut seen = std::collections::BTreeMap::new();
    for line in text.lines().skip(2) {
        let f: Vec<_> = line.split('\t').collect();
        if f[0] != kind {
            continue;
        }
        let nums = |s: &str| {
            s.split(',')
                .filter_map(|v| v.parse::<f64>().ok())
                .collect::<Vec<_>>()
        };
        let d = nums(f[3]).into_iter().map(T::from_f64).collect::<Vec<_>>();
        let args = nums(&f[4..9].join(","));
        let a = core::array::from_fn(|i| T::from_f64(args.get(i).copied().unwrap_or(f64::NAN)));
        let (o, scale, s) = (nums(f[9]), nums(f[10]), nums(f[12]));
        let k = f[11].parse::<f64>().unwrap();
        let y = call(f[2], &d, a).unwrap();
        assert_eq!(y.len(), o.len());
        assert_eq!(s.len(), o.len());
        for i in 0..y.len() {
            let bound = k * T::EPSILON.to_f64() * scale[i];
            assert!(
                (o[i] - s[i]).abs() <= k * f64::EPSILON * scale[i],
                "O/S: {line}"
            );
            assert!(
                (y[i].to_f64() - s[i]).abs() <= bound,
                "{line}: {} bound {bound}",
                y[i]
            );
        }
        *seen.entry(f[2]).or_insert(0) += 1;
    }
    assert_eq!(seen.len(), 12);
    for (name, count) in seen {
        let expected = if name.ends_with("gradient") {
            4
        } else if name.ends_with("score") || name.ends_with("information") {
            6
        } else {
            3
        };
        assert_eq!(count, expected, "{name}");
    }
}
#[test]
fn independent_derivatives_and_density_f64() {
    replay::<f64>("float64");
}
#[test]
fn independent_derivatives_and_density_f32() {
    replay::<f32>("float32");
}

fn transformed_fit<T: Float>(d: &[T], fit: ricemath_extreme::Params<T>, gev: bool, tol: T) {
    let mut reverse = d.to_vec();
    reverse.reverse();
    let shifted: Vec<T> = d.iter().map(|x| T::from_f64(3.0) + T::TWO * *x).collect();
    for (data, loc, scale, threshold) in [
        (&reverse, fit.loc, fit.scale, T::ZERO),
        (
            &shifted,
            T::from_f64(3.0) + T::TWO * fit.loc,
            T::TWO * fit.scale,
            T::from_f64(3.0),
        ),
    ] {
        let p = if gev {
            gev_fit_mle(data)
        } else {
            gpd_fit_mle(data, threshold)
        }
        .unwrap();
        for (actual, expected) in [(p.loc, loc), (p.scale, scale), (p.shape, fit.shape)] {
            assert!(
                (actual - expected).abs() <= tol * (T::ONE + expected.abs()),
                "affine/permutation"
            );
        }
    }
}

fn fits<T: Float>(kind: &str) {
    let text = include_str!("generated/fresh_points.tsv");
    let mut count = 0;
    for line in text.lines().skip(2) {
        let f: Vec<_> = line.split('\t').collect();
        if f[0] != kind || !matches!(f[1], "gev_fit_mle" | "gpd_fit_mle") {
            continue;
        }
        let d: Vec<T> = f[2]
            .split(',')
            .map(|s| T::from_f64(s.parse().unwrap()))
            .collect();
        let gev = f[1] == "gev_fit_mle";
        let fit = if gev {
            gev_fit_mle(&d)
        } else {
            gpd_fit_mle(&d, T::ZERO)
        }
        .unwrap();
        assert!(fit.scale > T::ZERO);
        let z: Vec<T> = d.iter().map(|x| (*x - fit.loc) / fit.scale).collect();
        assert!(z.iter().all(|x| T::ONE + fit.shape * *x > T::ZERO));
        if !gev {
            assert!(z.iter().all(|x| *x >= T::ZERO));
        }
        let score = if gev {
            gev_score(&d, fit.loc, fit.scale, fit.shape)
                .unwrap()
                .to_vec()
        } else {
            gpd_score(&d, fit.loc, fit.scale, fit.shape)
                .unwrap()
                .to_vec()
        };
        // Check dimensionless score per observation. sqrt(eps) allows for loss of
        // half the significant bits in numerical optimization and summation;
        // 32 accounts for the score evaluation and stopping-step conditioning.
        let n = T::from_f64(f64::from(u32::try_from(d.len()).unwrap()));
        let tol = T::from_f64(32.0) * T::EPSILON.sqrt();
        for (i, s) in score.iter().enumerate() {
            let unit = if i + 1 == score.len() {
                T::ONE
            } else {
                fit.scale
            };
            assert!((*s * unit / n).abs() <= tol, "{} score {s}", f[1]);
        }
        if gev {
            let pw = gev_fit_pwm(&d).unwrap();
            let start = gev_log_likelihood(&d, pw.loc, pw.scale, pw.shape).unwrap();
            let end = gev_log_likelihood(&d, fit.loc, fit.scale, fit.shape).unwrap();
            assert!(end + tol * (T::ONE + start.abs()) >= start);
        }
        transformed_fit(&d, fit, gev, tol);
        count += 1;
    }
    assert_eq!(count, 6);
}
#[test]
fn fresh_mle_protocol_f64() {
    fits::<f64>("float64");
}
#[test]
fn fresh_mle_protocol_f32() {
    fits::<f32>("float32");
}
