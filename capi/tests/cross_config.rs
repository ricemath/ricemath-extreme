//! Checks that the emulated job uses the cross settings that route s390x and
//! powerpc64le through the runner's QEMU handlers.
use std::path::Path;

const TARGETS: [&str; 5] = [
    "i686-unknown-linux-gnu",
    "armv7-unknown-linux-gnueabihf",
    "s390x-unknown-linux-gnu",
    "riscv64gc-unknown-linux-gnu",
    "powerpc64le-unknown-linux-gnu",
];
const NATIVE: [&str; 2] = ["s390x-unknown-linux-gnu", "powerpc64le-unknown-linux-gnu"];

fn read_repo(path: &str) -> std::io::Result<String> {
    std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join(path))
}

/// Returns the text of the table `[target.<name>]`, up to the next table header.
fn table_body<'a>(toml: &'a str, name: &str) -> Option<&'a str> {
    let header = format!("[target.{name}]");
    let start = toml.find(&header)? + header.len();
    let rest = &toml[start..];
    let end = rest.find("\n[").map(|i| i + 1).unwrap_or(rest.len());
    Some(&rest[..end])
}

fn has_native_runner(body: &str) -> bool {
    body.lines()
        .map(|l| l.split('#').next().unwrap_or("").trim())
        .any(|l| l == r#"runner = "native""#)
}

#[test]
fn cross_toml_has_a_table_per_target_and_native_runner_for_s390x_and_powerpc64le()
-> std::io::Result<()> {
    let toml = read_repo(".github/cross.toml")?;
    for target in TARGETS {
        assert!(
            table_body(&toml, target).is_some(),
            "missing table for {target}"
        );
    }
    for target in NATIVE {
        let body = table_body(&toml, target).expect("table present");
        assert!(has_native_runner(body), "{target} lost runner = \"native\"");
    }
    for target in TARGETS.iter().filter(|t| !NATIVE.contains(t)) {
        let body = table_body(&toml, target).expect("table present");
        assert!(
            !has_native_runner(body),
            "{target} must not set runner = \"native\""
        );
    }
    Ok(())
}

#[test]
fn emulated_job_sets_cross_config_before_cross_test() -> std::io::Result<()> {
    let wf = read_repo(".github/workflows/release-ci.yml")?;
    let job_start = wf.find("\n  emulated:").expect("emulated job present");
    let job = &wf[job_start..];
    let qemu = job
        .find("Install QEMU handlers and cross")
        .expect("QEMU step present");
    let config = job.find("CROSS_CONFIG=").expect("job sets CROSS_CONFIG");
    let cross = job
        .find("cross test --release")
        .expect("cross test step present");
    assert!(qemu < cross, "QEMU step must come before cross test");
    assert!(config < cross, "CROSS_CONFIG must be set before cross test");
    assert!(
        job.contains(".github/cross.toml"),
        "CROSS_CONFIG must name .github/cross.toml"
    );
    Ok(())
}
