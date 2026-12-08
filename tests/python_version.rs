//! The gate check that holds the Python package at the version of the crate.

use std::io;
use std::path::{Path, PathBuf};
use std::process::Command;

const ROOT: &str = env!("CARGO_MANIFEST_DIR");

/// Run the `check_python_version` function of `tools/gate.sh` on two files.
fn check(cargo: &Path, pyproject: &Path) -> io::Result<bool> {
    let gate = std::fs::read_to_string(Path::new(ROOT).join("tools/gate.sh"))?;
    let function = gate
        .find("\ncheck_python_version() {\n")
        .and_then(|at| gate.get(at..))
        .and_then(|text| text.find("\n}\n").and_then(|end| text.get(..end + 3)))
        .ok_or_else(|| io::Error::other("no check_python_version"))?;
    let script = format!("set -euo pipefail\n{function}check_python_version \"$1\" \"$2\"");
    let status = Command::new("bash")
        .args(["-c", &script, "check"])
        .args([cargo, pyproject])
        .status()?;
    Ok(status.success())
}

/// Write a file with one line under a table header to the temporary directory of the tests.
fn manifest(name: &str, line: &str) -> io::Result<PathBuf> {
    let path = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    std::fs::write(&path, format!("[project]\n{line}\n"))?;
    Ok(path)
}

#[test]
fn given_different_versions_when_the_gate_check_runs_then_it_fails() -> io::Result<()> {
    let cargo = manifest("differ-Cargo.toml", "version = \"0.1.1\"")?;
    let same = manifest("differ-same.toml", "version = \"0.1.1\"")?;
    assert!(check(&cargo, &same)?);
    for (name, line) in [
        ("differ-old.toml", "version = \"0.2.0\""),
        ("differ-longer.toml", "version = \"0.1.10\""),
        ("differ-none.toml", "name = \"x\""),
    ] {
        assert!(!check(&cargo, &manifest(name, line)?)?, "{line}");
    }
    Ok(())
}

#[test]
fn given_the_tree_when_the_gate_check_runs_then_it_passes() -> io::Result<()> {
    let root = Path::new(ROOT);
    let cargo = root.join("Cargo.toml");
    assert!(check(&cargo, &root.join("python/pyproject.toml"))?);
    Ok(())
}

#[test]
fn given_the_gate_when_inspected_then_it_calls_the_check() -> io::Result<()> {
    let gate = std::fs::read_to_string(Path::new(ROOT).join("tools/gate.sh"))?;
    assert!(gate.contains(
        "\ncheck_python_version Cargo.toml python/pyproject.toml || fail \"the Python package"
    ));
    Ok(())
}
