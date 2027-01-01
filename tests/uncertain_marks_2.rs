//! The functions of task EXTREME-UNCERTAIN-REST-2 have no `uncertain: to do` mark.
#![cfg(test)]

use std::path::PathBuf;

const FUNCTIONS: [(&str, &str); 6] = [
    ("gev_mle", "gev_fit_mle"),
    ("pwm_fit", "gev_fit_pwm"),
    ("sample", "sample_l_moments"),
    ("threshold", "hill_estimator"),
    ("threshold", "moment_estimator"),
    ("threshold", "pickands_estimator"),
];

#[test]
fn no_function_of_the_task_is_marked_to_do() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let dir = root.join("docs").join("number-forms");
    if !dir.is_dir() {
        eprintln!("docs/number-forms is absent: nothing to check");
        return;
    }
    for (module, name) in FUNCTIONS {
        let text = std::fs::read_to_string(dir.join(format!("{module}.tsv"))).unwrap();
        let mut lines = text.lines();
        let header: Vec<&str> = lines.next().unwrap().split('\t').collect();
        let col = header.iter().position(|c| *c == "reason").unwrap();
        let line = lines
            .find(|l| l.split('\t').next() == Some(name))
            .unwrap_or_else(|| panic!("{module}::{name} has no line"));
        let reason = line.split('\t').nth(col).unwrap_or("");
        assert!(
            !reason.contains("to do"),
            "{module}::{name} is still `to do`"
        );
    }
}
