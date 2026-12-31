//! `tools/lint/check_fn_docs.py` fails on missing rustdoc sections, passes on the crate and is
//! in the gate.

mod tool_present;
use std::io;
use std::path::Path;
use std::process::{Command, Output};
use tool_present::tool_present;

const ROOT: &str = env!("CARGO_MANIFEST_DIR");

fn check(root: &Path) -> io::Result<Output> {
    Command::new("python3")
        .arg("-I")
        .arg(Path::new(ROOT).join("tools/lint/check_fn_docs.py"))
        .arg(root)
        .output()
}

/// Run the check on a scratch crate with one source file; return the exit state and the report.
fn check_source(case: &str, source: &str) -> io::Result<(bool, String)> {
    let root = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("fn_docs")
        .join(case);
    std::fs::create_dir_all(root.join("src/sub"))?;
    std::fs::write(root.join("src/sub/a.rs"), source)?;
    let out = check(&root)?;
    let report = String::from_utf8_lossy(&out.stdout).into_owned();
    Ok((out.status.success(), report))
}

const FULL: &str = "/// A.\n/// # Usage\n/// # Examples\n/// # See also\n";

#[test]
fn each_missing_section_is_reported_with_file_and_line() -> io::Result<()> {
    if !tool_present("python3", "--version") {
        return Ok(());
    }
    let (ok, report) = check_source("bare", "/// A.\npub fn bare() {}\n")?;
    assert!(!ok);
    assert_eq!(
        report,
        "src/sub/a.rs:2: bare: missing # Usage, # Examples, # See also\n"
    );
    Ok(())
}

#[test]
fn a_result_needs_errors_also_with_a_long_signature() -> io::Result<()> {
    if !tool_present("python3", "--version") {
        return Ok(());
    }
    let source = format!(
        "{FULL}#[expect(\n    unused,\n    reason = \"x\"\n)]\npub fn f<F: Fn(u8) -> u8>(\n    \
         g: F,\n) -> Result<[u8; 2], ()> {{}}\n"
    );
    let (ok, report) = check_source("result", &source)?;
    assert!(!ok);
    assert!(report.ends_with(": f: missing # Errors\n"), "{report}");
    let (ok, report) = check_source("errors", &format!("/// # Errors\n{source}"))?;
    assert!(ok, "{report}");
    Ok(())
}

#[test]
fn only_the_return_type_asks_for_errors() -> io::Result<()> {
    if !tool_present("python3", "--version") {
        return Ok(());
    }
    let source = format!("{FULL}pub const fn f(g: fn() -> Result<(), ()>) -> u8 {{}}\n");
    let (ok, report) = check_source("argument", &source)?;
    assert!(ok, "{report}");
    Ok(())
}

#[test]
fn a_heading_in_a_code_fence_or_of_another_item_does_not_count() -> io::Result<()> {
    if !tool_present("python3", "--version") {
        return Ok(());
    }
    let fenced = "/// ```\n/// # Usage\n/// ```\n/// # Examples\n/// # See also\npub fn f() {}\n";
    let (ok, report) = check_source("fence", fenced)?;
    assert!(!ok);
    assert!(report.ends_with(": f: missing # Usage\n"), "{report}");
    let other = format!("{FULL}struct S;\npub fn f() {{}}\n");
    let (ok, _) = check_source("other", &other)?;
    assert!(!ok);
    Ok(())
}

#[test]
fn a_tree_without_public_functions_fails() -> io::Result<()> {
    if !tool_present("python3", "--version") {
        return Ok(());
    }
    let (ok, _) = check_source("empty", "pub(crate) fn f() {}\n")?;
    assert!(!ok);
    Ok(())
}

#[test]
fn the_crate_passes() -> io::Result<()> {
    if !tool_present("python3", "--version") {
        return Ok(());
    }
    let out = check(Path::new(ROOT))?;
    let report = String::from_utf8_lossy(&out.stdout);
    assert!(out.status.success(), "{report}");
    Ok(())
}

#[test]
fn the_gate_runs_the_check_and_cargo_doc() -> io::Result<()> {
    let gate = std::fs::read_to_string(Path::new(ROOT).join("tools/gate.sh"))?;
    assert!(gate.contains("\npython3 -I tools/lint/check_fn_docs.py\n"));
    assert!(gate.contains("\nRUSTDOCFLAGS=\"-D warnings\" cargo doc --offline"));
    Ok(())
}

#[test]
fn generated_forms_inherit_docs_but_handwritten_suffixes_stay_checked() -> io::Result<()> {
    if !Path::new(ROOT).join("tools").is_dir() {
        eprintln!("SKIPPED: source tools absent from packaged crate");
        return Ok(());
    }
    if !tool_present("python3", "--version") {
        return Ok(());
    }
    let root = Path::new(env!("CARGO_TARGET_TMPDIR")).join("fn_docs/generated_forms");
    std::fs::create_dir_all(root.join("src/generated"))?;
    std::fs::write(
        root.join("src/generated/forms.rs"),
        "pub fn generated_ratio() {}\n",
    )?;
    std::fs::write(
        root.join("src/manual.rs"),
        "pub fn handwritten_ratio() {}\n",
    )?;
    let out = check(&root)?;
    let report = String::from_utf8_lossy(&out.stdout);
    assert!(!out.status.success());
    assert!(report.contains("handwritten_ratio: missing"), "{report}");
    assert!(!report.contains("generated_ratio"), "{report}");
    Ok(())
}
