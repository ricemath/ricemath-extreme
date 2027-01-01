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

#[test]
fn given_function_pages_when_plain_words_checked_then_no_faults() -> io::Result<()> {
    let out = Command::new("python3")
        .args(["-I", "tools/check_plain_words.py"])
        .current_dir(ROOT)
        .output()?;
    assert!(
        out.status.success(),
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(String::from_utf8_lossy(&out.stdout).contains("check_plain_words: ok,"));
    Ok(())
}

#[test]
fn given_part_one_when_read_then_each_function_has_short_plain_text() -> io::Result<()> {
    let text = std::fs::read_to_string(Path::new(ROOT).join("docs/pages/plain-words/part-1.md"))?;
    let expected = [
        "gpd_profile_log_likelihood",
        "gpd_shape_profile_interval",
        "gev_r_largest_log_likelihood",
        "point_process_log_likelihood",
        "gev_score",
        "gev_observed_information",
        "gpd_score",
        "gpd_observed_information",
        "gev_l_kurtosis",
        "gpd_l_kurtosis",
        "gev_return_level_gradient",
        "gev_return_level_variance",
        "gpd_return_level_gradient",
        "gpd_return_level_variance",
        "gev_return_period",
        "gpd_return_period",
        "gev_return_level_interval",
        "gpd_return_level_interval",
        "runs_cluster_count",
        "runs_extremal_index",
        "intervals_extremal_index",
        "hill_estimator",
        "moment_estimator",
        "pickands_estimator",
    ];
    let mut names = std::collections::BTreeSet::new();
    let mut paragraphs = std::collections::BTreeSet::new();
    for section in text.split("\n### ").skip(1) {
        let (name, body) = section
            .split_once('\n')
            .ok_or_else(|| io::Error::other("no body"))?;
        assert!(names.insert(name), "repeated section: {name}");
        let paragraph = body
            .trim()
            .strip_prefix("**In plain words:** ")
            .ok_or_else(|| io::Error::other("missing plain words label"))?;
        assert!(!paragraph.contains('\n'), "multiple paragraphs: {name}");
        assert!(
            paragraph.split_whitespace().count() <= 45,
            "too long: {name}"
        );
        assert!(
            (1..=3).contains(&paragraph.matches('.').count()),
            "sentences: {name}"
        );
        assert!(
            [
                "Tells ",
                "Gives ",
                "Finds ",
                "Counts ",
                "Answers ",
                "Estimates "
            ]
            .iter()
            .any(|verb| paragraph.starts_with(verb)),
            "opening verb: {name}"
        );
        assert!(paragraph.contains(". Use it "), "missing use: {name}");
        assert!(
            paragraph
                .chars()
                .all(|c| c.is_ascii_alphabetic() || " ,.;".contains(c)),
            "number or symbol: {name}"
        );
        assert!(paragraphs.insert(paragraph), "repeated text: {name}");
    }
    for name in expected {
        assert!(names.contains(name), "missing section: {name}");
    }
    Ok(())
}

#[test]
fn given_plain_words_gate_step_when_sourced_then_checker_passes() -> io::Result<()> {
    let gate = std::fs::read_to_string(Path::new(ROOT).join("tools/gate.sh"))?;
    assert!(gate.contains("for part in tools/gate.d/[0-9][0-9]-*.sh; do"));
    assert!(gate.contains("(. \"./$part\")"));
    let out = Command::new("bash")
        .args(["-euc", "step() { :; }; . tools/gate.d/96-plain-words.sh"])
        .current_dir(ROOT)
        .output()?;
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(String::from_utf8_lossy(&out.stdout).contains("check_plain_words: ok,"));
    Ok(())
}
