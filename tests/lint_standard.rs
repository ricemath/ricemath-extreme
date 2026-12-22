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
    if let Err(error) = std::process::Command::new("python3").arg("--version").output() {
        eprintln!("SKIP: python3 cannot start: {error}");
        return Ok(());
    }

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
    if let Err(error) = std::process::Command::new("python3").arg("--version").output() {
        eprintln!("SKIP: python3 cannot start: {error}");
        return Ok(());
    }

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
    python_scan(
        source,
        "import runpy, sys; m = runpy.run_path(sys.argv[1]); faults = []; \
         count = m['rust_exceptions'](sys.stdin.read(), 'src/probe.rs', faults); \
         print(count); [print(fault) for fault in faults]",
    )
}

fn python_scan(source: &str, script: &str) -> io::Result<String> {
    let mut child = Command::new("python3")
        .args(["-I", "-c"])
        .arg(script)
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
fn given_simd_policy_when_formatted_then_only_the_guarded_exception_passes() -> io::Result<()> {
    if let Err(error) = std::process::Command::new("python3").arg("--version").output() {
        eprintln!("SKIP: python3 cannot start: {error}");
        return Ok(());
    }

    let source = std::fs::read_to_string(Path::new(ROOT).join("src/lib.rs"))?;
    let script = "import pathlib, runpy, sys, tempfile; m = runpy.run_path(sys.argv[1]); \
                  directory = tempfile.TemporaryDirectory(); root = pathlib.Path(directory.name); \
                  (root / 'src').mkdir(); (root / 'src/lib.rs').write_text(sys.stdin.read()); \
                  print('\\n'.join(m['check_unsafe'](root)))";
    assert_eq!(python_scan(&source, script)?, "\n");
    let compact = source.replace(
        "#[cfg_attr(\n    any(target_arch = \"x86_64\", target_arch = \"aarch64\"),\n    expect(\n        unsafe_code,\n        reason = \"SIMD kernels: std::arch intrinsics, scalar kernels are the reference\"\n    )\n)]",
        "#[cfg_attr(any(target_arch = \"x86_64\", target_arch = \"aarch64\"), expect(unsafe_code, reason = \"SIMD kernels: std::arch intrinsics, scalar kernels are the reference\"))]",
    );
    assert_eq!(python_scan(&compact, script)?, "\n");
    for invalid in [
        source.replace("target_arch = \"x86_64\"", "target_arch = \"x86\""),
        source.replace("scalar kernels are the reference", "different reason"),
        source.replace("mod simd;", "mod other;"),
        source.replace("#[cfg(feature = \"simd\")]\n", ""),
    ] {
        assert!(python_scan(&invalid, script)?.contains("needs cfg(feature) and expect"));
    }
    Ok(())
}

#[test]
fn given_lint_attributes_when_scanned_then_count_lints_and_require_reasons() -> io::Result<()> {
    if let Err(error) = std::process::Command::new("python3").arg("--version").output() {
        eprintln!("SKIP: python3 cannot start: {error}");
        return Ok(());
    }

    assert_eq!(
        scan("#![expect(dead_code, clippy::unwrap_used, reason = \"helper()\")]")?,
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
    if let Err(error) = std::process::Command::new("python3").arg("--version").output() {
        eprintln!("SKIP: python3 cannot start: {error}");
        return Ok(());
    }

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
    assert!(gate.contains("cargo test --offline --locked $J --features simd\n"));
    assert!(gate.contains(
        "cargo test --offline --locked $J --no-default-features --features simd --test batch\n"
    ));
    Ok(())
}
