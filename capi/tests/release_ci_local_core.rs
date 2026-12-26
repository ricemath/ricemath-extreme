//! Checks that the three release-ci jobs package and test the crate with the local copy of
//! ricemath-core, and that the gate package step does the same.
#![cfg(test)]
use std::path::Path;

const PATCH: &str = "patch.crates-io.ricemath-core.path=";
const LOCAL_COPY: &str = "vendor/generated/num-core";
const JOBS: [&str; 3] = ["native", "musl", "emulated"];

fn read_repo(path: &str) -> std::io::Result<String> {
    std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join(path))
}

/// Returns the text of the top-level job `key`, up to the next job header.
fn job_body<'a>(workflow: &'a str, key: &str) -> Option<&'a str> {
    let header = format!("\n  {key}:");
    let start = workflow.find(&header)? + 1;
    let rest = &workflow[start + 1..];
    let end = rest
        .match_indices("\n  ")
        .find(|(i, _)| {
            rest[i + 3..]
                .chars()
                .next()
                .is_some_and(|c| c.is_ascii_alphabetic())
        })
        .map_or(rest.len(), |(i, _)| i);
    Some(&workflow[start..start + 1 + end])
}

#[test]
fn each_release_ci_job_packages_and_tests_with_the_local_core() -> std::io::Result<()> {
    // Given the release-ci workflow, when the three jobs are read, then each one
    // passes the local ricemath-core patch to cargo package and to its test command,
    // and copies the local folder into the unpacked crate.
    let wf = read_repo(".github/workflows/release-ci.yml")?;
    for key in JOBS {
        let job = job_body(&wf, key).unwrap_or_else(|| panic!("job {key} present"));
        assert!(
            job.matches(PATCH).count() >= 2,
            "job {key} needs the patch on the package step and the test step"
        );
        assert!(job.contains(LOCAL_COPY), "job {key} must name {LOCAL_COPY}");
        assert!(
            job.contains("cp -R"),
            "job {key} must copy {LOCAL_COPY} into the unpacked crate"
        );
        assert!(
            job.contains("0.1.3"),
            "job {key} must say the option goes away with ricemath-core 0.1.3"
        );
    }
    Ok(())
}

#[test]
fn gate_package_step_uses_the_local_core_patch() -> std::io::Result<()> {
    // Given the gate, when its package step is read, then the package and the unpacked test
    // both use the local ricemath-core patch.
    let gate = read_repo("tools/gate.sh")?;
    assert!(gate.contains(&format!("LOCAL_CORE_PATCH = '{PATCH}\"{LOCAL_COPY}\"'")));
    assert!(gate.contains("\"--config\", LOCAL_CORE_PATCH"));
    assert!(gate.contains("shutil.copytree"));
    Ok(())
}
