//! Test of `tools/lint.sh` with a temporary git repository, two language folders and false linters.
//! No real linter is needed. In the unpacked crate file the script is absent: the test then passes.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

fn run(dir: &Path, program: &str, args: &[&str], path: Option<&str>) -> Output {
    let mut cmd = Command::new(program);
    cmd.args(args).current_dir(dir);
    if let Some(p) = path {
        cmd.env("PATH", p);
    }
    cmd.output().expect("start of a command")
}

fn git(dir: &Path, args: &[&str]) {
    let mut full = vec!["-c", "user.name=t", "-c", "user.email=t@example.invalid"];
    full.extend_from_slice(args);
    let out = run(dir, "git", &full, None);
    assert!(
        out.status.success(),
        "git {args:?}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

fn write(path: &Path, text: &str) {
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, text).unwrap();
}

/// A temporary repository with the script, the folders `go` and `perl`, and a bin folder of false linters.
fn setup(script: &Path) -> (PathBuf, String) {
    let root = std::env::temp_dir().join(format!("lint_script_{}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    let repo = root.join("repo");
    write(
        &repo.join("tools/lint.sh"),
        &fs::read_to_string(script).unwrap(),
    );
    write(&repo.join("go/a.go"), "package a\n");
    write(&repo.join("perl/lib/A.pm"), "package A;\n1;\n");
    let bin = root.join("bin");
    // Each false linter fails when the file named FINDING exists in the repository folder.
    for tool in ["go", "gofmt", "golangci-lint", "perlcritic", "podchecker"] {
        let body = if tool == "gofmt" {
            "exit 0\n"
        } else {
            "test ! -e \"$FINDING_DIR/FINDING\"\n"
        };
        write(&bin.join(tool), &format!("#!/bin/sh\n{body}"));
        let made = run(
            &root,
            "chmod",
            &["+x", bin.join(tool).to_str().unwrap()],
            None,
        );
        assert!(made.status.success());
    }
    git(&repo, &["init", "-q"]);
    git(&repo, &["add", "-A"]);
    git(&repo, &["commit", "-q", "-m", "start"]);
    git(&repo, &["update-ref", "refs/remotes/origin/main", "HEAD"]);
    let system = std::env::var("PATH").unwrap_or_default();
    (repo, format!("{}:{system}", bin.display()))
}

fn lint(repo: &Path, path: &str, args: &[&str]) -> Output {
    let mut cmd = Command::new("sh");
    cmd.arg("tools/lint.sh")
        .args(args)
        .current_dir(repo)
        .env("PATH", path);
    cmd.env("FINDING_DIR", repo);
    cmd.output().expect("start of the script")
}

#[test]
fn lint_script_selects_languages_and_reports_findings() {
    let manifest = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let script = manifest.join("tools/lint.sh");
    if !manifest.join("tools").is_dir() {
        println!("no tools/ folder (unpacked crate file): test skipped");
        return;
    }
    assert!(script.is_file(), "tools/lint.sh is missing");
    let (repo, path) = setup(&script);

    // Given a clean branch, then no language is named.
    let clean = lint(&repo, &path, &[]);
    let text = String::from_utf8_lossy(&clean.stdout).to_string();
    assert!(clean.status.success(), "clean: {text}");
    assert!(!text.contains("lint:"), "clean: {text}");

    // Given a new file that is not in git, then only its language is linted.
    write(&repo.join("perl/lib/New.pm"), "package New;\n1;\n");
    let one = lint(&repo, &path, &[]);
    let text = String::from_utf8_lossy(&one.stdout).to_string();
    assert!(one.status.success(), "one: {text}");
    assert!(text.contains("lint: perl is done"), "one: {text}");
    assert!(!text.contains("lint: go"), "one: {text}");

    // Given a finding, then the script exits 1 and names the language.
    write(&repo.join("FINDING"), "");
    let bad = lint(&repo, &path, &[]);
    let text = String::from_utf8_lossy(&bad.stdout).to_string();
    assert_eq!(bad.status.code(), Some(1), "bad: {text}");
    assert!(text.contains("lint: perl has findings"), "bad: {text}");
    let _ = fs::remove_dir_all(repo.parent().unwrap());
}
