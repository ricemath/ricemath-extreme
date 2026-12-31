//! Given language gap lists, check shrinking writes, strict errors, and independent merges.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

const HEADER: &str =
    "# Functions of the C header that this language does not have yet. Write them; add no line.\n";

struct Tree(PathBuf);

impl Drop for Tree {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap();
    }
}

fn tree(name: &str) -> Option<Tree> {
    let tool = Path::new(env!("CARGO_MANIFEST_DIR")).join("tools/check_language_functions.py");
    if !tool.is_file() {
        assert!(
            !Path::new(env!("CARGO_MANIFEST_DIR")).join(".git").exists(),
            "language checker missing in repository"
        );
        return None;
    }
    let root = std::env::temp_dir().join(format!("rm_language_gaps_{name}_{}", std::process::id()));
    fs::create_dir_all(root.join("tools")).unwrap();
    fs::copy(tool, root.join("tools/check_language_functions.py")).unwrap();
    let tree = Tree(root);
    put(
        &tree.0,
        "capi/include/extreme.h",
        "void rm_extreme_gev_pdf(void);\nvoid rm_extreme_gpd_pdf(void);\n",
    );
    put(&tree.0, "java/Functions.java", "");
    put(&tree.0, "csharp/Functions.cs", "");
    Some(tree)
}

fn put(root: &Path, path: &str, text: &str) {
    let path = root.join(path);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, text).unwrap();
}

fn run(root: &Path, args: &[&str]) -> (bool, String) {
    let out = Command::new("python3")
        .args(["-I", "tools/check_language_functions.py"])
        .args(args)
        .current_dir(root)
        .output()
        .unwrap();
    (
        out.status.success(),
        String::from_utf8_lossy(&[out.stdout, out.stderr].concat()).into_owned(),
    )
}

fn good(root: &Path, args: &[&str]) {
    let (ok, text) = run(root, args);
    assert!(ok, "{text}");
}

#[test]
fn same_function_has_independent_language_files() {
    // Given two languages missing the same functions, when initialized, then each has its own file.
    let Some(tree) = tree("split") else { return };
    good(&tree.0, &["--write"]);
    let expected = format!("{HEADER}gev_pdf\ngpd_pdf\n");
    for language in ["java", "csharp"] {
        assert_eq!(
            fs::read_to_string(tree.0.join(format!("tools/language_gaps/{language}.txt"))).unwrap(),
            expected
        );
    }
    assert!(!tree.0.join("tools/language_gaps.txt").exists());
    good(&tree.0, &[]);
}

#[test]
fn implemented_gap_is_reported_and_only_its_language_file_changes() {
    // Given a listed function now present, when writing, then only its language list shrinks.
    let Some(tree) = tree("shrink") else { return };
    good(&tree.0, &["--write"]);
    let other = tree.0.join("tools/language_gaps/csharp.txt");
    let bytes = fs::read(&other).unwrap();
    let modified = fs::metadata(&other).unwrap().modified().unwrap();
    put(&tree.0, "java/Functions.java", "gev_pdf");
    let (ok, text) = run(&tree.0, &[]);
    assert!(
        !ok && text.contains("java: gev_pdf is there: run --write"),
        "{text}"
    );
    good(&tree.0, &["--write"]);
    assert_eq!(
        fs::read_to_string(tree.0.join("tools/language_gaps/java.txt")).unwrap(),
        format!("{HEADER}gpd_pdf\n")
    );
    assert_eq!(fs::read(&other).unwrap(), bytes);
    assert_eq!(fs::metadata(&other).unwrap().modified().unwrap(), modified);
    put(&tree.0, "java/Functions.java", "gev_pdf gpd_pdf");
    good(&tree.0, &["--write"]);
    assert!(!tree.0.join("tools/language_gaps/java.txt").exists());
    assert_eq!(fs::read(&other).unwrap(), bytes);
    good(&tree.0, &["--write"]);
    assert!(!tree.0.join("tools/language_gaps/java.txt").exists());
}

#[test]
fn existing_lists_never_grow_or_reappear() {
    // Given an existing folder, when functions disappear or the header grows, then --write adds none.
    let Some(tree) = tree("grow") else { return };
    put(&tree.0, "java/Functions.java", "gev_pdf gpd_pdf");
    good(&tree.0, &["--write"]);
    let other = tree.0.join("tools/language_gaps/csharp.txt");
    let bytes = fs::read(&other).unwrap();
    put(&tree.0, "java/Functions.java", "");
    let (ok, text) = run(&tree.0, &["--write"]);
    assert!(!ok && text.contains("java: gev_pdf is absent"), "{text}");
    assert!(!tree.0.join("tools/language_gaps/java.txt").exists());
    put(
        &tree.0,
        "capi/include/extreme.h",
        "void rm_extreme_gev_pdf(void);\nvoid rm_extreme_gpd_pdf(void);\nvoid rm_extreme_new(void);\n",
    );
    let (ok, text) = run(&tree.0, &["--write"]);
    assert!(!ok && text.contains("csharp: new is absent"), "{text}");
    assert_eq!(fs::read(other).unwrap(), bytes);
}

#[test]
fn wrong_filename_and_legacy_list_are_errors() {
    // Given an invalid filename or the legacy list, when checking or writing, then reject it.
    let Some(tree) = tree("invalid") else { return };
    put(&tree.0, "tools/language_gaps/unknown.txt", "gev_pdf\n");
    for mode in [&[][..], &["--write"][..]] {
        let (ok, text) = run(&tree.0, mode);
        assert!(!ok && text.contains("unknown.txt"), "{text}");
    }
    fs::remove_file(tree.0.join("tools/language_gaps/unknown.txt")).unwrap();
    put(&tree.0, "tools/language_gaps.txt", "gev_pdf: java csharp\n");
    for mode in [&[][..], &["--write"][..]] {
        let (ok, text) = run(&tree.0, mode);
        assert!(!ok && text.contains("tools/language_gaps.txt"), "{text}");
        assert!(text.contains("git rm tools/language_gaps.txt"), "{text}");
        assert!(
            text.contains("python3 -I tools/check_language_functions.py --write"),
            "{text}"
        );
    }
}

#[test]
fn malformed_lists_and_unjustified_exceptions_are_errors() {
    // Given corrupt entries or weak exception reasons, when checking, then keep strict diagnostics.
    let Some(tree) = tree("strict") else { return };
    for content in [
        "gev_pdf: java\n",
        "gev_pdf\ngev_pdf\n",
        "gpd_pdf\ngev_pdf\n",
    ] {
        put(
            &tree.0,
            "tools/language_gaps/java.txt",
            &format!("{HEADER}{content}"),
        );
        let (ok, text) = run(&tree.0, &[]);
        assert!(!ok && text.contains("java.txt"), "{text}");
    }
    fs::remove_file(tree.0.join("tools/language_gaps/java.txt")).unwrap();
    put(
        &tree.0,
        "docs/language-coverage.md",
        "| java | gev_pdf | later |\n",
    );
    let (ok, text) = run(&tree.0, &[]);
    assert!(!ok && text.contains("this is no reason: later"), "{text}");
    put(&tree.0, "java/Functions.java", "gev_pdf");
    put(
        &tree.0,
        "docs/language-coverage.md",
        "| java | gev_pdf | ABI restriction |\n",
    );
    let (ok, text) = run(&tree.0, &[]);
    assert!(
        !ok && text.contains("the exception is not necessary"),
        "{text}"
    );
}

fn git(root: &Path, args: &[&str]) {
    let out = Command::new("git")
        .args([
            "-c",
            "user.name=Kevin J. Rice",
            "-c",
            "user.email=test@example.invalid",
        ])
        .args([
            "-c",
            "commit.gpgsign=false",
            "-c",
            "core.hooksPath=/dev/null",
        ])
        .args(args)
        .current_dir(root)
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "git {args:?}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn different_languages_finishing_same_function_merge_without_conflict() {
    // Given two branches, when each finishes the same function in its language, then Git merges both.
    if Command::new("git").arg("--version").output().is_err() {
        return;
    }
    let Some(tree) = tree("merge") else { return };
    good(&tree.0, &["--write"]);
    git(&tree.0, &["init", "-q"]);
    git(&tree.0, &["add", "."]);
    git(&tree.0, &["commit", "-qm", "initial lists"]);
    git(&tree.0, &["checkout", "-qb", "first"]);
    put(&tree.0, "java/Functions.java", "gev_pdf");
    good(&tree.0, &["--write"]);
    git(&tree.0, &["add", "."]);
    git(&tree.0, &["commit", "-qm", "finish Java function"]);
    git(&tree.0, &["checkout", "-qb", "second", "HEAD~1"]);
    put(&tree.0, "csharp/Functions.cs", "gev_pdf");
    good(&tree.0, &["--write"]);
    git(&tree.0, &["add", "."]);
    git(&tree.0, &["commit", "-qm", "finish C sharp function"]);
    git(&tree.0, &["merge", "--no-edit", "first"]);
    good(&tree.0, &[]);
    for language in ["java", "csharp"] {
        assert_eq!(
            fs::read_to_string(tree.0.join(format!("tools/language_gaps/{language}.txt"))).unwrap(),
            format!("{HEADER}gpd_pdf\n")
        );
    }
}
