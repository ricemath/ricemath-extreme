//! `tools/bibliography.py --check` fails, with the name and what to write, on each broken rule of the
//! register, passes on a good sample and on the crate. Each case builds a small sample in a new folder.

mod tool_present;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::process::Command;
use tool_present::tool_present;

const ROOT: &str = env!("CARGO_MANIFEST_DIR");

const WORKS: &str = "[w1]\nkind = \"paper\"\nauthors = [\"A, B.\"]\ntitle = \"T\"\nyear = 2000\nchecked = \"no\"\n\n[w2]\nkind = \"book\"\nauthors = [\"C, D.\"]\ntitle = \"U\"\nyear = 2001\nchecked = \"no\"\n";
const FUNCS: &str = "[\"f\"]\nkind = \"definition\"\nmethod = \"docs/methods/a.md#f\"\n\n[\"g\"]\nkind = \"published\"\nmethod = \"docs/methods/a.md#g\"\nrefs = [{ work = \"w1\", locator = \"missing\", read = \"none\", role = \"formula\" }]\n";
const METHODS: &str =
    "# Methods of a\n\n## f\n\nDefinition: f is one.\n\n## g\n\nSource: none read.\n";

fn sample(name: &str) -> io::Result<PathBuf> {
    let root = Path::new(ROOT)
        .join("target")
        .join("bibliography-tests")
        .join(name);
    if root.exists() {
        fs::remove_dir_all(&root)?;
    }
    for d in [
        "src",
        "docs/bibliography",
        "docs/methods",
        "docs/pages",
        "spec",
    ] {
        fs::create_dir_all(root.join(d))?;
    }
    fs::write(
        root.join("src/a.rs"),
        "/// F.\npub fn f() {}\n/// G.\npub fn g() {}\n",
    )?;
    fs::write(root.join("docs/bibliography/works.toml"), WORKS)?;
    fs::write(root.join("docs/bibliography/functions.toml"), FUNCS)?;
    fs::write(root.join("docs/bibliography/modules.txt"), "src/a.rs\n")?;
    fs::write(root.join("docs/bibliography/first-gaps.txt"), "g\n")?;
    fs::write(
        root.join("docs/missing-citations.txt"),
        "g\tno source read\n",
    )?;
    fs::write(root.join("docs/methods/a.md"), METHODS)?;
    Ok(root)
}

fn run(root: &Path, mode: &str) -> io::Result<(bool, String)> {
    let out = Command::new("python3")
        .args(["-I", "tools/bibliography.py", mode, "--root"])
        .arg(root)
        .current_dir(ROOT)
        .output()?;
    let text = format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    Ok((out.status.success(), text))
}

/// Builds a sample, writes the generated files, applies `edit`, then checks.
fn failing(name: &str, edit: impl FnOnce(&Path) -> io::Result<()>) -> io::Result<String> {
    let root = sample(name)?;
    assert!(run(&root, "--write")?.0);
    edit(&root)?;
    let (ok, text) = run(&root, "--check")?;
    assert!(!ok, "{name} must fail: {text}");
    Ok(text)
}

fn edit(root: &Path, rel: &str, from: &str, to: &str) -> io::Result<()> {
    let p = root.join(rel);
    let t = fs::read_to_string(&p)?;
    assert!(t.contains(from), "{rel} has no {from}");
    fs::write(p, t.replace(from, to))
}

#[test]
fn a_good_sample_passes() -> io::Result<()> {
    if !tool_present("python3", "--version") {
        return Ok(());
    }
    let root = sample("good")?;
    assert!(run(&root, "--write")?.0);
    let (ok, text) = run(&root, "--check")?;
    assert!(ok, "{text}");
    Ok(())
}

#[test]
fn a_new_public_function_with_no_entry_fails_and_is_named() -> io::Result<()> {
    if !tool_present("python3", "--version") {
        return Ok(());
    }
    let t = failing("no-entry", |r| {
        let p = r.join("src/a.rs");
        let s = fs::read_to_string(&p)?;
        fs::write(p, format!("{s}pub fn newfn() {{}}\n"))
    })?;
    assert!(t.contains("newfn: no entry"), "{t}");
    Ok(())
}

#[test]
fn a_gap_name_that_is_not_in_first_gaps_fails() -> io::Result<()> {
    if !tool_present("python3", "--version") {
        return Ok(());
    }
    let t = failing("gap-new", |r| {
        edit(r, "docs/bibliography/first-gaps.txt", "g\n", "other\n")
    })?;
    assert!(
        t.contains("g: gap name is not in docs/bibliography/first-gaps.txt"),
        "{t}"
    );
    Ok(())
}

#[test]
fn an_incomplete_function_must_be_in_the_gap_list() -> io::Result<()> {
    if !tool_present("python3", "--version") {
        return Ok(());
    }
    let t = failing("no-gap", |r| {
        edit(r, "docs/missing-citations.txt", "g\tno source read\n", "")
    })?;
    assert!(t.contains("g: not complete; add"), "{t}");
    Ok(())
}

#[test]
fn a_complete_function_in_the_gap_list_fails() -> io::Result<()> {
    if !tool_present("python3", "--version") {
        return Ok(());
    }
    let t = failing("complete-gap", |r| {
        edit(r, "docs/missing-citations.txt", "g\t", "f\tx\ng\t")?;
        edit(r, "docs/bibliography/first-gaps.txt", "g\n", "g\nf\n")
    })?;
    assert!(
        t.contains("f: complete but in docs/missing-citations.txt"),
        "{t}"
    );
    Ok(())
}

#[test]
fn a_name_that_does_not_exist_in_src_fails() -> io::Result<()> {
    if !tool_present("python3", "--version") {
        return Ok(());
    }
    let t = failing("ghost", |r| {
        edit(r, "docs/missing-citations.txt", "g\t", "ghost\tx\ng\t")
    })?;
    assert!(t.contains("ghost: does not exist in src/"), "{t}");
    Ok(())
}

#[test]
fn a_ref_that_names_no_work_fails() -> io::Result<()> {
    if !tool_present("python3", "--version") {
        return Ok(());
    }
    let t = failing("no-work", |r| {
        edit(
            r,
            "docs/bibliography/functions.toml",
            "work = \"w1\"",
            "work = \"zz\"",
        )
    })?;
    assert!(t.contains("g: ref names no work 'zz'"), "{t}");
    Ok(())
}

#[test]
fn a_via_ref_without_via_and_a_missing_heading_fail() -> io::Result<()> {
    if !tool_present("python3", "--version") {
        return Ok(());
    }
    let t = failing("via", |r| {
        edit(
            r,
            "docs/bibliography/functions.toml",
            "read = \"none\"",
            "read = \"via\"",
        )
    })?;
    assert!(t.contains("g: read = via needs `via`"), "{t}");
    let t = failing("heading", |r| {
        edit(r, "docs/methods/a.md", "## g", "## other")
    })?;
    assert!(
        t.contains("g: heading 'g' is missing in docs/methods/a.md"),
        "{t}"
    );
    Ok(())
}

#[test]
fn a_direct_ref_without_a_locator_fails() -> io::Result<()> {
    if !tool_present("python3", "--version") {
        return Ok(());
    }
    let t = failing("locator", |r| {
        edit(
            r,
            "docs/bibliography/functions.toml",
            "read = \"none\"",
            "read = \"direct\"",
        )
    })?;
    assert!(t.contains("g: a direct or via ref needs a locator"), "{t}");
    Ok(())
}

#[test]
fn a_direct_ref_with_a_locator_makes_the_function_complete() -> io::Result<()> {
    if !tool_present("python3", "--version") {
        return Ok(());
    }
    let t = failing("done", |r| {
        edit(
            r,
            "docs/bibliography/functions.toml",
            "locator = \"missing\", read = \"none\"",
            "locator = \"p. 1\", read = \"direct\"",
        )
    })?;
    assert!(
        t.contains("g: complete but in docs/missing-citations.txt"),
        "{t}"
    );
    Ok(())
}

#[test]
fn a_written_file_that_differs_fails() -> io::Result<()> {
    if !tool_present("python3", "--version") {
        return Ok(());
    }
    let t = failing("differs", |r| {
        edit(r, "src/a.rs", "/// # References", "/// # Old")
    })?;
    assert!(
        t.contains("src/a.rs: differs from what --write gives"),
        "{t}"
    );
    Ok(())
}

#[test]
fn a_stale_made_file_is_written_and_not_compared() -> io::Result<()> {
    if !tool_present("python3", "--version") {
        return Ok(());
    }
    let root = sample("made")?;
    assert!(run(&root, "--write")?.0);
    fs::write(root.join("docs/bibliography/works.bib"), "stale\n")?;
    fs::remove_file(root.join("docs/pages/bibliography.md"))?;
    let (ok, text) = run(&root, "--check")?;
    assert!(ok, "{text}");
    let bib = fs::read_to_string(root.join("docs/bibliography/works.bib"))?;
    assert!(bib != "stale\n" && root.join("docs/pages/bibliography.md").is_file());
    Ok(())
}

#[test]
fn a_spec_citation_may_not_say_more_than_the_register() -> io::Result<()> {
    if !tool_present("python3", "--version") {
        return Ok(());
    }
    let t = failing("spec", |r| {
        fs::write(
            r.join("spec/a.yaml"),
            "citations:\n  - source: \"A, B. (2000)\"\n    work: w1\n    locator: \"p. 1\"\n    read: direct\n",
        )
    })?;
    assert!(
        t.contains("a.yaml: read 'direct' for w1 is more than the register says"),
        "{t}"
    );
    Ok(())
}

#[test]
fn the_crate_register_passes() -> io::Result<()> {
    if !tool_present("python3", "--version") {
        return Ok(());
    }
    let (ok, text) = run(Path::new(ROOT), "--check")?;
    assert!(ok, "{text}");
    Ok(())
}
