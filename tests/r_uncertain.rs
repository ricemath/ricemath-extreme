//! Runs the offline R tests for uncertain inputs against the C library built from this checkout.
//! Given S3 `uncertain` inputs, when the R functions run, then results, errors, warnings and
//! unavailable fields follow the C library. The test skips with a message when R is missing.
//! Also checks the pages: the first example is plain, a later section covers uncertain inputs.

use std::path::PathBuf;
use std::process::Command;

mod tool_present;
use tool_present::tool_present;

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

#[test]
fn r_uncertain_inputs_pass() {
    if !tool_present("R", "--version") || !tool_present("Rscript", "--version") {
        return;
    }
    let root = root();
    let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".into());
    let built = Command::new(cargo)
        .args([
            "build",
            "--offline",
            "--release",
            "-p",
            "ricemath-extreme-capi",
        ])
        .current_dir(&root)
        .status();
    assert!(built.is_ok_and(|s| s.success()), "C library build failed");
    let lib = root.join("target/r-uncertain/lib");
    std::fs::create_dir_all(&lib).unwrap();
    let installed = Command::new("R")
        .args(["CMD", "INSTALL"])
        .arg(format!("--library={}", lib.display()))
        .arg("r")
        .current_dir(&root)
        .output();
    let Ok(installed) = installed else {
        assert!(
            std::env::var("RICEMATH_REPO_TESTS").as_deref() != Ok("1"),
            "MISSING TOOL: R"
        );
        eprintln!("skip: R not runnable");
        return;
    };
    assert!(installed.status.success(), "R CMD INSTALL failed");
    let script = "library(testthat); library(ricemathextreme); \
        res <- test_file('r/tests/testthat/test-uncertain.R', reporter = 'summary'); \
        df <- as.data.frame(res); if (any(df$failed > 0) || any(df$error)) quit(status = 1L)";
    let status = Command::new("Rscript")
        .args(["-e", script])
        .current_dir(&root)
        .env("R_LIBS", &lib)
        .status();
    match status {
        Ok(s) => assert!(s.success(), "R tests failed"),
        Err(e) => {
            assert!(
                std::env::var("RICEMATH_REPO_TESTS").as_deref() != Ok("1"),
                "MISSING TOOL: Rscript: {e}"
            );
            eprintln!("skip: Rscript not runnable: {e}");
        }
    }
}

#[test]
fn user_pages_show_plain_first_then_uncertain() {
    for page in ["python/README.md", "r/README.md", "docs/python.md"] {
        let text = std::fs::read_to_string(root().join(page)).unwrap();
        let quick = text
            .find("## Quick start")
            .or_else(|| text.find("## Example"))
            .unwrap();
        let unc = text.find("## Uncertain inputs").expect(page);
        assert!(quick < unc, "{page}: plain example must come first");
        assert!(
            !text[quick..unc].to_lowercase().contains("uncertain"),
            "{page}"
        );
        assert!(
            text[unc..].contains("do not change") || text[unc..].contains("does not change"),
            "{page}"
        );
    }
}
