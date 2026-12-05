//! The crate-root re-exports of the 27 functions, and the checks of the validation report and
//! of its gate step.

use ricemath_extreme as ex;
use std::fs;
use std::path::Path;

const FUNCTIONS: [&str; 27] = [
    "gev_cdf",
    "gev_fit_mle",
    "gev_fit_pwm",
    "gev_l_moments",
    "gev_ln_pdf",
    "gev_log_likelihood",
    "gev_mean",
    "gev_pdf",
    "gev_quantile",
    "gev_return_level",
    "gev_sf",
    "gev_variance",
    "gpd_cdf",
    "gpd_fit_mle",
    "gpd_fit_pwm",
    "gpd_l_moments",
    "gpd_ln_pdf",
    "gpd_log_likelihood",
    "gpd_mean",
    "gpd_mean_excess",
    "gpd_pdf",
    "gpd_quantile",
    "gpd_return_level",
    "gpd_sf",
    "gpd_variance",
    "mean_excess",
    "sample_l_moments",
];

#[test]
fn all_functions_are_called_through_the_crate_root() {
    let (x, loc, scale, shape) = (1.0_f64, 0.0, 1.0, 0.1);
    for f in [
        ex::gev_pdf,
        ex::gev_ln_pdf,
        ex::gev_cdf,
        ex::gev_sf,
        ex::gpd_pdf,
        ex::gpd_ln_pdf,
        ex::gpd_cdf,
        ex::gpd_sf,
    ] {
        assert!(f(x, loc, scale, shape).is_ok());
    }
    assert!(ex::gev_quantile(0.5, loc, scale, shape).is_ok());
    assert!(ex::gpd_quantile(0.5, loc, scale, shape).is_ok());
    for f in [
        ex::gev_mean,
        ex::gev_variance,
        ex::gpd_mean,
        ex::gpd_variance,
    ] {
        assert!(f(loc, scale, shape).is_ok());
    }
    assert!(ex::gev_return_level(100.0, loc, scale, shape).is_ok());
    assert!(ex::gpd_return_level(100.0, 0.5, loc, scale, shape).is_ok());
    assert!(ex::gev_l_moments(loc, scale, shape).is_ok());
    assert!(ex::gpd_l_moments(loc, scale, shape).is_ok());

    // Sorted quantiles of a GEV and of a GPD: samples that every fit accepts.
    let sample = |q: fn(f64, f64, f64, f64) -> Result<f64, ex::Error>| -> Vec<f64> {
        (1..40)
            .map(|i| q(f64::from(i) / 40.0, 0.0, 1.0, 0.1).unwrap())
            .collect()
    };
    let maxima = sample(ex::gev_quantile);
    let excesses = sample(ex::gpd_quantile);
    assert!(ex::sample_l_moments(&maxima).is_ok());
    assert!(ex::gev_fit_pwm(&maxima).is_ok());
    assert!(ex::gev_fit_mle(&maxima).is_ok());
    assert!(ex::gpd_fit_pwm(&excesses, 0.0).is_ok());
    assert!(ex::gpd_fit_mle(&excesses, 0.0).is_ok());
    assert!(ex::gev_log_likelihood(&maxima, loc, scale, shape).is_ok());
    assert!(ex::gpd_log_likelihood(&excesses, 0.0, scale, shape).is_ok());
    assert!(ex::mean_excess(&excesses, 0.5).is_ok());
    assert!(ex::gpd_mean_excess(1.0, 0.0, scale, shape).is_ok());
}

fn read(path: &str) -> String {
    let file = Path::new(env!("CARGO_MANIFEST_DIR")).join(path);
    let text = fs::read_to_string(file).unwrap_or_default();
    assert!(!text.is_empty(), "{path}: missing or empty");
    text
}

/// The number after `"key": ` in one line of the report; NaN (every check fails) without one.
fn field(line: &str, key: &str) -> f64 {
    line.split_once(&format!("\"{key}\": "))
        .and_then(|(_, rest)| rest.split([',', '}']).next())
        .and_then(|text| text.parse().ok())
        .unwrap_or(f64::NAN)
}

#[test]
fn report_has_every_function_and_type_with_the_fixture_counts() {
    let report = read("docs/validation-report.json");
    for (kind, file) in [("f64", "values.tsv"), ("f32", "values_f32.tsv")] {
        let fixture = read(&format!("tests/fixtures/{file}"));
        for function in FUNCTIONS {
            let rows: Vec<Vec<&str>> = fixture
                .lines()
                .map(|l| l.split('\t').collect::<Vec<_>>())
                .filter(|f| f[0] == function)
                .collect();
            let errors = rows.iter().filter(|f| f[7] != "-").count();
            let x = rows.iter().filter(|f| f[7] == "-" && f[12] != "-").count();
            let block = report
                .split_once(&format!("\"{function}\": {{"))
                .unwrap_or_else(|| panic!("no entry of {function}"))
                .1;
            let line = block
                .lines()
                .find(|l| l.contains(&format!("\"{kind}\": ")))
                .unwrap();
            let count = |key: &str| format!("{}", field(line, key));
            let at = format!("{function} {kind}: {line}");
            assert!(!rows.is_empty(), "{at}");
            assert_eq!(
                count("value_rows"),
                (rows.len() - errors).to_string(),
                "{at}"
            );
            assert_eq!(count("error_rows"), errors.to_string(), "{at}");
            assert_eq!(count("error_rows_ok"), errors.to_string(), "{at}");
            assert_eq!(count("x_rows"), x.to_string(), "{at}");
            assert!(field(line, "worst") <= field(line, "k"), "{at}");
        }
    }
    assert_eq!(report.matches("\"f64\": ").count(), FUNCTIONS.len());
    assert_eq!(report.matches("\"f32\": ").count(), FUNCTIONS.len());
}

#[test]
fn gate_compares_the_report_after_cargo_test() {
    let gate = read("tools/gate.sh");
    let test = gate.find("step \"cargo test\"").unwrap();
    let run = gate.find("--example validation_report").unwrap();
    let cmp = gate
        .find("cmp \"$REPORT\" docs/validation-report.json")
        .unwrap();
    assert!(test < run && run < cmp);
    assert!(gate.starts_with("#!") && gate.contains("set -euo pipefail"));
}
