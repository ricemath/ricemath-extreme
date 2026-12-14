//! Checks the C archive workflow and rejects unsafe release and action-pin edits.
use std::path::Path;

const RELEASE_IF: &str = "    if: github.event_name == 'push' && (startsWith(github.ref, 'refs/tags/v') || startsWith(github.ref, 'refs/tags/c-v'))";
const TARGETS: [&str; 5] = [
    "x86_64-unknown-linux-gnu",
    "aarch64-unknown-linux-gnu",
    "x86_64-apple-darwin",
    "aarch64-apple-darwin",
    "x86_64-pc-windows-msvc",
];

fn read_repo(path: &str) -> std::io::Result<String> {
    std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join(path))
}

fn pinned_actions(workflow: &str) -> bool {
    let mut count = 0;
    for line in workflow.lines() {
        let line = line.trim().trim_start_matches("- ");
        if let Some(action) = line.strip_prefix("uses: ") {
            count += 1;
            let Some((_, revision)) = action.split_once('@') else {
                return false;
            };
            let pin = revision.split_whitespace().next().unwrap_or_default();
            if pin.len() != 40 || !pin.bytes().all(|byte| byte.is_ascii_hexdigit()) {
                return false;
            }
        }
    }
    count >= 4
}

fn tag_push_release(workflow: &str) -> bool {
    let Some((_, release)) = workflow.split_once("\n  release:\n") else {
        return false;
    };
    let conditions: Vec<_> = release
        .lines()
        .filter(|line| line.trim_start().starts_with("if:"))
        .collect();
    conditions == [RELEASE_IF]
        && release.contains("    needs: build\n")
        && release.contains("      contents: write\n")
        && !workflow
            .split("\n  release:\n")
            .next()
            .unwrap_or_default()
            .contains("gh release")
}

#[test]
fn workflow_builds_five_archives_and_releases_only_tag_pushes() -> std::io::Result<()> {
    // Given the workflow, when checked, then all targets, pinned actions, checksums and tag-only releases exist.
    let workflow = read_repo(".github/workflows/c-release.yml")?;
    assert!(workflow.contains("    tags: ['v*', 'c-v*']\n"));
    assert!(workflow.contains("  workflow_dispatch:\n"));
    assert!(workflow.contains("permissions:\n  contents: read\n"));
    assert!(workflow.contains("      fail-fast: false\n"));
    assert!(pinned_actions(&workflow));
    assert!(tag_push_release(&workflow));
    for target in TARGETS {
        assert!(
            workflow.contains(&format!("target: {target}\n")),
            "missing {target}"
        );
    }
    for required in [
        "cargo build --offline --locked --release --target",
        "-p ricemath-extreme-capi -j 2",
        "capi/include/ricemath_extreme.h",
        "LICENSE-MIT LICENSE-APACHE NOTICE",
        "ricemath_extreme_capi.dll.lib",
        "ricemath_extreme_capi.lib",
        "sha256sum *.tar.gz *.zip > SHA256SUMS.txt",
        "sha256sum -c SHA256SUMS.txt",
        "gh release view",
        "gh release create",
        "gh release upload",
        "--clobber",
        "secrets.GITHUB_TOKEN",
        "capi/Cargo.toml",
        "Cargo.toml",
    ] {
        assert!(workflow.contains(required), "missing {required}");
    }
    Ok(())
}

#[test]
fn workflow_check_rejects_manual_releases_and_removed_pins() -> std::io::Result<()> {
    // Given unsafe edits, when checked, then manual tag dispatch and removed SHA pins are rejected.
    let workflow = read_repo(".github/workflows/c-release.yml")?;
    assert!(tag_push_release(&workflow));
    for replacement in [
        "    if: startsWith(github.ref, 'refs/tags/v')",
        "    if: github.event_name == 'workflow_dispatch'",
        "    if: github.event_name == 'push' || github.event_name == 'workflow_dispatch'",
        "",
    ] {
        assert!(!tag_push_release(
            &workflow.replace(RELEASE_IF, replacement)
        ));
    }
    assert!(pinned_actions(&workflow));
    assert!(!pinned_actions(
        &workflow.replace("3d3c42e5aac5ba805825da76410c181273ba90b1", "v7")
    ));
    Ok(())
}

#[test]
fn page_documents_archives_and_checksum_verification() -> std::io::Result<()> {
    // Given the C page, when read, then archive names, all targets and checksum instructions are present.
    let page = read_repo("docs/c-api.md")?;
    for required in [
        "## Prebuilt archives",
        "https://github.com/ricemath/ricemath-extreme/releases",
        "ricemath-extreme-capi-<version>-<target>",
        "sha256sum -c SHA256SUMS.txt",
        ".zip",
        ".tar.gz",
    ]
    .into_iter()
    .chain(TARGETS)
    {
        assert!(page.contains(required), "missing {required}");
    }
    Ok(())
}

/// Extracts one literal shell step, without a YAML dependency.
fn shell_step(workflow: &str, name: &str) -> Result<String, Box<dyn core::error::Error>> {
    let (_, step) = workflow
        .split_once(&format!("      - name: {name}\n"))
        .ok_or("missing step")?;
    let (_, script) = step
        .split_once("        run: |\n")
        .ok_or("missing script")?;
    Ok(script
        .lines()
        .take_while(|line| line.is_empty() || line.starts_with("          "))
        .map(|line| line.strip_prefix("          ").unwrap_or(line))
        .collect::<Vec<_>>()
        .join("\n"))
}

#[test]
fn release_script_checks_tag_versions_and_complete_archive_set()
-> Result<(), Box<dyn core::error::Error>> {
    // Given five archives, when validation runs, then both tag forms pass and mismatches or missing archives fail.
    let workflow = read_repo(".github/workflows/c-release.yml")?;
    let script = shell_step(&workflow, "Check versions, archive names and checksums")?;
    let root = Path::new(env!("CARGO_TARGET_TMPDIR")).join("c-release-validation");
    std::fs::create_dir_all(root.join("capi"))?;
    std::fs::create_dir_all(root.join("dist"))?;
    for manifest in ["Cargo.toml", "capi/Cargo.toml"] {
        std::fs::write(root.join(manifest), read_repo(manifest)?)?;
    }
    let manifest = read_repo("capi/Cargo.toml")?;
    let version = manifest
        .lines()
        .find_map(|line| {
            line.strip_prefix("version = \"")
                .and_then(|value| value.strip_suffix('"'))
        })
        .ok_or("missing version")?;
    for (index, target) in TARGETS.iter().enumerate() {
        let suffix = if index == 4 { "zip" } else { "tar.gz" };
        std::fs::write(
            root.join(format!(
                "dist/ricemath-extreme-capi-{version}-{target}.{suffix}"
            )),
            b"archive check input",
        )?;
    }
    let run = |tag: &str| {
        std::process::Command::new("bash")
            .args(["-euo", "pipefail", "-c", &script])
            .env("TAG_NAME", tag)
            .current_dir(&root)
            .output()
    };
    // The checksum file is an output, not an input archive. Repeated validation uses a fresh dist listing.
    for prefix in ["v", "c-v"] {
        let sums = root.join("dist/SHA256SUMS.txt");
        if sums.exists() {
            std::fs::remove_file(sums)?;
        }
        let result = run(&format!("{prefix}{version}"))?;
        assert!(
            result.status.success(),
            "{}",
            String::from_utf8_lossy(&result.stderr)
        );
        let sums = std::fs::read_to_string(root.join("dist/SHA256SUMS.txt"))?;
        assert_eq!(sums.lines().count(), 5);
    }
    assert!(!run("v-wrong-version")?.status.success());
    std::fs::remove_file(root.join("dist/SHA256SUMS.txt"))?;
    let missing = root.join(format!(
        "dist/ricemath-extreme-capi-{version}-{}.tar.gz",
        TARGETS[0]
    ));
    std::fs::remove_file(missing)?;
    assert!(!run(&format!("v{version}"))?.status.success());
    Ok(())
}

#[test]
fn archive_packer_is_repeatable_for_tar_and_zip() -> Result<(), Box<dyn core::error::Error>> {
    // Given staged files, when packed twice, then tar.gz and zip bytes are stable and contents round trip.
    let workflow = read_repo(".github/workflows/c-release.yml")?;
    let script = shell_step(&workflow, "Pack with stable order, timestamps and metadata")?;
    let root = Path::new(env!("CARGO_TARGET_TMPDIR")).join("c-release-packing");
    std::fs::create_dir_all(root.join("dist"))?;
    for file in ["include/ricemath_extreme.h", "lib/library", "NOTICE"] {
        let path = root.join("package").join(file);
        std::fs::create_dir_all(path.parent().ok_or("parent directory")?)?;
        std::fs::write(path, file)?;
    }
    for (os, suffix) in [("Linux", "tar.gz"), ("Windows", "zip")] {
        let run = || {
            std::process::Command::new("bash")
                .args(["-euo", "pipefail", "-c", &script])
                .env("ARCHIVE_ROOT", "package")
                .env("SOURCE_DATE_EPOCH", "1700000000")
                .env("RUNNER_OS", os)
                .current_dir(&root)
                .output()
        };
        let result = run()?;
        assert!(
            result.status.success(),
            "{}",
            String::from_utf8_lossy(&result.stderr)
        );
        let archive = root.join(format!("dist/package.{suffix}"));
        let first = std::fs::read(&archive)?;
        assert!(run()?.status.success());
        assert_eq!(first, std::fs::read(archive)?);
    }
    let check = std::process::Command::new("python3").args(["-c", r"
import tarfile
import zipfile
expected = ['package/NOTICE', 'package/include/ricemath_extreme.h', 'package/lib/library']
with tarfile.open('dist/package.tar.gz') as tar, zipfile.ZipFile('dist/package.zip') as zip:
    assert tar.getnames() == zip.namelist() == expected
    for name in expected:
        assert tar.extractfile(name).read() == zip.read(name) == name.removeprefix('package/').encode()
"]).current_dir(root).output()?;
    assert!(
        check.status.success(),
        "{}",
        String::from_utf8_lossy(&check.stderr)
    );
    Ok(())
}
