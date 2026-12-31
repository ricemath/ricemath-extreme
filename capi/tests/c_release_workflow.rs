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
    let actions: Vec<_> = workflow
        .lines()
        .filter_map(|line| line.trim().trim_start_matches("- ").strip_prefix("uses: "))
        .collect();
    actions.len() >= 4
        && actions.iter().all(|action| {
            let Some((_, revision)) = action.split_once('@') else {
                return false;
            };
            let pin = revision.split_whitespace().next().unwrap_or_default();
            pin.len() == 40 && pin.bytes().all(|byte| byte.is_ascii_hexdigit())
        })
}

fn tag_push_release(workflow: &str) -> bool {
    let Some((build, release)) = workflow.split_once("\n  release:\n") else {
        return false;
    };
    let conditions: Vec<_> = release
        .lines()
        .filter(|line| line.starts_with("    if:"))
        .collect();
    conditions == [RELEASE_IF]
        && release.contains("    needs: build\n")
        && release.contains("      contents: write\n")
        && !build.contains("gh release")
}

#[test]
fn workflow_builds_ten_archives_and_releases_only_tag_pushes() -> std::io::Result<()> {
    // Given the workflow, when checked, then all targets, pinned actions, checksums and tag-only releases exist.
    let workflow = read_repo(".github/workflows/c-release.yml")?;
    assert!(workflow.contains("    tags: ['v*', 'c-v*']\n"));
    assert!(workflow.contains("  workflow_dispatch:\n"));
    assert!(workflow.contains("permissions:\n  contents: read\n"));
    assert!(workflow.contains("      fail-fast: false\n"));
    assert!(pinned_actions(&workflow));
    assert!(tag_push_release(&workflow));
    for target in TARGETS {
        assert!(workflow.contains(&format!("target: {target}\n")));
    }
    for required in [
        "cargo build --offline --locked --release --target",
        "-p \"$LIB_CAPI_PACKAGE\"",
        "capi/include/\"$LIB_HEADER\"",
        "LICENSE-MIT LICENSE-APACHE NOTICE",
        "${LIB_CAPI_FILE}.dll.lib",
        "${LIB_CAPI_FILE}.${{ matrix.static }}",
        "sha256sum *.tar.gz *.zip > SHA256SUMS.txt",
        "sha256sum -c SHA256SUMS.txt",
        "gh release view",
        "gh release create",
        "gh release upload",
        "--clobber",
        "secrets.GITHUB_TOKEN",
        "capi/Cargo.toml",
    ] {
        assert!(workflow.contains(required), "missing {required}");
    }
    Ok(())
}

#[test]
fn matrix_has_ten_entries_with_levels_and_no_fma() -> std::io::Result<()> {
    let workflow = read_repo(".github/workflows/c-release.yml")?;
    assert!(workflow.contains("target: aarch64-pc-windows-msvc\n            os: windows-11-arm\n"));
    // Given the matrix, when counted, then 6 baseline and 4 level entries exist.
    let matrix = workflow
        .split_once("        include:\n")
        .unwrap()
        .1
        .split_once("    runs-on:")
        .unwrap()
        .0;
    assert_eq!(matrix.matches("- target: ").count(), 10);
    assert_eq!(matrix.matches("level: baseline\n").count(), 6);
    for target in ["x86_64-unknown-linux-gnu", "x86_64-pc-windows-msvc"] {
        for level in ["x86-64-v3", "x86-64-v4"] {
            let entry = matrix
                .split("- target: ")
                .any(|e| e.starts_with(target) && e.contains(&format!("level: {level}\n")));
            assert!(entry, "missing {target} {level}");
        }
    }
    assert_eq!(matrix.matches("level: x86-64-v").count(), 4);
    assert!(workflow.contains("echo \"RUSTFLAGS=-C target-cpu=$LEVEL -C target-feature=-fma\""));
    assert!(!workflow.contains("target-cpu=native"));
    assert!(workflow.contains("test \"${#archives[@]}\" -eq 10"));
    assert!(workflow.contains("name: c-archive-${{ matrix.target }}-${{ matrix.level }}"));
    assert!(workflow.contains("-arch=$arch -host_arch=$arch"));
    assert!(workflow.contains("Microsoft.VisualStudio.Component.VC.Tools.ARM64"));
    assert!(workflow.contains("built and not run"));
    assert!(workflow.contains("test_replay.py"));
    assert!(workflow.contains("RICEMATH_EXTREME_BACKEND=ctypes"));
    Ok(())
}

#[test]
fn workflow_check_rejects_manual_releases_and_removed_pins() -> std::io::Result<()> {
    // Given unsafe edits, when checked, then manual tag dispatch and removed SHA pins are rejected.
    let workflow = read_repo(".github/workflows/c-release.yml")?;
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
    assert!(!pinned_actions(
        &workflow.replace("3d3c42e5aac5ba805825da76410c181273ba90b1", "v7")
    ));
    Ok(())
}

#[test]
fn cpu_program_checks_the_level_features() -> std::io::Result<()> {
    let cpu = read_repo("tests/c-archives/cpu.rs")?;
    for feature in ["avx512vl", "avx512bw", "movbe", "lzcnt", "f16c", "bmi2"] {
        assert!(
            cpu.contains(&format!("has!(\"{feature}\")")),
            "cpu.rs lacks {feature}"
        );
    }
    Ok(())
}

#[test]
fn page_has_archive_table_with_normal_archive_first() -> std::io::Result<()> {
    // Given docs/c-api.md, when read, then the archive table lists the normal archive before the level archives.
    let page = read_repo("docs/c-api.md")?;
    let normal = page
        .find("| `x86_64-unknown-linux-gnu` |")
        .expect("normal row");
    let v3 = page.find("-x86-64-v3").expect("v3 row");
    assert!(normal < v3);
    assert!(page.contains("aarch64-pc-windows-msvc"));
    assert!(page.contains("/lib64/ld-linux-x86-64.so.2 --help"));
    assert!(page.contains("all ten archives"));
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

#[test]
fn archive_packer_is_repeatable_for_tar_and_zip() -> Result<(), Box<dyn core::error::Error>> {
    if let Err(error) = std::process::Command::new("python3")
        .arg("--version")
        .output()
    {
        assert!(
            std::env::var("RICEMATH_REPO_TESTS").as_deref() != Ok("1"),
            "MISSING TOOL: python3: {error}"
        );
        eprintln!("SKIP: python3 cannot start: {error}");
        return Ok(());
    }

    // Given staged files, when packed twice, then tar.gz and zip bytes are stable.
    let workflow = read_repo(".github/workflows/c-release.yml")?;
    let script = workflow
        .split_once("          python - <<'PY'\n")
        .and_then(|(_, tail)| tail.split_once("\n          PY"))
        .map(|(script, _)| script.trim_start().replace("\n          ", "\n"))
        .ok_or("missing archive packer")?;
    let root = Path::new(env!("CARGO_TARGET_TMPDIR")).join("c-release-packing");
    std::fs::create_dir_all(root.join("dist"))?;
    for file in ["include/ricemath_extreme.h", "lib/library", "NOTICE"] {
        let path = root.join("package").join(file);
        std::fs::create_dir_all(path.parent().ok_or("parent directory")?)?;
        std::fs::write(path, file)?;
    }
    for (os, suffix) in [("Linux", "tar.gz"), ("Windows", "zip")] {
        let run = || {
            std::process::Command::new("python3")
                .args(["-c", &script])
                .env("PACKAGE", "package")
                .env("SOURCE_DATE_EPOCH", "1700000000")
                .env("RUNNER_OS", os)
                .current_dir(&root)
                .output()
        };
        assert!(run()?.status.success());
        let archive = root.join(format!("dist/package.{suffix}"));
        let first = std::fs::read(&archive)?;
        assert!(run()?.status.success());
        assert_eq!(first, std::fs::read(archive)?);
    }
    Ok(())
}

#[test]
fn platform_workflows_use_local_templates_and_library_replay() -> std::io::Result<()> {
    // Given the platform files, when inspected, then local jobs use this library and current runners.
    for name in ["release-ci.yml", "wheels.yml", "c-release.yml"] {
        let workflow = read_repo(&format!(".github/workflows/{name}"))?;
        assert!(pinned_actions(&workflow));
        assert!(!workflow.contains("ricemath-roots"));
        assert!(!workflow.contains("macos-13"));
        assert!(!workflow.contains("macos-14"));
        assert!(!workflow.contains("-march=native"));
        assert!(!workflow.contains("target-cpu=native"));
        for line in workflow.lines().filter(|line| line.contains("uses:")) {
            assert!(!line.contains("/.github/workflows/"));
        }
        assert!(workflow.contains("GIT_CONFIG_VALUE_1: lf"));
    }
    let release = read_repo(".github/workflows/release-ci.yml")?;
    for job in ["native", "musl", "emulated"] {
        assert!(release.contains(&format!("\n  {job}:\n")));
    }
    let wheels = read_repo(".github/workflows/wheels.yml")?;
    for required in [
        "test_replay.py",
        "test_import_switch.py",
        "fixture_results.tsv",
        "RICEMATH_EXTREME_BACKEND",
        "LIB_PYTHON_PACKAGE: pyrmathextreme",
    ] {
        assert!(wheels.contains(required), "missing {required}");
    }
    assert!(!wheels.contains("--features catalog"));
    assert!(!wheels.contains("wheel_replay.py"));
    Ok(())
}

/// The text of one job: from its header line to the next job header or the end.
fn job_text<'a>(workflow: &'a str, job: &str) -> &'a str {
    let start = workflow.find(&format!("\n  {job}:\n")).unwrap_or(0);
    let rest = &workflow[start + 1..];
    let end = rest
        .match_indices("\n  ")
        .find(|(at, _)| {
            let line = &rest[at + 3..];
            !line.starts_with(' ') && line.split('\n').next().is_some_and(|l| l.ends_with(':'))
        })
        .map_or(rest.len(), |(at, _)| at);
    &rest[..end]
}

#[test]
fn every_platform_job_tests_the_unpacked_package() -> std::io::Result<()> {
    let release = read_repo(".github/workflows/release-ci.yml")?;
    for job in ["native", "musl", "emulated"] {
        let text = job_text(&release, job);
        assert!(
            text.contains("cargo package --no-verify --allow-dirty --locked"),
            "{job}"
        );
        assert!(text.contains("tar -xzf"), "{job}");
        assert!(text.contains("package-test"), "{job}");
        assert!(text.contains("-*.crate"), "{job}");
    }
    for job in ["native", "musl"] {
        let text = job_text(&release, job);
        assert!(text.contains("expected exactly one .crate file"), "{job}");
    }
    assert!(job_text(&release, "native").contains("cygpath -u"));
    assert!(job_text(&release, "emulated").contains("cross test --release --target"));
    Ok(())
}

fn with_optional_header(text: &str) -> String {
    text.replace(
        "  LIB_HEADER: ricemath_extreme.h\n",
        "  LIB_HEADER: ricemath_extreme.h\n  LIB_UNCERTAIN_HEADER: ricemath_extreme_uncertain.h\n",
    )
    .replace(
        "cp capi/include/\"$LIB_HEADER\" \"$package/include/\"",
        "cp capi/include/\"$LIB_HEADER\" capi/include/\"$LIB_UNCERTAIN_HEADER\" \"$package/include/\"",
    )
    .replace(
        "            grep -q \"include/$LIB_HEADER\" listing.txt\n",
        "            grep -q \"include/$LIB_HEADER\" listing.txt\n            grep -q \"include/$LIB_UNCERTAIN_HEADER\" listing.txt\n",
    )
}

#[test]
fn copied_templates_preserve_platform_jobs_and_wheel_matrix() -> std::io::Result<()> {
    // Given the pinned sources, when adapted, then only library names change in platform and C jobs.
    for name in ["release-ci.yml", "c-release.yml"] {
        let source = read_repo(&format!("docs/sources/ci-template/{name}"))?;
        let expected = source
            .replace("ricemath-roots", "ricemath-extreme")
            .replace("ricemath_roots", "ricemath_extreme")
            .replace("pyrmathroots", "pyrmathextreme")
            .replace("catalog_results", "fixture_results");
        // The optional measured header ships beside the plain header: three documented additions.
        let expected = if name == "c-release.yml" {
            with_optional_header(&expected)
        } else {
            expected
        };
        let actual = read_repo(&format!(".github/workflows/{name}"))?;
        if name == "c-release.yml" {
            // The levels and Windows on ARM64 change the jobs; the header up to `jobs:` has two added names.
            let head = |text: &str| {
                text.split_once("\njobs:\n")
                    .map(|(head, _)| head.to_owned())
            };
            let actual_head = head(&actual).map(|h| {
                h.replace("  LIB_WASM_PACKAGE: ricemath-extreme-wasm\n  LIB_REPLAY_EXAMPLE: fixture_results\n", "")
            });
            assert_eq!(actual_head, head(&expected));
        } else {
            assert_eq!(actual, expected);
        }
    }
    let source = read_repo("docs/sources/ci-template/wheels.yml")?;
    let wheels = read_repo(".github/workflows/wheels.yml")?;
    let matrix = |text: &str| {
        text.split_once("      matrix:\n")
            .and_then(|(_, tail)| tail.split_once("    steps:\n"))
            .map(|(matrix, _)| matrix.to_owned())
    };
    assert!(matrix(&source).is_some());
    assert_eq!(matrix(&source), matrix(&wheels));
    Ok(())
}

#[test]
fn every_workflow_uses_current_runners_and_pinned_actions() -> std::io::Result<()> {
    // Given every workflow, when checked, then all action pins and runner names meet the platform rules.
    let directory = Path::new(env!("CARGO_MANIFEST_DIR")).join("../.github/workflows");
    for entry in std::fs::read_dir(directory)? {
        let path = entry?.path();
        if path.extension().is_none_or(|extension| extension != "yml") {
            continue;
        }
        let workflow = std::fs::read_to_string(path)?;
        for forbidden in ["macos-13", "macos-14", "-march=native", "target-cpu=native"] {
            assert!(!workflow.contains(forbidden), "found {forbidden}");
        }
        for action in workflow
            .lines()
            .filter_map(|line| line.trim().trim_start_matches("- ").strip_prefix("uses: "))
        {
            assert!(!action.contains("/.github/workflows/"));
            let pin = action
                .split_once('@')
                .map(|(_, tail)| tail.split_whitespace().next().unwrap_or_default());
            assert!(pin.is_some_and(|pin| {
                pin.len() == 40 && pin.bytes().all(|byte| byte.is_ascii_hexdigit())
            }));
        }
    }
    Ok(())
}
