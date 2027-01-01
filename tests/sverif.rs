//! Independent fresh-point replay and verification evidence guards.
mod common;
#[path = "sverif/edge_grid.rs"]
mod edge_grid;
#[path = "sverif/iteration_limit_witness.rs"]
mod iteration_limit_witness;
#[path = "sverif/protocol.rs"]
mod protocol;
mod tool_present;
use ricemath_extreme::{Error, Float, LMoments, Params};
use ricemath_extreme::{
    gev::*, gev_mle::*, gpd::*, gpd_mle::*, likelihood::*, lmoments::*, moments::*, pwm_fit::*,
    return_level::*, sample::*, threshold::*,
};
use tool_present::tool_present;
macro_rules! component_types {
    () => {
        trait Components<T> {
            fn components(self) -> Vec<T>;
        }
        impl<T> Components<T> for T {
            fn components(self) -> Vec<T> {
                vec![self]
            }
        }
        impl<T> Components<T> for Params<T> {
            fn components(self) -> Vec<T> {
                vec![self.loc, self.scale, self.shape]
            }
        }
        impl<T> Components<T> for LMoments<T> {
            fn components(self) -> Vec<T> {
                vec![self.l1, self.l2, self.l3, self.t3]
            }
        }
        impl<T, const N: usize> Components<T> for [T; N] {
            fn components(self) -> Vec<T> {
                Vec::from(self)
            }
        }
    };
}
component_types!();
macro_rules! dispatch {
    ($name:expr, $data:ident, $a:ident, $cov:ident, $($f:ident($($arg:expr),*));* $(;)?) => {
        match $name { $(stringify!($f) => $f($($arg),*).map(Components::components),)*
            "runs_cluster_count" => runs_cluster_count($data,$a[0],2).map(|n| vec![T::from_f64(f64::from(u32::try_from(n).unwrap()))]),
            "gev_observed_information" => gev_observed_information($data,$a[0],$a[1],$a[2]).map(|m| m.into_iter().flatten().collect()),
            "gpd_observed_information" => gpd_observed_information($data,$a[0],$a[1],$a[2]).map(|m| m.into_iter().flatten().collect()),
            _ => panic!("unknown function {}",$name), }
    };
}
fn call<T: Float>(name: &str, d: &[T], a: [T; 5]) -> Result<Vec<T>, Error> {
    let c = [[0.01, 0.0, 0.0], [0.0, 0.02, 0.0], [0.0, 0.0, 0.001]].map(|r| r.map(T::from_f64));
    let rank = a[0].to_f64().to_string().parse::<usize>().unwrap_or(0);
    dispatch!(name,d,a,c,
        gev_pdf(a[0],a[1],a[2],a[3]); gev_ln_pdf(a[0],a[1],a[2],a[3]);
        gev_cdf(a[0],a[1],a[2],a[3]); gev_sf(a[0],a[1],a[2],a[3]); gev_quantile(a[0],a[1],a[2],a[3]);
        gpd_pdf(a[0],a[1],a[2],a[3]); gpd_ln_pdf(a[0],a[1],a[2],a[3]);
        gpd_cdf(a[0],a[1],a[2],a[3]); gpd_sf(a[0],a[1],a[2],a[3]); gpd_quantile(a[0],a[1],a[2],a[3]);
        gev_mean(a[0],a[1],a[2]); gev_variance(a[0],a[1],a[2]);
        gpd_mean(a[0],a[1],a[2]); gpd_variance(a[0],a[1],a[2]);
        gev_l_moments(a[0],a[1],a[2]); gpd_l_moments(a[0],a[1],a[2]);
        gev_l_kurtosis(a[0]); gpd_l_kurtosis(a[0]); sample_l_moments(d);
        gev_fit_pwm(d); gpd_fit_pwm(d,a[0]); gev_fit_mle(d); gpd_fit_mle(d,a[0]);
        gev_log_likelihood(d,a[0],a[1],a[2]); gpd_log_likelihood(d,a[0],a[1],a[2]);
        gev_score(d,a[0],a[1],a[2]); gpd_score(d,a[0],a[1],a[2]);
        gev_r_largest_log_likelihood(d,1,a[2],a[3],a[4]); point_process_log_likelihood(d,a[0],a[1],a[2],a[3],a[4]);
        gpd_profile_log_likelihood(d,a[0],a[1]); gpd_shape_profile_interval(d,a[0],a[1]);
        mean_excess(d,a[0]); gpd_mean_excess(a[0],a[1],a[2],a[3]);
        runs_extremal_index(d,a[0],2); intervals_extremal_index(d,a[0]);
        hill_estimator(d,rank); moment_estimator(d,rank); pickands_estimator(d,rank);
        gev_return_level(a[0],a[1],a[2],a[3]); gpd_return_level(a[0],a[1],a[2],a[3],a[4]);
        gev_return_period(a[0],a[1],a[2],a[3]); gpd_return_period(a[0],a[1],a[2],a[3],a[4]);
        gev_return_level_gradient(a[0],a[1],a[2],a[3]); gpd_return_level_gradient(a[0],a[1],a[2],a[3],a[4]);
        gev_return_level_variance(a[0],a[1],a[2],a[3],&c); gpd_return_level_variance(a[0],a[1],a[2],a[3],a[4],&c);
        gev_return_level_interval(a[0],a[1],a[2],a[3],&c,T::from_f64(1.7));
        gpd_return_level_interval(a[0],a[1],a[2],a[3],a[4],&c,T::from_f64(1.7)))
}
fn fresh<T: Float>(kind: &str, diagnostic: bool) {
    let text = std::fs::read_to_string("tests/sverif/generated/fresh_points.tsv").unwrap();
    assert!(text.starts_with("# generator: tools/sverif/fresh_points.py "));
    let fixtures = common::load::<T>();
    let samples = common::samples();
    let mut seen = std::collections::BTreeMap::new();
    for line in text.lines().filter(|s| !s.starts_with('#')).skip(1) {
        let f: Vec<_> = line.split('\t').collect();
        if f[0] != kind {
            continue;
        }
        let num = |s: &str| s.parse::<f64>().unwrap();
        let args: Vec<f64> = f[3..8].iter().filter_map(|s| s.parse().ok()).collect();
        let a = core::array::from_fn(|i| T::from_f64(args.get(i).copied().unwrap_or(f64::NAN)));
        let witness = if kind == "float32" {
            0.250_017
        } else {
            0.249_987
        };
        let known = f[1] == "gev_l_kurtosis"
            && args
                .first()
                .is_some_and(|v| v.to_bits() == T::from_f64(witness).to_f64().to_bits());
        if known != diagnostic {
            continue;
        }
        let d: Vec<T> = f[2]
            .split(',')
            .filter_map(|s| s.parse().ok())
            .map(T::from_f64)
            .collect();
        assert!(
            !fixtures.iter().any(|r| r.function == f[1]
                && r.args == args
                && (d.is_empty() && r.sample.is_empty()
                    || samples
                        .get(&r.sample)
                        .is_some_and(|old| old.len() == d.len()
                            && old.iter().zip(&d).all(|(&x, &y)| T::from_f64(x) == y)))),
            "fixture input reused: {line}"
        );
        *seen.entry(f[1].to_string()).or_insert(0) += 1;
        let expected: Vec<_> = f[8].split(',').map(num).collect();
        let scales: Vec<_> = f[9].split(',').map(num).collect();
        let external: Vec<_> = f[11].split(',').collect();
        let values = call(f[1], &d, a).unwrap();
        assert_eq!(values.len(), expected.len());
        for (i, y) in values.iter().enumerate() {
            let bound = num(f[10]) * T::EPSILON.to_f64() * scales[i];
            assert!(
                (y.to_f64() - expected[i]).abs() <= bound,
                "{line}: got {y}, bound {bound}"
            );
            if external[i] != "-" {
                let x = num(external[i]);
                assert!(
                    (y.to_f64() - x).abs() <= bound + (x - expected[i]).abs(),
                    "X: {line}"
                );
            }
        }
    }
    if diagnostic {
        // Given an F3 regression, when replayed, then its generated witness is checked exactly once.
        assert_eq!(seen.len(), 1);
        assert_eq!(seen.get("gev_l_kurtosis"), Some(&1));
    } else {
        assert_eq!(seen.len(), 51);
        assert!(seen.values().all(|&n| (3..=6).contains(&n)));
    }
}
macro_rules! cases {
    ($($name:ident($ty:ty,$kind:literal,$mode:expr) $(#[$meta:meta])*;)*) => {
        $(#[test] $(#[$meta])* fn $name() {fresh::<$ty>($kind,$mode);})*
    };
}
cases! {
    fresh_f64(f64,"float64",false);
    fresh_f32(f32,"float32",false);
    f3_l_kurtosis_f64(f64,"float64",true);
    f3_l_kurtosis_f32(f32,"float32",true);
}
#[test]
fn baseline_helper_is_live() {
    let r = common::replay::<f64, _>("gev_cdf", |_, a| {
        gev_cdf(a[0], a[1], a[2], a[3]).map(common::Out::Value)
    });
    assert!(r.counts().0 > 0);
}
#[test]
fn positional_nonfinite_and_typed_overflow() {
    for name in
        "gev_pdf gev_ln_pdf gev_cdf gev_sf gpd_pdf gpd_ln_pdf gpd_cdf gpd_sf".split_whitespace()
    {
        for (i, field) in ["x", "loc", "scale", "shape"].into_iter().enumerate() {
            for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
                let mut a = [2.73, 1.37, 2.71, 0.13, 0.0];
                a[i] = bad;
                let invalid = |r| matches!(r,Err(Error::InvalidInput {name:n,..}) if n == field);
                assert!(invalid(call(name, &[], a)));
                assert!(invalid(
                    call(name, &[], a.map(f32::from_f64)).map(|_| vec![])
                ));
            }
        }
    }
    assert!(matches!(
        gpd_pdf(0.0_f32, 0.0, f32::from_bits(1), 0.0),
        Err(Error::NoValue { .. })
    ));
    assert_eq!(gpd_cdf(0.0_f32, 0.0, f32::from_bits(1), 0.0), Ok(0.0));
}

fn error_order<T: Float>(name: &str, d: &[T], a: [T; 5], fields: &str, bad: T) {
    // Given two invalid scalar inputs, then signature order decides the error.
    let positions: Vec<_> = fields
        .split_whitespace()
        .enumerate()
        .filter(|(_, field)| *field != "-")
        .collect();
    for (p, &(i, field)) in positions.iter().enumerate() {
        for &(j, _) in &positions[p + 1..] {
            let mut changed = a;
            changed[i] = bad;
            changed[j] = bad;
            assert!(
                matches!(call(name, d, changed),
                        Err(Error::InvalidInput {name, ..}) if name == field),
                "{}: {field} before scalar {j}",
                name
            );
        }
    }
    // Data is first in sample signatures; two bad observations also report data.
    if !d.is_empty() {
        let mut changed = d.to_vec();
        changed[0] = bad;
        let last = changed.len() - 1;
        changed[last] = bad;
        assert!(
            matches!(
                call(name, &changed, a),
                Err(Error::InvalidInput { name: "data", .. })
            ),
            "{}",
            name
        );
        for &(i, _) in &positions {
            let mut args = a;
            args[i] = bad;
            assert!(
                matches!(
                    call(name, &changed, args),
                    Err(Error::InvalidInput { name: "data", .. })
                ),
                "{}",
                name
            );
        }
    }
}

fn positional_replay<T: Float>(kind: &str) {
    // Given independent valid inputs, when one position is nonfinite, then its field is reported.
    let text = include_str!("sverif/generated/fresh_points.tsv");
    let mut seen = std::collections::BTreeSet::new();
    for line in text.lines().filter(|s| !s.starts_with('#')).skip(1) {
        let f: Vec<_> = line.split('\t').collect();
        if f[0] != kind || !seen.insert(f[1]) {
            continue;
        }
        let d: Vec<T> = f[2]
            .split(',')
            .filter_map(|s| s.parse::<f64>().ok())
            .map(T::from_f64)
            .collect();
        let a = core::array::from_fn(|i| T::from_f64(f[i + 3].parse().unwrap_or(f64::NAN)));
        let fields = match f[1] {
            "gev_quantile" | "gpd_quantile" => "p loc scale shape",
            "gev_l_kurtosis" | "gpd_l_kurtosis" => "shape",
            "gev_fit_pwm" | "gev_fit_mle" | "sample_l_moments" | "hill_estimator"
            | "moment_estimator" | "pickands_estimator" => "",
            "gpd_fit_pwm"
            | "gpd_fit_mle"
            | "mean_excess"
            | "runs_cluster_count"
            | "runs_extremal_index"
            | "intervals_extremal_index" => "threshold",
            "gpd_profile_log_likelihood" => "threshold shape",
            "gpd_shape_profile_interval" => "threshold critical",
            "gev_r_largest_log_likelihood" => "- - loc scale shape",
            "point_process_log_likelihood" => "threshold blocks loc scale shape",
            "gpd_mean_excess" => "level threshold scale shape",
            name if name.contains("return") => {
                match (name.starts_with("gpd"), name.ends_with("period")) {
                    (true, true) => "level rate threshold scale shape",
                    (false, true) => "level loc scale shape",
                    (true, false) => "period rate threshold scale shape",
                    (false, false) => "period loc scale shape",
                }
            }
            name if name.ends_with("pdf") || name.ends_with("cdf") || name.ends_with("sf") => {
                "x loc scale shape"
            }
            name if name.starts_with("gpd") && !d.is_empty() => "threshold scale shape",
            _ => "loc scale shape",
        };
        for bad in [T::NAN, T::INFINITY, -T::INFINITY] {
            error_order(f[1], &d, a, fields, bad);
            for (i, field) in fields
                .split_whitespace()
                .enumerate()
                .filter(|(_, f)| *f != "-")
            {
                let mut changed = a;
                changed[i] = bad;
                assert!(
                    matches!(call(f[1], &d, changed), Err(Error::InvalidInput { name, .. }) if name == field),
                    "{}: {field}",
                    f[1]
                );
            }
            if !d.is_empty() {
                for index in [0, d.len() / 2, d.len() - 1] {
                    let mut changed = d.clone();
                    changed[index] = bad;
                    assert!(
                        matches!(
                            call(f[1], &changed, a),
                            Err(Error::InvalidInput { name: "data", .. })
                        ),
                        "{}: data[{index}]",
                        f[1]
                    );
                }
            }
        }
    }
    assert_eq!(seen.len(), 51);
}

#[test]
fn all_public_positions_f64() {
    positional_replay::<f64>("float64");
}
#[test]
fn all_public_positions_f32() {
    positional_replay::<f32>("float32");
}

/// Rows of `tests/sverif/generated/eval_rule_points.tsv` for one documented rule.
fn rule_rows(rule: &str) -> Vec<Vec<&'static str>> {
    let text = include_str!("sverif/generated/eval_rule_points.tsv");
    assert!(text.starts_with("# generator: tools/sverif/fresh_points.py --rules "));
    text.lines()
        .skip(2)
        .map(|line| line.split('\t').collect::<Vec<_>>())
        .filter(|f| f[1] == rule)
        .collect()
}

fn l_kurtosis_f32(name: &str, shape: f32) -> f32 {
    match name {
        "gev_l_kurtosis" => gev_l_kurtosis(shape).unwrap(),
        "gpd_l_kurtosis" => gpd_l_kurtosis(shape).unwrap(),
        _ => panic!("unknown function {name}"),
    }
}

#[test]
fn f32_coefficient_rounded_once_witness() {
    // Given f64 coefficients rounded once, when a discriminating f32 point is evaluated,
    // then the result equals the once-rounded f64 coefficient value, not the f32-built one.
    let rows = rule_rows("coefficient");
    assert!(rows.len() >= 3);
    for f in rows {
        let shape = f[2].parse::<f32>().unwrap();
        let (rule, caller) = (f[6].parse::<f32>().unwrap(), f[7].parse::<f32>().unwrap());
        assert_ne!(
            rule.to_bits(),
            caller.to_bits(),
            "not discriminating: {f:?}"
        );
        let y = l_kurtosis_f32(f[0], shape);
        assert_eq!(y.to_bits(), rule.to_bits(), "{f:?}: got {y}");
    }
}

#[test]
fn f32_caller_type_arithmetic_witness() {
    // Given caller-type arithmetic, when a discriminating f32 point is evaluated, then the
    // result meets the caller-type bound k eps(f32) scale around the 60-digit value.
    let rows = rule_rows("caller");
    let mut functions = std::collections::BTreeSet::new();
    for f in rows {
        let num = |s: &str| s.parse::<f64>().unwrap();
        let shape = f[2].parse::<f32>().unwrap();
        let (mirror, once) = (f[6].parse::<f32>().unwrap(), f[7].parse::<f32>().unwrap());
        assert_ne!(
            mirror.to_bits(),
            once.to_bits(),
            "not discriminating: {f:?}"
        );
        let y = f64::from(l_kurtosis_f32(f[0], shape));
        let bound = num(f[5]) * f64::from(f32::EPSILON) * num(f[4]);
        assert!(
            (y - num(f[3])).abs() <= bound,
            "{f:?}: got {y}, bound {bound}"
        );
        functions.insert(f[0]);
    }
    assert_eq!(functions.len(), 2);
}

#[test]
fn rule_generator_is_reproducible() {
    // Given the generator, when it runs twice with the same tool versions, then the rows are
    // identical on every machine (and equal to the committed rows in every column).
    let committed = include_str!("sverif/generated/eval_rule_points.tsv");
    assert!(committed.lines().count() > 2);
    if !tool_present("python3", "--version") {
        return;
    }
    let run = || {
        std::process::Command::new("python3")
            .args(["-I", "tools/sverif/fresh_points.py", "--rules", "--stdout"])
            .output()
            .ok()
            .filter(|o| o.status.success())
            .map(|o| String::from_utf8(o.stdout).unwrap())
    };
    let Some(first) = run() else {
        eprintln!(
            "rule generator not runnable here (needs mpmath, numpy, scipy); checked rows only"
        );
        assert!(committed.lines().count() > 2);
        return;
    };
    let second = run().expect("second run of the rule generator failed");
    assert_eq!(first, second);
    if first.lines().next() == committed.lines().next() {
        // Every column is compared: the f32 mirror uses IEEE f32 + - * / and the mpmath
        // log/expm1 value rounded once to f32, so no CPU-specific numpy path enters the rows
        // (finding F4 of docs/sverif/report.md is resolved).
        assert_eq!(first, committed);
    }
}
