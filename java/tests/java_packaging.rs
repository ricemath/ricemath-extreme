//! Maven workflow guardrails and the offline jar replay stay wired into the project gate.

use std::path::Path;
use std::{fs, io};

const ROOT: &str = env!("CARGO_MANIFEST_DIR");

#[test]
fn given_maven_workflow_when_inspected_then_only_version_tags_can_publish() -> io::Result<()> {
    let root = Path::new(ROOT);
    if !root.join(".github/workflows").is_dir() {
        return Ok(()); // The crate archive has no release workflows.
    }
    let workflow = fs::read_to_string(root.join(".github/workflows/maven.yml"))?;
    let (_, publish) = workflow.split_once("\n  publish:\n").unwrap();
    assert!(publish.contains(
        "    if: github.event_name == 'push' && startsWith(github.ref, 'refs/tags/v')\n"
    ));
    assert!(publish.contains("    environment: maven-central\n"));
    assert!(publish.contains("    needs: replay\n"));
    assert!(workflow.contains("    tags: ['v*']\n"));
    assert!(workflow.contains("  workflow_dispatch:\n"));
    assert!(publish.contains("already on Maven Central; nothing to publish."));
    assert!(publish.contains("publishing secret $variable is not set"));
    for line in workflow.lines().filter(|line| line.contains("uses:")) {
        let (_, action) = line.split_once("uses: ").unwrap();
        let (name, revision) = action.split_once('@').unwrap();
        assert!(!name.starts_with("ricemath/"));
        assert!(!name.contains("/.github/workflows/"));
        let (commit, _) = revision.split_once(" # ").unwrap();
        assert_eq!(commit.len(), 40);
        assert!(commit.bytes().all(|byte| byte.is_ascii_hexdigit()));
    }
    Ok(())
}

#[test]
fn given_c_release_matrix_when_packaged_then_each_runner_builds_and_replays_the_jar()
-> io::Result<()> {
    let root = Path::new(ROOT);
    if !root.join(".github/workflows").is_dir() {
        return Ok(());
    }
    let c_release = fs::read_to_string(root.join(".github/workflows/c-release.yml"))?;
    let maven = fs::read_to_string(root.join(".github/workflows/maven.yml"))?;
    for target in c_release
        .lines()
        .filter_map(|line| line.trim().strip_prefix("- target: "))
    {
        assert_eq!(maven.matches(&format!("- target: {target}\n")).count(), 2);
    }
    assert!(maven.contains("name: java-jars"));
    assert!(maven.contains("com.ricemath.extreme.BindingTest replay/fixture_results.tsv jar"));
    assert!(maven.contains("com.ricemath.extreme.PackagingTest missing"));
    assert!(maven.contains("com.ricemath.extreme.PackagingTest cleanup"));
    assert!(maven.contains("unset RICEMATH_EXTREME_LIB JAVA_TOOL_OPTIONS"));
    Ok(())
}

#[test]
fn given_gate_when_run_then_it_checks_pom_and_replays_an_offline_bundled_jar() -> io::Result<()> {
    let root = Path::new(ROOT);
    if !root.join("tools/gate.sh").is_file() {
        return Ok(());
    }
    let gate = fs::read_to_string(root.join("tools/gate.sh"))?;
    assert!(gate.contains("require_tool jar"));
    assert!(gate.contains("jar --create --file target/java/ricemath-extreme.jar"));
    assert!(gate.contains("java -cp target/java/classes com.ricemath.extreme.PackagingTest"));
    assert!(
        gate.contains("com.ricemath.extreme.BindingTest target/python/fixture_results.tsv jar")
    );
    assert!(gate.contains("com.ricemath.extreme.PackagingTest missing"));
    assert!(gate.contains("com.ricemath.extreme.PackagingTest cleanup"));
    assert!(gate.contains("env -u RICEMATH_EXTREME_LIB -u JAVA_TOOL_OPTIONS"));
    Ok(())
}
