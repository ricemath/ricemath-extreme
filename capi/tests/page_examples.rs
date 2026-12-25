//! Runs each C example of docs/c-api.md and compares its output with the block after it.
use core::error::Error;
use std::path::{Path, PathBuf};
use std::process::Command;

#[allow(dead_code)]
mod tool_present;
use tool_present::tool_present;

const PAGE: &str = include_str!("../../docs/c-api.md");

type Res<T> = Result<T, Box<dyn Error>>;

/// Returns the (program, expected output) pairs that follow a `c-example` marker.
fn examples() -> Res<Vec<(String, String)>> {
    let mut found = Vec::new();
    for chunk in PAGE.split("<!-- c-example -->\n").skip(1) {
        let (program, rest) = chunk
            .strip_prefix("```c\n")
            .and_then(|r| r.split_once("\n```\n"))
            .ok_or("a c block after the marker")?;
        let (output, _) = rest
            .split_once("Output:\n\n```text\n")
            .and_then(|(_, r)| r.split_once("\n```"))
            .ok_or("an output block after the program")?;
        found.push((program.to_owned(), output.to_owned()));
    }
    Ok(found)
}

#[cfg(all(unix, not(target_env = "musl")))]
/// Returns the path of the static library, built in release mode when it is missing.
fn library(root: &Path) -> Res<PathBuf> {
    let lib = root.join("target/release/libricemath_extreme_capi.a");
    if !lib.is_file() {
        let status = Command::new("cargo")
            .args([
                "build",
                "--release",
                "--offline",
                "-p",
                "ricemath-extreme-capi",
            ])
            .current_dir(root)
            .status()?;
        assert!(status.success(), "library build failed");
    }
    Ok(lib)
}

#[cfg(all(unix, not(target_env = "musl")))]
#[test]
fn page_examples_print_what_the_page_shows() -> Res<()> {
    // Given each example block of docs/c-api.md, when it is compiled and run, then its output is the block after it.
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("page_examples");
    std::fs::create_dir_all(&dir)?;
    let found = examples()?;
    assert!(found.len() >= 29, "the page has {} examples", found.len());
    if !tool_present("cc", "--version") {
        return Ok(());
    }
    let lib = library(&root)?;
    for (index, (program, expected)) in found.iter().enumerate() {
        let source = dir.join(format!("example{index}.c"));
        let binary = dir.join(format!("example{index}"));
        std::fs::write(&source, format!("{program}\n"))?;
        let build = Command::new("cc")
            .args(["-std=c99", "-Wall", "-Wextra", "-Werror", "-pedantic", "-I"])
            .arg(root.join("capi/include"))
            .arg(&source)
            .arg(&lib)
            .args(["-ldl", "-lpthread", "-lm", "-o"])
            .arg(&binary)
            .output()?;
        assert!(build.status.success(), "example {index} does not compile");
        let run = Command::new(&binary).output()?;
        assert!(run.status.success(), "example {index} failed");
        let printed = String::from_utf8_lossy(&run.stdout);
        assert_eq!(printed.trim_end(), expected, "example {index} differs");
    }
    Ok(())
}
