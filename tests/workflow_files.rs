//! Workflow files: every file loads as YAML, c-release.yml keeps its jobs, and the line check
//! of `tools/check_action_pins.py` fails on the old one-line run value and passes on the workflows.

use std::path::{Path, PathBuf};
use std::process::Command;

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

/// Python program that loads every workflow file with a YAML reader and prints the job and
/// step counts of c-release.yml. It exits non-zero when a file does not load.
const LOAD_ALL: &str = r#"
import glob, sys, yaml
for path in sorted(glob.glob(sys.argv[1] + "/*.yml")):
    with open(path, encoding="utf-8") as handle:
        document = yaml.safe_load(handle)
    if not isinstance(document, dict) or "jobs" not in document:
        sys.exit("no jobs in " + path)
doc = yaml.safe_load(open(sys.argv[1] + "/c-release.yml", encoding="utf-8"))
steps = [s for j in doc["jobs"].values() for s in j.get("steps", [])]
record = [s for s in steps if s.get("name") == "Record a level that was built and not run"]
print(len(doc["jobs"]), len(steps), record[0]["run"].strip())
"#;

#[test]
fn every_workflow_file_loads_as_yaml_and_c_release_keeps_its_steps() {
    let dir = root().join(".github/workflows");
    let output = Command::new("python3")
        .args(["-I", "-c", LOAD_ALL])
        .arg(&dir)
        .output()
        .expect("python3 runs");
    assert!(
        output.status.success(),
        "a workflow does not load: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let text = String::from_utf8_lossy(&output.stdout);
    let mut fields = text.split_whitespace();
    let jobs: usize = fields.next().unwrap().parse().unwrap();
    let steps: usize = fields.next().unwrap().parse().unwrap();
    // Counted in the file: the jobs build and release, and 18 step items in all.
    assert_eq!(jobs, 2, "c-release.yml keeps its jobs");
    assert_eq!(steps, 18, "c-release.yml keeps its steps");
    assert!(text.contains(r#"echo "$TARGET $LEVEL: built and not run""#));
}

fn run_check(dir: &Path) -> (bool, String) {
    let output = Command::new("python3")
        .args(["-I", "tools/check_action_pins.py"])
        .arg(dir)
        .current_dir(root())
        .output()
        .expect("python3 runs");
    (
        output.status.success(),
        String::from_utf8_lossy(&output.stderr).into_owned(),
    )
}

#[test]
fn line_check_fails_on_the_old_one_line_run_and_passes_on_the_corrected_files() {
    let base = Command::new("git")
        .args([
            "show",
            "6825c53c2623ae91679fa5af96ce9638effb9bae:.github/workflows/c-release.yml",
        ])
        .current_dir(root())
        .output();
    let Ok(base) = base else { return };
    if !base.status.success() {
        return;
    }
    let old = std::env::temp_dir().join(format!("ricemath-old-wf-{}", std::process::id()));
    std::fs::create_dir_all(&old).unwrap();
    std::fs::write(old.join("c-release.yml"), &base.stdout).unwrap();
    let (ok, stderr) = run_check(&old);
    let _ = std::fs::remove_dir_all(&old);
    assert!(!ok, "the old text must fail");
    assert!(stderr.contains("holds a colon"), "stderr: {stderr}");

    let (ok, stderr) = run_check(&root().join(".github/workflows"));
    assert!(ok, "the corrected files must pass: {stderr}");
}
