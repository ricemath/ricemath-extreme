//! Given the extended C functions, COBOL exposes their CALL forms and replay coverage.

use std::path::Path;

#[test]
fn extended_calls_have_public_forms_and_replay() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    if !root.join("cobol").is_dir() {
        eprintln!("COBOL sources absent from packaged crate: call documentation check skipped");
        return;
    }
    let names = [
        "gev_l_kurtosis",
        "gev_observed_information",
        "gev_r_largest_log_likelihood",
        "gev_return_level_gradient",
        "gev_return_level_interval",
        "gev_return_level_variance",
        "gev_return_period",
        "gev_score",
        "gpd_l_kurtosis",
        "gpd_observed_information",
        "gpd_profile_log_likelihood",
        "gpd_return_level_gradient",
        "gpd_return_level_interval",
        "gpd_return_level_variance",
        "gpd_return_period",
        "gpd_score",
        "gpd_shape_profile_interval",
        "hill_estimator",
        "intervals_extremal_index",
        "moment_estimator",
        "pickands_estimator",
        "point_process_log_likelihood",
        "runs_cluster_count",
        "runs_extremal_index",
        "version",
    ];
    let read = |path| std::fs::read_to_string(root.join(path)).unwrap();
    let page = read("cobol/README.md");
    let copy = read("cobol/copy/rmextra.cpy");
    let replay = read("cobol/test/dispatch.cob");
    let version = read("cobol/test/version.cob");
    let gaps = read("tools/language_gaps/cobol.txt");
    for name in names {
        let call = format!("CALL \"rm_extreme_{name}\"");
        assert!(page.contains(&format!("### `{name}`")), "{name}: section");
        assert!(page.contains(&call), "{name}: public call");
        assert!(copy.contains(&call), "{name}: copybook call");
        assert!(!gaps.lines().any(|line| line == name), "{name}: stale gap");
        let source = if name == "version" { &version } else { &replay };
        assert!(
            source.to_uppercase().contains(&call.to_uppercase()),
            "{name}: replay call"
        );
    }
}
