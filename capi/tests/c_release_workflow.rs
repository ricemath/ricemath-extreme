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

fn read_repo(path: &str) -> String {
    std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join(path))
        .unwrap_or_else(|error| panic!("cannot read {path}: {error}"))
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
fn workflow_builds_five_archives_and_releases_only_tag_pushes() {
    // Given the workflow, when checked, then all targets, pinned actions, checksums and tag-only releases exist.
    let workflow = read_repo(".github/workflows/c-release.yml");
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
}

#[test]
fn workflow_check_rejects_manual_releases_and_removed_pins() {
    // Given unsafe edits, when checked, then manual tag dispatch and removed SHA pins are rejected.
    let workflow = read_repo(".github/workflows/c-release.yml");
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
}

#[test]
fn page_documents_archives_and_checksum_verification() {
    // Given the C page, when read, then archive names, all targets and checksum instructions are present.
    let page = read_repo("docs/c-api.md");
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
}
