//! Lint standard v1 accepts the repository and rejects configuration and suppression regressions.

use std::io::{self, Write};
use std::path::Path;
use std::process::{Command, Output, Stdio};

const ROOT: &str = env!("CARGO_MANIFEST_DIR");

fn checker(self_test: bool) -> io::Result<Output> {
    let mut command = Command::new("python3");
    command
        .arg("-I")
        .arg(Path::new(ROOT).join("tools/lint/check_lints.py"));
    if self_test {
        command.arg("--self-test");
    }
    command.output()
}

#[test]
fn given_repository_when_checked_then_configs_and_baselines_match() -> io::Result<()> {
    let output = checker(false)?;
    assert!(
        output.status.success(),
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(String::from_utf8_lossy(&output.stdout).starts_with("lint standard v1: ok, "));
    Ok(())
}

#[test]
fn given_valid_copy_when_mutated_then_lint_regressions_fail() -> io::Result<()> {
    let output = checker(true)?;
    assert!(
        output.status.success(),
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    Ok(())
}

fn scan(source: &str) -> io::Result<String> {
    let mut child = Command::new("python3")
        .args(["-I", "-c"])
        .arg(
            "import runpy, sys; m = runpy.run_path(sys.argv[1]); faults = []; \
             count = m['rust_exceptions'](sys.stdin.read(), 'src/probe.rs', faults); \
             print(count); [print(fault) for fault in faults]",
        )
        .arg(Path::new(ROOT).join("tools/lint/check_lints.py"))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()?;
    child.stdin.take().unwrap().write_all(source.as_bytes())?;
    let output = child.wait_with_output()?;
    assert!(output.status.success(), "{:?}", output.stderr);
    Ok(String::from_utf8_lossy(&output.stdout).into_owned())
}

#[test]
fn given_lint_attributes_when_scanned_then_count_lints_and_require_reasons() -> io::Result<()> {
    assert_eq!(
        scan("#![expect(dead_code, clippy::unwrap_used, reason = \"helper()\")]" )?,
        "2\n"
    );
    assert_eq!(
        scan("#[cfg_attr(test, expect(dead_code, reason = \"test\"))]")?,
        "1\n"
    );
    assert!(scan("#[cfg_attr(test, allow(dead_code))]")?.contains("allow attribute is forbidden"));
    assert!(scan("#[expect(dead_code)]")?.contains("expect attribute needs a reason string"));
    Ok(())
}

#[test]
fn given_attribute_strings_when_scanned_then_only_lint_syntax_counts() -> io::Result<()> {
    for source in [
        "#[doc = \"allow(dead_code) and expect(dead_code)\"]",
        "#[doc = r#\"allow(dead_code) and expect(dead_code)\"#]",
        "// #[allow(dead_code)]\nconst TEXT: &str = \"#[expect(dead_code)]\";",
        "#[cfg_attr(feature = \"allow(foo)\", derive(Debug))]",
    ] {
        assert_eq!(scan(source)?, "0\n", "{source}");
    }
    assert_eq!(
        scan("#[expect(dead_code, reason = \"allow(foo), expect(bar)\")]")?,
        "1\n"
    );
    Ok(())
}

#[test]
fn given_gate_when_inspected_then_every_required_lint_step_is_wired() -> io::Result<()> {
    let gate = std::fs::read_to_string(Path::new(ROOT).join("tools/gate.sh"))?;
    for step in [
        "lint standard v1",
        "C lint v1",
        "JavaScript lint v1",
        "Python lint v1",
        "shell lint v1",
    ] {
        assert!(gate.contains(&format!("step \"{step}\"")), "{step}");
    }
    assert!(gate.contains("\npython3 -I tools/lint/check_lints.py\n"));
    assert!(gate.contains("\npython3 -I tools/lint/check_lints.py --self-test\n"));
    Ok(())
}
