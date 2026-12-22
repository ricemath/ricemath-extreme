//! Given the tracked tree, when it is listed, then it has no compiler output, built library,
//! scratch file, run log, or absolute home-directory path.
//! Given the ignore rules, when a new build writes those outputs, then git status is unchanged.
//! Hand-written sources and summaries stay visible to git.

use std::collections::HashSet;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

const ROOT: &str = env!("CARGO_MANIFEST_DIR");

const GENERATED_EXTENSIONS: &[&str] = &[
    ".o", ".obj", ".ali", ".a", ".so", ".dylib", ".dll", ".exe", ".lexch", ".bexch", ".stdout",
    ".stderr", ".log",
];

fn git(args: &[&str]) -> io::Result<Output> {
    Command::new("git").args(args).current_dir(ROOT).output()
}

fn git_success(args: &[&str]) -> io::Result<Vec<u8>> {
    let output = git(args)?;
    if output.status.success() {
        Ok(output.stdout)
    } else {
        Err(io::Error::other(format!("git {} failed", args.join(" "))))
    }
}

fn nul_paths(bytes: &[u8]) -> io::Result<Vec<String>> {
    let mut paths = Vec::new();
    for chunk in bytes.split(|byte| *byte == 0) {
        if chunk.is_empty() {
            continue;
        }
        let text = String::from_utf8(chunk.to_vec())
            .map_err(|err| io::Error::new(io::ErrorKind::InvalidData, err))?;
        paths.push(text);
    }
    Ok(paths)
}

fn listed(extra: &[&str]) -> io::Result<Vec<String>> {
    let mut args = vec!["ls-files", "-z"];
    args.extend_from_slice(extra);
    nul_paths(&git_success(&args)?)
}

/// Home-directory needles are built from parts so this source file does not contain one.
fn marker(left: &str, right: &str) -> Vec<u8> {
    let mut bytes = Vec::new();
    bytes.extend_from_slice(left.as_bytes());
    bytes.extend_from_slice(right.as_bytes());
    bytes
}

fn home_markers() -> Vec<Vec<u8>> {
    vec![marker("/ho", "me/"), marker("/Us", "ers/")]
}

fn contains_slice(haystack: &[u8], needle: &[u8]) -> bool {
    haystack
        .windows(needle.len())
        .any(|window| window == needle)
}

fn contains_home_dir(bytes: &[u8]) -> bool {
    home_markers()
        .iter()
        .any(|mark| contains_slice(bytes, mark))
}

fn file_name(path: &str) -> &str {
    path.rsplit('/').next().unwrap_or(path)
}

fn is_generated(path: &str) -> bool {
    if path.starts_with("ada/obj/") || path.starts_with(".scratch-gen/") {
        return true;
    }
    let name = file_name(path);
    if name.ends_with("_tmp.py") {
        return true;
    }
    GENERATED_EXTENSIONS.iter().any(|ext| name.ends_with(ext))
}

fn ignored(path: &str) -> io::Result<bool> {
    let output = git(&["check-ignore", "--no-index", "-q", "--", path])?;
    match output.status.code() {
        Some(0) => Ok(true),
        Some(1) => Ok(false),
        _ => Err(io::Error::other(format!("check-ignore failed for {path}"))),
    }
}

struct Cleanup {
    files: Vec<PathBuf>,
    dirs: Vec<PathBuf>,
}

impl Cleanup {
    fn arm(files: Vec<PathBuf>, dirs: Vec<PathBuf>) -> Self {
        Self { files, dirs }
    }
}

impl Drop for Cleanup {
    fn drop(&mut self) {
        for file in &self.files {
            drop(fs::remove_file(file));
        }
        for dir in &self.dirs {
            drop(fs::remove_dir(dir));
        }
    }
}

#[test]
fn given_tree_when_tracked_files_are_listed_then_no_build_scratch_log_or_home_path()
-> io::Result<()> {
    if let Err(error) = std::process::Command::new("git").arg("--version").output() {
        eprintln!("SKIP: git cannot start: {error}");
        return Ok(());
    }

    let markers = home_markers();
    assert!(markers.iter().all(|mark| mark.len() > 1));
    assert!(contains_home_dir(&marker("/ho", "me/")));
    assert!(!contains_home_dir(b"relative/src/lib.rs"));

    let tracked = listed(&[])?;
    let deleted: HashSet<String> = listed(&["-d"])?.into_iter().collect();
    for path in &tracked {
        if !is_generated(path) {
            continue;
        }
        let on_disk = Path::new(ROOT).join(path).is_file();
        assert!(
            !on_disk && deleted.contains(path),
            "{path} is generated output and is still present"
        );
    }

    for path in &tracked {
        if is_generated(path) {
            continue;
        }
        let full = Path::new(ROOT).join(path);
        if !full.is_file() {
            continue;
        }
        let bytes = fs::read(&full)?;
        assert!(
            !contains_home_dir(&bytes),
            "{path} holds an absolute home-directory path"
        );
    }
    Ok(())
}

#[test]
fn given_ignore_rules_when_a_new_build_writes_output_then_status_is_unchanged() -> io::Result<()> {
    if let Err(error) = std::process::Command::new("git").arg("--version").output() {
        eprintln!("SKIP: git cannot start: {error}");
        return Ok(());
    }

    let probes = [
        "ada/obj/new-compile.o",
        "ada/obj/lib/new-lib.a",
        "ada/obj/new-compile.stdout",
        "ada/obj/new-compile.stderr",
        "ada/obj/new-compile.lexch",
        "ada/obj/run.log",
        ".scratch-gen/note.py",
        "ada/session_tmp.py",
    ];
    for path in probes {
        assert!(ignored(path)?, "{path} should be ignored");
    }

    let before = git_success(&["status", "--porcelain=v1", "--untracked-files=all"])?;
    let root = Path::new(ROOT);
    let files: Vec<PathBuf> = probes.iter().map(|path| root.join(path)).collect();
    let dirs = vec![
        root.join(".scratch-gen"),
        root.join("ada/obj/lib"),
        root.join("ada/obj"),
    ];
    let _cleanup = Cleanup::arm(files.clone(), dirs);
    for file in &files {
        if let Some(parent) = file.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::write(file, b"probe\n")?;
    }
    let after = git_success(&["status", "--porcelain=v1", "--untracked-files=all"])?;
    assert_eq!(before, after);
    Ok(())
}

#[test]
fn given_sources_when_ignore_rules_are_applied_then_hand_written_files_stay_visible()
-> io::Result<()> {
    if let Err(error) = std::process::Command::new("git").arg("--version").output() {
        eprintln!("SKIP: git cannot start: {error}");
        return Ok(());
    }

    let kept = [
        "src/lib.rs",
        "ada/src/ricemath_extreme.adb",
        "ada/src/ricemath_extreme.ads",
        "README.md",
        "tests/fixtures/values.tsv",
        "src/generated/consts.rs",
        "matlab/src/mex_core.c",
        "docs/commit-msg.txt",
        "go/testdata/fixtures/values.tsv",
    ];
    for path in kept {
        assert!(!is_generated(path), "{path} is a source");
        assert!(!ignored(path)?, "{path} must stay visible");
        assert!(Path::new(ROOT).join(path).is_file(), "{path} missing");
    }
    Ok(())
}
