//! Successful examples and public exports for the generated number forms.

#[path = "tool_present/mod.rs"]
mod tool_present;

use ricemath_extreme as ex;

#[test]
fn gev_examples_return_values() {
    assert!(
        ex::gev_pdf_ratio(0_i64, 0_i64, 1_i64, 0_i64).is_ok(),
        "gev_pdf"
    );
    assert!(
        ex::gev_ln_pdf_ratio(0_i64, 0_i64, 1_i64, 0_i64).is_ok(),
        "gev_ln_pdf"
    );
    assert!(
        ex::gev_cdf_ratio(3_i64, 3_i64, 2_i64, (1, 2)).is_ok(),
        "gev_cdf"
    );
    assert!(
        ex::gev_sf_ratio(40_i64, 0_i64, 1_i64, 0_i64).is_ok(),
        "gev_sf"
    );
    assert!(
        ex::gev_quantile_ratio((1, 2), 0_i64, 1_i64, 0_i64).is_ok(),
        "gev_quantile"
    );
}

#[test]
fn gev_mle_examples_return_values() {
    assert!(
        ex::gev_fit_mle_ratio(
            &[
                0_i64, 1_i64, 2_i64, 3_i64, 4_i64, 6_i64, 9_i64, 13_i64, 20_i64
            ],
            &mut [0.0; 64]
        )
        .is_ok(),
        "gev_fit_mle"
    );
}

#[test]
fn gpd_examples_return_values() {
    assert!(
        ex::gpd_pdf_ratio(0_i64, 0_i64, 2_i64, 0_i64).is_ok(),
        "gpd_pdf"
    );
    assert!(
        ex::gpd_ln_pdf_ratio(3_i64, 3_i64, 1_i64, 0_i64).is_ok(),
        "gpd_ln_pdf"
    );
    assert!(
        ex::gpd_cdf_ratio(5_i64, 5_i64, 2_i64, (3, 10)).is_ok(),
        "gpd_cdf"
    );
    assert!(
        ex::gpd_sf_ratio(0_i64, 0_i64, 2_i64, 0_i64).is_ok(),
        "gpd_sf"
    );
    assert!(
        ex::gpd_quantile_ratio(1_i64, 0_i64, 1_i64, (-1, 2)).is_ok(),
        "gpd_quantile"
    );
}

#[test]
fn gpd_mle_examples_return_values() {
    assert!(
        ex::gpd_fit_mle_ratio(
            &[1_i64, 2_i64, 3_i64, 4_i64, 6_i64, 9_i64, 13_i64, 20_i64],
            0_i64,
            &mut [0.0; 64]
        )
        .is_ok(),
        "gpd_fit_mle"
    );
    assert!(
        ex::gpd_profile_log_likelihood_ratio(
            &[0_i64, 1_i64, 2_i64, 3_i64],
            0_i64,
            0_i64,
            &mut [0.0; 64]
        )
        .is_ok(),
        "gpd_profile_log_likelihood"
    );
    assert!(
        ex::gpd_shape_profile_interval_ratio(
            &[1_i64, 2_i64, 3_i64, 4_i64, 6_i64, 9_i64, 13_i64, 20_i64],
            0_i64,
            (1, 10),
            &mut [0.0; 64]
        )
        .is_ok(),
        "gpd_shape_profile_interval"
    );
}

#[test]
fn likelihood_examples_return_values() {
    assert!(
        ex::gev_log_likelihood_ratio(&[0_i64, 0_i64], 0_i64, 1_i64, 0_i64, &mut [0.0; 64]).is_ok(),
        "gev_log_likelihood"
    );
    assert!(
        ex::gpd_log_likelihood_ratio(&[0_i64, 1_i64, 2_i64], 0_i64, 1_i64, 0_i64, &mut [0.0; 64])
            .is_ok(),
        "gpd_log_likelihood"
    );
    assert!(
        ex::gev_r_largest_log_likelihood_ratio(
            &[1_i64, 0_i64],
            2,
            0_i64,
            1_i64,
            0_i64,
            &mut [0.0; 64]
        )
        .is_ok(),
        "gev_r_largest_log_likelihood"
    );
    assert!(
        ex::point_process_log_likelihood_ratio(
            &[1_i64, 2_i64],
            0_i64,
            2_i64,
            0_i64,
            1_i64,
            0_i64,
            &mut [0.0; 64]
        )
        .is_ok(),
        "point_process_log_likelihood"
    );
    assert!(
        ex::gev_score_ratio(&[0_i64], 0_i64, 1_i64, 0_i64, &mut [0.0; 64]).is_ok(),
        "gev_score"
    );
    assert!(
        ex::gev_observed_information_ratio(&[0_i64], 0_i64, 1_i64, 0_i64, &mut [0.0; 64]).is_ok(),
        "gev_observed_information"
    );
    assert!(
        ex::gpd_score_ratio(&[0_i64], 0_i64, 1_i64, 0_i64, &mut [0.0; 64]).is_ok(),
        "gpd_score"
    );
    assert!(
        ex::gpd_observed_information_ratio(&[0_i64], 0_i64, 1_i64, 0_i64, &mut [0.0; 64]).is_ok(),
        "gpd_observed_information"
    );
}

#[test]
fn lmoments_examples_return_values() {
    assert!(
        ex::gev_l_moments_ratio(0_i64, 1_i64, 0_i64).is_ok(),
        "gev_l_moments"
    );
    assert!(
        ex::gpd_l_moments_ratio(0_i64, 6_i64, -1_i64).is_ok(),
        "gpd_l_moments"
    );
    assert!(ex::gev_l_kurtosis_ratio(0_i64).is_ok(), "gev_l_kurtosis");
    assert!(ex::gpd_l_kurtosis_ratio(0_i64).is_ok(), "gpd_l_kurtosis");
}

#[test]
fn moments_examples_return_values() {
    assert!(ex::gev_mean_ratio(0_i64, 1_i64, 0_i64).is_ok(), "gev_mean");
    assert!(
        ex::gev_variance_ratio(0_i64, 1_i64, 0_i64).is_ok(),
        "gev_variance"
    );
    assert!(
        ex::gpd_mean_ratio(10_i64, 2_i64, (1, 2)).is_ok(),
        "gpd_mean"
    );
    assert!(
        ex::gpd_variance_ratio(0_i64, 3_i64, 0_i64).is_ok(),
        "gpd_variance"
    );
}

#[test]
fn pwm_fit_examples_return_values() {
    assert!(
        ex::gev_fit_pwm_ratio(&[1_i64, 2_i64, 3_i64, 4_i64], &mut [0.0; 64]).is_ok(),
        "gev_fit_pwm"
    );
    assert!(
        ex::gpd_fit_pwm_ratio(&[0_i64, 1_i64, 2_i64], 0_i64, &mut [0.0; 64]).is_ok(),
        "gpd_fit_pwm"
    );
}

#[test]
fn return_level_examples_return_values() {
    assert!(
        ex::gev_return_level_ratio(2_i64, 0_i64, 1_i64, 1_i64).is_ok(),
        "gev_return_level"
    );
    assert!(
        ex::gpd_return_level_ratio(4_i64, (1, 4), 2_i64, (3, 2), (2, 5)).is_ok(),
        "gpd_return_level"
    );
    assert!(
        ex::gev_return_level_gradient_ratio(100_i64, 0_i64, 1_i64, 0_i64).is_ok(),
        "gev_return_level_gradient"
    );
    assert!(
        ex::gev_return_level_variance_ratio(
            100_i64,
            0_i64,
            1_i64,
            0_i64,
            &[[1.0, 0.0, 0.0], [0.0; 3], [0.0; 3]]
        )
        .is_ok(),
        "gev_return_level_variance"
    );
    assert!(
        ex::gpd_return_level_gradient_ratio(100_i64, (1, 2), 0_i64, 2_i64, 0_i64).is_ok(),
        "gpd_return_level_gradient"
    );
    assert!(
        ex::gpd_return_level_variance_ratio(
            100_i64,
            (1, 2),
            0_i64,
            2_i64,
            0_i64,
            &[[0.0; 3], [0.0, 1.0, 0.0], [0.0; 3]]
        )
        .is_ok(),
        "gpd_return_level_variance"
    );
    assert!(
        ex::gev_return_period_ratio(-2_i64, 0_i64, 1_i64, 1_i64).is_ok(),
        "gev_return_period"
    );
    assert!(
        ex::gpd_return_period_ratio(0_i64, (1, 2), 0_i64, 1_i64, 0_i64).is_ok(),
        "gpd_return_period"
    );
    assert!(
        ex::gev_return_level_interval_ratio(
            100_i64,
            0_i64,
            1_i64,
            0_i64,
            &[[1.0, 0.0, 0.0], [0.0; 3], [0.0; 3]],
            (49, 25)
        )
        .is_ok(),
        "gev_return_level_interval"
    );
    assert!(
        ex::gpd_return_level_interval_ratio(
            100_i64,
            (1, 2),
            0_i64,
            2_i64,
            0_i64,
            &[[0.0; 3], [0.0, 1.0, 0.0], [0.0; 3]],
            (49, 25)
        )
        .is_ok(),
        "gpd_return_level_interval"
    );
}

#[test]
fn sample_examples_return_values() {
    assert!(
        ex::sample_l_moments_ratio(&[1_i64, 2_i64, 3_i64, 4_i64], &mut [0.0; 64]).is_ok(),
        "sample_l_moments"
    );
}

#[test]
fn threshold_examples_return_values() {
    assert!(
        ex::runs_cluster_count_ratio(&[2_i64, 0_i64, 2_i64], 1_i64, 1, &mut [0.0; 64]).is_ok(),
        "runs_cluster_count"
    );
    assert!(
        ex::runs_extremal_index_ratio(&[2_i64, 0_i64, 2_i64], 1_i64, 1, &mut [0.0; 64]).is_ok(),
        "runs_extremal_index"
    );
    assert!(
        ex::intervals_extremal_index_ratio(&[2_i64, 0_i64, 2_i64], 1_i64, &mut [0.0; 64]).is_ok(),
        "intervals_extremal_index"
    );
    assert!(
        ex::mean_excess_ratio(&[1_i64, 2_i64, 3_i64, 6_i64], 2_i64, &mut [0.0; 64]).is_ok(),
        "mean_excess"
    );
    assert!(
        ex::gpd_mean_excess_ratio(5_i64, 1_i64, 2_i64, 0_i64).is_ok(),
        "gpd_mean_excess"
    );
    assert!(
        ex::hill_estimator_ratio(&[1_i64, 2_i64, 4_i64], 2, &mut [0.0; 64]).is_ok(),
        "hill_estimator"
    );
    assert!(
        ex::moment_estimator_ratio(&[1_i64, 2_i64, 4_i64], 2, &mut [0.0; 64]).is_ok(),
        "moment_estimator"
    );
    assert!(
        ex::pickands_estimator_ratio(&[1_i64, 2_i64, 4_i64, 8_i64], 1, &mut [0.0; 64]).is_ok(),
        "pickands_estimator"
    );
}

#[test]
fn exact_forms_accept_integer_widths_and_preserve_fractions() {
    assert_eq!(
        ex::gpd_mean_ratio(10_i32, 2_i64, (1_i64, 2_i64)).unwrap(),
        ex::Fraction::new(14, 1).unwrap()
    );
    assert_eq!(
        ex::gpd_variance_ratio(0_u32, 3_u64, 0_i32).unwrap(),
        ex::Fraction::new(9, 1).unwrap()
    );
    assert_eq!(
        ex::lmoments::gpd_l_kurtosis_ratio(0_i64).unwrap(),
        ex::Fraction::new(1, 6).unwrap()
    );
    assert_eq!(
        ex::gpd_mean_excess_ratio(5_i64, 1_i32, (1_i64, 3_i64), 0_i32).unwrap(),
        ex::Fraction::new(1, 3).unwrap()
    );
    assert!(ex::gpd_mean_ratio(0_i32, 1_i32, 1_i32).is_err());
    assert!(ex::gev_cdf_ratio(0_i32, 0_i64, 1_u64, (0_i64, 0_i64)).is_err());
}

#[test]
fn an_integer_that_f64_cannot_hold_is_refused() {
    use ricemath_extreme::{ExactNumber, Fraction};

    let limit = 9_007_199_254_740_992_i64; // 2^53
    assert_eq!(limit.to_f64(), Some(9_007_199_254_740_992.0));
    assert_eq!(9_007_199_254_740_993_i64.to_f64(), None);
    assert_eq!(u64::MAX.to_f64(), None);
    assert_eq!(i32::MIN.to_f64(), Some(-2_147_483_648.0));
    assert_eq!(7_u32.to_f64(), Some(7.0));
    assert_eq!(
        (1, 3).to_f64(),
        Fraction::new(1, 3).and_then(Fraction::to_float)
    );
    assert_eq!((1, 0).to_f64(), None);
}

fn tool(root: &std::path::Path, args: &[&str]) -> (bool, String) {
    let path = root.join("tools/gen_number_forms.py");
    let run = std::process::Command::new("python3")
        .arg("-I")
        .arg(path)
        .args(args)
        .output()
        .unwrap();
    let text = [run.stdout, run.stderr].concat();
    (run.status.success(), String::from_utf8(text).unwrap())
}

#[test]
fn the_check_finds_a_new_function_and_an_open_cell() {
    use std::fs;
    use std::path::{Path, PathBuf};

    let here = Path::new(env!("CARGO_MANIFEST_DIR"));
    if !here.join("tools").is_dir() || !tool_present::tool_present("python3", "--version") {
        return;
    }
    let root = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("number-forms");
    let _ = fs::remove_dir_all(&root);
    for folder in ["src", "tools"] {
        fs::create_dir_all(root.join(folder)).unwrap();
    }
    let script = "tools/gen_number_forms.py";
    fs::copy(here.join(script), root.join(script)).unwrap();
    let source = root.join("src/a.rs");
    let one =
        "/// `half(1.0)`\npub fn half(x: f64) -> Result<f64, Error> {}\n\npub fn half_u() {}\n";
    fs::write(&source, one).unwrap();
    assert!(tool(&root, &["--write", "a"]).0);
    assert_eq!(
        tool(&root, &["--check"]),
        (
            true,
            "number forms: ok, 1 modules; without a list: none\n".into()
        )
    );

    let text = fs::read_to_string(&source).unwrap();
    fs::write(
        &source,
        format!("{text}\npub fn twice(x: f64) -> f64 {{}}\n"),
    )
    .unwrap();
    let (ok, message) = tool(&root, &["--check"]);
    assert!(
        !ok && message.contains("a.tsv: is old") && message.contains("twice"),
        "{message}"
    );
    assert!(tool(&root, &["--write", "a"]).0);
    let (ok, message) = tool(&root, &["--check"]);
    assert!(
        !ok && message.contains("twice: replace the `?`"),
        "{message}"
    );
    fs::remove_dir_all(&root).unwrap();
}

#[test]
fn remaining_sample_forms_have_implementations_or_specific_reasons() {
    // Given the nineteen requested functions, when their index is read, then none is left pending.
    let groups: &[(&str, &[&str])] = &[
        (
            "gpd_mle",
            &[
                "gpd_fit_mle",
                "gpd_profile_log_likelihood",
                "gpd_shape_profile_interval",
            ],
        ),
        (
            "likelihood",
            &[
                "gev_log_likelihood",
                "gpd_log_likelihood",
                "gev_r_largest_log_likelihood",
                "point_process_log_likelihood",
                "gev_score",
                "gev_observed_information",
                "gpd_score",
                "gpd_observed_information",
            ],
        ),
        ("pwm_fit", &["gpd_fit_pwm"]),
        (
            "return_level",
            &[
                "gev_return_level_variance",
                "gpd_return_level_variance",
                "gev_return_level_interval",
                "gpd_return_level_interval",
            ],
        ),
        (
            "threshold",
            &[
                "runs_extremal_index",
                "intervals_extremal_index",
                "mean_excess",
            ],
        ),
    ];
    let mut count = 0;
    for (module, names) in groups {
        let path = format!(
            "{}/docs/number-forms/{module}.tsv",
            env!("CARGO_MANIFEST_DIR")
        );
        let text = std::fs::read_to_string(path).unwrap();
        for name in *names {
            let row = text
                .lines()
                .find(|row| row.split('\t').next() == Some(*name))
                .unwrap();
            let cells: Vec<_> = row.split('\t').collect();
            let implemented = cells[3] == "yes";
            let reason = cells[8];
            assert!(
                implemented
                    || (reason.starts_with("uncertain: ")
                        && !reason.contains("to do")
                        && !reason.contains('?')),
                "{name}: {reason}"
            );
            count += 1;
        }
    }
    assert_eq!(count, 19);
}
