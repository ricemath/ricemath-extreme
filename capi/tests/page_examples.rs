//! Runs each C example of docs/c-api.md and compares its output with the block after it.
use std::path::Path;
use std::process::Command;

const PAGE: &str = include_str!("../../docs/c-api.md");

/// Returns the (program, expected output) pairs that follow a `c-example` marker.
fn examples() -> Vec<(String, String)> {
    PAGE.split("<!-- c-example -->\n")
        .skip(1)
        .map(|chunk| {
            let program = chunk
                .strip_prefix("```c\n")
                .and_then(|rest| rest.split_once("\n```\n"))
                .expect("a c block after the marker");
            let output = program
                .1
                .split_once("Output:\n\n```text\n")
                .and_then(|(_, rest)| rest.split_once("\n```"))
                .expect("an output block after the program");
            (program.0.to_owned(), output.0.to_owned())
        })
        .collect()
}

/// Returns the path of the static library, built in release mode when it is missing.
fn library(root: &Path) -> std::path::PathBuf {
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
            .status()
            .expect("cargo runs");
        assert!(status.success(), "library build failed");
    }
    lib
}

#[test]
fn page_examples_print_what_the_page_shows() {
    // Given each example block of docs/c-api.md, when it is compiled and run, then its output is the block after it.
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let lib = library(&root);
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("page_examples");
    std::fs::create_dir_all(&dir).expect("temporary folder");
    let found = examples();
    assert!(found.len() >= 29, "the page has {} examples", found.len());
    for (index, (program, expected)) in found.iter().enumerate() {
        let source = dir.join(format!("example{index}.c"));
        let binary = dir.join(format!("example{index}"));
        std::fs::write(&source, format!("{program}\n")).expect("write source");
        let build = Command::new("cc")
            .args(["-std=c99", "-Wall", "-Wextra", "-Werror", "-pedantic", "-I"])
            .arg(root.join("capi/include"))
            .arg(&source)
            .arg(&lib)
            .args(["-ldl", "-lpthread", "-lm", "-o"])
            .arg(&binary)
            .output()
            .expect("cc runs");
        assert!(build.status.success(), "example {index} does not compile");
        let run = Command::new(&binary).output().expect("example runs");
        assert!(run.status.success(), "example {index} failed");
        let printed = String::from_utf8_lossy(&run.stdout);
        assert_eq!(
            printed.trim_end(),
            expected,
            "example {index} output differs"
        );
    }
}
