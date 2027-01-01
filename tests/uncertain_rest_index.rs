//! Repository index coverage for the nineteen remaining sample uncertainty forms.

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
