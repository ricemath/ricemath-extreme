//! Runs the offline Python uncertainty tests against the C library built from this checkout.
//! The test skips with a message when `python3` or `pytest` is missing.

use std::path::PathBuf;
use std::process::Command;

#[test]
fn python_uncertain_inputs_pass() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    // Build the C library when it is missing, so the test gives evidence instead of a skip.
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
    assert!(
        built.map(|s| s.success()).unwrap_or(false),
        "C library build failed"
    );
    let library = [
        "libricemath_extreme_capi.so",
        "libricemath_extreme_capi.dylib",
    ]
    .iter()
    .map(|n| root.join("target/release").join(n))
    .find(|p| p.is_file());
    let Some(library) = library else {
        eprintln!("skip: no C library in target/release");
        return;
    };
    let status = Command::new("python3")
        .args(["-m", "pytest", "-q", "python/tests/test_uncertain.py"])
        .current_dir(&root)
        .env("PYTHONPATH", root.join("python"))
        .env("RICEMATH_EXTREME_LIB", library)
        .status();
    match status {
        Ok(s) => assert!(s.success(), "pytest failed"),
        Err(e) => eprintln!("skip: python3 not runnable: {e}"),
    }
}
